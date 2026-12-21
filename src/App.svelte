<script lang="ts">
  import { onDestroy, onMount, tick } from "svelte";
  import Icon, { iconNameForTypeKey } from "$lib/shared/Icon.svelte";
  import TitleBar, { type TitleBarTab } from "$lib/shared/TitleBar.svelte";
  import EditorTopbar from "$lib/features/workspace/EditorTopbar.svelte";
  import Sidebar from "$lib/features/sidebar/Sidebar.svelte";
  import InspectorPanel from "$lib/features/inspector/InspectorPanel.svelte";
  import BlockEditor from "$lib/features/editor/BlockEditor.svelte";
  import HeadingOutline, { type HeadingOutlineItem } from "$lib/shared/HeadingOutline.svelte";
  import BoardView from "$lib/features/board/BoardView.svelte";
  import CollectionView from "$lib/features/collection/CollectionView.svelte";
  import type { SettingsTab } from "$lib/features/settings/settingsTabs";
  import { initSettings } from "$lib/settings.svelte";
  import { pushToast, disposeToasts } from "$lib/stores/toasts.svelte";
  import { updateState, checkForAppUpdate, openUpdateReleaseUrl } from "$lib/stores/updateState.svelte";
  import { WorkspaceStore } from "$lib/stores/workspace.svelte";
  import { SyncController } from "$lib/stores/sync.svelte";
  import AppOverlays from "$lib/features/workspace/AppOverlays.svelte";
  import {
    parsePropertyValue,
    typeColorForKey,
    type PendingPairingView,
  } from "$lib/workspace";

  const workspace = new WorkspaceStore({
    beforeNavigate: () => flushPendingEdits(),
    closeMenus: () => closeMenus(),
    focusTitleInput: async () => {
      await tick();
      titleInputEl?.focus();
    },
  });

  let showAddTabMenu = $state(false);

  let showSidebar = $state(true);
  let showSpacesMenu = $state(false);
  let showInspector = $state(false);
  let showCommandPalette = $state(false);
  let showMoreMenu = $state(false);

  let showArchiveModal = $state(false);
  let showCreateSpaceModal = $state(false);
  let showSettingsModal = $state(false);
  let settingsInitialTab = $state<SettingsTab>("space");
  let incomingPairing = $state<PendingPairingView | null>(null);

  let titleInputEl = $state<HTMLInputElement | null>(null);
  let blockEditorRef = $state<{
    flush: () => Promise<void>;
    isDirty?: () => boolean;
    discardPending?: () => void;
    scrollToBlock?: (blockId: string) => void;
    getBlockElement?: (blockId: string) => HTMLElement | null;
    insertImageBlocks?: (
      items: Array<{ attachmentId: string; alt: string; fileName: string }>
    ) => void;
  } | null>(null);
  let editorScrollEl = $state<HTMLElement | null>(null);
  let pageHeadings = $state<HeadingOutlineItem[]>([]);
  let activeHeadingId = $state<string | null>(null);

  function updateActiveHeading() {
    if (!editorScrollEl || !blockEditorRef?.getBlockElement || pageHeadings.length === 0) {
      activeHeadingId = null;
      return;
    }
    const containerTop = editorScrollEl.getBoundingClientRect().top;
    const threshold = containerTop + 120;
    let current: string | null = pageHeadings[0]?.id ?? null;
    for (const h of pageHeadings) {
      const el = blockEditorRef.getBlockElement(h.id);
      if (!el) continue;
      const top = el.getBoundingClientRect().top;
      if (top <= threshold) {
        current = h.id;
      } else {
        break;
      }
    }
    activeHeadingId = current;
  }

  function handleHeadingsChange(next: HeadingOutlineItem[]) {
    pageHeadings = next;
    void tick().then(updateActiveHeading);
  }

  function handleSelectHeading(blockId: string) {
    activeHeadingId = blockId;
    blockEditorRef?.scrollToBlock?.(blockId);
  }

  $effect(() => {
    if (workspace.viewMode.kind !== "object" || workspace.isBoardObject || !workspace.activeObjectDetail) {
      pageHeadings = [];
      activeHeadingId = null;
    }
  });
  let confirmDelete = $state(false);

  let boardViewRef = $state<{ flush: () => Promise<void>; isDirty: () => boolean; reload: () => Promise<void> } | null>(null);

  const inlineMetaPills = $derived.by(() => {
    if (!workspace.activeObjectDetail || !workspace.snapshot) return [] as string[];
    const pills: string[] = [];
    for (const pv of workspace.activeObjectDetail.property_values) {
      const val = parsePropertyValue(pv.value_json);
      if (typeof val === "string" && val.trim()) {
        pills.push(val.trim());
      } else if (typeof val === "number") {
        pills.push(String(val));
      } else if (Array.isArray(val) && val.length > 0) {
        for (const item of val.slice(0, 2)) {
          if (typeof item === "string" && item.trim()) pills.push(item.trim());
        }
      }
      if (pills.length >= 4) break;
    }
    return pills;
  });

  const workspaceOffsetPx = $derived(8 + (showSidebar ? 256 : 0));

  const titleBarTabs = $derived.by((): TitleBarTab[] => {
    const types = workspace.snapshot?.object_types ?? [];
    const objs = workspace.snapshot?.objects ?? [];
    return workspace.openTabs.map((tab) => {
      if (tab.kind === "collection") {
        const type = tab.typeId ? types.find((t) => t.id === tab.typeId) ?? null : null;
        return {
          id: tab.id,
          title: type ? `${type.name}s` : "All Objects",
          emoji: null,
          iconName: iconNameForTypeKey(type?.key),
          iconColor: typeColorForKey(type?.key),
        };
      }
      const obj = objs.find((o) => o.id === tab.objectId);
      const type = obj ? types.find((t) => t.id === obj.type_id) ?? null : null;
      const liveTitle =
        tab.objectId === workspace.selectedObjectId ? workspace.titleDraft || obj?.title || "Untitled" : obj?.title || "Untitled";
      return {
        id: tab.id,
        title: liveTitle,
        emoji: null,
        iconName: iconNameForTypeKey(type?.key),
        iconColor: typeColorForKey(type?.key),
      };
    });
  });

  function closeMenus() {
    showMoreMenu = false;
    showAddTabMenu = false;
    showSpacesMenu = false;
    confirmDelete = false;
  }

  async function flushPendingEdits() {
    await workspace.flushPendingTitle();
    if (blockEditorRef && workspace.viewMode.kind === "object") {
      await blockEditorRef.flush();
    }
    if (boardViewRef && workspace.viewMode.kind === "object") {
      await boardViewRef.flush();
    }
  }

  const sync = new SyncController(workspace, {
    flushPendingEdits: () => flushPendingEdits(),
    isBlockDirty: () => Boolean(blockEditorRef?.isDirty?.()),
    discardBlockPending: () => blockEditorRef?.discardPending?.(),
    isBoardDirty: () => Boolean(boardViewRef?.isDirty?.()),
    reloadBoard: async () => {
      await boardViewRef?.reload?.();
    },
    onPairingRequested: (pairing) => {
      if (!showSettingsModal) {
        incomingPairing = pairing;
      }
    },
  });

  $effect(() => sync.watchActiveSpace());

  async function handleCopyRelativePathById(objectId: string) {
    const rel = workspace.snapshot?.objects.find((o) => o.id === objectId)?.file_rel_path;
    if (!rel) return;
    showMoreMenu = false;
    try {
      await navigator.clipboard.writeText(rel);
      pushToast(`Copied "${rel}"`, { tone: "success", durationMs: 2200 });
    } catch {
      workspace.showError(`Could not copy path: ${rel}`);
    }
  }

  async function handleCopyRelativePath() {
    if (!workspace.selectedObjectId) return;
    await handleCopyRelativePathById(workspace.selectedObjectId);
  }

  async function handleOpenArchive() {
    if (await workspace.loadArchivedItems()) {
      showArchiveModal = true;
    }
  }

  function handleGlobalKeydown(e: KeyboardEvent) {
    if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "k") {
      e.preventDefault();
      showSettingsModal = false;
      showAddTabMenu = false;
      showCommandPalette = !showCommandPalette;
    } else if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "t") {
      e.preventDefault();
      showCommandPalette = false;
      showSettingsModal = false;
      showAddTabMenu = !showAddTabMenu;
    } else if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "w") {
      if (workspace.activeTabId && workspace.openTabs.length > 1) {
        e.preventDefault();
        void workspace.handleCloseTab(workspace.activeTabId);
      }
    } else if ((e.ctrlKey || e.metaKey) && e.key === ",") {
      e.preventDefault();
      showCommandPalette = false;
      showArchiveModal = false;
      showAddTabMenu = false;
      showSettingsModal = !showSettingsModal;
    } else if (e.key === "Escape") {
      if (showSettingsModal) {
        showSettingsModal = false;
      }
      closeMenus();
    }
  }

  onMount(() => {
    window.addEventListener("keydown", handleGlobalKeydown);
    void initSettings();
    void checkForAppUpdate();
    void workspace.refreshSnapshot().catch((err) => workspace.showError(err));
    sync.start();
  });

  function openSettingsToTab(tab: SettingsTab) {
    settingsInitialTab = tab;
    if (tab === "local_api") {
      incomingPairing = null;
    }
    showSettingsModal = true;
  }

  onDestroy(() => {
    if (typeof window !== "undefined") {
      window.removeEventListener("keydown", handleGlobalKeydown);
    }
    sync.dispose();
    workspace.dispose();
    disposeToasts();
  });

  async function handleExportMarkdownById(objectId: string) {
    if (!workspace.snapshot?.objects.some((o) => o.id === objectId)) return;
    showMoreMenu = false;
    await workspace.handleExportMarkdownById(objectId);
  }

  async function handleExportMarkdown() {
    if (!workspace.activeObjectDetail) return;
    await handleExportMarkdownById(workspace.activeObjectDetail.object.id);
  }

  async function handleArchiveObjectById(id: string) {
    if (!workspace.snapshot) return;
    showMoreMenu = false;
    await workspace.handleArchiveObjectById(id);
  }

  async function handleDeleteObjectById(id: string) {
    if (!workspace.snapshot) return;
    showMoreMenu = false;
    confirmDelete = false;
    await workspace.handleDeleteObjectById(id);
  }

  async function handleArchiveCurrent() {
    if (!workspace.selectedObjectId) return;
    await handleArchiveObjectById(workspace.selectedObjectId);
  }

  async function handleDeleteCurrent() {
    if (!workspace.selectedObjectId || !workspace.snapshot) return;
    if (!confirmDelete) {
      confirmDelete = true;
      return;
    }
    await handleDeleteObjectById(workspace.selectedObjectId);
  }

  async function handleSaveProperty(propertyId: string, valueJson: string) {
    await workspace.handleSaveProperty(propertyId, valueJson);
  }
