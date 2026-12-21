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
    visibleProperties: PropertyDef[];
    objectTypes: ObjectType[];
    showTypeColumn: boolean;
    onOpenObject: (objectId: string) => void;
    onUpdateProperty: (objectId: string, propertyId: string, valueJson: string) => void | Promise<void>;
    onCreateNew: () => void | Promise<void>;
  }

  let {
    items,
    visibleProperties,
    objectTypes,
    showTypeColumn,
    onOpenObject,
    onUpdateProperty,
    onCreateNew,
  }: Props = $props();

  let typeMap = $derived.by(() => {
    const map = new Map<string, ObjectType>();
    for (const t of objectTypes) map.set(t.id, t);
    return map;
  });

  type NumAggMode = "sum" | "avg" | "min" | "max" | "count" | "none";
  const AGG_CYCLE: NumAggMode[] = ["sum", "avg", "min", "max", "count", "none"];
  let numAggByPropId = $state<Record<string, NumAggMode>>({});

  function getNumAggMode(propId: string): NumAggMode {
    return numAggByPropId[propId] ?? "sum";
  }

  function cycleNumAgg(propId: string) {
    const cur = getNumAggMode(propId);
    const next = AGG_CYCLE[(AGG_CYCLE.indexOf(cur) + 1) % AGG_CYCLE.length];
    numAggByPropId = { ...numAggByPropId, [propId]: next };
  }

  function formatAggNumber(n: number): string {
    return Number.isInteger(n)
      ? n.toLocaleString()
      : n.toLocaleString(undefined, { maximumFractionDigits: 2 });
  }

  function computeNumberAgg(propId: string, mode: NumAggMode): string {
    if (mode === "none") return "Calc";
    const nums: number[] = [];
    for (const item of items) {
      const val = parsePropertyValue(getPropRaw(item, propId));
      if (typeof val === "number" && Number.isFinite(val)) {
        nums.push(val);
      }
    }
    if (mode === "count") return `COUNT ${nums.length}`;
    if (nums.length === 0) return `${mode.toUpperCase()} —`;
    if (mode === "sum") {
      return `SUM ${formatAggNumber(nums.reduce((a, b) => a + b, 0))}`;
    }
    if (mode === "avg") {
      return `AVG ${formatAggNumber(nums.reduce((a, b) => a + b, 0) / nums.length)}`;
    }
    if (mode === "min") {
      return `MIN ${formatAggNumber(Math.min(...nums))}`;
    }
    return `MAX ${formatAggNumber(Math.max(...nums))}`;
  }

  function computeFilledSummary(prop: PropertyDef): string {
    if (prop.data_type === "checkbox") {
      const checked = items.filter(
        (item) => parsePropertyValue(getPropRaw(item, prop.id)) === true
      ).length;
      return `${checked}/${items.length} checked`;
    }
    const filled = items.filter((item) => {
      const val = parsePropertyValue(getPropRaw(item, prop.id));
      if (val === null || val === undefined) return false;
      if (typeof val === "string") return val.trim().length > 0;
      if (Array.isArray(val)) return val.length > 0;
      return true;
    }).length;
    return `${filled} filled`;
  }

  function getPropRaw(item: ObjectWithProperties, propId: string): string | undefined {
    return item.property_values.find((pv) => pv.property_id === propId)?.value_json;
  }
</script>

