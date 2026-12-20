<script lang="ts">
  import { onDestroy, tick } from "svelte";
  import Icon from "./Icon.svelte";
  import LanguageIcon from "./LanguageIcon.svelte";
  import MermaidExpandModal from "./MermaidExpandModal.svelte";
  import {
    CODE_LANGUAGES,
    highlightCode,
    type CodeProps,
  } from "$lib/codeHighlight";
  import {
    detectMermaidDiagramType,
    getMermaidCanvasBg,
    renderMermaidIsolated,
    type MermaidRenderResult,
  } from "$lib/mermaid";
  import { appSettings } from "$lib/settings.svelte";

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

  let viewMode = $state<ViewMode>(appSettings.mermaidDefaultView);
  let zoomMode = $state<"fit" | "manual">("fit");
  let zoomPercent = $state(100);

  let textareaEl: HTMLTextAreaElement | null = $state(null);
  let langSearchEl: HTMLInputElement | null = $state(null);
  let langMenuOpen = $state(false);
  let langQuery = $state("");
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

  let tokens = $derived(highlightCode(text, "mermaid"));
  let diagramType = $derived(detectMermaidDiagramType(text));
  let lineCount = $derived(Math.max(1, text.split("\n").length));
  let canvasBg = $derived(
    getMermaidCanvasBg(appSettings.codeTheme, appSettings.mermaidThemeMode)
  );
  let effectiveLineNumbers = $derived(
    appSettings.codeLineNumbers && !appSettings.codeWrap
  );

  let filteredLanguages = $derived.by(() => {
    const q = langQuery.trim().toLowerCase();
    if (!q) return CODE_LANGUAGES;
    return CODE_LANGUAGES.filter(
      (item) =>
        item.label.toLowerCase().includes(q) ||
        item.short.toLowerCase().includes(q) ||
        item.aliases.some((a) => a.includes(q))
    );
  });

  function revokeCurrentBlob() {
    if (currentBlobUrl) {
      URL.revokeObjectURL(currentBlobUrl);
      currentBlobUrl = null;
    }
  }

  async function runRender(
    source: string,
    theme: typeof appSettings.codeTheme,
    themeMode: typeof appSettings.mermaidThemeMode,
    curve: typeof appSettings.mermaidCurve,
    lineHops: typeof appSettings.mermaidLineHops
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
      const result = await renderMermaidIsolated(trimmed, theme, {
        themeMode,
        curve,
        lineHops,
      });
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
    const theme = appSettings.codeTheme;
    const themeMode = appSettings.mermaidThemeMode;
    const curve = appSettings.mermaidCurve;
    const lineHops = appSettings.mermaidLineHops;
    const cfgKey = `${theme}|${themeMode}|${curve}|${lineHops}`;
    const renderKey = `${cfgKey}::${source}`;
    const isInitialOrConfigChange =
      lastRenderKey === "" || !lastRenderKey.startsWith(`${cfgKey}::`);
    lastRenderKey = renderKey;

    if (renderTimer) {
      clearTimeout(renderTimer);
      renderTimer = null;
    }

    if (isInitialOrConfigChange) {
      void runRender(source, theme, themeMode, curve, lineHops);
      return;
    }

    renderTimer = setTimeout(() => {
      renderTimer = null;
      void runRender(source, theme, themeMode, curve, lineHops);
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
    if (!textareaEl) return;
    textareaEl.focus();
    const pos = toEnd ? textareaEl.value.length : 0;
    textareaEl.setSelectionRange(pos, pos);
  }

  async function setViewMode(next: ViewMode) {
    viewMode = next;
    if (next === "code" || next === "split") {
      await tick();
      textareaEl?.focus();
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

  function handleWindowClick() {
    if (langMenuOpen) {
      langMenuOpen = false;
      langQuery = "";
    }
  }

  async function toggleLangMenu(e: MouseEvent) {
    e.stopPropagation();
    if (langMenuOpen) {
      langMenuOpen = false;
      langQuery = "";
      return;
    }
    langMenuOpen = true;
    langQuery = "";
    await tick();
    langSearchEl?.focus();
  }

  function selectLanguage(langId: string) {
    onChangeProps({ language: langId === "plaintext" ? "" : langId });
    langMenuOpen = false;
    langQuery = "";
  }

  async function copySource(e: MouseEvent) {
    e.stopPropagation();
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
    const el = e.currentTarget as HTMLTextAreaElement;
    onChangeText(el.value);
  }

  function handleCodeKeydown(e: KeyboardEvent) {
    if ((e.ctrlKey || e.metaKey) && e.shiftKey && e.key.toLowerCase() === "e") {
      e.preventDefault();
      e.stopPropagation();
      expanded = !expanded;
      return;
    }

    if (e.key === "Escape" && langMenuOpen) {
      e.preventDefault();
      e.stopPropagation();
      langMenuOpen = false;
      langQuery = "";
      return;
    }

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
            textareaEl?.setSelectionRange(start + indent.length, start + indent.length);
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
      return;
    }

    onKeydown(e);
  }
</script>

<svelte:window onclick={handleWindowClick} />

<div
  class={`mmd-card theme-${appSettings.codeTheme} mode-${viewMode}`}
  class:is-focused={focused}
  class:menu-open={langMenuOpen}
  style={`--cb-font-size: ${appSettings.codeFontSize}px; --mmd-canvas-bg: ${canvasBg};`}
>
  <div class="mmd-header">
    <div class="mmd-header-left">
      <div class="popover-anchor">
        <button
          type="button"
          class="lang-trigger"
          class:active={langMenuOpen}
          title="Select language"
          onclick={toggleLangMenu}
        >
          <LanguageIcon lang="mermaid" size={15} />
          <span class="lang-label">Mermaid</span>
          <Icon name="chevron-down" size={12} />
        </button>

        {#if langMenuOpen}
          <!-- svelte-ignore a11y_click_events_have_key_events -->
          <!-- svelte-ignore a11y_no_static_element_interactions -->
          <div class="cb-popover lang-popover" onclick={(e) => e.stopPropagation()}>
            <input
              bind:this={langSearchEl}
              type="text"
              class="lang-search"
              placeholder="Filter language..."
              bind:value={langQuery}
              onkeydown={(e) => {
                if (e.key === "Escape") {
                  e.stopPropagation();
                  langMenuOpen = false;
                  langQuery = "";
                } else if (e.key === "Enter" && filteredLanguages.length > 0) {
                  e.preventDefault();
                  selectLanguage(filteredLanguages[0].id);
                }
              }}
            />
            <div class="lang-list">
              {#if filteredLanguages.length === 0}
                <div class="lang-empty">No matching language</div>
              {:else}
                {#each filteredLanguages as item (item.id)}
                  <button
                    type="button"
                    class="lang-option"
                    class:selected={item.id === "mermaid"}
                    onclick={() => selectLanguage(item.id)}
                  >
                    <LanguageIcon lang={item.id} size={15} />
                    <span class="lang-opt-name">{item.label}</span>
                    <span class="lang-opt-short">{item.short}</span>
                  </button>
                {/each}
              {/if}
            </div>
          </div>
        {/if}
      </div>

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
                rows={lineCount}
                spellcheck="false"
                autocapitalize="off"
                autocomplete="off"
                autocorrect="off"
                placeholder={placeholder || "flowchart LR\n    A --> B"}
                value={text}
                oninput={handleCodeInput}
                onfocus={onFocus}
                onblur={onBlur}
                onkeydown={handleCodeKeydown}
              ></textarea>
            </div>
          </div>
        </div>

        {#if focused}
          <div class="code-footer-hint" aria-hidden="true">
            <span>Tab indent</span>
            <span class="hint-sep">·</span>
            <span>Ctrl+Enter next block</span>
          </div>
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
          <div class="zoom-bar" role="group" aria-label="Diagram zoom">
            <button
              type="button"
              class="zoom-btn"
              title="Zoom out"
              disabled={zoomMode === "manual" && zoomPercent <= ZOOM_MIN}
              onclick={zoomOut}
            >
              <Icon name="minus" size={12} />
            </button>
            <button
              type="button"
              class="zoom-readout"
              class:is-active={zoomMode === "fit"}
              title={zoomMode === "fit" ? "Reset to 100%" : "Fit to panel"}
              onclick={toggleFitZoom}
            >
              {zoomMode === "fit" ? "Fit" : `${zoomPercent}%`}
            </button>
            <button
              type="button"
              class="zoom-btn"
              title="Zoom in"
              disabled={zoomMode === "manual" && zoomPercent >= ZOOM_MAX}
              onclick={zoomIn}
            >
              <Icon name="plus" size={12} />
            </button>
          </div>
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
    /* Default: Tokyo Night */
    --cb-bg: #141620;
    --cb-header: #1a1d2a;
    --cb-border: rgba(var(--ink-rgb), 0.085);
    --cb-border-focus: rgba(255, 54, 112, 0.45);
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
    box-shadow: 0 0 0 1px rgba(255, 54, 112, 0.14);
  }

  .mmd-card.theme-one-dark {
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

  .mmd-card.theme-github-dark {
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

  .mmd-card.theme-monokai {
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

  .mmd-card.theme-gruvbox {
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

  .popover-anchor {
    position: relative;
  }

  .lang-trigger {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    height: 24px;
    padding: 0 7px;
    border-radius: 6px;
    border: 1px solid transparent;
    background: transparent;
    color: var(--cb-fg);
    font-size: 12px;
    font-weight: 550;
    cursor: pointer;
    transition:
      background-color var(--dur-fast) var(--ease-out),
      border-color var(--dur-fast) var(--ease-out);
  }

  .lang-trigger:hover,
  .lang-trigger.active {
    background: rgba(var(--ink-rgb), 0.07);
    border-color: rgba(var(--ink-rgb), 0.1);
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

  /* Language dropdown popover */
  .cb-popover {
    position: absolute;
    top: calc(100% + 6px);
    left: 0;
    z-index: 40;
    width: 224px;
    padding: 6px;
    border-radius: 10px;
    background: #1d1e24;
    border: 1px solid rgba(var(--ink-rgb), 0.12);
    box-shadow: 0 14px 34px rgba(0, 0, 0, 0.48);
  }

  .lang-search {
    width: 100%;
    height: 28px;
    padding: 0 8px;
    margin-bottom: 6px;
    border-radius: 6px;
    border: 1px solid rgba(var(--ink-rgb), 0.09);
    background: rgba(0, 0, 0, 0.25);
    color: var(--text-primary);
    font-size: 12px;
    outline: none;
  }

  .lang-list {
    max-height: 240px;
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: 1px;
  }

  .lang-empty {
    padding: 10px 8px;
    color: var(--text-muted);
    font-size: 12px;
    text-align: center;
  }

  .lang-option {
    display: flex;
    align-items: center;
    gap: 8px;
    width: 100%;
    padding: 6px 8px;
    border: 0;
    border-radius: 6px;
    background: transparent;
    color: var(--text-secondary);
    font-size: 12px;
    text-align: left;
    cursor: pointer;
  }

  .lang-option:hover,
  .lang-option.selected {
    background: rgba(var(--ink-rgb), 0.08);
    color: var(--text-primary);
  }

  .lang-opt-name {
    flex: 1;
    min-width: 0;
  }

  .lang-opt-short {
    font-family: var(--font-mono);
    font-size: 10px;
    color: var(--text-muted);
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

  .code-body-inner {
    display: flex;
    align-items: stretch;
    padding: 12px 14px;
    flex: 1;
  }

  .code-body-inner.has-gutter {
    padding-left: 0;
  }

  .code-line-numbers {
    display: flex;
    flex-direction: column;
    align-items: flex-end;
    min-width: 36px;
    padding: 0 10px 0 6px;
    margin-right: 10px;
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
    overflow-x: auto;
    overflow-y: hidden;
  }

  .code-scroll.wrap {
    overflow-x: hidden;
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
    min-height: 1.6em;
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
    overflow: hidden;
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
    background: rgba(255, 54, 112, 0.24);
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

  .code-footer-hint {
    display: flex;
    align-items: center;
    justify-content: flex-end;
    gap: 5px;
    padding: 0 12px 7px;
    font-size: 10.5px;
    color: var(--cb-gutter);
    opacity: 0.85;
    user-select: none;
    pointer-events: none;
  }

  .hint-sep {
    opacity: 0.5;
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

  /* Floating zoom pill */
  .zoom-bar {
    position: absolute;
    right: 10px;
    bottom: 8px;
    display: inline-flex;
    align-items: center;
    gap: 1px;
    padding: 2px;
    border-radius: 7px;
    background: rgba(16, 17, 22, 0.82);
    border: 1px solid rgba(var(--ink-rgb), 0.09);
    backdrop-filter: blur(8px);
    opacity: 0.65;
    transition: opacity var(--dur-fast) var(--ease-out);
  }

  .mmd-preview-pane:hover .zoom-bar,
  .mmd-card.is-focused .zoom-bar,
  .zoom-bar:focus-within {
    opacity: 1;
  }

  .zoom-btn,
  .zoom-readout {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    height: 21px;
    border: 0;
    border-radius: 5px;
    background: transparent;
    color: var(--cb-fg);
    font-size: 11px;
    cursor: pointer;
    transition: background-color var(--dur-fast) var(--ease-out);
  }

  .zoom-btn {
    width: 21px;
  }

  .zoom-readout {
    min-width: 38px;
    padding: 0 6px;
    font-variant-numeric: tabular-nums;
    font-weight: 500;
  }

  .zoom-readout.is-active {
    color: #ff8fb0;
  }

  .zoom-btn:hover:not(:disabled),
  .zoom-readout:hover {
    background: rgba(var(--ink-rgb), 0.1);
  }

  .zoom-btn:disabled {
    opacity: 0.35;
    cursor: default;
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
</style>