</script>

<div class="app-frame">
  <TitleBar
    canGoBack={workspace.canGoBack}
    canGoForward={workspace.canGoForward}
    {showSidebar}
    tabOffsetPx={workspaceOffsetPx}
    tabs={titleBarTabs}
    activeTabId={workspace.activeTabId}
    objectTypes={workspace.snapshot?.object_types ?? []}
    spaces={workspace.snapshot?.spaces ?? []}
    activeSpaceId={workspace.snapshot?.active_space_id ?? ""}
    addMenuOpen={showAddTabMenu}
    spacesMenuOpen={showSpacesMenu}
    onToggleSidebar={() => (showSidebar = !showSidebar)}
    onSelectSpace={(spaceId) => workspace.handleSwitchSpace(spaceId)}
    onCreateSpace={(input) => workspace.handleCreateSpace(input)}
    onOpenCreateSpaceModal={() => (showCreateSpaceModal = true)}
    onOpenLinkedFolder={(preferredName, preferredIcon) =>
      workspace.handleOpenLinkedFolder(preferredName, preferredIcon)}
    onImportSpaceFolder={(files, preferredName, preferredIcon) =>
      workspace.handleImportSpaceFromFolder(files, preferredName, preferredIcon)}
    onDeleteSpace={(spaceId) => workspace.handleDeleteSpace(spaceId)}
    onNavigateBack={() => workspace.navigateHistory(-1)}
    onNavigateForward={() => workspace.navigateHistory(1)}
    onOpenSearch={() => (showCommandPalette = true)}
    onOpenSettings={() => (showSettingsModal = true)}
    onSelectTab={(tabId) => workspace.handleSelectTab(tabId)}
    onCloseTab={(tabId) => workspace.handleCloseTab(tabId)}
    onCreateObject={(typeId) => workspace.handleCreateObject(typeId)}
    onOpenAllObjects={() => workspace.openCollection(null)}
    onSetAddMenuOpen={(open) => (showAddTabMenu = open)}
    onSetSpacesMenuOpen={(open) => (showSpacesMenu = open)}
  />

  <div class="shell">

  <div
    class="panel-slot sidebar-slot"
    class:closed={!showSidebar}
    aria-hidden={!showSidebar}
    inert={!showSidebar ? true : undefined}
  >
    <div class="panel-inner">
      <Sidebar
        spaceId={workspace.snapshot?.active_space_id ?? ""}
        spaceName={workspace.activeSpace?.name ?? "karsabase"}
        objectTypes={workspace.snapshot?.object_types ?? []}
        objects={workspace.snapshot?.objects ?? []}
        folders={workspace.snapshot?.folders ?? []}
        activeTypeFilter={workspace.activeTypeFilter}
        isCollectionActive={workspace.viewMode.kind === "collection"}
        selectedObjectId={workspace.viewMode.kind === "object" ? workspace.selectedObjectId : null}
        isLinkedSpace={workspace.isLinkedSpace}
        isSyncingSpace={workspace.isSyncingSpace}
        onSyncSpace={() => sync.handleSyncActiveSpace()}
        availableUpdateVersion={updateState.available?.available
          ? updateState.available.latest_version
          : null}
        onOpenUpdate={openUpdateReleaseUrl}
        onOpenCollection={(tid) => workspace.openCollection(tid)}
        onSetTypeFilter={(typeId) => workspace.handleSetTypeFilter(typeId)}
        onOpenArchive={handleOpenArchive}
        onOpenSettings={() => (showSettingsModal = true)}
        onImportMarkdown={(file) => workspace.handleImportMarkdown(file)}
        onSelectObject={(oid) => workspace.selectObject(oid)}
        onCreateObject={(tid, fp) => workspace.handleCreateObject(tid, undefined, fp)}
        onCreateFolder={(path) => workspace.handleCreateFolder(path)}
        onRenameFolder={(oldPath, newPath) => workspace.handleRenameFolder(oldPath, newPath)}
        onDeleteFolder={(path) => workspace.handleDeleteFolder(path)}
        onMoveObjectToFolder={(objectId, folderPath) => workspace.handleMoveObjectToFolder(objectId, folderPath)}
        onCopyRelativePath={handleCopyRelativePathById}
        onExportMarkdown={handleExportMarkdownById}
        onArchiveObject={handleArchiveObjectById}
        onDeleteObject={handleDeleteObjectById}
      />
    </div>
  </div>

  <main class="workspace">
    {#if workspace.saveStatus !== "idle" || (workspace.viewMode.kind === "object" && workspace.selectedObject)}
      <EditorTopbar
        isBoard={Boolean(workspace.activeObjectDetail && workspace.isBoardObject)}
        selectedObject={workspace.selectedObject}
        selectedType={workspace.selectedType}
        saveStatus={workspace.saveStatus}
        {showInspector}
        {showMoreMenu}
        isLinkedSpace={workspace.isLinkedSpace}
        {confirmDelete}
        titleDraft={workspace.titleDraft}
        bind:titleInputEl
        showObjectActions={workspace.viewMode.kind === "object" && Boolean(workspace.selectedObject)}
        onOpenCollection={() => workspace.openCollection(workspace.selectedType?.id ?? null)}
        onToggleInspector={() => (showInspector = !showInspector)}
        onToggleMore={() => {
          showMoreMenu = !showMoreMenu;
          confirmDelete = false;
        }}
        onTitleInput={(e) => workspace.handleTitleInput(e)}
        onTitleBlur={() => workspace.handleTitleBlur()}
        onTitleKeydown={(e) => workspace.handleTitleKeydown(e)}
        onCopyRelativePath={handleCopyRelativePath}
        onExportMarkdown={handleExportMarkdown}
        onArchiveCurrent={handleArchiveCurrent}
        onDeleteCurrent={handleDeleteCurrent}
      />
    {/if}

    {#if workspace.diskConflict && workspace.diskConflict.objectId === workspace.selectedObjectId}
      <div class="conflict-banner">
        <span class="conflict-msg">{workspace.diskConflict.message}</span>
        <div class="conflict-actions">
          <button type="button" class="conflict-btn primary" onclick={() => sync.handleReloadFromDisk()}>
            Reload from disk
          </button>
          {#if workspace.diskConflict.kind === "conflict" && workspace.diskConflict.pendingBlocks}
            <button type="button" class="conflict-btn warn" onclick={() => sync.handleOverwriteDisk()}>
              Overwrite disk
            </button>
          {/if}
          <button
            type="button"
            class="conflict-btn"
            aria-label="Dismiss notice"
            onclick={() => (workspace.diskConflict = null)}
          >
            <Icon name="x" size={13} />
          </button>
        </div>
      </div>
    {/if}

    {#if workspace.errorBanner}
      <div class="error-banner">
        <span>{workspace.errorBanner}</span>
        <button type="button" onclick={() => (workspace.errorBanner = null)}>
          <Icon name="x" size={14} />
        </button>
      </div>
    {/if}

    {#if workspace.viewMode.kind === "collection" && workspace.snapshot}
      {#key workspace.activeCollectionType?.id ?? "all"}
        <div class="collection-fade">
          <CollectionView
            spaceId={workspace.snapshot.active_space_id}
            activeType={workspace.activeCollectionType}
            objectTypes={workspace.snapshot.object_types}
            propertyDefs={workspace.snapshot.property_defs}
            items={workspace.collectionItems}
            savedViews={workspace.collectionViews}
            onOpenObject={(oid) => workspace.selectObject(oid)}
            onSelectType={(tid) => workspace.openCollection(tid)}
            onUpdateProperty={(objectId, propertyId, valueJson) =>
              workspace.handleSavePropertyForObject(objectId, propertyId, valueJson)}
            onCreateObject={(typeId, initialProp) => workspace.handleCreateObject(typeId, initialProp)}
            onSaveView={(input) => workspace.handleSaveView(input)}
            onDeleteView={(viewId) => workspace.handleDeleteView(viewId)}
          />
        </div>
      {/key}
    {:else if workspace.activeObjectDetail && workspace.isBoardObject}
      {#key workspace.activeObjectDetail.object.id}
        <div class="collection-fade board-page">
          <BoardView
            bind:this={boardViewRef}
            objectId={workspace.activeObjectDetail.object.id}
            boardTitle={workspace.titleDraft || workspace.activeObjectDetail.object.title || "board"}
            allObjects={workspace.snapshot?.objects ?? []}
            objectTypes={workspace.snapshot?.object_types ?? []}
            onOpenObject={(oid) => workspace.selectObject(oid)}
            onPromoteCard={(card) => workspace.handlePromoteBoardCard(card)}
            onSaveStart={() => workspace.beginSaving()}
            onSaveEnd={(ok, err) => {
              workspace.finishSaving(ok);
              if (!ok) workspace.showError(err);
            }}
          />
        </div>
      {/key}
    {:else}
      <div class="editor-scroll-wrap">
      <div
        class="editor-scroll"
        bind:this={editorScrollEl}
        onscroll={updateActiveHeading}
      >
        <section class="editor-canvas">
          {#if workspace.activeObjectDetail}
            {@const docTypeColor = typeColorForKey(workspace.selectedType?.key)}
            {#key workspace.activeObjectDetail.object.id}
            <div class="doc-fade">
            <div class="doc-header">
              <div class="doc-meta-controls">
                <span
                  class="doc-type-badge"
                  title={workspace.selectedType?.name ?? "Page"}
                  style={`background: ${docTypeColor}1a; color: ${docTypeColor}; border-color: ${docTypeColor}33;`}
                >
                  <Icon
                    name={iconNameForTypeKey(workspace.selectedType?.key)}
                    size={16}
                    color={docTypeColor}
                  />
                  <span class="doc-type-label">{workspace.selectedType?.name ?? "Page"}</span>
                </span>
              </div>

              <input
                bind:this={titleInputEl}
                class="doc-title-input"
                type="text"
                placeholder="Untitled"
                value={workspace.titleDraft}
                oninput={(e) => workspace.handleTitleInput(e)}
                onblur={() => workspace.handleTitleBlur()}
                onkeydown={(e) => workspace.handleTitleKeydown(e)}
              />

              <div class="doc-inline-meta">
                <button
                  type="button"
                  class="meta-link"
                  onclick={() => workspace.openCollection(workspace.selectedType?.id ?? null)}
                >
                  {workspace.selectedType?.name ?? "Object"}
                </button>
                {#if inlineMetaPills.length > 0}
                  {#each inlineMetaPills as pill}
                    <span class="meta-dot">·</span>
                    <button
                      type="button"
                      class="meta-link"
                      onclick={() => (showInspector = true)}
                    >
                      {pill}
                    </button>
                  {/each}
                {:else}
                  <span class="meta-dot">·</span>
                  <button
                    type="button"
                    class="meta-link muted"
                    onclick={() => (showInspector = true)}
                  >
                    Properties
                  </button>
                {/if}
              </div>
            </div>

            <BlockEditor
              bind:this={blockEditorRef}
              objectId={workspace.activeObjectDetail.object.id}
              initialBlocks={workspace.activeObjectDetail.blocks}
              allObjects={workspace.snapshot?.objects ?? []}
              onSaveBlocks={(blocks) => workspace.handleSaveBlocks(blocks)}
              onNavigateObject={(oid) => workspace.selectObject(oid)}
              onHeadingsChange={handleHeadingsChange}
            />
            </div>
            {/key}
          {:else if workspace.snapshot && workspace.snapshot.objects.length === 0}
            <div class="empty-canvas">
              <h2>Workspace is empty</h2>
              <p class="doc-placeholder">
                Use the compose button in the sidebar to create your first Page, Note, Task, or Bookmark.
              </p>
            </div>
          {:else}
            <p class="doc-placeholder">Loading workspace...</p>
          {/if}
        </section>
      </div>
      {#if workspace.activeObjectDetail && !workspace.isBoardObject && pageHeadings.length > 0}
        <HeadingOutline
          headings={pageHeadings}
          activeId={activeHeadingId}
          onSelect={handleSelectHeading}
        />
      {/if}
      </div>
    {/if}
  </main>

  <div
    class="panel-slot inspector-slot"
    class:closed={!showInspector || workspace.viewMode.kind !== "object"}
    aria-hidden={!showInspector || workspace.viewMode.kind !== "object"}
    inert={!showInspector || workspace.viewMode.kind !== "object" ? true : undefined}
  >
    <div class="panel-inner">
      <InspectorPanel
        spaceId={workspace.snapshot?.active_space_id ?? ""}
        spaceName={workspace.activeSpace?.name ?? "—"}
        objectDetail={workspace.activeObjectDetail}
        objectTypes={workspace.snapshot?.object_types ?? []}
        propertyDefs={workspace.snapshot?.property_defs ?? []}
        allObjects={workspace.snapshot?.objects ?? []}
        backlinks={workspace.backlinks}
        onChangeType={(typeId) => workspace.handleChangeObjectType(typeId)}
        onSaveProperty={handleSaveProperty}
        onCreatePropertyDef={(input) => workspace.handleCreatePropertyDef(input)}
        onNavigateObject={(oid) => workspace.selectObject(oid)}
      />
    </div>
  </div>
  </div>
</div>

<AppOverlays
  snapshot={workspace.snapshot}
  archivedItems={workspace.archivedItems}
  {incomingPairing}
  {settingsInitialTab}
  {showCommandPalette}
  {showArchiveModal}
  {showCreateSpaceModal}
  {showSettingsModal}
  onCloseCommandPalette={() => (showCommandPalette = false)}
  onOpenObject={(oid) => workspace.selectObject(oid)}
  onOpenCollection={(tid) => workspace.openCollection(tid)}
  onCreateObject={(tid) => workspace.handleCreateObject(tid)}
  onRestoreArchived={(objectId) => workspace.handleRestoreArchived(objectId)}
  onDeleteArchived={(objectId) => workspace.handleDeleteArchived(objectId)}
  onCloseArchive={() => (showArchiveModal = false)}
  onCreateSpace={(input) => workspace.handleCreateSpace(input)}
  onOpenLinkedFolder={(preferredName) => workspace.handleOpenLinkedFolder(preferredName)}
  onImportSpaceFolder={(files, preferredName) =>
    workspace.handleImportSpaceFromFolder(files, preferredName)}
  onCloseCreateSpace={() => (showCreateSpaceModal = false)}
  onCloseSettings={() => {
    showSettingsModal = false;
    settingsInitialTab = "space";
  }}
  onDismissPairing={() => (incomingPairing = null)}
  onOpenPairingSettings={() => openSettingsToTab("local_api")}
/>

<style>
  .app-frame {
        display: flex;
        flex-direction: column;
        width: 100%;
        height: 100%;
        overflow: hidden;
        overscroll-behavior: none;
        background: var(--bg-frame);
      }

      .shell {
        flex: 1;
        min-height: 0;
        display: flex;
        width: 100%;
        overflow: hidden;
        overscroll-behavior: none;
        background: var(--bg-frame);
        padding: 0 8px 8px 8px;
        gap: 0;
      }

      .workspace {
        flex: 1;
        min-width: 0;
        display: flex;
        flex-direction: column;
        background: var(--bg-canvas);
        border-radius: var(--radius-panel);
        border: 1px solid rgba(var(--ink-rgb), 0.08);
        box-shadow: var(--shadow-canvas);
        overflow: hidden;
      }

      .error-banner {
        display: flex;
        align-items: center;
        justify-content: space-between;
        padding: 8px 16px;
        background: rgba(239, 68, 68, 0.15);
        border-bottom: 1px solid rgba(248, 113, 113, 0.35);
        color: #fecaca;
        font-size: 12px;
      }

      .conflict-banner {
        display: flex;
        align-items: center;
        justify-content: space-between;
        gap: 12px;
        padding: 8px 16px;
        background: rgba(245, 158, 11, 0.12);
        border-bottom: 1px solid rgba(251, 191, 36, 0.32);
        color: #fde68a;
        font-size: 12px;
      }

      .conflict-msg {
        min-width: 0;
      }

      .conflict-actions {
        display: inline-flex;
        align-items: center;
        gap: 6px;
        flex-shrink: 0;
      }

      .conflict-btn {
        padding: 4px 9px;
        border-radius: 6px;
        font-size: 11px;
        font-weight: 500;
        color: #fde68a;
        background: rgba(var(--ink-rgb), 0.06);
        border: 1px solid rgba(251, 191, 36, 0.28);
        display: inline-flex;
        align-items: center;
      }

      .conflict-btn:hover {
        background: rgba(var(--ink-rgb), 0.12);
      }

      .conflict-btn.primary {
        background: rgba(59, 130, 246, 0.22);
        border-color: rgba(96, 165, 250, 0.48);
        color: #dbeafe;
      }

      .conflict-btn.warn {
        background: rgba(245, 158, 11, 0.22);
        border-color: rgba(251, 191, 36, 0.5);
        color: #fef3c7;
      }

      .editor-scroll-wrap {
        position: relative;
        flex: 1;
        min-height: 0;
        display: flex;
        flex-direction: column;
        overflow: hidden;
      }

      .editor-scroll {
        flex: 1;
        overflow-y: auto;
        overscroll-behavior: none;
        display: flex;
        flex-direction: column;
      }

      .editor-canvas {
        padding: 28px 64px 72px;
        max-width: 920px;
        width: 100%;
        margin: 0 auto;
        overflow: visible;
      }

      .doc-header {
        margin-bottom: 20px;
      }

      .doc-meta-controls {
        position: relative;
        display: flex;
        flex-direction: column;
        align-items: flex-start;
        gap: 6px;
        margin-bottom: 8px;
        min-height: 22px;
      }

      .doc-type-badge {
        display: inline-flex;
        align-items: center;
        gap: 6px;
        padding: 3px 9px 3px 7px;
        border-radius: 7px;
        border: 1px solid transparent;
        font-size: 12px;
        font-weight: 600;
        line-height: 1.2;
      }

      .doc-type-label {
        letter-spacing: -0.005em;
      }

      .doc-title-input {
        width: 100%;
        margin: 0;
        padding: 0;
        border: none;
        background: transparent;
        color: var(--text-primary);
        font-family: inherit;
        font-size: 30px;
        font-weight: 700;
        letter-spacing: -0.025em;
        line-height: 1.2;
        outline: none;
      }

      .doc-title-input::placeholder {
        color: var(--text-muted);
      }

      .doc-inline-meta {
        margin-top: 8px;
        display: flex;
        align-items: center;
        flex-wrap: wrap;
        gap: 6px;
        font-size: 13px;
      }

      .meta-link.muted {
        color: var(--text-muted);
      }

      .meta-dot {
        color: var(--text-muted);
        user-select: none;
      }

      .doc-placeholder {
        color: var(--text-muted);
        margin: 8px 0 0;
        font-size: 13px;
      }

      .empty-canvas h2 {
        margin: 0 0 8px;
        font-size: 20px;
        font-weight: 600;
      }

      .panel-slot {
        display: flex;
        flex-shrink: 0;
        min-height: 0;
        overflow: hidden;
        opacity: 1;
        transition:
          width var(--dur-slow) var(--ease-out),
          margin-left var(--dur-slow) var(--ease-out),
          margin-right var(--dur-slow) var(--ease-out),
          opacity 160ms var(--ease-out);
      }

      .panel-inner {
        display: flex;
        min-height: 0;
        transition: transform var(--dur-slow) var(--ease-out);
      }

      .sidebar-slot {
        width: 248px;
        margin-right: 8px;
      }

      .sidebar-slot.closed {
        width: 0;
        margin-right: 0;
        opacity: 0;
        pointer-events: none;
      }

      .sidebar-slot.closed .panel-inner {
        transform: translateX(-20px);
      }

      .inspector-slot {
        width: 296px;
        margin-left: 8px;
      }

      .inspector-slot.closed {
        width: 0;
        margin-left: 0;
        opacity: 0;
        pointer-events: none;
      }

      .inspector-slot.closed .panel-inner {
        transform: translateX(20px);
      }

      .collection-fade {
        flex: 1;
        min-height: 0;
        display: flex;
        flex-direction: column;
        animation: pageRiseIn 150ms var(--ease-out);
      }

      .doc-fade {
        animation: pageRiseIn 150ms var(--ease-out);
      }

      .board-page {
        min-height: 0;
      }

      @keyframes pageRiseIn {
        from {
          opacity: 0;
          transform: translateY(4px);
        }
        to {
          opacity: 1;
          transform: translateY(0);
        }
      }
</style>
