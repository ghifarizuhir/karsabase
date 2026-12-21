<script lang="ts">
  import { onDestroy, tick } from "svelte";
  import Icon from "$lib/shared/Icon.svelte";
  import MermaidExpandModal from "$lib/features/editor/MermaidExpandModal.svelte";
  import { type CodeLanguage, type CodeProps } from "$lib/codeHighlight";
  import {
    detectMermaidDiagramType,
    getMermaidCanvasBg,
    renderMermaidIsolated,
    type MermaidRenderResult,
  } from "$lib/mermaid";
  import { themeState } from "$lib/settings.svelte";
  import CodeEditor from "$lib/features/editor/code/CodeEditor.svelte";
  import EditorFooterHint from "$lib/features/editor/code/EditorFooterHint.svelte";
  import LanguagePicker from "$lib/features/editor/code/LanguagePicker.svelte";
  import ZoomControls from "$lib/features/editor/code/ZoomControls.svelte";
  import { copyTextToClipboard } from "$lib/features/editor/code/clipboard";

  interface Props {
    text: string;
    title: string;
    focused: boolean;
    placeholder: string;
    onChangeText: (nextText: string) => void;
    onChangeProps: (patch: Partial<CodeProps>) => void;
    onFocus: () => void;
    onBlur: () => void;
    onKeydown: (e: KeyboardEvent) => void;
  }

  type ViewMode = "code" | "split" | "preview";

  const MERMAID_LANG: CodeLanguage = "mermaid";
  const ZOOM_STEP = 25;
  const ZOOM_MIN = 50;
  const ZOOM_MAX = 250;
  const RENDER_DEBOUNCE_MS = 260;

  let {
    text,
    title,
    focused,
    placeholder,
    onChangeText,
    onChangeProps,
    onFocus,
    onBlur,
    onKeydown,
  }: Props = $props();

  let editor = $state.raw<CodeEditor | null>(null);
  let picker: LanguagePicker | null = null;
  let viewMode = $state<ViewMode>("preview");
  let zoomMode = $state<"fit" | "manual">("fit");
  let zoomPercent = $state(100);

  let langMenuOpen = $state(false);
  let expanded = $state(false);
  let copied = $state(false);
  let copyTimer: ReturnType<typeof setTimeout> | null = null;

  let rendered = $state<MermaidRenderResult | null>(null);
  let renderError = $state<string | null>(null);
  let isRendering = $state(false);

  let renderTimer: ReturnType<typeof setTimeout> | null = null;
  let lastRenderKey = "";
  let latestReqId = 0;
  let currentBlobUrl: string | null = null;
  let destroyed = false;

  let diagramType = $derived(detectMermaidDiagramType(text));
  let lineCount = $derived(Math.max(1, text.split("\n").length));
  let canvasBg = $derived(getMermaidCanvasBg(themeState.resolved));

  function revokeCurrentBlob() {
    if (currentBlobUrl) {
      URL.revokeObjectURL(currentBlobUrl);
      currentBlobUrl = null;
    }
  }

  async function runRender(
    source: string,
    theme: typeof themeState.resolved
  ) {
    const trimmed = source.trim();
    if (!trimmed) {
      latestReqId++;
      revokeCurrentBlob();
      rendered = null;
      renderError = null;
      isRendering = false;
      return;
    }

    const reqId = ++latestReqId;
    isRendering = true;

    try {
      const result = await renderMermaidIsolated(trimmed, theme);
      if (destroyed || reqId !== latestReqId) {
        URL.revokeObjectURL(result.blobUrl);
        return;
      }
      revokeCurrentBlob();
      currentBlobUrl = result.blobUrl;
      rendered = result;
      renderError = null;
    } catch (err) {
      if (destroyed || reqId !== latestReqId) return;
      // Keep last valid diagram visible while reporting syntax error
      renderError =
        err instanceof Error ? err.message : "Invalid Mermaid syntax.";
    } finally {
      if (!destroyed && reqId === latestReqId) {
        isRendering = false;
      }
    }
  }

  $effect(() => {
    const source = text;
    const theme = themeState.resolved;
    const renderKey = `${theme}::${source}`;
    const isInitialOrThemeChange =
      lastRenderKey === "" || !lastRenderKey.startsWith(`${theme}::`);
    lastRenderKey = renderKey;

    if (renderTimer) {
      clearTimeout(renderTimer);
      renderTimer = null;
    }

    if (isInitialOrThemeChange) {
      void runRender(source, theme);
      return;
    }

    renderTimer = setTimeout(() => {
      renderTimer = null;
      void runRender(source, theme);
    }, RENDER_DEBOUNCE_MS);
  });

  onDestroy(() => {
    destroyed = true;
    if (copyTimer) clearTimeout(copyTimer);
    if (renderTimer) clearTimeout(renderTimer);
    revokeCurrentBlob();
  });

  export async function focus(toEnd = true) {
    if (viewMode === "preview") {
      viewMode = "split";
    }
    await tick();
    await editor?.focus(toEnd);
  }

  async function setViewMode(next: ViewMode) {
    viewMode = next;
    if (next === "code" || next === "split") {
      await tick();
      await editor?.focus(null);
    }
  }

  function zoomOut() {
    if (zoomMode === "fit") {
      zoomMode = "manual";
      zoomPercent = 75;
      return;
    }
    zoomPercent = Math.max(ZOOM_MIN, zoomPercent - ZOOM_STEP);
  }

  function zoomIn() {
    if (zoomMode === "fit") {
      zoomMode = "manual";
      zoomPercent = 125;
      return;
    }
    zoomPercent = Math.min(ZOOM_MAX, zoomPercent + ZOOM_STEP);
  }

  function toggleFitZoom() {
    if (zoomMode === "fit") {
      zoomMode = "manual";
      zoomPercent = 100;
    } else {
      zoomMode = "fit";
      zoomPercent = 100;
    }
  }

  function selectLanguage(langId: CodeLanguage) {
    onChangeProps({ language: langId === "plaintext" ? "" : langId });
  }

  async function copySource(e: MouseEvent) {
    e.stopPropagation();
    await copyTextToClipboard(text);
    copied = true;
    if (copyTimer) clearTimeout(copyTimer);
    copyTimer = setTimeout(() => {
      copied = false;
      copyTimer = null;
    }, 1600);
  }

  function handleEditorKeydown(e: KeyboardEvent) {
    if ((e.ctrlKey || e.metaKey) && e.shiftKey && e.key.toLowerCase() === "e") {
      e.preventDefault();
      e.stopPropagation();
      expanded = !expanded;
      return;
    }
    if (e.key === "Escape" && picker?.close()) {
      e.preventDefault();
      e.stopPropagation();
      return;
    }
    onKeydown(e);
  }
