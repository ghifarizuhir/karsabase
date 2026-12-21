<script lang="ts">
  interface Props {
    left: number;
    top: number;
    showMinimap: boolean;
    exportingPng: boolean;
    readOnly: boolean;
    onFind: () => void;
    onFit: () => void;
    onToggleMinimap: () => void;
    onExportPng: () => void;
    onExportJson: () => void;
    onImportJson: () => void;
    onCanvasFocus: (e: PointerEvent) => void;
  }

  let {
    left,
    top,
    showMinimap,
    exportingPng,
    readOnly,
    onFind,
    onFit,
    onToggleMinimap,
    onExportPng,
    onExportJson,
    onImportJson,
    onCanvasFocus,
  }: Props = $props();
</script>

<div
  class="more-menu"
  role="menu"
  aria-label="Board menu"
  tabindex="-1"
  style={`top: ${top}px; left: ${left}px;`}
  onpointerdown={onCanvasFocus}
>
  <button type="button" role="menuitem" onclick={onFind}>
    <span>Find on board</span><kbd>Ctrl+F</kbd>
  </button>
  <button type="button" role="menuitem" onclick={onFit}>
    <span>Fit to content</span><kbd>Shift+1</kbd>
  </button>
  <button type="button" role="menuitem" onclick={onToggleMinimap}>
    <span>{showMinimap ? "Hide minimap" : "Show minimap"}</span>
  </button>
  <div class="menu-sep"></div>
  <button type="button" role="menuitem" disabled={exportingPng} onclick={onExportPng}>
    <span>{exportingPng ? "Exporting PNG…" : "Export PNG"}</span>
  </button>
  <button type="button" role="menuitem" onclick={onExportJson}>
    <span>Export JSON</span>
  </button>
  <button type="button" role="menuitem" disabled={readOnly} onclick={onImportJson}>
    <span>Import JSON…</span>
  </button>
</div>
