<script lang="ts">
  import { slide } from "svelte/transition";
  import { cubicOut } from "svelte/easing";
  import PropertyField from "$lib/features/inspector/PropertyField.svelte";
  import { PROPERTY_DATA_TYPES } from "$lib/domain/catalog";
  import {
    attachFile,
    deleteAttachment,
    formatBytes,
    getAttachmentPreview,
    listAttachments,
    openAttachment,
    pickNativeAttachmentFile,
  } from "$lib/api/attachments";
  import { parseJsonStringArray } from "$lib/domain/viewFilters";
  import {
    type AttachmentRecord,
    type BacklinkItem,
    type CreatePropertyDefInput,
    type ObjectDetail,
    type ObjectSummary,
    type ObjectType,
    type PropertyDataType,
    type PropertyDef,
  } from "$lib/domain/types";

  interface Props {
    spaceId: string;
    spaceName: string;
    objectDetail: ObjectDetail | null;
    objectTypes: ObjectType[];
    propertyDefs: PropertyDef[];
    allObjects: ObjectSummary[];
    backlinks: BacklinkItem[];
    onChangeType: (newTypeId: string) => void | Promise<void>;
    onSaveProperty: (propertyId: string, valueJson: string) => void | Promise<void>;
    onCreatePropertyDef: (input: CreatePropertyDefInput) => Promise<PropertyDef | null>;
    onNavigateObject: (objectId: string) => void;
  }

  let {
    spaceId,
    spaceName,
    objectDetail,
    objectTypes,
    propertyDefs,
    allObjects,
    backlinks,
    onChangeType,
    onSaveProperty,
    onCreatePropertyDef,
    onNavigateObject,
  }: Props = $props();

  let extraVisiblePropIds = $state<string[]>([]);
  let showAddPanel = $state(false);
  let addMode = $state<"existing" | "new">("new");
  let selectedExistingPropId = $state("");

  // New PropertyDef form state
  let newPropName = $state("");
  let newPropKey = $state("");
  let keyTouched = $state(false);
  let newPropType = $state<PropertyDataType>("text");
  let newPropOptionsRaw = $state("");
  let attachToCurrentType = $state(true);
  let isCreatingProp = $state(false);

  function slugifyPropertyKey(raw: string): string {
    let out = "";
    let prevUnderscore = false;
    for (const ch of raw.trim()) {
      if (/[a-zA-Z0-9]/.test(ch)) {
        out += ch.toLowerCase();
        prevUnderscore = false;
      } else if (!prevUnderscore && out.length > 0) {
        out += "_";
        prevUnderscore = true;
      }
    }
    return out.replace(/^_+|_+$/g, "");
  }

  function resetNewPropForm() {
    newPropName = "";
    newPropKey = "";
    keyTouched = false;
    newPropType = "text";
    newPropOptionsRaw = "";
  }

  // Reset ad-hoc extra visible properties & reload attachments when switching objects
  let attachments = $state<AttachmentRecord[]>([]);
  let attachmentError = $state<string | null>(null);
  let isAttaching = $state(false);
  let previewById = $state<Record<string, string>>({});

  async function refreshAttachments(objectId: string | undefined) {
    if (!objectId) {
      attachments = [];
      previewById = {};
      return;
    }
    try {
      attachments = await listAttachments(objectId);
      attachmentError = null;
    } catch (err) {
      attachmentError = String(err);
    }
  }

  $effect(() => {
    const oid = objectDetail?.object.id;
    extraVisiblePropIds = [];
    previewById = {};
    void refreshAttachments(oid);
  });

  async function handleAttachClick() {
    if (!objectDetail || isAttaching) return;
    attachmentError = null;
    try {
      const path = await pickNativeAttachmentFile();
      if (!path) return;
      isAttaching = true;
      await attachFile(objectDetail.object.id, path);
      await refreshAttachments(objectDetail.object.id);
    } catch (err) {
      attachmentError = String(err);
    } finally {
      isAttaching = false;
    }
  }

  async function handleOpenAttachment(id: string) {
    attachmentError = null;
    try {
      await openAttachment(id);
    } catch (err) {
      attachmentError = String(err);
    }
  }

  async function handleTogglePreview(att: AttachmentRecord) {
    if (previewById[att.id]) {
      const next = { ...previewById };
      delete next[att.id];
      previewById = next;
      return;
    }
    try {
      const url = await getAttachmentPreview(att.id);
      previewById = { ...previewById, [att.id]: url };
    } catch (err) {
      attachmentError = String(err);
    }
  }

  async function handleDeleteAttachment(id: string) {
    if (!objectDetail) return;
    attachmentError = null;
    try {
      await deleteAttachment(id);
      const next = { ...previewById };
      delete next[id];
      previewById = next;
      await refreshAttachments(objectDetail.object.id);
    } catch (err) {
      attachmentError = String(err);
    }
  }

  // Auto-derive property key from name until user edits the key explicitly
  $effect(() => {
    if (!keyTouched) {
      newPropKey = slugifyPropertyKey(newPropName);
    }
  });

  let currentType = $derived(
    objectTypes.find((t) => t.id === objectDetail?.object.type_id) ?? null
  );

  let valueByPropId = $derived.by(() => {
    const map = new Map<string, string>();
    for (const pv of objectDetail?.property_values ?? []) {
      map.set(pv.property_id, pv.value_json);
    }
    return map;
  });

  let visiblePropDefs = $derived.by(() => {
    if (!objectDetail) return [] as PropertyDef[];
    const ids = new Set<string>();
    for (const id of parseJsonStringArray(currentType?.default_properties_json)) {
      ids.add(id);
    }
    for (const pv of objectDetail.property_values) {
      ids.add(pv.property_id);
    }
    for (const id of extraVisiblePropIds) {
      ids.add(id);
    }
    return propertyDefs.filter((p) => ids.has(p.id));
  });

  let unattachedPropDefs = $derived.by(() => {
    const visibleIds = new Set(visiblePropDefs.map((p) => p.id));
    return propertyDefs.filter((p) => !visibleIds.has(p.id));
  });

  let effectiveNewKey = $derived(
    slugifyPropertyKey(newPropKey || newPropName)
  );

  let collidingProp = $derived.by(() => {
    if (!effectiveNewKey) return null;
    return propertyDefs.find((p) => p.key === effectiveNewKey) ?? null;
  });

  let canReuseColliding = $derived(
    collidingProp !== null &&
      !visiblePropDefs.some((p) => p.id === collidingProp!.id)
  );

  let suggestedUniqueKey = $derived.by(() => {
    if (!collidingProp || !effectiveNewKey) return "";
    const typePrefix = currentType ? slugifyPropertyKey(currentType.key) : "";
    const existingKeys = new Set(propertyDefs.map((p) => p.key));
    if (typePrefix) {
      const prefixed = `${typePrefix}_${effectiveNewKey}`;
      if (!existingKeys.has(prefixed)) return prefixed;
    }
    let suffix = 2;
    while (existingKeys.has(`${effectiveNewKey}_${suffix}`)) {
      suffix += 1;
    }
    return `${effectiveNewKey}_${suffix}`;
  });

  let fallbackSuffixKey = $derived.by(() => {
    if (!collidingProp || !effectiveNewKey) return "";
    const existingKeys = new Set(propertyDefs.map((p) => p.key));
    let suffix = 2;
    while (existingKeys.has(`${effectiveNewKey}_${suffix}`)) {
      suffix += 1;
    }
    return `${effectiveNewKey}_${suffix}`;
  });

  function formatPropOptionSummary(prop: PropertyDef): string {
    if (prop.data_type !== "select" && prop.data_type !== "multi_select") {
      return "";
    }
    const opts = parseJsonStringArray(prop.options_json);
    if (opts.length === 0) return "";
    return opts.length > 3
      ? `${opts.slice(0, 3).join(", ")} +${opts.length - 3}`
      : opts.join(", ");
  }

  function reuseCollidingProperty() {
    if (!collidingProp) return;
    if (!extraVisiblePropIds.includes(collidingProp.id)) {
      extraVisiblePropIds = [...extraVisiblePropIds, collidingProp.id];
    }
    resetNewPropForm();
    showAddPanel = false;
  }

  function applySuggestedKey(key: string) {
    newPropKey = key;
    keyTouched = true;
  }

  function attachExistingProperty() {
    if (!selectedExistingPropId) return;
    if (!extraVisiblePropIds.includes(selectedExistingPropId)) {
      extraVisiblePropIds = [...extraVisiblePropIds, selectedExistingPropId];
    }
    selectedExistingPropId = "";
    showAddPanel = false;
  }

  async function submitNewProperty(e: SubmitEvent) {
    e.preventDefault();
    const trimmed = newPropName.trim();
    if (!trimmed || !spaceId || isCreatingProp) return;

    isCreatingProp = true;
    try {
      const options =
        newPropType === "select" || newPropType === "multi_select"
          ? newPropOptionsRaw
              .split(",")
              .map((s) => s.trim())
              .filter(Boolean)
          : [];

      const created = await onCreatePropertyDef({
        space_id: spaceId,
        key: effectiveNewKey || undefined,
        name: trimmed,
        data_type: newPropType,
        options_json: JSON.stringify(options),
        attach_to_type_id:
          attachToCurrentType && currentType ? currentType.id : undefined,
      });

      if (created && !extraVisiblePropIds.includes(created.id)) {
        extraVisiblePropIds = [...extraVisiblePropIds, created.id];
      }

      resetNewPropForm();
      showAddPanel = false;
    } finally {
      isCreatingProp = false;
    }
  }
