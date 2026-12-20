<script lang="ts">
  import { onDestroy } from "svelte";
  import { slide } from "svelte/transition";
  import { cubicOut } from "svelte/easing";
  import Icon, { iconNameForTypeKey } from "./Icon.svelte";
  import ObjectMoreMenu from "./ObjectMoreMenu.svelte";
  import Self from "./FolderTreeNode.svelte";
  import {
    displayObjectEmoji,
    parentFolderPath,
    typeColorForKey,
    type FolderTreeNode,
    type ObjectType,
  } from "$lib/workspace";

  interface Props {
    node: FolderTreeNode;
    depth?: number;
    expandedPaths: Set<string>;
    selectedObjectId: string | null;
    typeMap: Map<string, ObjectType>;
    defaultCreateTypeId: string | null;
    onToggleFolder: (path: string) => void;
    onSelectObject: (objectId: string) => void;
    onCreateObjectInFolder: (typeId: string, folderPath: string) => void | Promise<void>;
    onCreateSubfolder: (parentPath: string, name: string) => Promise<boolean>;
    onRenameFolder: (oldPath: string, newPath: string) => Promise<boolean>;
    onDeleteFolder: (path: string) => Promise<void>;
    onMoveObjectToFolder: (objectId: string, folderPath: string) => Promise<void>;
    isLinkedSpace?: boolean;
    onCopyRelativePath?: (objectId: string) => void | Promise<void>;
    onExportMarkdown?: (objectId: string) => void | Promise<void>;
    onArchiveObject?: (objectId: string) => void | Promise<void>;
    onDeleteObject?: (objectId: string) => void | Promise<void>;
  }

  let {
    node,
    depth = 0,
    expandedPaths,
    selectedObjectId,
    typeMap,
    defaultCreateTypeId,
    onToggleFolder,
    onSelectObject,
    onCreateObjectInFolder,
    onCreateSubfolder,
    onRenameFolder,
    onDeleteFolder,
    onMoveObjectToFolder,
    isLinkedSpace = false,
    onCopyRelativePath,
    onExportMarkdown,
    onArchiveObject,
    onDeleteObject,
  }: Props = $props();

  const DND_MIME = "text/x-karsabase-object-id";

  let isExpanded = $derived(expandedPaths.has(node.path.toLowerCase()));
  let isDragOver = $state(false);
  let showSubfolderInput = $state(false);
  let subfolderName = $state("");
  let isRenaming = $state(false);
  let renameDraft = $state("");
  let confirmDelete = $state(false);
  let deleteArmTimer: ReturnType<typeof setTimeout> | null = null;

  function focusOnMount(el: HTMLInputElement) {
    queueMicrotask(() => {
      el.focus();
      el.select();
    });
  }

  function disarmDelete() {
    confirmDelete = false;
    if (deleteArmTimer) {
      clearTimeout(deleteArmTimer);
      deleteArmTimer = null;
    }
  }

  onDestroy(() => {
    if (deleteArmTimer) clearTimeout(deleteArmTimer);
  });

  async function handleDeleteClick() {
    if (!confirmDelete) {
      confirmDelete = true;
      if (deleteArmTimer) clearTimeout(deleteArmTimer);
      deleteArmTimer = setTimeout(() => {
        confirmDelete = false;
        deleteArmTimer = null;
      }, 2800);
      return;
    }
    disarmDelete();
    await onDeleteFolder(node.path);
  }

  async function submitSubfolder(e: SubmitEvent) {
    e.preventDefault();
    const trimmed = subfolderName.trim();
    if (!trimmed) return;
    const ok = await onCreateSubfolder(node.path, trimmed);
    if (ok) {
      subfolderName = "";
      showSubfolderInput = false;
    }
  }

  async function submitRename(e: SubmitEvent) {
    e.preventDefault();
    const trimmed = renameDraft.trim().replace(/[\\/]+/g, " ");
    if (!trimmed || trimmed === node.name) {
      isRenaming = false;
      return;
    }
    const parent = parentFolderPath(node.path);
    const nextPath = parent ? `${parent}/${trimmed}` : trimmed;
    const ok = await onRenameFolder(node.path, nextPath);
    if (ok) {
      isRenaming = false;
    }
  }

  function handleDragOver(e: DragEvent) {
    if (!e.dataTransfer?.types.includes(DND_MIME)) return;
    e.preventDefault();
    e.dataTransfer.dropEffect = "move";
    isDragOver = true;
  }

  function handleDragLeave(e: DragEvent) {
    const current = e.currentTarget as HTMLElement;
    const next = e.relatedTarget as Node | null;
    if (next && current.contains(next)) return;
    isDragOver = false;
  }

  async function handleDrop(e: DragEvent) {
    isDragOver = false;
    const objectId = e.dataTransfer?.getData(DND_MIME);
    if (!objectId) return;
    e.preventDefault();
    await onMoveObjectToFolder(objectId, node.path);
  }

  function handleObjectDragStart(e: DragEvent, objectId: string) {
    if (!e.dataTransfer) return;
    e.dataTransfer.setData(DND_MIME, objectId);
    e.dataTransfer.effectAllowed = "move";
  }

  let folderIndent = $derived(6 + depth * 12);
  let childIndent = $derived(22 + depth * 12);
