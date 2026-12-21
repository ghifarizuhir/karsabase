<script lang="ts">
  import { slide } from "svelte/transition";
  import { cubicOut } from "svelte/easing";
  import Icon, { iconNameForTypeKey } from "./Icon.svelte";
  import FolderTreeNode from "./FolderTreeNode.svelte";
  import ObjectMoreMenu from "./ObjectMoreMenu.svelte";
  import {
    buildFolderTree,
    collectAncestorFolderPaths,
    displayObjectEmoji,
    typeColorForKey,
    type CreateObjectTypeInput,
    type ObjectSummary,
    type ObjectType,
  } from "$lib/workspace";

  interface Props {
    spaceId: string;
    spaceName: string;
    objectTypes: ObjectType[];
    objects: ObjectSummary[];
    folders?: string[];
    activeTypeFilter: string | null;
    isCollectionActive: boolean;
    selectedObjectId: string | null;
    showSpacesRail: boolean;
    isLinkedSpace?: boolean;
    isSyncingSpace?: boolean;
    onSyncSpace?: () => void | Promise<void>;
    availableUpdateVersion?: string | null;
    onOpenUpdate?: () => void | Promise<void>;
    onOpenCollection: (typeId: string | null) => void;
    onSetTypeFilter?: (typeId: string | null) => void | Promise<void>;
    onOpenArchive: () => void;
    onOpenSettings: () => void;
    onImportMarkdown: (file: File) => void | Promise<void>;
    onSelectObject: (objectId: string) => void;
    onCreateObject: (typeId: string, folderPath?: string) => void | Promise<void>;
    onCreateType: (input: CreateObjectTypeInput) => Promise<ObjectType | null>;
    onCreateFolder?: (path: string) => Promise<boolean>;
    onRenameFolder?: (oldPath: string, newPath: string) => Promise<boolean>;
    onDeleteFolder?: (path: string) => Promise<void>;
    onMoveObjectToFolder?: (objectId: string, folderPath: string) => Promise<void>;
    onCopyRelativePath?: (objectId: string) => void | Promise<void>;
    onExportMarkdown?: (objectId: string) => void | Promise<void>;
    onArchiveObject?: (objectId: string) => void | Promise<void>;
    onDeleteObject?: (objectId: string) => void | Promise<void>;
  }

  let {
    spaceId,
    spaceName,
    objectTypes,
    objects,
    folders = [],
    activeTypeFilter,
    isCollectionActive,
    selectedObjectId,
    showSpacesRail,
    isLinkedSpace = false,
    isSyncingSpace = false,
    onSyncSpace,
    availableUpdateVersion = null,
    onOpenUpdate,
    onOpenCollection,
    onSetTypeFilter,
    onOpenArchive,
    onOpenSettings,
    onImportMarkdown,
    onSelectObject,
    onCreateObject,
    onCreateType,
    onCreateFolder,
    onRenameFolder,
    onDeleteFolder,
    onMoveObjectToFolder,
    onCopyRelativePath,
    onExportMarkdown,
    onArchiveObject,
    onDeleteObject,
  }: Props = $props();

  const DND_MIME = "text/x-karsabase-object-id";

  let showNewObjectMenu = $state(false);
  let showNewFolderInput = $state(false);
  let showFilterMenu = $state(false);
  let newFolderPath = $state("");
  let isRootDragOver = $state(false);
  let showNewTypeForm = $state(false);
  let expandedBySpace = $state<Record<string, string[]>>({});

  let newTypeName = $state("");
  let newTypeLayout = $state("document");
  let isCreatingType = $state(false);
  let fileInputEl = $state<HTMLInputElement | null>(null);

  let typeMap = $derived.by(() => {
    const map = new Map<string, ObjectType>();
    for (const t of objectTypes) {
      map.set(t.id, t);
    }
    return map;
  });

  let filteredObjects = $derived(
    activeTypeFilter
      ? objects.filter((o) => o.type_id === activeTypeFilter)
      : objects
  );

  let hasFolderTree = $derived(
    folders.length > 0 || objects.some((o) => (o.folder_path ?? "").trim().length > 0)
  );

  let folderTree = $derived.by(() =>
    hasFolderTree
      ? buildFolderTree(filteredObjects, activeTypeFilter ? [] : folders)
      : { rootFolders: [], rootObjects: filteredObjects }
  );

  let expandedPaths = $derived(
    new Set((expandedBySpace[spaceId] ?? []).map((p) => p.toLowerCase()))
  );

  let defaultCreateTypeId = $derived(
    activeTypeFilter ?? objectTypes.find((t) => t.key === "page")?.id ?? objectTypes[0]?.id ?? null
  );

  // Auto-expand ancestor folders when selecting an object nested inside a folder.
  $effect(() => {
    if (!selectedObjectId || !spaceId) return;
    const activeObj = objects.find((o) => o.id === selectedObjectId);
    if (!activeObj?.folder_path) return;
    const ancestors = collectAncestorFolderPaths(activeObj.folder_path);
    if (ancestors.length === 0) return;
    const current = expandedBySpace[spaceId] ?? [];
    const currentLower = new Set(current.map((p) => p.toLowerCase()));
    const missing = ancestors.filter((p) => !currentLower.has(p.toLowerCase()));
    if (missing.length > 0) {
      expandedBySpace = {
        ...expandedBySpace,
        [spaceId]: [...current, ...missing],
      };
    }
  });

  let typeCounts = $derived.by(() => {
    const counts = new Map<string, number>();
    for (const o of objects) {
      counts.set(o.type_id, (counts.get(o.type_id) ?? 0) + 1);
    }
    return counts;
  });

  let activeFilterType = $derived(
    activeTypeFilter ? typeMap.get(activeTypeFilter) ?? null : null
  );

  let featuredObjects = $derived(filteredObjects);

  function focusOnMount(el: HTMLInputElement) {
    queueMicrotask(() => el.focus());
  }

  function toggleFolder(path: string) {
    const key = path.toLowerCase();
    const current = expandedBySpace[spaceId] ?? [];
    const exists = current.some((p) => p.toLowerCase() === key);
    expandedBySpace = {
      ...expandedBySpace,
      [spaceId]: exists
        ? current.filter((p) => p.toLowerCase() !== key)
        : [...current, path],
    };
  }

  function ensureFolderExpanded(path: string) {
    const ancestors = collectAncestorFolderPaths(path);
    const current = expandedBySpace[spaceId] ?? [];
    const lower = new Set(current.map((p) => p.toLowerCase()));
    const missing = ancestors.filter((p) => !lower.has(p.toLowerCase()));
    if (missing.length > 0) {
      expandedBySpace = {
        ...expandedBySpace,
        [spaceId]: [...current, ...missing],
      };
    }
  }

  async function submitNewFolder(e: SubmitEvent) {
    e.preventDefault();
    const trimmed = newFolderPath.trim();
    if (!trimmed || !onCreateFolder) return;
    const ok = await onCreateFolder(trimmed);
    if (ok) {
      ensureFolderExpanded(trimmed);
      newFolderPath = "";
      showNewFolderInput = false;
    }
  }

  async function handleCreateSubfolder(parentPath: string, name: string): Promise<boolean> {
    if (!onCreateFolder) return false;
    const clean = name.trim().replace(/[\\/]+/g, " ");
    if (!clean) return false;
    const fullPath = parentPath ? `${parentPath}/${clean}` : clean;
    const ok = await onCreateFolder(fullPath);
    if (ok) ensureFolderExpanded(fullPath);
    return ok;
  }

  async function handleRenameFolder(oldPath: string, newPath: string): Promise<boolean> {
    if (!onRenameFolder) return false;
    const ok = await onRenameFolder(oldPath, newPath);
    if (ok) {
      const current = expandedBySpace[spaceId] ?? [];
      const oldLower = oldPath.toLowerCase();
      const prefixLower = `${oldLower}/`;
      const mapped = current.map((p) => {
        const pl = p.toLowerCase();
        if (pl === oldLower) return newPath;
        if (pl.startsWith(prefixLower)) return `${newPath}/${p.slice(oldPath.length + 1)}`;
        return p;
      });
      expandedBySpace = { ...expandedBySpace, [spaceId]: mapped };
    }
    return ok;
  }

  async function handleDeleteFolder(path: string) {
    if (!onDeleteFolder) return;
    await onDeleteFolder(path);
  }

  async function handleMoveObjectToFolder(objectId: string, folderPath: string) {
    if (!onMoveObjectToFolder) return;
    await onMoveObjectToFolder(objectId, folderPath);
    if (folderPath) ensureFolderExpanded(folderPath);
  }

  function handleRootDragStart(e: DragEvent, objectId: string) {
    if (!e.dataTransfer) return;
    e.dataTransfer.setData(DND_MIME, objectId);
    e.dataTransfer.effectAllowed = "move";
  }

  function handleRootDragOver(e: DragEvent) {
    if (!hasFolderTree || !e.dataTransfer?.types.includes(DND_MIME)) return;
    e.preventDefault();
    e.dataTransfer.dropEffect = "move";
    isRootDragOver = true;
  }

  function handleRootDragLeave(e: DragEvent) {
    const current = e.currentTarget as HTMLElement;
    const next = e.relatedTarget as Node | null;
    if (next && current.contains(next)) return;
    isRootDragOver = false;
  }

  async function handleRootDrop(e: DragEvent) {
    isRootDragOver = false;
    const objectId = e.dataTransfer?.getData(DND_MIME);
    if (!objectId || !onMoveObjectToFolder) return;
    e.preventDefault();
    await onMoveObjectToFolder(objectId, "");
  }

  function handleFilePicked(e: Event) {
    const input = e.currentTarget as HTMLInputElement;
    const file = input.files?.[0];
    if (file) {
      void onImportMarkdown(file);
    }
    input.value = "";
  }

  async function pickNewObjectType(typeId: string) {
    showNewObjectMenu = false;
    await onCreateObject(typeId);
  }

  async function submitNewType(e: SubmitEvent) {
    e.preventDefault();
    const trimmed = newTypeName.trim();
    if (!trimmed || !spaceId || isCreatingType) return;
    isCreatingType = true;
    try {
      const created = await onCreateType({
        space_id: spaceId,
        name: trimmed,
        layout: newTypeLayout,
        icon: "layers",
      });
      if (created) {
        newTypeName = "";
        newTypeLayout = "document";
        showNewTypeForm = false;
        showFilterMenu = false;
        onOpenCollection(created.id);
      }
    } finally {
      isCreatingType = false;
    }
  }
  function selectTypeFilter(typeId: string | null) {
    showFilterMenu = false;
    showNewTypeForm = false;
    if (onSetTypeFilter) {
      void onSetTypeFilter(typeId);
    } else {
      onOpenCollection(typeId);
    }
  }
