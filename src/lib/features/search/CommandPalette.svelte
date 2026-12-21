<script lang="ts">
  import { onDestroy, onMount, tick } from "svelte";
  import { fade, fly } from "svelte/transition";
  import { cubicOut } from "svelte/easing";
  import Icon from "$lib/shared/Icon.svelte";
  import { searchObjects } from "$lib/api/objects";
  import { typeColorForKey } from "$lib/domain/catalog";
  import { type ObjectType, type SearchResult } from "$lib/domain/types";

  interface Props {
    spaceId: string;
    objectTypes: ObjectType[];
    onClose: () => void;
    onOpenObject: (objectId: string) => void;
    onOpenCollection: (typeId: string | null) => void;
    onCreateObject: (typeId: string) => void;
  }

  let {
    spaceId,
    objectTypes,
    onClose,
    onOpenObject,
    onOpenCollection,
    onCreateObject,
  }: Props = $props();

  let query = $state("");
  let results = $state<SearchResult[]>([]);
  let isSearching = $state(false);
  let selectedIndex = $state(0);
  let inputEl = $state<HTMLInputElement | null>(null);
  let rowRefs: (HTMLButtonElement | null)[] = [];
  let debounceTimer: ReturnType<typeof setTimeout> | null = null;
  let requestSeq = 0;

  $effect(() => {
    const el = rowRefs[selectedIndex];
    el?.scrollIntoView({ block: "nearest" });
  });

  interface SnippetSegment {
    text: string;
    highlight: boolean;
  }

  function parseSnippet(raw: string): SnippetSegment[] {
    if (!raw) return [];
    const segments: SnippetSegment[] = [];
    const regex = /\[([^\]]+)\]/g;
    let last = 0;
    let match: RegExpExecArray | null;
    while ((match = regex.exec(raw)) !== null) {
      if (match.index > last) {
        segments.push({ text: raw.slice(last, match.index), highlight: false });
      }
      segments.push({ text: match[1], highlight: true });
      last = regex.lastIndex;
    }
    if (last < raw.length) {
      segments.push({ text: raw.slice(last), highlight: false });
    }
    return segments;
  }

  let typeMap = $derived.by(() => {
    const map = new Map<string, ObjectType>();
    for (const t of objectTypes) {
      map.set(t.id, t);
    }
    return map;
  });

  type PaletteEntry =
    | { kind: "object"; result: SearchResult }
    | { kind: "collection"; typeId: string | null; label: string; color: string }
    | { kind: "create"; typeId: string; label: string; color: string };

  let entries = $derived.by(() => {
    const list: PaletteEntry[] = results.map((result) => ({
      kind: "object",
      result,
    }));
    if (!query.trim()) {
      for (const t of objectTypes) {
        list.push({
          kind: "collection",
          typeId: t.id,
          label: `Open ${t.name}s view`,
          color: typeColorForKey(t.key),
        });
      }
      if (objectTypes[0]) {
        list.push({
          kind: "create",
          typeId: objectTypes[0].id,
          label: `New ${objectTypes[0].name}`,
          color: typeColorForKey(objectTypes[0].key),
        });
      }
    }
    return list;
  });

  async function runSearch(q: string) {
    const seq = ++requestSeq;
    isSearching = true;
    try {
      const hits = await searchObjects(spaceId, q, 20);
      if (seq === requestSeq) {
        results = hits;
        selectedIndex = 0;
      }
    } finally {
      if (seq === requestSeq) {
        isSearching = false;
      }
    }
  }

  function handleInput(e: Event) {
    query = (e.currentTarget as HTMLInputElement).value;
    if (debounceTimer) clearTimeout(debounceTimer);
    debounceTimer = setTimeout(() => {
      void runSearch(query);
    }, 120);
  }

  function activateEntry(entry: PaletteEntry) {
    onClose();
    if (entry.kind === "object") {
      onOpenObject(entry.result.object_id);
    } else if (entry.kind === "collection") {
      onOpenCollection(entry.typeId);
    } else {
      onCreateObject(entry.typeId);
    }
  }

  function handleKeydown(e: KeyboardEvent) {
    if (e.key === "Escape") {
      e.preventDefault();
      onClose();
      return;
    }
    if (e.key === "ArrowDown") {
      e.preventDefault();
      if (entries.length > 0) {
        selectedIndex = (selectedIndex + 1) % entries.length;
      }
      return;
    }
    if (e.key === "ArrowUp") {
      e.preventDefault();
      if (entries.length > 0) {
        selectedIndex = (selectedIndex - 1 + entries.length) % entries.length;
      }
      return;
    }
    if (e.key === "Enter" && entries[selectedIndex]) {
      e.preventDefault();
      activateEntry(entries[selectedIndex]);
    }
  }

  onMount(async () => {
    await tick();
    inputEl?.focus();
    await runSearch("");
  });

  onDestroy(() => {
    if (debounceTimer) clearTimeout(debounceTimer);
  });
</script>

<!-- svelte-ignore a11y_click_events_have_key_events -->
<!-- svelte-ignore a11y_no_static_element_interactions -->
<div
  class="palette-backdrop"
  onclick={onClose}
  in:fade={{ duration: 140 }}
  out:fade={{ duration: 110 }}
