<script lang="ts">
  import { parseJsonStringArray } from "$lib/domain/viewFilters";
  import { parsePropertyValue } from "$lib/domain/markdown";
  import { type ObjectSummary, type PropertyDef } from "$lib/domain/types";

  interface Props {
    propDef: PropertyDef;
    rawValueJson: string | undefined;
    currentObjectId: string;
    allObjects: ObjectSummary[];
    onSave: (propertyId: string, valueJson: string) => void | Promise<void>;
    onNavigateObject?: (objectId: string) => void;
  }

  let {
    propDef,
    rawValueJson,
    currentObjectId,
    allObjects,
    onSave,
    onNavigateObject,
  }: Props = $props();

  let parsed = $derived(parsePropertyValue(rawValueJson));
  let options = $derived(parseJsonStringArray(propDef.options_json));

  // Local draft states for text/number/url/tag inputs
  let textDraft = $state("");
  let tagInput = $state("");
  let relationPick = $state("");

  $effect(() => {
    if (
      propDef.data_type === "text" ||
      propDef.data_type === "url" ||
      propDef.data_type === "number"
    ) {
      textDraft = parsed === null || parsed === undefined ? "" : String(parsed);
    }
  });

  let selectedTags = $derived.by(() => {
    if (Array.isArray(parsed)) {
      return parsed.filter((x): x is string => typeof x === "string");
    }
    return [] as string[];
  });

  let linkedIds = $derived.by(() => {
    if (Array.isArray(parsed)) {
      return parsed.filter((x): x is string => typeof x === "string");
    }
    if (typeof parsed === "string" && parsed) {
      return [parsed];
    }
    return [] as string[];
  });

  let availableRelationTargets = $derived(
    allObjects.filter(
      (o) => o.id !== currentObjectId && !linkedIds.includes(o.id)
    )
  );

  let isSafeExternalUrl = $derived(
    typeof textDraft === "string" &&
      /^https?:\/\/\S+/i.test(textDraft.trim())
  );

  function commitText() {
    if (propDef.data_type === "number") {
      const trimmed = textDraft.trim();
      if (trimmed === "") {
        onSave(propDef.id, "null");
      } else {
        const num = Number(trimmed);
        if (!Number.isNaN(num)) {
          onSave(propDef.id, JSON.stringify(num));
        }
      }
      return;
    }
    onSave(propDef.id, JSON.stringify(textDraft.trim()));
  }

  function handleTextKeydown(e: KeyboardEvent) {
    if (e.key === "Enter") {
      e.preventDefault();
      (e.currentTarget as HTMLInputElement).blur();
    }
  }

  function toggleCheckbox(e: Event) {
    const checked = (e.currentTarget as HTMLInputElement).checked;
    onSave(propDef.id, JSON.stringify(checked));
  }

  function changeSelect(e: Event) {
    const val = (e.currentTarget as HTMLSelectElement).value;
    onSave(propDef.id, val === "" ? "null" : JSON.stringify(val));
  }

  function changeDate(e: Event) {
    const val = (e.currentTarget as HTMLInputElement).value;
    onSave(propDef.id, val === "" ? "null" : JSON.stringify(val));
  }

  function addTag(raw: string) {
    const trimmed = raw.trim();
    if (!trimmed) return;
    if (!selectedTags.includes(trimmed)) {
      onSave(propDef.id, JSON.stringify([...selectedTags, trimmed]));
    }
    tagInput = "";
  }

  function removeTag(tag: string) {
    onSave(
      propDef.id,
      JSON.stringify(selectedTags.filter((t) => t !== tag))
    );
  }

  function handleTagKeydown(e: KeyboardEvent) {
    if (e.key === "Enter" || e.key === ",") {
      e.preventDefault();
      addTag(tagInput);
    } else if (e.key === "Backspace" && tagInput === "" && selectedTags.length > 0) {
      removeTag(selectedTags[selectedTags.length - 1]);
    }
  }

  function addRelation(e: Event) {
    const targetId = (e.currentTarget as HTMLSelectElement).value;
    if (!targetId) return;
    if (!linkedIds.includes(targetId)) {
      onSave(propDef.id, JSON.stringify([...linkedIds, targetId]));
    }
    relationPick = "";
  }

  function removeRelation(targetId: string) {
    onSave(
      propDef.id,
      JSON.stringify(linkedIds.filter((id) => id !== targetId))
    );
  }

  function findObjectTitle(id: string): string {
    const found = allObjects.find((o) => o.id === id);
    return found ? found.title || "Untitled" : "Missing object";
  }
</script>

