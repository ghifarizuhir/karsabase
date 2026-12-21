<script lang="ts">
  import { onDestroy, onMount, tick } from "svelte";
  import { fade, fly } from "svelte/transition";
  import { cubicOut } from "svelte/easing";
  import Icon from "$lib/shared/Icon.svelte";
  import LanguageIcon from "$lib/shared/LanguageIcon.svelte";
  import { type CodeProps } from "$lib/codeHighlight";
  import {
    copyMermaidPng,
    copyMermaidSvg,
    downloadMermaidPng,
    downloadMermaidSvg,
    type MermaidRenderResult,
  } from "$lib/mermaid";
  import {
    MERMAID_TEMPLATES,
    MERMAID_TEMPLATE_CATEGORIES,
    type MermaidTemplate,
  } from "$lib/mermaidTemplates";
  import { appSettings, updateSettings } from "$lib/settings.svelte";
  import CodeEditor from "$lib/features/editor/code/CodeEditor.svelte";
  import ZoomControls from "$lib/features/editor/code/ZoomControls.svelte";
  import { copyTextToClipboard } from "$lib/features/editor/code/clipboard";
  import { createPanZoom } from "$lib/features/editor/code/usePanZoom.svelte";

  interface Props {
    text: string;
    title: string;
    diagramType: string;
    canvasBg: string;
    rendered: MermaidRenderResult | null;
    renderError: string | null;
    isRendering: boolean;
    onChangeText: (nextText: string) => void;
    onChangeProps: (patch: Partial<CodeProps>) => void;
    onClose: () => void;
  }

  type ViewMode = "code" | "split" | "preview";

  const ZOOM_MIN = 0.2;
  const ZOOM_MAX = 4;
  const DEFAULT_SPLIT_PCT = 38;
  const SPLIT_MIN_PCT = 22;
  const SPLIT_MAX_PCT = 74;

  let {
    text,
    title,
    diagramType,
    canvasBg,
    rendered,
    renderError,
    isRendering,
    onChangeText,
    onChangeProps,
    onClose,
  }: Props = $props();

  let viewMode = $state<ViewMode>("split");
  let splitPct = $state(appSettings.mermaidSplitPct || DEFAULT_SPLIT_PCT);
  let isResizing = $state(false);

  let bodyEl: HTMLDivElement | null = $state(null);
  let editor = $state.raw<CodeEditor | null>(null);

  let copied = $state(false);
  let copyTimer: ReturnType<typeof setTimeout> | null = null;
  let exportMenuOpen = $state(false);
  let templateMenuOpen = $state(false);
  let templateQuery = $state("");
  let templateSearchEl: HTMLInputElement | null = $state(null);
  let pendingTemplate = $state<MermaidTemplate | null>(null);
  let exporting = $state(false);
  let exportNotice = $state<{ kind: "ok" | "err"; text: string } | null>(null);
  let noticeTimer: ReturnType<typeof setTimeout> | null = null;

  const panZoom = createPanZoom(() =>
    rendered ? { width: rendered.width, height: rendered.height } : null
  );

  let groupedTemplates = $derived.by(() => {
    const q = templateQuery.trim().toLowerCase();
    const filtered = !q
      ? MERMAID_TEMPLATES
      : MERMAID_TEMPLATES.filter(
          (t) =>
            t.label.toLowerCase().includes(q) ||
            t.category.toLowerCase().includes(q) ||
            t.description.toLowerCase().includes(q) ||
            t.id.toLowerCase().includes(q)
        );
    return MERMAID_TEMPLATE_CATEGORIES.map((category) => ({
      category,
      items: filtered.filter((t) => t.category === category),
    })).filter((group) => group.items.length > 0);
  });

  let lineCount = $derived(Math.max(1, text.split("\n").length));

  function portal(node: HTMLElement) {
    document.body.appendChild(node);
    return {
      destroy() {
        node.remove();
      },
    };
  }

  onMount(() => {
    void tick().then(() => {
      if (viewMode === "split" || viewMode === "code") {
        void editor?.focus(null);
      }
    });
  });

  onDestroy(() => {
    if (copyTimer) clearTimeout(copyTimer);
    if (noticeTimer) clearTimeout(noticeTimer);
  });

  function showNotice(kind: "ok" | "err", text: string) {
    exportNotice = { kind, text };
    if (noticeTimer) clearTimeout(noticeTimer);
    noticeTimer = setTimeout(() => {
      exportNotice = null;
      noticeTimer = null;
    }, 2400);
  }

  async function runExport(
    action: "svg-dl" | "png-dl" | "png-trans-dl" | "svg-copy" | "png-copy"
  ) {
    if (!rendered || exporting) return;
    exportMenuOpen = false;
    exporting = true;
    try {
      if (action === "svg-dl") {
        const name = downloadMermaidSvg(rendered, title);
        showNotice("ok", `Downloaded ${name}`);
      } else if (action === "png-dl") {
        const name = await downloadMermaidPng(rendered, title, {
          scale: 2,
          background: canvasBg,
          padding: 24,
        });
        showNotice("ok", `Downloaded ${name}`);
      } else if (action === "png-trans-dl") {
        const name = await downloadMermaidPng(rendered, title, {
          scale: 2,
          background: null,
          padding: 20,
        });
        showNotice("ok", `Downloaded ${name}`);
      } else if (action === "svg-copy") {
        await copyMermaidSvg(rendered);
        showNotice("ok", "Copied SVG to clipboard");
      } else if (action === "png-copy") {
        await copyMermaidPng(rendered, {
          scale: 2,
          background: canvasBg,
          padding: 24,
        });
        showNotice("ok", "Copied PNG to clipboard");
      }
    } catch (err) {
      showNotice(
        "err",
        err instanceof Error ? err.message : "Export failed."
      );
    } finally {
      exporting = false;
    }
  }

  function closeTemplateMenu() {
    templateMenuOpen = false;
    templateQuery = "";
    pendingTemplate = null;
  }

  async function toggleTemplateMenu(e: MouseEvent) {
    e.stopPropagation();
    exportMenuOpen = false;
    if (templateMenuOpen) {
      closeTemplateMenu();
      return;
    }
    templateMenuOpen = true;
    templateQuery = "";
    pendingTemplate = null;
    await tick();
    templateSearchEl?.focus();
  }

  function applyTemplateNow(tpl: MermaidTemplate) {
    onChangeText(tpl.code);
    closeTemplateMenu();
    panZoom.resetView();
    if (viewMode === "preview") {
      viewMode = "split";
    }
    showNotice("ok", `Inserted ${tpl.label} template`);
  }

  function selectTemplate(tpl: MermaidTemplate) {
    if (!text.trim()) {
      applyTemplateNow(tpl);
      return;
    }
    pendingTemplate = tpl;
  }

  function handleWindowClick() {
    if (exportMenuOpen) exportMenuOpen = false;
    if (templateMenuOpen) closeTemplateMenu();
  }

  function handleWindowKeydown(e: KeyboardEvent) {
    const mod = e.ctrlKey || e.metaKey;
    const settingsOpen = Boolean(document.querySelector(".settings-backdrop"));

    if (mod && !settingsOpen) {
      if (e.shiftKey && e.key.toLowerCase() === "e") {
        e.preventDefault();
        e.stopPropagation();
        onClose();
        return;
      }
      if (!e.shiftKey && e.key === "0") {
        e.preventDefault();
        panZoom.resetView();
        return;
      }
      if (e.key === "=" || e.key === "+") {
        e.preventDefault();
        panZoom.zoomIn();
        return;
      }
      if (e.key === "-" || e.key === "_") {
        e.preventDefault();
        panZoom.zoomOut();
        return;
      }
    }

    if (e.key !== "Escape" || e.defaultPrevented) return;
    if (templateMenuOpen) {
      e.preventDefault();
      e.stopPropagation();
      closeTemplateMenu();
      return;
    }
    if (exportMenuOpen) {
      e.preventDefault();
      e.stopPropagation();
      exportMenuOpen = false;
      return;
    }
    // Allow higher-stacked modals (e.g. Settings via Ctrl+,) to close first
    if (settingsOpen) return;
    e.preventDefault();
    e.stopPropagation();
    onClose();
  }

  async function setViewMode(next: ViewMode) {
    viewMode = next;
    if (next === "code" || next === "split") {
      await tick();
      void editor?.focus(null);
    }
  }

  // Split divider resize pointer handlers
  function handleDividerPointerDown(e: PointerEvent) {
    if (e.button !== 0 || !bodyEl) return;
    e.preventDefault();
    const divider = e.currentTarget as HTMLDivElement;
    divider.setPointerCapture(e.pointerId);
    isResizing = true;
  }

  function handleDividerPointerMove(e: PointerEvent) {
    if (!isResizing || !bodyEl) return;
    const rect = bodyEl.getBoundingClientRect();
    if (rect.width <= 0) return;
    const pct = ((e.clientX - rect.left) / rect.width) * 100;
    splitPct = Math.min(SPLIT_MAX_PCT, Math.max(SPLIT_MIN_PCT, pct));
  }

  function handleDividerPointerUp(e: PointerEvent) {
    if (!isResizing) return;
    const divider = e.currentTarget as HTMLDivElement;
    if (divider.hasPointerCapture(e.pointerId)) {
      divider.releasePointerCapture(e.pointerId);
    }
    isResizing = false;
    updateSettings({ mermaidSplitPct: splitPct });
  }

  async function copySource() {
    await copyTextToClipboard(text);
    copied = true;
    if (copyTimer) clearTimeout(copyTimer);
    copyTimer = setTimeout(() => {
      copied = false;
      copyTimer = null;
    }, 1600);
  }
