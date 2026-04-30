<script lang="ts">
  import { page } from '$app/stores';
  import { uiStore } from '$lib/stores/uiStore';
  import Icon from '@iconify/svelte';
  import Tooltip from './Tooltip.svelte';

  interface NavItem {
    name: string;
    path: string;
    icon: string;
  }

  const navItems: NavItem[] = [
    { name: '대시보드', path: '/', icon: 'solar:widget-2-bold-duotone' },
    { name: '설정', path: '/settings', icon: 'solar:settings-bold-duotone' }
  ];

  const currentPath = $derived($page.url.pathname);
  const collapsed = $derived($uiStore.isSidebarCollapsed);


  function isActive(itemPath: string): boolean {
    if (itemPath === '/') {
      return currentPath === '/';
    }
    return currentPath.startsWith(itemPath);
  }

  function toggleSidebar() {
    uiStore.toggleSidebar();
  }
</script>

<aside
  class="sidebar bg-sidebar"
  class:collapsed
>
  <!-- Logo (removed) -->

  <!-- Navigation -->
  <nav class="nav-section">
    {#each navItems as item}
      {#if collapsed}
        <Tooltip text={item.name} position="right">
          <a
            href={item.path}
            class="nav-item"
            class:active={isActive(item.path)}
            class:collapsed
          >
            <Icon icon={item.icon} width="24" height="24" />
          </a>
        </Tooltip>
      {:else}
        <a
          href={item.path}
          class="nav-item"
          class:active={isActive(item.path)}
        >
          <Icon icon={item.icon} width="24" height="24" />
          <span class="nav-label">{item.name}</span>
        </a>
      {/if}
    {/each}
  </nav>
  <!-- Toggle Button -->
  <div class="toggle-section">
    <button type="button" class="toggle-btn" onclick={toggleSidebar}>
      <Icon
        icon={collapsed ? 'solar:alt-arrow-right-bold-duotone' : 'solar:alt-arrow-left-bold-duotone'}
        width="24"
        height="24"
      />
    </button>
  </div>
</aside>

<style>
  .sidebar {
    display: flex;
    flex-direction: column;
    position: fixed;
    top: 40px;
    left: 0;
    height: calc(100vh - 40px);
    width: 10.25rem;
    padding: 1rem;
    border-right: 1px solid var(--border-light);
    transition: width 300ms ease-in-out;
    overflow-x: visible;
    overflow-y: auto;
  }

  .sidebar.collapsed {
    width: 4rem;
    padding: 0.5rem;
  }

  /* Navigation */
  .nav-section {
    flex: 1;
    display: flex;
    flex-direction: column;
    gap: 0.5rem;
  }

  .nav-item {
    display: flex;
    align-items: center;
    gap: 0.75rem;
    padding: 0.75rem;
    border-radius: var(--radius-md);
    font-size: 0.875rem;
    font-weight: 500;
    color: var(--color-sidebar-text);
    text-decoration: none;
    transition: all 200ms;
    cursor: pointer;
    white-space: nowrap;
  }

  .nav-item.collapsed {
    justify-content: center;
    width: 3rem;
    height: 3rem;
  }

  .nav-item:hover {
    background-color: var(--color-sidebar-hover);
  }

  .nav-item.active {
    background-color: var(--color-sidebar-active);
    font-weight: 600;
  }

  .nav-label {
    overflow: hidden;
    text-overflow: ellipsis;
  }
  /* Toggle Button */
  .toggle-section {
    margin-top: auto;
    padding-top: 1rem;
    position: relative;
    z-index: 10;
  }

  .toggle-btn {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 3rem;
    height: 3rem;
    border: 1px solid var(--border-light);
    border-radius: var(--radius-md);
    background: var(--color-sidebar-bg);
    color: var(--color-sidebar-text);
    cursor: pointer;
    transition: all 200ms;
  }

  .toggle-btn:hover {
    background-color: var(--color-sidebar-hover);
    border-color: var(--color-primary);
  }
</style>
