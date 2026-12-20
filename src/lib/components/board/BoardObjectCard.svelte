<script lang="ts">
  import { onDestroy } from "svelte";
  import Icon, { iconNameForTypeKey } from "$lib/components/Icon.svelte";
  import {
    displayObjectEmoji,
    parseBlockPlainText,
    parseBlockProps,
    parseBlockSpans,
    parseInlineMarkdown,
    parseTableProps,
    typeColorForKey,
    type Block,
    type ContentSpan,
    type MentionSpan,
    type ObjectDetail,
    type ObjectSummary,
    type ObjectType,
  } from "$lib/workspace";
  import { appSettings } from "$lib/settings.svelte";
  import { renderMermaidIsolated } from "$lib/mermaid";
  import { colorById, type ObjectRefElement } from "$lib/board/elements";
  import { SIDES, type Rect, type ResizeHandle } from "$lib/board/geometry";

  interface Props {
    el: ObjectRefElement;
    rect: Rect;
    obj: ObjectSummary | null;
    objType: ObjectType | null;
    detail?: ObjectDetail | null;
    loading?: boolean;
    selected: boolean;
    soleSelected: boolean;
    connectTarget: boolean;
    handles: ResizeHandle[];
    onOpen: (objectId: string) => void;
  }

  let {
    el,
    rect,
    obj,
    objType,
    detail = null,
    loading = false,
    selected,
    soleSelected,
    connectTarget,
    handles,
    onOpen,
  }: Props = $props();

  const MAX_PREVIEW_BLOCKS = 24;

  const color = $derived(colorById(el.color));
  const typeColor = $derived(typeColorForKey(objType?.key));
  const emoji = $derived(obj ? displayObjectEmoji(obj.icon) : null);
  const accent = $derived(el.color && el.color !== "default" ? color.border : typeColor);
  const isBoardObj = $derived(objType?.layout === "board");

  interface PreviewBlock {
    id: string;
    type: string;
    spans: ContentSpan[];
    text: string;
    checked: boolean;
    language: string;
    numIndex: number;
    table: { headers: string[]; rows: string[][] } | null;
  }

  const previewBlocks = $derived.by<PreviewBlock[]>(() => {
    if (!detail || isBoardObj) return [];
    const sorted = [...detail.blocks].sort((a, b) => a.position - b.position);
    const out: PreviewBlock[] = [];
    let num = 0;
    for (const b of sorted) {
      if (out.length >= MAX_PREVIEW_BLOCKS) break;
      const props = parseBlockProps(b.props_json);
      const text = parseBlockPlainText(b.content_json);
      if (b.block_type !== "numbered_list") num = 0;
      else num++;
      const language =
        typeof props.language === "string" ? props.language.trim().toLowerCase() : "";
      if (b.block_type === "paragraph" && !text.trim()) {
        // Keep a single spacer only when between real blocks.
        if (out.length === 0 || out[out.length - 1].type === "spacer") continue;
        out.push({
          id: b.id,
          type: "spacer",
          spans: [],
          text: "",
          checked: false,
          language: "",
          numIndex: 0,
          table: null,
        });
        continue;
      }
      out.push({
        id: b.id,
        type: b.block_type,
        spans: parseBlockSpans(b.content_json),
        text,
        checked: props.checked === true,
        language,
        numIndex: num,
        table: b.block_type === "table" ? parseTableProps(props) : null,
      });
    }
    while (out.length > 0 && out[out.length - 1].type === "spacer") out.pop();
    return out;
  });

  // Render Mermaid diagrams as safe isolated blob-URL thumbnails.
  let mermaidUrls = $state<Record<string, string>>({});
  const mermaidKeys = new Map<string, string>();

  $effect(() => {
    const theme = appSettings.codeTheme;
    const mode = appSettings.mermaidThemeMode;
    const curve = appSettings.mermaidCurve;
    const lineHops = appSettings.mermaidLineHops;
    const activeIds = new Set<string>();

    for (const blk of previewBlocks) {
      if (blk.type !== "code" || blk.language !== "mermaid" || !blk.text.trim()) continue;
      activeIds.add(blk.id);
      const sig = `${theme}|${mode}|${curve}|${String(lineHops)}|${blk.text.trim()}`;
      if (mermaidKeys.get(blk.id) === sig) continue;
      mermaidKeys.set(blk.id, sig);
      const blockId = blk.id;
      const src = blk.text.trim();
      renderMermaidIsolated(src, theme, { themeMode: mode, curve, lineHops })
        .then((res) => {
          if (mermaidKeys.get(blockId) !== sig) {
            URL.revokeObjectURL(res.blobUrl);
            return;
          }
          const prev = mermaidUrls[blockId];
          mermaidUrls = { ...mermaidUrls, [blockId]: res.blobUrl };
          if (prev && prev !== res.blobUrl) URL.revokeObjectURL(prev);
        })
        .catch(() => {
          if (mermaidKeys.get(blockId) !== sig) return;
          const prev = mermaidUrls[blockId];
          if (prev) {
            const next = { ...mermaidUrls };
            delete next[blockId];
            mermaidUrls = next;
            URL.revokeObjectURL(prev);
          }
        });
    }

    // Drop stale thumbnails when blocks are removed or updated.
    for (const id of [...mermaidKeys.keys()]) {
      if (activeIds.has(id)) continue;
      mermaidKeys.delete(id);
      const prev = mermaidUrls[id];
      if (prev) {
        const next = { ...mermaidUrls };
        delete next[id];
        mermaidUrls = next;
        URL.revokeObjectURL(prev);
      }
    }
  });

  onDestroy(() => {
    for (const url of Object.values(mermaidUrls)) {
      URL.revokeObjectURL(url);
    }
    mermaidKeys.clear();
  });

  const hasCover = $derived(Boolean(detail?.cover && !isBoardObj && obj));

  const cardStyle = $derived(
    [
      `left:${rect.x}px`,
      `top:${rect.y}px`,
      `width:${rect.w}px`,
      `height:${rect.h}px`,
      `--c-fill:${el.color && el.color !== "default" ? color.fill : "var(--bg-card)"}`,
      `--c-border:${el.color && el.color !== "default" ? color.border : "rgba(var(--ink-rgb), 0.14)"}`,
      `--c-accent:${accent}`,
    ].join(";")
  );

  function codeSnippet(src: string): string {
    const lines = src.split("\n");
    return lines.length > 6 ? `${lines.slice(0, 6).join("\n")}\n…` : src;
  }

  function isMentionSpan(span: ContentSpan): span is MentionSpan {
    return "type" in span && span.type === "mention";
  }

  function blockKey(b: Block | PreviewBlock): string {
    return b.id;
  }
