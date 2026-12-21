<script lang="ts">
  import Icon from "$lib/components/Icon.svelte";
  import type { WindowControlsApi } from "./useWindowControls.svelte";

  interface Props {
    controls: WindowControlsApi;
  }

  let { controls }: Props = $props();
</script>

{#if controls.isTauri}
  <div class="win-controls">
    <button
      type="button"
      class="win-btn"
      aria-label="Minimize window"
      title="Minimize"
      onclick={() => void controls.minimize()}
    >
      <Icon name="win-minimize" size={12} />
    </button>
    <button
      type="button"
      class="win-btn"
      aria-label={controls.isMaximized ? "Restore window" : "Maximize window"}
      title={controls.isMaximized ? "Restore" : "Maximize"}
      onclick={() => void controls.toggleMaximize()}
    >
      <Icon name={controls.isMaximized ? "win-restore" : "win-maximize"} size={11} />
    </button>
    <button
      type="button"
      class="win-btn close-btn"
      aria-label="Close window"
      title="Close"
      onclick={() => void controls.close()}
    >
      <Icon name="win-close" size={12} />
    </button>
  </div>
{/if}

<style>
  .win-controls {
    display: flex;
    align-items: stretch;
    height: 100%;
  }

  .win-btn {
    width: 44px;
    height: 42px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    color: var(--text-secondary);
    border-radius: 0;
  }

  .win-btn:hover {
    background: rgba(var(--ink-rgb), 0.08);
    color: var(--text-primary);
  }

  .close-btn:hover {
    background: #c42b1c;
    color: #ffffff;
  }
</style>
