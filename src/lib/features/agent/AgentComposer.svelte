<script lang="ts">
  import Icon from "$lib/shared/Icon.svelte";
  import { iconNameForTypeKey } from "$lib/shared/iconNames";
  import AgentPopoverPicker, { type PopoverOption } from "./AgentPopoverPicker.svelte";
  import type { AgentRunRecord, ObjectSummary, ObjectType } from "$lib/domain/types";
  import type { AgentRunStore } from "$lib/stores/agentRun.svelte";
  import { formatElapsed, shortModelName } from "./timeline";

  interface Props {
    spaceId: string;
    agentRun: AgentRunStore;
    activeRun: AgentRunRecord | null;
    canResume: boolean;
    promptDraft: string;
    targetObject: ObjectSummary | null;
    targetObjectType: ObjectType | null;
    scopeDetached: boolean;
    activeToolLabel?: string | null;
    onPromptChange: (value: string) => void;
    onToggleScopeDetached: (detached: boolean) => void;
    onSubmit: () => void | Promise<void>;
    onCancel: () => void | Promise<void>;
  }

  let {
    spaceId: _spaceId,
    agentRun,
    activeRun,
    canResume,
    promptDraft,
    targetObject,
    targetObjectType,
    scopeDetached,
    activeToolLabel = null,
    onPromptChange,
    onToggleScopeDetached,
    onSubmit,
    onCancel,
  }: Props = $props();

  let textareaEl = $state<HTMLTextAreaElement | null>(null);
  let nowSec = $state(Math.floor(Date.now() / 1000));

  // Tick elapsed timer every second while a run is active.
  $effect(() => {
    if (!activeRun) return;
    nowSec = Math.floor(Date.now() / 1000);
    const id = setInterval(() => {
      nowSec = Math.floor(Date.now() / 1000);
    }, 1000);
    return () => clearInterval(id);
  });

  // Auto-grow textarea height smoothly with content.
  $effect(() => {
    const _v = promptDraft;
    void _v;
    if (!textareaEl) return;
    textareaEl.style.height = "auto";
    textareaEl.style.height = `${Math.min(168, Math.max(44, textareaEl.scrollHeight))}px`;
  });

  let selectedAdapter = $derived(
    agentRun.adapters.find((a) => a.id === agentRun.selectedAdapterId) ?? null
  );
  let availableModels = $derived(agentRun.modelsForAdapter(agentRun.selectedAdapterId));
  let selectedModel = $derived(agentRun.selectedModelForAdapter(agentRun.selectedAdapterId));
  let elapsedSec = $derived(activeRun ? Math.max(0, nowSec - activeRun.started_at) : 0);

  let adapterOptions = $derived.by((): PopoverOption[] => {
    if (agentRun.adapters.length === 0) {
      return [
        { value: "opencode", label: "OpenCode", dot: "muted" },
        { value: "agy", label: "Antigravity CLI", dot: "muted" },
      ];
    }
    return agentRun.adapters.map((ad) => ({
      value: ad.id,
      label: ad.label,
      detail: ad.available ? (ad.version ?? "Ready") : "Not found on PATH",
      dot: ad.available ? "ok" : "warn",
    }));
  });

  let modelOptions = $derived.by((): PopoverOption[] => {
    const opts: PopoverOption[] = [
      {
        value: "",
        label: "Default (CLI)",
        detail: "Use adapter's default model",
      },
    ];
    if (selectedModel && !availableModels.includes(selectedModel)) {
      opts.push({
        value: selectedModel,
        label: shortModelName(selectedModel),
        detail: selectedModel,
      });
    }
    for (const m of availableModels) {
      opts.push({
        value: m,
        label: shortModelName(m),
        detail: m.includes("/") ? m : undefined,
      });
    }
    return opts;
  });

  let canSend = $derived(
    Boolean(promptDraft.trim()) &&
      !agentRun.isStarting &&
      !activeRun &&
      !(selectedAdapter !== null && !selectedAdapter.available)
  );

  function handleKeydown(e: KeyboardEvent) {
    if (e.isComposing) return;
    if (e.key === "Enter" && !e.shiftKey) {
      e.preventDefault();
      if (canSend) void onSubmit();
    } else if ((e.ctrlKey || e.metaKey) && e.key === "Enter") {
      e.preventDefault();
      if (canSend) void onSubmit();
    }
  }
