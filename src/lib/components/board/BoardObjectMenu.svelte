<script lang="ts">
  import { BOARD_COLORS, type BoardColorId } from "$lib/board/elements";

  interface Props {
    left: number;
    top: number;
    menuW?: number;
    menuH?: number;
    activeColor: BoardColorId;
    canOpen: boolean;
    onOpen: () => void;
    onColor: (color: BoardColorId) => void;
    onFront: () => void;
    onBack: () => void;
    onCopy: () => void;
    onDelete: () => void;
    onCanvasFocus: (e: PointerEvent) => void;
  }

  let {
    left,
    top,
    menuW = $bindable(260),
    menuH = $bindable(36),
    activeColor,
    canOpen,
    onOpen,
    onColor,
    onFront,
    onBack,
    onCopy,
    onDelete,
    onCanvasFocus,
  }: Props = $props();
</script>

<div
  class="card-float-menu obj-float-menu"
  role="toolbar"
  aria-label="Object card actions"
  tabindex="-1"
  bind:offsetWidth={menuW}
  bind:offsetHeight={menuH}
  style={`left:${left}px; top:${top}px;`}
  onpointerdown={onCanvasFocus}
>
  <div class="cfm-row">
    <div class="cfm-swatches">
      {#each BOARD_COLORS as c (c.id)}
        <button
          type="button"
          class="cfm-swatch"
          class:active-swatch={activeColor === c.id}
          style={`background:${c.swatch}`}
          title={c.label}
          aria-label={`Object color ${c.label}`}
          aria-pressed={activeColor === c.id}
          onclick={() => onColor(c.id)}
        ></button>
      {/each}
    </div>
    <span class="cfm-sep"></span>
    <div class="cfm-group">
      {#if canOpen}
        <button
          type="button"
          onclick={onOpen}
          title="Open linked object (double-click)"
        >
          Open ↗
        </button>
      {/if}
      <button type="button" onclick={onFront} title="Bring to front">Front</button>
      <button type="button" onclick={onBack} title="Send to back">Back</button>
      <button type="button" onclick={onCopy} title="Duplicate (Ctrl D)">Copy</button>
      <button type="button" class="danger" onclick={onDelete} title="Delete (Del)">Del</button>
    </div>
  </div>
</div>