</script>

{#snippet inlineSpans(spans: ContentSpan[])}
  {#each spans as span}
    {#if isMentionSpan(span)}
      <span class="pv-mention">@{span.label}</span>
    {:else}
      {#each parseInlineMarkdown(span.text) as tok}
        {#if tok.kind === "code"}
          <code class="pv-inline-code">{tok.text}</code>
        {:else if tok.kind === "bold"}
          <strong>{tok.text}</strong>
        {:else if tok.kind === "italic"}
          <em>{tok.text}</em>
        {:else if tok.kind === "strike"}
          <s>{tok.text}</s>
        {:else}
          {tok.text}
        {/if}
      {/each}
    {/if}
  {/each}
{/snippet}

<div
  class="board-obj-card"
  class:selected
  class:missing={!obj}
  class:connect-target={connectTarget}
  data-el-id={el.id}
  style={cardStyle}
>
  <div class="obj-ext-label" title={obj ? obj.title.trim() || "Untitled" : "Missing object"}>
    {#if obj}
      {obj.title.trim() || "Untitled"}
    {:else}
      Missing object
    {/if}
  </div>

  <div class="obj-inner">
    {#if hasCover}
      <div class="obj-cover" style={`background:${detail?.cover};`}></div>
    {/if}

    <div class="obj-header">
      {#if obj}
        <span class="obj-icon">
          {#if emoji}
            <span class="obj-emoji">{emoji}</span>
          {:else}
            <Icon name={iconNameForTypeKey(objType?.key)} size={13} color={typeColor} />
          {/if}
        </span>
        <span class="obj-type">{objType?.name ?? "Object"}</span>
        {#if obj.folder_path}
          <span class="obj-sep">·</span>
          <span class="obj-folder">{obj.folder_path}</span>
        {/if}
      {:else}
        <span class="obj-type missing-label">Missing object</span>
      {/if}
    </div>

    <div class="obj-preview-body">
      {#if !obj}
        <div class="obj-empty-state">Archived or deleted</div>
      {:else if isBoardObj}
        <div class="obj-empty-state">Board canvas · Double-click to open</div>
      {:else if loading && !detail}
        <div class="pv-skeleton" aria-hidden="true">
          <span style="width:72%"></span>
          <span style="width:94%"></span>
          <span style="width:60%"></span>
        </div>
      {:else if previewBlocks.length > 0}
        <div class="pv-blocks">
          {#each previewBlocks as blk (blockKey(blk))}
            {#if blk.type === "spacer"}
              <div class="pv-spacer"></div>
            {:else if blk.type === "divider"}
              <hr class="pv-divider" />
            {:else if blk.type === "heading_1"}
              <div class="pv-h pv-h1">{@render inlineSpans(blk.spans)}</div>
            {:else if blk.type === "heading_2"}
              <div class="pv-h pv-h2">{@render inlineSpans(blk.spans)}</div>
            {:else if blk.type === "heading_3"}
              <div class="pv-h pv-h3">{@render inlineSpans(blk.spans)}</div>
            {:else if blk.type === "todo"}
              <div class="pv-row" class:checked={blk.checked}>
                <span class="pv-chk" class:checked={blk.checked} aria-hidden="true">
                  {#if blk.checked}
                    <svg viewBox="0 0 12 12"><polyline points="2.2,6.2 4.8,8.8 9.8,3.2" /></svg>
                  {/if}
                </span>
                <span class="pv-row-text">{@render inlineSpans(blk.spans)}</span>
              </div>
            {:else if blk.type === "bullet_list"}
              <div class="pv-row">
                <span class="pv-dot" aria-hidden="true"></span>
                <span class="pv-row-text">{@render inlineSpans(blk.spans)}</span>
              </div>
            {:else if blk.type === "numbered_list"}
              <div class="pv-row">
                <span class="pv-num">{blk.numIndex}.</span>
                <span class="pv-row-text">{@render inlineSpans(blk.spans)}</span>
              </div>
            {:else if blk.type === "quote"}
              <div class="pv-quote">{@render inlineSpans(blk.spans)}</div>
            {:else if blk.type === "code"}
              {#if blk.language === "mermaid" && mermaidUrls[blk.id]}
                <div class="pv-mermaid">
                  <span class="pv-lang-badge">mermaid</span>
                  <img src={mermaidUrls[blk.id]} alt="Mermaid diagram preview" draggable="false" />
                </div>
              {:else}
                <div class="pv-code">
                  {#if blk.language}
                    <span class="pv-lang-badge">{blk.language}</span>
                  {/if}
                  <pre>{codeSnippet(blk.text)}</pre>
                </div>
              {/if}
            {:else if blk.type === "table" && blk.table}
              <table class="pv-table">
                <thead>
                  <tr>
                    {#each blk.table.headers.slice(0, 4) as h}
                      <th>{h}</th>
                    {/each}
                  </tr>
                </thead>
                <tbody>
                  {#each blk.table.rows.slice(0, 4) as row}
                    <tr>
                      {#each row.slice(0, 4) as cell}
                        <td>{cell}</td>
                      {/each}
                    </tr>
                  {/each}
                </tbody>
              </table>
            {:else}
              <div class="pv-para">{@render inlineSpans(blk.spans)}</div>
            {/if}
          {/each}
        </div>
      {:else}
        <div class="obj-empty-state">Empty note · Double-click to open</div>
      {/if}
    </div>
  </div>

  {#if obj}
    <button
      type="button"
      class="obj-open-btn"
      title={`Open ${obj.title.trim() || "object"} (double-click)`}
      aria-label={`Open ${obj.title.trim() || "object"}`}
      onpointerdown={(e) => e.stopPropagation()}
      ondblclick={(e) => e.stopPropagation()}
      onclick={(e) => {
        e.stopPropagation();
        onOpen(obj.id);
      }}
    >
      <svg viewBox="0 0 14 14" aria-hidden="true">
        <path d="M5.5 3.5h5v5M10.5 3.5 4 10" />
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
  .board-obj-card {
    position: absolute;
    border-radius: 10px;
    background: var(--c-fill);
    border: calc(1.5px * var(--inv)) solid var(--c-border);
    border-left: calc(3.5px * var(--inv)) solid var(--c-accent);
    box-shadow: var(--shadow-card);
    overflow: visible;
    cursor: default;
  }

  .board-obj-card.selected {
    cursor: move;
    outline: calc(2px * var(--inv)) solid var(--accent-blue);
    outline-offset: calc(2px * var(--inv));
  }

  /* ---- external object title above top-left border (Obsidian Canvas style) ---- */
  .obj-ext-label {
    position: absolute;
    left: 0;
    bottom: calc(100% + 5px);
    max-width: 100%;
    font-size: 12px;
    font-weight: 500;
    line-height: 1.3;
    color: var(--text-muted);
    letter-spacing: 0.005em;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    cursor: move;
    user-select: none;
    text-shadow: 0 0 6px var(--bg-canvas), 0 0 3px var(--bg-canvas);
    transition: color 120ms ease;
  }

  .board-obj-card:hover .obj-ext-label,
  .board-obj-card.selected .obj-ext-label {
    color: var(--text-secondary);
  }

  .board-obj-card.connect-target {
    outline: calc(2px * var(--inv)) dashed var(--accent-green);
    outline-offset: calc(2px * var(--inv));
  }

  .board-obj-card.missing {
    border-style: dashed;
    border-left-style: dashed;
    opacity: 0.72;
  }

  .obj-inner {
    width: 100%;
    height: 100%;
    display: flex;
    flex-direction: column;
    overflow: hidden;
    border-radius: 8px;
  }

  .obj-cover {
    height: 22px;
    flex-shrink: 0;
    opacity: 0.9;
  }

  .obj-header {
    display: flex;
    align-items: center;
    gap: 5px;
    min-width: 0;
    padding: 6px 28px 6px 10px;
    font-size: 11px;
    color: var(--text-secondary);
    border-bottom: 1px solid rgba(var(--ink-rgb), 0.07);
    background: rgba(var(--ink-rgb), 0.02);
    flex-shrink: 0;
  }

  .obj-icon {
    display: inline-flex;
    align-items: center;
    flex-shrink: 0;
  }

  .obj-emoji {
    font-size: 12px;
    line-height: 1;
  }

  .obj-type {
    font-weight: 600;
    letter-spacing: 0.01em;
    flex-shrink: 0;
  }

  .missing-label {
    color: #f87171;
  }

  .obj-sep {
    opacity: 0.45;
    flex-shrink: 0;
  }

  .obj-folder {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    opacity: 0.72;
  }

  /* ---- live document preview ---- */
  .obj-preview-body {
    position: relative;
    flex: 1;
    min-height: 0;
    padding: 8px 10px 12px;
    overflow: hidden;
    font-size: 12px;
    line-height: 1.45;
    color: var(--text-primary);
    -webkit-mask-image: linear-gradient(to bottom, #000 0, #000 calc(100% - 18px), transparent 100%);
    mask-image: linear-gradient(to bottom, #000 0, #000 calc(100% - 18px), transparent 100%);
  }

  .obj-empty-state {
    font-size: 11.5px;
    color: var(--text-muted);
    padding-top: 2px;
  }

  .pv-skeleton {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding-top: 3px;
  }

  .pv-skeleton span {
    height: 8px;
    border-radius: 4px;
    background: rgba(var(--ink-rgb), 0.07);
    animation: pv-pulse 1.2s ease-in-out infinite alternate;
  }

  @keyframes pv-pulse {
    from { opacity: 0.45; }
    to { opacity: 0.9; }
  }

  .pv-blocks {
    display: flex;
    flex-direction: column;
    gap: 3px;
    overflow-wrap: anywhere;
  }

  .pv-spacer {
    height: 4px;
    flex-shrink: 0;
  }

  .pv-divider {
    border: none;
    border-top: 1px solid rgba(var(--ink-rgb), 0.12);
    margin: 4px 0;
  }

  .pv-h {
    font-weight: 700;
    line-height: 1.25;
    letter-spacing: -0.015em;
    color: var(--text-primary);
  }
  .pv-h1 { font-size: 14.5px; margin-top: 1px; }
  .pv-h2 { font-size: 13px; margin-top: 2px; }
  .pv-h3 { font-size: 12px; margin-top: 2px; color: var(--text-secondary); }

  .pv-para {
    white-space: pre-wrap;
    color: var(--text-primary);
    opacity: 0.9;
  }

  .pv-row {
    display: flex;
    align-items: flex-start;
    gap: 6px;
    color: var(--text-primary);
    opacity: 0.9;
  }

  .pv-row.checked .pv-row-text {
    opacity: 0.52;
    text-decoration: line-through;
  }

  .pv-row-text {
    flex: 1;
    min-width: 0;
  }

  .pv-chk {
    width: 11px;
    height: 11px;
    margin-top: 3px;
    border-radius: 3px;
    border: 1.3px solid rgba(var(--ink-rgb), 0.35);
    display: inline-flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
  }

  .pv-chk.checked {
    background: var(--accent-blue);
    border-color: var(--accent-blue);
  }

  .pv-chk svg {
    width: 8px;
    height: 8px;
    fill: none;
    stroke: #fff;
    stroke-width: 2;
    stroke-linecap: round;
    stroke-linejoin: round;
  }

  .pv-dot {
    width: 4px;
    height: 4px;
    margin-top: 7px;
    border-radius: 50%;
    background: currentColor;
    opacity: 0.65;
    flex-shrink: 0;
  }

  .pv-num {
    font-size: 11px;
    color: var(--text-muted);
    font-variant-numeric: tabular-nums;
    flex-shrink: 0;
  }

  .pv-quote {
    padding: 3px 7px;
    border-left: 2.5px solid var(--c-accent);
    background: rgba(var(--ink-rgb), 0.04);
    border-radius: 0 4px 4px 0;
    color: var(--text-secondary);
    font-style: italic;
  }

  .pv-code {
    position: relative;
    padding: 6px 7px;
    border-radius: 5px;
    background: var(--bg-input);
    border: 1px solid rgba(var(--ink-rgb), 0.08);
    overflow: hidden;
  }

  .pv-code pre {
    margin: 0;
    font-family: var(--font-mono);
    font-size: 10px;
    line-height: 1.38;
    color: var(--text-primary);
    white-space: pre-wrap;
    overflow: hidden;
  }

  .pv-mermaid {
    position: relative;
    padding: 4px;
    border-radius: 5px;
    background: rgba(var(--ink-rgb), 0.04);
    border: 1px solid rgba(var(--ink-rgb), 0.08);
    display: flex;
    align-items: center;
    justify-content: center;
    overflow: hidden;
  }

  .pv-mermaid img {
    display: block;
    max-width: 100%;
    max-height: 140px;
    object-fit: contain;
    pointer-events: none;
  }

  .pv-lang-badge {
    position: absolute;
    top: 3px;
    right: 4px;
    font-family: var(--font-mono);
    font-size: 8.5px;
    text-transform: uppercase;
    letter-spacing: 0.04em;
    color: var(--text-muted);
    background: var(--bg-surface);
    padding: 1px 4px;
    border-radius: 3px;
  }

  .pv-table {
    width: 100%;
    border-collapse: collapse;
    font-size: 10px;
    margin: 2px 0;
  }

  .pv-table th,
  .pv-table td {
    border: 1px solid rgba(var(--ink-rgb), 0.12);
    padding: 2px 4px;
    text-align: left;
    max-width: 80px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .pv-table th {
    background: rgba(var(--ink-rgb), 0.06);
    font-weight: 600;
  }

  .pv-inline-code {
    font-family: var(--font-mono);
    font-size: 0.9em;
    padding: 0 3px;
    border-radius: 3px;
    background: var(--inline-code-bg);
    color: var(--inline-code-color);
  }

  .pv-mention {
    padding: 0 3px;
    border-radius: 3px;
    background: var(--mention-bg);
    color: var(--mention-color);
    font-weight: 500;
  }

  .obj-open-btn {
    position: absolute;
    top: calc(5px * var(--inv));
    right: calc(5px * var(--inv));
    width: calc(20px * var(--inv));
    height: calc(20px * var(--inv));
    padding: 0;
    border-radius: calc(5px * var(--inv));
    display: inline-flex;
    align-items: center;
    justify-content: center;
    background: rgba(var(--ink-rgb), 0.06);
    color: var(--text-secondary);
    border: calc(1px * var(--inv)) solid rgba(var(--ink-rgb), 0.12);
    opacity: 0;
    pointer-events: none;
    cursor: pointer;
    transition: opacity 110ms ease, background-color 110ms ease, color 110ms ease;
    z-index: 2;
  }

  .board-obj-card:hover .obj-open-btn,
  .board-obj-card.selected .obj-open-btn {
    opacity: 0.9;
    pointer-events: auto;
  }

  .obj-open-btn:hover {
    opacity: 1 !important;
    background: rgba(var(--ink-rgb), 0.14);
    color: var(--text-primary);
  }

  .obj-open-btn svg {
    width: calc(11px * var(--inv));
    height: calc(11px * var(--inv));
    fill: none;
    stroke: currentColor;
    stroke-width: 1.6;
    stroke-linecap: round;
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
    top: calc(-32px * var(--inv));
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