</script>

<div class="composer-wrap">
  <div class="composer-card" class:is-running={Boolean(activeRun)}>
    {#if activeRun}
      <div class="running-strip">
        <span class="pulse-dot" aria-hidden="true"></span>
        <span class="running-text">
          <span class="running-adapter">{activeRun.adapter}</span>
          {#if activeToolLabel}
            <span class="running-sep">·</span>
            <span class="running-tool">{activeToolLabel}</span>
          {:else}
            <span class="running-sep">·</span>
            <span>Working…</span>
          {/if}
        </span>
        <span class="running-time">{formatElapsed(elapsedSec)}</span>
      </div>
    {:else if targetObject}
      <div class="context-strip">
        {#if !scopeDetached}
          <span class="context-chip">
            <Icon name={iconNameForTypeKey(targetObjectType?.key)} size={11} />
            <span class="context-label">
              {targetObjectType?.name ?? "Object"}: {targetObject.title || "Untitled"}
            </span>
            <button
              type="button"
              class="context-clear"
              title="Detach object scope (ask about whole project)"
              aria-label="Detach object scope"
              onclick={() => onToggleScopeDetached(true)}
            >
              <Icon name="x" size={10} />
            </button>
          </span>
        {:else}
          <button
            type="button"
            class="context-restore"
            onclick={() => onToggleScopeDetached(false)}
          >
            <Icon name="plus" size={10} />
            <span>Scope to {targetObject.title || "current object"}</span>
          </button>
        {/if}
      </div>
    {/if}

    <textarea
      bind:this={textareaEl}
      class="prompt-input"
      rows="2"
      disabled={Boolean(activeRun)}
      placeholder={activeRun
        ? "Agent is working… click Stop to interrupt"
        : canResume
          ? "Reply to continue this session…"
          : "Ask agent to inspect, draw board, or edit code…"}
      value={promptDraft}
      oninput={(e) => onPromptChange((e.currentTarget as HTMLTextAreaElement).value)}
      onkeydown={handleKeydown}
    ></textarea>

    <div class="composer-bar">
      <div class="composer-pills">
        <AgentPopoverPicker
          value={agentRun.selectedAdapterId}
          displayLabel={selectedAdapter?.label ?? agentRun.selectedAdapterId}
          displayDot={selectedAdapter ? (selectedAdapter.available ? "ok" : "warn") : "muted"}
          options={adapterOptions}
          ariaLabel="Select AI coding CLI adapter"
          direction="up"
          disabled={Boolean(activeRun)}
          footerActionLabel={agentRun.detectingAdapters ? "Checking CLIs…" : "Refresh CLIs"}
          onFooterAction={() => void agentRun.refreshAdapters()}
          onSelect={(id) => void agentRun.setAdapter(id)}
        />

        <span class="pill-sep" aria-hidden="true">/</span>

        <AgentPopoverPicker
          value={selectedModel}
          displayLabel={agentRun.loadingModels ? "Loading…" : shortModelName(selectedModel)}
          options={modelOptions}
          ariaLabel="Select model"
          direction="up"
          searchable={availableModels.length > 5}
          searchPlaceholder="Filter models…"
          disabled={Boolean(activeRun)}
          footerActionLabel="Reload models"
          onFooterAction={() => void agentRun.refreshModels(agentRun.selectedAdapterId)}
          onSelect={(m) => void agentRun.setModelForAdapter(agentRun.selectedAdapterId, m)}
        />
      </div>

      <div class="composer-cta">
        {#if activeRun}
          <button
            type="button"
            class="action-icon-btn stop"
            title="Stop agent"
            aria-label="Stop agent"
            onclick={() => void onCancel()}
          >
            <Icon name="stop" size={13} />
          </button>
        {:else}
          <button
            type="button"
            class="action-icon-btn send"
            disabled={!canSend}
            title={canResume ? "Send reply (Enter)" : "Run agent (Enter)"}
            aria-label={canResume ? "Send reply" : "Run agent"}
            onclick={() => void onSubmit()}
          >
            <Icon name="arrow-up" size={14} />
          </button>
        {/if}
      </div>
    </div>
  </div>
</div>

<style>
  .composer-wrap {
    padding: 8px 10px 10px;
    flex-shrink: 0;
    min-width: 0;
  }

  .composer-card {
    display: flex;
    flex-direction: column;
    border-radius: 12px;
    border: 1px solid var(--border-strong);
    background: var(--bg-input);
    transition:
      border-color var(--dur-fast) var(--ease-out),
      box-shadow var(--dur-fast) var(--ease-out);
    min-width: 0;
  }

  .composer-card:focus-within {
    border-color: var(--accent-blue);
    box-shadow: 0 0 0 2px var(--status-info-bg);
  }

  .composer-card.is-running {
    border-color: var(--status-info-border);
  }

  .running-strip {
    display: flex;
    align-items: center;
    gap: 7px;
    padding: 6px 10px;
    border-bottom: 1px solid var(--border-subtle);
    background: var(--status-info-bg);
    border-radius: 11px 11px 0 0;
    font-size: 11px;
    color: var(--status-info-fg);
    min-width: 0;
  }

  .pulse-dot {
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: var(--accent-blue);
    flex-shrink: 0;
    animation: agentPulse 1.3s ease-in-out infinite;
  }

  .running-text {
    flex: 1;
    min-width: 0;
    display: flex;
    align-items: center;
    gap: 5px;
    overflow: hidden;
  }

  .running-adapter {
    font-weight: 600;
    flex-shrink: 0;
  }

  .running-sep {
    opacity: 0.55;
    flex-shrink: 0;
  }

  .running-tool {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-family: var(--font-mono);
    font-size: 10.5px;
  }

  .running-time {
    font-family: var(--font-mono);
    font-size: 10.5px;
    opacity: 0.85;
    flex-shrink: 0;
  }

  .context-strip {
    display: flex;
    align-items: center;
    padding: 6px 8px 0;
    min-width: 0;
  }

  .context-chip {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    max-width: 100%;
    height: 22px;
    padding: 0 5px 0 7px;
    border-radius: 6px;
    background: var(--bg-surface);
    border: 1px solid var(--border-subtle);
    color: var(--text-secondary);
    font-size: 11px;
    min-width: 0;
  }

  .context-label {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    min-width: 0;
  }

  .context-clear {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 15px;
    height: 15px;
    border-radius: 4px;
    color: var(--text-muted);
    flex-shrink: 0;
  }

  .context-clear:hover {
    background: rgba(var(--ink-rgb), 0.08);
    color: var(--text-primary);
  }

  .context-restore {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    height: 20px;
    padding: 0 6px;
    border-radius: 5px;
    font-size: 10.5px;
    color: var(--text-muted);
    max-width: 100%;
  }

  .context-restore:hover {
    background: rgba(var(--ink-rgb), 0.05);
    color: var(--text-secondary);
  }

  .context-restore span {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .prompt-input {
    width: 100%;
    min-width: 0;
    min-height: 44px;
    max-height: 168px;
    padding: 9px 11px 4px;
    border: none;
    background: transparent;
    color: var(--text-primary);
    font-size: 12.5px;
    line-height: 1.48;
    font-family: inherit;
    resize: none;
    outline: none;
  }

  .prompt-input:focus-visible {
    outline: none;
  }

  .prompt-input::placeholder {
    color: var(--text-muted);
  }

  .prompt-input:disabled {
    opacity: 0.55;
    cursor: default;
  }

  .composer-bar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 6px;
    padding: 4px 6px 6px;
    min-width: 0;
  }

  .composer-pills {
    flex: 1;
    min-width: 0;
    display: flex;
    align-items: center;
    gap: 2px;
  }

  .pill-sep {
    color: var(--text-muted);
    opacity: 0.45;
    font-size: 11px;
    flex-shrink: 0;
  }

  .composer-cta {
    display: flex;
    align-items: center;
    flex-shrink: 0;
  }

  .action-icon-btn {
    width: 26px;
    height: 26px;
    border-radius: 7px;
    display: grid;
    place-items: center;
    flex-shrink: 0;
  }

  .action-icon-btn.send {
    background: var(--text-primary);
    color: var(--bg-canvas);
  }

  .action-icon-btn.send:disabled {
    opacity: 0.28;
    cursor: not-allowed;
  }

  .action-icon-btn.stop {
    background: var(--status-danger-bg);
    color: var(--status-danger-fg);
    border: 1px solid var(--status-danger-border);
  }

  .action-icon-btn.stop:hover {
    filter: brightness(1.08);
  }
</style>
