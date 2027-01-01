<script lang="ts">
  import Icon from "$lib/shared/Icon.svelte";
  import { highlightCode, normalizeCodeLanguage } from "$lib/codeHighlight";
  import {
    isTableSeparatorLine,
    parseInlineMarkdown,
    splitTableRow,
  } from "$lib/domain/markdown";
  import { stripQuestionsFence } from "./timeline";

  interface Props {
    text: string;
  }

  let { text }: Props = $props();

  interface ListItem {
    text: string;
    indent: number;
    checked?: boolean;
  }

  type MdBlock =
    | { kind: "heading"; level: number; text: string }
    | { kind: "code"; lang: string; code: string }
    | { kind: "table"; headers: string[]; rows: string[][] }
    | { kind: "ul"; items: ListItem[] }
    | { kind: "ol"; items: ListItem[] }
    | { kind: "quote"; lines: string[] }
    | { kind: "hr" }
    | { kind: "paragraph"; text: string };

  type RichSegment =
    | { kind: "markdown"; text: string }
    | { kind: "link"; label: string; href: string };

  const SAFE_URL_RE = /^(?:https?:\/\/|mailto:)/i;
  const LINK_RE = /\[([^\]]+)\]\(([^)\s]+)\)/g;

  function splitLinks(input: string): RichSegment[] {
    const out: RichSegment[] = [];
    let last = 0;
    for (const m of input.matchAll(LINK_RE)) {
      const idx = m.index ?? 0;
      const label = m[1];
      const href = m[2];
      if (!SAFE_URL_RE.test(href)) continue;
      if (idx > last) {
        out.push({ kind: "markdown", text: input.slice(last, idx) });
      }
      out.push({ kind: "link", label, href });
      last = idx + m[0].length;
    }
    if (last < input.length) {
      out.push({ kind: "markdown", text: input.slice(last) });
    }
    return out;
  }

  function isBlockStart(lines: string[], idx: number): boolean {
    const line = lines[idx];
    if (line.trim() === "") return true;
    if (/^```/.test(line)) return true;
    if (/^(#{1,6})\s+/.test(line)) return true;
    if (/^>\s?/.test(line)) return true;
    if (/^\s*[-*+]\s+/.test(line)) return true;
    if (/^\s*\d+[.)]\s+/.test(line)) return true;
    if (/^(?:---+|\*\*\*+|___+)\s*$/.test(line.trim())) return true;
    if (
      line.includes("|") &&
      idx + 1 < lines.length &&
      isTableSeparatorLine(lines[idx + 1])
    ) {
      return true;
    }
    return false;
  }

  function parseBlocks(raw: string): MdBlock[] {
    const src = stripQuestionsFence(raw);
    const lines = src.replace(/\r\n/g, "\n").split("\n");
    const out: MdBlock[] = [];
    let i = 0;

    while (i < lines.length) {
      const line = lines[i];

      // Fenced code block
      const fenceMatch = /^```([^\s`]*)\s*$/.exec(line);
      if (fenceMatch) {
        const lang = fenceMatch[1] ?? "";
        const buf: string[] = [];
        i++;
        while (i < lines.length && !/^```\s*$/.test(lines[i])) {
          buf.push(lines[i]);
          i++;
        }
        if (i < lines.length) i++;
        out.push({ kind: "code", lang, code: buf.join("\n") });
        continue;
      }

      if (line.trim() === "") {
        i++;
        continue;
      }

      // Horizontal rule
      if (/^(?:---+|\*\*\*+|___+)\s*$/.test(line.trim())) {
        out.push({ kind: "hr" });
        i++;
        continue;
      }

      // Heading h1..h6
      const hMatch = /^(#{1,6})\s+(.*)$/.exec(line);
      if (hMatch) {
        out.push({ kind: "heading", level: hMatch[1].length, text: hMatch[2] });
        i++;
        continue;
      }

      // GFM Table
      if (
        line.includes("|") &&
        i + 1 < lines.length &&
        isTableSeparatorLine(lines[i + 1])
      ) {
        const headers = splitTableRow(line);
        i += 2;
        const rows: string[][] = [];
        while (i < lines.length && lines[i].trim() !== "" && lines[i].includes("|")) {
          const cells = splitTableRow(lines[i]);
          while (cells.length < headers.length) cells.push("");
          rows.push(cells.slice(0, headers.length));
          i++;
        }
        out.push({ kind: "table", headers, rows });
        continue;
      }

      // Blockquote
      if (/^>\s?/.test(line)) {
        const qLines: string[] = [];
        while (i < lines.length && /^>\s?/.test(lines[i])) {
          qLines.push(lines[i].replace(/^>\s?/, ""));
          i++;
        }
        out.push({ kind: "quote", lines: qLines });
        continue;
      }

      // Unordered / Task list
      if (/^\s*[-*+]\s+/.test(line)) {
        const items: ListItem[] = [];
        while (i < lines.length && /^\s*[-*+]\s+/.test(lines[i])) {
          const indentMatch = /^(\s*)[-*+]\s+(.*)$/.exec(lines[i]);
          const spaces = indentMatch ? indentMatch[1].length : 0;
          let body = indentMatch ? indentMatch[2] : lines[i];
          const taskMatch = /^\[([ xX])\]\s+(.*)$/.exec(body);
          let checked: boolean | undefined;
          if (taskMatch) {
            checked = taskMatch[1].toLowerCase() === "x";
            body = taskMatch[2];
          }
          items.push({ text: body, indent: Math.min(3, Math.floor(spaces / 2)), checked });
          i++;
        }
        out.push({ kind: "ul", items });
        continue;
      }

      // Ordered list
      if (/^\s*\d+[.)]\s+/.test(line)) {
        const items: ListItem[] = [];
        while (i < lines.length && /^\s*\d+[.)]\s+/.test(lines[i])) {
          const m = /^(\s*)\d+[.)]\s+(.*)$/.exec(lines[i]);
          const spaces = m ? m[1].length : 0;
          const body = m ? m[2] : lines[i];
          items.push({ text: body, indent: Math.min(3, Math.floor(spaces / 2)) });
          i++;
        }
        out.push({ kind: "ol", items });
        continue;
      }

      // Paragraph
      const pLines: string[] = [line];
      i++;
      while (i < lines.length && !isBlockStart(lines, i)) {
        pLines.push(lines[i]);
        i++;
      }
      out.push({ kind: "paragraph", text: pLines.join("\n") });
    }

    return out;
  }

  let blocks = $derived.by(() => parseBlocks(text));
  let copiedIdx = $state<number | null>(null);

  async function copyCode(idx: number, code: string) {
    try {
      await navigator.clipboard.writeText(code);
      copiedIdx = idx;
      setTimeout(() => {
        if (copiedIdx === idx) copiedIdx = null;
      }, 1500);
    } catch {
      // ignore clipboard errors
    }
  }
