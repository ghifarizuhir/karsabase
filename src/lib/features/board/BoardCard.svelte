<script lang="ts">
  import { parseInlineMarkdown } from "$lib/domain/markdown";
  import {
    CARD_MIN_H,
    colorById,
    type CardElement,
  } from "$lib/board/elements";
  import {
    continueListOnEnter,
    parseCardBlocks,
    splitUrls,
    toggleCheckboxLine,
    wrapSelection,
  } from "$lib/board/cardMarkdown";
  import { SIDES, type Rect, type ResizeHandle } from "$lib/board/geometry";

  interface Props {
    el: CardElement;
    rect: Rect;
    selected: boolean;
    soleSelected: boolean;
    editing: boolean;
    editingLabel?: boolean;
    connectTarget: boolean;
    readOnly: boolean;
    cardPad?: number;
    handles: ResizeHandle[];
    onCommitEdit: (el: CardElement, text: string, neededHeight: number) => void;
    onCommitLabel?: (el: CardElement, label: string) => void;
    onToggleCheckbox: (el: CardElement, nextText: string) => void;
    onStartEdit: (id: string) => void;
    onStartLabelEdit?: (id: string) => void;
    onFocusSurface: () => void;
  }

  let {
    el,
    rect,
    selected,
    soleSelected,
    editing,
    editingLabel = false,
    connectTarget,
    readOnly,
    cardPad = 12,
    handles,
    onCommitEdit,
    onCommitLabel,
    onToggleCheckbox,
    onStartEdit,
    onStartLabelEdit,
    onFocusSurface,
  }: Props = $props();

  const color = $derived(colorById(el.color));
  const variant = $derived(el.variant ?? "filled");
  const textSize = $derived(el.textSize ?? "md");
  const align = $derived(el.align ?? "left");
  const blocks = $derived(parseCardBlocks(el.text));
  const isStickyLight = $derived(variant === "sticky" && color.id !== "default");

  let liveEditH = $state<number | null>(null);
  let suppressEnterBreak = false;

  const displayH = $derived(editing && liveEditH !== null ? Math.max(rect.h, liveEditH) : rect.h);

  function focusEditor(node: HTMLTextAreaElement) {
    node.value = el.text;
    node.focus();
    node.setSelectionRange(node.value.length, node.value.length);
    measureAutoGrow(node);
    const handleKeydown = (e: KeyboardEvent) => onKeydown(e, node);
    const handleBeforeInput = (e: InputEvent) => onBeforeInput(e);
    const handleKeyup = (e: KeyboardEvent) => {
      if (e.key === "Enter") suppressEnterBreak = false;
    };
    node.addEventListener("keydown", handleKeydown);
    node.addEventListener("beforeinput", handleBeforeInput);
    node.addEventListener("keyup", handleKeyup);
    return {
      destroy() {
        liveEditH = null;
        suppressEnterBreak = false;
        node.removeEventListener("keydown", handleKeydown);
        node.removeEventListener("beforeinput", handleBeforeInput);
        node.removeEventListener("keyup", handleKeyup);
      },
    };
  }

  function measureAutoGrow(ta: HTMLTextAreaElement) {
    // Temporarily collapse height to measure true content scrollHeight cleanly.
    const prev = ta.style.height;
    ta.style.height = "0px";
    const needed = Math.max(CARD_MIN_H, Math.ceil(ta.scrollHeight) + cardPad * 2 + 2);
    ta.style.height = prev;
    liveEditH = needed;
  }

  function onInput(e: Event) {
    measureAutoGrow(e.currentTarget as HTMLTextAreaElement);
  }

  function onBlur(e: FocusEvent) {
    const ta = e.currentTarget as HTMLTextAreaElement;
    const prev = ta.style.height;
    ta.style.height = "0px";
    const parsed = parseCardBlocks(ta.value);
    const headingBoost = parsed.filter((b) => b.kind === "heading").length * 8;
    const rowGapBoost = Math.max(0, parsed.length - 1) * 2;
    const needed = Math.max(
      CARD_MIN_H,
      Math.ceil(ta.scrollHeight) + cardPad * 2 + 4 + headingBoost + rowGapBoost
    );
    ta.style.height = prev;
    liveEditH = null;
    onCommitEdit(el, ta.value, needed);
  }

  function applyEdit(
    ta: HTMLTextAreaElement,
    res: { value: string; selectionStart: number; selectionEnd: number }
  ) {
    ta.value = res.value;
    ta.setSelectionRange(res.selectionStart, res.selectionEnd);
    measureAutoGrow(ta);
  }

  function onBeforeInput(e: InputEvent) {
    if (
      suppressEnterBreak &&
      (e.inputType === "insertLineBreak" || e.inputType === "insertParagraph" || e.data === "\n")
    ) {
      e.preventDefault();
      suppressEnterBreak = false;
    }
  }

  function onKeydown(e: KeyboardEvent, ta: HTMLTextAreaElement) {
    e.stopPropagation();
    const mod = e.ctrlKey || e.metaKey;

    if (e.key === "Escape" || (e.key === "Enter" && mod)) {
      e.preventDefault();
      suppressEnterBreak = true;
      ta.blur();
      onFocusSurface();
      return;
    }

    if (e.key === "Enter" && !e.shiftKey && !mod) {
      const next = continueListOnEnter(ta.value, ta.selectionStart, ta.selectionEnd);
      if (next) {
        e.preventDefault();
        suppressEnterBreak = true;
        applyEdit(ta, next);
      }
      return;
    }

    if (mod && !e.shiftKey) {
      const k = e.key.toLowerCase();
      if (k === "b") {
        e.preventDefault();
        applyEdit(ta, wrapSelection(ta.value, ta.selectionStart, ta.selectionEnd, "**"));
      } else if (k === "i") {
        e.preventDefault();
        applyEdit(ta, wrapSelection(ta.value, ta.selectionStart, ta.selectionEnd, "*"));
      } else if (k === "e") {
        e.preventDefault();
        applyEdit(ta, wrapSelection(ta.value, ta.selectionStart, ta.selectionEnd, "`"));
      }
    }
  }

  function handleCheckboxClick(e: MouseEvent, lineIndex: number) {
    e.stopPropagation();
    if (readOnly) return;
    const next = toggleCheckboxLine(el.text, lineIndex);
    if (next !== el.text) {
      onToggleCheckbox(el, next);
    }
  }

  const hasExtLabel = $derived(Boolean(el.label) || editingLabel);

  function focusLabelInput(node: HTMLInputElement) {
    node.focus();
    node.select();
  }

  function commitLabelInput(node: HTMLInputElement) {
    onCommitLabel?.(el, node.value.trim());
  }

  function onLabelKeydown(e: KeyboardEvent) {
    e.stopPropagation();
    const input = e.currentTarget as HTMLInputElement;
    if (e.key === "Enter" || e.key === "Escape") {
      e.preventDefault();
      input.blur();
      onFocusSurface();
    }
  }

  const cardStyle = $derived(
    [
      `left:${rect.x}px`,
      `top:${rect.y}px`,
      `width:${rect.w}px`,
      `height:${displayH}px`,
      `--c-fill:${color.fill}`,
      `--c-sticky-fill:${color.stickyFill}`,
      `--c-sticky-text:${color.stickyText}`,
      `--c-border:${color.border}`,
      `--pad:${cardPad}px`,
      `--text-align:${align}`,
    ].join(";")
  );
