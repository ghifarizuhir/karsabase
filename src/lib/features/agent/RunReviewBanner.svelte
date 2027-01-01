<script lang="ts">
  import Icon from "$lib/shared/Icon.svelte";
  import { getRepoGitDiffStat } from "$lib/api/agentRunner";
  import type { RepoGitStatus } from "$lib/domain/types";

  interface Props {
    spaceId: string;
    taskId: string;
    isAgentBusy?: boolean;
    onApproveDone: () => void | Promise<void>;
    onRequestRevision: (feedback: string) => void | Promise<void>;
    onOpenRunLog: () => void;
  }

  let {
    spaceId,
    taskId,
    isAgentBusy = false,
    onApproveDone,
    onRequestRevision,
    onOpenRunLog,
  }: Props = $props();

  let gitStatus = $state<RepoGitStatus | null>(null);
  let showFiles = $state(false);
  let showReviseInput = $state(false);
  let reviseFeedback = $state("");

  $effect(() => {
    const _key = `${spaceId}:${taskId}`;
    void _key;
    let cancelled = false;
    void getRepoGitDiffStat(spaceId)
      .then((res) => {
        if (!cancelled) gitStatus = res;
      })
      .catch(() => {
        if (!cancelled) gitStatus = null;
      });
    return () => {
      cancelled = true;
    };
  });

  function diffTone(status: string): "add" | "del" | "mod" {
    const s = status.trim().toUpperCase();
    if (s.includes("D")) return "del";
    if (s.includes("A") || s.includes("?")) return "add";
    return "mod";
  }

  function submitRevision() {
    const text = reviseFeedback.trim();
    if (!text || isAgentBusy) return;
    showReviseInput = false;
    reviseFeedback = "";
    void onRequestRevision(text);
  }
</script>

<div class="review-banner">
  <div class="review-top">
    <div class="review-copy">
      <strong>Ready for Review</strong>
      {#if gitStatus?.is_git_repo}
        <span class="review-meta">
          Branch <code>{gitStatus.branch ?? "HEAD"}</code> ·
          {gitStatus.changed_files.length} changed
          {gitStatus.changed_files.length === 1 ? "file" : "files"}
        </span>
      {:else}
        <span class="review-meta">Review the agent summary before marking Done.</span>
      {/if}
    </div>
    <div class="review-actions">
      {#if gitStatus?.is_git_repo && gitStatus.changed_files.length > 0}
        <button type="button" class="btn-ghost" onclick={() => (showFiles = !showFiles)}>
          <Icon name="code" size={12} />
          <span>{showFiles ? "Hide diff" : `Files (${gitStatus.changed_files.length})`}</span>
        </button>
      {/if}
      <button type="button" class="btn-ghost" onclick={onOpenRunLog}>
        <Icon name="clock" size={12} />
        <span>Run Log</span>
      </button>
      <button
        type="button"
        class="btn-secondary"
        disabled={isAgentBusy}
        onclick={() => (showReviseInput = !showReviseInput)}
      >
        Request Revision
      </button>
      <button type="button" class="btn-approve" onclick={() => void onApproveDone()}>
        <Icon name="check" size={12} />
        <span>Approve → Done</span>
      </button>
    </div>
  </div>

  {#if showFiles && gitStatus?.changed_files.length}
    <div class="diff-list">
      {#each gitStatus.changed_files as f (`${f.status}:${f.path}`)}
        <div class="diff-row">
          <span class={`diff-code ${diffTone(f.status)}`}>{f.status}</span>
          <span class="diff-path">{f.path}</span>
        </div>
      {/each}
      {#if gitStatus.diff_stat}
        <pre class="diff-stat">{gitStatus.diff_stat}</pre>
      {/if}
    </div>
  {/if}

  {#if showReviseInput}
    <div class="revise-row">
      <input
        type="text"
        class="revise-input"
        placeholder="Describe what needs to be fixed or adjusted…"
        bind:value={reviseFeedback}
        onkeydown={(e) => {
          if (e.key === "Enter") submitRevision();
        }}
      />
      <button
        type="button"
        class="btn-secondary"
        disabled={!reviseFeedback.trim() || isAgentBusy}
        onclick={submitRevision}
      >
        Send
      </button>
    </div>
  {/if}
</div>

<style>
  .review-banner {
    margin-bottom: 16px;
    padding: 12px 14px;
    border-radius: 12px;
    border: 1px solid var(--status-success-border);
    background: var(--status-success-bg);
    display: flex;
    flex-direction: column;
    gap: 10px;
  }

  .review-top {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    flex-wrap: wrap;
  }

  .review-copy {
    display: flex;
    flex-direction: column;
    gap: 2px;
    font-size: 12.5px;
    color: var(--text-primary);
  }

  .review-meta {
    font-size: 11.5px;
    color: var(--text-secondary);
  }

  .review-meta code {
    font-family: var(--font-mono);
    font-size: 10.5px;
    padding: 1px 4px;
    border-radius: 4px;
    background: var(--inline-code-bg);
    color: var(--inline-code-color);
  }

  .review-actions {
    display: flex;
    align-items: center;
    gap: 6px;
    flex-wrap: wrap;
  }

  .btn-ghost,
  .btn-secondary,
  .btn-approve {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    height: 28px;
    padding: 0 10px;
    border-radius: 7px;
    font-size: 11.5px;
    font-weight: 600;
    font-family: inherit;
    cursor: pointer;
    border: 1px solid transparent;
  }

  .btn-ghost {
    background: rgba(var(--ink-rgb), 0.06);
    color: var(--text-secondary);
  }

  .btn-ghost:hover {
    background: rgba(var(--ink-rgb), 0.11);
    color: var(--text-primary);
  }

  .btn-secondary {
    background: var(--bg-surface);
    color: var(--text-primary);
    border-color: var(--border-strong);
  }

  .btn-secondary:hover:not(:disabled) {
    background: var(--bg-surface-hover);
  }

  .btn-secondary:disabled {
    opacity: 0.45;
    cursor: not-allowed;
  }

  .btn-approve {
    background: var(--accent-green);
    color: #052e16;
  }

  :global(:root[data-theme="light"]) .btn-approve {
    color: #fff;
  }

  .btn-approve:hover {
    filter: brightness(1.06);
  }

  .diff-list {
    padding: 8px 10px;
    border-radius: 8px;
    border: 1px solid var(--code-border);
    background: var(--code-bg);
    display: flex;
    flex-direction: column;
    gap: 4px;
    font-family: var(--font-mono);
    font-size: 11px;
    max-height: 220px;
    overflow-y: auto;
  }

  .diff-row {
    display: flex;
    gap: 8px;
  }

  .diff-code {
    min-width: 22px;
    font-weight: 600;
  }

  .diff-code.add {
    color: var(--tok-diff-add);
  }

  .diff-code.del {
    color: var(--tok-diff-del);
  }

  .diff-code.mod {
    color: var(--status-warn-fg);
  }

  .diff-path {
    color: var(--code-fg);
  }

  .diff-stat {
    margin: 6px 0 0;
    padding-top: 6px;
    border-top: 1px solid var(--border-subtle);
    color: var(--text-secondary);
    white-space: pre-wrap;
  }

  .revise-row {
    display: flex;
    gap: 6px;
  }

  .revise-input {
    flex: 1;
    height: 28px;
    padding: 0 10px;
    border-radius: 7px;
    border: 1px solid var(--border-strong);
    background: var(--bg-input);
    color: var(--text-primary);
    font-size: 12px;
    font-family: inherit;
  }
</style>
