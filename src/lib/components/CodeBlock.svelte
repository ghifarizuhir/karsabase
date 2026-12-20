<script lang="ts">
  import { onDestroy, tick } from "svelte";
  import Icon from "./Icon.svelte";
  import LanguageIcon from "./LanguageIcon.svelte";
  import {
    CODE_LANGUAGES,
    getCodeLanguageMeta,
    highlightCode,
    normalizeCodeLanguage,
    type CodeProps,
  } from "$lib/codeHighlight";
  import { appSettings } from "$lib/settings.svelte";

  interface Props {
    text: string;
    language: string;
    isTerminal: boolean;
    title: string;
    focused: boolean;
    placeholder: string;
    onChangeText: (nextText: string) => void;
    onChangeProps: (patch: Partial<CodeProps>) => void;
    onFocus: () => void;
    onBlur: () => void;
    onKeydown: (e: KeyboardEvent) => void;
  }

  let {
    text,
    language,
    isTerminal,
    title,
    focused,
    placeholder,
    onChangeText,
    onChangeProps,
    onFocus,
    onBlur,
    onKeydown,
  }: Props = $props();

  let textareaEl: HTMLTextAreaElement | null = null;
  let langSearchEl: HTMLInputElement | null = $state(null);
  let langMenuOpen = $state(false);
  let langQuery = $state("");
  let copied = $state(false);
  let copyTimer: ReturnType<typeof setTimeout> | null = null;

  let langMeta = $derived(getCodeLanguageMeta(language));
  let normalizedLang = $derived(normalizeCodeLanguage(language));
  let tokens = $derived(highlightCode(text, normalizedLang));
  let lineCount = $derived(Math.max(1, text.split("\n").length));
  let effectiveVariant = $derived(isTerminal ? "terminal" : appSettings.codeVariant);
  let effectiveWrap = $derived(appSettings.codeWrap);
  let effectiveLineNumbers = $derived(
    !isTerminal && appSettings.codeLineNumbers && !appSettings.codeWrap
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

  export async function focus(toEnd = true) {
    await tick();
    if (!textareaEl) return;
    textareaEl.focus();
    const pos = toEnd ? textareaEl.value.length : 0;
    textareaEl.setSelectionRange(pos, pos);
  }

  onDestroy(() => {
    if (copyTimer) clearTimeout(copyTimer);
  });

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

  async function copyCode(e: MouseEvent) {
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
    if (e.key === "Escape" && langMenuOpen) {
      e.preventDefault();
      e.stopPropagation();
      langMenuOpen = false;
      langQuery = "";
      return;
    }

    if (e.key === "Tab" && textareaEl) {
      e.preventDefault();
      const indent = " ".repeat(langMeta.tabSize);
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
        const outdentPattern = new RegExp(`^ {1,${langMeta.tabSize}}|^\\t`);
        const outdented = lines
          .map((l, idx) => {
            const match = l.match(outdentPattern);
            const removeLen = match ? match[0].length : 0;
            if (idx === 0) firstRemoved = removeLen;
            totalRemoved += removeLen;
            return l.slice(removeLen);
          })
          .join("\n");
        const next = value.slice(0, lineStart) + outdented + value.slice(end);
        onChangeText(next);
        void tick().then(() => {
          textareaEl?.setSelectionRange(
            Math.max(lineStart, start - firstRemoved),
            Math.max(lineStart, end - totalRemoved)
          );
        });
      }
      return;
    }

    onKeydown(e);
  }
</script>

<svelte:window onclick={handleWindowClick} />

<div
  class="code-card variant-{effectiveVariant} theme-{appSettings.codeTheme}"
  class:is-focused={focused}
  class:menu-open={langMenuOpen}
  class:is-wrapped={effectiveWrap}
  style={`--cb-accent: ${langMeta.color}; --cb-tab-size: ${langMeta.tabSize}; --cb-font-size: ${appSettings.codeFontSize}px;`}
