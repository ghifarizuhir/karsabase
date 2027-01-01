<script lang="ts">
  import { parseJsonStringArray } from "$lib/domain/viewFilters";
  import { parsePropertyValue } from "$lib/domain/markdown";
  import { typeColorForKey } from "$lib/domain/catalog";
  import {
    type ObjectType,
    type ObjectWithProperties,
    type PropertyDef,
  } from "$lib/domain/types";

  interface Props {
    items: ObjectWithProperties[];
    groupProperty: PropertyDef | null;
    cardProperties: PropertyDef[];
    objectTypes: ObjectType[];
    onOpenObject: (objectId: string) => void;
    onUpdateProperty: (objectId: string, propertyId: string, valueJson: string) => void | Promise<void>;
    onCreateInGroup: (groupPropId: string, groupValue: string | null) => void | Promise<void>;
    activeRunTargetId?: string | null;
    isAgentBusy?: boolean;
    onRunTask?: (objectId: string) => void | Promise<void>;
  }

  let {
    items,
    groupProperty,
    cardProperties,
    objectTypes,
    onOpenObject,
    onUpdateProperty,
    onCreateInGroup,
    activeRunTargetId = null,
    isAgentBusy = false,
    onRunTask,
  }: Props = $props();

  let draggedObjectId = $state<string | null>(null);
  let dragOverColumn = $state<string | null>(null);
  let pointerDrag = $state<{
    objectId: string;
    sourceColKey: string;
    startX: number;
    startY: number;
    dx: number;
    dy: number;
    active: boolean;
  } | null>(null);
  let suppressClickId: string | null = null;
  let colRefs: Record<string, HTMLElement | null> = {};

  let typeMap = $derived.by(() => {
    const map = new Map<string, ObjectType>();
    for (const t of objectTypes) map.set(t.id, t);
    return map;
  });

  let columns = $derived.by(() => {
    if (!groupProperty) return [] as { key: string; label: string; value: string | null }[];
    const opts = parseJsonStringArray(groupProperty.options_json);
    const cols: { key: string; label: string; value: string | null }[] = [
      { key: "__none__", label: "No Value", value: null },
    ];
    for (const opt of opts) {
      cols.push({ key: opt, label: opt, value: opt });
    }
    return cols;
  });

  function getGroupKey(item: ObjectWithProperties): string {
    if (!groupProperty) return "__none__";
    const raw = item.property_values.find((pv) => pv.property_id === groupProperty.id)?.value_json;
    const val = parsePropertyValue(raw);
    if (typeof val === "string" && val.trim()) {
      const exists = columns.some((c) => c.key === val);
      return exists ? val : "__none__";
    }
    return "__none__";
  }

  function itemsForColumn(colKey: string): ObjectWithProperties[] {
    return items.filter((item) => getGroupKey(item) === colKey);
  }

  function cardBadges(item: ObjectWithProperties): string[] {
    const out: string[] = [];
    for (const prop of cardProperties.slice(0, 3)) {
      if (groupProperty && prop.id === groupProperty.id) continue;
      const raw = item.property_values.find((pv) => pv.property_id === prop.id)?.value_json;
      const val = parsePropertyValue(raw);
      if (typeof val === "string" && val) out.push(val);
      else if (typeof val === "number") out.push(String(val));
      else if (Array.isArray(val) && val.length > 0) {
        out.push(val.slice(0, 2).join(", "));
      }
    }
    return out;
  }

  function handleCardPointerDown(
    objectId: string,
    sourceColKey: string,
    e: PointerEvent
  ) {
    if (e.button !== 0) return;
    pointerDrag = {
      objectId,
      sourceColKey,
      startX: e.clientX,
      startY: e.clientY,
      dx: 0,
      dy: 0,
      active: false,
    };
  }

  function handleWindowPointerMove(e: PointerEvent) {
    if (!pointerDrag) return;
    const dx = e.clientX - pointerDrag.startX;
    const dy = e.clientY - pointerDrag.startY;
    if (!pointerDrag.active) {
      if (Math.hypot(dx, dy) < 5) return;
      pointerDrag = { ...pointerDrag, active: true, dx, dy };
      draggedObjectId = pointerDrag.objectId;
    } else {
      pointerDrag.dx = dx;
      pointerDrag.dy = dy;
    }

    let matchedCol: string | null = null;
    for (const col of columns) {
      const el = colRefs[col.key];
      if (!el) continue;
      const rect = el.getBoundingClientRect();
      if (
        e.clientX >= rect.left &&
        e.clientX <= rect.right &&
        e.clientY >= rect.top &&
        e.clientY <= rect.bottom
      ) {
        matchedCol = col.key;
        break;
      }
    }
    dragOverColumn = matchedCol;
  }

  async function handleWindowPointerUp() {
    if (!pointerDrag) return;
    const drag = pointerDrag;
    const targetColKey = dragOverColumn;
    pointerDrag = null;
    draggedObjectId = null;
    dragOverColumn = null;

    if (!drag.active) return;
    suppressClickId = drag.objectId;

    if (!groupProperty || !targetColKey || targetColKey === drag.sourceColKey) {
      return;
    }
    const targetCol = columns.find((c) => c.key === targetColKey);
    if (!targetCol) return;
    await onUpdateProperty(
      drag.objectId,
      groupProperty.id,
      targetCol.value === null ? "null" : JSON.stringify(targetCol.value)
    );
  }
