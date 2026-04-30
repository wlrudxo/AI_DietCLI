import { writable } from 'svelte/store';

interface UiState {
  isSidebarCollapsed: boolean;
}

// localStorage에서 초기 상태 로드
function loadInitialState(): UiState {
  return {
    isSidebarCollapsed: false
  };
}

function createUiStore() {
  const { subscribe, update } = writable<UiState>(loadInitialState());

  return {
    subscribe,
    toggleSidebar: () => update(state => ({
      ...state,
      isSidebarCollapsed: !state.isSidebarCollapsed
    }))
  };
}

export const uiStore = createUiStore();
