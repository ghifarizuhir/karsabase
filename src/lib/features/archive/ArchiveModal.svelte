<script lang="ts">
  import { fade, fly, slide } from "svelte/transition";
  import { cubicOut } from "svelte/easing";
  import Icon from "$lib/shared/Icon.svelte";
  import { iconNameForTypeKey } from "$lib/shared/iconNames";
  import { typeColorForKey } from "$lib/domain/catalog";
  import { type ObjectSummary, type ObjectType } from "$lib/domain/types";

  interface Props {
    items: ObjectSummary[];
    objectTypes: ObjectType[];
    onRestore: (objectId: string) => void | Promise<void>;
    onDeleteForever: (objectId: string) => void | Promise<void>;
    onClose: () => void;
  }

  let { items, objectTypes, onRestore, onDeleteForever, onClose }: Props = $props();

  let typeNameMap = $derived.by(() => {
    const map = new Map<string, string>();
    for (const t of objectTypes) map.set(t.id, t.name);
    return map;
  });
</script>

<!-- svelte-ignore a11y_click_events_have_key_events -->
<!-- svelte-ignore a11y_no_static_element_interactions -->
<div
  class="archive-backdrop"
  onclick={onClose}
  in:fade={{ duration: 140 }}
  out:fade={{ duration: 110 }}
>
  <div
    class="archive-modal"
    role="dialog"
    aria-modal="true"
    aria-label="Archived objects"
    tabindex="-1"
    onclick={(e) => e.stopPropagation()}
    in:fly={{ y: -10, duration: 170, easing: cubicOut }}
    out:fly={{ y: -6, opacity: 0, duration: 120, easing: cubicOut }}
  >
    <div class="modal-header">
      <div class="header-left">
        <span class="modal-title">Archive</span>
        <span class="modal-count">{items.length}</span>
      </div>
      <button type="button" class="close-btn" onclick={onClose}>×</button>
    </div>

    <div class="modal-body">
      {#if items.length === 0}
        <div class="empty-state">No archived objects in this space.</div>
      {:else}
        {#each items as obj (obj.id)}
          {@const objType = objectTypes.find((t) => t.id === obj.type_id)}
          <div
            class="archive-row"
            out:slide={{ duration: 160, easing: cubicOut }}
          >
            <div class="row-info">
              <span class="row-title">
                <Icon
                  name={iconNameForTypeKey(objType?.key)}
                  size={13}
                  color={typeColorForKey(objType?.key)}
                />
                <span>{obj.title || "Untitled"}</span>
              </span>
              <span class="row-type">{typeNameMap.get(obj.type_id) ?? "Object"}</span>
            </div>
            <div class="row-actions">
              <button
                type="button"
                class="restore-btn"
                onclick={() => onRestore(obj.id)}
              >
                Restore
              </button>
              <button
                type="button"
                class="delete-btn"
                onclick={() => onDeleteForever(obj.id)}
              >
                Delete
              </button>
            </div>
          </div>
        {/each}
      {/if}
    </div>
  </div>
</div>

<style>
  .archive-backdrop {
    position: fixed;
    inset: 0;
    z-index: 95;
    background: rgba(0, 0, 0, 0.55);
    backdrop-filter: blur(4px);
    display: flex;
    align-items: flex-start;
    justify-content: center;
    padding-top: 14vh;
  }

  .archive-modal {
    width: min(540px, calc(100vw - 32px));
    background: var(--bg-surface);
    border: 1px solid var(--border-strong);
    border-radius: 12px;
    box-shadow: 0 24px 64px rgba(0, 0, 0, 0.65);
    overflow: hidden;
    display: flex;
    flex-direction: column;
  }

  .modal-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 12px 16px;
    border-bottom: 1px solid var(--border-subtle);
  }

  .header-left {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .modal-title {
    font-size: 14px;
    font-weight: 600;
  }

  .modal-count {
    font-size: 11px;
    color: var(--text-muted);
    background: var(--bg-canvas);
    padding: 1px 7px;
    border-radius: 999px;
  }

  .close-btn {
    padding: 2px 8px;
    font-size: 18px;
    color: var(--text-secondary);
    border-radius: var(--radius-sm);
  }

  .close-btn:hover {
    background: var(--bg-surface-hover);
    color: var(--text-primary);
  }

  .modal-body {
    max-height: 360px;
    overflow-y: auto;
    padding: 8px;
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .empty-state {
    padding: 28px 12px;
    text-align: center;
    color: var(--text-muted);
    font-size: 13px;
  }

  .archive-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    padding: 8px 10px;
    border-radius: var(--radius-sm);
    background: var(--bg-canvas);
    border: 1px solid var(--border-subtle);
  }

  .row-info {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }

  .row-title {
    font-size: 13px;
    font-weight: 500;
    color: var(--text-primary);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .row-type {
    font-size: 11px;
    color: var(--text-muted);
  }

  .row-actions {
    display: flex;
    align-items: center;
    gap: 6px;
    flex-shrink: 0;
  }

  .restore-btn {
    padding: 4px 9px;
    border-radius: var(--radius-sm);
    font-size: 11px;
    font-weight: 500;
    color: var(--accent-green);
    border: 1px solid rgba(52, 211, 153, 0.35);
    background: rgba(52, 211, 153, 0.08);
  }

  .restore-btn:hover {
    background: rgba(52, 211, 153, 0.18);
  }

  .delete-btn {
    padding: 4px 9px;
    border-radius: var(--radius-sm);
    font-size: 11px;
    color: #fca5a5;
    border: 1px solid rgba(248, 113, 113, 0.3);
  }

  .delete-btn:hover {
    background: rgba(239, 68, 68, 0.18);
  }
</style>
