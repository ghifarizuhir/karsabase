<script lang="ts">
  import { onDestroy } from "svelte";
  import Icon from "$lib/shared/Icon.svelte";

  interface Props {
    objectId: string;
    fileRelPath?: string | null;
    isLinkedSpace?: boolean;
    onCopyRelativePath?: (objectId: string) => void | Promise<void>;
    onExportMarkdown?: (objectId: string) => void | Promise<void>;
    onArchiveObject?: (objectId: string) => void | Promise<void>;
    onDeleteObject?: (objectId: string) => void | Promise<void>;
  }

  let {
    objectId,
    fileRelPath = null,
    isLinkedSpace = false,
    onCopyRelativePath,
    onExportMarkdown,
    onArchiveObject,
    onDeleteObject,
  }: Props = $props();

  let open = $state(false);
  let confirmDelete = $state(false);
  let btnEl = $state<HTMLButtonElement | null>(null);
  let menuEl = $state<HTMLDivElement | null>(null);
  let menuPos = $state({ top: 0, left: 0 });
  let disarmTimer: ReturnType<typeof setTimeout> | null = null;

  function close() {
    open = false;
    confirmDelete = false;
    if (disarmTimer) {
      clearTimeout(disarmTimer);
      disarmTimer = null;
    }
  }

  function updatePosition() {
    if (!btnEl) return;
    const rect = btnEl.getBoundingClientRect();
    const menuWidth = 196;
    const estimatedHeight = 160;
    let left = rect.right + 6;
    if (left + menuWidth > window.innerWidth - 8) {
      left = Math.max(8, rect.left - menuWidth - 6);
    }
    let top = rect.top;
    if (top + estimatedHeight > window.innerHeight - 8) {
      top = Math.max(8, window.innerHeight - estimatedHeight - 8);
    }
    menuPos = { top, left };
  }

  function toggleMenu(e: MouseEvent) {
    e.stopPropagation();
    e.preventDefault();
    if (open) {
      close();
    } else {
      updatePosition();
      open = true;
      confirmDelete = false;
    }
  }

  function handleWindowPointerDown(e: PointerEvent) {
    if (!open) return;
    const target = e.target as Node | null;
    if (
      target &&
      btnEl &&
      !btnEl.contains(target) &&
      (!menuEl || !menuEl.contains(target))
    ) {
      close();
    }
  }

  function handleWindowKeydown(e: KeyboardEvent) {
    if (open && e.key === "Escape") {
      close();
    }
  }

  function handleWindowScroll() {
    if (open) close();
  }

  function handleDeleteClick(e: MouseEvent) {
    e.stopPropagation();
    if (!confirmDelete) {
      confirmDelete = true;
      if (disarmTimer) clearTimeout(disarmTimer);
      disarmTimer = setTimeout(() => {
        confirmDelete = false;
        disarmTimer = null;
      }, 3000);
      return;
    }
    close();
    void onDeleteObject?.(objectId);
  }

  onDestroy(() => {
    if (disarmTimer) clearTimeout(disarmTimer);
  });
</script>

<svelte:window
  onpointerdown={handleWindowPointerDown}
  onkeydown={handleWindowKeydown}
  onscrollcapture={handleWindowScroll}
/>

<button
  bind:this={btnEl}
  type="button"
  class="obj-more-btn"
  class:open
  title="More actions"
  aria-label="More actions"
  aria-haspopup="menu"
  aria-expanded={open}
  onclick={toggleMenu}
>
  <Icon name="more" size={13} />
</button>

{#if open}
  <!-- svelte-ignore a11y_click_events_have_key_events -->
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div
    bind:this={menuEl}
    class="obj-more-menu"
    role="menu"
    tabindex="-1"
    style={`top: ${menuPos.top}px; left: ${menuPos.left}px;`}
    onclick={(e) => e.stopPropagation()}
  >
    {#if isLinkedSpace && fileRelPath && onCopyRelativePath}
      <button
        type="button"
        class="obj-more-item"
        role="menuitem"
        onclick={() => {
          close();
          void onCopyRelativePath(objectId);
        }}
      >
        <Icon name="copy" size={14} color="var(--text-secondary)" />
        <span>Copy relative path</span>
      </button>
    {/if}
    {#if onExportMarkdown}
      <button
        type="button"
        class="obj-more-item"
        role="menuitem"
        onclick={() => {
          close();
          void onExportMarkdown(objectId);
        }}
      >
        <Icon name="download" size={14} color="var(--text-secondary)" />
        <span>Export as Markdown</span>
      </button>
    {/if}
    {#if !isLinkedSpace && onArchiveObject}
      <button
        type="button"
        class="obj-more-item"
        role="menuitem"
        onclick={() => {
          close();
          void onArchiveObject(objectId);
        }}
      >
        <Icon name="archive" size={14} color="var(--text-secondary)" />
        <span>Archive</span>
      </button>
    {/if}
    {#if onDeleteObject}
      <div class="obj-more-divider"></div>
      <button
        type="button"
        class="obj-more-item danger"
        class:armed={confirmDelete}
        role="menuitem"
        onclick={handleDeleteClick}
      >
        <Icon
          name="trash"
          size={14}
          color={confirmDelete ? "#fecaca" : "#f87171"}
        />
        <span>
          {#if isLinkedSpace}
            {confirmDelete ? "Click again to trash" : "Move to Recycle Bin"}
          {:else}
            {confirmDelete ? "Click again to delete" : "Delete"}
          {/if}
        </span>
      </button>
    {/if}
  </div>
{/if}

<style>
  .obj-more-btn {
    width: 22px;
    height: 22px;
    border-radius: 5px;
    flex-shrink: 0;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    color: var(--text-muted);
    opacity: 0;
    transition:
      opacity var(--dur-fast) var(--ease-out),
      background-color var(--dur-fast) var(--ease-out),
      color var(--dur-fast) var(--ease-out);
  }

  .obj-more-btn:hover,
  .obj-more-btn.open,
  .obj-more-btn:focus-visible {
    opacity: 1;
    background: rgba(var(--ink-rgb), 0.1);
    color: var(--text-primary);
  }

  .obj-more-menu {
    position: fixed;
    z-index: 90;
    width: 196px;
    background: var(--bg-elevated);
    border: 1px solid var(--border-strong);
    border-radius: 10px;
    padding: 5px;
    display: flex;
    flex-direction: column;
    gap: 2px;
    box-shadow: 0 14px 36px rgba(0, 0, 0, 0.6);
  }

  .obj-more-item {
    display: flex;
    align-items: center;
    gap: 9px;
    width: 100%;
    padding: 7px 9px;
    border-radius: 6px;
    font-size: 12.5px;
    color: var(--text-primary);
    text-align: left;
  }

  .obj-more-item:hover {
    background: rgba(var(--ink-rgb), 0.08);
  }

  .obj-more-divider {
    height: 1px;
    background: var(--border-subtle);
    margin: 3px 4px;
  }

  .obj-more-item.danger {
    color: #fca5a5;
  }

  .obj-more-item.danger:hover {
    background: rgba(239, 68, 68, 0.14);
  }

  .obj-more-item.danger.armed {
    background: rgba(220, 38, 38, 0.28);
    color: #fee2e2;
  }
</style>