</script>

<div class="tree-branch">
  <div
    class="folder-row"
    class:drag-over={isDragOver}
    style={`padding-left: ${folderIndent}px`}
    role="group"
    ondragover={handleDragOver}
    ondragleave={handleDragLeave}
    ondrop={handleDrop}
  >
    {#if isRenaming}
      <form class="inline-form" onsubmit={submitRename}>
        <Icon name={isExpanded ? "folder-open" : "folder"} size={14} color="#c9a25e" />
        <input
          use:focusOnMount
          type="text"
          class="inline-input"
          bind:value={renameDraft}
          onkeydown={(e) => {
            if (e.key === "Escape") isRenaming = false;
          }}
          onblur={() => {
            isRenaming = false;
          }}
        />
      </form>
    {:else}
      <button
        type="button"
        class="folder-toggle"
        title={node.path}
        aria-expanded={isExpanded}
        onclick={() => onToggleFolder(node.path)}
      >
        <span class="chevron" class:expanded={isExpanded}>
          <Icon name="chevron-right" size={11} color="var(--text-muted)" />
        </span>
        <span class="folder-icon">
          <Icon name={isExpanded ? "folder-open" : "folder"} size={14} color="#c9a25e" />
        </span>
        <span class="folder-name">{node.name}</span>
      </button>

      <div class="folder-meta-actions">
        <span class="folder-count">{node.objectCount}</span>
        <div class="folder-actions">
          {#if defaultCreateTypeId}
            <button
              type="button"
              class="mini-action-btn"
              title="New object in folder"
              onclick={() => {
                if (!isExpanded) onToggleFolder(node.path);
                void onCreateObjectInFolder(defaultCreateTypeId, node.path);
              }}
            >
              <Icon name="plus" size={12} />
            </button>
          {/if}
          <button
            type="button"
            class="mini-action-btn"
            title="New subfolder"
            onclick={() => {
              if (!isExpanded) onToggleFolder(node.path);
              subfolderName = "";
              showSubfolderInput = true;
            }}
          >
            <Icon name="folder-plus" size={12} />
          </button>
          <button
            type="button"
            class="mini-action-btn"
            title="Rename folder"
            onclick={() => {
              renameDraft = node.name;
              isRenaming = true;
            }}
          >
            <Icon name="edit" size={11} />
          </button>
          <button
            type="button"
            class="mini-action-btn"
            class:danger-armed={confirmDelete}
            title={confirmDelete ? "Click again to remove folder (keeps files)" : "Remove folder"}
            onclick={handleDeleteClick}
          >
            <Icon name="trash" size={11} color={confirmDelete ? "#fca5a5" : undefined} />
          </button>
        </div>
      </div>
    {/if}
  </div>

  {#if showSubfolderInput}
    <form
      class="subfolder-form"
      style={`padding-left: ${childIndent}px`}
      onsubmit={submitSubfolder}
      transition:slide={{ duration: 120, easing: cubicOut }}
    >
      <Icon name="folder-plus" size={13} color="#c9a25e" />
      <input
        use:focusOnMount
        type="text"
        class="inline-input"
        placeholder="Subfolder name..."
        bind:value={subfolderName}
        onkeydown={(e) => {
          if (e.key === "Escape") {
            showSubfolderInput = false;
            subfolderName = "";
          }
        }}
        onblur={() => {
          if (!subfolderName.trim()) showSubfolderInput = false;
        }}
      />
    </form>
  {/if}

  {#if isExpanded}
    <div
      class="tree-children"
      transition:slide={{ duration: 140, easing: cubicOut }}
    >
      {#each node.children as child (child.path)}
        <Self
          node={child}
          depth={depth + 1}
          {expandedPaths}
          {selectedObjectId}
          {typeMap}
          {defaultCreateTypeId}
          {onToggleFolder}
          {onSelectObject}
          {onCreateObjectInFolder}
          {onCreateSubfolder}
          {onRenameFolder}
          {onDeleteFolder}
          {onMoveObjectToFolder}
          {isLinkedSpace}
          {onCopyRelativePath}
          {onExportMarkdown}
          {onArchiveObject}
          {onDeleteObject}
        />
      {/each}

      {#each node.objects as obj (obj.id)}
        {@const objType = typeMap.get(obj.type_id)}
        {@const emoji = displayObjectEmoji(obj.icon)}
        <div
          class="tree-file-row"
          class:active={obj.id === selectedObjectId}
          draggable="true"
          role="listitem"
          ondragstart={(e) => handleObjectDragStart(e, obj.id)}
        >
          <button
            type="button"
            class="tree-file"
            class:active={obj.id === selectedObjectId}
            style={`padding-left: ${childIndent}px`}
            title={obj.title || "Untitled"}
            onclick={() => onSelectObject(obj.id)}
          >
            <span class="file-icon">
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
            <span class="file-title">{obj.title || "Untitled"}</span>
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

      {#if node.children.length === 0 && node.objects.length === 0}
        <div class="empty-folder" style={`padding-left: ${childIndent}px`}>
          Empty folder
        </div>
      {/if}
    </div>
  {/if}
</div>

<style>
  .tree-branch {
    display: flex;
    flex-direction: column;
    gap: 1px;
  }

  .folder-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 4px;
    padding-right: 4px;
    border-radius: 7px;
    min-height: 28px;
    transition: background-color 110ms ease, box-shadow 110ms ease;
  }

  .folder-row:hover {
    background: rgba(var(--ink-rgb), 0.045);
  }

  .folder-row.drag-over {
    background: rgba(59, 130, 246, 0.16);
    box-shadow: inset 0 0 0 1px rgba(96, 165, 250, 0.55);
  }

  .folder-toggle {
    flex: 1;
    min-width: 0;
    display: flex;
    align-items: center;
    gap: 5px;
    padding: 4px 2px;
    color: var(--text-primary);
    font-size: 14px;
    font-weight: 500;
    text-align: left;
  }

  .chevron {
    width: 12px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
    transition: transform 140ms ease;
  }

  .chevron.expanded {
    transform: rotate(90deg);
  }

  .folder-icon {
    width: 15px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
  }

  .folder-name {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .folder-meta-actions {
    position: relative;
    display: inline-flex;
    align-items: center;
    flex-shrink: 0;
  }

  .folder-count {
    font-size: 11px;
    color: var(--text-muted);
    padding: 0 5px;
    font-variant-numeric: tabular-nums;
  }

  .folder-actions {
    display: none;
    align-items: center;
    gap: 1px;
  }

  .folder-row:hover .folder-count,
  .folder-row:focus-within .folder-count {
    display: none;
  }

  .folder-row:hover .folder-actions,
  .folder-row:focus-within .folder-actions {
    display: inline-flex;
  }

  .mini-action-btn {
    width: 20px;
    height: 20px;
    border-radius: 4px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    color: var(--text-muted);
  }

  .mini-action-btn:hover {
    background: rgba(var(--ink-rgb), 0.1);
    color: var(--text-primary);
  }

  .mini-action-btn.danger-armed {
    background: rgba(239, 68, 68, 0.25);
    color: #fecaca;
  }

  .inline-form,
  .subfolder-form {
    display: flex;
    align-items: center;
    gap: 6px;
    width: 100%;
    padding: 3px 4px 3px 2px;
  }

  .inline-input {
    flex: 1;
    min-width: 0;
    padding: 3px 7px;
    border-radius: 5px;
    border: 1px solid var(--accent-blue);
    background: var(--bg-canvas);
    color: var(--text-primary);
    font: inherit;
    font-size: 12px;
    outline: none;
  }

  .tree-children {
    display: flex;
    flex-direction: column;
    gap: 1px;
  }

  .tree-file-row {
    display: flex;
    align-items: center;
    border-radius: 7px;
    padding-right: 4px;
    min-width: 0;
  }

  .tree-file-row:hover {
    background: rgba(var(--ink-rgb), 0.045);
  }

  .tree-file-row.active {
    background: rgba(var(--ink-rgb), 0.08);
  }

  .tree-file-row:hover :global(.obj-more-btn),
  .tree-file-row.active :global(.obj-more-btn) {
    opacity: 1;
  }

  .row-more-slot {
    display: inline-flex;
    align-items: center;
    flex-shrink: 0;
  }

  .tree-file-row .tree-file {
    flex: 1 1 auto;
    min-width: 0;
    background: transparent;
  }

  .tree-file-row .tree-file:hover,
  .tree-file-row .tree-file.active {
    background: transparent;
  }

  .tree-file {
    display: flex;
    align-items: center;
    gap: 7px;
    width: 100%;
    padding: 5px 8px 5px 22px;
    border-radius: 7px;
    color: var(--text-secondary);
    font-size: 14px;
    text-align: left;
    transition: background-color 110ms ease, color 110ms ease;
  }

  .tree-file:hover {
    background: rgba(var(--ink-rgb), 0.05);
    color: var(--text-primary);
  }

  .tree-file.active {
    background: var(--bg-surface-hover);
    color: var(--text-primary);
    font-weight: 500;
  }

  .file-icon {
    width: 15px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    font-size: 13px;
    flex-shrink: 0;
  }

  .file-title {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .empty-folder {
    padding-top: 3px;
    padding-bottom: 4px;
    font-size: 11px;
    color: var(--text-muted);
    font-style: italic;
  }
</style>
