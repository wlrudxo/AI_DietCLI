<script lang="ts">
  import { fly, fade } from 'svelte/transition';
  import { toastStore } from '$lib/stores/toastStore';
</script>

<div class="toast-host" aria-live="polite" aria-atomic="true">
  {#each $toastStore as toast (toast.id)}
    <div class="toast {toast.type}" in:fly={{ y: -12, duration: 160 }} out:fade={{ duration: 160 }}>
      {toast.message}
    </div>
  {/each}
</div>

<style>
  .toast-host {
    position: fixed;
    top: 4.5rem;
    left: 50%;
    transform: translateX(-50%);
    z-index: 1200;
    display: flex;
    flex-direction: column;
    gap: 0.5rem;
    pointer-events: none;
  }

  .toast {
    min-width: 240px;
    max-width: 560px;
    background: var(--color-surface);
    color: var(--color-text-primary);
    border: 1px solid var(--color-border);
    border-radius: 999px;
    padding: 0.6rem 1.2rem;
    font-size: 0.9rem;
    box-shadow: var(--shadow-md);
    text-align: center;
  }

  .toast.success {
    border-color: var(--color-success-border);
    background: var(--color-success-bg-light);
    color: var(--color-success-text);
  }

  .toast.error {
    border-color: var(--color-error-border);
    background: var(--color-error-toast-bg);
    color: var(--color-error-text);
  }
</style>
