<script lang="ts">
  import { BOARD_COLORS, type BoardColorId } from "$lib/board/elements";

  interface Props {
    onColor: (color: BoardColorId) => void;
    onFront: () => void;
    onBack: () => void;
    onCopy: () => void;
    onDelete: () => void;
    onCanvasFocus: (e: PointerEvent) => void;
  }

  let { onColor, onFront, onBack, onCopy, onDelete, onCanvasFocus }: Props = $props();
</script>

<div class="toolbar-subpanel" role="toolbar" aria-label="Selection actions" tabindex="-1" onpointerdown={onCanvasFocus}>
  {#each BOARD_COLORS as c (c.id)}
    <button
      type="button"
      class="swatch"
      style={`background:${c.swatch}`}
      title={c.label}
      aria-label={`Color ${c.label}`}
      onclick={() => onColor(c.id)}
    ></button>
  {/each}
  <span class="sep"></span>
  <button type="button" onclick={onFront} title="Bring to front">Front</button>
  <button type="button" onclick={onBack} title="Send to back">Back</button>
  <button type="button" onclick={onCopy} title="Duplicate (Ctrl D)">Copy</button>
  <button type="button" class="danger" onclick={onDelete} title="Delete (Del)">Delete</button>
</div>