</script>

{#snippet inline(content: string)}
  {#each splitLinks(content) as seg, sIdx (sIdx)}
    {#if seg.kind === "link"}
      <a class="md-link" href={seg.href} target="_blank" rel="noopener noreferrer">{seg.label}</a>
    {:else}
      {#each parseInlineMarkdown(seg.text) as tok, tIdx (tIdx)}
        {#if tok.kind === "bold"}
          <strong>{tok.text}</strong>
        {:else if tok.kind === "italic"}
          <em>{tok.text}</em>
        {:else if tok.kind === "code"}
          <code>{tok.text}</code>
        {:else if tok.kind === "strike"}
          <del>{tok.text}</del>
        {:else}
          {tok.text}
        {/if}
      {/each}
    {/if}
  {/each}
{/snippet}

<div class="agent-md">
  {#each blocks as block, idx (idx)}
    {#if block.kind === "heading"}
      {#if block.level === 1}
        <h1 class="md-h1">{@render inline(block.text)}</h1>
      {:else if block.level === 2}
        <h2 class="md-h2">{@render inline(block.text)}</h2>
      {:else if block.level === 3}
        <h3 class="md-h3">{@render inline(block.text)}</h3>
      {:else}
        <h4 class="md-h4">{@render inline(block.text)}</h4>
      {/if}
    {:else if block.kind === "code"}
      {@const normLang = normalizeCodeLanguage(block.lang)}
      {@const tokens = highlightCode(block.code, normLang)}
      <div class="md-code-wrap">
        <div class="md-code-head">
          <span class="md-code-lang">{block.lang || "text"}</span>
          <button
            type="button"
            class="md-code-copy"
            onclick={() => void copyCode(idx, block.code)}
          >
            <Icon name={copiedIdx === idx ? "check" : "copy"} size={11} />
            <span>{copiedIdx === idx ? "Copied" : "Copy"}</span>
          </button>
        </div>
        <pre class="md-pre"><code>{#each tokens as tok, tkIdx (tkIdx)}{#if tok.kind === "plain"}{tok.text}{:else}<span class={`tok-${tok.kind}`}>{tok.text}</span>{/if}{/each}</code></pre>
      </div>
    {:else if block.kind === "table"}
      <div class="md-table-wrap">
        <table class="md-table">
          <thead>
            <tr>
              {#each block.headers as h, hIdx (hIdx)}
                <th>{@render inline(h)}</th>
              {/each}
            </tr>
          </thead>
          <tbody>
            {#each block.rows as row, rIdx (rIdx)}
              <tr>
                {#each row as cell, cIdx (cIdx)}
                  <td>{@render inline(cell)}</td>
                {/each}
              </tr>
            {/each}
          </tbody>
        </table>
      </div>
    {:else if block.kind === "ul"}
      <ul class="md-list">
        {#each block.items as item, iIdx (iIdx)}
          <li
            class:task-item={item.checked !== undefined}
            style:margin-left={item.indent > 0 ? `${item.indent * 14}px` : undefined}
          >
            {#if item.checked !== undefined}
              <span class="task-box" class:checked={item.checked} aria-hidden="true">
                {#if item.checked}
                  <Icon name="check" size={9} />
                {/if}
              </span>
              <span class:task-done={item.checked}>{@render inline(item.text)}</span>
            {:else}
              {@render inline(item.text)}
            {/if}
          </li>
        {/each}
      </ul>
    {:else if block.kind === "ol"}
      <ol class="md-list">
        {#each block.items as item, iIdx (iIdx)}
          <li style:margin-left={item.indent > 0 ? `${item.indent * 14}px` : undefined}>
            {@render inline(item.text)}
          </li>
        {/each}
      </ol>
    {:else if block.kind === "quote"}
      <blockquote class="md-quote">
        {#each block.lines as qLine, qIdx (qIdx)}
          <div>{@render inline(qLine)}</div>
        {/each}
      </blockquote>
    {:else if block.kind === "hr"}
      <hr class="md-hr" />
    {:else}
      <p class="md-p">{@render inline(block.text)}</p>
    {/if}
  {/each}
</div>

<style>
  .agent-md {
    display: flex;
    flex-direction: column;
    gap: 7px;
    font-size: 12.5px;
    line-height: 1.58;
    color: var(--text-primary);
    white-space: normal;
    word-break: break-word;
    min-width: 0;
  }

  .md-h1,
  .md-h2,
  .md-h3,
  .md-h4 {
    margin: 7px 0 2px;
    font-weight: 650;
    line-height: 1.32;
    color: var(--text-primary);
    letter-spacing: -0.01em;
  }

  .md-h1:first-child,
  .md-h2:first-child,
  .md-h3:first-child,
  .md-h4:first-child {
    margin-top: 0;
  }

  .md-h1 {
    font-size: 14.5px;
  }

  .md-h2 {
    font-size: 13.5px;
    padding-bottom: 3px;
    border-bottom: 1px solid var(--border-subtle);
  }

  .md-h3,
  .md-h4 {
    font-size: 12.5px;
  }

  .md-p {
    margin: 0;
    white-space: pre-wrap;
  }

  .md-list {
    margin: 0;
    padding-left: 18px;
    display: flex;
    flex-direction: column;
    gap: 3.5px;
  }

  .md-list li {
    line-height: 1.5;
  }

  .md-list li.task-item {
    list-style: none;
    margin-left: -16px;
    display: flex;
    align-items: baseline;
    gap: 6px;
  }

  .task-box {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 13px;
    height: 13px;
    border-radius: 3.5px;
    border: 1px solid var(--border-strong);
    background: var(--bg-input);
    flex-shrink: 0;
    transform: translateY(1px);
  }

  .task-box.checked {
    background: var(--accent-blue);
    border-color: var(--accent-blue);
    color: #fff;
  }

  .task-done {
    text-decoration: line-through;
    color: var(--text-muted);
  }

  .md-quote {
    margin: 2px 0;
    padding: 5px 10px;
    border-left: 2px solid var(--accent-blue);
    background: rgba(var(--ink-rgb), 0.03);
    color: var(--text-secondary);
    border-radius: 0 6px 6px 0;
  }

  .md-hr {
    margin: 4px 0;
    border: none;
    border-top: 1px solid var(--border-subtle);
  }

  .md-link {
    color: var(--accent-blue);
    text-decoration: none;
  }

  .md-link:hover {
    text-decoration: underline;
  }

  .agent-md :global(code) {
    font-family: var(--font-mono);
    font-size: 11px;
    padding: 1px 4px;
    border-radius: 4px;
    background: var(--inline-code-bg);
    color: var(--inline-code-color);
  }

  .agent-md :global(strong) {
    font-weight: 650;
    color: var(--text-primary);
  }

  .md-code-wrap {
    border: 1px solid var(--code-border);
    border-radius: 8px;
    overflow: hidden;
    background: var(--code-bg);
    margin: 2px 0;
  }

  .md-code-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 4px 8px;
    background: var(--code-header-bg);
    border-bottom: 1px solid var(--code-border);
    font-size: 10.5px;
    color: var(--text-secondary);
  }

  .md-code-lang {
    font-family: var(--font-mono);
  }

  .md-code-copy {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    font-size: 10.5px;
    color: var(--text-secondary);
    padding: 2px 6px;
    border-radius: 4px;
  }

  .md-code-copy:hover {
    background: var(--bg-surface);
    color: var(--text-primary);
  }

  .md-pre {
    margin: 0;
    padding: 8px 10px;
    overflow-x: auto;
    font-family: var(--font-mono);
    font-size: 11px;
    line-height: 1.48;
  }

  .md-pre code {
    padding: 0;
    background: transparent;
    color: var(--code-fg);
    font-size: inherit;
  }

  .tok-keyword { color: var(--tok-keyword); }
  .tok-string { color: var(--tok-string); }
  .tok-comment { color: var(--tok-comment); font-style: italic; }
  .tok-number { color: var(--tok-number); }
  .tok-fn { color: var(--tok-fn); }
  .tok-type { color: var(--tok-type); }
  .tok-prop { color: var(--tok-prop); }
  .tok-operator { color: var(--tok-operator); }
  .tok-punct { color: var(--tok-punct); }
  .tok-tag { color: var(--tok-tag); }
  .tok-attr { color: var(--tok-attr); }
  .tok-builtin { color: var(--tok-builtin); }
  .tok-var { color: var(--tok-var); }
  .tok-diff-add { color: var(--tok-diff-add); }
  .tok-diff-del { color: var(--tok-diff-del); }
  .tok-diff-hunk { color: var(--tok-diff-hunk); }

  .md-table-wrap {
    overflow-x: auto;
    border: 1px solid var(--border-subtle);
    border-radius: 7px;
    margin: 2px 0;
  }

  .md-table {
    width: 100%;
    border-collapse: collapse;
    font-size: 11.5px;
  }

  .md-table th,
  .md-table td {
    padding: 5px 8px;
    border-bottom: 1px solid var(--border-subtle);
    text-align: left;
    vertical-align: top;
  }

  .md-table th {
    font-weight: 600;
    background: rgba(var(--ink-rgb), 0.03);
    color: var(--text-primary);
  }

  .md-table tr:last-child td {
    border-bottom: none;
  }
</style>
