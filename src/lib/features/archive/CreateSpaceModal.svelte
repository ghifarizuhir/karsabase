<script lang="ts">
  import { fade, fly, slide } from "svelte/transition";
  import { cubicOut } from "svelte/easing";
  import Icon from "$lib/shared/Icon.svelte";
  import { spaceInitial } from "$lib/domain/catalog";
  import { type CreateSpaceInput, type Space } from "$lib/domain/types";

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

  let showCreateForm = $state(false);
  let spaceName = $state("");
  let isCreating = $state(false);
  let isOpeningLinked = $state(false);
  let isImportingFolder = $state(false);
  let folderInputEl = $state<HTMLInputElement | null>(null);
  let nameInputEl = $state<HTMLInputElement | null>(null);

  let isBusy = $derived(isCreating || isOpeningLinked || isImportingFolder);
  let previewInitial = $derived(spaceInitial(spaceName || "New Space"));
  let hasFolderOptions = $derived(
    Boolean(onOpenLinkedFolder || onImportSpaceFolder)
  );

  $effect(() => {
    if (folderInputEl) {
      folderInputEl.setAttribute("webkitdirectory", "");
      folderInputEl.setAttribute("directory", "");
    }
  });

  $effect(() => {
    if (showCreateForm || !hasFolderOptions) {
      requestAnimationFrame(() => nameInputEl?.focus());
    }
  });

  function handleKeydown(e: KeyboardEvent) {
    if (e.key === "Escape") {
      e.preventDefault();
      if (showCreateForm && hasFolderOptions && !isBusy) {
        showCreateForm = false;
      } else {
        onClose();
      }
    }
  }

  function openCreateForm() {
    if (isBusy) return;
    showCreateForm = true;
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
  in:fade={{ duration: 150 }}
  out:fade={{ duration: 110 }}
>
  <div
    class="space-modal"
    role="dialog"
    aria-modal="true"
    aria-label="Add a new space"
    tabindex="-1"
    onclick={(e) => e.stopPropagation()}
    in:fly={{ y: 12, duration: 200, easing: cubicOut }}
    out:fly={{ y: 6, opacity: 0, duration: 120, easing: cubicOut }}
  >
    <button
      type="button"
      class="close-btn"
      aria-label="Close"
      onclick={onClose}
    >
      <Icon name="x" size={16} />
    </button>

    <header class="modal-header">
      <h2 class="modal-title">Add a new space</h2>
      <p class="modal-subtitle">
        Bring in a folder from your computer, or start fresh right here.
      </p>
    </header>

    {#if hasFolderOptions}
      <div class="grouped-card">
        {#if onOpenLinkedFolder}
          <div class="option-row">
            <span class="row-tile sync" aria-hidden="true">
              <svg width="20" height="20" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">
                <path d="M2 6a2 2 0 0 1 2-2h5.2a2 2 0 0 1 1.6.8L12 6.5h8a2 2 0 0 1 2 2v1H3.6a2 2 0 0 0-1.6.8V6Z" opacity="0.85" />
                <path d="M3.6 11H21a1 1 0 0 1 .96 1.28l-2 6.5A2 2 0 0 1 18.05 20H4a2 2 0 0 1-2-2v-5a2 2 0 0 1 1.6-2Z" />
              </svg>
            </span>
            <div class="row-copy">
              <span class="row-title">Sync with a folder</span>
              <span class="row-desc">
                Work directly with local Markdown files.
              </span>
            </div>
            <button
              type="button"
              class="pill-btn"
              disabled={isBusy}
              onclick={handleOpenLinkedClick}
            >
              {isOpeningLinked ? "Opening…" : "Sync"}
            </button>
          </div>
        {/if}

        {#if onOpenLinkedFolder && onImportSpaceFolder}
          <div class="row-divider" aria-hidden="true"></div>
        {/if}

        {#if onImportSpaceFolder}
          <input
            bind:this={folderInputEl}
            type="file"
            multiple
            class="hidden-file-input"
            onchange={handleFolderPicked}
          />
          <div class="option-row">
            <span class="row-tile copy" aria-hidden="true">
              <svg width="20" height="20" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">
                <path d="M2 6a2 2 0 0 1 2-2h5.2a2 2 0 0 1 1.6.8L12 6.5h8a2 2 0 0 1 2 2V18a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V6Z" />
              </svg>
            </span>
            <div class="row-copy">
              <span class="row-title">Copy from a folder</span>
              <span class="row-desc">
                Import a copy. Original folder stays untouched.
              </span>
            </div>
            <button
              type="button"
              class="pill-btn"
              disabled={isBusy}
              onclick={() => folderInputEl?.click()}
            >
              {isImportingFolder ? "Copying…" : "Import"}
            </button>
          </div>
        {/if}
      </div>
    {/if}

    <div class="create-section">
      {#if !showCreateForm && hasFolderOptions}
        <button
          type="button"
          class="create-trigger"
          disabled={isBusy}
          onclick={openCreateForm}
        >
          <span class="row-tile plus" aria-hidden="true">
            <Icon name="plus" size={18} color="var(--text-secondary)" />
          </span>
          <span class="create-trigger-label">Create a new space</span>
        </button>
      {:else}
        <form
          class="create-inline"
          onsubmit={handleSubmit}
          in:slide={{ duration: 160, easing: cubicOut }}
        >
          <span class="row-tile initial" aria-hidden="true">
            {previewInitial}
          </span>
          <div class="create-input-wrap">
            <input
              bind:this={nameInputEl}
              class="name-input"
              type="text"
              placeholder="Name your space (e.g. Work, Study)…"
              bind:value={spaceName}
              disabled={isBusy}
              required
            />
            <span class="create-hint">
              Starts with Pages, Tasks, Bookmarks &amp; Boards.
            </span>
          </div>
          <button
            type="submit"
            class="pill-btn"
            disabled={isBusy || !spaceName.trim()}
          >
            {isCreating ? "Creating…" : "Create"}
          </button>
        </form>
      {/if}
    </div>
  </div>
</div>

<style>
  .modal-backdrop {
    position: fixed;
    inset: 0;
    background: var(--bg-backdrop);
    display: flex;
    align-items: center;
    justify-content: center;
    z-index: 95;
    padding: 24px;
    backdrop-filter: blur(3px);
  }

  .space-modal {
    position: relative;
    width: min(536px, 94vw);
    background: var(--bg-canvas);
    border: 1px solid var(--border-subtle);
    border-radius: 18px;
    box-shadow: var(--shadow-panel);
    padding: 32px 32px 26px;
    display: flex;
    flex-direction: column;
    gap: 20px;
  }

  .close-btn {
    position: absolute;
    top: 16px;
    right: 16px;
    width: 30px;
    height: 30px;
    border-radius: 999px;
    border: none;
    background: transparent;
    color: var(--text-muted);
    display: grid;
    place-items: center;
    cursor: pointer;
  }

  .close-btn:hover {
    background: var(--bg-surface);
    color: var(--text-primary);
  }

  .modal-header {
    padding-right: 28px;
  }

  .modal-title {
    margin: 0;
    font-size: 22px;
    font-weight: 650;
    color: var(--text-primary);
    letter-spacing: -0.025em;
    line-height: 1.25;
  }

  .modal-subtitle {
    margin: 6px 0 0;
    font-size: 13.5px;
    line-height: 1.5;
    color: var(--text-secondary);
  }

  .grouped-card {
    background: var(--bg-card);
    border: 1px solid var(--border-subtle);
    border-radius: 16px;
    padding: 4px 20px;
    display: flex;
    flex-direction: column;
  }

  .option-row {
    display: flex;
    align-items: center;
    gap: 14px;
    padding: 16px 0;
  }

  .row-divider {
    height: 1px;
    background: var(--border-subtle);
  }

  .row-tile {
    width: 42px;
    height: 42px;
    border-radius: 10px;
    display: grid;
    place-items: center;
    flex-shrink: 0;
    font-size: 15px;
    font-weight: 650;
    letter-spacing: -0.01em;
  }

  .row-tile.sync {
    background: #16a34a;
    color: #ffffff;
  }

  .row-tile.copy {
    background: #2563eb;
    color: #ffffff;
  }

  .row-tile.plus {
    background: var(--bg-surface);
    color: var(--text-secondary);
  }

  .row-tile.initial {
    background: #7c3aed;
    color: #ffffff;
  }

  .row-copy {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .row-title {
    font-size: 14px;
    font-weight: 600;
    color: var(--text-primary);
    line-height: 1.3;
  }

  .row-desc {
    font-size: 12.5px;
    color: var(--text-secondary);
    line-height: 1.35;
  }

  .pill-btn {
    min-width: 84px;
    height: 34px;
    padding: 0 18px;
    border-radius: 999px;
    border: none;
    background: var(--text-primary);
    color: var(--bg-canvas);
    font-size: 12.5px;
    font-weight: 600;
    font-family: inherit;
    text-align: center;
    cursor: pointer;
    flex-shrink: 0;
    transition: opacity var(--dur-fast) var(--ease-out),
      transform var(--dur-fast) var(--ease-out);
  }

  .pill-btn:hover:not(:disabled) {
    opacity: 0.88;
  }

  .pill-btn:active:not(:disabled) {
    transform: scale(0.97);
  }

  .pill-btn:disabled {
    opacity: 0.38;
    cursor: not-allowed;
  }

  .create-section {
    padding: 0 21px;
  }

  .create-trigger {
    width: 100%;
    display: flex;
    align-items: center;
    gap: 14px;
    padding: 4px 0;
    border-radius: 12px;
    background: transparent;
    border: none;
    text-align: left;
    cursor: pointer;
    transition: opacity var(--dur-fast) var(--ease-out);
  }

  .create-trigger:hover:not(:disabled) .row-tile.plus {
    background: var(--bg-surface-hover);
    border-color: var(--border-strong);
  }

  .create-trigger:hover:not(:disabled) .create-trigger-label {
    color: var(--text-primary);
  }

  .create-trigger:disabled {
    opacity: 0.5;
    cursor: wait;
  }

  .create-trigger-label {
    font-size: 14px;
    font-weight: 600;
    color: var(--text-primary);
  }

  .create-inline {
    display: flex;
    align-items: flex-start;
    gap: 14px;
    padding: 4px 0;
  }

  .create-inline .row-tile.initial {
    margin-top: 0;
  }

  .create-inline .pill-btn {
    margin-top: 4px;
  }

  .create-input-wrap {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 5px;
  }

  .name-input {
    width: 100%;
    height: 42px;
    padding: 0 12px;
    border-radius: 10px;
    border: 1px solid var(--border-strong);
    background: var(--bg-input);
    color: var(--text-primary);
    font-size: 13.5px;
    font-family: inherit;
    outline: none;
    transition: border-color var(--dur-fast) var(--ease-out);
  }

  .name-input:focus {
    border-color: var(--accent-violet);
  }

  .name-input::placeholder {
    color: var(--text-muted);
  }

  .create-hint {
    font-size: 11.5px;
    color: var(--text-muted);
    padding-left: 2px;
  }

  .hidden-file-input {
    display: none;
  }
</style>
