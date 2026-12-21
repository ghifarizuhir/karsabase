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

  function cardChips(item: ObjectWithProperties): string[] {
    const chips: string[] = [];
    for (const prop of visibleProperties.slice(0, 3)) {
      const raw = item.property_values.find((pv) => pv.property_id === prop.id)?.value_json;
      const val = parsePropertyValue(raw);
      if (typeof val === "string" && val) chips.push(val);
      else if (typeof val === "number") chips.push(String(val));
      else if (Array.isArray(val) && val.length > 0) {
        chips.push(...val.slice(0, 2).map(String));
      }
    }
    return chips.slice(0, 3);
  }
</script>

<div class="gallery-grid">
  {#each items as item (item.object.id)}
    {@const objType = typeMap.get(item.object.type_id)}
    {@const color = typeColorForKey(objType?.key)}
    {@const chips = cardChips(item)}
    <button
      type="button"
      class="gallery-card"
      onclick={() => onOpenObject(item.object.id)}
    >
      <div
        class="card-banner"
        style={`background: linear-gradient(135deg, ${color}28, rgba(var(--ink-rgb), 0.03))`}
      >
        <span class="banner-type" style={`color: ${color}`}>
          {objType?.name ?? "Object"}
        </span>
      </div>
      <div class="card-content">
        <div class="card-title">{item.object.title || "Untitled"}</div>
        {#if chips.length > 0}
          <div class="card-chips">
            {#each chips as chip}
              <span class="chip">{chip}</span>
            {/each}
          </div>
        {/if}
      </div>
    </button>
  {/each}

  <button type="button" class="gallery-new-card" onclick={onCreateNew}>
    <span>+ New Object</span>
  </button>
</div>

<style>
  .gallery-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(220px, 1fr));
    gap: 14px;
  }

  .gallery-card {
    display: flex;
    flex-direction: column;
    overflow: hidden;
    border-radius: var(--radius-md);
    background: var(--bg-surface);
    border: 1px solid var(--border-subtle);
    text-align: left;
    transition: border-color 120ms ease, transform 120ms ease;
  }

  .gallery-card:hover {
    border-color: var(--border-strong);
    background: var(--bg-surface-hover);
    transform: translateY(-1px);
  }

  .card-banner {
    height: 68px;
    padding: 10px 12px;
    display: flex;
    align-items: flex-end;
    border-bottom: 1px solid var(--border-subtle);
  }

  .banner-type {
    font-size: 11px;
    font-weight: 600;
    letter-spacing: 0.02em;
  }

  .card-content {
    padding: 12px;
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .card-title {
    font-size: 14px;
    font-weight: 600;
    color: var(--text-primary);
    line-height: 1.35;
    display: -webkit-box;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    -webkit-box-orient: vertical;
    overflow: hidden;
  }

  .card-chips {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
  }

  .chip {
    font-size: 11px;
    padding: 1px 6px;
    border-radius: 999px;
    background: rgba(var(--ink-rgb), 0.06);
    color: var(--text-secondary);
  }

  .gallery-new-card {
    min-height: 132px;
    border-radius: var(--radius-md);
    border: 1px dashed var(--border-subtle);
    color: var(--text-muted);
    font-size: 13px;
    display: flex;
    align-items: center;
    justify-content: center;
  }

  .gallery-new-card:hover {
    color: var(--text-primary);
    border-color: var(--border-strong);
    background: var(--bg-surface);
  }
</style>
