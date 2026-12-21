<script lang="ts">
  import { parsePropertyValue } from "$lib/domain/markdown";
  import { typeColorForKey } from "$lib/domain/catalog";
  import {
    type ObjectType,
    type ObjectWithProperties,
    type PropertyDef,
  } from "$lib/domain/types";

  interface Props {
    items: ObjectWithProperties[];
    visibleProperties: PropertyDef[];
    objectTypes: ObjectType[];
    onOpenObject: (objectId: string) => void;
    onCreateNew: () => void | Promise<void>;
  }

  let {
    items,
    visibleProperties,
    objectTypes,
    onOpenObject,
    onCreateNew,
  }: Props = $props();

  let typeMap = $derived.by(() => {
    const map = new Map<string, ObjectType>();
    for (const t of objectTypes) map.set(t.id, t);
    return map;
  });

  function rowPills(item: ObjectWithProperties): { label: string; value: string }[] {
    const out: { label: string; value: string }[] = [];
    for (const prop of visibleProperties.slice(0, 4)) {
      const raw = item.property_values.find((pv) => pv.property_id === prop.id)?.value_json;
      const val = parsePropertyValue(raw);
      if (typeof val === "string" && val) out.push({ label: prop.name, value: val });
      else if (typeof val === "number") out.push({ label: prop.name, value: String(val) });
      else if (typeof val === "boolean" && val) out.push({ label: prop.name, value: prop.name });
      else if (Array.isArray(val) && val.length > 0) {
        out.push({ label: prop.name, value: val.slice(0, 2).join(", ") });
      }
    }
    return out;
  }
</script>

<div class="list-view">
  {#each items as item (item.object.id)}
    {@const objType = typeMap.get(item.object.type_id)}
    {@const pills = rowPills(item)}
    <button
      type="button"
      class="list-row"
      onclick={() => onOpenObject(item.object.id)}
    >
      <span
        class="row-marker"
        style={`border-color: ${typeColorForKey(objType?.key)}`}
      ></span>
      <span class="row-title">{item.object.title || "Untitled"}</span>
      {#if pills.length > 0}
        <span class="row-pills">
          {#each pills as p}
            <span class="pill" title={p.label}>{p.value}</span>
          {/each}
        </span>
      {/if}
    </button>
  {/each}

  <button type="button" class="new-list-row" onclick={onCreateNew}>
    + New Object
  </button>
</div>

<style>
  .list-view {
    display: flex;
    flex-direction: column;
  }

  .list-row {
    display: flex;
    align-items: center;
    gap: 10px;
    width: 100%;
    padding: 9px 10px;
    border-bottom: 1px solid var(--border-subtle);
    text-align: left;
    color: var(--text-primary);
  }

  .list-row:hover {
    background: rgba(var(--ink-rgb), 0.03);
  }

  .row-marker {
    width: 12px;
    height: 12px;
    border-radius: 3px;
    border: 1.5px solid var(--text-muted);
    flex-shrink: 0;
  }

  .row-title {
    flex: 1;
    font-size: 14px;
    font-weight: 500;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .row-pills {
    display: flex;
    align-items: center;
    gap: 6px;
    flex-shrink: 0;
  }

  .pill {
    font-size: 11px;
    padding: 1px 6px;
    border-radius: var(--radius-sm);
    color: var(--text-muted);
  }

  .new-list-row {
    align-self: flex-start;
    margin-top: 8px;
    padding: 5px 10px;
    border-radius: var(--radius-sm);
    color: var(--text-muted);
    font-size: 13px;
  }

  .new-list-row:hover {
    color: var(--text-primary);
    background: var(--bg-surface-hover);
  }
</style>
