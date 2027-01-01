<script lang="ts">
  import { onDestroy, untrack } from "svelte";
  import Icon from "$lib/shared/Icon.svelte";
  import { appSettings } from "$lib/settings.svelte";
  import type { Space } from "$lib/domain/types";
  import WindowControls from "$lib/shared/WindowControls.svelte";
  import { createWindowControls } from "$lib/shared/useWindowControls.svelte";
  import { LocalApiState } from "./localApiState.svelte";
  import type { SettingsTab } from "./settingsTabs";
  import AgentRunnerTab from "./tabs/AgentRunnerTab.svelte";
  import AppearanceTab from "./tabs/AppearanceTab.svelte";
  import AuditLogTab from "./tabs/AuditLogTab.svelte";
  import LocalApiTab from "./tabs/LocalApiTab.svelte";
  import ProfileTab from "./tabs/ProfileTab.svelte";
  import ShortcutsTab from "./tabs/ShortcutsTab.svelte";
  import SpaceTab from "./tabs/SpaceTab.svelte";
  import "./settings-shared.css";

  interface Props {
    spaces?: Space[];
    activeSpaceId?: string;
    objectCount?: number;
    initialTab?: SettingsTab;
    onClose: () => void;
  }

  let {
    spaces = [],
    activeSpaceId = "",
    objectCount = 0,
    initialTab = "space",
    onClose,
  }: Props = $props();

  let activeTab = $state<SettingsTab>(untrack(() => initialTab));
  let selectedSpaceId = $state<string>(
    untrack(() => activeSpaceId || spaces[0]?.id || "")
  );

  const win = createWindowControls();
  const localApiState = new LocalApiState();

  let activeSpace = $derived(
    spaces.find((s) => s.id === selectedSpaceId) ??
      spaces.find((s) => s.id === activeSpaceId) ??
      spaces[0] ??
      null
  );
  let profileInitial = $derived.by(() => {
    const name = appSettings.profileName.trim();
    return name ? name.charAt(0).toUpperCase() : "U";
  });

  function spaceChipInitial(space: Space): string {
    const name = space.name.trim();
    return name ? name.charAt(0).toUpperCase() : "S";
  }

  function openSpaceSettings(spaceId: string) {
    selectedSpaceId = spaceId;
    activeTab = "space";
  }

  function handleTitlebarDoubleClick(e: MouseEvent) {
    if (!win.isTauri) return;
    const target = e.target as HTMLElement | null;
    if (target?.closest("button")) return;
    void win.toggleMaximize();
  }

  onDestroy(() => {
    localApiState.dispose();
  });
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div
  class="settings-backdrop settings-window"
  role="dialog"
  aria-modal="true"
  aria-label="Settings"
  tabindex="-1"
