<script lang="ts">
  import Icon from "$lib/shared/Icon.svelte";
  import AgentPopoverPicker, { type PopoverOption } from "./AgentPopoverPicker.svelte";
  import { shortModelName } from "./timeline";
  import type { AgentRunStore } from "$lib/stores/agentRun.svelte";

  interface Props {
    spaceId: string;
    spaceName: string;
    agentRun: AgentRunStore;
    onStartArchitect: (idea: string) => void | Promise<void>;
    onCreateBriefManually: () => void | Promise<void>;
  }

  let {
    spaceId,
    spaceName,
    agentRun,
    onStartArchitect,
    onCreateBriefManually,
  }: Props = $props();

  let idea = $state("");
  const starterChips = [
    "SaaS Web App with auth & dashboard",
    "Local-first desktop utility",
    "REST API & CLI developer tool",
    "Mobile MVP tracker app",
  ];

  let selectedAdapter = $derived(
    agentRun.adapters.find((a) => a.id === agentRun.selectedAdapterId) ?? null
  );
  let availableModels = $derived(agentRun.modelsForAdapter(agentRun.selectedAdapterId));
  let selectedModel = $derived(agentRun.selectedModelForAdapter(agentRun.selectedAdapterId));
  let isBusy = $derived(Boolean(agentRun.activeRunForSpace(spaceId)) || agentRun.isStarting);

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
    const opts: PopoverOption[] = [{ value: "", label: "Default (CLI)" }];
    if (selectedModel && !availableModels.includes(selectedModel)) {
      opts.push({ value: selectedModel, label: shortModelName(selectedModel), detail: selectedModel });
    }
    for (const m of availableModels) {
      opts.push({ value: m, label: shortModelName(m), detail: m.includes("/") ? m : undefined });
    }
    return opts;
  });

  function submit() {
    const trimmed = idea.trim();
    if (!trimmed || isBusy || (selectedAdapter !== null && !selectedAdapter.available)) return;
    void onStartArchitect(trimmed);
  }
</script>

