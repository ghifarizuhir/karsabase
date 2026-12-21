<script lang="ts">
  import { tick } from "svelte";
  import { getCodeLanguageMeta, highlightCode } from "$lib/codeHighlight";
  import { applyTabIndent } from "./editorKeys";

  interface Props {
    text: string;
    language: string;
    placeholder?: string;
    rows?: number;
    showLineNumbers?: boolean;
    wrap?: boolean;
    textareaClass?: string;
    tabSize?: number;
    onInput: (value: string) => void;
    onKeydown?: (e: KeyboardEvent) => void;
    onFocus?: () => void;
    onBlur?: () => void;
  }

  let {
    text,
    language,
    placeholder = "",
    rows = 1,
    showLineNumbers = true,
    wrap = false,
    textareaClass = "",
    tabSize,
    onInput,
    onKeydown,
    onFocus,
    onBlur,
  }: Props = $props();

  let textareaEl = $state<HTMLTextAreaElement | null>(null);
  let tokens = $derived(highlightCode(text, language));
  let lineCount = $derived(Math.max(1, text.split("\n").length));
  let effectiveTabSize = $derived(tabSize ?? getCodeLanguageMeta(language).tabSize);

  /** Focuses the textarea. `toEnd = null` keeps the existing selection. */
  export async function focus(toEnd: boolean | null = true) {
    await tick();
    if (!textareaEl) return;
    textareaEl.focus();
    if (toEnd === null) return;
    const pos = toEnd ? textareaEl.value.length : 0;
    textareaEl.setSelectionRange(pos, pos);
  }

  function handleInput(e: Event) {
    onInput((e.currentTarget as HTMLTextAreaElement).value);
  }

  function handleKeydown(e: KeyboardEvent) {
    if (e.key === "Tab" && textareaEl) {
      e.preventDefault();
      const start = textareaEl.selectionStart ?? 0;
      const end = textareaEl.selectionEnd ?? start;
      const next = applyTabIndent(
        textareaEl.value,
        start,
        end,
        e.shiftKey,
        effectiveTabSize
      );
      if (next.value !== textareaEl.value) {
        onInput(next.value);
      }
      void tick().then(() => {
        textareaEl?.setSelectionRange(next.selectionStart, next.selectionEnd);
      });
      return;
    }
    onKeydown?.(e);
  }
</script>

<div class="code-body-inner" class:has-gutter={showLineNumbers}>
  {#if showLineNumbers}
    <div class="code-line-numbers" aria-hidden="true">
      {#each { length: lineCount } as _, i}
        <span class="ln">{i + 1}</span>
      {/each}
    </div>
  {/if}

  <div class="code-scroll" class:wrap>
    <div class="code-grid" class:wrap>
      <pre class="code-layer code-highlight" aria-hidden="true">{#each tokens as tok}<span class="tok tok-{tok.kind}">{tok.text}</span>{/each}{#if text.length === 0 || text.endsWith("\n")}{"\u00a0"}{/if}</pre>

      <textarea
        bind:this={textareaEl}
        class={`code-layer code-textarea ${textareaClass}`.trim()}
        {rows}
        spellcheck="false"
        autocomplete="off"
        autocapitalize="off"
        autocorrect="off"
        {placeholder}
        value={text}
        oninput={handleInput}
        onkeydown={handleKeydown}
        onfocus={onFocus}
        onblur={onBlur}
      ></textarea>
    </div>
  </div>
</div>

<style>
  .code-body-inner {
    display: flex;
    align-items: flex-start;
    padding: 12px 14px;
  }

  .code-body-inner.has-gutter {
    padding-left: 0;
  }

  .code-line-numbers {
    display: flex;
    flex-direction: column;
    align-items: flex-end;
    min-width: var(--cb-gutter-min, 40px);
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
    background: var(--cb-selection, rgba(96, 165, 250, 0.28));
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
</style>
