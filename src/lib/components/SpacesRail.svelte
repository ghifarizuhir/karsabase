<script lang="ts">
  import Icon from "./Icon.svelte";
  import {
    OBJECT_ICON_PRESETS,
    isEmojiIcon,
    type CreateSpaceInput,
    type Space,
  } from "$lib/workspace";

  interface Props {
    spaces: Space[];
    activeSpaceId: string;
    onSelectSpace: (spaceId: string) => void | Promise<void>;
    onCreateSpace: (input: CreateSpaceInput) => Promise<Space | null>;
    onOpenLinkedFolder?: (
      preferredName?: string,
      preferredIcon?: string
    ) => Promise<boolean>;
    onImportSpaceFolder?: (
      files: FileList,
      preferredName?: string,
      preferredIcon?: string
    ) => Promise<boolean>;
    onDeleteSpace: (spaceId: string) => Promise<void>;
    onOpenArchive?: () => void;
    onOpenSettings?: () => void;
    onImportMarkdown?: (file: File) => void | Promise<void>;
    onClose?: () => void;
  }

  let {
    spaces,
    activeSpaceId,
    onSelectSpace,
    onCreateSpace,
    onOpenLinkedFolder,
    onImportSpaceFolder,
    onDeleteSpace,
    onOpenArchive,
    onOpenSettings,
    onImportMarkdown,
  }: Props = $props();

  let showNewForm = $state(false);
  let newName = $state("");
  let newIcon = $state("🚀");
  let hasPickedIcon = $state(false);
  let isCreating = $state(false);
  let isOpeningLinked = $state(false);
  let isImportingFolder = $state(false);
  let fileInputEl = $state<HTMLInputElement | null>(null);
  let folderInputEl = $state<HTMLInputElement | null>(null);

  $effect(() => {
    if (folderInputEl) {
      folderInputEl.setAttribute("webkitdirectory", "");
      folderInputEl.setAttribute("directory", "");
    }
  });

  function shortLabel(name: string): string {
    const firstWord = name.trim().split(/\s+/)[0] || name.trim();
    return firstWord.length > 9 ? `${firstWord.slice(0, 8)}…` : firstWord;
  }

  function handleFilePicked(e: Event) {
    const input = e.currentTarget as HTMLInputElement;
    const file = input.files?.[0];
    if (file && onImportMarkdown) {
      void onImportMarkdown(file);
    }
    input.value = "";
  }

  async function handleOpenLinkedClick() {
    if (!onOpenLinkedFolder || isOpeningLinked) return;
    isOpeningLinked = true;
    try {
      const ok = await onOpenLinkedFolder(
        newName.trim() || undefined,
        hasPickedIcon ? newIcon : undefined
      );
      if (ok) {
        newName = "";
        newIcon = "🚀";
        hasPickedIcon = false;
        showNewForm = false;
      }
    } finally {
      isOpeningLinked = false;
    }
  }

  async function handleFolderPicked(e: Event) {
    const input = e.currentTarget as HTMLInputElement;
    const files = input.files;
    if (!files || files.length === 0 || !onImportSpaceFolder) {
      input.value = "";
      return;
    }
    isImportingFolder = true;
    try {
      const ok = await onImportSpaceFolder(
        files,
        newName.trim() || undefined,
        hasPickedIcon ? newIcon : undefined
      );
      if (ok) {
        newName = "";
        newIcon = "🚀";
        hasPickedIcon = false;
        showNewForm = false;
      }
    } finally {
      isImportingFolder = false;
      input.value = "";
    }
  }

  async function submitNewSpace(e: SubmitEvent) {
    e.preventDefault();
    const trimmed = newName.trim();
    if (!trimmed || isCreating) return;
    isCreating = true;
    try {
      const created = await onCreateSpace({ name: trimmed, icon: newIcon });
      if (created) {
        newName = "";
        newIcon = "🚀";
        hasPickedIcon = false;
        showNewForm = false;
      }
    } finally {
      isCreating = false;
    }
  }
</script>