<div class="kickstart-card">
  <div class="kickstart-badge">
    <Icon name="sparkles" size={13} />
    <span>Gate 1 · Architect Discovery</span>
  </div>
  <h2 class="kickstart-title">Design {spaceName} blueprint</h2>
  <p class="kickstart-desc">
    Describe your rough app idea. Your local coding agent will clarify key choices,
    write a Project Brief, and draw your Architecture Map before any code is written.
  </p>

  <textarea
    class="kickstart-input"
    rows="4"
    placeholder="What are you building? Who is it for? What's the core problem?"
    bind:value={idea}
    onkeydown={(e) => {
      if ((e.ctrlKey || e.metaKey) && e.key === "Enter") {
        e.preventDefault();
        submit();
      }
    }}
  ></textarea>

  <div class="chip-row">
    {#each starterChips as chip (chip)}
      <button type="button" class="chip" onclick={() => (idea = chip)}>
        {chip}
      </button>
    {/each}
  </div>

  {#if selectedAdapter && !selectedAdapter.available}
    <div class="adapter-warn">
      <Icon name="alert-triangle" size={13} />
      <span>{selectedAdapter.label} not found on PATH. {selectedAdapter.install_hint}</span>
    </div>
  {/if}

  <div class="kickstart-footer">
    <div class="kickstart-pickers">
      <AgentPopoverPicker
        value={agentRun.selectedAdapterId}
        displayLabel={selectedAdapter?.label ?? agentRun.selectedAdapterId}
        displayDot={selectedAdapter ? (selectedAdapter.available ? "ok" : "warn") : "muted"}
        options={adapterOptions}
        ariaLabel="Select AI coding CLI adapter"
        direction="up"
        disabled={isBusy}
        footerActionLabel="Refresh CLIs"
        onFooterAction={() => void agentRun.refreshAdapters()}
        onSelect={(id) => void agentRun.setAdapter(id)}
      />
      <span class="picker-sep" aria-hidden="true">/</span>
      <AgentPopoverPicker
        value={selectedModel}
        displayLabel={shortModelName(selectedModel)}
        options={modelOptions}
        ariaLabel="Select model"
        direction="up"
        searchable={availableModels.length > 5}
        searchPlaceholder="Filter models…"
        disabled={isBusy}
        onSelect={(m) => void agentRun.setModelForAdapter(agentRun.selectedAdapterId, m)}
      />
    </div>

    <button
      type="button"
      class="primary-btn"
      disabled={!idea.trim() || isBusy || (selectedAdapter !== null && !selectedAdapter.available)}
      onclick={submit}
    >
      {isBusy ? "Starting…" : "Design Architecture with Agent"}
    </button>
  </div>

  <div class="kickstart-bottom">
    <button type="button" class="manual-link" onclick={() => void onCreateBriefManually()}>
      or start manually (create Project Brief)
    </button>
    <span class="shortcut-hint">Ctrl+Enter to start</span>
  </div>
</div>

<style>
  .kickstart-card {
    max-width: 580px;
    margin: 40px auto;
    padding: 28px;
    border-radius: 16px;
    border: 1px solid var(--border-subtle);
    background: var(--bg-card);
    display: flex;
    flex-direction: column;
    gap: 14px;
  }

  .kickstart-badge {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    width: fit-content;
    padding: 4px 10px;
    border-radius: 99px;
    background: var(--status-warn-bg);
    border: 1px solid var(--status-warn-border);
    color: var(--status-warn-fg);
    font-size: 11.5px;
    font-weight: 600;
  }

  .kickstart-title {
    margin: 0;
    font-size: 22px;
    font-weight: 650;
    color: var(--text-primary);
    letter-spacing: -0.02em;
  }

  .kickstart-desc {
    margin: 0;
    font-size: 13.5px;
    line-height: 1.55;
    color: var(--text-secondary);
  }

  .kickstart-input {
    width: 100%;
    padding: 12px 14px;
    border-radius: 10px;
    border: 1px solid var(--border-strong);
    background: var(--bg-input);
    color: var(--text-primary);
    font-size: 13.5px;
    font-family: inherit;
    line-height: 1.5;
    resize: vertical;
    outline: none;
  }

  .kickstart-input:focus {
    border-color: var(--accent-blue);
    box-shadow: 0 0 0 2px var(--status-info-bg);
  }

  .chip-row {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }

  .chip {
    padding: 5px 10px;
    border-radius: 99px;
    border: 1px solid var(--border-subtle);
    background: rgba(var(--ink-rgb), 0.04);
    color: var(--text-secondary);
    font-size: 11.5px;
    font-family: inherit;
    cursor: pointer;
  }

  .chip:hover {
    background: var(--bg-surface);
    color: var(--text-primary);
  }

  .adapter-warn {
    display: flex;
    align-items: center;
    gap: 7px;
    padding: 8px 10px;
    border-radius: 8px;
    border: 1px solid var(--status-warn-border);
    background: var(--status-warn-bg);
    color: var(--status-warn-fg);
    font-size: 11.5px;
    line-height: 1.4;
  }

  .kickstart-footer {
    display: flex;
    align-items: center;
    gap: 10px;
    margin-top: 2px;
    flex-wrap: wrap;
  }

  .kickstart-pickers {
    display: inline-flex;
    align-items: center;
    gap: 2px;
    padding: 4px 5px;
    border-radius: 8px;
    border: 1px solid var(--border-subtle);
    background: var(--bg-input);
    max-width: 100%;
  }

  .picker-sep {
    color: var(--text-muted);
    opacity: 0.45;
    font-size: 11px;
  }

  .primary-btn {
    flex: 1;
    min-width: 210px;
    height: 36px;
    padding: 0 16px;
    border-radius: 8px;
    border: none;
    background: var(--text-primary);
    color: var(--bg-canvas);
    font-size: 13px;
    font-weight: 600;
    font-family: inherit;
    cursor: pointer;
  }

  .primary-btn:disabled {
    opacity: 0.4;
    cursor: not-allowed;
  }

  .kickstart-bottom {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
  }

  .manual-link {
    border: none;
    background: transparent;
    color: var(--text-muted);
    font-size: 12px;
    font-family: inherit;
    cursor: pointer;
    padding: 0;
  }

  .manual-link:hover {
    color: var(--text-secondary);
    text-decoration: underline;
  }

  .shortcut-hint {
    font-size: 11px;
    color: var(--text-muted);
  }
</style>
