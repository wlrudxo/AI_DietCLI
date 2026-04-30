/**
 * 데이터베이스 변경 감지 스토어
 *
 * 백엔드 DB 파일의 수정 시간을 폴링해서 변경을 감지한다.
 */

import { writable } from 'svelte/store';
import { invoke } from '@tauri-apps/api/core';

const POLL_INTERVAL = 2000; // 2초마다 체크

interface DbState {
	lastTimestamp: number | null;
	isWatching: boolean;
}

interface DbTimestampResponse {
	unixTimestamp: number;
}

function createDbWatcher() {
	const { subscribe, set, update } = writable<DbState>({
		lastTimestamp: null,
		isWatching: false
	});

	let pollInterval: number | null = null;
	let changeCallbacks: Array<() => void> = [];

	async function checkDbChange() {
		try {
			const data = await invoke<DbTimestampResponse>('get_db_timestamp');
			const newTimestamp = data.unixTimestamp;

			update((state) => {
				// 첫 번째 체크인 경우 타임스탬프만 저장
				if (state.lastTimestamp === null) {
					return { ...state, lastTimestamp: newTimestamp };
				}

				// 타임스탬프가 변경되었으면 콜백 실행
				if (newTimestamp !== state.lastTimestamp) {
					changeCallbacks.forEach((cb) => cb());
					return { ...state, lastTimestamp: newTimestamp };
				}

				return state;
			});
		} catch (err) {
			console.error('Failed to check DB timestamp:', err);
		}
	}

	return {
		subscribe,

		/**
		 * DB 변경 감지 시작
		 */
		startWatching() {
			update((state) => {
				if (state.isWatching) return state;

				// 초기 타임스탬프 가져오기
				checkDbChange();

				// 주기적으로 체크
				pollInterval = window.setInterval(checkDbChange, POLL_INTERVAL);

				return { ...state, isWatching: true };
			});
		},

		/**
		 * DB 변경 감지 중지
		 */
		stopWatching() {
			if (pollInterval !== null) {
				clearInterval(pollInterval);
				pollInterval = null;
			}

			set({ lastTimestamp: null, isWatching: false });
		},

		/**
		 * DB 변경 시 실행할 콜백 등록
		 * @param callback 변경 감지 시 실행될 함수
		 * @returns 등록 해제 함수
		 */
		onChange(callback: () => void) {
			changeCallbacks.push(callback);

			// 등록 해제 함수 반환
			return () => {
				changeCallbacks = changeCallbacks.filter((cb) => cb !== callback);
			};
		}
	};
}

export const dbWatcher = createDbWatcher();
