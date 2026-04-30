<script lang="ts">
  import { onMount } from 'svelte';
  import { settingsStore } from '$lib/stores/settingsStore';
  import { dialogStore } from '$lib/stores/dialogStore.svelte';
  import { showToast } from '$lib/stores/toastStore';
  import { invoke } from '@tauri-apps/api/core';
  import { save, open } from '@tauri-apps/plugin-dialog';
  import Toggle from '$lib/components/Toggle.svelte';

  interface Settings {
    databaseBackupEnabled: boolean;
    heightCm: number | null;
  }

  interface DbInfo {
    path: string;
    sizeBytes: number;
    sizeMb: number;
    lastModified: string | null;
    backups: BackupInfo[];
  }

  interface BackupInfo {
    path: string;
    filename: string;
    sizeBytes: number;
    sizeMb: number;
    createdAt: string | null;
  }

  let settings = $state<Settings>({
    databaseBackupEnabled: true,
    heightCm: null
  });
  let loading = $state(true);
  let saving = $state(false);

  let minimizeToTray = $state(false);
  let autoStart = $state(false);
  let autoStartLoading = $state(false);

  let dbInfo = $state<DbInfo | null>(null);
  let loadingDbInfo = $state(false);
  let backupsExpanded = $state(false);

  async function loadSettings() {
    try {
      loading = true;
      settings = await invoke<Settings>('get_settings');
    } catch (err) {
      console.error('Failed to load settings:', err);
      showToast('설정을 불러오는데 실패했습니다.', 'error');
    } finally {
      loading = false;
    }
  }

  async function saveSettings() {
    try {
      saving = true;
      await invoke('update_settings', { settings });
      showToast('설정이 저장되었습니다.', 'success');
    } catch (err: any) {
      console.error('Failed to save settings:', err);
      showToast(err || '설정 저장에 실패했습니다.', 'error');
    } finally {
      saving = false;
    }
  }

  async function loadDbInfo() {
    try {
      loadingDbInfo = true;
      dbInfo = await invoke<DbInfo>('get_db_info');
    } catch (err: any) {
      console.error('Failed to load DB info:', err);
      showToast('DB 정보를 불러오는데 실패했습니다.', 'error');
    } finally {
      loadingDbInfo = false;
    }
  }

  async function openAppDataFolder() {
    try {
      await invoke('open_app_data_folder');
    } catch (err: any) {
      console.error('Failed to open AppData folder:', err);
      showToast('폴더 열기에 실패했습니다.', 'error');
    }
  }

  async function exportDb() {
    try {
      const destination = await save({
        title: 'Export Database',
        defaultPath: 'ai_diet.db',
        filters: [{
          name: 'SQLite Database',
          extensions: ['db']
        }]
      });

      if (!destination) return;

      await invoke('export_db', { destination });
      showToast('DB를 성공적으로 내보냈습니다.', 'success');
    } catch (err: any) {
      showToast(err || 'Export 실패', 'error');
    }
  }

  async function exportHealthDataText() {
    try {
      const destination = await save({
        title: 'Export Health Data Text',
        defaultPath: `ai_diet_export_${new Date().toISOString().slice(0, 10)}.txt`,
        filters: [{
          name: 'Text File',
          extensions: ['txt']
        }]
      });

      if (!destination) return;

      await invoke('export_health_data_text', { destination });
      showToast('텍스트 데이터를 성공적으로 내보냈습니다.', 'success');
    } catch (err: any) {
      showToast(err || '텍스트 export 실패', 'error');
    }
  }

  async function importDb() {
    try {
      const source = await open({
        title: 'Import Database',
        multiple: false,
        directory: false,
        filters: [{
          name: 'SQLite Database',
          extensions: ['db']
        }]
      });

      if (!source) return;

      const confirmed = await dialogStore.confirm('현재 DB를 백업한 후 import합니다. 계속하시겠습니까?');
      if (!confirmed) return;

      await invoke('import_db', { source });
      showToast('DB를 성공적으로 가져왔습니다. 앱을 재시작하세요.', 'success');
      loadDbInfo();
    } catch (err: any) {
      showToast(err || 'Import 실패', 'error');
    }
  }

  async function restoreBackup(backupPath: string) {
    try {
      const confirmed = await dialogStore.confirm('이 백업으로 복원하시겠습니까? 현재 DB는 백업됩니다.');
      if (!confirmed) return;

      await invoke('restore_backup', { backupPath });
      showToast('백업에서 복원했습니다. 앱을 재시작하세요.', 'success');
      loadDbInfo();
    } catch (err: any) {
      showToast(err || '복원 실패', 'error');
    }
  }

  async function handleAutoStartChange() {
    try {
      autoStartLoading = true;
      await settingsStore.setAutoStart(autoStart);
      showToast(autoStart ? 'Windows 시작 시 자동 실행이 활성화되었습니다.' : 'Windows 시작 시 자동 실행이 비활성화되었습니다.', 'success');
    } catch (err: any) {
      console.error('Failed to change autostart:', err);
      showToast('자동 실행 설정 변경에 실패했습니다.', 'error');
      // 실패 시 상태 복구
      autoStart = !autoStart;
    } finally {
      autoStartLoading = false;
    }
  }

  onMount(() => {
    loadSettings();
    loadDbInfo();

    void (async () => {
      autoStart = await settingsStore.loadAutoStartState();
    })();

    const unsubscribe = settingsStore.subscribe(state => {
      minimizeToTray = state.minimizeToTray;
    });

    return () => {
      unsubscribe();
    };
  });
