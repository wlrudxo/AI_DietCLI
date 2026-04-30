<script lang="ts">
  import '../app.css';
  import TitleBar from '$lib/components/TitleBar.svelte';
  import Sidebar from '$lib/components/Sidebar.svelte';
  import Dialog from '$lib/components/Dialog.svelte';
  import ToastCenter from '$lib/components/ToastCenter.svelte';
  import { uiStore } from '$lib/stores/uiStore';
  import { settingsStore } from '$lib/stores/settingsStore';
  import { dialogStore } from '$lib/stores/dialogStore.svelte';
  import { getCurrentWindow } from '@tauri-apps/api/window';
  import { invoke } from '@tauri-apps/api/core';
  import { onMount } from 'svelte';

  let { children } = $props();
  let dialogComponent = $state();

  const appWindow = getCurrentWindow();
  let isClosing = false; // 종료 중 플래그

  async function syncAndCloseApp() {
    if (isClosing) return;
    isClosing = true;

    try {
      await invoke('sync_db_on_shutdown');
    } catch (error) {
      console.error('⚠️ Database sync error:', error);
    } finally {
      await appWindow.close();
    }
  }

  // Svelte 5 runes syntax
  const sidebarWidth = $derived($uiStore.isSidebarCollapsed ? '4rem' : '10.25rem');

  // Rust에서 보내는 트레이 이벤트 처리
  async function setupTrayListeners() {
    // "열기" 또는 트레이 아이콘 클릭 시 - 앱 표시
    return await appWindow.listen('tray-restore', () => {
      // 창 표시만 함 (Rust에서 이미 처리)
    });
  }

  async function handleCloseRequest(event: { preventDefault: () => void }) {
    // 이미 종료 중이면 리턴 (무한 루프 방지)
    if (isClosing) {
      return;
    }

    const minimizeToTray = $settingsStore.minimizeToTray;

    if (minimizeToTray) {
      // 트레이로 최소화
      event.preventDefault();
      await appWindow.hide();
    } else {
      // 앱 완전 종료: DB 동기화 후 종료
      event.preventDefault();
      await syncAndCloseApp();
    }
  }

  // Ctrl+W 단축키 핸들러
  function handleKeyDown(event: KeyboardEvent) {
    if ((event.ctrlKey || event.metaKey) && event.key === 'w') {
      event.preventDefault();
      handleCtrlW();
    }
  }

  async function handleCtrlW() {
    const minimizeToTray = $settingsStore.minimizeToTray;

    if (minimizeToTray) {
      // 트레이로 최소화
      await appWindow.hide();
    } else {
      // 앱 종료
      await syncAndCloseApp();
    }
  }

  onMount(() => {
    // 다이얼로그 컴포넌트 등록
    if (dialogComponent) {
      dialogStore.setDialogComponent(dialogComponent);
    }

    let unlistenTrayRestore = () => {};
    let unlisten = () => {};

    void (async () => {
      // 트레이 이벤트 리스너 설정
      unlistenTrayRestore = await setupTrayListeners();

      // 창 닫기 이벤트 리스너 등록
      unlisten = await appWindow.onCloseRequested(handleCloseRequest);
    })();

    // Ctrl+W 단축키 리스너 등록
    window.addEventListener('keydown', handleKeyDown);

    return () => {
      unlisten();
      unlistenTrayRestore();
      window.removeEventListener('keydown', handleKeyDown);
    };
  });
</script>

<div class="layout">
  <TitleBar />
  <Sidebar />
  <main class="main-content" style="margin-left: {sidebarWidth};">
    {@render children?.()}
  </main>
</div>

<!-- Global Dialog Component -->
  <Dialog bind:this={dialogComponent} />
  <ToastCenter />

<style>
  :global(body) {
    margin: 0;
    padding: 0;
    overflow: hidden;
  }

  .layout {
    height: 100vh;
    background-color: var(--color-background);
    position: relative;
    display: flex;
    flex-direction: column;
    overflow: hidden;
  }

  .main-content {
    flex: 1;
    margin-top: 40px;
    padding: 2rem;
    overflow-y: auto;
    transition: margin-left 300ms ease-in-out;
  }
</style>
