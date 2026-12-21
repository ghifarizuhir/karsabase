<script lang="ts">
  import { fade, fly } from "svelte/transition";
  import { cubicOut } from "svelte/easing";
  import Icon from "./Icon.svelte";
  import {
    spaceInitial,
    type CreateSpaceInput,
    type Space,
  } from "$lib/workspace";

  interface Props {
    onCreateSpace: (input: CreateSpaceInput) => Promise<Space | null>;
    onOpenLinkedFolder?: (preferredName?: string) => Promise<boolean>;
    onImportSpaceFolder?: (
      files: FileList,
      preferredName?: string
    ) => Promise<boolean>;
    onClose: () => void;
  }

  let {
    onCreateSpace,
    onOpenLinkedFolder,
    onImportSpaceFolder,
    onClose,
  }: Props = $props();

  let spaceName = $state("");
  let isCreating = $state(false);
  let isOpeningLinked = $state(false);
  let isImportingFolder = $state(false);
  let folderInputEl = $state<HTMLInputElement | null>(null);
  let nameInputEl = $state<HTMLInputElement | null>(null);

  let isBusy = $derived(isCreating || isOpeningLinked || isImportingFolder);
  let previewInitial = $derived(spaceInitial(spaceName || "New Space"));

  $effect(() => {
    if (folderInputEl) {
      folderInputEl.setAttribute("webkitdirectory", "");
      folderInputEl.setAttribute("directory", "");
    }
  });

  $effect(() => {
    nameInputEl?.focus();
  });

  function handleKeydown(e: KeyboardEvent) {
    if (e.key === "Escape") {
      e.preventDefault();
      onClose();
    }
  }

  async function handleSubmit(e: SubmitEvent) {
    e.preventDefault();
    const trimmed = spaceName.trim();
    if (!trimmed || isBusy) return;
    isCreating = true;
    try {
      const created = await onCreateSpace({ name: trimmed });
      if (created) {
        onClose();
      }
    } finally {
      isCreating = false;
    }
  }

  async function handleOpenLinkedClick() {
    if (!onOpenLinkedFolder || isBusy) return;
    isOpeningLinked = true;
    try {
      const ok = await onOpenLinkedFolder(spaceName.trim() || undefined);
      if (ok) onClose();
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
      const ok = await onImportSpaceFolder(files, spaceName.trim() || undefined);
      if (ok) onClose();
    } finally {
      isImportingFolder = false;
      input.value = "";
    }
  }
</script>

<svelte:window onkeydown={handleKeydown} />

<!-- svelte-ignore a11y_click_events_have_key_events -->
<!-- svelte-ignore a11y_no_static_element_interactions -->
<div
  class="modal-backdrop"
  onclick={onClose}
  in:fade={{ duration: 140 }}
  out:fade={{ duration: 110 }}