</script>

<aside class="inspector">
  <div class="inspector-header-row">
    <span class="inspector-header">Properties</span>
    {#if objectDetail}
      <button
        type="button"
        class="mini-btn"
        onclick={() => {
          showAddPanel = !showAddPanel;
          addMode = unattachedPropDefs.length > 0 ? "existing" : "new";
        }}
      >
        {showAddPanel ? "Close" : "+ Property"}
      </button>
    {/if}
  </div>

  {#if objectDetail}
    <div class="meta-block">
      <div class="meta-row">
        <span class="meta-key">Type</span>
        <select
          class="meta-select"
          value={objectDetail.object.type_id}
          onchange={(e) => onChangeType((e.currentTarget as HTMLSelectElement).value)}
        >
          {#each objectTypes as t}
            <option value={t.id}>{t.name}</option>
          {/each}
        </select>
      </div>
      <div class="meta-row">
        <span class="meta-key">Space</span>
        <span class="meta-val">{spaceName}</span>
      </div>
    </div>

    {#if showAddPanel}
      <div
        class="add-prop-card"
        transition:slide={{ duration: 160, easing: cubicOut }}
      >
        <div class="tab-row">
          <button
            type="button"
            class="tab-btn"
            class:active={addMode === "existing"}
            disabled={unattachedPropDefs.length === 0}
            onclick={() => (addMode = "existing")}
          >
            Existing
          </button>
          <button
            type="button"
            class="tab-btn"
            class:active={addMode === "new"}
            onclick={() => (addMode = "new")}
          >
            New Property
          </button>
        </div>

        {#if addMode === "existing" && unattachedPropDefs.length > 0}
          <div class="add-form">
            <select class="form-control" bind:value={selectedExistingPropId}>
              <option value="">Choose property...</option>
              {#each unattachedPropDefs as prop}
                {@const optSummary = formatPropOptionSummary(prop)}
                <option value={prop.id}>
                  {prop.name} ({prop.key} · {prop.data_type}{optSummary ? `: ${optSummary}` : ""})
                </option>
              {/each}
            </select>
            <button
              type="button"
              class="primary-btn"
              disabled={!selectedExistingPropId}
              onclick={attachExistingProperty}
            >
              Add to Object
            </button>
          </div>
        {:else}
          <form class="add-form" onsubmit={submitNewProperty}>
            <input
              class="form-control"
              type="text"
              placeholder="Property name (e.g. Owner)"
              bind:value={newPropName}
              required
            />
            {#if newPropName.trim() || keyTouched}
              <label class="key-field">
                <span class="key-label">Key</span>
                <input
                  class="form-control key-input"
                  type="text"
                  placeholder="auto_key"
                  value={newPropKey}
                  oninput={(e) => {
                    newPropKey = (e.currentTarget as HTMLInputElement).value;
                    keyTouched = true;
                  }}
                />
              </label>
            {/if}
            {#if collidingProp}
              {@const existingOpts = formatPropOptionSummary(collidingProp)}
              <div class="key-warning" role="alert">
                <p class="key-warning-text">
                  Key <code>{collidingProp.key}</code> is already used by
                  <strong>{collidingProp.name}</strong>
                  ({collidingProp.data_type}{existingOpts ? `: ${existingOpts}` : ""}).
                  Submitting now saves this as <code>{fallbackSuffixKey}</code>.
                </p>
                <div class="key-warning-actions">
                  {#if canReuseColliding}
                    <button
                      type="button"
                      class="warn-action-btn"
                      onclick={reuseCollidingProperty}
                    >
                      Reuse existing
                    </button>
                  {/if}
                  {#if suggestedUniqueKey && suggestedUniqueKey !== fallbackSuffixKey}
                    <button
                      type="button"
                      class="warn-action-btn"
                      onclick={() => applySuggestedKey(suggestedUniqueKey)}
                    >
                      Use {suggestedUniqueKey}
                    </button>
                  {/if}
                </div>
              </div>
            {/if}
            <select class="form-control" bind:value={newPropType}>
              {#each PROPERTY_DATA_TYPES as dt}
                <option value={dt.value}>{dt.label}</option>
              {/each}
            </select>
            {#if newPropType === "select" || newPropType === "multi_select"}
              <input
                class="form-control"
                type="text"
                placeholder="Options (comma-separated)"
                bind:value={newPropOptionsRaw}
              />
            {/if}
            {#if currentType}
              <label class="attach-check">
                <input type="checkbox" bind:checked={attachToCurrentType} />
                <span>Default for {currentType.name}</span>
              </label>
            {/if}
            <button
              type="submit"
              class="primary-btn"
              disabled={isCreatingProp || !newPropName.trim()}
            >
              {isCreatingProp ? "Creating..." : "Create Property"}
            </button>
          </form>
        {/if}
      </div>
    {/if}

    <div class="properties-list">
      {#if visiblePropDefs.length === 0}
        <p class="empty-hint">
          No properties on this object yet. Click <strong>+ Property</strong> to add one.
        </p>
      {:else}
        {#each visiblePropDefs as propDef (propDef.id)}
          <PropertyField
            {propDef}
            rawValueJson={valueByPropId.get(propDef.id)}
            currentObjectId={objectDetail.object.id}
            {allObjects}
            onSave={onSaveProperty}
            {onNavigateObject}
          />
        {/each}
      {/if}
    </div>
  {:else}
    <p class="empty-hint">Select an object to inspect properties.</p>
  {/if}

  <div class="inspector-section-footer">
    <div class="inspector-header-row">
      <span class="inspector-header">Attachments</span>
      {#if objectDetail}
        <button
          type="button"
          class="mini-btn"
          disabled={isAttaching}
          onclick={handleAttachClick}
        >
          {isAttaching ? "Adding..." : "+ Attach"}
        </button>
      {/if}
    </div>
    {#if attachmentError}
      <div class="attach-error">{attachmentError}</div>
    {/if}
    {#if attachments.length === 0}
      <div class="empty-hint">No local files attached. Supports PDF, images, CSV, and Office docs (max 25 MB).</div>
    {:else}
      <div class="attachments-list">
        {#each attachments as att (att.id)}
          <div class="attach-card">
            <div class="attach-top">
              <button
                type="button"
                class="attach-name-btn"
                title={att.file_name}
                onclick={() => handleOpenAttachment(att.id)}
              >
                {att.file_name}
              </button>
              <div class="attach-actions">
                {#if att.mime_type.startsWith("image/")}
                  <button
                    type="button"
                    class="attach-mini-action"
                    onclick={() => handleTogglePreview(att)}
                  >
                    {previewById[att.id] ? "Hide" : "View"}
                  </button>
                {/if}
                <button
                  type="button"
                  class="attach-mini-action attach-del"
                  title="Remove attachment"
                  onclick={() => handleDeleteAttachment(att.id)}
                >
                  ×
                </button>
              </div>
            </div>
            <span class="attach-meta">{formatBytes(att.size_bytes)} · {att.mime_type.split("/")[1] ?? att.mime_type}</span>
            {#if previewById[att.id]}
              <img class="attach-preview-img" src={previewById[att.id]} alt={att.file_name} />
            {/if}
          </div>
        {/each}
      </div>
    {/if}
  </div>

  <div class="inspector-section-footer backlinks-section">
    <div class="inspector-header-row">
      <span class="inspector-header">Backlinks</span>
      {#if backlinks.length > 0}
        <span class="backlink-count">{backlinks.length}</span>
      {/if}
    </div>
    {#if backlinks.length === 0}
      <div class="empty-hint">No incoming links yet. Mention this object with <code>@</code>.</div>
    {:else}
      <div class="backlinks-list">
        {#each backlinks as item (`${item.source_object_id}-${item.source_block_id}`)}
          <button
            type="button"
            class="backlink-card"
            onclick={() => onNavigateObject(item.source_object_id)}
          >
            <span class="backlink-title">{item.source_title || "Untitled"}</span>
            {#if item.snippet}
              <span class="backlink-snippet">{item.snippet}</span>
            {/if}
          </button>
        {/each}
      </div>
    {/if}
  </div>
</aside>

<style>
  .inspector {
    width: 296px;
    flex-shrink: 0;
    background: var(--bg-sidebar);
    border-radius: var(--radius-panel);
    border: 1px solid var(--border-subtle);
    padding: 14px 16px;
    display: flex;
    flex-direction: column;
    gap: 12px;
    overflow-y: auto;
    overscroll-behavior: none;
  }

  .inspector-header-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }

  .inspector-header {
    font-size: 11px;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.06em;
    color: var(--text-muted);
  }

  .mini-btn {
    font-size: 11px;
    font-weight: 500;
    padding: 3px 8px;
    border-radius: var(--radius-sm);
    color: var(--text-primary);
    background: var(--bg-surface);
    border: 1px solid var(--border-subtle);
  }

  .mini-btn:hover {
    background: var(--bg-surface-hover);
  }

  .meta-block {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding-bottom: 10px;
    border-bottom: 1px solid var(--border-subtle);
    font-size: 13px;
  }

  .meta-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
  }

  .meta-key {
    color: var(--text-secondary);
    font-size: 12px;
  }

  .meta-val {
    color: var(--text-primary);
    font-weight: 500;
    font-size: 12px;
  }

  .meta-select {
    padding: 3px 8px;
    border-radius: var(--radius-sm);
    border: 1px solid var(--border-subtle);
    background: var(--bg-surface);
    color: var(--text-primary);
    font: inherit;
    font-size: 12px;
  }

  .add-prop-card {
    background: var(--bg-surface);
    border: 1px solid var(--border-strong);
    border-radius: var(--radius-md);
    padding: 10px;
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .tab-row {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 4px;
    background: var(--bg-canvas);
    padding: 3px;
    border-radius: var(--radius-sm);
  }

  .tab-btn {
    padding: 4px 6px;
    border-radius: 4px;
    font-size: 11px;
    font-weight: 500;
    color: var(--text-secondary);
  }

  .tab-btn.active {
    background: var(--bg-surface-hover);
    color: var(--text-primary);
  }

  .tab-btn:disabled {
    opacity: 0.4;
    cursor: not-allowed;
  }

  .add-form {
    display: flex;
    flex-direction: column;
    gap: 7px;
  }

  .form-control {
    width: 100%;
    padding: 6px 8px;
    border-radius: var(--radius-sm);
    border: 1px solid var(--border-subtle);
    background: var(--bg-canvas);
    color: var(--text-primary);
    font: inherit;
    font-size: 12px;
    outline: none;
  }

  .form-control:focus {
    border-color: var(--accent-violet);
  }

  .key-field {
    display: flex;
    align-items: center;
    gap: 6px;
  }

  .key-label {
    font-size: 11px;
    color: var(--text-muted);
    flex-shrink: 0;
  }

  .key-input {
    font-family: var(--font-mono);
    font-size: 11px;
    padding: 4px 7px;
  }

  .key-warning {
    background: rgba(245, 158, 11, 0.1);
    border: 1px solid rgba(245, 158, 11, 0.35);
    border-radius: var(--radius-sm);
    padding: 7px 8px;
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .key-warning-text {
    margin: 0;
    font-size: 11px;
    line-height: 1.4;
    color: var(--text-secondary);
  }

  .key-warning-text code {
    font-family: var(--font-mono);
    font-size: 10px;
    color: var(--text-primary);
    background: var(--bg-canvas);
    padding: 0 3px;
    border-radius: 3px;
  }

  .key-warning-actions {
    display: flex;
    flex-wrap: wrap;
    gap: 5px;
  }

  .warn-action-btn {
    font-size: 11px;
    font-weight: 500;
    padding: 3px 7px;
    border-radius: 4px;
    background: var(--bg-canvas);
    border: 1px solid rgba(245, 158, 11, 0.45);
    color: var(--text-primary);
  }

  .warn-action-btn:hover {
    background: var(--bg-surface-hover);
  }

  .attach-check {
    display: flex;
    align-items: center;
    gap: 6px;
    font-size: 12px;
    color: var(--text-secondary);
    cursor: pointer;
  }

  .attach-check input {
    accent-color: var(--accent-violet);
  }

  .primary-btn {
    padding: 6px 10px;
    border-radius: var(--radius-sm);
    background: var(--accent-violet);
    color: #0d0f14;
    font-weight: 600;
    font-size: 12px;
  }

  .primary-btn:hover:not(:disabled) {
    filter: brightness(1.08);
  }

  .primary-btn:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }

  .properties-list {
    display: flex;
    flex-direction: column;
  }

  .empty-hint {
    margin: 4px 0 0;
    font-size: 12px;
    color: var(--text-muted);
  }

  .inspector-section-footer {
    margin-top: auto;
    padding-top: 12px;
    border-top: 1px solid var(--border-subtle);
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .inspector-section-footer.backlinks-section {
    margin-top: 0;
  }

  .attachments-list {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .attach-card {
    display: flex;
    flex-direction: column;
    gap: 3px;
    padding: 7px 9px;
    border-radius: var(--radius-sm);
    background: var(--bg-surface);
    border: 1px solid var(--border-subtle);
  }

  .attach-top {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 6px;
  }

  .attach-name-btn {
    font-size: 12px;
    font-weight: 500;
    color: var(--text-primary);
    text-align: left;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .attach-name-btn:hover {
    color: var(--accent-blue);
    text-decoration: underline;
  }

  .attach-actions {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    flex-shrink: 0;
  }

  .attach-mini-action {
    font-size: 10.5px;
    color: var(--text-secondary);
    padding: 1px 5px;
    border-radius: 4px;
    border: 1px solid var(--border-subtle);
    background: var(--bg-canvas);
  }

  .attach-mini-action:hover {
    color: var(--text-primary);
    background: var(--bg-surface-hover);
  }

  .attach-del:hover {
    color: #f87171;
  }

  .attach-meta {
    font-size: 10.5px;
    color: var(--text-muted);
  }

  .attach-error {
    font-size: 11px;
    color: #f87171;
    line-height: 1.35;
  }

  .attach-preview-img {
    margin-top: 4px;
    width: 100%;
    max-height: 140px;
    object-fit: cover;
    border-radius: 5px;
    border: 1px solid var(--border-subtle);
  }

  .backlink-count {
    font-size: 10px;
    font-weight: 600;
    color: var(--accent-blue);
    background: rgba(96, 165, 250, 0.14);
    padding: 1px 6px;
    border-radius: 999px;
  }

  .backlinks-list {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .backlink-card {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 3px;
    width: 100%;
    padding: 8px 10px;
    border-radius: var(--radius-sm);
    background: var(--bg-surface);
    border: 1px solid var(--border-subtle);
    text-align: left;
  }

  .backlink-card:hover {
    background: var(--bg-surface-hover);
    border-color: var(--border-strong);
  }

  .backlink-title {
    font-size: 12px;
    font-weight: 600;
    color: var(--accent-blue);
  }

  .backlink-snippet {
    font-size: 11px;
    color: var(--text-secondary);
    line-height: 1.4;
    display: -webkit-box;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    -webkit-box-orient: vertical;
    overflow: hidden;
  }

  .empty-hint code {
    font-family: var(--font-mono);
    font-size: 11px;
    background: var(--bg-surface);
    padding: 0 4px;
    border-radius: 4px;
    color: var(--text-secondary);
  }
</style>
