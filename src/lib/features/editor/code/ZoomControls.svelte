<script lang="ts">
  import Icon from "$lib/components/Icon.svelte";

  interface Props {
    variant?: "inline" | "studio";
    readout: string;
    readoutActive: boolean;
    readoutTitle: string;
    canZoomOut: boolean;
    canZoomIn: boolean;
    onZoomOut: () => void;
    onZoomIn: () => void;
    onReadoutClick: () => void;
    onReset?: () => void;
    ariaLabel?: string;
  }

  let {
    variant = "inline",
    readout,
    readoutActive,
    readoutTitle,
    canZoomOut,
    canZoomIn,
    onZoomOut,
    onZoomIn,
    onReadoutClick,
    onReset,
    ariaLabel = "Diagram zoom",
  }: Props = $props();
</script>

<div class={`zoom-bar variant-${variant}`} role="group" aria-label={ariaLabel}>
  <button
    type="button"
    class="zoom-btn"
    title="Zoom out"
    disabled={!canZoomOut}
    onclick={onZoomOut}
  >
    <Icon name="minus" size={12} />
  </button>
  <button
    type="button"
    class="zoom-readout"
    class:is-active={readoutActive}
    title={readoutTitle}
    onclick={onReadoutClick}
  >
    {readout}
  </button>
  <button
    type="button"
    class="zoom-btn"
    title="Zoom in"
    disabled={!canZoomIn}
    onclick={onZoomIn}
  >
    <Icon name="plus" size={12} />
  </button>
  {#if onReset}
    <button
      type="button"
      class="zoom-btn reset-btn"
      title="Reset view"
      onclick={onReset}
    >
      <Icon name="reset" size={12} />
    </button>
  {/if}
</div>

<style>
  .zoom-bar {
    position: absolute;
    display: inline-flex;
    align-items: center;
    backdrop-filter: blur(8px);
  }

  .zoom-bar.variant-inline {
    right: 10px;
    bottom: 8px;
    gap: 1px;
    padding: 2px;
    border-radius: 7px;
    background: rgba(16, 17, 22, 0.82);
    border: 1px solid rgba(var(--ink-rgb), 0.09);
    opacity: 0.65;
    transition: opacity var(--dur-fast) var(--ease-out);
  }

  .zoom-bar.variant-studio {
    right: 12px;
    bottom: 10px;
    gap: 2px;
    padding: 3px;
    border-radius: 8px;
    background: rgba(14, 15, 20, 0.86);
    border: 1px solid rgba(var(--ink-rgb), 0.1);
  }

  .zoom-btn,
  .zoom-readout {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    height: 21px;
    border: 0;
    border-radius: 5px;
    background: transparent;
    color: var(--cb-fg);
    font-size: 11px;
    cursor: pointer;
    transition: background-color var(--dur-fast) var(--ease-out);
  }

  .variant-studio .zoom-btn,
  .variant-studio .zoom-readout {
    height: 24px;
    font-size: 11.5px;
  }

  .zoom-btn {
    width: 21px;
  }

  .variant-studio .zoom-btn {
    width: 24px;
  }

  .zoom-readout {
    min-width: 38px;
    padding: 0 6px;
    font-variant-numeric: tabular-nums;
    font-weight: 500;
  }

  .variant-studio .zoom-readout {
    min-width: 64px;
    padding: 0 7px;
  }

  .zoom-readout.is-active {
    color: #ff8fb0;
  }

  .zoom-btn:hover:not(:disabled),
  .zoom-readout:hover {
    background: rgba(var(--ink-rgb), 0.1);
  }

  .variant-studio .zoom-btn:hover:not(:disabled),
  .variant-studio .zoom-readout:hover {
    background: rgba(var(--ink-rgb), 0.11);
  }

  .zoom-btn:disabled {
    opacity: 0.35;
    cursor: default;
  }

  .reset-btn {
    border-left: 1px solid rgba(var(--ink-rgb), 0.09);
    border-top-left-radius: 0;
    border-bottom-left-radius: 0;
    margin-left: 2px;
    padding-left: 2px;
  }
</style>
