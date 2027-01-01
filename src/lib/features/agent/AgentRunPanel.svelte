<script lang="ts">
  import Icon from "$lib/shared/Icon.svelte";
  import AgentComposer from "./AgentComposer.svelte";
  import AgentMarkdown from "./AgentMarkdown.svelte";
  import AgentPopoverPicker, { type PopoverOption } from "./AgentPopoverPicker.svelte";
  import AgentQuestionCard from "./AgentQuestionCard.svelte";
  import AgentToolGroup from "./AgentToolGroup.svelte";
  import {
    buildTimeline,
    formatRelativeTime,
    modeLabel,
    statusLabel,
  } from "./timeline";
  import type { ObjectSummary, ObjectType } from "$lib/domain/types";
  import type { AgentRunStore } from "$lib/stores/agentRun.svelte";

  interface Props {
    spaceId: string;
    spaceName: string;
    targetObject: ObjectSummary | null;
    targetObjectType: ObjectType | null;
    agentRun: AgentRunStore;
    onOpenSettings?: () => void;
    onGenerateRoadmap?: () => void | Promise<void>;
    onRunTask?: () => void | Promise<void>;
  }

  let {
    spaceId,
    spaceName,
    targetObject,
    targetObjectType,
    agentRun,
    onOpenSettings,
    onGenerateRoadmap,
    onRunTask,
  }: Props = $props();

  let promptDraft = $state("");
  let scopeDetached = $state(false);
  let timelineEl = $state<HTMLDivElement | null>(null);
  let isNearBottom = $state(true);
  let expandedToolGroups = $state<Record<string, boolean>>({});
  let copiedTurnKey = $state<string | null>(null);

  let runs = $derived(agentRun.runsForSpace(spaceId));
  let activeRun = $derived(agentRun.activeRunForSpace(spaceId));
  let currentRun = $derived(agentRun.selectedRun(spaceId));
  let events = $derived(agentRun.eventsForRun(currentRun?.id ?? null));
  let isCurrentActive = $derived(Boolean(currentRun && currentRun.status === "running"));

  let timelineItems = $derived(
    buildTimeline(events, agentRun.showRawOutput, isCurrentActive)
  );

  let activeToolLabel = $derived.by(() => {
    if (!isCurrentActive) return null;
    for (let i = timelineItems.length - 1; i >= 0; i--) {
      const item = timelineItems[i];
      if (item.kind === "tool_group" && item.latestActive) {
        return item.latestActive.summary
          ? `${item.latestActive.name} ${item.latestActive.summary}`
          : item.latestActive.name;
      }
    }
    return null;
  });

  let pendingQuestions = $derived(
    currentRun?.status === "waiting_input"
      ? agentRun.questionsForRun(currentRun.id)
      : []
  );

  let canResume = $derived(
    Boolean(
      currentRun &&
        currentRun.status !== "running" &&
        currentRun.external_session_id
    )
  );

  let selectedAdapter = $derived(
    agentRun.adapters.find((a) => a.id === agentRun.selectedAdapterId) ?? null
  );

  // Reset per-space UI state when switching space or target object.
  $effect(() => {
    const _sid = spaceId;
    void _sid;
    expandedToolGroups = {};
    isNearBottom = true;
  });

  $effect(() => {
    const _oid = targetObject?.id;
    void _oid;
    scopeDetached = false;
  });

  // Auto-load models when switching adapters.
  $effect(() => {
    const id = agentRun.selectedAdapterId;
    if (id && !agentRun.modelsByAdapter[id]) {
      void agentRun.refreshModels(id);
    }
  });

  // Smart sticky scroll: only scroll to bottom when the user hasn't scrolled up.
  $effect(() => {
    const _len = events.length;
    const _run = currentRun?.id;
    void _len;
    void _run;
    if (timelineEl && isNearBottom) {
      queueMicrotask(() => {
        if (timelineEl) timelineEl.scrollTop = timelineEl.scrollHeight;
      });
    }
  });

  function handleScroll() {
    if (!timelineEl) return;
    const dist = timelineEl.scrollHeight - timelineEl.scrollTop - timelineEl.clientHeight;
    isNearBottom = dist < 48;
  }

  function jumpToBottom() {
    if (!timelineEl) return;
    timelineEl.scrollTo({ top: timelineEl.scrollHeight, behavior: "smooth" });
    isNearBottom = true;
  }

  function toggleToolGroup(key: string) {
    expandedToolGroups = {
      ...expandedToolGroups,
      [key]: !expandedToolGroups[key],
    };
  }

  function dotForStatus(status: string | undefined): "ok" | "warn" | "info" | "danger" | "muted" {
    switch (status) {
      case "running":
        return "info";
      case "waiting_input":
        return "warn";
      case "completed":
        return "ok";
      case "failed":
      case "cancelled":
        return "danger";
      default:
        return "muted";
    }
  }

  let historyOptions = $derived.by((): PopoverOption[] => {
    const opts: PopoverOption[] = [
      {
        value: "__new__",
        label: "New conversation",
        detail: "Start a fresh agent run",
        dot: "muted",
      },
    ];
    for (const r of runs) {
      opts.push({
        value: r.id,
        label: r.prompt_summary || modeLabel(r.mode),
        detail: `${r.adapter} · ${statusLabel(r.status)} · ${formatRelativeTime(r.started_at)}`,
        badge: r.mode !== "custom" ? modeLabel(r.mode) : undefined,
        dot: dotForStatus(r.status),
      });
    }
    return opts;
  });

  let headerTitle = $derived(
    currentRun ? (currentRun.prompt_summary || modeLabel(currentRun.mode)) : "New conversation"
  );

  async function handleSubmit() {
    const text = promptDraft.trim();
    if (!text || !spaceId || agentRun.isStarting) return;

    isNearBottom = true;

    if (canResume && currentRun) {
      const ok = await agentRun.replyRun(currentRun.id, spaceId, text);
      if (ok) promptDraft = "";
      return;
    }

    const created = await agentRun.startRun({
      space_id: spaceId,
      adapter: agentRun.selectedAdapterId,
      mode: "custom",
      prompt: text,
      target_object_id: scopeDetached ? null : (targetObject?.id ?? null),
    });
    if (created) {
      promptDraft = "";
    }
  }

  async function copyAssistantText(key: string, text: string) {
    try {
      await navigator.clipboard.writeText(text);
      copiedTurnKey = key;
      setTimeout(() => {
        if (copiedTurnKey === key) copiedTurnKey = null;
      }, 1500);
    } catch {
      // ignore clipboard errors
    }
  }

  interface QuickAction {
    icon: "sparkles" | "board" | "task" | "search" | "layers";
    title: string;
    subtitle: string;
    onClick: () => void;
  }

  let quickActions = $derived.by((): QuickAction[] => {
    const list: QuickAction[] = [];
    const typeKey = targetObjectType?.key?.toLowerCase();

    if (typeKey === "board" && onGenerateRoadmap) {
      list.push({
        icon: "sparkles",
        title: "Generate Roadmap",
        subtitle: "Turn this board into ADRs, Specs, and phased Tasks",
        onClick: () => void onGenerateRoadmap(),
      });
      list.push({
        icon: "search",
        title: "Critique architecture",
        subtitle: "Spot missing components, risks, or unclear boundaries",
        onClick: () => {
          promptDraft = "Review the current architecture board and identify gaps, risks, or missing components.";
        },
      });
    } else if (typeKey === "task" && onRunTask) {
      list.push({
        icon: "task",
        title: "Implement this task",
        subtitle: "Run focused build flow for this task & inspect git diff",
        onClick: () => void onRunTask(),
      });
      list.push({
        icon: "search",
        title: "Refine acceptance criteria",
        subtitle: "Tighten scope, edge cases, and verification steps",
        onClick: () => {
          promptDraft = "Review this task and propose concrete acceptance criteria and edge cases to test.";
        },
      });
    } else {
      list.push({
        icon: "sparkles",
        title: "Summarize blueprint status",
        subtitle: "Inspect briefs, boards, specs, and open tasks",
        onClick: () => {
          promptDraft = "Inspect the current project blueprint and summarize what exists and what is missing.";
        },
      });
      list.push({
        icon: "layers",
        title: "Propose next tasks",
        subtitle: "Suggest concrete next milestones from the blueprint",
        onClick: () => {
          promptDraft = "Review the project blueprint and propose the highest-priority next tasks.";
        },
      });
    }
    return list;
  });