<div class="field-row">
  <div class="field-label" title={propDef.key}>
    <span class="field-name">{propDef.name}</span>
    <span class="field-type-tag">{propDef.data_type.replace("_", " ")}</span>
  </div>

  <div class="field-control">
    {#if propDef.data_type === "checkbox"}
      <label class="checkbox-wrap">
        <input
          type="checkbox"
          checked={parsed === true}
          onchange={toggleCheckbox}
        />
        <span class="checkbox-text">{parsed === true ? "Yes" : "No"}</span>
      </label>
    {:else if propDef.data_type === "select"}
      <select
        class="inline-select"
        value={typeof parsed === "string" ? parsed : ""}
        onchange={changeSelect}
      >
        <option value="">Empty</option>
        {#each options as opt}
          <option value={opt}>{opt}</option>
        {/each}
        {#if typeof parsed === "string" && parsed && !options.includes(parsed)}
          <option value={parsed}>{parsed}</option>
        {/if}
      </select>
    {:else if propDef.data_type === "multi_select"}
      <div class="tags-editor">
        {#if selectedTags.length > 0}
          <div class="chip-list">
            {#each selectedTags as tag}
              <span class="chip">
                <span>{tag}</span>
                <button
                  type="button"
                  class="chip-remove"
                  title="Remove tag"
                  onclick={() => removeTag(tag)}
                >
                  ×
                </button>
              </span>
            {/each}
          </div>
        {/if}
        <input
          class="inline-input"
          type="text"
          list={`opts-${propDef.id}`}
          placeholder="Add tag & Enter..."
          bind:value={tagInput}
          onkeydown={handleTagKeydown}
          onblur={() => addTag(tagInput)}
        />
        {#if options.length > 0}
          <datalist id={`opts-${propDef.id}`}>
            {#each options.filter((o) => !selectedTags.includes(o)) as opt}
              <option value={opt}></option>
            {/each}
          </datalist>
        {/if}
      </div>
    {:else if propDef.data_type === "date"}
      <input
        class="inline-input"
        type="date"
        value={typeof parsed === "string" ? parsed : ""}
        onchange={changeDate}
      />
    {:else if propDef.data_type === "url"}
      <div class="url-wrap">
        <input
          class="inline-input"
          type="url"
          placeholder="https://..."
          bind:value={textDraft}
          onblur={commitText}
          onkeydown={handleTextKeydown}
        />
        {#if isSafeExternalUrl}
          <a
            class="url-open-btn"
            href={textDraft.trim()}
            target="_blank"
            rel="noopener noreferrer"
            title="Open URL"
          >
            ↗
          </a>
        {/if}
      </div>
    {:else if propDef.data_type === "relation"}
      <div class="relation-editor">
        {#if linkedIds.length > 0}
          <div class="chip-list">
            {#each linkedIds as targetId}
              <span class="chip relation-chip">
                <button
                  type="button"
                  class="relation-link"
                  onclick={() => onNavigateObject?.(targetId)}
                >
                  {findObjectTitle(targetId)}
                </button>
                <button
                  type="button"
                  class="chip-remove"
                  title="Unlink"
                  onclick={() => removeRelation(targetId)}
                >
                  ×
                </button>
              </span>
            {/each}
          </div>
        {/if}
        <select
          class="inline-select"
          bind:value={relationPick}
          onchange={addRelation}
        >
          <option value="">+ Link object...</option>
          {#each availableRelationTargets as target}
            <option value={target.id}>{target.title || "Untitled"}</option>
          {/each}
        </select>
      </div>
    {:else if propDef.data_type === "number"}
      <input
        class="inline-input"
        type="number"
        placeholder="Empty"
        bind:value={textDraft}
        onblur={commitText}
        onkeydown={handleTextKeydown}
      />
    {:else}
      <input
        class="inline-input"
        type="text"
        placeholder="Empty"
        bind:value={textDraft}
        onblur={commitText}
        onkeydown={handleTextKeydown}
      />
    {/if}
  </div>
</div>

<style>
  .field-row {
    display: flex;
    flex-direction: column;
    gap: 4px;
    padding: 8px 0;
    border-bottom: 1px solid var(--border-subtle);
  }

  .field-label {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
  }

  .field-name {
    font-size: 12px;
    font-weight: 500;
    color: var(--text-secondary);
  }

  .field-type-tag {
    font-size: 10px;
    color: var(--text-muted);
    text-transform: uppercase;
    letter-spacing: 0.04em;
  }

  .field-control {
    width: 100%;
  }

  .inline-input,
  .inline-select {
    width: 100%;
    padding: 5px 8px;
    border-radius: var(--radius-sm);
    border: 1px solid var(--border-subtle);
    background: var(--bg-surface);
    color: var(--text-primary);
    font: inherit;
    font-size: 13px;
    outline: none;
  }

  .inline-input:focus,
  .inline-select:focus {
    border-color: var(--accent-violet);
  }

  .checkbox-wrap {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    cursor: pointer;
    padding: 3px 0;
  }

  .checkbox-wrap input {
    accent-color: var(--accent-violet);
    width: 15px;
    height: 15px;
    cursor: pointer;
  }

  .checkbox-text {
    font-size: 13px;
    color: var(--text-primary);
  }

  .tags-editor,
  .relation-editor {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .chip-list {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
  }

  .chip {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    padding: 2px 7px;
    border-radius: 999px;
    background: rgba(167, 139, 250, 0.16);
    color: var(--accent-violet);
    font-size: 12px;
  }

  .relation-chip {
    background: rgba(96, 165, 250, 0.16);
    color: var(--accent-blue);
  }

  .relation-link {
    padding: 0;
    color: inherit;
    font-size: 12px;
    text-decoration: underline;
    text-underline-offset: 2px;
  }

  .chip-remove {
    padding: 0 2px;
    font-size: 13px;
    line-height: 1;
    opacity: 0.75;
  }

  .chip-remove:hover {
    opacity: 1;
  }

  .url-wrap {
    display: flex;
    align-items: center;
    gap: 4px;
  }

  .url-open-btn {
    flex-shrink: 0;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 28px;
    height: 28px;
    border-radius: var(--radius-sm);
    border: 1px solid var(--border-subtle);
    background: var(--bg-surface);
    color: var(--accent-blue);
    text-decoration: none;
    font-size: 13px;
  }

  .url-open-btn:hover {
    background: var(--bg-surface-hover);
  }
</style>
