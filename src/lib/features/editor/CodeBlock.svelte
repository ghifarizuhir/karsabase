<script lang="ts">
  import { onDestroy } from "svelte";
  import Icon from "$lib/shared/Icon.svelte";
  import {
    getCodeLanguageMeta,
    normalizeCodeLanguage,
    type CodeLanguage,
    type CodeProps,
  } from "$lib/codeHighlight";
  import CodeEditor from "$lib/features/editor/code/CodeEditor.svelte";
  import EditorFooterHint from "$lib/features/editor/code/EditorFooterHint.svelte";
  import LanguagePicker from "$lib/features/editor/code/LanguagePicker.svelte";
  import { copyTextToClipboard } from "$lib/features/editor/code/clipboard";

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

  let editor = $state.raw<CodeEditor | null>(null);
  let picker: LanguagePicker | null = null;
  let langMenuOpen = $state(false);
  let copied = $state(false);
  let copyTimer: ReturnType<typeof setTimeout> | null = null;
  let localWrap = $state(false);

  let langMeta = $derived(getCodeLanguageMeta(language));
  let normalizedLang = $derived(normalizeCodeLanguage(language));
  let effectiveVariant = $derived(isTerminal ? "terminal" : "editor");
  let effectiveWrap = $derived(localWrap);
  let effectiveLineNumbers = $derived(!isTerminal && !localWrap);

  export async function focus(toEnd = true) {
    await editor?.focus(toEnd);
  }

  onDestroy(() => {
    if (copyTimer) clearTimeout(copyTimer);
  });

  function selectLanguage(langId: CodeLanguage) {
    onChangeProps({ language: langId === "plaintext" ? "" : langId });
  }

  async function copyCode(e: MouseEvent) {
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
    if (e.key === "Escape" && picker?.close()) {
      e.preventDefault();
      e.stopPropagation();
      return;
    }
    onKeydown(e);
  }
</script>

<div
  class="code-card variant-{effectiveVariant}"
  class:is-focused={focused}
  class:menu-open={langMenuOpen}
  class:is-wrapped={effectiveWrap}
  style={`--cb-accent: ${langMeta.color}; --cb-tab-size: ${langMeta.tabSize}; --cb-font-size: 13px;`}
>
  <div class="code-header">
    <div class="code-header-left">
      {#if effectiveVariant === "terminal"}
        <div class="term-dots" aria-hidden="true">
          <span class="dot dot-red"></span>
          <span class="dot dot-yellow"></span>
          <span class="dot dot-green"></span>
        </div>
      {/if}

      <LanguagePicker
        bind:this={picker}
        bind:open={langMenuOpen}
        language={normalizedLang}
        label={langMeta.label}
        onSelect={selectLanguage}
      />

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
        class:is-active={localWrap}
        aria-pressed={localWrap}
        title={localWrap ? "Disable word wrap" : "Wrap long lines"}
        onclick={() => (localWrap = !localWrap)}
      >
        <span>Wrap</span>
      </button>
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

  <CodeEditor
    bind:this={editor}
    {text}
    language={normalizedLang}
    {placeholder}
    showLineNumbers={effectiveLineNumbers}
    wrap={effectiveWrap}
    textareaClass="block-input"
    onInput={onChangeText}
    onKeydown={handleEditorKeydown}
    {onFocus}
    {onBlur}
  />

  {#if focused}
    <EditorFooterHint />
  {/if}
</div>

<style>
  .code-card {
    --cb-bg: var(--code-bg);
    --cb-header: var(--code-header-bg);
    --cb-border: var(--code-border);
    --cb-border-focus: var(--code-border-focus);
    --cb-fg: var(--code-fg);
    --cb-gutter: var(--code-gutter);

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
    box-shadow: 0 0 0 1px var(--code-focus-ring);
  }

  /* Visual style variants */
  .code-card.variant-terminal {
    --cb-bg: #0f1115;
    --cb-header: #161920;
    --cb-fg: #e4e4e7;
    --cb-gutter: #52525b;
    border-color: rgba(255, 255, 255, 0.11);
    box-shadow: 0 6px 20px rgba(0, 0, 0, 0.28);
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

  .cb-copy-btn.is-active {
    color: var(--text-primary);
    background: rgba(var(--ink-rgb), 0.1);
  }

  .cb-copy-btn.copied {
    color: #4ade80;
    background: rgba(74, 222, 128, 0.12);
  }
</style>