>
  <div
    class="palette-modal"
    role="dialog"
    aria-modal="true"
    aria-label="Search workspace"
    tabindex="-1"
    onclick={(e) => e.stopPropagation()}
    in:fly={{ y: -10, duration: 170, easing: cubicOut }}
    out:fly={{ y: -6, opacity: 0, duration: 120, easing: cubicOut }}
  >
    <div class="search-row">
      <Icon name="search" size={16} color="var(--text-muted)" />
      <input
        bind:this={inputEl}
        class="search-input"
        type="text"
        placeholder="Search objects, content, or jump to a view..."
        value={query}
        oninput={handleInput}
        onkeydown={handleKeydown}
      />
      <kbd class="esc-hint">Esc</kbd>
    </div>

    <div class="results-pane">
      {#if isSearching && results.length === 0}
        <div class="empty-state">Searching...</div>
      {:else if entries.length === 0}
        <div class="empty-state">No matches found for "{query}".</div>
      {:else}
        {#if results.length > 0}
          <div class="group-label">{query.trim() ? "Search Results" : "Recent Objects"}</div>
        {/if}

        {#each entries as entry, idx (`${entry.kind}-${entry.kind === "object" ? entry.result.object_id : entry.label}`)}
          {#if entry.kind === "collection" && idx === results.length}
            <div class="group-label">Quick Actions</div>
          {/if}

          <button
            bind:this={rowRefs[idx]}
            type="button"
            class="result-row"
            class:active={idx === selectedIndex}
            onmouseenter={() => (selectedIndex = idx)}
            onclick={() => activateEntry(entry)}
          >
            {#if entry.kind === "object"}
              {@const objType = typeMap.get(entry.result.type_id)}
              {@const segments = parseSnippet(entry.result.snippet)}
              <span
                class="type-dot"
                style={`background: ${typeColorForKey(objType?.key)}`}
              ></span>
              <span class="result-body">
                <span class="result-top">
                  <span class="result-title">{entry.result.title || "Untitled"}</span>
                  <span class="result-type">{objType?.name ?? "Object"}</span>
                </span>
                {#if segments.length > 0}
                  <span class="result-snippet">
                    {#each segments as seg, sIdx (sIdx)}
                      {#if seg.highlight}
                        <mark class="match-mark">{seg.text}</mark>
                      {:else}
                        {seg.text}
                      {/if}
                    {/each}
                  </span>
                {/if}
              </span>
            {:else if entry.kind === "collection"}
              <span class="action-badge" style={`color: ${entry.color}`}>▦</span>
              <span class="result-title">{entry.label}</span>
              <span class="result-type">View</span>
            {:else}
              <span class="action-badge" style={`color: ${entry.color}`}>+</span>
              <span class="result-title">{entry.label}</span>
              <span class="result-type">Create</span>
            {/if}
          </button>
        {/each}
      {/if}
    </div>
  </div>
</div>

<style>
  .palette-backdrop {
    position: fixed;
    inset: 0;
    z-index: 100;
    background: rgba(0, 0, 0, 0.55);
    backdrop-filter: blur(4px);
    display: flex;
    align-items: flex-start;
    justify-content: center;
    padding-top: 12vh;
  }

  .palette-modal {
    width: min(600px, calc(100vw - 32px));
    background: var(--bg-surface);
    border: 1px solid var(--border-strong);
    border-radius: 12px;
    box-shadow: 0 24px 64px rgba(0, 0, 0, 0.65);
    overflow: hidden;
    display: flex;
    flex-direction: column;
  }

  .search-row {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 12px 16px;
    border-bottom: 1px solid var(--border-subtle);
  }

  .search-input {
    flex: 1;
    border: none;
    outline: none;
    background: transparent;
    color: var(--text-primary);
    font: inherit;
    font-size: 15px;
  }

  .search-input::placeholder {
    color: var(--text-muted);
  }

  .esc-hint {
    font-family: var(--font-mono);
    font-size: 11px;
    color: var(--text-muted);
    padding: 2px 6px;
    border-radius: 5px;
    border: 1px solid var(--border-subtle);
    background: var(--bg-canvas);
  }

  .results-pane {
    max-height: 420px;
    overflow-y: auto;
    padding: 8px;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .group-label {
    font-size: 10px;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.06em;
    color: var(--text-muted);
    padding: 8px 10px 4px;
  }

  .empty-state {
    padding: 28px 12px;
    text-align: center;
    color: var(--text-muted);
    font-size: 13px;
  }

  .result-row {
    display: flex;
    align-items: center;
    gap: 10px;
    width: 100%;
    padding: 8px 10px;
    border-radius: var(--radius-sm);
    text-align: left;
    color: var(--text-primary);
  }

  .result-row.active {
    background: var(--bg-surface-hover);
  }

  .type-dot {
    width: 8px;
    height: 8px;
    border-radius: 50%;
    flex-shrink: 0;
  }

  .action-badge {
    width: 16px;
    text-align: center;
    font-size: 13px;
    font-weight: 700;
    flex-shrink: 0;
  }

  .result-body {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .result-top {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
  }

  .result-title {
    flex: 1;
    font-size: 13px;
    font-weight: 500;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .result-type {
    font-size: 11px;
    color: var(--text-muted);
    flex-shrink: 0;
  }

  .result-snippet {
    font-size: 12px;
    color: var(--text-secondary);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .match-mark {
    background: rgba(167, 139, 250, 0.28);
    color: #eef1f7;
    border-radius: 3px;
    padding: 0 2px;
  }
</style>
