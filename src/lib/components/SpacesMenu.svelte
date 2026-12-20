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
    onCreateSpace?: (input: CreateSpaceInput) => Promise<Space | null>;
    onOpenCreateSpaceModal?: () => void;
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
    onClose: () => void;
  }

  let {
    spaces,
    activeSpaceId,
    onSelectSpace,
    onCreateSpace,
    onOpenCreateSpaceModal,
    onOpenLinkedFolder,
    onImportSpaceFolder,
    onDeleteSpace,
    onClose,
  }: Props = $props();

  let showNewForm = $state(false);
  let newName = $state("");
  let newIcon = $state("🚀");
  let hasPickedIcon = $state(false);
  let isCreating = $state(false);
  let isOpeningLinked = $state(false);
  let isImportingFolder = $state(false);
  let folderInputEl = $state<HTMLInputElement | null>(null);

  $effect(() => {
    if (folderInputEl) {
      folderInputEl.setAttribute("webkitdirectory", "");
      folderInputEl.setAttribute("directory", "");
    }
  });

  function resetForm() {
    newName = "";
    newIcon = "🚀";
    hasPickedIcon = false;
    showNewForm = false;
  }

  async function handleSelect(spaceId: string) {
    onClose();
    await onSelectSpace(spaceId);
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
        resetForm();
        onClose();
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
        resetForm();
        onClose();
      }
    } finally {
      isImportingFolder = false;
      input.value = "";
    }
  }

  async function submitNewSpace(e: SubmitEvent) {
    e.preventDefault();
    const trimmed = newName.trim();
    if (!trimmed || isCreating || !onCreateSpace) return;
    isCreating = true;
    try {
      const created = await onCreateSpace({ name: trimmed, icon: newIcon });
      if (created) {
        resetForm();
        onClose();
      }
    } finally {
      isCreating = false;
    }
  }
</script>

