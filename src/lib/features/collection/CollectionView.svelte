<script lang="ts">
  import Icon from "$lib/shared/Icon.svelte";
  import { iconNameForTypeKey } from "$lib/shared/iconNames";
  import TableView from "$lib/features/collection/views/TableView.svelte";
  import KanbanView from "$lib/features/collection/views/KanbanView.svelte";
  import ListView from "$lib/features/collection/views/ListView.svelte";
  import GalleryView from "$lib/features/collection/views/GalleryView.svelte";
  import {
    SORT_TITLE_KEY,
    SORT_UPDATED_AT_KEY,
    typeColorForKey,
  } from "$lib/domain/catalog";
  import {
    compareBySortRule,
    matchesViewFilter,
    parseJsonStringArray,
    parseViewFilters,
    parseViewSorts,
  } from "$lib/domain/viewFilters";
  import { parsePropertyValue } from "$lib/domain/markdown";
  import {
    type CreateViewInput,
    type ObjectType,
    type ObjectWithProperties,
    type PropertyDef,
    type ViewDef,
    type ViewFilterOp,
    type ViewFilterRule,
    type ViewSortRule,
    type ViewType,
  } from "$lib/domain/types";

  interface Props {
    spaceId: string;
    activeType: ObjectType | null;
    objectTypes: ObjectType[];
    propertyDefs: PropertyDef[];
    items: ObjectWithProperties[];
    savedViews: ViewDef[];
    onOpenObject: (objectId: string) => void;
    onSelectType?: (typeId: string | null) => void | Promise<void>;
    onUpdateProperty: (objectId: string, propertyId: string, valueJson: string) => void | Promise<void>;
    onCreateObject: (typeId: string, initialProp?: { propertyId: string; valueJson: string }) => void | Promise<void>;
    onSaveView: (input: CreateViewInput) => Promise<ViewDef | null>;
    onDeleteView: (viewId: string) => Promise<void>;
    activeRunTargetId?: string | null;
    isAgentBusy?: boolean;
    onRunTask?: (objectId: string) => void | Promise<void>;
  }

  let {
    spaceId,
    activeType,
    objectTypes,
    propertyDefs,
    items,
    savedViews,
    onOpenObject,
    onSelectType,
    onUpdateProperty,
    onCreateObject,
    onSaveView,
    onDeleteView,
    activeRunTargetId = null,
    isAgentBusy = false,
    onRunTask,
  }: Props = $props();

  const BUILTIN_MODES: { id: ViewType; label: string }[] = [
    { id: "table", label: "Table" },
    { id: "kanban", label: "Kanban" },
    { id: "list", label: "List" },
    { id: "gallery", label: "Gallery" },
  ];

  let activeMode = $state<ViewType>("table");
  let activeSavedViewId = $state<string | null>(null);
  let filterQuery = $state("");
  let activeSort = $state<ViewSortRule>({
    propertyId: SORT_UPDATED_AT_KEY,
    direction: "desc",
  });
  let activeFilters = $state<ViewFilterRule[]>([]);
  let showFilterBar = $state(false);
  let groupByPropId = $state<string | null>(null);

  let showSaveViewForm = $state(false);
  let newViewName = $state("");
  let isSavingView = $state(false);
  let activeTagFilter = $state<string | null>(null);

  let tagsPropDef = $derived(
    propertyDefs.find((p) => p.key === "tags" && p.data_type === "multi_select") ?? null
  );

  let availableTags = $derived.by(() => {
    if (!tagsPropDef) return [] as { name: string; count: number }[];
    const counts = new Map<string, number>();
    for (const item of items) {
      const raw = item.property_values.find((pv) => pv.property_id === tagsPropDef.id)?.value_json;
      const parsed = raw ? parsePropertyValue(raw) : [];
      if (Array.isArray(parsed)) {
        for (const tag of parsed) {
          if (typeof tag === "string") {
            const clean = tag.trim();
            if (clean) counts.set(clean, (counts.get(clean) ?? 0) + 1);
          }
        }
      }
    }
    return Array.from(counts.entries())
      .map(([name, count]) => ({ name, count }))
      .sort((a, b) => b.count - a.count || a.name.localeCompare(b.name));
  });

  $effect(() => {
    if (activeTagFilter && !availableTags.some((t) => t.name === activeTagFilter)) {
      activeTagFilter = null;
    }
  });

  let selectProps = $derived(
    propertyDefs.filter((p) => p.data_type === "select")
  );

  function applySavedViewState(view: ViewDef) {
    activeSavedViewId = view.id;
    activeMode = toViewType(view.view_type);
    groupByPropId = view.group_by_property_id ?? selectProps[0]?.id ?? null;
    const savedSorts = parseViewSorts(view.sorts_json);
    activeSort = savedSorts[0] ?? {
      propertyId: SORT_UPDATED_AT_KEY,
      direction: "desc",
    };
    const savedFilters = parseViewFilters(view.filters_json);
    activeFilters = savedFilters;
    showFilterBar = savedFilters.length > 0;
  }

  // Reset active view selection cleanly when switching Type collection
  $effect(() => {
    const _tid = activeType?.id ?? "__all__";
    filterQuery = "";
    showSaveViewForm = false;
    newViewName = "";
    const firstSaved = savedViews[0];
    if (firstSaved) {
      applySavedViewState(firstSaved);
    } else {
      activeSavedViewId = null;
      activeMode = activeType?.key === "bookmark" ? "gallery" : "table";
      groupByPropId = selectProps[0]?.id ?? null;
      activeSort = { propertyId: SORT_UPDATED_AT_KEY, direction: "desc" };
      activeFilters = [];
      showFilterBar = false;
    }
  });

  function toViewType(raw: string): ViewType {
    if (raw === "kanban" || raw === "list" || raw === "gallery" || raw === "table") {
      return raw;
    }
    return "table";
  }

  let effectiveGroupProp = $derived.by(() => {
    if (groupByPropId) {
      const found = selectProps.find((p) => p.id === groupByPropId);
      if (found) return found;
    }
    return selectProps[0] ?? null;
  });

  let visibleProperties = $derived.by(() => {
    const currentSaved = savedViews.find((v) => v.id === activeSavedViewId);
    if (currentSaved) {
      const ids = parseJsonStringArray(currentSaved.visible_properties_json);
      if (ids.length > 0) {
        return propertyDefs.filter((p) => ids.includes(p.id));
      }
    }
    if (activeType) {
      const defaultIds = parseJsonStringArray(activeType.default_properties_json);
      if (defaultIds.length > 0) {
        return propertyDefs.filter((p) => defaultIds.includes(p.id));
      }
    }
    return propertyDefs.slice(0, 4);
  });

  let sortSelectValue = $derived(`${activeSort.propertyId}::${activeSort.direction}`);

  function handleSortChange(raw: string) {
    const [propertyId, dir] = raw.split("::");
    if (!propertyId) return;
    activeSort = {
      propertyId,
      direction: dir === "asc" ? "asc" : "desc",
    };
  }

  function addFilterRule() {
    const defaultProp = visibleProperties[0] ?? propertyDefs[0];
    if (!defaultProp) return;
    activeFilters = [
      ...activeFilters,
      {
        propertyId: defaultProp.id,
        op: defaultProp.data_type === "number" ? "gt" : "equals",
        value: "",
      },
    ];
    showFilterBar = true;
  }

  function updateFilterRule(idx: number, patch: Partial<ViewFilterRule>) {
    activeFilters = activeFilters.map((r, i) => (i === idx ? { ...r, ...patch } : r));
  }

  function removeFilterRule(idx: number) {
    activeFilters = activeFilters.filter((_, i) => i !== idx);
  }

  function filterOpsForType(dataType: string): { id: ViewFilterOp; label: string }[] {
    if (dataType === "number" || dataType === "date") {
      return [
        { id: "equals", label: "is" },
        { id: "not_equals", label: "is not" },
        { id: "gt", label: ">" },
        { id: "lt", label: "<" },
        { id: "is_empty", label: "empty" },
        { id: "is_not_empty", label: "not empty" },
      ];
    }
    if (dataType === "checkbox" || dataType === "select") {
      return [
        { id: "equals", label: "is" },
        { id: "not_equals", label: "is not" },
        { id: "is_empty", label: "empty" },
        { id: "is_not_empty", label: "not empty" },
      ];
    }
    return [
      { id: "contains", label: "contains" },
      { id: "equals", label: "is" },
      { id: "not_equals", label: "is not" },
      { id: "is_empty", label: "empty" },
      { id: "is_not_empty", label: "not empty" },
    ];
  }

  let processedItems = $derived.by(() => {
    const q = filterQuery.trim().toLowerCase();
    let list = q
      ? items.filter((item) => (item.object.title || "Untitled").toLowerCase().includes(q))
      : [...items];

    if (activeTagFilter && tagsPropDef) {
      const targetTag = activeTagFilter;
      const tagsPropId = tagsPropDef.id;
      list = list.filter((item) => {
        const raw = item.property_values.find((pv) => pv.property_id === tagsPropId)?.value_json;
        const parsed = raw ? parsePropertyValue(raw) : [];
        return Array.isArray(parsed) && parsed.some((t) => typeof t === "string" && t.trim() === targetTag);
      });
    }

    if (activeFilters.length > 0) {
      list = list.filter((item) =>
        activeFilters.every((rule) => matchesViewFilter(item, rule))
      );
    }

    list.sort((a, b) => compareBySortRule(a, b, activeSort));
    return list;
  });

  let headingLabel = $derived(activeType ? `${activeType.name}s` : "All Objects");
  let accentColor = $derived(typeColorForKey(activeType?.key));
  let createTypeId = $derived(activeType?.id ?? objectTypes[0]?.id ?? "");

  function selectSavedView(view: ViewDef) {
    applySavedViewState(view);
  }

  function selectBuiltinMode(mode: ViewType) {
    activeSavedViewId = null;
    activeMode = mode;
    if (mode === "kanban" && !groupByPropId) {
      groupByPropId = selectProps[0]?.id ?? null;
    }
  }

  function csvEscapeCell(raw: string): string {
    // Mitigate spreadsheet formula injection when opened in Excel/Sheets.
    const safe = /^[=+\-@\t\r]/.test(raw) ? `'${raw}` : raw;
    if (/[",\r\n]/.test(safe)) {
      return `"${safe.replace(/"/g, '""')}"`;
    }
    return safe;
  }

  function handleExportCsv() {
    const typeNameById = new Map(objectTypes.map((t) => [t.id, t.name]));
    const headers = [
      "Title",
      ...(activeType ? [] : ["Type"]),
      ...visibleProperties.map((p) => p.name),
    ];
    const rows = processedItems.map((item) => {
      const cells: string[] = [item.object.title || "Untitled"];
      if (!activeType) {
        cells.push(typeNameById.get(item.object.type_id) ?? "Object");
      }
      for (const prop of visibleProperties) {
        const pv = item.property_values.find((v) => v.property_id === prop.id);
        const val = parsePropertyValue(pv?.value_json);
        if (val === null || val === undefined) {
          cells.push("");
        } else if (Array.isArray(val)) {
          cells.push(val.join(", "));
        } else {
          cells.push(String(val));
        }
      }
      return cells.map(csvEscapeCell).join(",");
    });
    const csv = [headers.map(csvEscapeCell).join(","), ...rows].join("\r\n");
    const blob = new Blob([csv], { type: "text/csv;charset=utf-8" });
    const url = URL.createObjectURL(blob);
    const a = document.createElement("a");
    const slug = (activeType?.key || "objects").replace(/[^a-z0-9_-]/gi, "-").toLowerCase();
    a.href = url;
    a.download = `karsabase-${slug}.csv`;
    a.click();
    URL.revokeObjectURL(url);
  }

  async function submitSaveView(e: SubmitEvent) {
    e.preventDefault();
    const trimmed = newViewName.trim();
    if (!trimmed || !spaceId || isSavingView) return;
    isSavingView = true;
    try {
      const created = await onSaveView({
        space_id: spaceId,
        source_type_id: activeType?.id ?? null,
        name: trimmed,
        view_type: activeMode,
        filters_json: JSON.stringify(activeFilters),
        sorts_json: JSON.stringify([activeSort]),
        group_by_property_id: activeMode === "kanban" ? effectiveGroupProp?.id ?? null : null,
        visible_properties_json: JSON.stringify(visibleProperties.map((p) => p.id)),
      });
      if (created) {
        activeSavedViewId = created.id;
      }
      newViewName = "";
      showSaveViewForm = false;
    } finally {
      isSavingView = false;
    }
  }
</script>

<section class="collection-page">
  <div class="collection-header">
    <div class="title-row">
      <span
        class="type-square"
        style={`background: ${accentColor}22; color: ${accentColor}`}
      >
        <Icon
          name={iconNameForTypeKey(activeType?.key)}
          size={18}
          color={accentColor}
        />
      </span>
      <h1 class="collection-title">{headingLabel}</h1>
      <span class="collection-count">{processedItems.length}</span>
    </div>
    {#if onSelectType}
      <div class="type-chips-bar" role="tablist" aria-label="Filter by type">
        <button
          type="button"
          class="type-chip"
          class:active={activeType === null}
          role="tab"
          aria-selected={activeType === null}
          onclick={() => onSelectType(null)}
        >
          <Icon name="layers" size={13} color={activeType === null ? "var(--text-primary)" : "#9b9b9b"} />
          <span>All</span>
        </button>

        {#each objectTypes as typeItem (typeItem.id)}
          <button
            type="button"
            class="type-chip"
            class:active={activeType?.id === typeItem.id}
            role="tab"
            aria-selected={activeType?.id === typeItem.id}
            onclick={() => onSelectType(typeItem.id)}
          >
            <Icon
              name={iconNameForTypeKey(typeItem.key)}
              size={13}
              color={typeColorForKey(typeItem.key)}
            />
            <span>{typeItem.name}s</span>
          </button>
        {/each}
      </div>
    {/if}

    {#if availableTags.length > 0}
      <div class="tag-chips-bar" role="group" aria-label="Filter by tag">
        <span class="tag-bar-label">
          <Icon name="hash" size={12} color="var(--text-muted)" />
          <span>Tags</span>
        </span>
        {#each availableTags as tag (tag.name)}
          <button
            type="button"
            class="tag-chip"
            class:active={activeTagFilter === tag.name}
            onclick={() =>
              (activeTagFilter = activeTagFilter === tag.name ? null : tag.name)}
          >
            <span>#{tag.name}</span>
            <span class="tag-chip-count">{tag.count}</span>
          </button>
        {/each}
        {#if activeTagFilter}
          <button
            type="button"
            class="tag-clear-btn"
            onclick={() => (activeTagFilter = null)}
          >
            Clear
          </button>
        {/if}
      </div>
    {/if}
  </div>

  <div class="controls-bar">
    <div class="tabs-group">
      {#if savedViews.length > 0}
        {#each savedViews as view (view.id)}
          <span class="saved-tab-wrap">
            <button
              type="button"
              class="view-tab"
              class:active={activeSavedViewId === view.id}
              onclick={() => selectSavedView(view)}
            >
              {view.name}
            </button>
            {#if activeSavedViewId === view.id}
              <button
                type="button"
                class="tab-delete-btn"
                title="Delete saved view"
                onclick={() => onDeleteView(view.id)}
              >
                ×
              </button>
            {/if}
          </span>
        {/each}
        <span class="tab-divider"></span>
      {/if}

      {#each BUILTIN_MODES as mode (mode.id)}
        <button
          type="button"
          class="view-tab"
          class:active={activeSavedViewId === null && activeMode === mode.id}
          onclick={() => selectBuiltinMode(mode.id)}
        >
          {mode.label}
        </button>
      {/each}

      <button
        type="button"
        class="save-view-trigger"
        onclick={() => (showSaveViewForm = !showSaveViewForm)}
      >
        {showSaveViewForm ? "Cancel" : "+ View"}
      </button>
    </div>

    <div class="toolbar-right">
      <input
        class="filter-input"
        type="text"
        placeholder="Search title..."
        bind:value={filterQuery}
      />

      {#if propertyDefs.length > 0}
        <button
          type="button"
          class="toolbar-btn"
          class:active={showFilterBar || activeFilters.length > 0}
          onclick={() => {
            if (!showFilterBar && activeFilters.length === 0) {
              addFilterRule();
            } else {
              showFilterBar = !showFilterBar;
            }
          }}
        >
          <span>Filter</span>
          {#if activeFilters.length > 0}
            <span class="filter-badge">{activeFilters.length}</span>
          {/if}
        </button>
      {/if}

      <select
        class="toolbar-select"
        aria-label="Sort objects"
        value={sortSelectValue}
        onchange={(e) => handleSortChange((e.currentTarget as HTMLSelectElement).value)}
      >
        <option value={`${SORT_UPDATED_AT_KEY}::desc`}>Recent</option>
        <option value={`${SORT_TITLE_KEY}::asc`}>Title A→Z</option>
        <option value={`${SORT_TITLE_KEY}::desc`}>Title Z→A</option>
        {#each propertyDefs as prop (prop.id)}
          <option value={`${prop.id}::asc`}>{prop.name} ↑</option>
          <option value={`${prop.id}::desc`}>{prop.name} ↓</option>
        {/each}
      </select>

      {#if activeMode === "kanban" && selectProps.length > 0}
        <select
          class="toolbar-select"
          aria-label="Group by property"
          value={effectiveGroupProp?.id ?? ""}
          onchange={(e) =>
            (groupByPropId = (e.currentTarget as HTMLSelectElement).value || null)}
        >
          {#each selectProps as sp (sp.id)}
            <option value={sp.id}>Group: {sp.name}</option>
          {/each}
        </select>
      {/if}

      {#if processedItems.length > 0}
        <button
          type="button"
          class="toolbar-btn"
          title="Export currently filtered & sorted rows to CSV"
          onclick={handleExportCsv}
        >
          Export CSV
        </button>
      {/if}

      {#if createTypeId}
        <button
          type="button"
          class="new-primary-btn"
          onclick={() => onCreateObject(createTypeId)}
        >
          + New
        </button>
      {/if}
    </div>
  </div>

  {#if showFilterBar}
    <div class="filter-bar">
      {#each activeFilters as rule, idx (idx)}
        {@const prop = propertyDefs.find((p) => p.id === rule.propertyId)}
        {@const ops = filterOpsForType(prop?.data_type ?? "text")}
        {@const selectOpts = prop?.data_type === "select" || prop?.data_type === "multi_select" ? parseJsonStringArray(prop.options_json) : []}
        <div class="filter-row">
          <select
            class="toolbar-select"
            aria-label="Filter property"
            value={rule.propertyId}
            onchange={(e) => {
              const nextPropId = (e.currentTarget as HTMLSelectElement).value;
              const nextProp = propertyDefs.find((p) => p.id === nextPropId);
              const nextOps = filterOpsForType(nextProp?.data_type ?? "text");
              updateFilterRule(idx, {
                propertyId: nextPropId,
                op: nextOps[0].id,
                value: "",
              });
            }}
          >
            {#each propertyDefs as p (p.id)}
              <option value={p.id}>{p.name}</option>
            {/each}
          </select>

          <select
            class="toolbar-select"
            aria-label="Filter operator"
            value={rule.op}
            onchange={(e) =>
              updateFilterRule(idx, {
                op: (e.currentTarget as HTMLSelectElement).value as ViewFilterOp,
              })}
          >
            {#each ops as op (op.id)}
              <option value={op.id}>{op.label}</option>
            {/each}
          </select>

          {#if rule.op !== "is_empty" && rule.op !== "is_not_empty"}
            {#if prop?.data_type === "checkbox"}
              <select
                class="toolbar-select"
                aria-label="Filter boolean value"
                value={String(rule.value ?? "true")}
                onchange={(e) =>
                  updateFilterRule(idx, {
                    value: (e.currentTarget as HTMLSelectElement).value,
                  })}
              >
                <option value="true">Checked</option>
                <option value="false">Unchecked</option>
              </select>
            {:else if selectOpts.length > 0 && (rule.op === "equals" || rule.op === "not_equals")}
              <select
                class="toolbar-select"
                aria-label="Filter option value"
                value={String(rule.value ?? "")}
                onchange={(e) =>
                  updateFilterRule(idx, {
                    value: (e.currentTarget as HTMLSelectElement).value,
                  })}
              >
                <option value="">Any…</option>
                {#each selectOpts as opt}
                  <option value={opt}>{opt}</option>
                {/each}
              </select>
            {:else}
              <input
                class="filter-input"
                type={prop?.data_type === "number" ? "number" : prop?.data_type === "date" ? "date" : "text"}
                placeholder="Value..."
                value={rule.value === null || rule.value === undefined ? "" : String(rule.value)}
                oninput={(e) =>
                  updateFilterRule(idx, {
                    value: (e.currentTarget as HTMLInputElement).value,
                  })}
              />
            {/if}
          {/if}

          <button
            type="button"
            class="filter-remove-btn"
            title="Remove filter"
            onclick={() => removeFilterRule(idx)}
          >
            ×
          </button>
        </div>
      {/each}

      <div class="filter-bar-actions">
        <button type="button" class="filter-add-btn" onclick={addFilterRule}>
          + Add filter
        </button>
        {#if activeFilters.length > 0}
          <button
            type="button"
            class="filter-add-btn"
            onclick={() => {
              activeFilters = [];
              showFilterBar = false;
            }}
          >
            Clear all
          </button>
        {/if}
      </div>
    </div>
  {/if}

  {#if showSaveViewForm}
    <form class="save-view-bar" onsubmit={submitSaveView}>
      <span class="save-view-label">Save current <strong>{activeMode}</strong> layout as:</span>
      <input
        class="filter-input"
        type="text"
        placeholder="View name (e.g. Sprint Board)"
        bind:value={newViewName}
        required
      />
      <button
        type="submit"
        class="new-primary-btn"
        disabled={isSavingView || !newViewName.trim()}
      >
        Save View
      </button>
    </form>
  {/if}

  <div class="collection-body">
    {#if activeMode === "table"}
      <TableView
        items={processedItems}
        {visibleProperties}
        {objectTypes}
        showTypeColumn={!activeType}
        {onOpenObject}
        {onUpdateProperty}
        onCreateNew={() => {
          if (createTypeId) onCreateObject(createTypeId);
        }}
      />
    {:else if activeMode === "kanban"}
      <KanbanView
        items={processedItems}
        groupProperty={effectiveGroupProp}
        cardProperties={visibleProperties}
        {objectTypes}
        {onOpenObject}
        {onUpdateProperty}
        {activeRunTargetId}
        {isAgentBusy}
        {onRunTask}
        onCreateInGroup={(propId, val) => {
          if (!createTypeId) return;
          onCreateObject(
            createTypeId,
            val !== null
              ? { propertyId: propId, valueJson: JSON.stringify(val) }
              : undefined
          );
        }}
      />
    {:else if activeMode === "list"}
      <ListView
        items={processedItems}
        {visibleProperties}
        {objectTypes}
        {onOpenObject}
        onCreateNew={() => {
          if (createTypeId) onCreateObject(createTypeId);
        }}
      />
    {:else}
      <GalleryView
        items={processedItems}
        {visibleProperties}
        {objectTypes}
        {onOpenObject}
        onCreateNew={() => {
          if (createTypeId) onCreateObject(createTypeId);
        }}
      />
    {/if}
  </div>
</section>

<style>
  .collection-page {
    flex: 1;
    min-width: 0;
    overflow-y: auto;
    overscroll-behavior: none;
    padding: 36px 48px 64px;
    display: flex;
    flex-direction: column;
    gap: 18px;
    max-width: 1180px;
    width: 100%;
    margin: 0 auto;
  }

  .collection-header {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .title-row {
    display: flex;
    align-items: center;
    gap: 12px;
  }

  .type-square {
    width: 30px;
    height: 30px;
    border-radius: 8px;
    border: 1px solid transparent;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    font-weight: 700;
    font-size: 15px;
    flex-shrink: 0;
  }

  .collection-title {
    margin: 0;
    font-size: 28px;
    font-weight: 700;
    letter-spacing: -0.02em;
  }

  .tag-chips-bar {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 6px;
  }

  .tag-bar-label {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    font-size: 11.5px;
    font-weight: 600;
    color: var(--text-muted);
    margin-right: 2px;
  }

  .tag-chip {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    padding: 3px 9px;
    border-radius: 999px;
    border: 1px solid var(--border-subtle);
    background: var(--bg-surface);
    color: var(--text-secondary);
    font-size: 12px;
    font-weight: 500;
    cursor: pointer;
    transition: background 0.12s ease, border-color 0.12s ease, color 0.12s ease;
  }

  .tag-chip:hover {
    background: var(--bg-surface-hover);
    border-color: var(--border-strong);
    color: var(--text-primary);
  }

  .tag-chip.active {
    background: rgba(96, 165, 250, 0.14);
    border-color: rgba(96, 165, 250, 0.45);
    color: var(--accent-blue);
  }

  .tag-chip-count {
    font-size: 10.5px;
    opacity: 0.7;
  }

  .tag-clear-btn {
    padding: 3px 8px;
    border-radius: 6px;
    border: none;
    background: transparent;
    color: var(--text-muted);
    font-size: 11.5px;
    cursor: pointer;
  }

  .tag-clear-btn:hover {
    color: var(--text-primary);
  }

  .toolbar-btn {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    padding: 5px 10px;
    border-radius: 7px;
    border: 1px solid var(--border-subtle);
    background: var(--bg-surface);
    color: var(--text-secondary);
    font-size: 12px;
    font-weight: 500;
  }

  .toolbar-btn:hover,
  .toolbar-btn.active {
    background: var(--bg-surface-hover);
    border-color: var(--border-strong);
    color: var(--text-primary);
  }

  .filter-badge {
    font-size: 10px;
    font-weight: 600;
    padding: 0 5px;
    border-radius: 999px;
    background: var(--accent-violet);
    color: #0d0f14;
  }

  .filter-bar {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 10px 12px;
    border-radius: 10px;
    background: var(--bg-surface);
    border: 1px solid var(--border-subtle);
  }

  .filter-row {
    display: flex;
    align-items: center;
    gap: 6px;
    flex-wrap: wrap;
  }

  .filter-remove-btn {
    width: 24px;
    height: 24px;
    border-radius: 6px;
    color: var(--text-muted);
    font-size: 15px;
    line-height: 1;
  }

  .filter-remove-btn:hover {
    background: var(--bg-surface-hover);
    color: var(--text-primary);
  }

  .filter-bar-actions {
    display: flex;
    gap: 10px;
    padding-top: 2px;
  }

  .filter-add-btn {
    font-size: 11.5px;
    font-weight: 500;
    color: var(--text-secondary);
  }

  .filter-add-btn:hover {
    color: var(--text-primary);
  }

  .collection-count {
    font-size: 13px;
    color: var(--text-muted);
    padding: 2px 8px;
    border-radius: 999px;
    background: var(--bg-surface);
  }

  .type-chips-bar {
    display: flex;
    align-items: center;
    gap: 6px;
    flex-wrap: wrap;
  }

  .type-chip {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    padding: 5px 10px;
    border-radius: 999px;
    border: 1px solid var(--border-subtle);
    background: var(--bg-surface);
    color: var(--text-secondary);
    font-size: 12px;
    font-weight: 500;
    transition: background-color 110ms ease, border-color 110ms ease, color 110ms ease;
  }

  .type-chip:hover {
    background: var(--bg-surface-hover);
    color: var(--text-primary);
  }

  .type-chip.active {
    background: rgba(var(--ink-rgb), 0.1);
    border-color: var(--border-strong);
    color: var(--text-primary);
  }

  .controls-bar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    flex-wrap: wrap;
    border-bottom: 1px solid var(--border-subtle);
    padding-bottom: 10px;
  }

  .tabs-group {
    display: flex;
    align-items: center;
    gap: 4px;
    flex-wrap: wrap;
  }

  .saved-tab-wrap {
    display: inline-flex;
    align-items: center;
  }

  .view-tab {
    padding: 6px 10px 8px;
    border-radius: 0;
    font-size: 13px;
    font-weight: 500;
    color: var(--text-secondary);
    border-bottom: 2px solid transparent;
    margin-bottom: -11px;
  }

  .view-tab:hover {
    color: var(--text-primary);
  }

  .view-tab.active {
    color: var(--text-primary);
    background: transparent;
    box-shadow: none;
    border-bottom-color: var(--text-primary);
  }

  .tab-delete-btn {
    padding: 2px 5px;
    margin-left: -2px;
    font-size: 12px;
    color: var(--text-muted);
  }

  .tab-delete-btn:hover {
    color: #fca5a5;
  }

  .tab-divider {
    width: 1px;
    height: 16px;
    background: var(--border-subtle);
    margin: 0 4px;
  }

  .save-view-trigger {
    padding: 4px 8px;
    border-radius: var(--radius-sm);
    font-size: 12px;
    color: var(--accent-violet);
  }

  .save-view-trigger:hover {
    background: rgba(167, 139, 250, 0.14);
  }

  .toolbar-right {
    display: flex;
    align-items: center;
    gap: 8px;
    flex-wrap: wrap;
  }

  .filter-input,
  .toolbar-select {
    padding: 5px 9px;
    border-radius: var(--radius-sm);
    border: 1px solid var(--border-subtle);
    background: var(--bg-surface);
    color: var(--text-primary);
    font: inherit;
    font-size: 12px;
    outline: none;
  }

  .filter-input {
    width: 150px;
  }

  .filter-input:focus,
  .toolbar-select:focus {
    border-color: var(--accent-blue);
  }

  .new-primary-btn {
    padding: 5px 12px;
    border-radius: var(--radius-sm);
    background: #3b82f6;
    color: #ffffff;
    font-weight: 600;
    font-size: 12px;
  }

  .new-primary-btn:hover:not(:disabled) {
    background: #2563eb;
  }

  .new-primary-btn:disabled {
    opacity: 0.55;
    cursor: not-allowed;
  }

  .save-view-bar {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 10px 12px;
    border-radius: var(--radius-sm);
    background: var(--bg-surface);
    border: 1px solid var(--border-strong);
    flex-wrap: wrap;
  }

  .save-view-label {
    font-size: 12px;
    color: var(--text-secondary);
  }

  .collection-body {
    flex: 1;
    min-height: 0;
  }
</style>
