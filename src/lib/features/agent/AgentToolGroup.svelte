<script lang="ts">
  import Icon from "$lib/shared/Icon.svelte";
  import type { NormalizedToolCall } from "./timeline";

  interface Props {
    tools: NormalizedToolCall[];
    summary: string;
    errorCount: number;
    runningCount: number;
    latestActive: NormalizedToolCall | null;
    expanded: boolean;
    onToggle: () => void;
  }

  let {
    tools,
    summary,
    errorCount,
    runningCount,
    latestActive,
    expanded,
    onToggle,
  }: Props = $props();

  let expandedRowIds = $state<Record<number, boolean>>({});

  function toggleRow(id: number) {
    expandedRowIds = { ...expandedRowIds, [id]: !expandedRowIds[id] };
  }
</script>

<div class="tool-group" class:err={errorCount > 0} class:running={runningCount > 0}>
  <button
    type="button"
    class="tool-group-toggle"
    aria-expanded={expanded}
    onclick={onToggle}
  >
    <span class="tool-chevron" class:open={expanded} aria-hidden="true">
      <Icon name="chevron-right" size={11} />
    </span>
    {#if runningCount > 0}
      <span class="live-dot" aria-hidden="true"></span>
    {/if}
    <span class="tool-group-count">
      {tools.length} {tools.length === 1 ? "step" : "steps"}
    </span>
    {#if summary}
      <span class="tool-group-summary">{summary}</span>
    {/if}
    {#if errorCount > 0}
      <span class="tool-group-badge err">{errorCount} err</span>
    {:else if runningCount === 0}
      <span class="tool-done-icon" aria-hidden="true">
        <Icon name="check" size={11} />
      </span>
    {/if}
  </button>

  {#if !expanded && latestActive}
    <div class="live-preview">
      <span class="row-icon" aria-hidden="true">
        <Icon name={latestActive.icon} size={11} />
      </span>
      <span class="live-name">{latestActive.name}</span>
      {#if latestActive.summary}
        <span class="live-summary">{latestActive.summary}</span>
      {/if}
    </div>
  {/if}

  {#if expanded}
    <div class="tool-group-list">
      {#each tools as tool (tool.id)}
        {@const rowOpen = Boolean(expandedRowIds[tool.id])}
        <div class="tool-item" class:err={tool.state === "error"}>
          <button
            type="button"
            class="tool-row"
            disabled={!tool.summary}
            onclick={() => tool.summary && toggleRow(tool.id)}
            title={tool.summary || tool.name}
          >
            <span class={`row-icon cat-${tool.category}`} aria-hidden="true">
              <Icon name={tool.icon} size={11} />
            </span>
            <span class="tool-name">{tool.name}</span>
            {#if tool.summary && !rowOpen}
              <span class="tool-summary">{tool.summary}</span>
            {/if}
            <span class={`tool-state ${tool.state}`}>
              {#if tool.state === "running"}
                <span class="mini-dot" aria-hidden="true"></span>
              {:else if tool.state === "error"}
                <Icon name="x" size={10} />
              {:else}
                <Icon name="check" size={10} />
              {/if}
            </span>
          </button>
          {#if rowOpen && tool.summary}
            <pre class="tool-full-arg">{tool.summary}</pre>
          {/if}
        </div>
      {/each}
    </div>
  {/if}
</div>

<style>
  .tool-group {
    border: 1px solid var(--border-subtle);
    border-radius: 8px;
    background: rgba(var(--ink-rgb), 0.02);
    overflow: hidden;
  }

  .tool-group.running {
    border-color: var(--status-info-border);
    background: var(--status-info-bg);
  }

  .tool-group.err {
    border-color: var(--status-danger-border);
  }

  .tool-group-toggle {
    width: 100%;
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 6px 9px;
    background: transparent;
    color: var(--text-secondary);
    font-size: 11.5px;
    text-align: left;
    min-width: 0;
  }

  .tool-group-toggle:hover {
    background: rgba(var(--ink-rgb), 0.035);
    color: var(--text-primary);
  }

  .tool-chevron {
    display: inline-flex;
    transition: transform var(--dur-fast) var(--ease-out);
    flex-shrink: 0;
    opacity: 0.7;
  }

  .tool-chevron.open {
    transform: rotate(90deg);
  }

  .live-dot,
  .mini-dot {
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: var(--accent-blue);
    flex-shrink: 0;
    animation: agentPulse 1.3s ease-in-out infinite;
  }

  .tool-group-count {
    font-weight: 600;
    color: var(--text-primary);
    flex-shrink: 0;
  }

  .tool-group-summary {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-family: var(--font-mono);
    font-size: 10.5px;
    color: var(--text-muted);
  }

  .tool-done-icon {
    display: inline-flex;
    color: var(--status-success-fg);
    opacity: 0.85;
    flex-shrink: 0;
  }

  .tool-group-badge {
    font-size: 10px;
    font-weight: 600;
    padding: 1px 6px;
    border-radius: 99px;
    flex-shrink: 0;
  }

  .tool-group-badge.err {
    background: var(--status-danger-bg);
    color: var(--status-danger-fg);
  }

  .live-preview {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 4px 9px 6px 25px;
    font-size: 11px;
    color: var(--text-secondary);
    min-width: 0;
  }

  .live-name {
    font-family: var(--font-mono);
    font-weight: 600;
    color: var(--status-info-fg);
    flex-shrink: 0;
  }

  .live-summary {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-family: var(--font-mono);
    font-size: 10.5px;
  }

  .tool-group-list {
    display: flex;
    flex-direction: column;
    gap: 2px;
    padding: 4px 5px 5px;
    border-top: 1px solid var(--border-subtle);
  }

  .tool-item {
    border-radius: 6px;
    overflow: hidden;
  }

  .tool-row {
    width: 100%;
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 4px 6px;
    border-radius: 6px;
    font-size: 11px;
    color: var(--text-secondary);
    text-align: left;
    min-width: 0;
  }

  .tool-row:hover:not(:disabled) {
    background: rgba(var(--ink-rgb), 0.045);
    color: var(--text-primary);
  }

  .tool-row:disabled {
    cursor: default;
  }

  .row-icon {
    display: inline-flex;
    color: var(--text-muted);
    flex-shrink: 0;
  }

  .row-icon.cat-karsabase {
    color: var(--status-warn-fg);
  }

  .row-icon.cat-shell {
    color: var(--status-info-fg);
  }

  .row-icon.cat-write {
    color: var(--status-success-fg);
  }

  .tool-name {
    font-family: var(--font-mono);
    font-weight: 600;
    color: var(--text-primary);
    flex-shrink: 0;
  }

  .tool-summary {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-family: var(--font-mono);
    font-size: 10.5px;
    color: var(--text-muted);
  }

  .tool-state {
    display: inline-flex;
    align-items: center;
    margin-left: auto;
    flex-shrink: 0;
  }

  .tool-state.done {
    color: var(--status-success-fg);
    opacity: 0.75;
  }

  .tool-state.error {
    color: var(--status-danger-fg);
  }

  .tool-item.err .tool-name {
    color: var(--status-danger-fg);
  }

  .tool-full-arg {
    margin: 2px 6px 5px 22px;
    padding: 6px 8px;
    border-radius: 6px;
    border: 1px solid var(--code-border);
    background: var(--code-bg);
    color: var(--code-fg);
    font-family: var(--font-mono);
    font-size: 10.5px;
    line-height: 1.45;
    white-space: pre-wrap;
    word-break: break-all;
    max-height: 140px;
    overflow-y: auto;
  }
</style>
