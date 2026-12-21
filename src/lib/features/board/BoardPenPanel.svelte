<script lang="ts">
  import { BOARD_COLORS, type BoardColorId } from "$lib/board/elements";
  import { PEN_SIZES } from "$lib/board/stroke";

  interface Props {
    color: BoardColorId;
    size: number;
    onColorChange: (color: BoardColorId) => void;
    onSizeChange: (size: number) => void;
    onCanvasFocus: (e: PointerEvent) => void;
  }

  let { color, size, onColorChange, onSizeChange, onCanvasFocus }: Props = $props();
</script>

<div class="toolbar-subpanel" role="toolbar" aria-label="Pen properties" tabindex="-1" onpointerdown={onCanvasFocus}>
  <span class="subpanel-label">Pen</span>
  <span class="sep"></span>
  {#each BOARD_COLORS as c (c.id)}
    <button
      type="button"
      class="swatch"
      class:active-swatch={color === c.id}
      style={`background:${c.id === "default" ? "#ececec" : c.swatch}`}
      title={`Ink ${c.label}`}
      aria-label={`Ink ${c.label}`}
      aria-pressed={color === c.id}
      onclick={() => onColorChange(c.id)}
    ></button>
  {/each}
  <span class="sep"></span>
  {#each PEN_SIZES as s (s)}
    <button
      type="button"
      class="size-btn"
      class:active={size === s}
      title={`Pen size ${s}px`}
      aria-label={`Pen size ${s}px`}
      aria-pressed={size === s}
      onclick={() => onSizeChange(s)}
    >
      <span class="size-dot" style={`width:${s + 3}px; height:${s + 3}px;`}></span>
    </button>
  {/each}
</div>
