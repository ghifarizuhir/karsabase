<script lang="ts">
  import { onDestroy, onMount, tick } from "svelte";
  import TitleBar from "$lib/shared/TitleBar.svelte";
  import EditorTopbar from "$lib/features/workspace/EditorTopbar.svelte";
  import Sidebar from "$lib/features/sidebar/Sidebar.svelte";
  import InspectorPanel from "$lib/features/inspector/InspectorPanel.svelte";
  import WorkspaceCanvas from "$lib/features/workspace/WorkspaceCanvas.svelte";
  import { buildTitleBarTabs } from "$lib/features/workspace/titleBarTabs";
  import type {
    EditorTopbarApi,
    WorkspaceCanvasApi,
  } from "$lib/features/workspace/workspaceCanvasApi";
  import type { SettingsTab } from "$lib/features/settings/settingsTabs";
  import { initSettings } from "$lib/settings.svelte";
  import { pushToast, disposeToasts } from "$lib/stores/toasts.svelte";
  import { updateState, checkForAppUpdate, openUpdateReleaseUrl } from "$lib/stores/updateState.svelte";
  import { WorkspaceStore } from "$lib/stores/workspace.svelte";
  import { SyncController } from "$lib/stores/sync.svelte";
  import AppOverlays from "$lib/features/workspace/AppOverlays.svelte";
  import "$lib/features/workspace/app-shell.css";
  import type { PendingPairingView } from "$lib/domain/types";

  const workspace = new WorkspaceStore({
    beforeNavigate: () => flushPendingEdits(),
    closeMenus: () => closeMenus(),
    focusTitleInput: async () => {
      await tick();
      if (workspace.isBoardObject) {
        topbarRef?.focusTitle();
      } else {
        canvasRef?.focusTitle();
      }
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

  let canvasRef = $state<WorkspaceCanvasApi | null>(null);
  let topbarRef = $state<EditorTopbarApi | null>(null);

  let confirmDelete = $state(false);

  const workspaceOffsetPx = $derived(8 + (showSidebar ? 256 : 0));

  const titleBarTabs = $derived(buildTitleBarTabs(workspace));

  function closeMenus() {
    showMoreMenu = false;
    showAddTabMenu = false;
    showSpacesMenu = false;
    confirmDelete = false;
  }

  async function flushPendingEdits() {
    await workspace.flushPendingTitle();
    await canvasRef?.flushEditors();
  }

  const sync = new SyncController(workspace, {
    flushPendingEdits: () => flushPendingEdits(),
    isBlockDirty: () => canvasRef?.isBlockDirty() ?? false,
    discardBlockPending: () => canvasRef?.discardBlockPending(),
    isBoardDirty: () => canvasRef?.isBoardDirty() ?? false,
    reloadBoard: async () => {
      await canvasRef?.reloadBoard();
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
        bind:this={topbarRef}
        isBoard={Boolean(workspace.activeObjectDetail && workspace.isBoardObject)}
        selectedObject={workspace.selectedObject}
        selectedType={workspace.selectedType}
        saveStatus={workspace.saveStatus}
        {showInspector}
        {showMoreMenu}
        isLinkedSpace={workspace.isLinkedSpace}
        {confirmDelete}
        titleDraft={workspace.titleDraft}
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

    <WorkspaceCanvas
      bind:this={canvasRef}
      {workspace}
      {sync}
      onOpenInspector={() => (showInspector = true)}
    />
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