>
  <header
    class="settings-titlebar"
    data-tauri-drag-region
    ondblclick={handleTitlebarDoubleClick}
  >
    <div class="tb-brand" data-tauri-drag-region>
      <button
        type="button"
        class="tb-back-btn"
        aria-label="Back to workspace"
        title="Back to workspace (Esc)"
        onclick={onClose}
      >
        <Icon name="chevron-left" size={16} />
      </button>
      <span class="tb-app-name">Settings</span>
    </div>
    <div class="tb-right" data-tauri-drag-region>
      <WindowControls controls={win} />
      {#if !win.isTauri}
        <button
          type="button"
          class="tb-close-fallback"
          aria-label="Close settings"
          title="Close settings (Esc)"
          onclick={onClose}
        >
          <Icon name="x" size={15} />
        </button>
      {/if}
    </div>
  </header>

  <div class="settings-body">
    <aside class="settings-sidebar" aria-label="Settings navigation">
      <button
        type="button"
        class="space-card-btn"
        class:active={activeTab === "profile"}
        onclick={() => (activeTab = "profile")}
      >
        <span class="space-avatar-sm" aria-hidden="true">
          {profileInitial}
        </span>
        <span class="profile-card-meta">
          <span class="space-card-name">{appSettings.profileName}</span>
          <span class="space-card-sub">
            {appSettings.profileEmail || "Local profile"}
          </span>
        </span>
        <span class="profile-card-chevron" aria-hidden="true">
          <Icon name="chevron-right" size={14} />
        </span>
      </button>

      <nav class="settings-nav" aria-label="Settings categories">
        {#if spaces.length > 0}
          <div class="nav-group">
            <div class="nav-group-label">
              Spaces
              <span class="nav-group-count">{spaces.length}</span>
            </div>
            {#each spaces as sp (sp.id)}
              {@const isCurrentWorkspace = sp.id === activeSpaceId}
              <button
                type="button"
                class="nav-item"
                class:active={activeTab === "space" && activeSpace?.id === sp.id}
                onclick={() => openSpaceSettings(sp.id)}
              >
                <span
                  class="nav-space-badge"
                  class:current={isCurrentWorkspace}
                  aria-hidden="true"
                >
                  {spaceChipInitial(sp)}
                </span>
                <span class="nav-space-name">{sp.name}</span>
                {#if isCurrentWorkspace}
                  <span class="nav-active-dot" title="Active workspace" aria-label="Active workspace"></span>
                {/if}
              </button>
            {/each}
          </div>
        {/if}

        <div class="nav-group">
          <div class="nav-group-label">Application</div>
          <button
            type="button"
            class="nav-item"
            class:active={activeTab === "appearance"}
            onclick={() => (activeTab = "appearance")}
          >
            <Icon name="sliders" size={16} />
            <span>Appearance</span>
          </button>
          <button
            type="button"
            class="nav-item"
            class:active={activeTab === "shortcuts"}
            onclick={() => (activeTab = "shortcuts")}
          >
            <Icon name="keyboard" size={16} />
            <span>Shortcuts</span>
          </button>
        </div>

        <div class="nav-group">
          <div class="nav-group-label">Connections</div>
          <button
            type="button"
            class="nav-item"
            class:active={activeTab === "agent_runner"}
            onclick={() => {
              activeTab = "agent_runner";
            }}
          >
            <Icon name="terminal" size={16} />
            <span>Agent Runner</span>
          </button>
          <button
            type="button"
            class="nav-item"
            class:active={activeTab === "local_api"}
            onclick={() => {
              activeTab = "local_api";
            }}
          >
            <Icon name="sparkles" size={16} />
            <span>AI &amp; Integrations</span>
            {#if localApiState.localApiStatus.pending_pairings.length > 0}
              <span class="nav-badge">{localApiState.localApiStatus.pending_pairings.length}</span>
            {/if}
          </button>
          <button
            type="button"
            class="nav-item"
            class:active={activeTab === "audit_log"}
            onclick={() => {
              activeTab = "audit_log";
            }}
          >
            <Icon name="page" size={16} />
            <span>Audit log</span>
          </button>
        </div>
      </nav>
    </aside>

    <main class="settings-main">
      <div class="settings-page">
        {#if activeTab === "profile"}
          <ProfileTab />
        {:else if activeTab === "appearance"}
          <AppearanceTab />
        {:else if activeTab === "space"}
          <SpaceTab
            {activeSpaceId}
            {objectCount}
            {activeSpace}
            onNavigate={(tab) => (activeTab = tab)}
          />
        {:else if activeTab === "agent_runner"}
          <AgentRunnerTab />
        {:else if activeTab === "local_api"}
          <LocalApiTab {spaces} api={localApiState} />
        {:else if activeTab === "audit_log"}
          <AuditLogTab />
        {:else}
          <ShortcutsTab />
        {/if}
      </div>
    </main>
  </div>
</div>

<style>
  .settings-window {
    position: fixed;
    inset: 0;
    z-index: 96;
    background: var(--bg-frame);
    display: flex;
    flex-direction: column;
    overflow: hidden;
  }

  .settings-titlebar {
    height: 42px;
    flex-shrink: 0;
    display: flex;
    align-items: center;
    justify-content: space-between;
    background: var(--bg-frame);
    user-select: none;
    -webkit-user-select: none;
  }

  .tb-brand {
    display: flex;
    align-items: center;
    gap: 6px;
    height: 100%;
    padding: 0 12px;
  }

  .tb-back-btn {
    width: 28px;
    height: 28px;
    border-radius: var(--radius-sm);
    display: inline-flex;
    align-items: center;
    justify-content: center;
    color: var(--text-secondary);
  }

  .tb-back-btn:hover {
    background: rgba(var(--ink-rgb), 0.08);
    color: var(--text-primary);
  }

  .tb-app-name {
    font-size: 13px;
    font-weight: 600;
    color: var(--text-primary);
    letter-spacing: -0.01em;
  }

  .tb-right {
    display: flex;
    align-items: center;
    height: 100%;
  }

  .tb-close-fallback {
    width: 28px;
    height: 28px;
    margin-right: 10px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    border-radius: var(--radius-sm);
    color: var(--text-secondary);
  }

  .tb-close-fallback:hover {
    background: rgba(var(--ink-rgb), 0.08);
    color: var(--text-primary);
  }

  .settings-body {
    flex: 1;
    min-height: 0;
    display: flex;
    background: var(--bg-frame);
    padding: 0 8px 8px 8px;
    gap: 8px;
    overflow: hidden;
  }

  .settings-sidebar {
    width: 248px;
    flex-shrink: 0;
    background: transparent;
    display: flex;
    flex-direction: column;
    padding: 10px 4px 6px 4px;
    overflow-y: auto;
  }

  .space-card-btn {
    display: flex;
    align-items: center;
    gap: 10px;
    width: 100%;
    padding: 8px 10px;
    margin-bottom: 16px;
    border-radius: var(--radius-md);
    background: rgba(var(--ink-rgb), 0.04);
    border: 1px solid var(--border-subtle);
    text-align: left;
  }

  .space-card-btn:hover {
    background: rgba(var(--ink-rgb), 0.075);
  }

  .space-card-btn.active {
    background: rgba(var(--ink-rgb), 0.09);
    border-color: var(--border-strong);
  }

  .space-avatar-sm {
    width: 28px;
    height: 28px;
    border-radius: 999px;
    background: var(--bg-surface-hover);
    color: var(--text-primary);
    font-size: 13px;
    font-weight: 600;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
  }

  .space-card-name {
    font-size: 15px;
    font-weight: 700;
    color: var(--text-primary);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .profile-card-meta {
    display: flex;
    flex-direction: column;
    flex: 1;
    min-width: 0;
    text-align: left;
    line-height: 1.25;
  }

  .profile-card-chevron {
    color: var(--text-muted);
    display: inline-flex;
    flex-shrink: 0;
  }

  .space-card-sub {
    font-size: 11px;
    font-weight: 500;
    color: var(--text-muted);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .nav-space-badge {
    width: 19px;
    height: 19px;
    border-radius: 5px;
    background: rgba(var(--ink-rgb), 0.08);
    color: var(--text-primary);
    font-size: 10.5px;
    font-weight: 700;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
  }

  .nav-space-badge.current {
    background: rgba(59, 130, 246, 0.16);
    color: var(--accent-blue);
  }

  .nav-space-name {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .nav-active-dot {
    width: 6px;
    height: 6px;
    border-radius: 999px;
    background: var(--accent-blue);
    flex-shrink: 0;
  }

  .settings-nav {
    display: flex;
    flex-direction: column;
    gap: 12px;
    flex: 1;
  }

  .nav-group {
    display: flex;
    flex-direction: column;
    gap: 1px;
  }

  .nav-group-label {
    display: flex;
    align-items: center;
    justify-content: space-between;
    font-size: 11.5px;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.04em;
    color: var(--text-muted);
    padding: 0 10px 2px;
  }

  .nav-group-count {
    font-size: 10.5px;
    font-weight: 600;
    color: var(--text-muted);
    font-variant-numeric: tabular-nums;
  }

  .nav-item {
    display: flex;
    align-items: center;
    gap: 8px;
    width: 100%;
    padding: 5px 10px;
    border-radius: 7px;
    font-size: 14.5px;
    font-weight: 500;
    line-height: 1.35;
    color: var(--text-primary);
    opacity: 0.78;
    text-align: left;
  }

  .nav-item:hover {
    background: rgba(var(--ink-rgb), 0.055);
    color: var(--text-primary);
    opacity: 1;
  }

  .nav-item.active {
    background: rgba(var(--ink-rgb), 0.09);
    color: var(--text-primary);
    opacity: 1;
    font-weight: 600;
  }

  .nav-badge {
    margin-left: auto;
    min-width: 18px;
    height: 18px;
    padding: 0 5px;
    border-radius: 999px;
    background: rgba(59, 130, 246, 0.25);
    color: #93c5fd;
    font-size: 11px;
    font-weight: 600;
    display: inline-flex;
    align-items: center;
    justify-content: center;
  }

  .settings-main {
    flex: 1;
    min-width: 0;
    overflow-y: auto;
    background: var(--bg-canvas);
    border-radius: var(--radius-panel);
    border: 1px solid rgba(var(--ink-rgb), 0.08);
    box-shadow: 0 8px 28px rgba(0, 0, 0, 0.42);
    display: flex;
    justify-content: center;
    padding: 40px 36px 64px;
  }

  .settings-page {
    width: 100%;
    max-width: 680px;
    display: flex;
    flex-direction: column;
    gap: 24px;
  }
</style>