>
  {#if effectiveVariant !== "minimal"}
    <div class="code-header">
      <div class="code-header-left">
        {#if effectiveVariant === "terminal"}
          <div class="term-dots" aria-hidden="true">
            <span class="dot dot-red"></span>
            <span class="dot dot-yellow"></span>
            <span class="dot dot-green"></span>
          </div>
        {/if}

        <div class="popover-anchor">
          <button
            type="button"
            class="lang-trigger"
            class:active={langMenuOpen}
            title="Select language"
            onclick={toggleLangMenu}
          >
            <LanguageIcon lang={normalizedLang} size={15} />
            <span class="lang-label">{langMeta.label}</span>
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
                      class:selected={normalizedLang === item.id}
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

        <input
          type="text"
          class="code-title-input"
          placeholder={effectiveVariant === "terminal" ? "shell session" : "Add label..."}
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

      <div class="code-header-right">
        <button
          type="button"
          class="cb-copy-btn"
          class:copied
          title="Copy code"
          onclick={copyCode}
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
  {:else}
    <!-- Minimal floating controls -->
    <div class="minimal-toolbar">
      <div class="popover-anchor">
        <button
          type="button"
          class="min-pill"
          class:active={langMenuOpen}
          title="Select language"
          onclick={toggleLangMenu}
        >
          <LanguageIcon lang={normalizedLang} size={13} />
          <span>{langMeta.short}</span>
        </button>

        {#if langMenuOpen}
          <!-- svelte-ignore a11y_click_events_have_key_events -->
          <!-- svelte-ignore a11y_no_static_element_interactions -->
          <div class="cb-popover lang-popover pop-right" onclick={(e) => e.stopPropagation()}>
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
                    class:selected={normalizedLang === item.id}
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

      <button
        type="button"
        class="min-pill icon-only"
        class:copied
        title="Copy code"
        onclick={copyCode}
      >
        {#if copied}
          <Icon name="check" size={13} />
        {:else}
          <Icon name="copy" size={13} />
        {/if}
      </button>
    </div>
  {/if}

  <div class="code-body-inner" class:has-gutter={effectiveLineNumbers}>
    {#if effectiveLineNumbers}
      <div class="code-line-numbers" aria-hidden="true">
        {#each { length: lineCount } as _, lineIdx}
          <span class="ln">{lineIdx + 1}</span>
        {/each}
      </div>
    {/if}

    <div class="code-scroll" class:wrap={effectiveWrap}>
      <div class="code-grid" class:wrap={effectiveWrap}>
        <pre class="code-layer code-highlight" aria-hidden="true">{#each tokens as tok}<span class="tok tok-{tok.kind}">{tok.text}</span>{/each}{#if text.length === 0 || text.endsWith("\n")}{"\u00a0"}{/if}</pre>
        <textarea
          bind:this={textareaEl}
          class="code-layer code-textarea block-input"
          rows="1"
          spellcheck="false"
          autocomplete="off"
          autocapitalize="off"
          {placeholder}
          value={text}
          onfocus={onFocus}
          onblur={onBlur}
          oninput={handleCodeInput}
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

<style>
  .code-card {
    /* Default: Tokyo Night */
    --cb-bg: #141620;
    --cb-header: #1a1d2a;
    --cb-border: rgba(var(--ink-rgb), 0.085);
    --cb-border-focus: rgba(122, 162, 247, 0.48);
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
    --tok-diff-add: #9ece6a;
    --tok-diff-del: #f7768e;
    --tok-diff-hunk: #7aa2f7;

    position: relative;
    margin: 6px 0;
    border-radius: 10px;
    background: var(--cb-bg);
    border: 1px solid var(--cb-border);
    overflow: visible;
    transition:
      border-color var(--dur-fast) var(--ease-out),
      background-color var(--dur-med) var(--ease-out),
      box-shadow var(--dur-fast) var(--ease-out);
  }

  .code-card.is-focused,
  .code-card.menu-open {
    border-color: var(--cb-border-focus);
    box-shadow: 0 0 0 1px rgba(122, 162, 247, 0.14);
  }

  /* Syntax themes */
  .code-card.theme-one-dark {
    --cb-bg: #1e2127;
    --cb-header: #252932;
    --cb-border-focus: rgba(97, 175, 239, 0.45);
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
    --tok-diff-add: #98c379;
    --tok-diff-del: #e06c75;
    --tok-diff-hunk: #61afef;
  }

  .code-card.theme-github-dark {
    --cb-bg: #12161c;
    --cb-header: #191e26;
    --cb-border-focus: rgba(88, 166, 255, 0.48);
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
    --tok-diff-add: #7ee787;
    --tok-diff-del: #ffa198;
    --tok-diff-hunk: #79c0ff;
  }

  .code-card.theme-monokai {
    --cb-bg: #1d1c19;
    --cb-header: #262420;
    --cb-border-focus: rgba(166, 226, 46, 0.42);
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
    --tok-diff-add: #a6e22e;
    --tok-diff-del: #f92672;
    --tok-diff-hunk: #66d9ef;
  }

  .code-card.theme-gruvbox {
    --cb-bg: #1d1b19;
    --cb-header: #282522;
    --cb-border-focus: rgba(250, 189, 47, 0.42);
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
    --tok-diff-add: #b8bb26;
    --tok-diff-del: #fb4934;
    --tok-diff-hunk: #83a598;
  }

  /* Visual style variants */
  .code-card.variant-terminal {
    --cb-bg: #0f1115;
    --cb-header: #161920;
    border-color: rgba(var(--ink-rgb), 0.11);
    box-shadow: 0 6px 20px rgba(0, 0, 0, 0.28);
  }

  .code-card.variant-bordered {
    border-left: 3px solid var(--cb-accent);
  }

  .code-card.variant-bordered .code-header {
    background: color-mix(in srgb, var(--cb-accent) 9%, var(--cb-header));
  }

  .code-card.variant-minimal {
    border-radius: 8px;
    border-color: rgba(var(--ink-rgb), 0.06);
  }

  .code-header {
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
  }

  .code-header-left,
  .code-header-right {
    display: flex;
    align-items: center;
    gap: 6px;
    min-width: 0;
  }

  .code-header-left {
    flex: 1;
  }

  .term-dots {
    display: flex;
    align-items: center;
    gap: 5px;
    padding-right: 6px;
    margin-right: 2px;
    border-right: 1px solid rgba(var(--ink-rgb), 0.08);
  }

  .dot {
    width: 9px;
    height: 9px;
    border-radius: 999px;
    opacity: 0.72;
    transition: opacity var(--dur-fast) var(--ease-out);
  }

  .code-card:hover .dot,
  .code-card.is-focused .dot {
    opacity: 0.95;
  }

  .dot-red {
    background: #ff5f57;
  }
  .dot-yellow {
    background: #febc2e;
  }
  .dot-green {
    background: #28c840;
  }

  .popover-anchor {
    position: relative;
    display: inline-flex;
    align-items: center;
  }

  .lang-trigger {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    height: 24px;
    padding: 0 7px;
    border-radius: 6px;
    font-size: 12px;
    font-weight: 500;
    color: var(--text-primary);
    background: rgba(var(--ink-rgb), 0.04);
    border: 1px solid rgba(var(--ink-rgb), 0.07);
    white-space: nowrap;
  }

  .lang-trigger:hover,
  .lang-trigger.active {
    background: rgba(var(--ink-rgb), 0.1);
    border-color: rgba(var(--ink-rgb), 0.15);
  }

  .lang-label {
    letter-spacing: 0.01em;
  }

  .code-title-input {
    flex: 1;
    min-width: 60px;
    max-width: 240px;
    border: none;
    outline: none;
    background: transparent;
    color: var(--text-secondary);
    font-family: var(--font-mono);
    font-size: 11.5px;
    padding: 3px 6px;
    border-radius: 5px;
    transition:
      background-color var(--dur-fast) var(--ease-out),
      color var(--dur-fast) var(--ease-out);
  }

  .code-title-input::placeholder {
    color: var(--text-muted);
    opacity: 0;
    transition: opacity var(--dur-fast) var(--ease-out);
  }

  .code-card:hover .code-title-input::placeholder,
  .code-card.is-focused .code-title-input::placeholder,
  .code-title-input:focus::placeholder {
    opacity: 0.7;
  }

  .code-title-input:hover,
  .code-title-input:focus {
    background: rgba(var(--ink-rgb), 0.05);
    color: var(--text-primary);
  }

  .code-title-input:focus-visible {
    outline: none;
    box-shadow: inset 0 0 0 1px rgba(var(--ink-rgb), 0.14);
  }

  .cb-copy-btn {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 5px;
    height: 24px;
    padding: 0 8px;
    border-radius: 6px;
    font-size: 11.5px;
    color: var(--text-secondary);
    background: transparent;
  }

  .cb-copy-btn:hover {
    background: rgba(var(--ink-rgb), 0.09);
    color: var(--text-primary);
  }

  .cb-copy-btn.copied,
  .min-pill.copied {
    color: #4ade80;
    background: rgba(74, 222, 128, 0.12);
  }

  /* Minimal floating toolbar */
  .minimal-toolbar {
    position: absolute;
    top: 7px;
    right: 8px;
    z-index: 12;
    display: flex;
    align-items: center;
    gap: 4px;
    opacity: 0.52;
    transition: opacity var(--dur-fast) var(--ease-out);
  }

  .code-card.variant-minimal:hover .minimal-toolbar,
  .code-card.variant-minimal.is-focused .minimal-toolbar,
  .code-card.variant-minimal.menu-open .minimal-toolbar {
    opacity: 1;
  }

  .min-pill {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    height: 22px;
    padding: 0 7px;
    border-radius: 6px;
    font-size: 10.5px;
    font-weight: 600;
    font-family: var(--font-mono);
    color: var(--text-secondary);
    background: rgba(15, 16, 20, 0.85);
    border: 1px solid rgba(var(--ink-rgb), 0.1);
    backdrop-filter: blur(8px);
  }

  .min-pill.icon-only {
    width: 24px;
    padding: 0;
    justify-content: center;
  }

  .min-pill:hover,
  .min-pill.active {
    color: var(--text-primary);
    background: rgba(34, 36, 44, 0.96);
    border-color: rgba(var(--ink-rgb), 0.18);
  }

  /* Language Popover */
  .cb-popover {
    position: absolute;
    top: calc(100% + 6px);
    left: 0;
    z-index: 60;
    background: #1f2024;
    border: 1px solid rgba(var(--ink-rgb), 0.13);
    border-radius: 10px;
    box-shadow: 0 14px 36px rgba(0, 0, 0, 0.58);
    padding: 6px;
    transform-origin: top left;
    animation: cbPopIn var(--dur-fast) var(--ease-out);
  }

  .cb-popover.pop-right {
    left: auto;
    right: 0;
    transform-origin: top right;
  }

  @keyframes cbPopIn {
    from {
      opacity: 0;
      transform: translateY(-4px) scale(0.97);
    }
    to {
      opacity: 1;
      transform: translateY(0) scale(1);
    }
  }

  .lang-popover {
    width: 224px;
    display: flex;
    flex-direction: column;
    gap: 5px;
  }

  .lang-search {
    width: 100%;
    padding: 5px 8px;
    border-radius: 6px;
    border: 1px solid rgba(var(--ink-rgb), 0.09);
    background: rgba(0, 0, 0, 0.28);
    color: var(--text-primary);
    font-size: 12px;
    outline: none;
  }

  .lang-search:focus {
    border-color: rgba(96, 165, 250, 0.55);
  }

  .lang-list {
    max-height: 240px;
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: 1px;
  }

  .lang-empty {
    padding: 8px;
    font-size: 12px;
    color: var(--text-muted);
    text-align: center;
  }

  .lang-option {
    display: flex;
    align-items: center;
    gap: 8px;
    width: 100%;
    padding: 5px 8px;
    border-radius: 6px;
    font-size: 12.5px;
    color: var(--text-primary);
    text-align: left;
  }

  .lang-option:hover {
    background: rgba(var(--ink-rgb), 0.08);
  }

  .lang-option.selected {
    background: rgba(59, 130, 246, 0.18);
    color: #93c5fd;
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

  /* Code content & live syntax highlight overlay */
  .code-body-inner {
    display: flex;
    align-items: flex-start;
    padding: 12px 14px;
  }

  .code-card.variant-minimal .code-body-inner {
    padding: 11px 14px;
  }

  .code-body-inner.has-gutter {
    padding-left: 0;
  }

  .code-line-numbers {
    display: flex;
    flex-direction: column;
    align-items: flex-end;
    min-width: 40px;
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
    tab-size: var(--cb-tab-size, 2);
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
    background: rgba(96, 165, 250, 0.28);
  }

  .code-textarea::placeholder {
    color: var(--cb-gutter);
    -webkit-text-fill-color: var(--cb-gutter);
    opacity: 0.72;
  }

  .code-textarea:focus-visible {
    outline: none;
  }

  /* Syntax token classes */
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
  .tok-diff-add {
    color: var(--tok-diff-add);
  }
  .tok-diff-del {
    color: var(--tok-diff-del);
  }
  .tok-diff-hunk {
    color: var(--tok-diff-hunk);
    font-weight: 600;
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
</style>
