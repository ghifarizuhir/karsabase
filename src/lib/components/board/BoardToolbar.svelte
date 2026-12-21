<script lang="ts">
  import Icon from "$lib/components/Icon.svelte";
  import type { BoardTool } from "$lib/board/types";

  interface Props {
    tool: BoardTool;
    readOnly: boolean;
    canUndo: boolean;
    canRedo: boolean;
    hasSelection: boolean;
    hasObjects: boolean;
    showLinkPicker: boolean;
    showMoreMenu: boolean;
    onSelectTool: (tool: BoardTool) => void;
    onBeginPaletteDrag: (e: PointerEvent, kind: "card" | "group") => void;
    onAddCardCenter: () => void;
    onGroup: () => void;
    onToggleLink: () => void;
    onUndo: () => void;
    onRedo: () => void;
    onMoreClick: (button: HTMLButtonElement) => void;
    onCanvasFocus: (e: PointerEvent) => void;
  }

  let {
    tool,
    readOnly,
    canUndo,
    canRedo,
    hasSelection,
    hasObjects,
    showLinkPicker,
    showMoreMenu,
    onSelectTool,
    onBeginPaletteDrag,
    onAddCardCenter,
    onGroup,
    onToggleLink,
    onUndo,
    onRedo,
    onMoreClick,
    onCanvasFocus,
  }: Props = $props();
</script>

<div class="board-toolbar" role="toolbar" aria-label="Board tools" tabindex="-1" onpointerdown={onCanvasFocus}>
  <button
    type="button"
    class="icon-btn"
    class:active={tool === "select"}
    aria-pressed={tool === "select"}
    aria-label="Select"
    onclick={() => onSelectTool("select")}
    title="Select (V) · Drag empty space to box-select"
  >
    <Icon name="pointer" size={15} />
  </button>
  <button
    type="button"
    class="icon-btn"
    class:active={tool === "pan"}
    aria-pressed={tool === "pan"}
    aria-label="Hand / Pan"
    onclick={() => onSelectTool("pan")}
    title="Pan / Hand (H) · Hold Space anytime"
  >
    <Icon name="hand" size={15} />
  </button>
  <button
    type="button"
    class="icon-btn"
    class:active={tool === "pen"}
    aria-pressed={tool === "pen"}
    aria-label="Pen"
    disabled={readOnly}
    onclick={() => onSelectTool("pen")}
    title="Pen (P)"
  >
    <Icon name="pen" size={15} />
  </button>
  <button
    type="button"
    class="icon-btn"
    class:active={tool === "eraser"}
    aria-pressed={tool === "eraser"}
    aria-label="Eraser"
    disabled={readOnly}
    onclick={() => onSelectTool("eraser")}
    title="Eraser (E)"
  >
    <Icon name="eraser" size={15} />
  </button>
  <span class="sep"></span>
  <button
    type="button"
    class="draggable-tool"
    disabled={readOnly}
    onpointerdown={(e) => onBeginPaletteDrag(e, "card")}
    onclick={(e) => {
      if (e.detail === 0) onAddCardCenter();
    }}
    title="Click or drag onto canvas to add a card (double-click canvas)"
  >
    + Card
  </button>
  <button
    type="button"
    class="draggable-tool"
    disabled={readOnly}
    onpointerdown={(e) => onBeginPaletteDrag(e, "group")}
    onclick={(e) => {
      if (e.detail === 0) onGroup();
    }}
    title={hasSelection ? "Click to group selection, or drag onto canvas to add an empty group" : "Click or drag onto canvas to add a group"}
  >
    + Group
  </button>
  {#if hasObjects}
    <button
      type="button"
      class:active={showLinkPicker}
      aria-pressed={showLinkPicker}
      disabled={readOnly}
      onclick={onToggleLink}
      title="Link an existing karsabase object (or drag from sidebar)"
    >
      + Link
    </button>
  {/if}
  <span class="sep"></span>
  <button type="button" class="icon-btn" disabled={!canUndo} onclick={onUndo} title="Undo (Ctrl Z)" aria-label="Undo">
    <Icon name="undo" size={15} />
  </button>
  <button type="button" class="icon-btn" disabled={!canRedo} onclick={onRedo} title="Redo (Ctrl Shift Z)" aria-label="Redo">
    <Icon name="redo" size={15} />
  </button>
  <span class="sep"></span>
  <button
    type="button"
    class="icon-btn"
    class:active={showMoreMenu}
    aria-expanded={showMoreMenu}
    aria-label="More board actions"
    title="Find, Export & Import"
    onclick={(e) => onMoreClick(e.currentTarget)}
  >
    <Icon name="more" size={15} />
  </button>
</div>
