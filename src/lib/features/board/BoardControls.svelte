<script lang="ts">
  interface Props {
    showMinimap: boolean;
    zoomPercent: number;
    canZoomOut: boolean;
    canZoomIn: boolean;
    onToggleMinimap: () => void;
    onFit: () => void;
    onZoomOut: () => void;
    onZoomIn: () => void;
    onReset: () => void;
    onCanvasFocus: (e: PointerEvent) => void;
  }

  let {
    showMinimap,
    zoomPercent,
    canZoomOut,
    canZoomIn,
    onToggleMinimap,
    onFit,
    onZoomOut,
    onZoomIn,
    onReset,
    onCanvasFocus,
  }: Props = $props();
</script>

<div class="board-controls" role="toolbar" aria-label="Board view controls" tabindex="-1" onpointerdown={onCanvasFocus}>
  <button
    type="button"
    class="ctl-text"
    class:active={showMinimap}
    aria-pressed={showMinimap}
    title="Toggle minimap"
    onclick={onToggleMinimap}
  >
    Map
  </button>
  <button
    type="button"
    class="ctl-text"
    title="Fit to content (Shift+1)"
    onclick={onFit}
  >
    Fit
  </button>
  <span class="sep"></span>
  <button
    type="button"
    title="Zoom out (Ctrl -)"
    aria-label="Zoom out"
    disabled={!canZoomOut}
    onclick={onZoomOut}>−</button
  >
  <button type="button" class="zoom-readout" title="Reset view (Ctrl 0)" onclick={onReset}>
    {zoomPercent}%
  </button>
  <button
    type="button"
    title="Zoom in (Ctrl +)"
    aria-label="Zoom in"
    disabled={!canZoomIn}
    onclick={onZoomIn}>+</button
  >
</div>