<div class="spaces-menu" role="menu" aria-label="Spaces">
  <div class="menu-caption">Spaces</div>

  <div class="space-list">
    {#each spaces as space (space.id)}
      <div class="space-row" class:active={space.id === activeSpaceId}>
        <button
          type="button"
          class="space-row-btn"
          role="menuitem"
          title={space.source_kind === "folder" && space.root_path
            ? `${space.name} (Live Folder)\n${space.root_path}`
            : space.name}
          onclick={() => handleSelect(space.id)}
        >
          <span
            class="space-avatar"
            class:default-avatar={!isEmojiIcon(space.icon)}
          >
            {#if isEmojiIcon(space.icon)}
              {space.icon}
            {:else}
              <Icon name="sparkles" size={13} color="#1a1206" strokeWidth={2} />
            {/if}
            {#if space.source_kind === "folder"}
              <span class="live-dot" title="Live folder space"></span>
            {/if}
          </span>
          <span class="space-name">{space.name}</span>
          {#if space.id === activeSpaceId}
            <span class="active-check">
              <Icon name="check" size={13} color="var(--accent-blue)" />
            </span>
          {/if}
        </button>

        {#if spaces.length > 1 && space.id !== activeSpaceId}
          <button
            type="button"
            class="space-delete-btn"
            title={space.source_kind === "folder"
              ? `Unlink ${space.name} (keeps files on disk)`
              : `Delete ${space.name}`}
            aria-label={`Delete ${space.name}`}
            onclick={(e) => {
              e.stopPropagation();
              void onDeleteSpace(space.id);
            }}
          >
            <Icon name="x" size={11} />
          </button>
        {/if}
      </div>
    {/each}
  </div>

  <div class="menu-divider"></div>

  {#if !showNewForm}
    <button
      type="button"
      class="menu-action-btn"
      role="menuitem"
      onclick={() => {
        if (onOpenCreateSpaceModal) {
          onClose();
          onOpenCreateSpaceModal();
        } else {
          showNewForm = true;
        }
      }}
    >
      <Icon name="plus" size={14} />
      <span>New space…</span>
    </button>

    {#if onOpenLinkedFolder}
      <button
        type="button"
        class="menu-action-btn"
        role="menuitem"
        disabled={isOpeningLinked}
        onclick={handleOpenLinkedClick}
        title="Read & write .md files directly on disk"
      >
        <Icon name="folder-open" size={14} color="#86efac" />
        <span>{isOpeningLinked ? "Opening folder…" : "Open live folder…"}</span>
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
        class="menu-action-btn"
        role="menuitem"
        disabled={isImportingFolder}
        onclick={() => folderInputEl?.click()}
        title="Copy Markdown files into karsabase SQLite database"
      >
        <Icon name="folder" size={14} />
        <span>{isImportingFolder ? "Importing…" : "Import folder as copy…"}</span>
      </button>
    {/if}
  {:else}
    <form class="new-space-form" onsubmit={submitNewSpace}>
      <div class="form-title">New Space</div>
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
        <button type="button" class="cancel-btn" onclick={resetForm}>
          Cancel
        </button>
        <button
          type="submit"
          class="create-btn"
          disabled={isCreating || !newName.trim()}
        >
          Create
        </button>
      </div>
    </form>
  {/if}
</div>

<style>
  .spaces-menu {
    position: absolute;
    top: calc(100% + 6px);
    left: 0;
    width: 248px;
    padding: 6px;
    border-radius: 12px;
    background: var(--bg-elevated);
    border: 1px solid var(--border-strong);
    box-shadow: 0 18px 44px rgba(0, 0, 0, 0.6);
    z-index: 70;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .menu-caption {
    font-size: 11px;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.05em;
    color: var(--text-muted);
    padding: 4px 8px 3px;
  }

  .space-list {
    display: flex;
    flex-direction: column;
    gap: 2px;
    max-height: 260px;
    overflow-y: auto;
  }

  .space-row {
    display: flex;
    align-items: center;
    border-radius: 8px;
    padding-right: 2px;
  }

  .space-row:hover {
    background: rgba(var(--ink-rgb), 0.06);
  }

  .space-row.active {
    background: rgba(var(--ink-rgb), 0.08);
  }

  .space-row-btn {
    display: flex;
    align-items: center;
    gap: 9px;
    flex: 1 1 auto;
    min-width: 0;
    padding: 6px 8px;
    border-radius: 8px;
    text-align: left;
    color: var(--text-primary);
    font-size: 13px;
    font-weight: 500;
  }

  .space-avatar {
    position: relative;
    width: 24px;
    height: 24px;
    border-radius: 7px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    font-size: 13px;
    background: rgba(var(--ink-rgb), 0.08);
    flex-shrink: 0;
  }

  .space-avatar.default-avatar {
    background: linear-gradient(145deg, #fbbf24 0%, #f59e0b 65%, #d97706 100%);
  }

  .live-dot {
    position: absolute;
    right: -2px;
    bottom: -2px;
    width: 7px;
    height: 7px;
    border-radius: 999px;
    background: #22c55e;
    border: 1.5px solid #1d1d1f;
  }

  .space-name {
    flex: 1 1 auto;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .active-check {
    display: inline-flex;
    align-items: center;
    flex-shrink: 0;
  }

  .space-delete-btn {
    width: 22px;
    height: 22px;
    border-radius: 6px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    color: var(--text-muted);
    opacity: 0;
    flex-shrink: 0;
  }

  .space-row:hover .space-delete-btn,
  .space-delete-btn:focus-visible {
    opacity: 1;
  }

  .space-delete-btn:hover {
    background: rgba(248, 113, 113, 0.16);
    color: #fca5a5;
  }

  .menu-divider {
    height: 1px;
    background: var(--border-subtle);
    margin: 4px 2px;
  }

  .menu-action-btn {
    display: flex;
    align-items: center;
    gap: 8px;
    width: 100%;
    padding: 6px 8px;
    border-radius: 7px;
    font-size: 12.5px;
    color: var(--text-secondary);
    text-align: left;
  }

  .menu-action-btn:hover:not(:disabled) {
    background: rgba(var(--ink-rgb), 0.07);
    color: var(--text-primary);
  }

  .menu-action-btn:disabled {
    opacity: 0.5;
    cursor: default;
  }

  .hidden-file-input {
    display: none;
  }

  .new-space-form {
    padding: 6px 4px 4px;
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .form-title {
    font-size: 11px;
    font-weight: 600;
    color: var(--text-secondary);
    padding: 0 2px;
  }

  .form-input {
    width: 100%;
    padding: 7px 9px;
    border-radius: 7px;
    border: 1px solid var(--border-strong);
    background: var(--bg-input);
    color: var(--text-primary);
    font: inherit;
    font-size: 13px;
  }

  .emoji-row {
    display: flex;
    flex-wrap: wrap;
    gap: 3px;
  }

  .emoji-pick {
    width: 26px;
    height: 26px;
    border-radius: 6px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    font-size: 13px;
  }

  .emoji-pick:hover {
    background: rgba(var(--ink-rgb), 0.08);
  }

  .emoji-pick.selected {
    background: rgba(59, 130, 246, 0.25);
    outline: 1px solid rgba(59, 130, 246, 0.6);
  }

  .form-actions {
    display: flex;
    justify-content: flex-end;
    gap: 6px;
  }

  .cancel-btn {
    padding: 5px 10px;
    border-radius: 6px;
    font-size: 12px;
    color: var(--text-secondary);
  }

  .cancel-btn:hover {
    background: rgba(var(--ink-rgb), 0.06);
    color: var(--text-primary);
  }

  .create-btn {
    padding: 5px 12px;
    border-radius: 6px;
    font-size: 12px;
    font-weight: 500;
    background: var(--accent-blue);
    color: #ffffff;
  }

  .create-btn:disabled {
    opacity: 0.45;
    cursor: default;
  }
</style>
