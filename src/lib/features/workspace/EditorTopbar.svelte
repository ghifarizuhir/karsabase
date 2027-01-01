<script lang="ts">
  import { fade } from "svelte/transition";
  import Icon from "$lib/shared/Icon.svelte";
  import type { ObjectSummary, ObjectType } from "$lib/domain/types";

  interface Props {
    isBoard: boolean;
    selectedObject: ObjectSummary | null;
    selectedType: ObjectType | null;
    saveStatus: "idle" | "saving" | "saved";
    showInspector: boolean;
    showAgentDock?: boolean;
    agentRunning?: boolean;
    onGenerateRoadmap?: () => void | Promise<void>;
    showMoreMenu: boolean;
    isLinkedSpace: boolean;
    confirmDelete: boolean;
    titleDraft: string;
    showObjectActions: boolean;
    onOpenCollection: () => void;
    onToggleInspector: () => void;
    onToggleAgent?: () => void;
    onToggleMore: () => void;
    onTitleInput: (e: Event) => void;
    onTitleBlur: (e: FocusEvent) => void | Promise<void>;
    onTitleKeydown: (e: KeyboardEvent) => void | Promise<void>;
    onCopyRelativePath: () => void | Promise<void>;
    onExportMarkdown: () => void | Promise<void>;
    onArchiveCurrent: () => void | Promise<void>;
    onDeleteCurrent: () => void | Promise<void>;
  }

  let {
    isBoard,
    selectedObject,
    selectedType,
    saveStatus,
    showInspector,
    showAgentDock = false,
    agentRunning = false,
    onGenerateRoadmap,
    showMoreMenu,
    isLinkedSpace,
    confirmDelete,
    titleDraft,
    showObjectActions,
    onOpenCollection,
    onToggleInspector,
    onToggleAgent,
    onToggleMore,
    onTitleInput,
    onTitleBlur,
    onTitleKeydown,
    onCopyRelativePath,
    onExportMarkdown,
    onArchiveCurrent,
    onDeleteCurrent,
  }: Props = $props();

  let titleInputEl = $state<HTMLInputElement | null>(null);

  export function focusTitle() {
    titleInputEl?.focus();
  }