</script>

<svelte:window
  onpointermove={handleWindowPointerMove}
  onpointerup={handleWindowPointerUp}
  onpointercancel={handleWindowPointerUp}
/>

{#if !groupProperty}
  <div class="kanban-empty">
    Add a <code>select</code> property (like <strong>Status</strong>) to group objects into Kanban columns.
  </div>
{:else}
  <div class="kanban-board" class:is-dragging={pointerDrag?.active}>
    {#each columns as col (col.key)}
      {@const colItems = itemsForColumn(col.key)}
      <div
        bind:this={colRefs[col.key]}
        class="kanban-col"
        class:drag-over={pointerDrag?.active && dragOverColumn === col.key && dragOverColumn !== pointerDrag.sourceColKey}
        role="region"
        aria-label={col.label}
      >
        <div class="col-header">
          <span class="col-title">{col.label}</span>
          <span class="col-count">{colItems.length}</span>
        </div>

        <div class="col-cards">
          {#each colItems as item (item.object.id)}
            {@const objType = typeMap.get(item.object.type_id)}
            {@const badges = cardBadges(item)}
            <button
              type="button"
              class="kanban-card"
              class:dragging={pointerDrag?.active && draggedObjectId === item.object.id}
              style={pointerDrag?.active && draggedObjectId === item.object.id
                ? `transform: translate3d(${pointerDrag.dx}px, ${pointerDrag.dy}px, 0) scale(1.02) rotate(1deg);`
                : undefined}
              onpointerdown={(e) => handleCardPointerDown(item.object.id, col.key, e)}
              onclick={() => {
                if (suppressClickId === item.object.id) {
                  suppressClickId = null;
                  return;
                }
                onOpenObject(item.object.id);
              }}
            >
              <div class="card-top">
                <span
                  class="card-dot"
                  style={`background: ${typeColorForKey(objType?.key)}`}
                ></span>
                <span class="card-title">{item.object.title || "Untitled"}</span>
              </div>
              {#if badges.length > 0}
                <div class="card-badges">
                  {#each badges as b}
                    <span class="card-badge">{b}</span>
                  {/each}
                </div>
              {/if}
              {#if objType?.key === "task" && (item.object.id === activeRunTargetId || (onRunTask && col.key === "Ready"))}
                <div class="card-agent-row">
                  {#if item.object.id === activeRunTargetId}
                    <span class="card-running-pill">● Running…</span>
                  {:else if onRunTask}
                    <!-- svelte-ignore a11y_click_events_have_key_events -->
                    <!-- svelte-ignore a11y_no_static_element_interactions -->
                    <span
                      role="button"
                      tabindex="0"
                      class="card-run-btn"
                      class:disabled={isAgentBusy}
                      title="Run this task with your coding agent"
                      onpointerdown={(e) => e.stopPropagation()}
                      onclick={(e) => {
                        e.stopPropagation();
                        if (!isAgentBusy) void onRunTask(item.object.id);
                      }}
                      onkeydown={(e) => {
                        if (e.key === "Enter" && !isAgentBusy) {
                          e.stopPropagation();
                          void onRunTask(item.object.id);
                        }
                      }}
                    >
                      ▶ Run
                    </span>
                  {/if}
                </div>
              {/if}
            </button>
          {/each}
        </div>

        <button
          type="button"
          class="col-add-btn"
          onclick={() => onCreateInGroup(groupProperty.id, col.value)}
        >
          + New
        </button>
      </div>
    {/each}
  </div>
{/if}

<style>
  .kanban-empty {
    padding: 32px 16px;
    text-align: center;
    color: var(--text-muted);
    font-size: 13px;
    border: 1px dashed var(--border-subtle);
    border-radius: var(--radius-md);
  }

  .card-agent-row {
    margin-top: 6px;
    display: flex;
    justify-content: flex-end;
  }

  .card-run-btn,
  .card-running-pill {
    font-size: 10.5px;
    font-weight: 600;
    padding: 2px 8px;
    border-radius: 99px;
  }

  .card-run-btn {
    background: rgba(59, 130, 246, 0.16);
    border: 1px solid rgba(96, 165, 250, 0.4);
    color: #93c5fd;
    cursor: pointer;
  }

  .card-run-btn:hover:not(.disabled) {
    background: rgba(59, 130, 246, 0.28);
  }

  .card-run-btn.disabled {
    opacity: 0.4;
    cursor: not-allowed;
  }

  .card-running-pill {
    background: rgba(74, 222, 128, 0.14);
    border: 1px solid rgba(74, 222, 128, 0.35);
    color: #86efac;
  }

  .kanban-empty code {
    font-family: var(--font-mono);
    background: var(--bg-surface);
    padding: 1px 5px;
    border-radius: 4px;
    color: var(--text-secondary);
  }

  .kanban-board {
    display: flex;
    align-items: flex-start;
    gap: 12px;
    overflow-x: auto;
    overscroll-behavior: none;
    padding-bottom: 16px;
  }

  .kanban-board.is-dragging {
    cursor: grabbing;
    user-select: none;
  }

  .kanban-col {
    width: 264px;
    flex-shrink: 0;
    background: var(--bg-sidebar);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-md);
    padding: 10px;
    display: flex;
    flex-direction: column;
    gap: 8px;
    min-height: 160px;
    transition:
      border-color var(--dur-fast) var(--ease-out),
      background-color var(--dur-fast) var(--ease-out),
      box-shadow var(--dur-fast) var(--ease-out);
  }

  .kanban-col.drag-over {
    border-color: rgba(59, 130, 246, 0.7);
    background: rgba(59, 130, 246, 0.08);
    box-shadow: inset 0 0 0 1px rgba(59, 130, 246, 0.25);
  }

  .col-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 2px 4px;
  }

  .col-title {
    font-size: 12px;
    font-weight: 600;
    color: var(--text-primary);
  }

  .col-count {
    font-size: 11px;
    color: var(--text-muted);
    background: var(--bg-surface);
    padding: 1px 7px;
    border-radius: 999px;
  }

  .col-cards {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .kanban-card {
    position: relative;
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 6px;
    width: 100%;
    padding: 10px 12px;
    border-radius: var(--radius-sm);
    background: var(--bg-surface);
    border: 1px solid var(--border-subtle);
    text-align: left;
    cursor: grab;
    transition:
      background-color var(--dur-fast) var(--ease-out),
      border-color var(--dur-fast) var(--ease-out),
      box-shadow var(--dur-fast) var(--ease-out),
      transform var(--dur-fast) var(--ease-out);
  }

  .kanban-card:hover {
    background: var(--bg-surface-hover);
    border-color: var(--border-strong);
  }

  .kanban-card.dragging {
    z-index: 60;
    pointer-events: none;
    cursor: grabbing;
    transition: box-shadow var(--dur-fast) var(--ease-out);
    background: #28282b;
    border-color: rgba(var(--ink-rgb), 0.16);
    box-shadow:
      0 18px 36px rgba(0, 0, 0, 0.55),
      0 0 0 1px rgba(59, 130, 246, 0.35);
    opacity: 0.98;
  }

  .card-top {
    display: flex;
    align-items: center;
    gap: 7px;
    width: 100%;
  }

  .card-dot {
    width: 7px;
    height: 7px;
    border-radius: 3px;
    flex-shrink: 0;
  }

  .card-title {
    font-size: 13px;
    font-weight: 500;
    color: var(--text-primary);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .card-badges {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
  }

  .card-badge {
    font-size: 11px;
    padding: 1px 6px;
    border-radius: 4px;
    background: rgba(var(--ink-rgb), 0.06);
    color: var(--text-secondary);
  }

  .col-add-btn {
    padding: 5px 8px;
    border-radius: var(--radius-sm);
    color: var(--text-muted);
    font-size: 12px;
    text-align: left;
  }

  .col-add-btn:hover {
    color: var(--text-primary);
    background: var(--bg-surface-hover);
  }
</style>