</script>

<div class="agent-dock">
  <header class="dock-header">
    <AgentPopoverPicker
      variant="header"
      direction="down"
      value={currentRun?.id ?? "__new__"}
      displayLabel={headerTitle}
      displayDot={dotForStatus(currentRun?.status)}
      options={historyOptions}
      ariaLabel="Conversation history"
      searchable={runs.length > 5}
      searchPlaceholder="Search runs…"
      onSelect={(val) => {
        if (val === "__new__") {
          agentRun.startNewRunDraft();
        } else {
          void agentRun.selectRun(val);
        }
      }}
    />

    <div class="header-actions">
      <button
        type="button"
        class="icon-btn"
        title="New conversation"
        aria-label="New conversation"
        disabled={Boolean(activeRun)}
        onclick={() => agentRun.startNewRunDraft()}
      >
        <Icon name="plus" size={14} />
      </button>
      <button
        type="button"
        class="icon-btn"
        class:active={agentRun.showRawOutput}
        title="Toggle raw CLI output & debug logs"
        aria-label="Toggle raw CLI output"
        onclick={() => (agentRun.showRawOutput = !agentRun.showRawOutput)}
      >
        <Icon name="terminal" size={13} />
      </button>
      {#if onOpenSettings}
        <button
          type="button"
          class="icon-btn"
          title="Agent Runner settings & API keys"
          aria-label="Agent Runner settings"
          onclick={onOpenSettings}
        >
          <Icon name="settings" size={13} />
        </button>
      {/if}
    </div>
  </header>

  {#if selectedAdapter && !selectedAdapter.available}
    <div class="notice-card">
      <div class="notice-head">
        <Icon name="alert-triangle" size={13} />
        <strong>{selectedAdapter.label} not found</strong>
      </div>
      <p>{selectedAdapter.install_hint}</p>
      <div class="notice-actions">
        <button
          type="button"
          class="notice-btn"
          onclick={() => void agentRun.refreshAdapters()}
        >
          Recheck
        </button>
        {#if onOpenSettings}
          <button type="button" class="notice-btn" onclick={onOpenSettings}>
            Settings
          </button>
        {/if}
      </div>
    </div>
  {/if}

  {#if agentRun.error}
    <div class="error-card">
      <span>{agentRun.error}</span>
      <button type="button" aria-label="Dismiss error" onclick={() => (agentRun.error = null)}>
        <Icon name="x" size={12} />
      </button>
    </div>
  {/if}

  <div class="timeline-wrap">
    <div class="timeline" bind:this={timelineEl} onscroll={handleScroll}>
      {#if !currentRun}
        <div class="empty-state">
          <div class="empty-hero">
            <span class="empty-badge" aria-hidden="true">
              <Icon name="sparkles" size={14} />
            </span>
            <div class="empty-heading">
              <div class="empty-title">{spaceName} Agent</div>
              <div class="empty-sub">
                Local <code>{agentRun.selectedAdapterId}</code> CLI with scoped blueprint access
              </div>
            </div>
          </div>

          <div class="quick-actions">
            {#each quickActions as act (act.title)}
              <button type="button" class="quick-card" onclick={act.onClick}>
                <span class="quick-icon" aria-hidden="true">
                  <Icon name={act.icon} size={13} />
                </span>
                <span class="quick-copy">
                  <span class="quick-title">{act.title}</span>
                  <span class="quick-sub">{act.subtitle}</span>
                </span>
              </button>
            {/each}
          </div>
        </div>
      {:else if timelineItems.length === 0 && isCurrentActive}
        <div class="working-line">
          <span class="working-dot" aria-hidden="true"></span>
          <span>Starting {currentRun.adapter}…</span>
        </div>
      {:else}
        {#each timelineItems as item (item.key)}
          {#if item.kind === "tool_group"}
            <AgentToolGroup
              tools={item.tools}
              summary={item.summary}
              errorCount={item.errorCount}
              runningCount={item.runningCount}
              latestActive={item.latestActive}
              expanded={Boolean(expandedToolGroups[item.key])}
              onToggle={() => toggleToolGroup(item.key)}
            />
          {:else if item.kind === "user"}
            <div class="turn-user">
              {#if item.isFirstUser && currentRun.mode !== "custom"}
                <span class="mode-tag">{modeLabel(currentRun.mode)}</span>
              {/if}
              <div class="user-text">{item.text}</div>
            </div>
          {:else if item.kind === "assistant"}
            <div class="turn-assistant">
              <AgentMarkdown text={item.text} />
              <div class="turn-meta">
                <button
                  type="button"
                  class="meta-action"
                  onclick={() => void copyAssistantText(item.key, item.text)}
                >
                  <Icon name={copiedTurnKey === item.key ? "check" : "copy"} size={11} />
                  <span>{copiedTurnKey === item.key ? "Copied" : "Copy"}</span>
                </button>
                <span class="meta-time">{formatRelativeTime(item.ts)}</span>
              </div>
            </div>
          {:else if item.kind === "raw_step"}
            <div class="step-line">
              <span class="step-dot" aria-hidden="true"></span>
              <span>{item.label}</span>
            </div>
          {:else if item.kind === "raw_stderr"}
            <pre class="stderr-line">{item.text}</pre>
          {/if}
        {/each}

        {#if pendingQuestions.length > 0 && currentRun}
          <AgentQuestionCard
            questions={pendingQuestions}
            mode={currentRun.mode}
            disabled={Boolean(activeRun) || agentRun.isStarting}
            onSubmitAnswers={async (reply) => {
              await agentRun.replyRun(currentRun.id, spaceId, reply);
            }}
          />
        {/if}

        {#if isCurrentActive}
          <div class="working-line">
            <span class="working-dot" aria-hidden="true"></span>
            <span>{activeToolLabel ? `Running ${activeToolLabel}…` : "Thinking…"}</span>
          </div>
        {/if}

        {#if currentRun.error_message}
          <div class="error-card inline">{currentRun.error_message}</div>
        {/if}
      {/if}
    </div>

    {#if !isNearBottom && currentRun}
      <button type="button" class="jump-latest" onclick={jumpToBottom}>
        <Icon name="arrow-down" size={11} />
        <span>Latest</span>
      </button>
    {/if}
  </div>

  <AgentComposer
    {spaceId}
    {agentRun}
    {activeRun}
    {canResume}
    {promptDraft}
    {targetObject}
    {targetObjectType}
    {scopeDetached}
    {activeToolLabel}
    onPromptChange={(v) => (promptDraft = v)}
    onToggleScopeDetached={(d) => (scopeDetached = d)}
    onSubmit={handleSubmit}
    onCancel={() => {
      if (activeRun) void agentRun.cancelRun(activeRun.id, spaceId);
    }}
  />
</div>

<style>
  .agent-dock {
    display: flex;
    flex-direction: column;
    width: 100%;
    min-width: 0;
    height: 100%;
    min-height: 0;
    overflow: hidden;
  }

  .dock-header {
    display: flex;
    align-items: center;
    gap: 4px;
    height: 40px;
    padding: 0 8px;
    border-bottom: 1px solid var(--border-subtle);
    flex-shrink: 0;
    min-width: 0;
  }

  .header-actions {
    display: flex;
    align-items: center;
    gap: 2px;
    flex-shrink: 0;
  }

  .icon-btn {
    width: 26px;
    height: 26px;
    border-radius: 6px;
    color: var(--text-secondary);
    display: grid;
    place-items: center;
    flex-shrink: 0;
  }

  .icon-btn:hover:not(:disabled),
  .icon-btn.active {
    background: var(--bg-surface);
    color: var(--text-primary);
  }

  .icon-btn:disabled {
    opacity: 0.4;
    cursor: not-allowed;
  }

  .notice-card,
  .error-card {
    margin: 8px 10px 0;
    padding: 9px 11px;
    border-radius: 8px;
    font-size: 11.5px;
    line-height: 1.45;
  }

  .notice-card {
    border: 1px solid var(--status-warn-border);
    background: var(--status-warn-bg);
    color: var(--text-primary);
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .notice-head {
    display: flex;
    align-items: center;
    gap: 6px;
    color: var(--status-warn-fg);
  }

  .notice-card p {
    margin: 0;
    color: var(--text-secondary);
  }

  .notice-actions {
    display: flex;
    gap: 6px;
  }

  .notice-btn {
    height: 24px;
    padding: 0 9px;
    border-radius: 6px;
    border: 1px solid var(--border-strong);
    background: var(--bg-surface);
    color: var(--text-primary);
    font-size: 11px;
    font-weight: 500;
  }

  .notice-btn:hover {
    background: var(--bg-surface-hover);
  }

  .error-card {
    border: 1px solid var(--status-danger-border);
    background: var(--status-danger-bg);
    color: var(--status-danger-fg);
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 8px;
  }

  .error-card.inline {
    margin: 4px 0 0;
  }

  .error-card button {
    color: inherit;
    padding: 0;
    flex-shrink: 0;
  }

  .timeline-wrap {
    position: relative;
    flex: 1;
    min-height: 0;
    display: flex;
    flex-direction: column;
  }

  .timeline {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    padding: 12px 12px 14px;
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .jump-latest {
    position: absolute;
    left: 50%;
    bottom: 10px;
    transform: translateX(-50%);
    display: inline-flex;
    align-items: center;
    gap: 4px;
    height: 26px;
    padding: 0 10px;
    border-radius: 99px;
    border: 1px solid var(--border-strong);
    background: var(--bg-elevated);
    color: var(--text-primary);
    font-size: 11px;
    font-weight: 600;
    box-shadow: var(--shadow-toolbar);
  }

  .jump-latest:hover {
    background: var(--bg-surface-hover);
  }

  .empty-state {
    padding: 10px 2px;
    display: flex;
    flex-direction: column;
    gap: 14px;
  }

  .empty-hero {
    display: flex;
    align-items: flex-start;
    gap: 10px;
  }

  .empty-badge {
    width: 30px;
    height: 30px;
    border-radius: 8px;
    border: 1px solid var(--status-warn-border);
    background: var(--status-warn-bg);
    color: var(--status-warn-fg);
    display: grid;
    place-items: center;
    flex-shrink: 0;
  }

  .empty-heading {
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .empty-title {
    font-size: 13px;
    font-weight: 650;
    color: var(--text-primary);
  }

  .empty-sub {
    font-size: 11.5px;
    color: var(--text-secondary);
    line-height: 1.45;
  }

  .empty-sub code {
    font-family: var(--font-mono);
    font-size: 10.5px;
    padding: 1px 4px;
    border-radius: 4px;
    background: var(--inline-code-bg);
    color: var(--inline-code-color);
  }

  .quick-actions {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .quick-card {
    display: flex;
    align-items: flex-start;
    gap: 9px;
    padding: 9px 10px;
    border-radius: 9px;
    border: 1px solid var(--border-subtle);
    background: rgba(var(--ink-rgb), 0.02);
    text-align: left;
    min-width: 0;
  }

  .quick-card:hover {
    background: var(--bg-surface);
    border-color: var(--border-strong);
  }

  .quick-icon {
    width: 22px;
    height: 22px;
    border-radius: 6px;
    background: rgba(var(--ink-rgb), 0.05);
    color: var(--text-secondary);
    display: grid;
    place-items: center;
    flex-shrink: 0;
    margin-top: 1px;
  }

  .quick-card:hover .quick-icon {
    color: var(--text-primary);
  }

  .quick-copy {
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 1px;
  }

  .quick-title {
    font-size: 12px;
    font-weight: 600;
    color: var(--text-primary);
  }

  .quick-sub {
    font-size: 11px;
    color: var(--text-muted);
    line-height: 1.4;
  }

  .turn-user {
    padding: 8px 11px;
    border-radius: 10px;
    background: rgba(var(--ink-rgb), 0.055);
    border: 1px solid var(--border-subtle);
    color: var(--text-primary);
    font-size: 12.5px;
    line-height: 1.5;
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .mode-tag {
    width: fit-content;
    font-size: 10px;
    font-weight: 600;
    padding: 1px 6px;
    border-radius: 4px;
    background: var(--status-info-bg);
    color: var(--status-info-fg);
    border: 1px solid var(--status-info-border);
  }

  .user-text {
    white-space: pre-wrap;
    word-break: break-word;
  }

  .turn-assistant {
    padding: 0 2px;
    display: flex;
    flex-direction: column;
    gap: 5px;
    min-width: 0;
  }

  .turn-meta {
    display: flex;
    align-items: center;
    gap: 8px;
    opacity: 0;
    transition: opacity var(--dur-fast) var(--ease-out);
  }

  .turn-assistant:hover .turn-meta,
  .turn-assistant:focus-within .turn-meta {
    opacity: 1;
  }

  .meta-action {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    height: 20px;
    padding: 0 6px;
    border-radius: 5px;
    font-size: 10.5px;
    color: var(--text-muted);
  }

  .meta-action:hover {
    background: var(--bg-surface);
    color: var(--text-primary);
  }

  .meta-time {
    font-size: 10.5px;
    color: var(--text-muted);
  }

  .working-line {
    display: flex;
    align-items: center;
    gap: 7px;
    padding: 4px 2px;
    font-size: 11.5px;
    color: var(--text-secondary);
  }

  .working-dot {
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: var(--accent-blue);
    flex-shrink: 0;
    animation: agentPulse 1.3s ease-in-out infinite;
  }

  .step-line {
    display: flex;
    align-items: center;
    gap: 6px;
    font-size: 11px;
    color: var(--text-muted);
    padding: 0 2px;
  }

  .step-dot {
    width: 5px;
    height: 5px;
    border-radius: 50%;
    background: var(--text-muted);
    opacity: 0.6;
    flex-shrink: 0;
  }

  .stderr-line {
    margin: 0;
    padding: 6px 8px;
    border-radius: 6px;
    border: 1px solid var(--code-border);
    border-left: 2px solid var(--status-danger-fg);
    background: var(--code-bg);
    color: var(--text-secondary);
    font-family: var(--font-mono);
    font-size: 10.5px;
    white-space: pre-wrap;
    word-break: break-word;
  }
</style>