</script>

  <header class="topbar" class:is-board={isBoard}>
    {#if isBoard}
      <div class="topbar-left">
        <input
          bind:this={titleInputEl}
          class="board-title-input"
          type="text"
          placeholder="Untitled board"
          value={titleDraft}
          oninput={onTitleInput}
          onblur={onTitleBlur}
          onkeydown={onTitleKeydown}
        />
        <button
          type="button"
          class="meta-link board-type-badge"
          onclick={onOpenCollection}
        >
          {selectedType?.name ?? "Board"}
        </button>
        {#if onGenerateRoadmap}
          <button
            type="button"
            class="roadmap-btn"
            disabled={agentRunning}
            title="Generate ADRs, Feature Specs, and phased Tasks from this board"
            onclick={() => void onGenerateRoadmap()}
          >
            <Icon name="sparkles" size={13} />
            <span>Generate Roadmap</span>
          </button>
        {/if}
      </div>
    {/if}
    <div class="topbar-right">
      {#if saveStatus !== "idle"}
        <span
          class="save-status"
          class:saving={saveStatus === "saving"}
          class:saved={saveStatus === "saved"}
          transition:fade={{ duration: 150 }}
        >
          {saveStatus === "saving" ? "Saving…" : "Saved"}
        </span>
      {/if}

      {#if onToggleAgent}
        <button
          type="button"
          class="ghost-btn agent-toggle-btn"
          class:active={showAgentDock}
          title="Agent Runner"
          aria-label="Toggle Agent Runner"
          onclick={onToggleAgent}
        >
          <Icon name="sparkles" size={15} />
          {#if agentRunning}
            <span class="agent-live-dot" aria-hidden="true"></span>
          {/if}
        </button>
      {/if}

      {#if showObjectActions}
        <button
          type="button"
          class="ghost-btn"
          class:active={showInspector}
          title="Properties & Backlinks"
          onclick={onToggleInspector}
        >
          <Icon name="info" size={16} />
        </button>

        <div class="more-wrap">
          <button
            type="button"
            class="ghost-btn"
            class:active={showMoreMenu}
            title="More actions"
            onclick={onToggleMore}
          >
            <Icon name="more" size={16} />
          </button>

          {#if showMoreMenu}
            <div class="more-menu">
              {#if isLinkedSpace && selectedObject?.file_rel_path}
                <button
                  type="button"
                  class="more-item"
                  onclick={onCopyRelativePath}
                >
                  <Icon name="copy" size={14} color="var(--text-secondary)" />
                  <span>Copy relative path</span>
                </button>
              {/if}
              <button
                type="button"
                class="more-item"
                onclick={onExportMarkdown}
              >
                <Icon name="download" size={14} color="var(--text-secondary)" />
                <span>Export as Markdown</span>
              </button>
              {#if !isLinkedSpace}
                <button
                  type="button"
                  class="more-item"
                  onclick={onArchiveCurrent}
                >
                  <Icon name="archive" size={14} color="var(--text-secondary)" />
                  <span>Archive</span>
                </button>
              {/if}
              <div class="more-divider"></div>
              <button
                type="button"
                class="more-item danger"
                class:armed={confirmDelete}
                onclick={onDeleteCurrent}
              >
                <Icon name="trash" size={14} color={confirmDelete ? "#fecaca" : "#f87171"} />
                <span>
                  {#if isLinkedSpace}
                    {confirmDelete ? "Click again to trash" : "Move to Recycle Bin"}
                  {:else}
                    {confirmDelete ? "Click again to delete" : "Delete"}
                  {/if}
                </span>
              </button>
            </div>
          {/if}
        </div>
      {/if}
    </div>
  </header>

<style>
  .topbar {
    height: 40px;
    flex-shrink: 0;
    display: flex;
    align-items: center;
    justify-content: flex-end;
    padding: 0 14px;
    gap: 8px;
  }

  .topbar.is-board {
    justify-content: space-between;
    padding: 0 14px 0 18px;
    border-bottom: 1px solid var(--border-subtle);
  }

  .topbar-left {
    flex: 1;
    min-width: 0;
    display: flex;
    align-items: center;
    gap: 10px;
  }

  .topbar-right {
    display: flex;
    align-items: center;
    gap: 2px;
    flex-shrink: 0;
  }

  .ghost-btn {
    width: 28px;
    height: 28px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    border-radius: var(--radius-sm);
    color: var(--text-secondary);
  }

  .ghost-btn:hover,
  .ghost-btn.active {
    background: var(--bg-surface);
    color: var(--text-primary);
  }

  .more-wrap {
    position: relative;
  }

  .more-menu {
    position: absolute;
    top: calc(100% + 6px);
    right: 0;
    z-index: 50;
    width: 204px;
    background: var(--bg-surface);
    border: 1px solid var(--border-strong);
    border-radius: var(--radius-md);
    padding: 5px;
    box-shadow: 0 16px 36px rgba(0, 0, 0, 0.6);
    display: flex;
    flex-direction: column;
    gap: 2px;
    transform-origin: top right;
    animation: menuPopIn var(--dur-fast) var(--ease-out);
  }

  @keyframes menuPopIn {
    from {
      opacity: 0;
      transform: translateY(-4px) scale(0.97);
    }
    to {
      opacity: 1;
      transform: translateY(0) scale(1);
    }
  }

  .more-item {
    display: flex;
    align-items: center;
    gap: 9px;
    width: 100%;
    padding: 7px 9px;
    border-radius: var(--radius-sm);
    font-size: 13px;
    color: var(--text-primary);
    text-align: left;
  }

  .more-item:hover {
    background: var(--bg-surface-hover);
  }

  .more-item.danger {
    color: #fca5a5;
  }

  .more-item.danger.armed {
    background: rgba(239, 68, 68, 0.22);
    color: #fecaca;
    font-weight: 600;
    animation: confirmShake 220ms var(--ease-out);
  }

  @keyframes confirmShake {
    0%,
    100% {
      transform: translateX(0);
    }
    25% {
      transform: translateX(-3px);
    }
    75% {
      transform: translateX(3px);
    }
  }

  .more-divider {
    height: 1px;
    background: var(--border-subtle);
    margin: 3px 4px;
  }

  .meta-link {
    padding: 0;
    color: var(--text-secondary);
    font-size: 13px;
  }

  .meta-link:hover {
    color: var(--text-primary);
  }

  .board-title-input {
    flex: 0 1 auto;
    width: auto;
    min-width: 120px;
    max-width: 100%;
    margin: 0;
    padding: 2px 4px;
    margin-left: -4px;
    border: none;
    border-radius: var(--radius-sm);
    background: transparent;
    color: var(--text-primary);
    font-family: inherit;
    font-size: 14px;
    font-weight: 600;
    letter-spacing: -0.01em;
    outline: none;
    field-sizing: content;
  }

  .board-title-input:hover,
  .board-title-input:focus {
    background: var(--bg-surface);
  }

  .board-title-input::placeholder {
    color: var(--text-muted);
  }

  .board-type-badge {
    font-size: 12px;
    flex-shrink: 0;
  }

  .save-status {
    margin-right: 8px;
    font-size: 12px;
    font-weight: 400;
    color: var(--text-muted);
    user-select: none;
    transition: color var(--dur-fast) var(--ease-out);
  }

  .save-status.saving {
    color: var(--text-secondary);
  }

  .save-status.saved {
    color: var(--text-muted);
  }

  .agent-toggle-btn {
    position: relative;
  }

  .agent-live-dot {
    position: absolute;
    top: 4px;
    right: 4px;
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: var(--accent-blue);
    animation: agentPulse 1.3s ease-in-out infinite;
  }

  .roadmap-btn {
    margin-left: 8px;
    height: 26px;
    padding: 0 10px;
    border-radius: 99px;
    border: 1px solid var(--status-warn-border);
    background: var(--status-warn-bg);
    color: var(--status-warn-fg);
    font-size: 11.5px;
    font-weight: 600;
    font-family: inherit;
    display: inline-flex;
    align-items: center;
    gap: 5px;
    cursor: pointer;
    flex-shrink: 0;
  }

  .roadmap-btn:hover:not(:disabled) {
    filter: brightness(1.08);
  }

  .roadmap-btn:disabled {
    opacity: 0.45;
    cursor: not-allowed;
  }
</style>