</script>

<svelte:window
  onclick={() => {
    if (showNewObjectMenu) showNewObjectMenu = false;
    if (showFilterMenu) {
      showFilterMenu = false;
      showNewTypeForm = false;
    }
  }}
/>

<aside class="sidebar">
  <div class="space-block">
    <div class="space-title-row">
      <h2 class="space-name">{spaceName}</h2>

      <div class="space-quick-actions">
        {#if isLinkedSpace && onSyncSpace}
          <button
            type="button"
            class="header-icon-btn"
            class:spinning={isSyncingSpace}
            title="Auto-sync active — click to refresh folder from disk"
            aria-label="Refresh folder from disk"
            disabled={isSyncingSpace}
            onclick={() => onSyncSpace()}
          >
            <Icon name="refresh" size={14} />
          </button>
        {/if}

        {#if onCreateFolder}
          <button
            type="button"
            class="header-icon-btn"
            class:open={showNewFolderInput}
            title="New folder"
            aria-label="New folder"
            onclick={() => {
              showNewObjectMenu = false;
              showNewFolderInput = !showNewFolderInput;
              newFolderPath = "";
            }}
          >
            <Icon name="folder-plus" size={14} />
          </button>
        {/if}

        <input
          bind:this={fileInputEl}
          type="file"
          accept=".md,.markdown,.txt"
          class="hidden-file-input"
          onchange={handleFilePicked}
        />
        <button
          type="button"
          class="header-icon-btn"
          title="Import Markdown (.md)"
          aria-label="Import Markdown"
          onclick={() => fileInputEl?.click()}
        >
          <Icon name="upload" size={14} />
        </button>

        <button
          type="button"
          class="header-icon-btn"
          class:open={isCollectionActive}
          title="All Objects (Table / Kanban / List / Gallery)"
          aria-label="Open All Objects"
          onclick={() => onOpenCollection(activeTypeFilter)}
        >
          <Icon name="layers" size={14} />
        </button>

        <!-- svelte-ignore a11y_click_events_have_key_events -->
        <!-- svelte-ignore a11y_no_static_element_interactions -->
        <div class="filter-anchor" onclick={(e) => e.stopPropagation()}>
          <button
            type="button"
            class="header-icon-btn"
            class:open={showFilterMenu}
            class:filter-active={activeTypeFilter !== null}
            title={activeFilterType ? `Filtered by ${activeFilterType.name}` : "Filter by type"}
            aria-label="Filter by type"
            aria-expanded={showFilterMenu}
            onclick={() => {
              showNewObjectMenu = false;
              showNewFolderInput = false;
              showFilterMenu = !showFilterMenu;
              if (!showFilterMenu) showNewTypeForm = false;
            }}
          >
            <Icon name="filter" size={14} />
            {#if activeTypeFilter !== null}
              <span class="filter-dot"></span>
            {/if}
          </button>

          {#if showFilterMenu}
            <div class="filter-popover" role="menu">
              <div class="filter-popover-header">Filter by type</div>

              <button
                type="button"
                class="filter-option"
                class:selected={activeTypeFilter === null}
                role="menuitem"
                onclick={() => selectTypeFilter(null)}
              >
                <Icon name="layers" size={13} color="#9b9b9b" />
                <span class="filter-option-label">All Objects</span>
                <span class="filter-option-count">{objects.length}</span>
                {#if activeTypeFilter === null}
                  <span class="filter-check"><Icon name="check" size={12} color="var(--text-primary)" /></span>
                {/if}
              </button>

              {#each objectTypes as typeItem (typeItem.id)}
                <button
                  type="button"
                  class="filter-option"
                  class:selected={activeTypeFilter === typeItem.id}
                  role="menuitem"
                  onclick={() => selectTypeFilter(typeItem.id)}
                >
                  <Icon
                    name={iconNameForTypeKey(typeItem.key)}
                    size={13}
                    color={typeColorForKey(typeItem.key)}
                  />
                  <span class="filter-option-label">{typeItem.name}s</span>
                  <span class="filter-option-count">{typeCounts.get(typeItem.id) ?? 0}</span>
                  {#if activeTypeFilter === typeItem.id}
                    <span class="filter-check"><Icon name="check" size={12} color="var(--text-primary)" /></span>
                  {/if}
                </button>
              {/each}

              <div class="filter-divider"></div>

              {#if showNewTypeForm}
                <form class="new-type-form" onsubmit={submitNewType}>
                  <input
                    use:focusOnMount
                    class="form-input"
                    type="text"
                    placeholder="Type name (e.g. Project)"
                    bind:value={newTypeName}
                    required
                    onkeydown={(e) => {
                      if (e.key === "Escape") {
                        showNewTypeForm = false;
                        newTypeName = "";
                      }
                    }}
                  />
                  <select class="form-input" bind:value={newTypeLayout}>
                    <option value="document">Document layout</option>
                    <option value="note">Note layout</option>
                    <option value="task">Task layout</option>
                    <option value="card">Card layout</option>
                  </select>
                  <div class="new-type-actions">
                    <button
                      type="button"
                      class="cancel-type-btn"
                      onclick={() => {
                        showNewTypeForm = false;
                        newTypeName = "";
                      }}
                    >
                      Cancel
                    </button>
                    <button
                      type="submit"
                      class="submit-type-btn"
                      disabled={isCreatingType || !newTypeName.trim()}
                    >
                      {isCreatingType ? "Creating..." : "Create"}
                    </button>
                  </div>
                </form>
              {:else}
                <button
                  type="button"
                  class="filter-option new-type-trigger"
                  onclick={() => (showNewTypeForm = true)}
                >
                  <Icon name="plus" size={13} color="var(--text-muted)" />
                  <span class="filter-option-label">New custom type</span>
                </button>
              {/if}
            </div>
          {/if}
        </div>

        <button
          type="button"
          class="header-icon-btn"
          title="Archive"
          aria-label="Archive"
          onclick={onOpenArchive}
        >
          <Icon name="archive" size={14} />
        </button>
      </div>
    </div>

    {#if activeFilterType}
      <div class="active-filter-bar" transition:slide={{ duration: 120, easing: cubicOut }}>
        <span class="active-filter-chip">
          <Icon
            name={iconNameForTypeKey(activeFilterType.key)}
            size={12}
            color={typeColorForKey(activeFilterType.key)}
          />
          <span class="active-filter-text">{activeFilterType.name}s</span>
          <button
            type="button"
            class="active-filter-clear"
            title="Clear type filter"
            aria-label="Clear type filter"
            onclick={() => selectTypeFilter(null)}
          >
            <Icon name="x" size={11} />
          </button>
        </span>
      </div>
    {/if}

    {#if showNewFolderInput && onCreateFolder}
      <form
        class="new-folder-form"
        onsubmit={submitNewFolder}
        transition:slide={{ duration: 140, easing: cubicOut }}
      >
        <Icon name="folder-plus" size={13} color="#c9a25e" />
        <input
          use:focusOnMount
          type="text"
          class="form-input"
          placeholder="Folder path (e.g. Docs/Specs)"
          bind:value={newFolderPath}
          onkeydown={(e) => {
            if (e.key === "Escape") {
              showNewFolderInput = false;
              newFolderPath = "";
            }
          }}
        />
      </form>
    {/if}
  </div>

  <div class="sidebar-scroll">
    {#if hasFolderTree}
      <div class="folder-tree-wrap">
        {#each folderTree.rootFolders as node (node.path)}
          <FolderTreeNode
            {node}
            {expandedPaths}
            {selectedObjectId}
            {typeMap}
            {defaultCreateTypeId}
            onToggleFolder={toggleFolder}
            {onSelectObject}
            onCreateObjectInFolder={(tid, fp) => onCreateObject(tid, fp)}
            onCreateSubfolder={handleCreateSubfolder}
            onRenameFolder={handleRenameFolder}
            onDeleteFolder={handleDeleteFolder}
            onMoveObjectToFolder={handleMoveObjectToFolder}
            {isLinkedSpace}
            {onCopyRelativePath}
            {onExportMarkdown}
            {onArchiveObject}
            {onDeleteObject}
          />
        {/each}

        <!-- svelte-ignore a11y_no_static_element_interactions -->
        <div
          class="root-drop-zone"
          class:drag-over={isRootDragOver}
          ondragover={handleRootDragOver}
          ondragleave={handleRootDragLeave}
          ondrop={handleRootDrop}
        >
          {#if folderTree.rootObjects.length > 0}
            {#each folderTree.rootObjects as obj (obj.id)}
              {@const objType = typeMap.get(obj.type_id)}
              {@const emoji = displayObjectEmoji(obj.icon)}
              <div
                class="sidebar-obj-row"
                class:active={obj.id === selectedObjectId}
                draggable="true"
                role="listitem"
                ondragstart={(e) => handleRootDragStart(e, obj.id)}
              >
                <button
                  type="button"
                  class="tree-root-file"
                  class:active={obj.id === selectedObjectId}
                  title={obj.title || "Untitled"}
                  onclick={() => onSelectObject(obj.id)}
                >
                  <span class="mini-icon">
                    {#if emoji}
                      {emoji}
                    {:else}
                      <Icon
                        name={iconNameForTypeKey(objType?.key)}
                        size={13}
                        color={typeColorForKey(objType?.key)}
                      />
                    {/if}
                  </span>
                  <span class="item-text">{obj.title || "Untitled"}</span>
                </button>
                <span class="row-more-slot">
                  <ObjectMoreMenu
                    objectId={obj.id}
                    fileRelPath={obj.file_rel_path}
                    {isLinkedSpace}
                    {onCopyRelativePath}
                    {onExportMarkdown}
                    {onArchiveObject}
                    {onDeleteObject}
                  />
                </span>
              </div>
            {/each}
          {:else if isRootDragOver}
            <div class="root-drop-hint">Drop here to move to root</div>
          {/if}
        </div>
      </div>
    {:else if featuredObjects.length > 0}
      <div class="cards-stack">
        {#each featuredObjects as obj (obj.id)}
          {@const objType = typeMap.get(obj.type_id)}
          {@const emoji = displayObjectEmoji(obj.icon)}
          <div
            class="sidebar-obj-row card-row"
            class:active={obj.id === selectedObjectId}
          >
            <button
              type="button"
              class="object-card"
              class:active={obj.id === selectedObjectId}
              onclick={() => onSelectObject(obj.id)}
            >
              <span class="card-icon">
                {#if emoji}
                  {emoji}
                {:else}
                  <Icon
                    name={iconNameForTypeKey(objType?.key)}
                    size={15}
                    color={typeColorForKey(objType?.key)}
                  />
                {/if}
              </span>
              <span class="card-title">{obj.title || "Untitled"}</span>
            </button>
            <span class="row-more-slot">
              <ObjectMoreMenu
                objectId={obj.id}
                fileRelPath={obj.file_rel_path}
                {isLinkedSpace}
                {onCopyRelativePath}
                {onExportMarkdown}
                {onArchiveObject}
                {onDeleteObject}
              />
            </span>
          </div>
        {/each}
      </div>
    {:else}
      <button
        type="button"
        class="empty-new-card"
        onclick={() => {
          const targetTypeId = activeTypeFilter ?? objectTypes[0]?.id;
          if (targetTypeId) onCreateObject(targetTypeId);
        }}
      >
        <Icon name="plus" size={14} />
        <span>
          {activeFilterType
            ? `Create your first ${activeFilterType.name.toLowerCase()}`
            : "Create your first object"}
        </span>
      </button>
    {/if}
  </div>

  {#if availableUpdateVersion && onOpenUpdate}
    <div class="sidebar-update">
      <button
        type="button"
        class="sidebar-update-btn"
        title={`Update available: v${availableUpdateVersion} — open GitHub Releases to download`}
        aria-label={`Update available: version ${availableUpdateVersion}. Open release page.`}
        onclick={() => onOpenUpdate()}
      >
        <span class="sidebar-update-icon" aria-hidden="true">
          <Icon name="download" size={14} />
        </span>
        <span class="sidebar-update-text">
          <span class="sidebar-update-label">Update available</span>
          <span class="sidebar-update-version">v{availableUpdateVersion}</span>
        </span>
        <span class="sidebar-update-arrow" aria-hidden="true">
          <Icon name="chevron-right" size={13} />
        </span>
      </button>
    </div>
  {/if}
</aside>

<style>
  .sidebar {
    width: 248px;
    flex-shrink: 0;
    background: transparent;
    display: flex;
    flex-direction: column;
    padding: 10px 4px 6px 4px;
    gap: 14px;
    overflow: hidden;
  }

  .hidden-file-input {
    display: none;
  }

  .space-block {
    padding: 2px 4px 0;
  }

  .space-title-row {
    display: flex;
    flex-direction: column;
    align-items: stretch;
    gap: 6px;
  }

  .space-name {
    margin: 0;
    padding: 0 2px;
    font-size: 16px;
    font-weight: 700;
    letter-spacing: -0.015em;
    color: var(--text-primary);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .space-quick-actions {
    position: relative;
    display: flex;
    align-items: center;
    gap: 4px;
    flex-shrink: 0;
    margin-left: -4px;
  }

  .header-icon-btn {
    position: relative;
    width: 28px;
    height: 28px;
    border-radius: 7px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    color: var(--text-secondary);
  }

  .header-icon-btn.filter-active {
    color: var(--text-primary);
    background: rgba(var(--ink-rgb), 0.07);
  }

  .filter-dot {
    position: absolute;
    top: 5px;
    right: 5px;
    width: 5px;
    height: 5px;
    border-radius: 999px;
    background: var(--accent-blue, #60a5fa);
  }

  .filter-anchor {
    display: inline-flex;
  }

  .filter-popover {
    position: absolute;
    top: calc(100% + 6px);
    left: 4px;
    width: 224px;
    padding: 5px;
    border-radius: 10px;
    background: var(--bg-card);
    border: 1px solid var(--border-strong);
    box-shadow: 0 12px 32px rgba(0, 0, 0, 0.48);
    display: flex;
    flex-direction: column;
    gap: 1px;
    z-index: 40;
  }

  .filter-popover-header {
    padding: 4px 8px 5px;
    font-size: 11px;
    font-weight: 600;
    color: var(--text-muted);
    letter-spacing: 0.02em;
  }

  .filter-option {
    display: flex;
    align-items: center;
    gap: 8px;
    width: 100%;
    padding: 6px 8px;
    border-radius: 7px;
    color: var(--text-secondary);
    font-size: 13px;
    text-align: left;
  }

  .filter-option:hover {
    background: rgba(var(--ink-rgb), 0.06);
    color: var(--text-primary);
  }

  .filter-option.selected {
    background: rgba(var(--ink-rgb), 0.085);
    color: var(--text-primary);
    font-weight: 500;
  }

  .filter-option-label {
    flex: 1 1 auto;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .filter-option-count {
    font-size: 11px;
    color: var(--text-muted);
    font-variant-numeric: tabular-nums;
  }

  .filter-check {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
  }

  .filter-divider {
    height: 1px;
    background: var(--border-subtle);
    margin: 4px 2px;
  }

  .filter-option.new-type-trigger {
    color: var(--text-muted);
    font-size: 12px;
  }

  .active-filter-bar {
    margin-top: 8px;
    display: flex;
    align-items: center;
  }

  .active-filter-chip {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    padding: 3px 6px 3px 8px;
    border-radius: 999px;
    background: rgba(var(--ink-rgb), 0.07);
    border: 1px solid var(--border-subtle);
    font-size: 12px;
    font-weight: 500;
    color: var(--text-primary);
  }

  .active-filter-text {
    line-height: 1;
  }

  .active-filter-clear {
    width: 16px;
    height: 16px;
    border-radius: 999px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    color: var(--text-muted);
  }

  .active-filter-clear:hover {
    background: rgba(var(--ink-rgb), 0.12);
    color: var(--text-primary);
  }

  .header-icon-btn:hover,
  .header-icon-btn.open {
    background: rgba(var(--ink-rgb), 0.08);
    color: var(--text-primary);
  }

  .header-icon-btn.spinning :global(svg) {
    animation: spinOnce 0.8s linear infinite;
  }

  @keyframes spinOnce {
    from {
      transform: rotate(0deg);
    }
    to {
      transform: rotate(360deg);
    }
  }

  .new-folder-form {
    margin-top: 8px;
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 4px 6px;
    border-radius: 8px;
    background: var(--bg-card);
    border: 1px solid var(--border-strong);
  }

  .new-folder-form .form-input {
    border: none;
    background: transparent;
    padding: 2px 2px;
  }

  .folder-tree-wrap {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .root-drop-zone {
    display: flex;
    flex-direction: column;
    gap: 1px;
    margin-top: 2px;
    min-height: 10px;
    border-radius: 7px;
    transition: background-color 110ms ease, box-shadow 110ms ease;
  }

  .root-drop-zone.drag-over {
    background: rgba(59, 130, 246, 0.14);
    box-shadow: inset 0 0 0 1px rgba(96, 165, 250, 0.5);
    padding: 2px;
  }

  .root-drop-hint {
    padding: 4px 8px;
    font-size: 11px;
    color: #93c5fd;
  }

  .sidebar-obj-row {
    display: flex;
    align-items: center;
    border-radius: 7px;
    padding-right: 4px;
    min-width: 0;
  }

  .sidebar-obj-row:hover {
    background: rgba(var(--ink-rgb), 0.045);
  }

  .sidebar-obj-row.active {
    background: rgba(var(--ink-rgb), 0.08);
  }

  .sidebar-obj-row:hover :global(.obj-more-btn),
  .sidebar-obj-row.active :global(.obj-more-btn) {
    opacity: 1;
  }

  .sidebar-obj-row.card-row {
    border-radius: 10px;
    padding-right: 6px;
  }

  .row-more-slot {
    display: inline-flex;
    align-items: center;
    flex-shrink: 0;
  }

  .sidebar-obj-row .tree-root-file,
  .sidebar-obj-row .object-card {
    flex: 1 1 auto;
    min-width: 0;
    background: transparent;
  }

  .sidebar-obj-row .tree-root-file:hover,
  .sidebar-obj-row .tree-root-file.active,
  .sidebar-obj-row .object-card:hover,
  .sidebar-obj-row .object-card.active {
    background: transparent;
  }

  .tree-root-file {
    display: flex;
    align-items: center;
    gap: 7px;
    width: 100%;
    padding: 5px 8px 5px 10px;
    border-radius: 7px;
    color: var(--text-secondary);
    font-size: 14px;
    text-align: left;
    transition: background-color 110ms ease, color 110ms ease;
  }

  .tree-root-file:hover {
    background: rgba(var(--ink-rgb), 0.05);
    color: var(--text-primary);
  }

  .tree-root-file.active {
    background: var(--bg-surface-hover);
    color: var(--text-primary);
    font-weight: 500;
  }

  .sidebar-scroll {
    flex: 1;
    overflow-y: auto;
    overscroll-behavior: none;
    display: flex;
    flex-direction: column;
    gap: 16px;
    padding-right: 2px;
  }

  .sidebar-update {
    flex-shrink: 0;
    padding: 2px 2px 0;
  }

  .sidebar-update-btn {
    width: 100%;
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 8px 10px;
    border-radius: 9px;
    border: 1px solid rgba(74, 222, 128, 0.32);
    background: rgba(74, 222, 128, 0.1);
    color: var(--text-primary);
    text-align: left;
    transition: background 120ms ease, border-color 120ms ease, transform 120ms ease;
  }

  .sidebar-update-btn:hover {
    background: rgba(74, 222, 128, 0.18);
    border-color: rgba(74, 222, 128, 0.5);
  }

  .sidebar-update-btn:active {
    transform: translateY(1px);
  }

  .sidebar-update-btn:focus-visible {
    outline: 2px solid var(--accent-green);
    outline-offset: 1px;
  }

  .sidebar-update-icon {
    width: 24px;
    height: 24px;
    border-radius: 7px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
    background: rgba(74, 222, 128, 0.18);
    color: var(--accent-green);
  }

  .sidebar-update-text {
    flex: 1 1 auto;
    min-width: 0;
    display: flex;
    flex-direction: column;
    line-height: 1.25;
  }

  .sidebar-update-label {
    font-size: 12px;
    font-weight: 600;
    color: var(--text-primary);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .sidebar-update-version {
    font-size: 11px;
    font-weight: 500;
    color: var(--accent-green);
    font-variant-numeric: tabular-nums;
  }

  .sidebar-update-arrow {
    display: inline-flex;
    flex-shrink: 0;
    color: var(--text-secondary);
  }

  .cards-stack {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .object-card {
    display: flex;
    align-items: center;
    gap: 9px;
    width: 100%;
    padding: 9px 11px;
    border-radius: 9px;
    background: var(--bg-card);
    color: var(--text-primary);
    text-align: left;
    border: none;
    transition: background 120ms ease;
  }

  .object-card:hover {
    background: var(--bg-surface-hover);
  }

  .object-card.active {
    background: var(--bg-surface-hover);
  }

  .card-icon {
    width: 18px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    font-size: 14px;
    flex-shrink: 0;
  }

  .card-title {
    font-size: 14px;
    font-weight: 500;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .empty-new-card {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 7px;
    padding: 10px 12px;
    border-radius: 9px;
    background: var(--bg-card);
    border: 1px dashed var(--border-strong);
    color: var(--text-secondary);
    font-size: 12px;
  }

  .empty-new-card:hover {
    color: var(--text-primary);
    background: var(--bg-surface-hover);
  }

  .mini-icon {
    width: 16px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    font-size: 13px;
    flex-shrink: 0;
  }

  .item-text {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .new-type-form {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 6px;
    border-radius: 7px;
    background: rgba(var(--ink-rgb), 0.03);
    border: 1px solid var(--border-subtle);
  }

  .new-type-actions {
    display: flex;
    align-items: center;
    justify-content: flex-end;
    gap: 6px;
  }

  .cancel-type-btn {
    padding: 4px 8px;
    border-radius: var(--radius-sm);
    font-size: 12px;
    color: var(--text-muted);
  }

  .cancel-type-btn:hover {
    color: var(--text-primary);
    background: rgba(var(--ink-rgb), 0.06);
  }

  .form-input {
    width: 100%;
    padding: 5px 8px;
    border-radius: var(--radius-sm);
    border: 1px solid var(--border-subtle);
    background: var(--bg-canvas);
    color: var(--text-primary);
    font: inherit;
    font-size: 12px;
    outline: none;
  }

  .form-input:focus {
    border-color: var(--border-strong);
  }

  .submit-type-btn {
    padding: 4px 10px;
    border-radius: var(--radius-sm);
    background: var(--text-primary);
    color: #141414;
    font-weight: 600;
    font-size: 12px;
  }

  .submit-type-btn:disabled {
    opacity: 0.45;
    cursor: not-allowed;
  }
</style>