</script>

<div
  class={`mmd-card mode-${viewMode}`}
  class:is-focused={focused}
  class:menu-open={langMenuOpen}
  style={`--cb-font-size: 13px; --mmd-canvas-bg: ${canvasBg}; --cb-gutter-min: 36px; --cb-selection: rgba(255, 54, 112, 0.24);`}
>
  <div class="mmd-header">
    <div class="mmd-header-left">
      <LanguagePicker
        bind:this={picker}
        bind:open={langMenuOpen}
        language={MERMAID_LANG}
        label="Mermaid"
        variant="mermaid"
        onSelect={selectLanguage}
      />

      <span class="diagram-badge">{diagramType}</span>

      <input
        type="text"
        class="mmd-title-input"
        placeholder="Add label..."
        value={title}
        oninput={(e) =>
          onChangeProps({ title: (e.currentTarget as HTMLInputElement).value })
        }
        onkeydown={(e) => {
          if (e.key === "Enter") {
            e.preventDefault();
            void focus(true);
          }
        }}
      />
    </div>

    <div class="mmd-header-right">
      <div class="mode-switch" role="group" aria-label="Mermaid view mode">
        <button
          type="button"
          class="mode-btn"
          class:active={viewMode === "code"}
          title="Code view"
          onclick={() => void setViewMode("code")}
        >
          <Icon name="code" size={12} />
          <span>Code</span>
        </button>
        <button
          type="button"
          class="mode-btn"
          class:active={viewMode === "split"}
          title="Split view"
          onclick={() => void setViewMode("split")}
        >
          <Icon name="columns" size={12} />
          <span>Split</span>
        </button>
        <button
          type="button"
          class="mode-btn"
          class:active={viewMode === "preview"}
          title="Preview diagram"
          onclick={() => void setViewMode("preview")}
        >
          <Icon name="eye" size={12} />
          <span>Preview</span>
        </button>
      </div>

      <button
        type="button"
        class="cb-copy-btn"
        title="Expand diagram editor"
        onclick={(e) => {
          e.stopPropagation();
          expanded = true;
        }}
      >
        <Icon name="maximize" size={12} />
        <span>Expand</span>
      </button>

      <button
        type="button"
        class="cb-copy-btn"
        class:copied
        title="Copy Mermaid source"
        onclick={copySource}
      >
        {#if copied}
          <Icon name="check" size={13} />
          <span>Copied</span>
        {:else}
          <Icon name="copy" size={13} />
          <span>Copy</span>
        {/if}
      </button>
    </div>
  </div>

  <div class="mmd-body" class:split={viewMode === "split"}>
    {#if viewMode === "code" || viewMode === "split"}
      <div class="mmd-code-pane">
        <CodeEditor
          bind:this={editor}
          {text}
          language="mermaid"
          placeholder={placeholder || "flowchart LR\n    A --> B"}
          rows={lineCount}
          onInput={onChangeText}
          onKeydown={handleEditorKeydown}
          {onFocus}
          {onBlur}
        />
        {#if focused}
          <EditorFooterHint />
        {/if}
      </div>
    {/if}

    {#if viewMode === "preview" || viewMode === "split"}
      <!-- svelte-ignore a11y_no_static_element_interactions -->
      <div
        class="mmd-preview-pane"
        title={viewMode === "preview" ? "Double-click to expand" : undefined}
        ondblclick={() => {
          if (viewMode === "preview") expanded = true;
        }}
      >
        <div class="mmd-canvas" class:is-stale={Boolean(renderError && rendered)}>
          {#if rendered}
            <img
              class="mmd-img"
              class:is-fit={zoomMode === "fit"}
              src={rendered.blobUrl}
              alt={`${rendered.diagramType} Mermaid diagram`}
              draggable="false"
              style={zoomMode === "manual"
                ? `width: ${Math.round(rendered.width * (zoomPercent / 100))}px; height: auto;`
                : undefined}
            />
          {:else if isRendering}
            <div class="mmd-empty">Rendering diagram…</div>
          {:else if !text.trim()}
            <div class="mmd-empty">
              <span>Empty Mermaid diagram.</span>
              <button
                type="button"
                class="mmd-empty-btn"
                onclick={() => void setViewMode("split")}
              >
                Edit source
              </button>
            </div>
          {:else if renderError}
            <div class="mmd-empty is-err">
              <Icon name="alert-triangle" size={16} color="#f7768e" />
              <span>Could not render diagram</span>
            </div>
          {/if}
        </div>

        {#if rendered}
          <ZoomControls
            variant="inline"
            readout={zoomMode === "fit" ? "Fit" : `${zoomPercent}%`}
            readoutActive={zoomMode === "fit"}
            readoutTitle={zoomMode === "fit" ? "Reset to 100%" : "Fit to panel"}
            canZoomOut={!(zoomMode === "manual" && zoomPercent <= ZOOM_MIN)}
            canZoomIn={!(zoomMode === "manual" && zoomPercent >= ZOOM_MAX)}
            onZoomOut={zoomOut}
            onZoomIn={zoomIn}
            onReadoutClick={toggleFitZoom}
            ariaLabel="Diagram zoom"
          />
        {/if}

        {#if renderError}
          <div class="mmd-error-bar" role="status">
            <Icon name="alert-triangle" size={13} color="#f7768e" />
            <span class="mmd-error-text">{renderError}</span>
          </div>
        {/if}
      </div>
    {/if}
  </div>
</div>

{#if expanded}
  <MermaidExpandModal
    {text}
    {title}
    {diagramType}
    {canvasBg}
    {rendered}
    {renderError}
    {isRendering}
    {onChangeText}
    {onChangeProps}
    onClose={() => (expanded = false)}
  />
{/if}

<style>
  .mmd-card {
    --cb-bg: var(--code-bg);
    --cb-header: var(--code-header-bg);
    --cb-border: var(--code-border);
    --cb-border-focus: var(--code-border-focus);
    --cb-fg: var(--code-fg);
    --cb-gutter: var(--code-gutter);

    position: relative;
    margin: 8px 0;
    border-radius: 10px;
    background: var(--cb-bg);
    border: 1px solid var(--cb-border);
    overflow: visible;
    transition:
      border-color var(--dur-fast) var(--ease-out),
      background-color var(--dur-med) var(--ease-out),
      box-shadow var(--dur-fast) var(--ease-out);
  }

  .mmd-card.is-focused,
  .mmd-card.menu-open {
    border-color: var(--cb-border-focus);
    box-shadow: 0 0 0 1px var(--code-focus-ring);
  }

  .mmd-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    padding: 6px 10px;
    background: var(--cb-header);
    border-bottom: 1px solid rgba(var(--ink-rgb), 0.06);
    border-top-left-radius: inherit;
    border-top-right-radius: inherit;
    min-height: 36px;
    flex-wrap: wrap;
  }

  .mmd-header-left,
  .mmd-header-right {
    display: flex;
    align-items: center;
    gap: 6px;
    min-width: 0;
  }

  .mmd-header-left {
    flex: 1;
  }

  .diagram-badge {
    font-family: var(--font-mono);
    font-size: 11px;
    font-weight: 500;
    color: var(--text-muted);
    letter-spacing: 0.01em;
    flex-shrink: 0;
  }

  .mmd-title-input {
    flex: 1;
    min-width: 72px;
    max-width: 220px;
    height: 24px;
    padding: 0 6px;
    border: 0;
    border-radius: 5px;
    background: transparent;
    color: var(--text-secondary);
    font-family: var(--font-sans);
    font-size: 12px;
    outline: none;
  }

  .mmd-title-input::placeholder {
    color: var(--cb-gutter);
    opacity: 0.8;
  }

  .mmd-title-input:focus {
    background: rgba(var(--ink-rgb), 0.05);
    color: var(--cb-fg);
  }

  .mode-switch {
    display: inline-flex;
    align-items: center;
    padding: 2px;
    border-radius: 7px;
    background: rgba(0, 0, 0, 0.28);
    border: 1px solid rgba(var(--ink-rgb), 0.07);
  }

  .mode-btn {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    height: 21px;
    padding: 0 7px;
    border: 0;
    border-radius: 5px;
    background: transparent;
    color: var(--cb-gutter);
    font-size: 11px;
    font-weight: 500;
    cursor: pointer;
    transition:
      background-color var(--dur-fast) var(--ease-out),
      color var(--dur-fast) var(--ease-out);
  }

  .mode-btn:hover {
    color: var(--cb-fg);
  }

  .mode-btn.active {
    background: rgba(var(--ink-rgb), 0.12);
    color: var(--cb-fg);
  }

  .cb-copy-btn {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    height: 24px;
    padding: 0 8px;
    border-radius: 6px;
    border: 1px solid rgba(var(--ink-rgb), 0.08);
    background: rgba(var(--ink-rgb), 0.04);
    color: var(--cb-fg);
    font-size: 11.5px;
    cursor: pointer;
    transition:
      background-color var(--dur-fast) var(--ease-out),
      border-color var(--dur-fast) var(--ease-out),
      color var(--dur-fast) var(--ease-out);
  }

  .cb-copy-btn:hover {
    background: rgba(var(--ink-rgb), 0.09);
  }

  .cb-copy-btn.copied {
    color: #9ece6a;
    border-color: rgba(158, 206, 106, 0.4);
  }

  /* Main body layout */
  .mmd-body {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    border-bottom-left-radius: inherit;
    border-bottom-right-radius: inherit;
    overflow: hidden;
  }

  .mmd-body.split {
    grid-template-columns: minmax(220px, 0.92fr) minmax(240px, 1.08fr);
  }

  .mmd-code-pane {
    min-width: 0;
    display: flex;
    flex-direction: column;
  }

  .mmd-body.split .mmd-code-pane {
    border-right: 1px solid rgba(var(--ink-rgb), 0.07);
  }

  /* Preview Canvas */
  .mmd-preview-pane {
    position: relative;
    min-width: 0;
    background: var(--mmd-canvas-bg);
    display: flex;
    flex-direction: column;
  }

  .mmd-canvas {
    min-height: 140px;
    padding: 20px 18px 40px;
    overflow: auto;
    display: flex;
    align-items: center;
    justify-content: center;
    transition: opacity var(--dur-fast) var(--ease-out);
  }

  .mmd-canvas.is-stale {
    opacity: 0.65;
  }

  .mmd-img {
    display: block;
    flex-shrink: 0;
    user-select: none;
  }

  .mmd-img.is-fit {
    width: auto;
    max-width: 100%;
    height: auto;
  }

  .mmd-empty {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    color: var(--cb-gutter);
    font-size: 12.5px;
    user-select: none;
  }

  .mmd-empty.is-err {
    color: #f7768e;
  }

  .mmd-empty-btn {
    padding: 4px 9px;
    border-radius: 6px;
    border: 1px solid rgba(var(--ink-rgb), 0.12);
    background: rgba(var(--ink-rgb), 0.06);
    color: var(--cb-fg);
    font-size: 11.5px;
    cursor: pointer;
  }

  .mmd-empty-btn:hover {
    background: rgba(var(--ink-rgb), 0.12);
  }

  .mmd-error-bar {
    display: flex;
    align-items: center;
    gap: 7px;
    padding: 6px 12px;
    background: rgba(247, 118, 142, 0.1);
    border-top: 1px solid rgba(247, 118, 142, 0.25);
    color: #fda4af;
    font-family: var(--font-mono);
    font-size: 11.5px;
    line-height: 1.4;
  }

  .mmd-error-text {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  @media (max-width: 760px) {
    .mmd-body.split {
      grid-template-columns: minmax(0, 1fr);
    }

    .mmd-body.split .mmd-code-pane {
      border-right: 0;
      border-bottom: 1px solid rgba(var(--ink-rgb), 0.07);
    }
  }

  .mmd-code-pane :global(.code-body-inner) {
    align-items: stretch;
    flex: 1;
  }

  .mmd-preview-pane:hover :global(.zoom-bar),
  .mmd-card.is-focused :global(.zoom-bar),
  .mmd-card :global(.zoom-bar:focus-within) {
    opacity: 1;
  }
</style>
