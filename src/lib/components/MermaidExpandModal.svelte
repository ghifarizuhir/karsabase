<script lang="ts">
  import { onDestroy, onMount, tick } from "svelte";
  import { fade, fly } from "svelte/transition";
  import { cubicOut } from "svelte/easing";
  import Icon from "./Icon.svelte";
  import LanguageIcon from "./LanguageIcon.svelte";
  import { highlightCode, type CodeProps } from "$lib/codeHighlight";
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
  const ZOOM_STEP = 1.25;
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

  let zoomMode = $state<"fit" | "manual">("fit");
  let manualScale = $state(1);
  let panX = $state(0);
  let panY = $state(0);
  let isPanning = $state(false);

  let canvasW = $state(640);
  let canvasH = $state(480);

  let bodyEl: HTMLDivElement | null = $state(null);
  let canvasEl: HTMLDivElement | null = $state(null);
  let textareaEl: HTMLTextAreaElement | null = $state(null);
  let resizeObserver: ResizeObserver | null = null;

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

  let panDrag: {
    pointerId: number;
    startX: number;
    startY: number;
    origPanX: number;
    origPanY: number;
    moved: boolean;
  } | null = null;

  let tokens = $derived(highlightCode(text, "mermaid"));
  let lineCount = $derived(Math.max(1, text.split("\n").length));
  let effectiveLineNumbers = $derived(
    appSettings.codeLineNumbers && !appSettings.codeWrap
  );

  let fitScale = $derived.by(() => {
    if (!rendered || rendered.width <= 0 || rendered.height <= 0) return 1;
    const availW = Math.max(120, canvasW - 56);
    const availH = Math.max(120, canvasH - 72);
    const raw = Math.min(availW / rendered.width, availH / rendered.height);
    return Math.min(1.15, Math.max(ZOOM_MIN, raw));
  });

  let activeScale = $derived(zoomMode === "fit" ? fitScale : manualScale);
  let zoomPercent = $derived(Math.round(activeScale * 100));
  let isTransformed = $derived(
    zoomMode === "manual" || panX !== 0 || panY !== 0
  );

  function portal(node: HTMLElement) {
    document.body.appendChild(node);
    return {
      destroy() {
        node.remove();
      },
    };
  }

  function observeCanvas(el: HTMLDivElement) {
    canvasEl = el;
    const updateSize = () => {
      const rect = el.getBoundingClientRect();
      if (rect.width > 0) canvasW = rect.width;
      if (rect.height > 0) canvasH = rect.height;
    };
    updateSize();
    resizeObserver = new ResizeObserver(updateSize);
    resizeObserver.observe(el);
    return {
      destroy() {
        resizeObserver?.disconnect();
        resizeObserver = null;
        if (canvasEl === el) canvasEl = null;
      },
    };
  }

  function attachWheel(el: HTMLDivElement) {
    const handler = (e: WheelEvent) => {
      if (!rendered) return;
      if (e.ctrlKey || e.metaKey) {
        e.preventDefault();
        const factor = e.deltaY < 0 ? 1.12 : 1 / 1.12;
        const base = zoomMode === "fit" ? fitScale : manualScale;
        const next = Math.min(ZOOM_MAX, Math.max(ZOOM_MIN, base * factor));
        zoomMode = "manual";
        manualScale = next;
      } else if (zoomMode === "manual") {
        e.preventDefault();
        panX -= e.deltaX;
        panY -= e.deltaY;
      }
    };
    el.addEventListener("wheel", handler, { passive: false });
    return {
      destroy() {
        el.removeEventListener("wheel", handler);
      },
    };
  }

  onMount(() => {
    void tick().then(() => {
      if (viewMode === "split" || viewMode === "code") {
        textareaEl?.focus();
      }
    });
  });

  onDestroy(() => {
    if (copyTimer) clearTimeout(copyTimer);
    if (noticeTimer) clearTimeout(noticeTimer);
    resizeObserver?.disconnect();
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
    resetView();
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
        resetView();
        return;
      }
      if (e.key === "=" || e.key === "+") {
        e.preventDefault();
        zoomIn();
        return;
      }
      if (e.key === "-" || e.key === "_") {
        e.preventDefault();
        zoomOut();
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
      textareaEl?.focus();
    }
  }

  function resetView() {
    zoomMode = "fit";
    manualScale = 1;
    panX = 0;
    panY = 0;
  }

  function zoomIn() {
    const base = zoomMode === "fit" ? fitScale : manualScale;
    zoomMode = "manual";
    manualScale = Math.min(ZOOM_MAX, base * ZOOM_STEP);
  }

  function zoomOut() {
    const base = zoomMode === "fit" ? fitScale : manualScale;
    zoomMode = "manual";
    manualScale = Math.max(ZOOM_MIN, base / ZOOM_STEP);
  }

  function toggleFitOr100() {
    if (zoomMode === "fit") {
      zoomMode = "manual";
      manualScale = 1;
      panX = 0;
      panY = 0;
    } else {
      resetView();
    }
  }

  // Pan pointer handlers
  function handleCanvasPointerDown(e: PointerEvent) {
    if (e.button !== 0 || !rendered) return;
    const target = e.target as HTMLElement | null;
    if (target?.closest("button")) return;
    const el = e.currentTarget as HTMLDivElement;
    el.setPointerCapture(e.pointerId);
    panDrag = {
      pointerId: e.pointerId,
      startX: e.clientX,
      startY: e.clientY,
      origPanX: panX,
      origPanY: panY,
      moved: false,
    };
    isPanning = true;
  }

  function handleCanvasPointerMove(e: PointerEvent) {
    if (!panDrag || panDrag.pointerId !== e.pointerId) return;
    const dx = e.clientX - panDrag.startX;
    const dy = e.clientY - panDrag.startY;
    if (!panDrag.moved && Math.hypot(dx, dy) < 2) return;
    if (!panDrag.moved) {
      panDrag.moved = true;
      if (zoomMode === "fit") {
        manualScale = fitScale;
        zoomMode = "manual";
      }
    }
    panX = panDrag.origPanX + dx;
    panY = panDrag.origPanY + dy;
  }

  function handleCanvasPointerUp(e: PointerEvent) {
    if (!panDrag || panDrag.pointerId !== e.pointerId) return;
    const el = e.currentTarget as HTMLDivElement;
    if (el.hasPointerCapture(e.pointerId)) {
      el.releasePointerCapture(e.pointerId);
    }
    panDrag = null;
    isPanning = false;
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
    try {
      await navigator.clipboard.writeText(text);
    } catch {
      const helper = document.createElement("textarea");
      helper.value = text;
      helper.style.position = "fixed";
      helper.style.opacity = "0";
      document.body.appendChild(helper);
      helper.select();
      document.execCommand("copy");
      document.body.removeChild(helper);
    }
    copied = true;
    if (copyTimer) clearTimeout(copyTimer);
    copyTimer = setTimeout(() => {
      copied = false;
      copyTimer = null;
    }, 1600);
  }

  function handleCodeInput(e: Event) {
    onChangeText((e.currentTarget as HTMLTextAreaElement).value);
  }

  function handleCodeKeydown(e: KeyboardEvent) {
    if (e.key === "Tab" && textareaEl) {
      e.preventDefault();
      const indent = "  ";
      const start = textareaEl.selectionStart ?? 0;
      const end = textareaEl.selectionEnd ?? start;
      const value = textareaEl.value;

      if (!e.shiftKey) {
        if (start === end) {
          const next = value.slice(0, start) + indent + value.slice(end);
          onChangeText(next);
          void tick().then(() => {
            textareaEl?.setSelectionRange(
              start + indent.length,
              start + indent.length
            );
          });
        } else {
          const lineStart = value.lastIndexOf("\n", start - 1) + 1;
          const block = value.slice(lineStart, end);
          const lines = block.split("\n");
          const indented = lines.map((l) => indent + l).join("\n");
          const next = value.slice(0, lineStart) + indented + value.slice(end);
          onChangeText(next);
          void tick().then(() => {
            textareaEl?.setSelectionRange(
              start + indent.length,
              end + indent.length * lines.length
            );
          });
        }
      } else {
        const lineStart = value.lastIndexOf("\n", start - 1) + 1;
        const block = value.slice(lineStart, end);
        const lines = block.split("\n");
        let firstRemoved = 0;
        let totalRemoved = 0;
        const outdented = lines
          .map((l, idx) => {
            const match = l.match(/^ {1,2}|^\t/);
            const removed = match ? match[0].length : 0;
            if (idx === 0) firstRemoved = removed;
            totalRemoved += removed;
            return l.slice(removed);
          })
          .join("\n");
        if (totalRemoved > 0) {
          const next = value.slice(0, lineStart) + outdented + value.slice(end);
          onChangeText(next);
          void tick().then(() => {
            textareaEl?.setSelectionRange(
              Math.max(lineStart, start - firstRemoved),
              Math.max(lineStart, end - totalRemoved)
            );
          });
        }
      }
    }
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
    class={`mmd-modal theme-${appSettings.codeTheme}`}
    class:is-resizing={isResizing}
    role="dialog"
    aria-modal="true"
    aria-label="Mermaid diagram editor"
    tabindex="-1"
    style={`--cb-font-size: ${appSettings.codeFontSize}px; --mmd-canvas-bg: ${canvasBg};`}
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
          <div class="code-body-inner" class:has-gutter={effectiveLineNumbers}>
            {#if effectiveLineNumbers}
              <div class="code-line-numbers" aria-hidden="true">
                {#each { length: lineCount } as _, i}
                  <span class="ln">{i + 1}</span>
                {/each}
              </div>
            {/if}

            <div class="code-scroll" class:wrap={appSettings.codeWrap}>
              <div class="code-grid" class:wrap={appSettings.codeWrap}>
                <pre
                  class="code-layer code-highlight"
                  aria-hidden="true"
                >{#each tokens as tok}<span class="tok tok-{tok.kind}">{tok.text}</span>{/each}{#if text.length === 0 || text.endsWith("\n")}{"\u00a0"}{/if}</pre>

                <textarea
                  bind:this={textareaEl}
                  class="code-layer code-textarea"
                  rows={Math.max(12, lineCount)}
                  spellcheck="false"
                  autocapitalize="off"
                  autocomplete="off"
                  autocorrect="off"
                  placeholder="flowchart LR&#10;    A --> B"
                  value={text}
                  oninput={handleCodeInput}
                  onkeydown={handleCodeKeydown}
                ></textarea>
              </div>
            </div>
          </div>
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
              use:observeCanvas
              use:attachWheel
              class="studio-canvas"
              class:is-panning={isPanning}
              class:has-diagram={Boolean(rendered)}
              class:is-stale={Boolean(renderError && rendered)}
              onpointerdown={handleCanvasPointerDown}
              onpointermove={handleCanvasPointerMove}
              onpointerup={handleCanvasPointerUp}
              onpointercancel={handleCanvasPointerUp}
              ondblclick={() => {
                if (rendered) resetView();
              }}
            >
              {#if rendered}
                <div
                  class="pan-layer"
                  style={`transform: translate(${panX}px, ${panY}px);`}
                >
                  <img
                    class="studio-img"
                    src={rendered.blobUrl}
                    alt={`${rendered.diagramType} Mermaid diagram`}
                    draggable="false"
                    style={`width: ${Math.max(40, Math.round(rendered.width * activeScale))}px; height: auto;`}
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
              <div class="zoom-bar" role="group" aria-label="Canvas zoom controls">
                <button
                  type="button"
                  class="zoom-btn"
                  title="Zoom out"
                  disabled={activeScale <= ZOOM_MIN + 0.001}
                  onclick={zoomOut}
                >
                  <Icon name="minus" size={12} />
                </button>
                <button
                  type="button"
                  class="zoom-readout"
                  class:is-active={zoomMode === "fit"}
                  title={zoomMode === "fit" ? "View at 100%" : "Fit to canvas"}
                  onclick={toggleFitOr100}
                >
                  {zoomMode === "fit" ? `Fit ${zoomPercent}%` : `${zoomPercent}%`}
                </button>
                <button
                  type="button"
                  class="zoom-btn"
                  title="Zoom in"
                  disabled={activeScale >= ZOOM_MAX - 0.001}
                  onclick={zoomIn}
                >
                  <Icon name="plus" size={12} />
                </button>
                {#if isTransformed}
                  <button
                    type="button"
                    class="zoom-btn reset-btn"
                    title="Reset view"
                    onclick={resetView}
                  >
                    <Icon name="reset" size={12} />
                  </button>
                {/if}
              </div>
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
    /* Default: Tokyo Night */
    position: relative;
    --cb-bg: #141620;
    --cb-header: #1a1d2a;
    --cb-fg: #c8d3f5;
    --cb-gutter: #4b5575;
    --tok-keyword: #bb9af7;
    --tok-string: #9ece6a;
    --tok-comment: #636da6;
    --tok-number: #ff9e64;
    --tok-fn: #7aa2f7;
    --tok-type: #2ac3de;
    --tok-prop: #7dcfff;
    --tok-operator: #89ddff;
    --tok-punct: #8994b8;
    --tok-tag: #f7768e;
    --tok-attr: #e0af68;
    --tok-builtin: #ff9e64;
    --tok-var: #c0caf5;

    width: min(94vw, 1520px);
    height: min(90vh, 960px);
    background: var(--cb-bg);
    border: 1px solid rgba(var(--ink-rgb), 0.13);
    border-radius: 14px;
    box-shadow: 0 30px 90px rgba(0, 0, 0, 0.74);
    display: flex;
    flex-direction: column;
    overflow: hidden;
    outline: none;
  }

  .mmd-modal.is-resizing {
    user-select: none;
    cursor: col-resize;
  }

  .mmd-modal.theme-one-dark {
    --cb-bg: #1e2127;
    --cb-header: #252932;
    --cb-fg: #abb2bf;
    --cb-gutter: #5c6370;
    --tok-keyword: #c678dd;
    --tok-string: #98c379;
    --tok-comment: #6c7380;
    --tok-number: #d19a66;
    --tok-fn: #61afef;
    --tok-type: #e5c07b;
    --tok-prop: #e06c75;
    --tok-operator: #56b6c2;
    --tok-punct: #8a919e;
    --tok-tag: #e06c75;
    --tok-attr: #d19a66;
    --tok-builtin: #56b6c2;
    --tok-var: #e06c75;
  }

  .mmd-modal.theme-github-dark {
    --cb-bg: #12161c;
    --cb-header: #191e26;
    --cb-fg: #e6edf3;
    --cb-gutter: #59636e;
    --tok-keyword: #ff7b72;
    --tok-string: #a5d6ff;
    --tok-comment: #8b949e;
    --tok-number: #79c0ff;
    --tok-fn: #d2a8ff;
    --tok-type: #ffa657;
    --tok-prop: #79c0ff;
    --tok-operator: #ff7b72;
    --tok-punct: #9ea7b3;
    --tok-tag: #7ee787;
    --tok-attr: #79c0ff;
    --tok-builtin: #ffa657;
    --tok-var: #ffa657;
  }

  .mmd-modal.theme-monokai {
    --cb-bg: #1d1c19;
    --cb-header: #262420;
    --cb-fg: #f8f8f2;
    --cb-gutter: #6d6a5e;
    --tok-keyword: #f92672;
    --tok-string: #e6db74;
    --tok-comment: #88846f;
    --tok-number: #ae81ff;
    --tok-fn: #a6e22e;
    --tok-type: #66d9ef;
    --tok-prop: #f8f8f2;
    --tok-operator: #f92672;
    --tok-punct: #b5b2a6;
    --tok-tag: #f92672;
    --tok-attr: #a6e22e;
    --tok-builtin: #66d9ef;
    --tok-var: #fd971f;
  }

  .mmd-modal.theme-gruvbox {
    --cb-bg: #1d1b19;
    --cb-header: #282522;
    --cb-fg: #ebdbb2;
    --cb-gutter: #7c6f64;
    --tok-keyword: #fb4934;
    --tok-string: #b8bb26;
    --tok-comment: #928374;
    --tok-number: #d3869b;
    --tok-fn: #8ec07c;
    --tok-type: #fabd2f;
    --tok-prop: #83a598;
    --tok-operator: #fe8019;
    --tok-punct: #a89984;
    --tok-tag: #fb4934;
    --tok-attr: #fabd2f;
    --tok-builtin: #fe8019;
    --tok-var: #83a598;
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

  .code-body-inner {
    flex: 1;
    min-height: 0;
    overflow: auto;
    display: flex;
    align-items: flex-start;
    padding: 16px 16px 24px;
  }

  .code-body-inner.has-gutter {
    padding-left: 0;
  }

  .code-line-numbers {
    display: flex;
    flex-direction: column;
    align-items: flex-end;
    min-width: 44px;
    padding: 0 12px 0 8px;
    margin-right: 12px;
    border-right: 1px solid rgba(var(--ink-rgb), 0.06);
    color: var(--cb-gutter);
    font-family: var(--font-mono);
    font-size: var(--cb-font-size, 13px);
    line-height: 1.6;
    font-variant-numeric: tabular-nums;
    user-select: none;
    flex-shrink: 0;
  }

  .ln {
    display: block;
    height: 1.6em;
  }

  .code-scroll {
    flex: 1;
    min-width: 0;
  }

  .code-grid {
    display: grid;
    min-width: 100%;
    width: max-content;
  }

  .code-grid.wrap {
    width: 100%;
  }

  .code-layer {
    grid-area: 1 / 1;
    margin: 0;
    padding: 0;
    border: 0;
    font-family: var(--font-mono);
    font-size: var(--cb-font-size, 13px);
    line-height: 1.6;
    letter-spacing: 0;
    font-variant-ligatures: none;
    tab-size: 2;
    white-space: pre;
    word-break: normal;
    overflow-wrap: normal;
    min-width: 100%;
    min-height: 100%;
    box-sizing: border-box;
  }

  .code-grid.wrap .code-layer {
    white-space: pre-wrap;
    overflow-wrap: break-word;
  }

  .code-highlight {
    color: var(--cb-fg);
    pointer-events: none;
    user-select: none;
  }

  .code-textarea {
    color: transparent;
    caret-color: var(--cb-fg);
    background: transparent;
    outline: none;
    resize: none;
    overflow: hidden;
    width: 100%;
    height: 100%;
    -webkit-text-fill-color: transparent;
  }

  .code-textarea::selection {
    background: rgba(255, 54, 112, 0.25);
  }

  .code-textarea::placeholder {
    color: var(--cb-gutter);
    -webkit-text-fill-color: var(--cb-gutter);
    opacity: 0.72;
  }

  .tok-plain {
    color: var(--cb-fg);
  }
  .tok-keyword {
    color: var(--tok-keyword);
  }
  .tok-string {
    color: var(--tok-string);
  }
  .tok-comment {
    color: var(--tok-comment);
    font-style: italic;
  }
  .tok-number {
    color: var(--tok-number);
  }
  .tok-fn {
    color: var(--tok-fn);
  }
  .tok-type {
    color: var(--tok-type);
  }
  .tok-prop {
    color: var(--tok-prop);
  }
  .tok-operator {
    color: var(--tok-operator);
  }
  .tok-punct {
    color: var(--tok-punct);
  }
  .tok-tag {
    color: var(--tok-tag);
  }
  .tok-attr {
    color: var(--tok-attr);
  }
  .tok-builtin {
    color: var(--tok-builtin);
  }
  .tok-var {
    color: var(--tok-var);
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

  .zoom-bar {
    position: absolute;
    right: 12px;
    bottom: 10px;
    display: inline-flex;
    align-items: center;
    gap: 2px;
    padding: 3px;
    border-radius: 8px;
    background: rgba(14, 15, 20, 0.86);
    border: 1px solid rgba(var(--ink-rgb), 0.1);
    backdrop-filter: blur(8px);
  }

  .zoom-btn,
  .zoom-readout {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    height: 24px;
    border: 0;
    border-radius: 5px;
    background: transparent;
    color: var(--cb-fg);
    font-size: 11.5px;
    cursor: pointer;
    transition: background-color var(--dur-fast) var(--ease-out);
  }

  .zoom-btn {
    width: 24px;
  }

  .zoom-readout {
    min-width: 64px;
    padding: 0 7px;
    font-variant-numeric: tabular-nums;
    font-weight: 500;
  }

  .zoom-readout.is-active {
    color: #ff8fb0;
  }

  .reset-btn {
    border-left: 1px solid rgba(var(--ink-rgb), 0.09);
    border-top-left-radius: 0;
    border-bottom-left-radius: 0;
    margin-left: 2px;
    padding-left: 2px;
  }

  .zoom-btn:hover:not(:disabled),
  .zoom-readout:hover {
    background: rgba(var(--ink-rgb), 0.11);
  }

  .zoom-btn:disabled {
    opacity: 0.35;
    cursor: default;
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
</style>