</script>

{#snippet inlineText(raw: string)}
  {#each parseInlineMarkdown(raw) as tok}
    {#if tok.kind === "code"}
      <code class="inline-code">{tok.text}</code>
    {:else if tok.kind === "bold"}
      <strong>{tok.text}</strong>
    {:else if tok.kind === "italic"}
      <em>{tok.text}</em>
    {:else if tok.kind === "strike"}
      <s>{tok.text}</s>
    {:else}
      {#each splitUrls(tok.text) as seg}
        {#if seg.kind === "url"}
          <a
            class="card-link"
            href={seg.text}
            target="_blank"
            rel="noopener noreferrer"
            onpointerdown={(e) => e.stopPropagation()}
            onclick={(e) => e.stopPropagation()}
          >{seg.text}</a>
        {:else}
          {seg.text}
        {/if}
      {/each}
    {/if}
  {/each}
{/snippet}

<div
  class="board-card"
  class:selected
  class:editing
  class:has-ext-label={hasExtLabel}
  class:connect-target={connectTarget}
  class:v-filled={variant === "filled"}
  class:v-sticky={variant === "sticky"}
  class:v-outline={variant === "outline"}
  class:v-text={variant === "text"}
  class:sticky-light={isStickyLight}
  class:size-sm={textSize === "sm"}
  class:size-md={textSize === "md"}
  class:size-lg={textSize === "lg"}
  data-el-id={el.id}
  style={cardStyle}
>
  {#if editingLabel}
    <input
      class="card-ext-label-input"
      type="text"
      value={el.label ?? ""}
      placeholder="Card title"
      use:focusLabelInput
      onpointerdown={(e) => e.stopPropagation()}
      ondblclick={(e) => e.stopPropagation()}
      onblur={(e) => commitLabelInput(e.currentTarget)}
      onkeydown={onLabelKeydown}
    />
  {:else if el.label}
    <div
      class="card-ext-label"
      role="presentation"
      title="Double-click to edit title"
      ondblclick={(e) => {
        if (readOnly) return;
        e.stopPropagation();
        onStartLabelEdit?.(el.id);
      }}
    >
      {el.label}
    </div>
  {/if}
  {#if editing}
    <textarea
      class="card-editor"
      placeholder="Write…  (# title, - [ ] todo, **bold**)"
      use:focusEditor
      oninput={onInput}
      onblur={onBlur}
    ></textarea>
  {:else if blocks.length > 0}
    <div class="card-body">
      {#each blocks as block (block.lineIndex)}
        {#if block.kind === "empty"}
          <div class="blk-empty"></div>
        {:else if block.kind === "divider"}
          <hr class="blk-divider" />
        {:else if block.kind === "heading"}
          <div class={`blk-heading h${block.level}`}>
            {@render inlineText(block.text)}
          </div>
        {:else if block.kind === "checkbox"}
          <div class="blk-row blk-checkbox" class:checked={block.checked}>
            <button
              type="button"
              class="chk-box"
              class:checked={block.checked}
              aria-label={block.checked ? "Uncheck item" : "Check item"}
              aria-pressed={block.checked}
              disabled={readOnly}
              onpointerdown={(e) => e.stopPropagation()}
              ondblclick={(e) => e.stopPropagation()}
              onclick={(e) => handleCheckboxClick(e, block.lineIndex)}
            >
              {#if block.checked}
                <svg viewBox="0 0 12 12" aria-hidden="true">
                  <polyline points="2.2,6.2 4.8,8.8 9.8,3.2" />
                </svg>
              {/if}
            </button>
            <span class="chk-text">{@render inlineText(block.text)}</span>
          </div>
        {:else if block.kind === "bullet"}
          <div class="blk-row blk-bullet">
            <span class="bullet-dot" aria-hidden="true"></span>
            <span class="row-text">{@render inlineText(block.text)}</span>
          </div>
        {:else if block.kind === "numbered"}
          <div class="blk-row blk-numbered">
            <span class="num-marker">{block.marker}</span>
            <span class="row-text">{@render inlineText(block.text)}</span>
          </div>
        {:else if block.kind === "quote"}
          <div class="blk-quote">{@render inlineText(block.text)}</div>
        {:else}
          <div class="blk-para">{@render inlineText(block.text)}</div>
        {/if}
      {/each}
    </div>
  {:else}
    <div class="card-body placeholder">Double-click to edit</div>
  {/if}

  {#if !editing && !readOnly}
    <button
      type="button"
      class="card-edit-btn"
      title="Edit card (Enter)"
      aria-label="Edit card"
      onpointerdown={(e) => e.stopPropagation()}
      ondblclick={(e) => e.stopPropagation()}
      onclick={(e) => {
        e.stopPropagation();
        onStartEdit(el.id);
      }}
    >
      <svg viewBox="0 0 16 16" aria-hidden="true">
        <path d="M11.6 2.4a1.6 1.6 0 0 1 2.2 2.2L6.2 12.2l-3 .8.8-3 7.6-7.6Z" />
      </svg>
    </button>
  {/if}

  {#if soleSelected}
    {#each handles as h (h)}
      <div class={`resize-handle ${h}`} data-handle={h}></div>
    {/each}
    {#each SIDES as s (s)}
      <div class={`connect-handle ${s}`} data-connect={s} title="Drag to connect"></div>
    {/each}
  {/if}
</div>

<style>
  .board-card {
    position: absolute;
    padding: var(--pad);
    border-radius: 10px;
    font-size: 13.5px;
    line-height: 1.5;
    color: var(--text-primary);
    text-align: var(--text-align, left);
    overflow: visible;
    cursor: default;
    transition: box-shadow 120ms ease;
  }

  /* ---- variants ---- */
  .board-card.v-filled {
    background: var(--c-fill);
    border: calc(1.5px * var(--inv)) solid var(--c-border);
    box-shadow: var(--shadow-card);
  }

  .board-card.v-sticky {
    background: var(--c-sticky-fill);
    color: var(--c-sticky-text);
    border: calc(1px * var(--inv)) solid rgba(0, 0, 0, 0.08);
    border-radius: 6px;
    box-shadow: var(--shadow-card);
  }

  .board-card.v-outline {
    background: var(--bg-card);
    border: calc(1.5px * var(--inv)) solid var(--c-border);
    border-left: calc(4px * var(--inv)) solid var(--c-border);
    box-shadow: var(--shadow-xs);
  }

  .board-card.v-text {
    background: transparent;
    border: calc(1px * var(--inv)) dashed transparent;
    box-shadow: none;
  }

  .board-card.v-text:hover:not(.selected):not(.editing) {
    border-color: rgba(var(--ink-rgb), 0.16);
  }

  .board-card.size-sm {
    font-size: 12px;
    line-height: 1.45;
  }
  .board-card.size-md {
    font-size: 13.5px;
    line-height: 1.5;
  }
  .board-card.size-lg {
    font-size: 18px;
    line-height: 1.35;
    letter-spacing: -0.01em;
  }

  .board-card.selected {
    cursor: move;
    outline: calc(2px * var(--inv)) solid var(--accent-blue);
    outline-offset: calc(2px * var(--inv));
  }

  /* ---- external title above top-left border (Obsidian Canvas style) ---- */
  .card-ext-label,
  .card-ext-label-input {
    position: absolute;
    left: 0;
    bottom: calc(100% + 5px);
    max-width: 100%;
    font-size: 12px;
    font-weight: 500;
    line-height: 1.3;
    color: var(--text-muted);
    letter-spacing: 0.005em;
  }

  .card-ext-label {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    cursor: move;
    user-select: none;
    text-shadow: 0 0 6px var(--bg-canvas), 0 0 3px var(--bg-canvas);
    transition: color 120ms ease;
  }

  .board-card:hover .card-ext-label,
  .board-card.selected .card-ext-label {
    color: var(--text-secondary);
  }

  .card-ext-label-input {
    width: max(140px, 80%);
    padding: 1px 5px;
    margin-left: -5px;
    border-radius: 4px;
    border: calc(1px * var(--inv)) solid var(--accent-blue);
    background: var(--bg-surface);
    color: var(--text-primary);
    outline: none;
    font-family: inherit;
    user-select: text;
    z-index: 4;
  }

  .board-card.has-ext-label .connect-handle.top {
    top: calc(-32px * var(--inv));
  }

  .board-card.connect-target {
    outline: calc(2px * var(--inv)) dashed var(--accent-green);
    outline-offset: calc(2px * var(--inv));
  }

  /* ---- content ---- */
  .card-body {
    width: 100%;
    height: 100%;
    overflow-x: hidden;
    overflow-y: auto;
    scrollbar-width: none;
    display: flex;
    flex-direction: column;
    gap: 2px;
    overflow-wrap: anywhere;
  }

  .card-body.placeholder {
    color: var(--text-muted);
    justify-content: flex-start;
  }

  .sticky-light .card-body.placeholder {
    color: rgba(0, 0, 0, 0.42);
  }

  .blk-empty {
    height: 0.45em;
    flex-shrink: 0;
  }

  .blk-divider {
    width: 100%;
    border: none;
    border-top: 1px solid currentColor;
    opacity: 0.2;
    margin: 5px 0;
  }

  .blk-para {
    white-space: pre-wrap;
  }

  .blk-heading {
    font-weight: 700;
    letter-spacing: -0.015em;
    line-height: 1.25;
  }
  .blk-heading.h1 {
    font-size: 1.32em;
    margin-bottom: 2px;
  }
  .blk-heading.h2 {
    font-size: 1.16em;
  }
  .blk-heading.h3 {
    font-size: 1.04em;
    opacity: 0.92;
  }

  .blk-row {
    display: flex;
    align-items: flex-start;
    gap: 7px;
  }

  .row-text,
  .chk-text {
    flex: 1;
    min-width: 0;
    white-space: pre-wrap;
  }

  .bullet-dot {
    width: 5px;
    height: 5px;
    border-radius: 50%;
    background: currentColor;
    opacity: 0.65;
    margin-top: 0.56em;
    flex-shrink: 0;
  }

  .num-marker {
    opacity: 0.65;
    font-variant-numeric: tabular-nums;
    flex-shrink: 0;
  }

  .chk-box {
    flex-shrink: 0;
    width: 15px;
    height: 15px;
    margin-top: 0.18em;
    padding: 0;
    border-radius: 4px;
    border: 1.5px solid currentColor;
    background: transparent;
    opacity: 0.65;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    cursor: pointer;
    transition: opacity 100ms ease, background-color 100ms ease;
  }

  .chk-box:hover:not(:disabled) {
    opacity: 1;
  }

  .chk-box.checked {
    opacity: 1;
    background: var(--accent-blue);
    border-color: var(--accent-blue);
    color: #fff;
  }

  .sticky-light .chk-box.checked {
    background: var(--bg-card);
    border-color: #18181b;
    color: #fff;
  }

  .chk-box svg {
    width: 10px;
    height: 10px;
    fill: none;
    stroke: currentColor;
    stroke-width: 2.1;
    stroke-linecap: round;
    stroke-linejoin: round;
  }

  .blk-checkbox.checked .chk-text {
    opacity: 0.55;
    text-decoration: line-through;
  }

  .blk-quote {
    padding-left: 9px;
    border-left: 2.5px solid currentColor;
    opacity: 0.8;
    font-style: italic;
    white-space: pre-wrap;
  }

  .inline-code {
    font-family: var(--font-mono);
    font-size: 0.9em;
    padding: 1px 4px;
    border-radius: 4px;
    background: rgba(var(--ink-rgb), 0.1);
  }

  .sticky-light .inline-code {
    background: rgba(0, 0, 0, 0.09);
  }

  .card-link {
    color: #60a5fa;
    text-decoration: underline;
    text-underline-offset: 2px;
    cursor: pointer;
  }

  .sticky-light .card-link {
    color: #1d4ed8;
  }

  /* ---- editor ---- */
  .card-editor {
    display: block;
    width: 100%;
    height: 100%;
    margin: 0;
    padding: 0;
    border: none;
    outline: none;
    resize: none;
    background: transparent;
    color: inherit;
    font: inherit;
    line-height: inherit;
    letter-spacing: inherit;
    text-align: inherit;
    user-select: text;
    overflow: hidden;
  }

  .card-editor::placeholder {
    color: var(--text-muted);
    opacity: 0.7;
  }

  .sticky-light .card-editor::placeholder {
    color: rgba(0, 0, 0, 0.42);
  }

  /* ---- quick edit button ---- */
  .card-edit-btn {
    position: absolute;
    top: calc(6px * var(--inv));
    right: calc(6px * var(--inv));
    width: calc(22px * var(--inv));
    height: calc(22px * var(--inv));
    padding: 0;
    border-radius: calc(5px * var(--inv));
    display: inline-flex;
    align-items: center;
    justify-content: center;
    background: rgba(20, 20, 20, 0.65);
    color: #ececec;
    border: calc(1px * var(--inv)) solid rgba(var(--ink-rgb), 0.14);
    opacity: 0;
    pointer-events: none;
    cursor: pointer;
    transition: opacity 110ms ease, background-color 110ms ease;
    z-index: 2;
  }

  .board-card:hover .card-edit-btn,
  .board-card.selected .card-edit-btn {
    opacity: 0.85;
    pointer-events: auto;
  }

  .card-edit-btn:hover {
    opacity: 1 !important;
    background: rgba(20, 20, 20, 0.9);
  }

  .card-edit-btn svg {
    width: calc(12px * var(--inv));
    height: calc(12px * var(--inv));
    fill: none;
    stroke: currentColor;
    stroke-width: 1.5;
    stroke-linejoin: round;
  }

  /* ---- resize handles ---- */
  .resize-handle {
    position: absolute;
    pointer-events: auto;
    width: calc(11px * var(--inv));
    height: calc(11px * var(--inv));
    background: var(--bg-canvas);
    border: calc(1.5px * var(--inv)) solid var(--accent-blue);
    border-radius: calc(3px * var(--inv));
    z-index: 2;
  }

  .resize-handle.nw {
    left: calc(-6px * var(--inv));
    top: calc(-6px * var(--inv));
    cursor: nwse-resize;
  }
  .resize-handle.ne {
    right: calc(-6px * var(--inv));
    top: calc(-6px * var(--inv));
    cursor: nesw-resize;
  }
  .resize-handle.sw {
    left: calc(-6px * var(--inv));
    bottom: calc(-6px * var(--inv));
    cursor: nesw-resize;
  }
  .resize-handle.se {
    right: calc(-6px * var(--inv));
    bottom: calc(-6px * var(--inv));
    cursor: nwse-resize;
  }
  .resize-handle.w {
    left: calc(-5px * var(--inv));
    top: 50%;
    width: calc(7px * var(--inv));
    height: calc(20px * var(--inv));
    transform: translateY(-50%);
    border-radius: calc(4px * var(--inv));
    cursor: ew-resize;
  }
  .resize-handle.e {
    right: calc(-5px * var(--inv));
    top: 50%;
    width: calc(7px * var(--inv));
    height: calc(20px * var(--inv));
    transform: translateY(-50%);
    border-radius: calc(4px * var(--inv));
    cursor: ew-resize;
  }

  /* ---- connect handles ---- */
  .connect-handle {
    position: absolute;
    pointer-events: auto;
    width: calc(12px * var(--inv));
    height: calc(12px * var(--inv));
    border-radius: 50%;
    background: var(--accent-blue);
    border: calc(2px * var(--inv)) solid var(--bg-canvas);
    cursor: crosshair;
    z-index: 3;
  }

  .connect-handle.top {
    left: 50%;
    top: calc(-20px * var(--inv));
    transform: translateX(-50%);
  }
  .connect-handle.bottom {
    left: 50%;
    bottom: calc(-20px * var(--inv));
    transform: translateX(-50%);
  }
  .connect-handle.left {
    top: 50%;
    left: calc(-20px * var(--inv));
    transform: translateY(-50%);
  }
  .connect-handle.right {
    top: 50%;
    right: calc(-20px * var(--inv));
    transform: translateY(-50%);
  }
</style>