</script>

<svelte:window onkeydown={handleWindowKeydown} onclick={handleWindowClick} />

<!-- svelte-ignore a11y_click_events_have_key_events -->
<!-- svelte-ignore a11y_no_static_element_interactions -->
<div
  use:portal
  class="mmd-modal-backdrop"
  onclick={onClose}
  in:fade={{ duration: 140 }}
  out:fade={{ duration: 110 }}
>
  <div
    class="mmd-modal"
    class:is-resizing={isResizing}
    role="dialog"
    aria-modal="true"
    aria-label="Mermaid diagram editor"
    tabindex="-1"
    style={`--cb-font-size: 13px; --mmd-canvas-bg: ${canvasBg}; --cb-selection: rgba(255, 54, 112, 0.25);`}
    onclick={(e) => e.stopPropagation()}
    in:fly={{ y: 8, duration: 170, easing: cubicOut }}
    out:fly={{ y: 6, opacity: 0, duration: 120, easing: cubicOut }}
  >
    <div class="mmd-modal-header">
      <div class="header-left">
        <LanguageIcon lang="mermaid" size={16} />
        <span class="brand-name">Mermaid</span>
        <span class="diagram-badge">{diagramType}</span>
        <input
          type="text"
          class="modal-title-input"
          placeholder="Untitled diagram..."
          value={title}
          oninput={(e) =>
            onChangeProps({ title: (e.currentTarget as HTMLInputElement).value })
          }
        />
      </div>

      <div class="header-right">
        <div class="mode-switch" role="group" aria-label="Studio view mode">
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
            title="Preview canvas"
            onclick={() => void setViewMode("preview")}
          >
            <Icon name="eye" size={12} />
            <span>Preview</span>
          </button>
        </div>

        <div class="export-anchor">
          <button
            type="button"
            class="header-btn"
            class:active={templateMenuOpen}
            title="Insert diagram template"
            onclick={(e) => void toggleTemplateMenu(e)}
          >
            <Icon name="sparkles" size={13} />
            <span>Templates</span>
            <Icon name="chevron-down" size={11} />
          </button>

          {#if templateMenuOpen}
            <!-- svelte-ignore a11y_click_events_have_key_events -->
            <!-- svelte-ignore a11y_no_static_element_interactions -->
            <div
              class="studio-popover template-popover"
              onclick={(e) => e.stopPropagation()}
            >
              {#if pendingTemplate}
                <div class="tpl-confirm">
                  <div class="tpl-confirm-title">
                    Replace current code with <strong>{pendingTemplate.label}</strong>?
                  </div>
                  <div class="tpl-confirm-desc">
                    This replaces the text in this Mermaid block (saved automatically).
                  </div>
                  <div class="tpl-confirm-actions">
                    <button
                      type="button"
                      class="tpl-cancel-btn"
                      onclick={() => (pendingTemplate = null)}
                    >
                      Cancel
                    </button>
                    <button
                      type="button"
                      class="tpl-apply-btn"
                      onclick={() => {
                        if (pendingTemplate) applyTemplateNow(pendingTemplate);
                      }}
                    >
                      Replace
                    </button>
                  </div>
                </div>
              {:else}
                <input
                  bind:this={templateSearchEl}
                  type="text"
                  class="tpl-search"
                  placeholder="Search 25 diagram templates..."
                  bind:value={templateQuery}
                  onkeydown={(e) => {
                    if (e.key === "Escape") {
                      e.stopPropagation();
                      closeTemplateMenu();
                    }
                  }}
                />
                <div class="tpl-list">
                  {#if groupedTemplates.length === 0}
                    <div class="tpl-empty">No matching templates</div>
                  {:else}
                    {#each groupedTemplates as group (group.category)}
                      <div class="tpl-cat-label">{group.category}</div>
                      {#each group.items as tpl (tpl.id)}
                        <button
                          type="button"
                          class="tpl-item"
                          onclick={() => selectTemplate(tpl)}
                        >
                          <span class="tpl-item-name">{tpl.label}</span>
                          <span class="tpl-item-desc">{tpl.description}</span>
                        </button>
                      {/each}
                    {/each}
                  {/if}
                </div>
              {/if}
            </div>
          {/if}
        </div>

        <div class="export-anchor">
          <button
            type="button"
            class="header-btn"
            class:active={exportMenuOpen}
            disabled={!rendered || exporting}
            title="Export diagram as SVG or PNG"
            onclick={(e) => {
              e.stopPropagation();
              closeTemplateMenu();
              exportMenuOpen = !exportMenuOpen;
            }}
          >
            <Icon name="download" size={13} />
            <span>{exporting ? "Exporting…" : "Export"}</span>
            <Icon name="chevron-down" size={11} />
          </button>

          {#if exportMenuOpen && rendered}
            <!-- svelte-ignore a11y_click_events_have_key_events -->
            <!-- svelte-ignore a11y_no_static_element_interactions -->
            <div
              class="studio-popover"
              onclick={(e) => e.stopPropagation()}
            >
              <button
                type="button"
                class="pop-item"
                onclick={() => void runExport("svg-dl")}
              >
                <Icon name="download" size={13} />
                <span>Download SVG</span>
                <span class="pop-meta">.svg</span>
              </button>
              <button
                type="button"
                class="pop-item"
                onclick={() => void runExport("png-dl")}
              >
                <Icon name="download" size={13} />
                <span>Download PNG (2×)</span>
                <span class="pop-meta">Theme bg</span>
              </button>
              <button
                type="button"
                class="pop-item"
                onclick={() => void runExport("png-trans-dl")}
              >
                <Icon name="download" size={13} />
                <span>Download PNG (Clear)</span>
                <span class="pop-meta">Alpha</span>
              </button>
              <div class="pop-divider"></div>
              <button
                type="button"
                class="pop-item"
                onclick={() => void runExport("svg-copy")}
              >
                <Icon name="copy" size={13} />
                <span>Copy SVG markup</span>
              </button>
              <button
                type="button"
                class="pop-item"
                onclick={() => void runExport("png-copy")}
              >
                <Icon name="copy" size={13} />
                <span>Copy PNG image</span>
              </button>
            </div>
          {/if}
        </div>

        <button
          type="button"
          class="header-btn"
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

        <button
          type="button"
          class="done-btn"
          title="Close editor (Esc)"
          onclick={onClose}
        >
          Done
        </button>
      </div>
    </div>

    {#if exportNotice}
      <div
        class="export-notice"
        class:is-err={exportNotice.kind === "err"}
        role="status"
      >
        <Icon
          name={exportNotice.kind === "ok" ? "check" : "alert-triangle"}
          size={13}
        />
        <span>{exportNotice.text}</span>
      </div>
    {/if}

    <div
      bind:this={bodyEl}
      class={`mmd-modal-body view-${viewMode}`}
      style={viewMode === "split"
        ? `--split-pct: ${splitPct.toFixed(2)}%;`
        : undefined}
    >
      {#if viewMode === "code" || viewMode === "split"}
        <div class="studio-code-pane">
          <CodeEditor
            bind:this={editor}
            {text}
            language="mermaid"
            placeholder={"flowchart LR\n    A --> B"}
            rows={Math.max(12, lineCount)}
            onInput={onChangeText}
          />
          <div class="code-pane-footer">
            <span>Auto-saved to block</span>
            <span class="dot-sep">·</span>
            <span>Tab indent</span>
            {#if isRendering}
              <span class="dot-sep">·</span>
              <span class="syncing">Rendering…</span>
            {/if}
          </div>
        </div>
      {/if}

      {#if viewMode === "split"}
        <div
          class="split-divider"
          class:active={isResizing}
          role="separator"
          aria-orientation="vertical"
          aria-label="Resize code and preview panes"
          title="Drag to resize (double-click to reset)"
          onpointerdown={handleDividerPointerDown}
          onpointermove={handleDividerPointerMove}
          onpointerup={handleDividerPointerUp}
          onpointercancel={handleDividerPointerUp}
          ondblclick={() => {
            splitPct = DEFAULT_SPLIT_PCT;
            updateSettings({ mermaidSplitPct: DEFAULT_SPLIT_PCT });
          }}
        >
          <span class="divider-handle"></span>
        </div>
      {/if}

      {#if viewMode === "preview" || viewMode === "split"}
        <div class="studio-preview-pane">
          <div class="canvas-stage">
            <div
              use:panZoom.observeCanvas
              use:panZoom.attachWheel
              class="studio-canvas"
              class:is-panning={panZoom.isPanning}
              class:has-diagram={Boolean(rendered)}
              class:is-stale={Boolean(renderError && rendered)}
              onpointerdown={panZoom.onPointerDown}
              onpointermove={panZoom.onPointerMove}
              onpointerup={panZoom.onPointerUp}
              onpointercancel={panZoom.onPointerUp}
              ondblclick={() => {
                if (rendered) panZoom.resetView();
              }}
            >
              {#if rendered}
                <div
                  class="pan-layer"
                  style={`transform: translate(${panZoom.panX}px, ${panZoom.panY}px);`}
                >
                  <img
                    class="studio-img"
                    src={rendered.blobUrl}
                    alt={`${rendered.diagramType} Mermaid diagram`}
                    draggable="false"
                    style={`width: ${Math.max(40, Math.round(rendered.width * panZoom.activeScale))}px; height: auto;`}
                  />
                </div>
              {:else if isRendering}
                <div class="studio-empty">Rendering diagram…</div>
              {:else if !text.trim()}
                <div class="studio-empty">Start typing Mermaid syntax to preview</div>
              {:else if renderError}
                <div class="studio-empty is-err">
                  <Icon name="alert-triangle" size={18} color="#f7768e" />
                  <span>Could not render diagram</span>
                </div>
              {/if}
            </div>

            <div class="canvas-hint" aria-hidden="true">
              <span>Drag to pan</span>
              <span class="dot-sep">·</span>
              <span>Ctrl+Scroll zoom</span>
              <span class="dot-sep">·</span>
              <span>Double-click reset</span>
            </div>

            {#if rendered}
              <ZoomControls
                variant="studio"
                readout={panZoom.zoomMode === "fit"
                  ? `Fit ${panZoom.zoomPercent}%`
                  : `${panZoom.zoomPercent}%`}
                readoutActive={panZoom.zoomMode === "fit"}
                readoutTitle={panZoom.zoomMode === "fit" ? "View at 100%" : "Fit to canvas"}
                canZoomOut={panZoom.activeScale > ZOOM_MIN + 0.001}
                canZoomIn={panZoom.activeScale < ZOOM_MAX - 0.001}
                onZoomOut={() => panZoom.zoomOut()}
                onZoomIn={() => panZoom.zoomIn()}
                onReadoutClick={() => panZoom.toggleFitOr100()}
                onReset={panZoom.isTransformed ? () => panZoom.resetView() : undefined}
                ariaLabel="Canvas zoom controls"
              />
            {/if}
          </div>

          {#if renderError}
            <div class="studio-error-bar" role="status">
              <Icon name="alert-triangle" size={14} color="#f7768e" />
              <span class="studio-error-text">{renderError}</span>
            </div>
          {/if}
        </div>
      {/if}
    </div>
  </div>
</div>

<style>
  .mmd-modal-backdrop {
    position: fixed;
    inset: 0;
    z-index: 94;
    background: rgba(0, 0, 0, 0.66);
    backdrop-filter: blur(5px);
    display: flex;
    align-items: center;
    justify-content: center;
    padding: 20px;
  }

  .mmd-modal {
    position: relative;
    --cb-bg: var(--code-bg);
    --cb-header: var(--code-header-bg);
    --cb-fg: var(--code-fg);
    --cb-gutter: var(--code-gutter);

    width: min(94vw, 1520px);
    height: min(90vh, 960px);
    background: var(--cb-bg);
    border: 1px solid var(--code-border);
    border-radius: 14px;
    box-shadow: var(--shadow-panel);
    display: flex;
    flex-direction: column;
    overflow: hidden;
    outline: none;
  }

  .mmd-modal.is-resizing {
    user-select: none;
    cursor: col-resize;
  }

  .mmd-modal-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    padding: 9px 14px;
    background: var(--cb-header);
    border-bottom: 1px solid rgba(var(--ink-rgb), 0.08);
    flex-shrink: 0;
  }

  .header-left,
  .header-right {
    display: flex;
    align-items: center;
    gap: 8px;
    min-width: 0;
  }

  .header-left {
    flex: 1;
  }

  .brand-name {
    font-size: 13px;
    font-weight: 600;
    color: var(--cb-fg);
    flex-shrink: 0;
  }

  .diagram-badge {
    font-family: var(--font-mono);
    font-size: 11px;
    font-weight: 500;
    color: var(--text-muted);
    flex-shrink: 0;
  }

  .modal-title-input {
    flex: 1;
    min-width: 100px;
    max-width: 320px;
    height: 26px;
    padding: 0 8px;
    border: 0;
    border-radius: 6px;
    background: transparent;
    color: var(--cb-fg);
    font-family: var(--font-sans);
    font-size: 12.5px;
    outline: none;
  }

  .modal-title-input::placeholder {
    color: var(--cb-gutter);
  }

  .modal-title-input:focus {
    background: rgba(var(--ink-rgb), 0.06);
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
    gap: 5px;
    height: 23px;
    padding: 0 9px;
    border: 0;
    border-radius: 5px;
    background: transparent;
    color: var(--cb-gutter);
    font-size: 11.5px;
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

  .header-btn {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    height: 27px;
    padding: 0 9px;
    border-radius: 6px;
    border: 1px solid rgba(var(--ink-rgb), 0.09);
    background: rgba(var(--ink-rgb), 0.04);
    color: var(--cb-fg);
    font-size: 12px;
    cursor: pointer;
    transition:
      background-color var(--dur-fast) var(--ease-out),
      border-color var(--dur-fast) var(--ease-out);
  }

  .header-btn:hover:not(:disabled),
  .header-btn.active {
    background: rgba(var(--ink-rgb), 0.09);
  }

  .header-btn:disabled {
    opacity: 0.42;
    cursor: default;
  }

  .header-btn.copied {
    color: #9ece6a;
    border-color: rgba(158, 206, 106, 0.4);
  }

  .export-anchor {
    position: relative;
  }

  .studio-popover {
    position: absolute;
    top: calc(100% + 6px);
    right: 0;
    z-index: 40;
    min-width: 224px;
    padding: 5px;
    border-radius: 10px;
    background: #1d1e24;
    border: 1px solid rgba(var(--ink-rgb), 0.13);
    box-shadow: 0 16px 38px rgba(0, 0, 0, 0.52);
    display: flex;
    flex-direction: column;
    gap: 1px;
  }

  .pop-item {
    display: flex;
    align-items: center;
    gap: 8px;
    width: 100%;
    padding: 7px 9px;
    border: 0;
    border-radius: 6px;
    background: transparent;
    color: var(--text-secondary);
    font-size: 12px;
    text-align: left;
    cursor: pointer;
  }

  .pop-item:hover {
    background: rgba(var(--ink-rgb), 0.08);
    color: var(--text-primary);
  }

  .pop-meta {
    margin-left: auto;
    font-family: var(--font-mono);
    font-size: 10.5px;
    color: var(--text-muted);
  }

  .pop-divider {
    height: 1px;
    margin: 4px 6px;
    background: rgba(var(--ink-rgb), 0.08);
  }

  .template-popover {
    width: 300px;
    padding: 8px;
  }

  .tpl-search {
    width: 100%;
    height: 29px;
    padding: 0 9px;
    margin-bottom: 6px;
    border-radius: 6px;
    border: 1px solid rgba(var(--ink-rgb), 0.1);
    background: rgba(0, 0, 0, 0.28);
    color: var(--text-primary);
    font-size: 12px;
    outline: none;
  }

  .tpl-search:focus {
    border-color: rgba(255, 54, 112, 0.5);
  }

  .tpl-list {
    max-height: 360px;
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: 1px;
  }

  .tpl-cat-label {
    padding: 7px 8px 3px;
    font-size: 10px;
    font-weight: 700;
    text-transform: uppercase;
    letter-spacing: 0.06em;
    color: var(--text-muted);
  }

  .tpl-item {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 1px;
    width: 100%;
    padding: 6px 8px;
    border: 0;
    border-radius: 6px;
    background: transparent;
    text-align: left;
    cursor: pointer;
  }

  .tpl-item:hover {
    background: rgba(var(--ink-rgb), 0.08);
  }

  .tpl-item-name {
    font-size: 12.5px;
    font-weight: 550;
    color: var(--text-primary);
  }

  .tpl-item-desc {
    font-size: 11px;
    color: var(--text-muted);
  }

  .tpl-empty {
    padding: 16px 8px;
    text-align: center;
    font-size: 12px;
    color: var(--text-muted);
  }

  .tpl-confirm {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 6px;
  }

  .tpl-confirm-title {
    font-size: 12.5px;
    color: var(--text-primary);
    line-height: 1.4;
  }

  .tpl-confirm-desc {
    font-size: 11.5px;
    color: var(--text-muted);
    line-height: 1.4;
  }

  .tpl-confirm-actions {
    display: flex;
    justify-content: flex-end;
    gap: 6px;
    padding-top: 2px;
  }

  .tpl-cancel-btn,
  .tpl-apply-btn {
    height: 26px;
    padding: 0 10px;
    border-radius: 6px;
    font-size: 12px;
    font-weight: 550;
    cursor: pointer;
  }

  .tpl-cancel-btn {
    border: 1px solid rgba(var(--ink-rgb), 0.1);
    background: transparent;
    color: var(--text-secondary);
  }

  .tpl-cancel-btn:hover {
    background: rgba(var(--ink-rgb), 0.07);
    color: var(--text-primary);
  }

  .tpl-apply-btn {
    border: 1px solid rgba(255, 54, 112, 0.45);
    background: rgba(255, 54, 112, 0.22);
    color: #ffe4ec;
  }

  .tpl-apply-btn:hover {
    background: rgba(255, 54, 112, 0.34);
  }

  .export-notice {
    position: absolute;
    top: 52px;
    right: 16px;
    z-index: 35;
    display: inline-flex;
    align-items: center;
    gap: 6px;
    padding: 6px 11px;
    border-radius: 8px;
    background: #1a2820;
    border: 1px solid rgba(158, 206, 106, 0.35);
    color: #b7e486;
    font-size: 12px;
    box-shadow: 0 10px 26px rgba(0, 0, 0, 0.45);
    pointer-events: none;
  }

  .export-notice.is-err {
    background: #2b1a1f;
    border-color: rgba(247, 118, 142, 0.4);
    color: #fda4af;
  }

  .done-btn {
    height: 27px;
    padding: 0 12px;
    border-radius: 6px;
    border: 1px solid rgba(var(--ink-rgb), 0.14);
    background: rgba(var(--ink-rgb), 0.11);
    color: #ffffff;
    font-size: 12px;
    font-weight: 600;
    cursor: pointer;
    transition: background-color var(--dur-fast) var(--ease-out);
  }

  .done-btn:hover {
    background: rgba(var(--ink-rgb), 0.19);
  }

  /* Body split / single pane layout */
  .mmd-modal-body {
    flex: 1;
    min-height: 0;
    display: grid;
    grid-template-columns: minmax(0, 1fr);
  }

  .mmd-modal-body.view-split {
    grid-template-columns:
      minmax(220px, var(--split-pct, 38%))
      8px
      minmax(260px, 1fr);
  }

  .studio-code-pane {
    min-width: 0;
    min-height: 0;
    display: flex;
    flex-direction: column;
    background: var(--cb-bg);
  }

  .code-pane-footer {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 6px 14px;
    border-top: 1px solid rgba(var(--ink-rgb), 0.06);
    background: var(--cb-header);
    font-size: 11px;
    color: var(--cb-gutter);
    flex-shrink: 0;
    user-select: none;
  }

  .dot-sep {
    opacity: 0.45;
  }

  .syncing {
    color: #ff8fb0;
  }

  /* Draggable split divider */
  .split-divider {
    position: relative;
    display: flex;
    align-items: center;
    justify-content: center;
    background: rgba(var(--ink-rgb), 0.03);
    border-left: 1px solid rgba(var(--ink-rgb), 0.07);
    border-right: 1px solid rgba(var(--ink-rgb), 0.07);
    cursor: col-resize;
    touch-action: none;
    transition: background-color var(--dur-fast) var(--ease-out);
  }

  .split-divider:hover,
  .split-divider.active {
    background: rgba(255, 54, 112, 0.14);
  }

  .divider-handle {
    width: 2px;
    height: 36px;
    border-radius: 999px;
    background: rgba(var(--ink-rgb), 0.22);
    transition:
      background-color var(--dur-fast) var(--ease-out),
      height var(--dur-fast) var(--ease-out);
  }

  .split-divider:hover .divider-handle,
  .split-divider.active .divider-handle {
    background: #ff5c8a;
    height: 52px;
  }

  /* Preview canvas */
  .studio-preview-pane {
    position: relative;
    min-width: 0;
    min-height: 0;
    background: var(--mmd-canvas-bg);
    display: flex;
    flex-direction: column;
    overflow: hidden;
  }

  .canvas-stage {
    position: relative;
    flex: 1;
    min-height: 0;
    display: flex;
    overflow: hidden;
  }

  .studio-canvas {
    flex: 1;
    min-height: 0;
    position: relative;
    overflow: hidden;
    display: flex;
    align-items: center;
    justify-content: center;
    background-image: radial-gradient(
      rgba(var(--ink-rgb), 0.06) 1px,
      transparent 1px
    );
    background-size: 20px 20px;
    transition: opacity var(--dur-fast) var(--ease-out);
    touch-action: none;
  }

  .studio-canvas.has-diagram {
    cursor: grab;
  }

  .studio-canvas.is-panning {
    cursor: grabbing;
  }

  .studio-canvas.is-stale {
    opacity: 0.65;
  }

  .pan-layer {
    will-change: transform;
    display: flex;
    align-items: center;
    justify-content: center;
  }

  .studio-img {
    display: block;
    user-select: none;
    pointer-events: none;
  }

  .studio-empty {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    color: var(--cb-gutter);
    font-size: 13px;
    user-select: none;
  }

  .studio-empty.is-err {
    color: #f7768e;
  }

  .canvas-hint {
    position: absolute;
    left: 12px;
    bottom: 10px;
    display: inline-flex;
    align-items: center;
    gap: 6px;
    padding: 4px 9px;
    border-radius: 7px;
    background: rgba(14, 15, 20, 0.72);
    border: 1px solid rgba(var(--ink-rgb), 0.07);
    color: var(--cb-gutter);
    font-size: 11px;
    pointer-events: none;
    user-select: none;
  }

  .studio-error-bar {
    display: flex;
    align-items: flex-start;
    gap: 8px;
    padding: 8px 14px;
    background: rgba(247, 118, 142, 0.12);
    border-top: 1px solid rgba(247, 118, 142, 0.3);
    color: #fda4af;
    font-family: var(--font-mono);
    font-size: 12px;
    line-height: 1.45;
    flex-shrink: 0;
  }

  .studio-error-text {
    word-break: break-word;
  }

  .studio-code-pane :global(.code-body-inner) {
    flex: 1;
    min-height: 0;
    overflow: auto;
    display: flex;
    align-items: flex-start;
    padding: 16px 16px 24px;
  }

  .studio-code-pane :global(.code-body-inner.has-gutter) {
    padding-left: 0;
  }

  .studio-code-pane :global(.code-line-numbers) {
    min-width: 44px;
  }

  .studio-code-pane :global(.code-scroll) {
    overflow: visible;
  }

  .studio-code-pane :global(.code-layer) {
    min-height: 100%;
  }

  .studio-code-pane :global(.code-highlight) {
    overflow: visible;
  }
</style>