>
  <div
    class="space-modal"
    role="dialog"
    aria-modal="true"
    aria-label="Add a new space"
    tabindex="-1"
    onclick={(e) => e.stopPropagation()}
    in:fly={{ y: 10, duration: 180, easing: cubicOut }}
    out:fly={{ y: 6, opacity: 0, duration: 120, easing: cubicOut }}
  >
    <header class="modal-header">
      <div>
        <h2 class="modal-title">Add a new space</h2>
        <p class="modal-subtitle">
          Start fresh in karsabase, or bring in a folder from your computer.
        </p>
      </div>
      <button type="button" class="close-btn" aria-label="Close" onclick={onClose}>
        <Icon name="x" size={16} />
      </button>
    </header>

    <form class="create-card" onsubmit={handleSubmit}>
      <div class="create-card-top">
        <span class="initial-badge" aria-hidden="true">{previewInitial}</span>
        <div class="create-card-copy">
          <span class="option-title">Create a new space</span>
          <span class="option-desc">
            A clean workspace stored locally — ready for your Pages, Tasks, Bookmarks, and Boards.
          </span>
        </div>
      </div>

      <div class="input-row">
        <input
          bind:this={nameInputEl}
          class="name-input"
          type="text"
          placeholder="Name your space (e.g. Work, Study, Ideas)…"
          bind:value={spaceName}
          disabled={isBusy}
          required
        />
        <button
          type="submit"
          class="primary-btn"
          disabled={isBusy || !spaceName.trim()}
        >
          {isCreating ? "Creating…" : "Create"}
        </button>
      </div>
    </form>

    {#if onOpenLinkedFolder || onImportSpaceFolder}
      <div class="or-divider">
        <span>or use a local folder</span>
      </div>

      <div class="folder-options">
        {#if onOpenLinkedFolder}
          <button
            type="button"
            class="folder-card"
            disabled={isBusy}
            onclick={handleOpenLinkedClick}
          >
            <span class="folder-icon sync">
              <Icon name="folder-open" size={16} color="var(--accent-green)" />
            </span>
            <span class="folder-copy">
              <span class="option-title">
                {isOpeningLinked ? "Opening folder…" : "Sync with a folder"}
              </span>
              <span class="option-desc">
                Work directly on your existing Markdown files. Everything stays in sync automatically.
              </span>
            </span>
            <span class="folder-arrow" aria-hidden="true">
              <Icon name="chevron-right" size={15} color="var(--text-muted)" />
            </span>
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
            class="folder-card"
            disabled={isBusy}
            onclick={() => folderInputEl?.click()}
          >
            <span class="folder-icon copy">
              <Icon name="folder" size={16} color="var(--accent-blue)" />
            </span>
            <span class="folder-copy">
              <span class="option-title">
                {isImportingFolder ? "Copying files…" : "Copy from a folder"}
              </span>
              <span class="option-desc">
                Bring your Markdown files into karsabase as a separate copy. Your original folder stays untouched.
              </span>
            </span>
            <span class="folder-arrow" aria-hidden="true">
              <Icon name="chevron-right" size={15} color="var(--text-muted)" />
            </span>
          </button>
        {/if}
      </div>
    {/if}
  </div>
</div>

<style>
  .modal-backdrop {
    position: fixed;
    inset: 0;
    background: var(--bg-backdrop, rgba(0, 0, 0, 0.56));
    display: flex;
    align-items: center;
    justify-content: center;
    z-index: 95;
    padding: 20px;
    backdrop-filter: blur(2px);
  }

  .space-modal {
    width: min(468px, 94vw);
    background: var(--bg-canvas);
    border: 1px solid var(--border-strong);
    border-radius: 14px;
    box-shadow: 0 24px 64px rgba(0, 0, 0, 0.52);
    padding: 20px;
    display: flex;
    flex-direction: column;
    gap: 14px;
  }

  .modal-header {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 12px;
  }

  .modal-title {
    margin: 0;
    font-size: 16px;
    font-weight: 650;
    color: var(--text-primary);
    letter-spacing: -0.015em;
  }

  .modal-subtitle {
    margin: 4px 0 0;
    font-size: 12.5px;
    line-height: 1.45;
    color: var(--text-muted);
  }

  .close-btn {
    width: 28px;
    height: 28px;
    border-radius: 7px;
    border: none;
    background: transparent;
    color: var(--text-muted);
    display: grid;
    place-items: center;
    cursor: pointer;
    flex-shrink: 0;
  }

  .close-btn:hover {
    background: var(--bg-hover);
    color: var(--text-primary);
  }

  .create-card {
    background: var(--bg-elevated);
    border: 1px solid var(--border-subtle);
    border-radius: 11px;
    padding: 14px;
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .create-card-top {
    display: flex;
    align-items: flex-start;
    gap: 11px;
  }

  .initial-badge {
    width: 34px;
    height: 34px;
    border-radius: 9px;
    background: var(--bg-active);
    border: 1px solid var(--border-strong);
    color: var(--text-primary);
    font-size: 14px;
    font-weight: 700;
    display: grid;
    place-items: center;
    flex-shrink: 0;
    letter-spacing: -0.01em;
  }

  .create-card-copy {
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
  }

  .option-title {
    font-size: 13.5px;
    font-weight: 600;
    color: var(--text-primary);
  }

  .option-desc {
    font-size: 12px;
    line-height: 1.42;
    color: var(--text-muted);
  }

  .input-row {
    display: flex;
    gap: 8px;
  }

  .name-input {
    flex: 1;
    min-width: 0;
    height: 34px;
    padding: 0 10px;
    border-radius: 8px;
    border: 1px solid var(--border-strong);
    background: var(--bg-canvas);
    color: var(--text-primary);
    font-size: 13px;
    font-family: inherit;
    outline: none;
  }

  .name-input:focus {
    border-color: var(--accent-blue);
  }

  .name-input::placeholder {
    color: var(--text-muted);
  }

  .primary-btn {
    height: 34px;
    padding: 0 14px;
    border-radius: 8px;
    border: none;
    background: var(--accent-blue);
    color: #fff;
    font-size: 13px;
    font-weight: 600;
    font-family: inherit;
    cursor: pointer;
    flex-shrink: 0;
    transition: opacity 0.12s ease;
  }

  .primary-btn:hover:not(:disabled) {
    opacity: 0.92;
  }

  .primary-btn:disabled {
    opacity: 0.45;
    cursor: not-allowed;
  }

  .or-divider {
    display: flex;
    align-items: center;
    gap: 10px;
    font-size: 11.5px;
    color: var(--text-muted);
  }

  .or-divider::before,
  .or-divider::after {
    content: "";
    flex: 1;
    height: 1px;
    background: var(--border-subtle);
  }

  .folder-options {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .folder-card {
    width: 100%;
    text-align: left;
    display: flex;
    align-items: center;
    gap: 11px;
    padding: 11px 12px;
    border-radius: 10px;
    border: 1px solid var(--border-subtle);
    background: var(--bg-elevated);
    cursor: pointer;
    font-family: inherit;
    transition: background 0.12s ease, border-color 0.12s ease;
  }

  .folder-card:hover:not(:disabled) {
    background: var(--bg-hover);
    border-color: var(--border-strong);
  }

  .folder-card:disabled {
    opacity: 0.55;
    cursor: wait;
  }

  .folder-icon {
    width: 34px;
    height: 34px;
    border-radius: 9px;
    display: grid;
    place-items: center;
    flex-shrink: 0;
  }

  .folder-icon.sync {
    background: rgba(74, 222, 128, 0.12);
  }

  .folder-icon.copy {
    background: rgba(96, 165, 250, 0.12);
  }

  .folder-copy {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .folder-arrow {
    flex-shrink: 0;
    display: grid;
    place-items: center;
  }

  .hidden-file-input {
    display: none;
  }
</style>