<aside class="spaces-rail" aria-label="Spaces">
  <div class="rail-top">
    <ul class="space-list">
      {#each spaces as space (space.id)}
        <li class="space-item-wrap">
          <button
            type="button"
            class="space-btn"
            class:active={space.id === activeSpaceId}
            title={space.source_kind === "folder" && space.root_path
              ? `${space.name} (Live Folder)\n${space.root_path}`
              : space.name}
            onclick={() => onSelectSpace(space.id)}
          >
            <span class="space-avatar" class:default-avatar={!isEmojiIcon(space.icon)}>
              {#if isEmojiIcon(space.icon)}
                {space.icon}
              {:else}
                <Icon name="sparkles" size={16} color="#1a1206" strokeWidth={2} />
              {/if}
              {#if space.source_kind === "folder"}
                <span class="live-dot" title="Live folder space" aria-label="Live folder"></span>
              {/if}
            </span>
            <span class="space-subtitle">{shortLabel(space.name)}</span>
          </button>

          {#if spaces.length > 1 && space.id !== activeSpaceId}
            <button
              type="button"
              class="space-delete-badge"
              title={space.source_kind === "folder"
                ? `Unlink ${space.name} (keeps files on disk)`
                : `Delete ${space.name}`}
              onclick={() => onDeleteSpace(space.id)}
            >
              ×
            </button>
          {/if}
        </li>
      {/each}
    </ul>

    <button
      type="button"
      class="space-btn new-btn"
      class:active={showNewForm}
      title="New space"
      onclick={() => (showNewForm = !showNewForm)}
    >
      <span class="new-tile">
        <Icon name="plus" size={15} />
      </span>
      <span class="space-subtitle">New</span>
    </button>
  </div>

  {#if showNewForm}
    <form class="new-space-popover" onsubmit={submitNewSpace}>
      <div class="popover-title">New Space</div>
      <input
        class="form-input"
        type="text"
        placeholder="Space name..."
        bind:value={newName}
        required
      />
      <div class="emoji-row">
        {#each OBJECT_ICON_PRESETS.slice(0, 8) as em}
          <button
            type="button"
            class="emoji-pick"
            class:selected={newIcon === em}
            onclick={() => {
              newIcon = em;
              hasPickedIcon = true;
            }}
          >
            {em}
          </button>
        {/each}
      </div>
      <div class="form-actions">
        <button
          type="button"
          class="cancel-btn"
          onclick={() => (showNewForm = false)}
        >
          Cancel
        </button>
        <button
          type="submit"
          class="create-btn"
          disabled={isCreating || isImportingFolder || !newName.trim()}
        >
          Create
        </button>
      </div>

      {#if onOpenLinkedFolder || onImportSpaceFolder}
        <div class="popover-divider"></div>
        {#if onOpenLinkedFolder}
          <button
            type="button"
            class="import-folder-btn primary-folder-btn"
            disabled={isCreating || isImportingFolder || isOpeningLinked}
            onclick={handleOpenLinkedClick}
            title="Read & write .md files directly on disk (ideal for VS Code / AI agents)"
          >
            <Icon name="folder-open" size={14} color="#86efac" />
            <span>{isOpeningLinked ? "Opening folder..." : "Open live folder…"}</span>
          </button>
        {/if}
        {#if onImportSpaceFolder}
          <input
            bind:this={folderInputEl}
            type="file"
            multiple
            class="hidden-file-input"
            onchange={handleFolderPicked}
          />
          <button
            type="button"
            class="import-folder-btn"
            disabled={isCreating || isImportingFolder || isOpeningLinked}
            onclick={() => folderInputEl?.click()}
            title="Copy Markdown files into karsabase SQLite database"
          >
            <Icon name="folder" size={14} />
            <span>{isImportingFolder ? "Importing copy..." : "Import folder as copy…"}</span>
          </button>
        {/if}
      {/if}
    </form>
  {/if}
</aside>

<style>
  .spaces-rail {
    position: relative;
    width: 64px;
    flex-shrink: 0;
    background: transparent;
    padding: 6px 4px;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: space-between;
    overflow: visible;
  }

  .rail-top {
    width: 100%;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 4px;
  }

  .space-list {
    list-style: none;
    margin: 0;
    padding: 0;
    width: 100%;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 4px;
  }

  .space-item-wrap {
    position: relative;
    width: 100%;
    display: flex;
    justify-content: center;
  }

  .space-btn {
    position: relative;
    width: 56px;
    padding: 6px 2px;
    border-radius: 10px;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 4px;
    color: var(--text-secondary);
    transition: background 120ms ease, color 120ms ease;
  }

  .space-btn:hover {
    background: rgba(var(--ink-rgb), 0.05);
    color: var(--text-primary);
  }

  .space-btn.active {
    background: var(--bg-surface);
    color: var(--text-primary);
  }

  .space-btn.active::before {
    content: "";
    position: absolute;
    left: -4px;
    top: 50%;
    transform: translateY(-50%) scaleY(1);
    width: 3px;
    height: 22px;
    border-radius: 999px;
    background: var(--accent-blue);
    animation: railPillIn 180ms var(--ease-spring);
  }

  @keyframes railPillIn {
    from {
      opacity: 0;
      transform: translateY(-50%) scaleY(0.35);
    }
    to {
      opacity: 1;
      transform: translateY(-50%) scaleY(1);
    }
  }

  .space-avatar {
    position: relative;
    width: 32px;
    height: 32px;
    border-radius: 9px;
    background: var(--bg-surface);
    font-size: 16px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
    transition: transform var(--dur-fast) var(--ease-out), box-shadow var(--dur-fast) var(--ease-out);
  }

  .live-dot {
    position: absolute;
    right: -2px;
    bottom: -2px;
    width: 9px;
    height: 9px;
    border-radius: 999px;
    background: #4ade80;
    border: 2px solid var(--bg-frame);
    box-shadow: 0 0 0 1px rgba(74, 222, 128, 0.25);
  }

  .space-btn:hover .space-avatar {
    transform: scale(1.05);
  }

  .space-avatar.default-avatar {
    background: linear-gradient(145deg, #fbbf24 0%, #f59e0b 65%, #d97706 100%);
    box-shadow: 0 2px 8px rgba(0, 0, 0, 0.35);
  }

  .new-tile {
    width: 32px;
    height: 32px;
    border-radius: 9px;
    border: 1px dashed var(--border-strong);
    display: inline-flex;
    align-items: center;
    justify-content: center;
    color: var(--text-secondary);
  }

  .new-btn:hover .new-tile {
    color: var(--text-primary);
    border-color: rgba(var(--ink-rgb), 0.3);
    background: rgba(var(--ink-rgb), 0.04);
  }

  .space-subtitle {
    font-size: 10px;
    line-height: 1.15;
    max-width: 52px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    letter-spacing: 0.01em;
  }

  .space-delete-badge {
    position: absolute;
    top: 2px;
    right: 2px;
    width: 16px;
    height: 16px;
    border-radius: 999px;
    background: var(--bg-surface-hover);
    border: 1px solid var(--border-strong);
    color: var(--text-secondary);
    font-size: 11px;
    line-height: 1;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    opacity: 0;
  }

  .space-item-wrap:hover .space-delete-badge {
    opacity: 1;
  }

  .space-delete-badge:hover {
    color: #fecaca;
    background: rgba(239, 68, 68, 0.75);
  }

  .new-space-popover {
    position: absolute;
    left: calc(100% + 10px);
    top: 48px;
    z-index: 60;
    width: 224px;
    padding: 12px;
    border-radius: var(--radius-md);
    background: var(--bg-surface);
    border: 1px solid var(--border-strong);
    box-shadow: 0 18px 42px rgba(0, 0, 0, 0.65);
    display: flex;
    flex-direction: column;
    gap: 9px;
    transform-origin: left top;
    animation: popoverPopIn var(--dur-fast) var(--ease-out);
  }

  @keyframes popoverPopIn {
    from {
      opacity: 0;
      transform: translateX(-6px) scale(0.97);
    }
    to {
      opacity: 1;
      transform: translateX(0) scale(1);
    }
  }

  .popover-title {
    font-size: 12px;
    font-weight: 600;
    color: var(--text-primary);
  }

  .form-input {
    width: 100%;
    padding: 6px 9px;
    border-radius: var(--radius-sm);
    border: 1px solid var(--border-subtle);
    background: var(--bg-canvas);
    color: var(--text-primary);
    font: inherit;
    font-size: 12px;
    outline: none;
  }

  .form-input:focus {
    border-color: var(--accent-blue);
  }

  .emoji-row {
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    gap: 4px;
  }

  .emoji-pick {
    padding: 5px;
    border-radius: 6px;
    font-size: 15px;
    background: var(--bg-canvas);
    border: 1px solid transparent;
  }

  .emoji-pick.selected {
    border-color: var(--accent-blue);
    background: rgba(59, 130, 246, 0.16);
  }

  .form-actions {
    display: flex;
    justify-content: flex-end;
    gap: 6px;
  }

  .cancel-btn {
    padding: 4px 8px;
    border-radius: var(--radius-sm);
    font-size: 11px;
    color: var(--text-secondary);
  }

  .cancel-btn:hover {
    color: var(--text-primary);
  }

  .create-btn {
    padding: 4px 10px;
    border-radius: var(--radius-sm);
    background: var(--accent-blue);
    color: #ffffff;
    font-weight: 600;
    font-size: 11px;
  }

  .create-btn:disabled {
    opacity: 0.45;
    cursor: not-allowed;
  }

  .popover-divider {
    height: 1px;
    background: var(--border-subtle);
    margin: 2px 0;
  }

  .import-folder-btn {
    width: 100%;
    padding: 6px 8px;
    border-radius: var(--radius-sm);
    background: rgba(var(--ink-rgb), 0.04);
    border: 1px solid var(--border-subtle);
    color: var(--text-secondary);
    font-size: 11px;
    font-weight: 500;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 6px;
  }

  .import-folder-btn:hover:not(:disabled) {
    background: var(--bg-surface-hover);
    border-color: var(--border-strong);
    color: var(--text-primary);
  }

  .import-folder-btn:disabled {
    opacity: 0.5;
    cursor: wait;
  }

  .primary-folder-btn {
    background: rgba(74, 222, 128, 0.08);
    border-color: rgba(74, 222, 128, 0.24);
    color: var(--text-primary);
  }

  .primary-folder-btn:hover:not(:disabled) {
    background: rgba(74, 222, 128, 0.14);
    border-color: rgba(74, 222, 128, 0.42);
  }

  .hidden-file-input {
    display: none;
  }
</style>