<div class="table-wrap">
  <table class="data-table">
    <thead>
      <tr>
        <th class="col-name">Name</th>
        {#if showTypeColumn}
          <th class="col-type">Type</th>
        {/if}
        {#each visibleProperties as prop (prop.id)}
          <th class="col-prop">{prop.name}</th>
        {/each}
      </tr>
    </thead>
    <tbody>
      {#each items as item (item.object.id)}
        {@const objType = typeMap.get(item.object.type_id)}
        <tr class="data-row">
          <td class="cell-name">
            <button
              type="button"
              class="row-title-btn"
              onclick={() => onOpenObject(item.object.id)}
            >
              <span
                class="row-icon-dot"
                style={`background: ${typeColorForKey(objType?.key)}`}
              ></span>
              <span class="row-title">{item.object.title || "Untitled"}</span>
            </button>
          </td>

          {#if showTypeColumn}
            <td class="cell-type">
              <span class="type-chip" style={`color: ${typeColorForKey(objType?.key)}`}>
                {objType?.name ?? "Object"}
              </span>
            </td>
          {/if}

          {#each visibleProperties as prop (prop.id)}
            {@const parsed = parsePropertyValue(getPropRaw(item, prop.id))}
            <td class="cell-prop">
              {#if prop.data_type === "checkbox"}
                <input
                  type="checkbox"
                  class="cell-checkbox"
                  checked={parsed === true}
                  onchange={(e) =>
                    onUpdateProperty(
                      item.object.id,
                      prop.id,
                      JSON.stringify((e.currentTarget as HTMLInputElement).checked)
                    )}
                />
              {:else if prop.data_type === "select"}
                {@const opts = parseJsonStringArray(prop.options_json)}
                <select
                  class="cell-select"
                  value={typeof parsed === "string" ? parsed : ""}
                  onchange={(e) => {
                    const v = (e.currentTarget as HTMLSelectElement).value;
                    onUpdateProperty(item.object.id, prop.id, v ? JSON.stringify(v) : "null");
                  }}
                >
                  <option value="">—</option>
                  {#each opts as opt}
                    <option value={opt}>{opt}</option>
                  {/each}
                  {#if typeof parsed === "string" && parsed && !opts.includes(parsed)}
                    <option value={parsed}>{parsed}</option>
                  {/if}
                </select>
              {:else if prop.data_type === "multi_select"}
                {@const tags = Array.isArray(parsed) ? parsed.filter((x): x is string => typeof x === "string") : []}
                <div class="tags-cell">
                  {#each tags as tag}
                    <span class="tag-chip">{tag}</span>
                  {/each}
                </div>
              {:else if prop.data_type === "date"}
                <input
                  type="date"
                  class="cell-input"
                  value={typeof parsed === "string" ? parsed : ""}
                  onchange={(e) => {
                    const v = (e.currentTarget as HTMLInputElement).value;
                    onUpdateProperty(item.object.id, prop.id, v ? JSON.stringify(v) : "null");
                  }}
                />
              {:else if prop.data_type === "number"}
                <input
                  type="number"
                  class="cell-input"
                  placeholder="—"
                  value={parsed === null || parsed === undefined ? "" : String(parsed)}
                  onblur={(e) => {
                    const raw = (e.currentTarget as HTMLInputElement).value.trim();
                    onUpdateProperty(
                      item.object.id,
                      prop.id,
                      raw === "" ? "null" : JSON.stringify(Number(raw))
                    );
                  }}
                />
              {:else if prop.data_type === "url"}
                <input
                  type="url"
                  class="cell-input"
                  placeholder="https://..."
                  value={typeof parsed === "string" ? parsed : ""}
                  onblur={(e) =>
                    onUpdateProperty(
                      item.object.id,
                      prop.id,
                      JSON.stringify((e.currentTarget as HTMLInputElement).value.trim())
                    )}
                />
              {:else if prop.data_type === "relation"}
                {@const ids = Array.isArray(parsed) ? parsed.length : parsed ? 1 : 0}
                <span class="muted-cell">{ids > 0 ? `${ids} linked` : "—"}</span>
              {:else}
                <input
                  type="text"
                  class="cell-input"
                  placeholder="—"
                  value={typeof parsed === "string" ? parsed : ""}
                  onblur={(e) =>
                    onUpdateProperty(
                      item.object.id,
                      prop.id,
                      JSON.stringify((e.currentTarget as HTMLInputElement).value.trim())
                    )}
                />
              {/if}
            </td>
          {/each}
        </tr>
      {/each}

      <tr class="new-row">
        <td colspan={visibleProperties.length + (showTypeColumn ? 2 : 1)}>
          <button type="button" class="new-row-btn" onclick={onCreateNew}>
            + New Object
          </button>
        </td>
      </tr>
    </tbody>
    {#if items.length > 0}
      <tfoot>
        <tr class="summary-row">
          <td class="summary-cell summary-count">COUNT {items.length}</td>
          {#if showTypeColumn}
            <td class="summary-cell"></td>
          {/if}
          {#each visibleProperties as prop (prop.id)}
            <td class="summary-cell">
              {#if prop.data_type === "number"}
                {@const mode = getNumAggMode(prop.id)}
                <button
                  type="button"
                  class="agg-btn"
                  title="Click to cycle aggregation (SUM / AVG / MIN / MAX / COUNT / NONE)"
                  onclick={() => cycleNumAgg(prop.id)}
                >
                  {computeNumberAgg(prop.id, mode)}
                </button>
              {:else}
                <span class="summary-muted">{computeFilledSummary(prop)}</span>
              {/if}
            </td>
          {/each}
        </tr>
      </tfoot>
    {/if}
  </table>
</div>

<style>
  .table-wrap {
    width: 100%;
    overflow-x: auto;
    overscroll-behavior: none;
  }

  .data-table {
    width: 100%;
    border-collapse: collapse;
    font-size: 13px;
  }

  th {
    text-align: left;
    font-size: 12px;
    font-weight: 500;
    color: var(--text-muted);
    padding: 8px 10px;
    border-bottom: 1px solid var(--border-subtle);
    white-space: nowrap;
  }

  .col-name {
    min-width: 240px;
  }

  .col-type {
    width: 110px;
  }

  .col-prop {
    min-width: 140px;
  }

  .data-row td {
    padding: 7px 10px;
    border-bottom: 1px solid var(--border-subtle);
    vertical-align: middle;
  }

  .data-row:hover {
    background: rgba(var(--ink-rgb), 0.025);
  }

  .row-title-btn {
    display: flex;
    align-items: center;
    gap: 8px;
    width: 100%;
    padding: 2px 0;
    text-align: left;
    color: var(--text-primary);
    font-weight: 500;
  }

  .row-title-btn:hover .row-title {
    color: var(--accent-blue);
  }

  .row-icon-dot {
    width: 8px;
    height: 8px;
    border-radius: 3px;
    flex-shrink: 0;
  }

  .row-title {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .type-chip {
    font-size: 11px;
    font-weight: 500;
    padding: 2px 7px;
    border-radius: 999px;
    background: rgba(var(--ink-rgb), 0.05);
  }

  .cell-select,
  .cell-input {
    width: 100%;
    padding: 4px 6px;
    border-radius: 5px;
    border: 1px solid transparent;
    background: transparent;
    color: var(--text-primary);
    font: inherit;
    font-size: 12px;
    outline: none;
  }

  .cell-select:hover,
  .cell-input:hover,
  .cell-select:focus,
  .cell-input:focus {
    background: var(--bg-surface);
    border-color: var(--border-subtle);
  }

  .cell-select option {
    background: var(--bg-surface);
    color: var(--text-primary);
  }

  .cell-checkbox {
    accent-color: var(--accent-violet);
    width: 15px;
    height: 15px;
    cursor: pointer;
  }

  .tags-cell {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
  }

  .tag-chip {
    font-size: 11px;
    padding: 1px 6px;
    border-radius: 999px;
    background: rgba(167, 139, 250, 0.14);
    color: var(--accent-violet);
  }

  .muted-cell {
    font-size: 12px;
    color: var(--text-muted);
  }

  .summary-row td {
    padding: 8px 10px;
    border-top: 1px solid var(--border-subtle);
    background: rgba(var(--ink-rgb), 0.02);
    font-size: 11.5px;
    color: var(--text-muted);
    white-space: nowrap;
  }

  .summary-count {
    font-weight: 600;
    letter-spacing: 0.02em;
  }

  .agg-btn {
    font-size: 11.5px;
    font-weight: 600;
    color: var(--text-secondary);
    padding: 2px 6px;
    border-radius: 5px;
    background: transparent;
    border: 1px solid transparent;
  }

  .agg-btn:hover {
    color: var(--text-primary);
    background: var(--bg-surface);
    border-color: var(--border-subtle);
  }

  .summary-muted {
    font-size: 11px;
    color: var(--text-muted);
  }

  .new-row td {
    padding: 6px 10px;
  }

  .new-row-btn {
    padding: 4px 6px;
    border-radius: var(--radius-sm);
    color: var(--text-muted);
    font-size: 13px;
  }

  .new-row-btn:hover {
    color: var(--text-primary);
    background: var(--bg-surface-hover);
  }
</style>
