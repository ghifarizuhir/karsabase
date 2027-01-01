<script lang="ts">
  import { onDestroy, onMount, tick } from "svelte";
  import TitleBar from "$lib/shared/TitleBar.svelte";
  import EditorTopbar from "$lib/features/workspace/EditorTopbar.svelte";
  import Sidebar from "$lib/features/sidebar/Sidebar.svelte";
  import InspectorPanel from "$lib/features/inspector/InspectorPanel.svelte";
  import AgentRunPanel from "$lib/features/agent/AgentRunPanel.svelte";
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
  import { AgentRunStore } from "$lib/stores/agentRun.svelte";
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
  let rightDrawerTab = $state<"properties" | "agent">("properties");

  const DEFAULT_SIDEBAR_WIDTH = 248;
  const MIN_SIDEBAR_WIDTH = 180;
  const MAX_SIDEBAR_WIDTH = 440;
  const DEFAULT_INSPECTOR_WIDTH = 320;
  const MIN_INSPECTOR_WIDTH = 260;
  const MAX_INSPECTOR_WIDTH = 620;

  function loadPanelWidth(key: string, fallback: number, min: number, max: number): number {
    if (typeof localStorage === "undefined") return fallback;
    const raw = Number(localStorage.getItem(key));
    return Number.isFinite(raw) ? Math.min(max, Math.max(min, Math.round(raw))) : fallback;
  }

  let sidebarWidth = $state(
    loadPanelWidth("karsabase.sidebarWidth", DEFAULT_SIDEBAR_WIDTH, MIN_SIDEBAR_WIDTH, MAX_SIDEBAR_WIDTH)
  );
  let inspectorWidth = $state(
    loadPanelWidth("karsabase.inspectorWidth", DEFAULT_INSPECTOR_WIDTH, MIN_INSPECTOR_WIDTH, MAX_INSPECTOR_WIDTH)
  );
  let resizingPanel = $state<"sidebar" | "inspector" | null>(null);
  let resizeStartX = 0;
  let resizeStartWidth = 0;

  function startPanelResize(panel: "sidebar" | "inspector", e: PointerEvent) {
    if (e.button !== 0) return;
    e.preventDefault();
    resizingPanel = panel;
    resizeStartX = e.clientX;
    resizeStartWidth = panel === "sidebar" ? sidebarWidth : inspectorWidth;
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
  }

  function handlePanelResizeMove(e: PointerEvent) {
    if (!resizingPanel) return;
    const dx = e.clientX - resizeStartX;
    if (resizingPanel === "sidebar") {
      sidebarWidth = Math.min(MAX_SIDEBAR_WIDTH, Math.max(MIN_SIDEBAR_WIDTH, resizeStartWidth + dx));
    } else {
      inspectorWidth = Math.min(MAX_INSPECTOR_WIDTH, Math.max(MIN_INSPECTOR_WIDTH, resizeStartWidth - dx));
    }
  }

  function endPanelResize() {
    if (!resizingPanel) return;
    if (typeof localStorage !== "undefined") {
      localStorage.setItem("karsabase.sidebarWidth", String(sidebarWidth));
      localStorage.setItem("karsabase.inspectorWidth", String(inspectorWidth));
    }
    resizingPanel = null;
  }

  function resetPanelWidth(panel: "sidebar" | "inspector") {
    if (panel === "sidebar") {
      sidebarWidth = DEFAULT_SIDEBAR_WIDTH;
      if (typeof localStorage !== "undefined") {
        localStorage.setItem("karsabase.sidebarWidth", String(sidebarWidth));
      }
    } else {
      inspectorWidth = DEFAULT_INSPECTOR_WIDTH;
      if (typeof localStorage !== "undefined") {
        localStorage.setItem("karsabase.inspectorWidth", String(inspectorWidth));
      }
    }
  }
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

  const workspaceOffsetPx = $derived(8 + (showSidebar ? sidebarWidth + 8 : 0));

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

  const agentRun = new AgentRunStore({
    onWorkspaceMutated: async (spaceId) => {
      if (workspace.snapshot?.active_space_id !== spaceId) return;
      await workspace.refreshSnapshotFromDb(spaceId);
      if (workspace.viewMode.kind === "object" && workspace.selectedObjectId) {
        if (workspace.isBoardObject && !canvasRef?.isBoardDirty()) {
          await canvasRef?.reloadBoard();
        } else if (!workspace.isBoardObject && !canvasRef?.isBlockDirty()) {
          await workspace.refreshSelectedObjectDetail(workspace.selectedObjectId);
        }
      }
    },
  });

  const activeSpaceId = $derived(workspace.snapshot?.active_space_id ?? "");
  const activeAgentRun = $derived(activeSpaceId ? agentRun.activeRunForSpace(activeSpaceId) : null);
  const agentStatusLabel = $derived.by(() => {
    if (activeAgentRun) return `${activeAgentRun.adapter} running…`;
    const ready = agentRun.firstAvailableAdapter;
    if (ready) return `${ready.label} ready`;
    if (agentRun.adapters.length > 0) return "No Agent CLI found";
    return null;
  });
  const drawerOpen = $derived(
    showInspector && (rightDrawerTab === "agent" || workspace.viewMode.kind === "object")
  );

  function toggleInspectorTab() {
    if (showInspector && rightDrawerTab === "properties") {
      showInspector = false;
    } else {
      rightDrawerTab = "properties";
      showInspector = true;
    }
  }

  function toggleAgentDock() {
    if (showInspector && rightDrawerTab === "agent") {
      showInspector = false;
    } else {
      rightDrawerTab = "agent";
      showInspector = true;
      if (activeSpaceId) void agentRun.loadRunsForSpace(activeSpaceId);
    }
  }

  function openAgentDock() {
    rightDrawerTab = "agent";
    showInspector = true;
  }

  async function handleStartArchitect(idea: string) {
    if (!activeSpaceId) return;
    openAgentDock();
    await agentRun.startRun({
      space_id: activeSpaceId,
      adapter: agentRun.selectedAdapterId,
      mode: "architect",
      prompt: idea,
    });
  }

  async function handleGenerateRoadmap() {
    if (!activeSpaceId || !workspace.isBoardObject || !workspace.selectedObjectId) return;
    await canvasRef?.flushEditors();
    openAgentDock();
    await agentRun.startRun({
      space_id: activeSpaceId,
      adapter: agentRun.selectedAdapterId,
      mode: "roadmap",
      target_object_id: workspace.selectedObjectId,
      prompt: "Generate ADRs, Feature Specs, and a phased Task roadmap from this Architecture Board.",
    });
  }

  async function handleRunTask(taskId: string) {
    if (!activeSpaceId) return;
    openAgentDock();
    await agentRun.startRun({
      space_id: activeSpaceId,
      adapter: agentRun.selectedAdapterId,
      mode: "task_build",
      target_object_id: taskId,
      prompt: "Implement this task according to its spec and acceptance criteria.",
    });
  }

  async function handleRequestRevision(taskId: string, feedback: string) {
    if (!activeSpaceId) return;
    openAgentDock();
    const last = agentRun.lastRunForTarget(activeSpaceId, taskId);
    if (last?.external_session_id) {
      await agentRun.replyRun(last.id, activeSpaceId, `Please revise based on review feedback:\n${feedback}`);
    } else {
      await agentRun.startRun({
        space_id: activeSpaceId,
        adapter: agentRun.selectedAdapterId,
        mode: "task_build",
        target_object_id: taskId,
        prompt: `Apply this review revision:\n${feedback}`,
      });
    }
  }

  function handleOpenRunLog(taskId: string) {
    openAgentDock();
    if (!activeSpaceId) return;
    const last = agentRun.lastRunForTarget(activeSpaceId, taskId);
    if (last) void agentRun.selectRun(last.id);
  }

  $effect(() => sync.watchActiveSpace());
  $effect(() => {
    if (activeSpaceId) {
      void agentRun.loadRunsForSpace(activeSpaceId);
    }
  });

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
    void agentRun.start();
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
    agentRun.dispose();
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

  <div class="shell" class:is-resizing={resizingPanel !== null}>

  <div
    class="panel-slot sidebar-slot"
    class:closed={!showSidebar}
    class:resizing={resizingPanel === "sidebar"}
    style:width={showSidebar ? `${sidebarWidth}px` : "0px"}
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
        {agentStatusLabel}
        agentStatusRunning={Boolean(activeAgentRun)}
        onOpenAgentDock={() => {
          rightDrawerTab = "agent";
          showInspector = true;
          if (activeSpaceId) void agentRun.loadRunsForSpace(activeSpaceId);
        }}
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

  {#if showSidebar}
    <div
      class="panel-resize-handle left"
      class:active={resizingPanel === "sidebar"}
      role="separator"
      aria-orientation="vertical"
      aria-label="Resize sidebar"
      title="Drag to resize sidebar (double-click to reset)"
      onpointerdown={(e) => startPanelResize("sidebar", e)}
      onpointermove={handlePanelResizeMove}
      onpointerup={endPanelResize}
      onpointercancel={endPanelResize}
      ondblclick={() => resetPanelWidth("sidebar")}
    ></div>
  {/if}

  <main class="workspace">
    {#if workspace.saveStatus !== "idle" || (workspace.viewMode.kind === "object" && workspace.selectedObject)}
      <EditorTopbar
        bind:this={topbarRef}
        isBoard={Boolean(workspace.activeObjectDetail && workspace.isBoardObject)}
        selectedObject={workspace.selectedObject}
        selectedType={workspace.selectedType}
        saveStatus={workspace.saveStatus}
        showInspector={showInspector && rightDrawerTab === "properties"}
        showAgentDock={showInspector && rightDrawerTab === "agent"}
        agentRunning={Boolean(activeAgentRun)}
        onGenerateRoadmap={workspace.isBoardObject ? handleGenerateRoadmap : undefined}
        {showMoreMenu}
        isLinkedSpace={workspace.isLinkedSpace}
        {confirmDelete}
        titleDraft={workspace.titleDraft}
        showObjectActions={workspace.viewMode.kind === "object" && Boolean(workspace.selectedObject)}
        onOpenCollection={() => workspace.openCollection(workspace.selectedType?.id ?? null)}
        onToggleInspector={toggleInspectorTab}
        onToggleAgent={toggleAgentDock}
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
      {agentRun}
      onOpenInspector={() => (showInspector = true)}
      onStartArchitect={handleStartArchitect}
      onRunTask={handleRunTask}
      onRequestRevision={handleRequestRevision}
      onOpenRunLog={handleOpenRunLog}
    />
  </main>

  {#if drawerOpen}
    <div
      class="panel-resize-handle right"
      class:active={resizingPanel === "inspector"}
      role="separator"
      aria-orientation="vertical"
      aria-label="Resize right panel"
      title="Drag to resize panel (double-click to reset)"
      onpointerdown={(e) => startPanelResize("inspector", e)}
      onpointermove={handlePanelResizeMove}
      onpointerup={endPanelResize}
      onpointercancel={endPanelResize}
      ondblclick={() => resetPanelWidth("inspector")}
    ></div>
  {/if}

  <div
    class="panel-slot inspector-slot"
    class:closed={!drawerOpen}
    class:resizing={resizingPanel === "inspector"}
    style:width={drawerOpen ? `${inspectorWidth}px` : "0px"}
    aria-hidden={!drawerOpen}
    inert={!drawerOpen ? true : undefined}
  >
    <div class="panel-inner right-drawer-inner">
      {#if workspace.viewMode.kind === "object"}
        <div class="right-drawer-tabs" role="tablist" aria-label="Right panel">
          <button
            type="button"
            role="tab"
            aria-selected={rightDrawerTab === "properties"}
            class="right-drawer-tab"
            class:active={rightDrawerTab === "properties"}
            onclick={() => (rightDrawerTab = "properties")}
          >
            Properties
          </button>
          <button
            type="button"
            role="tab"
            aria-selected={rightDrawerTab === "agent"}
            class="right-drawer-tab"
            class:active={rightDrawerTab === "agent"}
            onclick={() => (rightDrawerTab = "agent")}
          >
            <span>Agent</span>
            {#if activeAgentRun}
              <span class="right-drawer-dot" aria-hidden="true"></span>
            {/if}
          </button>
        </div>
      {/if}
      <div class="right-drawer-body">
        {#if rightDrawerTab === "agent" || workspace.viewMode.kind !== "object"}
          <AgentRunPanel
            spaceId={activeSpaceId}
            spaceName={workspace.activeSpace?.name ?? "Project"}
            targetObject={workspace.viewMode.kind === "object" ? workspace.selectedObject : null}
            targetObjectType={workspace.viewMode.kind === "object" ? workspace.selectedType : null}
            {agentRun}
            onOpenSettings={() => openSettingsToTab("agent_runner")}
            onGenerateRoadmap={workspace.isBoardObject ? handleGenerateRoadmap : undefined}
            onRunTask={workspace.selectedType?.key === "task" && workspace.selectedObjectId
              ? () => handleRunTask(workspace.selectedObjectId!)
              : undefined}
          />
        {:else}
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
        {/if}
      </div>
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