</script>

<div class="max-w-4xl mx-auto">
  <h1 class="text-3xl font-bold mb-6 text-primary">
    ⚙️ 일반 설정
  </h1>

  {#if loading}
    <div class="text-center py-12">
      <p class="text-muted">설정 로딩 중...</p>
    </div>
  {:else}
    <div class="card rounded-lg p-6 shadow-md mb-6">
      <h2 class="text-xl font-bold mb-4 text-primary">창 설정</h2>

      <div class="flex items-center justify-between mb-4">
        <div>
          <p class="block text-sm font-medium text-secondary">
            Windows 시작 시 자동 실행
          </p>
          <p class="text-xs mt-1 text-muted">
            컴퓨터를 켜면 AI Diet가 자동으로 실행됩니다.
          </p>
        </div>
        <Toggle bind:checked={autoStart} onchange={handleAutoStartChange} disabled={autoStartLoading} />
      </div>

      <div class="flex items-center justify-between">
        <div>
          <p class="block text-sm font-medium text-secondary">
            종료 시 트레이로 이동
          </p>
          <p class="text-xs mt-1 text-muted">
            창을 닫을 때 앱을 종료하지 않고 시스템 트레이로 최소화합니다.
          </p>
        </div>
        <Toggle bind:checked={minimizeToTray} onchange={() => settingsStore.setMinimizeToTray(minimizeToTray)} />
      </div>
    </div>

    <div class="card rounded-lg p-6 shadow-md mb-6">
      <h2 class="text-xl font-bold mb-4 text-primary">데이터베이스 관리</h2>

      {#if loadingDbInfo}
        <p class="text-muted">DB 정보 로딩 중...</p>
      {:else if dbInfo}
        <div class="mb-6 p-4 rounded-lg" style="background-color: var(--color-background);">
          <h3 class="text-sm font-bold mb-3 text-primary">📊 DB 정보</h3>
          <div class="space-y-2 text-sm">
            <div class="flex justify-between">
              <span class="text-secondary">위치:</span>
              <span class="text-primary font-mono text-xs">{dbInfo.path}</span>
            </div>
            <div class="flex justify-between">
              <span class="text-secondary">크기:</span>
              <span class="text-primary">{dbInfo.sizeMb.toFixed(2)} MB</span>
            </div>
            {#if dbInfo.lastModified}
              <div class="flex justify-between">
                <span class="text-secondary">마지막 수정:</span>
                <span class="text-primary">{new Date(dbInfo.lastModified).toLocaleString()}</span>
              </div>
            {/if}
          </div>
        </div>

        <div class="flex items-start justify-between mb-6">
          <div class="flex-1">
            <p class="block text-sm font-medium text-secondary">
              데이터베이스 백업 활성화
            </p>
            <p class="text-xs mt-1 text-muted">
              서버 종료 시 및 주기적으로 타임스탬프 백업을 생성합니다 (최근 10개 유지).<br>
              백업 위치: <code>%APPDATA%\ai_diet\backups</code>
            </p>
          </div>
          <div class="ml-4">
            <Toggle bind:checked={settings.databaseBackupEnabled} onchange={saveSettings} />
          </div>
        </div>

        <div class="flex gap-3 mb-6">
          <button onclick={exportDb} class="btn-primary flex-1">
            Export DB
          </button>
          <button onclick={importDb} class="btn-primary flex-1">
            Import DB
          </button>
          <button onclick={openAppDataFolder} class="btn-primary flex-1">
            AppData 열기
          </button>
        </div>

        {#if dbInfo.backups.length > 0}
          <div>
            <div class="flex items-center justify-between mb-3">
              <h3 class="text-sm font-bold text-primary">💾 백업 목록 (최신 {dbInfo.backups.length}개)</h3>
              <button
                type="button"
                class="text-xs px-2 py-1 rounded border border-default text-secondary hover:text-primary"
                onclick={() => backupsExpanded = !backupsExpanded}
              >
                {backupsExpanded ? '접기' : '펼치기'}
              </button>
            </div>
            {#if backupsExpanded}
              <div class="space-y-2">
                {#each dbInfo.backups as backup}
                  <div class="flex items-center justify-between p-3 rounded-lg border border-default">
                    <div class="flex-1">
                      <p class="text-sm font-medium text-primary">{backup.filename}</p>
                      <p class="text-xs text-muted">
                        {backup.sizeMb.toFixed(2)} MB
                        {#if backup.createdAt}
                          • {new Date(backup.createdAt).toLocaleString()}
                        {/if}
                      </p>
                    </div>
                    <button
                      onclick={() => restoreBackup(backup.path)}
                      class="btn-primary btn-sm"
                    >
                      복원
                    </button>
                  </div>
                {/each}
              </div>
            {/if}
          </div>
        {:else}
          <p class="text-sm text-muted">백업이 없습니다.</p>
        {/if}
      {/if}
    </div>

    <div class="card rounded-lg p-6 shadow-md mb-6">
      <h2 class="text-xl font-bold mb-4 text-primary">데이터 내보내기</h2>

      <div class="mb-5 p-4 rounded-lg" style="background-color: var(--color-background);">
        <h3 class="text-sm font-bold mb-2 text-primary">포함 내용</h3>
        <ul class="space-y-1 text-sm text-secondary">
          <li>• 날짜별 원본 기록: Daily Note, Body Metrics, Meals, Exercises</li>
          <li>• 날짜별 합계: 식사 kcal 합계, 운동 시간 합계</li>
          <li>• 전체 요약 + 월별 요약: 평균 섭취칼로리, 운동일수, 운동시간, 체성분 기울기</li>
        </ul>
      </div>

      <div class="mb-5">
        <h3 class="text-sm font-bold mb-2 text-primary">통계 기준</h3>
        <ul class="space-y-1 text-sm text-secondary">
          <li>• 오늘 데이터는 요약 통계에서 제외됩니다.</li>
          <li>• 평균 섭취칼로리는 식사 기록이 있는 날만 기준으로 계산합니다.</li>
          <li>• 체성분 기울기는 선형회귀 기준의 day slope이며 표본 수 `n`을 함께 표시합니다.</li>
        </ul>
      </div>

      <button onclick={exportHealthDataText} class="btn-primary w-full">
        Export Text
      </button>
    </div>

    <div class="card rounded-lg p-6 shadow-md">
      <h3 class="text-lg font-bold mb-3 text-primary">💡 설정 안내</h3>
      <ul class="space-y-2 text-sm text-secondary">
        <li>• <strong>백업</strong>: 앱 종료 시 + 주기적 자동 백업 (타임스탬프 파일명, 최근 10개 유지).</li>
        <li>• 설정은 <code>AppData\Roaming\ai_diet\config.json</code>에 저장됩니다.</li>
      </ul>
    </div>
  {/if}
</div>
