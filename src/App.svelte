<script lang="ts">
  import { onDestroy, onMount, tick } from "svelte";
  import { fade } from "svelte/transition";
  import Icon, { iconNameForTypeKey } from "$lib/components/Icon.svelte";
  import TitleBar, { type TitleBarTab } from "$lib/components/TitleBar.svelte";
  import Sidebar from "$lib/components/Sidebar.svelte";
  import InspectorPanel from "$lib/components/InspectorPanel.svelte";
  import BlockEditor from "$lib/components/BlockEditor.svelte";
  import HeadingOutline, { type HeadingOutlineItem } from "$lib/components/HeadingOutline.svelte";
  import BoardView from "$lib/components/board/BoardView.svelte";
  import { cardTextToNote } from "$lib/board/cardMarkdown";
  import type { CardElement } from "$lib/board/elements";
  import CollectionView from "$lib/components/CollectionView.svelte";
  import CommandPalette from "$lib/components/CommandPalette.svelte";
  import ArchiveModal from "$lib/components/ArchiveModal.svelte";
  import CreateSpaceModal from "$lib/components/CreateSpaceModal.svelte";
  import SettingsModal from "$lib/components/SettingsModal.svelte";
  import ToastHost, { type ToastItem } from "$lib/components/ToastHost.svelte";
  import { initSettings } from "$lib/settings.svelte";
  import {
    COVER_PRESETS,
    OBJECT_ICON_PRESETS,
    archiveObject,
    checkForUpdate,
    checkObjectDiskStatus,
    collectAncestorFolderPaths,
    createFolder,
    createObject,
    createObjectType,
    createPropertyDef,
    createSpace,
    createView,
    deleteFolder,
    deleteObject,
    deleteSpace,
    deleteView,
    displayObjectEmoji,
    exportObjectMarkdown,
    getObjectBacklinks,
    getDbDataVersion,
    getObjectDetail,
    importMarkdownObject,
    importSpaceFromFolder,
    listArchivedObjects,
    listObjectsWithProperties,
    listViews,
    listenLocalApiDataChanged,
    listenPairingRequested,
    listenVaultFsChanged,
    loadWorkspaceSnapshot,
    normalizeFolderPath,
    openLinkedFolderSpace,
    openReleasePage,
    parsePropertyValue,
    pickNativeFolder,
    prepareFolderImport,
    reloadObjectFromDisk,
    renameFolder,
    saveObjectBlocks,
    setPropertyValue,
    syncLinkedSpace,
    unwatchLinkedSpace,
    watchLinkedSpace,
    typeColorForKey,
    updateObject,
    type BacklinkItem,
    type BlockInput,
    type CreateObjectTypeInput,
    type CreatePropertyDefInput,
    type CreateSpaceInput,
    type CreateViewInput,
    type ObjectDetail,
    type PendingPairingView,
    type ObjectSummary,
    type ObjectType,
    type ObjectWithProperties,
    type PropertyDef,
    type Space,
    type UpdateCheckResult,
    type ViewDef,
    type WorkspaceSnapshot,
  } from "$lib/workspace";

  type NavEntry =
    | { kind: "object"; objectId: string }
    | { kind: "collection"; typeId: string | null };

  type WorkspaceTab =
    | { id: string; kind: "object"; objectId: string }
    | { id: string; kind: "collection"; typeId: string | null };

  let snapshot = $state<WorkspaceSnapshot | null>(null);
  let selectedObjectId = $state<string | null>(null);
  let activeObjectDetail = $state<ObjectDetail | null>(null);
  let saveStatus = $state<"idle" | "saving" | "saved">("idle");
  let saveStatusTimer: ReturnType<typeof setTimeout> | null = null;
  let activeSaves = 0;
  let toasts = $state<ToastItem[]>([]);
  let toastTimers = new Map<string, ReturnType<typeof setTimeout>>();

  function beginSaving() {
    activeSaves++;
    if (saveStatusTimer) {
      clearTimeout(saveStatusTimer);
      saveStatusTimer = null;
    }
    saveStatus = "saving";
  }

  function finishSaving(succeeded: boolean) {
    activeSaves = Math.max(0, activeSaves - 1);
    if (activeSaves > 0) return;
    if (!succeeded) {
      saveStatus = "idle";
      return;
    }
    saveStatus = "saved";
    if (saveStatusTimer) clearTimeout(saveStatusTimer);
    saveStatusTimer = setTimeout(() => {
      saveStatus = "idle";
      saveStatusTimer = null;
    }, 1600);
  }

  function dismissToast(id: string) {
    const t = toastTimers.get(id);
    if (t) {
      clearTimeout(t);
      toastTimers.delete(id);
    }
    toasts = toasts.filter((item) => item.id !== id);
  }

  function pushToast(
    message: string,
    opts?: {
      tone?: "default" | "success" | "danger";
      actionLabel?: string;
      onAction?: () => void | Promise<void>;
      durationMs?: number;
    }
  ) {
    const id = `toast-${Date.now()}-${Math.random().toString(36).slice(2, 6)}`;
    const next: ToastItem = {
      id,
      message,
      tone: opts?.tone ?? "default",
      actionLabel: opts?.actionLabel,
      onAction: opts?.onAction,
    };
    toasts = [...toasts.slice(-3), next];
    const timer = setTimeout(() => {
      dismissToast(id);
    }, opts?.durationMs ?? 3200);
    toastTimers.set(id, timer);
  }
  let backlinks = $state<BacklinkItem[]>([]);
  let activeTypeFilter = $state<string | null>(null);

  let viewMode = $state<NavEntry>({ kind: "object", objectId: "" });
  let historyStack = $state<NavEntry[]>([]);
  let historyIndex = $state(-1);
  let openTabs = $state<WorkspaceTab[]>([]);
  let activeTabId = $state<string | null>(null);
  let showAddTabMenu = $state(false);

  let collectionItems = $state<ObjectWithProperties[]>([]);
  let collectionViews = $state<ViewDef[]>([]);

  let showSidebar = $state(true);
  let showSpacesMenu = $state(false);
  let showInspector = $state(false);
  let showCommandPalette = $state(false);
  let showMoreMenu = $state(false);

  let showArchiveModal = $state(false);
  let showCreateSpaceModal = $state(false);
  let showSettingsModal = $state(false);
  let settingsInitialTab = $state<"space" | "appearance" | "code" | "diagrams" | "ai_apps" | "local_api" | "shortcuts">("space");
  let incomingPairing = $state<PendingPairingView | null>(null);
  let availableUpdate = $state<UpdateCheckResult | null>(null);
  let archivedItems = $state<ObjectSummary[]>([]);

  let showIconPicker = $state(false);
  let showCoverPicker = $state(false);

  let titleDraft = $state("");
  let titleInputEl = $state<HTMLInputElement | null>(null);
  let blockEditorRef = $state<{
    flush: () => Promise<void>;
    isDirty?: () => boolean;
    discardPending?: () => void;
    scrollToBlock?: (blockId: string) => void;
    getBlockElement?: (blockId: string) => HTMLElement | null;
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
    if (viewMode.kind !== "object" || isBoardObject || !activeObjectDetail) {
      pageHeadings = [];
      activeHeadingId = null;
    }
  });
  let errorBanner = $state<string | null>(null);
  let diskConflict = $state<{
    objectId: string;
    kind: "modified" | "conflict";
    message: string;
    pendingBlocks?: BlockInput[];
  } | null>(null);
  let isSyncingSpace = $state(false);
  let queuedWatcherSync = false;
  let unlistenVaultFs: (() => void) | null = null;
  let unlistenPairingReq: (() => void) | null = null;
  let unlistenLocalApiData: (() => void) | null = null;
  let watchedSpaceId: string | null = null;
  let confirmDelete = $state(false);
  let titleSaveTimer: ReturnType<typeof setTimeout> | null = null;

  const activeSpace = $derived(
    snapshot?.spaces.find((s) => s.id === snapshot?.active_space_id) ?? null
  );

  const isLinkedSpace = $derived(activeSpace?.source_kind === "folder");

  $effect(() => {
    const spaceId = snapshot?.active_space_id ?? null;
    const isFolder = activeSpace?.source_kind === "folder";
    if (!spaceId || !isFolder) {
      if (watchedSpaceId !== null) {
        watchedSpaceId = null;
        void unwatchLinkedSpace().catch(() => {});
      }
      return;
    }
    if (watchedSpaceId === spaceId) return;
    watchedSpaceId = spaceId;
    void watchLinkedSpace(spaceId).catch(() => {
      watchedSpaceId = null;
    });
  });

  const selectedObject = $derived(
    snapshot?.objects.find((o) => o.id === selectedObjectId) ?? null
  );

  const selectedType = $derived(
    snapshot?.object_types.find((t) => t.id === selectedObject?.type_id) ?? null
  );
  const isBoardObject = $derived(
    Boolean(
      activeObjectDetail &&
        snapshot?.object_types.find((t) => t.id === activeObjectDetail?.object.type_id)
          ?.layout === "board"
    )
  );
  let boardViewRef = $state<{ flush: () => Promise<void>; isDirty: () => boolean; reload: () => Promise<void> } | null>(null);

  const activeCollectionType = $derived.by(() => {
    if (viewMode.kind !== "collection" || !viewMode.typeId) return null;
    const targetId = viewMode.typeId;
    return snapshot?.object_types.find((t) => t.id === targetId) ?? null;
  });

  const activeHeader = $derived.by(() => {
    if (viewMode.kind === "collection") {
      return {
        title: activeCollectionType
          ? `${activeCollectionType.name}s`
          : "All Objects",
        emoji: null as string | null,
        iconName: iconNameForTypeKey(activeCollectionType?.key),
        iconColor: typeColorForKey(activeCollectionType?.key),
      };
    }
    if (selectedObject) {
      const emoji = displayObjectEmoji(selectedObject.icon);
      return {
        title: titleDraft || "Untitled",
        emoji,
        iconName: emoji ? null : iconNameForTypeKey(selectedType?.key),
        iconColor: typeColorForKey(selectedType?.key),
      };
    }
    return {
      title: "",
      emoji: null as string | null,
      iconName: null,
      iconColor: "var(--text-secondary)",
    };
  });

  const inlineMetaPills = $derived.by(() => {
    if (!activeObjectDetail || !snapshot) return [] as string[];
    const pills: string[] = [];
    for (const pv of activeObjectDetail.property_values) {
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

  const canGoBack = $derived(historyIndex > 0);
  const canGoForward = $derived(
    historyIndex >= 0 && historyIndex < historyStack.length - 1
  );

  const titleBarTabs = $derived.by((): TitleBarTab[] => {
    const types = snapshot?.object_types ?? [];
    const objs = snapshot?.objects ?? [];
    return openTabs.map((tab) => {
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
      const emoji = obj ? displayObjectEmoji(obj.icon) : null;
      const liveTitle =
        tab.objectId === selectedObjectId ? titleDraft || obj?.title || "Untitled" : obj?.title || "Untitled";
      return {
        id: tab.id,
        title: liveTitle,
        emoji,
        iconName: emoji ? null : iconNameForTypeKey(type?.key),
        iconColor: typeColorForKey(type?.key),
      };
    });
  });

  function tabIdForEntry(entry: NavEntry): string {
    return entry.kind === "object"
      ? `obj:${entry.objectId}`
      : `col:${entry.typeId ?? "all"}`;
  }

  function ensureTab(entry: NavEntry) {
    const id = tabIdForEntry(entry);
    if (!openTabs.some((t) => t.id === id)) {
      const next: WorkspaceTab =
        entry.kind === "object"
          ? { id, kind: "object", objectId: entry.objectId }
          : { id, kind: "collection", typeId: entry.typeId };
      openTabs = [...openTabs, next];
    }
    activeTabId = id;
  }

  async function handleSelectTab(tabId: string) {
    const target = openTabs.find((t) => t.id === tabId);
    if (!target) return;
    if (target.id === activeTabId) return;
    if (target.kind === "object") {
      await selectObject(target.objectId);
    } else {
      await openCollection(target.typeId);
    }
  }

  async function handleCloseTab(tabId: string) {
    if (openTabs.length <= 1) return;
    const idx = openTabs.findIndex((t) => t.id === tabId);
    if (idx === -1) return;
    const nextTabs = openTabs.filter((t) => t.id !== tabId);
    const wasActive = activeTabId === tabId;
    openTabs = nextTabs;
    if (wasActive) {
      const fallback = nextTabs[Math.max(0, idx - 1)] ?? nextTabs[0];
      if (fallback) {
        if (fallback.kind === "object") {
          await selectObject(fallback.objectId);
        } else {
          await openCollection(fallback.typeId);
        }
      }
    }
  }

  function removeObjectFromTabs(objectId: string) {
    const id = `obj:${objectId}`;
    if (!openTabs.some((t) => t.id === id)) return;
    openTabs = openTabs.filter((t) => t.id !== id);
    if (activeTabId === id) {
      activeTabId = null;
    }
  }

  function closeMenus() {
    showMoreMenu = false;
    showAddTabMenu = false;
    showSpacesMenu = false;
    confirmDelete = false;
    showIconPicker = false;
    showCoverPicker = false;
  }

  function showError(err: unknown) {
    errorBanner = err instanceof Error ? err.message : String(err);
  }

  function pushHistory(entry: NavEntry) {
    const current = historyStack[historyIndex];
    if (
      current &&
      current.kind === entry.kind &&
      ((current.kind === "object" &&
        entry.kind === "object" &&
        current.objectId === entry.objectId) ||
        (current.kind === "collection" &&
          entry.kind === "collection" &&
          current.typeId === entry.typeId))
    ) {
      return;
    }
    const truncated = historyStack.slice(0, historyIndex + 1);
    truncated.push(entry);
    historyStack = truncated;
    historyIndex = truncated.length - 1;
  }

  async function flushPendingEdits() {
    if (titleSaveTimer) {
      clearTimeout(titleSaveTimer);
      titleSaveTimer = null;
      if (selectedObjectId) {
        await persistTitle(selectedObjectId, titleDraft);
      }
    }
    if (blockEditorRef && viewMode.kind === "object") {
      await blockEditorRef.flush();
    }
    if (boardViewRef && viewMode.kind === "object") {
      await boardViewRef.flush();
    }
  }

  async function loadCollectionData(typeId: string | null) {
    if (!snapshot) return;
    try {
      const [items, views] = await Promise.all([
        listObjectsWithProperties(snapshot.active_space_id, typeId),
        listViews(snapshot.active_space_id, typeId),
      ]);
      collectionItems = items;
      collectionViews = views;
    } catch (err) {
      showError(err);
    }
  }

  async function openCollection(typeId: string | null, recordHistory = true) {
    await flushPendingEdits();
    closeMenus();
    activeTypeFilter = typeId;
    const entry: NavEntry = { kind: "collection", typeId };
    viewMode = entry;
    ensureTab(entry);
    if (recordHistory) pushHistory(entry);
    await loadCollectionData(typeId);
  }

  async function handleSetTypeFilter(typeId: string | null) {
    activeTypeFilter = typeId;
    if (viewMode.kind === "collection") {
      await openCollection(typeId, false);
    }
  }

  async function selectObject(objectId: string | null, recordHistory = true) {
    await flushPendingEdits();
    closeMenus();
    diskConflict = null;
    selectedObjectId = objectId;
    if (!objectId) {
      activeObjectDetail = null;
      backlinks = [];
      titleDraft = "";
      return;
    }
    const entry: NavEntry = { kind: "object", objectId };
    viewMode = entry;
    ensureTab(entry);
    if (recordHistory) pushHistory(entry);

    try {
      const [detail, incoming] = await Promise.all([
        getObjectDetail(objectId),
        getObjectBacklinks(objectId),
      ]);
      if (selectedObjectId === objectId) {
        activeObjectDetail = detail;
        backlinks = incoming;
        titleDraft = detail.object.title;
        if (detail.object.file_rel_path && isLinkedSpace) {
          void checkObjectDiskStatus(objectId)
            .then((st) => {
              if (selectedObjectId !== objectId) return;
              if (st.status === "modified") {
                diskConflict = {
                  objectId,
                  kind: "modified",
                  message: "This file changed on disk outside karsabase.",
                };
              } else if (st.status === "missing") {
                diskConflict = {
                  objectId,
                  kind: "modified",
                  message: "This file is missing on disk. Click Refresh in the sidebar to sync.",
                };
              }
            })
            .catch(() => {
              // ignore non-critical background check error
            });
        }
      }
    } catch (err) {
      showError(err);
    }
  }

  async function navigateHistory(delta: -1 | 1) {
    const nextIdx = historyIndex + delta;
    if (nextIdx < 0 || nextIdx >= historyStack.length) return;
    historyIndex = nextIdx;
    const target = historyStack[nextIdx];
    if (target.kind === "object") {
      await selectObject(target.objectId, false);
    } else {
      await openCollection(target.typeId, false);
    }
  }

  async function refreshSnapshot(
    preferredObjectId?: string | null,
    targetSpaceId?: string | null
  ) {
    const data = await loadWorkspaceSnapshot(targetSpaceId);
    snapshot = data;
    activeTypeFilter = null;
    const targetId =
      preferredObjectId !== undefined
        ? preferredObjectId
        : selectedObjectId && data.objects.some((o) => o.id === selectedObjectId)
          ? selectedObjectId
          : data.objects[0]?.id ?? null;
    if (targetId) {
      await selectObject(targetId, true);
    } else {
      await openCollection(null, true);
    }
  }

  async function handleSwitchSpace(spaceId: string) {
    if (snapshot?.active_space_id === spaceId) return;
    await flushPendingEdits();
    historyStack = [];
    historyIndex = -1;
    openTabs = [];
    activeTabId = null;
    selectedObjectId = null;
    activeObjectDetail = null;
    backlinks = [];
    try {
      await refreshSnapshot(null, spaceId);
    } catch (err) {
      showError(err);
    }
  }

  async function handleCreateSpace(
    input: CreateSpaceInput,
    landingTypeKey: string | null = null
  ): Promise<Space | null> {
    errorBanner = null;
    try {
      const created = await createSpace(input);
      await handleSwitchSpace(created.id);
      if (landingTypeKey && snapshot) {
        const landingType = snapshot.object_types.find((t) => t.key === landingTypeKey);
        if (landingType) {
          await openCollection(landingType.id);
        }
      }
      return created;
    } catch (err) {
      showError(err);
      return null;
    }
  }

  async function handleImportSpaceFromFolder(
    fileList: FileList,
    preferredName?: string,
    preferredIcon?: string
  ): Promise<boolean> {
    errorBanner = null;
    try {
      await flushPendingEdits();
      const prepared = await prepareFolderImport(fileList);
      if (prepared.files.length === 0) {
        pushToast("No Markdown (.md) or text (.txt) files found in that folder.", {
          tone: "danger",
        });
        return false;
      }
      const spaceName = preferredName?.trim() || prepared.folderName;
      const result = await importSpaceFromFolder(
        {
          space_name: spaceName,
          icon: preferredIcon,
          files: prepared.files,
        },
        prepared.skippedCount
      );
      historyStack = [];
      historyIndex = -1;
      selectedObjectId = null;
      activeObjectDetail = null;
      backlinks = [];
      await refreshSnapshot(result.first_object_id, result.space.id);
      const skipSuffix =
        result.skipped_count > 0 ? ` · ${result.skipped_count} skipped` : "";
      pushToast(
        `Imported "${result.space.name}" (${result.imported_count} files${skipSuffix})`,
        { tone: "success", durationMs: 4200 }
      );
      return true;
    } catch (err) {
      showError(err);
      return false;
    }
  }

  async function handleOpenLinkedFolder(
    preferredName?: string,
    preferredIcon?: string
  ): Promise<boolean> {
    errorBanner = null;
    try {
      const pickedPath = await pickNativeFolder();
      if (!pickedPath) return false;
      await flushPendingEdits();
      const result = await openLinkedFolderSpace({
        root_path: pickedPath,
        name: preferredName,
        icon: preferredIcon,
      });
      historyStack = [];
      historyIndex = -1;
      selectedObjectId = null;
      activeObjectDetail = null;
      backlinks = [];
      diskConflict = null;
      await refreshSnapshot(result.first_object_id, result.space.id);
      const summary =
        result.added + result.updated + result.removed > 0
          ? `+${result.added} · ~${result.updated} · -${result.removed}`
          : "indexed";
      const truncSuffix = result.truncated ? " · capped at 5000 files" : "";
      pushToast(`Opened live folder "${result.space.name}" (${summary}${truncSuffix})`, {
        tone: "success",
        durationMs: 4200,
      });
      return true;
    } catch (err) {
      showError(err);
      return false;
    }
  }

  async function handleSyncActiveSpace() {
    if (!snapshot || !isLinkedSpace || isSyncingSpace) return;
    isSyncingSpace = true;
    errorBanner = null;
    try {
      if (!diskConflict) {
        await flushPendingEdits();
      }
      const res = await syncLinkedSpace(snapshot.active_space_id);
      const updatedSnap = await loadWorkspaceSnapshot(snapshot.active_space_id);
      snapshot = updatedSnap;
      if (selectedObjectId && updatedSnap.objects.some((o) => o.id === selectedObjectId)) {
        const fresh = await getObjectDetail(selectedObjectId);
        activeObjectDetail = fresh;
        titleDraft = fresh.object.title;
        diskConflict = null;
      } else if (selectedObjectId) {
        diskConflict = null;
        await selectObject(updatedSnap.objects[0]?.id ?? null, false);
      }
      const changes = res.added + res.updated + res.removed;
      const msg =
        changes === 0
          ? "Folder is up to date"
          : `Synced folder (+${res.added} · ~${res.updated} · -${res.removed})`;
      pushToast(msg, { tone: changes === 0 ? "default" : "success", durationMs: 3200 });
    } catch (err) {
      showError(err);
    } finally {
      isSyncingSpace = false;
    }
  }

  async function handleReloadFromDisk() {
    if (!diskConflict) return;
    const targetId = diskConflict.objectId;
    errorBanner = null;
    try {
      blockEditorRef?.discardPending?.();
      const fresh = await reloadObjectFromDisk(targetId);
      if (selectedObjectId === targetId) {
        activeObjectDetail = fresh;
        titleDraft = fresh.object.title;
      }
      diskConflict = null;
      pushToast("Reloaded latest file from disk", { tone: "success", durationMs: 2600 });
    } catch (err) {
      showError(err);
    }
  }

  async function handleExternalVaultChange(spaceId: string) {
    if (!snapshot || snapshot.active_space_id !== spaceId || !isLinkedSpace) return;
    if (isSyncingSpace) {
      queuedWatcherSync = true;
      return;
    }
    isSyncingSpace = true;
    try {
      const openId = viewMode.kind === "object" ? selectedObjectId : null;
      const res = await syncLinkedSpace(spaceId, openId);
      const updatedSnap = await loadWorkspaceSnapshot(spaceId);
      if (snapshot?.active_space_id !== spaceId) return;
      snapshot = updatedSnap;

      if (openId) {
        const disk = await checkObjectDiskStatus(openId).catch(() => null);
        if (selectedObjectId === openId && disk) {
          const isEditorDirty = Boolean(blockEditorRef?.isDirty?.());
          if (disk.status === "modified") {
            if (!isEditorDirty && !diskConflict) {
              const fresh = await reloadObjectFromDisk(openId);
              if (selectedObjectId === openId) {
                activeObjectDetail = fresh;
                titleDraft = fresh.object.title;
              }
              pushToast(`Updated "${fresh.object.title || "Untitled"}" from disk`, {
                durationMs: 2600,
              });
            } else {
              diskConflict = {
                objectId: openId,
                kind: isEditorDirty ? "conflict" : "modified",
                message: isEditorDirty
                  ? "This file changed on disk while you have unsaved edits."
                  : "This file changed on disk outside karsabase.",
                pendingBlocks: diskConflict?.pendingBlocks,
              };
            }
          } else if (disk.status === "missing") {
            if (isEditorDirty || diskConflict) {
              diskConflict = {
                objectId: openId,
                kind: "modified",
                message: "This file was removed or moved on disk.",
                pendingBlocks: diskConflict?.pendingBlocks,
              };
            } else {
              await syncLinkedSpace(spaceId, null);
              const cleanSnap = await loadWorkspaceSnapshot(spaceId);
              if (snapshot?.active_space_id === spaceId) {
                snapshot = cleanSnap;
                diskConflict = null;
                await selectObject(cleanSnap.objects[0]?.id ?? null, false);
                pushToast("Open file was removed on disk", { durationMs: 3000 });
              }
            }
          }
        }
      } else if (viewMode.kind === "collection") {
        await loadCollectionData(viewMode.typeId);
      }

      const delta = res.added + res.updated + res.removed;
      if (delta > 0 && !openId) {
        pushToast(`Synced (+${res.added} · ~${res.updated} · -${res.removed})`, {
          durationMs: 2600,
        });
      }
    } catch {
      // avoid spamming modal errors for transient background watcher ticks
    } finally {
      isSyncingSpace = false;
      if (queuedWatcherSync) {
        queuedWatcherSync = false;
        void handleExternalVaultChange(spaceId);
      }
    }
  }

  async function handleOverwriteDisk() {
    if (!diskConflict?.pendingBlocks) return;
    const targetId = diskConflict.objectId;
    const blocksToWrite = diskConflict.pendingBlocks;
    errorBanner = null;
    beginSaving();
    let ok = false;
    try {
      const saved = await saveObjectBlocks({
        object_id: targetId,
        blocks: blocksToWrite,
        force_overwrite: true,
      });
      ok = true;
      if (activeObjectDetail?.object.id === targetId) {
        activeObjectDetail = { ...activeObjectDetail, blocks: saved };
      }
      diskConflict = null;
      pushToast("Overwrote file on disk with your version", { tone: "success", durationMs: 2600 });
    } catch (err) {
      showError(err);
    } finally {
      finishSaving(ok);
    }
  }

  async function handleCopyRelativePathById(objectId: string) {
    const rel = snapshot?.objects.find((o) => o.id === objectId)?.file_rel_path;
    if (!rel) return;
    showMoreMenu = false;
    try {
      await navigator.clipboard.writeText(rel);
      pushToast(`Copied "${rel}"`, { tone: "success", durationMs: 2200 });
    } catch {
      showError(`Could not copy path: ${rel}`);
    }
  }

  async function handleCopyRelativePath() {
    if (!selectedObjectId) return;
    await handleCopyRelativePathById(selectedObjectId);
  }

  async function handleDeleteSpace(spaceId: string) {
    errorBanner = null;
    const target = snapshot?.spaces.find((s) => s.id === spaceId);
    try {
      await deleteSpace(spaceId);
      const nextSpaceId =
        snapshot?.active_space_id === spaceId ? null : snapshot?.active_space_id;
      const updated = await loadWorkspaceSnapshot(nextSpaceId);
      snapshot = updated;
      if (target?.source_kind === "folder") {
        pushToast(`Unlinked "${target.name}" (files untouched on disk)`, { durationMs: 3600 });
      }
    } catch (err) {
      showError(err);
    }
  }

  async function handleOpenArchive() {
    if (!snapshot) return;
    errorBanner = null;
    try {
      archivedItems = await listArchivedObjects(snapshot.active_space_id);
      showArchiveModal = true;
    } catch (err) {
      showError(err);
    }
  }

  async function handleRestoreArchived(objectId: string) {
    errorBanner = null;
    try {
      const restored = await archiveObject(objectId, false);
      archivedItems = archivedItems.filter((item) => item.id !== objectId);
      if (snapshot) {
        snapshot = {
          ...snapshot,
          objects: [restored, ...snapshot.objects],
        };
      }
      if (viewMode.kind === "collection") {
        await loadCollectionData(viewMode.typeId);
      }
      pushToast(`Restored "${restored.title || "Untitled"}"`, { tone: "success" });
    } catch (err) {
      showError(err);
    }
  }

  async function handleDeleteArchived(objectId: string) {
    errorBanner = null;
    const deletedTitle =
      archivedItems.find((item) => item.id === objectId)?.title || "Untitled";
    try {
      await deleteObject(objectId);
      archivedItems = archivedItems.filter((item) => item.id !== objectId);
      pushToast(
        isLinkedSpace
          ? `Moved "${deletedTitle}" to Recycle Bin`
          : `Deleted "${deletedTitle}"`,
        { tone: "danger" }
      );
    } catch (err) {
      showError(err);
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
      if (activeTabId && openTabs.length > 1) {
        e.preventDefault();
        void handleCloseTab(activeTabId);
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

  async function checkForAppUpdate() {
    try {
      const result = await checkForUpdate(false);
      if (result?.available && result.latest_version && result.release_url) {
        availableUpdate = result;
      }
    } catch {
      // Offline or GitHub unreachable: stay quiet and retry on a later launch.
    }
  }

  async function handleOpenUpdate() {
    const url = availableUpdate?.release_url;
    if (!url) return;
    try {
      await openReleasePage(url);
    } catch {
      pushToast(
        "Could not open the release page. Visit github.com/ghifarizuhir/karsabase/releases",
        { tone: "danger" }
      );
    }
  }

  onMount(() => {
    window.addEventListener("keydown", handleGlobalKeydown);
    void initSettings();
    void checkForAppUpdate();
    void refreshSnapshot().catch(showError);
    void listenVaultFsChanged((payload) => {
      void handleExternalVaultChange(payload.space_id);
    }).then((unlisten) => {
      unlistenVaultFs = unlisten;
    });
    void listenPairingRequested((pairing) => {
      if (!showSettingsModal) {
        incomingPairing = pairing;
      }
    }).then((unlisten) => {
      unlistenPairingReq = unlisten;
    });
    void listenLocalApiDataChanged((payload) => {
      void handleLocalApiDataChange(payload.space_id, payload.object_id);
    }).then((unlisten) => {
      unlistenLocalApiData = unlisten;
    });
    startDbVersionPolling();
  });

  let lastDbDataVersion: number | null = null;
  let dbVersionPollTimer: ReturnType<typeof setInterval> | null = null;

  function startDbVersionPolling() {
    if (dbVersionPollTimer) return;
    void getDbDataVersion()
      .then((v) => {
        if (v !== null) lastDbDataVersion = v;
      })
      .catch(() => {});
    dbVersionPollTimer = setInterval(() => {
      if (typeof document !== "undefined" && document.hidden) return;
      void pollDbDataVersion();
    }, 4000);
  }

  async function pollDbDataVersion() {
    try {
      const next = await getDbDataVersion();
      if (next === null) return;
      if (lastDbDataVersion === null) {
        lastDbDataVersion = next;
        return;
      }
      if (next === lastDbDataVersion) return;
      lastDbDataVersion = next;
      const spaceId = snapshot?.active_space_id;
      if (!spaceId) return;
      const updatedSnap = await loadWorkspaceSnapshot(spaceId);
      if (snapshot?.active_space_id !== spaceId) return;
      snapshot = updatedSnap;
      if (viewMode.kind === "object" && selectedObjectId) {
        if (isBoardObject) {
          if (!boardViewRef?.isDirty?.()) {
            await boardViewRef?.reload?.();
          }
        } else if (!blockEditorRef?.isDirty?.()) {
          const fresh = await getObjectDetail(selectedObjectId).catch(() => null);
          if (fresh && selectedObjectId === fresh.object.id) {
            activeObjectDetail = fresh;
            titleDraft = fresh.object.title;
          }
        }
      }
    } catch {
      // Ignore transient polling errors.
    }
  }

  async function handleLocalApiDataChange(spaceId: string, objectId: string) {
    if (!snapshot || snapshot.active_space_id !== spaceId) return;
    try {
      const updatedSnap = await loadWorkspaceSnapshot(spaceId);
      if (snapshot?.active_space_id !== spaceId) return;
      snapshot = updatedSnap;
      if (viewMode.kind === "object" && selectedObjectId === objectId) {
        if (isBoardObject) {
          if (!boardViewRef?.isDirty?.()) {
            await boardViewRef?.reload?.();
          }
        } else {
          const isEditorDirty = Boolean(blockEditorRef?.isDirty?.());
          if (!isEditorDirty) {
            const fresh = await getObjectDetail(objectId).catch(() => null);
            if (fresh && selectedObjectId === objectId) {
              activeObjectDetail = fresh;
              titleDraft = fresh.object.title;
            }
          }
        }
      }
    } catch {
      // Ignore transient refresh errors while editing.
    }
  }

  function openSettingsToTab(tab: "space" | "appearance" | "code" | "diagrams" | "ai_apps" | "local_api" | "shortcuts") {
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
    unlistenVaultFs?.();
    unlistenVaultFs = null;
    unlistenPairingReq?.();
    unlistenPairingReq = null;
    unlistenLocalApiData?.();
    unlistenLocalApiData = null;
    if (dbVersionPollTimer) {
      clearInterval(dbVersionPollTimer);
      dbVersionPollTimer = null;
    }
    if (watchedSpaceId !== null) {
      watchedSpaceId = null;
      void unwatchLinkedSpace().catch(() => {});
    }
    if (titleSaveTimer) clearTimeout(titleSaveTimer);
    if (saveStatusTimer) clearTimeout(saveStatusTimer);
    for (const t of toastTimers.values()) clearTimeout(t);
    toastTimers.clear();
  });

  async function handleCreateObject(
    typeId: string,
    initialProp?: { propertyId: string; valueJson: string },
    folderPath?: string
  ) {
    if (!snapshot) return;
    errorBanner = null;
    try {
      await flushPendingEdits();
      const created = await createObject({
        space_id: snapshot.active_space_id,
        type_id: typeId,
        title: "",
        folder_path: folderPath,
      });
      if (initialProp) {
        const pv = await setPropertyValue({
          object_id: created.object.id,
          property_id: initialProp.propertyId,
          value_json: initialProp.valueJson,
        });
        created.property_values = [pv];
      }
      const nextFolders = created.object.folder_path
        ? Array.from(
            new Set([
              ...snapshot.folders,
              ...collectAncestorFolderPaths(created.object.folder_path),
            ])
          ).sort((a, b) => a.toLowerCase().localeCompare(b.toLowerCase()))
        : snapshot.folders;
      snapshot = {
        ...snapshot,
        objects: [created.object, ...snapshot.objects],
        folders: nextFolders,
      };
      if (activeTypeFilter && activeTypeFilter !== typeId) {
        activeTypeFilter = typeId;
      }
      selectedObjectId = created.object.id;
      activeObjectDetail = created;
      backlinks = [];
      titleDraft = created.object.title;
      closeMenus();

      const entry: NavEntry = { kind: "object", objectId: created.object.id };
      viewMode = entry;
      ensureTab(entry);
      pushHistory(entry);

      await tick();
      titleInputEl?.focus();
    } catch (err) {
      showError(err);
    }
  }

  async function persistTitle(objectId: string, nextTitle: string) {
    if (!snapshot) return;
    beginSaving();
    let ok = false;
    try {
      const updated = await updateObject({ id: objectId, title: nextTitle });
      ok = true;
      snapshot = {
        ...snapshot,
        objects: snapshot.objects.map((o) => (o.id === objectId ? updated : o)),
      };
      if (activeObjectDetail?.object.id === objectId) {
        activeObjectDetail = { ...activeObjectDetail, object: updated };
      }
      collectionItems = collectionItems.map((ci) =>
        ci.object.id === objectId ? { ...ci, object: updated } : ci
      );
    } catch (err) {
      showError(err);
    } finally {
      finishSaving(ok);
    }
  }

  function handleTitleInput(e: Event) {
    const val = (e.currentTarget as HTMLInputElement).value;
    titleDraft = val;
    const targetId = selectedObjectId;
    if (!targetId || !snapshot) return;

    snapshot = {
      ...snapshot,
      objects: snapshot.objects.map((o) =>
        o.id === targetId ? { ...o, title: val } : o
      ),
    };

    if (titleSaveTimer) clearTimeout(titleSaveTimer);
    titleSaveTimer = setTimeout(() => {
      titleSaveTimer = null;
      void persistTitle(targetId, val);
    }, 300);
  }

  function handleTitleBlur() {
    if (titleSaveTimer) {
      clearTimeout(titleSaveTimer);
      titleSaveTimer = null;
    }
    if (selectedObjectId) {
      void persistTitle(selectedObjectId, titleDraft);
    }
  }

  function handleTitleKeydown(e: KeyboardEvent) {
    if (e.key === "Enter") {
      e.preventDefault();
      (e.currentTarget as HTMLInputElement).blur();
    }
  }

  async function handleUpdateIcon(icon: string) {
    if (!selectedObjectId || !snapshot) return;
    showIconPicker = false;
    try {
      const updated = await updateObject({ id: selectedObjectId, icon });
      snapshot = {
        ...snapshot,
        objects: snapshot.objects.map((o) => (o.id === updated.id ? updated : o)),
      };
      if (activeObjectDetail?.object.id === updated.id) {
        activeObjectDetail = { ...activeObjectDetail, object: updated };
      }
    } catch (err) {
      showError(err);
    }
  }

  async function handleUpdateCover(cover: string) {
    if (!selectedObjectId) return;
    showCoverPicker = false;
    try {
      await updateObject({ id: selectedObjectId, cover });
      if (activeObjectDetail?.object.id === selectedObjectId) {
        activeObjectDetail = { ...activeObjectDetail, cover };
      }
    } catch (err) {
      showError(err);
    }
  }

  async function handleExportMarkdownById(objectId: string) {
    const targetObj = snapshot?.objects.find((o) => o.id === objectId);
    if (!targetObj) return;
    showMoreMenu = false;
    errorBanner = null;
    try {
      if (objectId === selectedObjectId) {
        await flushPendingEdits();
      }
      const md = await exportObjectMarkdown(objectId);
      const rawTitle = (
        objectId === selectedObjectId ? titleDraft || targetObj.title : targetObj.title
      ).trim() || "untitled";
      const fileName = `${rawTitle.toLowerCase().replace(/[^a-z0-9]+/g, "-").replace(/^-+|-+$/g, "") || "untitled"}.md`;
      const blob = new Blob([md], { type: "text/markdown;charset=utf-8" });
      const url = URL.createObjectURL(blob);
      const a = document.createElement("a");
      a.href = url;
      a.download = fileName;
      document.body.appendChild(a);
      a.click();
      a.remove();
      URL.revokeObjectURL(url);
      pushToast(`Exported "${fileName}"`, { tone: "success" });
    } catch (err) {
      showError(err);
    }
  }

  async function handleExportMarkdown() {
    if (!activeObjectDetail) return;
    await handleExportMarkdownById(activeObjectDetail.object.id);
  }

  async function handleImportMarkdown(file: File) {
    if (!snapshot) return;
    errorBanner = null;
    try {
      const markdown = await file.text();
      const title = file.name.replace(/\.(md|markdown|txt)$/i, "").trim() || "Imported Note";
      const targetTypeId =
        activeTypeFilter ??
        snapshot.object_types.find((t) => t.key === "page")?.id ??
        snapshot.object_types[0]?.id;
      if (!targetTypeId) return;

      const imported = await importMarkdownObject({
        space_id: snapshot.active_space_id,
        type_id: targetTypeId,
        title,
        markdown,
      });

      snapshot = {
        ...snapshot,
        objects: [imported.object, ...snapshot.objects],
      };
      selectedObjectId = imported.object.id;
      activeObjectDetail = imported;
      backlinks = [];
      titleDraft = imported.object.title;
      const entry: NavEntry = { kind: "object", objectId: imported.object.id };
      viewMode = entry;
      pushHistory(entry);
      pushToast(`Imported "${imported.object.title || "Untitled"}"`, { tone: "success" });
    } catch (err) {
      showError(err);
    }
  }

  async function handleChangeObjectType(newTypeId: string) {
    if (!selectedObjectId || !snapshot) return;
    errorBanner = null;
    try {
      const updated = await updateObject({
        id: selectedObjectId,
        type_id: newTypeId,
      });
      snapshot = {
        ...snapshot,
        objects: snapshot.objects.map((o) =>
          o.id === updated.id ? updated : o
        ),
      };
      if (activeObjectDetail?.object.id === updated.id) {
        activeObjectDetail = { ...activeObjectDetail, object: updated };
      }
    } catch (err) {
      showError(err);
    }
  }

  async function handleArchiveObjectById(id: string) {
    if (!snapshot) return;
    showMoreMenu = false;
    errorBanner = null;
    try {
      const wasSelected = id === selectedObjectId;
      const archivedTitle =
        snapshot.objects.find((o) => o.id === id)?.title || "Untitled";
      await archiveObject(id, true);
      removeObjectFromTabs(id);
      const remaining = snapshot.objects.filter((o) => o.id !== id);
      snapshot = { ...snapshot, objects: remaining };
      if (wasSelected) {
        const nextList = activeTypeFilter
          ? remaining.filter((o) => o.type_id === activeTypeFilter)
          : remaining;
        if (nextList[0] ?? remaining[0]) {
          await selectObject((nextList[0] ?? remaining[0]).id);
        } else {
          await openCollection(activeTypeFilter);
        }
      }
      pushToast(`Archived "${archivedTitle}"`, {
        actionLabel: "Undo",
        durationMs: 4800,
        onAction: async () => {
          try {
            const restored = await archiveObject(id, false);
            if (snapshot && !snapshot.objects.some((o) => o.id === restored.id)) {
              snapshot = { ...snapshot, objects: [restored, ...snapshot.objects] };
            }
            await selectObject(restored.id);
            pushToast(`Restored "${restored.title || "Untitled"}"`, { tone: "success" });
          } catch (undoErr) {
            showError(undoErr);
          }
        },
      });
    } catch (err) {
      showError(err);
    }
  }

  async function handleArchiveCurrent() {
    if (!selectedObjectId) return;
    await handleArchiveObjectById(selectedObjectId);
  }

  async function handleDeleteObjectById(id: string) {
    if (!snapshot) return;
    showMoreMenu = false;
    confirmDelete = false;
    errorBanner = null;
    try {
      const wasSelected = id === selectedObjectId;
      const deletedTitle =
        snapshot.objects.find((o) => o.id === id)?.title || "Untitled";
      await deleteObject(id);
      removeObjectFromTabs(id);
      const remaining = snapshot.objects.filter((o) => o.id !== id);
      snapshot = { ...snapshot, objects: remaining };
      if (wasSelected) {
        const nextList = activeTypeFilter
          ? remaining.filter((o) => o.type_id === activeTypeFilter)
          : remaining;
        if (nextList[0] ?? remaining[0]) {
          await selectObject((nextList[0] ?? remaining[0]).id);
        } else {
          await openCollection(activeTypeFilter);
        }
      }
      pushToast(
        isLinkedSpace
          ? `Moved "${deletedTitle}" to Recycle Bin`
          : `Deleted "${deletedTitle}"`,
        { tone: "danger" }
      );
    } catch (err) {
      showError(err);
    }
  }

  async function handleDeleteCurrent() {
    if (!selectedObjectId || !snapshot) return;
    if (!confirmDelete) {
      confirmDelete = true;
      return;
    }
    await handleDeleteObjectById(selectedObjectId);
  }

  async function handleSavePropertyForObject(
    objectId: string,
    propertyId: string,
    valueJson: string
  ) {
    errorBanner = null;
    beginSaving();
    let ok = false;
    try {
      const saved = await setPropertyValue({
        object_id: objectId,
        property_id: propertyId,
        value_json: valueJson,
      });
      ok = true;

      if (activeObjectDetail?.object.id === objectId) {
        const exists = activeObjectDetail.property_values.some(
          (pv) => pv.property_id === propertyId
        );
        const nextValues = exists
          ? activeObjectDetail.property_values.map((pv) =>
              pv.property_id === propertyId ? saved : pv
            )
          : [...activeObjectDetail.property_values, saved];
        activeObjectDetail = {
          ...activeObjectDetail,
          property_values: nextValues,
        };
      }

      collectionItems = collectionItems.map((ci) => {
        if (ci.object.id !== objectId) return ci;
        const exists = ci.property_values.some(
          (pv) => pv.property_id === propertyId
        );
        const nextValues = exists
          ? ci.property_values.map((pv) =>
              pv.property_id === propertyId ? saved : pv
            )
          : [...ci.property_values, saved];
        return { ...ci, property_values: nextValues };
      });
    } catch (err) {
      showError(err);
    } finally {
      finishSaving(ok);
    }
  }

  async function handleSaveProperty(propertyId: string, valueJson: string) {
    if (!selectedObjectId) return;
    await handleSavePropertyForObject(selectedObjectId, propertyId, valueJson);
  }

  async function handlePromoteBoardCard(card: CardElement): Promise<ObjectSummary | null> {
    if (!snapshot) return null;
    errorBanner = null;
    const noteType =
      snapshot.object_types.find((t) => t.key === "note") ??
      snapshot.object_types.find((t) => t.key === "page") ??
      snapshot.object_types.find((t) => t.layout !== "board");
    if (!noteType) {
      showError("No Note or Page object type found in this space.");
      return null;
    }
    try {
      const { title, blocks } = cardTextToNote(card.text);
      const created = await createObject({
        space_id: snapshot.active_space_id,
        type_id: noteType.id,
        title,
      });
      await saveObjectBlocks({
        object_id: created.object.id,
        blocks: blocks.map((b) => ({
          block_type: b.block_type,
          content_json: JSON.stringify([{ text: b.text }]),
          props_json:
            b.block_type === "todo" ? JSON.stringify({ checked: Boolean(b.checked) }) : "{}",
        })),
      });
      snapshot = {
        ...snapshot,
        objects: [created.object, ...snapshot.objects],
      };
      pushToast(`Created ${noteType.name}: ${title}`, {
        tone: "success",
        actionLabel: "Open",
        onAction: () => selectObject(created.object.id),
      });
      return created.object;
    } catch (err) {
      showError(err);
      return null;
    }
  }

  async function handleSaveBlocks(blocks: BlockInput[]) {
    const objectId = activeObjectDetail?.object.id;
    if (!objectId) return;
    errorBanner = null;
    beginSaving();
    let ok = false;
    try {
      const saved = await saveObjectBlocks({ object_id: objectId, blocks });
      ok = true;
      if (activeObjectDetail?.object.id === objectId) {
        activeObjectDetail = { ...activeObjectDetail, blocks: saved };
      }
      if (diskConflict?.objectId === objectId) {
        diskConflict = null;
      }
    } catch (err) {
      const msg = err instanceof Error ? err.message : String(err);
      if (msg.includes("CONFLICT:")) {
        diskConflict = {
          objectId,
          kind: "conflict",
          message: "File changed on disk outside karsabase. Changes were not overwritten.",
          pendingBlocks: blocks,
        };
      } else {
        showError(err);
      }
    } finally {
      finishSaving(ok);
    }
  }

  async function handleCreateFolder(path: string): Promise<boolean> {
    if (!snapshot) return false;
    errorBanner = null;
    try {
      const normalized = await createFolder({
        space_id: snapshot.active_space_id,
        path,
      });
      const updated = await loadWorkspaceSnapshot(snapshot.active_space_id);
      snapshot = updated;
      pushToast(`Created folder "${normalized}"`, { tone: "success" });
      return true;
    } catch (err) {
      showError(err);
      return false;
    }
  }

  async function handleRenameFolder(oldPath: string, newPath: string): Promise<boolean> {
    if (!snapshot) return false;
    errorBanner = null;
    try {
      await renameFolder({
        space_id: snapshot.active_space_id,
        old_path: oldPath,
        new_path: newPath,
      });
      const updated = await loadWorkspaceSnapshot(snapshot.active_space_id);
      snapshot = updated;
      if (activeObjectDetail) {
        const fresh = updated.objects.find((o) => o.id === activeObjectDetail?.object.id);
        if (fresh) {
          activeObjectDetail = { ...activeObjectDetail, object: fresh };
        }
      }
      return true;
    } catch (err) {
      showError(err);
      return false;
    }
  }

  async function handleDeleteFolder(path: string) {
    if (!snapshot) return;
    errorBanner = null;
    try {
      await deleteFolder({
        space_id: snapshot.active_space_id,
        path,
      });
      const updated = await loadWorkspaceSnapshot(snapshot.active_space_id);
      snapshot = updated;
      if (activeObjectDetail) {
        const fresh = updated.objects.find((o) => o.id === activeObjectDetail?.object.id);
        if (fresh) {
          activeObjectDetail = { ...activeObjectDetail, object: fresh };
        }
      }
      pushToast(`Removed folder "${path}" (files kept)`, { tone: "default" });
    } catch (err) {
      showError(err);
    }
  }

  async function handleMoveObjectToFolder(objectId: string, folderPath: string) {
    if (!snapshot) return;
    const norm = normalizeFolderPath(folderPath);
    const existing = snapshot.objects.find((o) => o.id === objectId);
    if (!existing || normalizeFolderPath(existing.folder_path || "") === norm) return;
    errorBanner = null;
    try {
      const updatedObj = await updateObject({ id: objectId, folder_path: norm });
      const nextFolders = norm
        ? Array.from(
            new Set([...snapshot.folders, ...collectAncestorFolderPaths(norm)])
          ).sort((a, b) => a.toLowerCase().localeCompare(b.toLowerCase()))
        : snapshot.folders;
      snapshot = {
        ...snapshot,
        objects: snapshot.objects.map((o) => (o.id === objectId ? updatedObj : o)),
        folders: nextFolders,
      };
      if (activeObjectDetail?.object.id === objectId) {
        activeObjectDetail = { ...activeObjectDetail, object: updatedObj };
      }
      pushToast(
        norm ? `Moved to "${norm}"` : "Moved to root",
        { tone: "success", durationMs: 2200 }
      );
    } catch (err) {
      showError(err);
    }
  }

  async function handleCreateType(
    input: CreateObjectTypeInput
  ): Promise<ObjectType | null> {
    errorBanner = null;
    try {
      const created = await createObjectType(input);
      if (snapshot) {
        snapshot = {
          ...snapshot,
          object_types: [...snapshot.object_types, created],
        };
      }
      return created;
    } catch (err) {
      showError(err);
      return null;
    }
  }

  async function handleCreatePropertyDef(
    input: CreatePropertyDefInput
  ): Promise<PropertyDef | null> {
    errorBanner = null;
    try {
      const created = await createPropertyDef(input);
      const updatedSnap = await loadWorkspaceSnapshot(snapshot?.active_space_id);
      snapshot = updatedSnap;
      return created;
    } catch (err) {
      showError(err);
      return null;
    }
  }

  async function handleSaveView(
    input: CreateViewInput
  ): Promise<ViewDef | null> {
    errorBanner = null;
    try {
      const created = await createView(input);
      collectionViews = [...collectionViews, created];
      return created;
    } catch (err) {
      showError(err);
      return null;
    }
  }

  async function handleDeleteView(viewId: string) {
    errorBanner = null;
    try {
      await deleteView(viewId);
      collectionViews = collectionViews.filter((v) => v.id !== viewId);
    } catch (err) {
      showError(err);
    }
  }
</script>

<div class="app-frame">
  <TitleBar
    {canGoBack}
    {canGoForward}
    {showSidebar}
    tabOffsetPx={workspaceOffsetPx}
    tabs={titleBarTabs}
    {activeTabId}
    objectTypes={snapshot?.object_types ?? []}
    spaces={snapshot?.spaces ?? []}
    activeSpaceId={snapshot?.active_space_id ?? ""}
    addMenuOpen={showAddTabMenu}
    spacesMenuOpen={showSpacesMenu}
    onToggleSidebar={() => (showSidebar = !showSidebar)}
    onSelectSpace={handleSwitchSpace}
    onCreateSpace={handleCreateSpace}
    onOpenCreateSpaceModal={() => (showCreateSpaceModal = true)}
    onOpenLinkedFolder={handleOpenLinkedFolder}
    onImportSpaceFolder={handleImportSpaceFromFolder}
    onDeleteSpace={handleDeleteSpace}
    onNavigateBack={() => navigateHistory(-1)}
    onNavigateForward={() => navigateHistory(1)}
    onOpenSearch={() => (showCommandPalette = true)}
    onOpenSettings={() => (showSettingsModal = true)}
    onSelectTab={handleSelectTab}
    onCloseTab={handleCloseTab}
    onCreateObject={(typeId) => handleCreateObject(typeId)}
    onOpenAllObjects={() => openCollection(null)}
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
        spaceId={snapshot?.active_space_id ?? ""}
        spaceName={activeSpace?.name ?? "karsabase"}
        objectTypes={snapshot?.object_types ?? []}
        objects={snapshot?.objects ?? []}
        folders={snapshot?.folders ?? []}
        {activeTypeFilter}
        isCollectionActive={viewMode.kind === "collection"}
        selectedObjectId={viewMode.kind === "object" ? selectedObjectId : null}
        showSpacesRail={false}
        {isLinkedSpace}
        {isSyncingSpace}
        onSyncSpace={handleSyncActiveSpace}
        availableUpdateVersion={availableUpdate?.available
          ? availableUpdate.latest_version
          : null}
        onOpenUpdate={handleOpenUpdate}
        onOpenCollection={(tid) => openCollection(tid)}
        onSetTypeFilter={handleSetTypeFilter}
        onOpenArchive={handleOpenArchive}
        onOpenSettings={() => (showSettingsModal = true)}
        onImportMarkdown={handleImportMarkdown}
        onSelectObject={(oid) => selectObject(oid)}
        onCreateObject={(tid, fp) => handleCreateObject(tid, undefined, fp)}
        onCreateType={handleCreateType}
        onCreateFolder={handleCreateFolder}
        onRenameFolder={handleRenameFolder}
        onDeleteFolder={handleDeleteFolder}
        onMoveObjectToFolder={handleMoveObjectToFolder}
        onCopyRelativePath={handleCopyRelativePathById}
        onExportMarkdown={handleExportMarkdownById}
        onArchiveObject={handleArchiveObjectById}
        onDeleteObject={handleDeleteObjectById}
      />
    </div>
  </div>

  <main class="workspace">
    {#if saveStatus !== "idle" || (viewMode.kind === "object" && selectedObject)}
    <header class="topbar" class:is-board={Boolean(activeObjectDetail && isBoardObject)}>
      {#if activeObjectDetail && isBoardObject}
        <div class="topbar-left">
          <input
            bind:this={titleInputEl}
            class="board-title-input"
            type="text"
            placeholder="Untitled board"
            value={titleDraft}
            oninput={handleTitleInput}
            onblur={handleTitleBlur}
            onkeydown={handleTitleKeydown}
          />
          <button
            type="button"
            class="meta-link board-type-badge"
            onclick={() => openCollection(selectedType?.id ?? null)}
          >
            {selectedType?.name ?? "Board"}
          </button>
        </div>
      {/if}
      <div class="topbar-right">
        {#if saveStatus !== "idle"}
          <span
            class="save-status"
            class:saving={saveStatus === "saving"}
            class:saved={saveStatus === "saved"}
            transition:fade={{ duration: 150 }}
          >
            {saveStatus === "saving" ? "Saving…" : "Saved"}
          </span>
        {/if}

        {#if viewMode.kind === "object" && selectedObject}
          <button
            type="button"
            class="ghost-btn"
            class:active={showInspector}
            title="Properties & Backlinks"
            onclick={() => (showInspector = !showInspector)}
          >
            <Icon name="info" size={16} />
          </button>

          <div class="more-wrap">
            <button
              type="button"
              class="ghost-btn"
              class:active={showMoreMenu}
              title="More actions"
              onclick={() => {
                showMoreMenu = !showMoreMenu;
                confirmDelete = false;
              }}
            >
              <Icon name="more" size={16} />
            </button>

            {#if showMoreMenu}
              <div class="more-menu">
                {#if isLinkedSpace && selectedObject.file_rel_path}
                  <button
                    type="button"
                    class="more-item"
                    onclick={handleCopyRelativePath}
                  >
                    <Icon name="copy" size={14} color="var(--text-secondary)" />
                    <span>Copy relative path</span>
                  </button>
                {/if}
                <button
                  type="button"
                  class="more-item"
                  onclick={handleExportMarkdown}
                >
                  <Icon name="download" size={14} color="var(--text-secondary)" />
                  <span>Export as Markdown</span>
                </button>
                {#if !isLinkedSpace}
                  <button
                    type="button"
                    class="more-item"
                    onclick={handleArchiveCurrent}
                  >
                    <Icon name="archive" size={14} color="var(--text-secondary)" />
                    <span>Archive</span>
                  </button>
                {/if}
                <div class="more-divider"></div>
                <button
                  type="button"
                  class="more-item danger"
                  class:armed={confirmDelete}
                  onclick={handleDeleteCurrent}
                >
                  <Icon name="trash" size={14} color={confirmDelete ? "#fecaca" : "#f87171"} />
                  <span>
                    {#if isLinkedSpace}
                      {confirmDelete ? "Click again to trash" : "Move to Recycle Bin"}
                    {:else}
                      {confirmDelete ? "Click again to delete" : "Delete"}
                    {/if}
                  </span>
                </button>
              </div>
            {/if}
          </div>
        {/if}
      </div>
    </header>
    {/if}

    {#if diskConflict && diskConflict.objectId === selectedObjectId}
      <div class="conflict-banner">
        <span class="conflict-msg">{diskConflict.message}</span>
        <div class="conflict-actions">
          <button type="button" class="conflict-btn primary" onclick={handleReloadFromDisk}>
            Reload from disk
          </button>
          {#if diskConflict.kind === "conflict" && diskConflict.pendingBlocks}
            <button type="button" class="conflict-btn warn" onclick={handleOverwriteDisk}>
              Overwrite disk
            </button>
          {/if}
          <button
            type="button"
            class="conflict-btn"
            aria-label="Dismiss notice"
            onclick={() => (diskConflict = null)}
          >
            <Icon name="x" size={13} />
          </button>
        </div>
      </div>
    {/if}

    {#if errorBanner}
      <div class="error-banner">
        <span>{errorBanner}</span>
        <button type="button" onclick={() => (errorBanner = null)}>
          <Icon name="x" size={14} />
        </button>
      </div>
    {/if}

    {#if viewMode.kind === "collection" && snapshot}
      {#key activeCollectionType?.id ?? "all"}
        <div class="collection-fade">
          <CollectionView
            spaceId={snapshot.active_space_id}
            activeType={activeCollectionType}
            objectTypes={snapshot.object_types}
            propertyDefs={snapshot.property_defs}
            items={collectionItems}
            savedViews={collectionViews}
            onOpenObject={(oid) => selectObject(oid)}
            onSelectType={(tid) => openCollection(tid)}
            onCreateType={handleCreateType}
            onUpdateProperty={handleSavePropertyForObject}
            onCreateObject={handleCreateObject}
            onSaveView={handleSaveView}
            onDeleteView={handleDeleteView}
          />
        </div>
      {/key}
    {:else if activeObjectDetail && isBoardObject}
      {#key activeObjectDetail.object.id}
        <div class="collection-fade board-page">
          <BoardView
            bind:this={boardViewRef}
            objectId={activeObjectDetail.object.id}
            boardTitle={titleDraft || activeObjectDetail.object.title || "board"}
            allObjects={snapshot?.objects ?? []}
            objectTypes={snapshot?.object_types ?? []}
            onOpenObject={(oid) => selectObject(oid)}
            onPromoteCard={handlePromoteBoardCard}
            onSaveStart={beginSaving}
            onSaveEnd={(ok, err) => {
              finishSaving(ok);
              if (!ok) showError(err);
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
        {#if activeObjectDetail && activeObjectDetail.cover}
          <div class="cover-banner" style={`background: ${activeObjectDetail.cover}`}>
            <div class="cover-actions">
              <button
                type="button"
                class="cover-btn"
                onclick={() => {
                  showCoverPicker = !showCoverPicker;
                  showIconPicker = false;
                }}
              >
                Change cover
              </button>
              <button
                type="button"
                class="cover-btn"
                onclick={() => handleUpdateCover("")}
              >
                Remove
              </button>
            </div>
          </div>
        {/if}

        <section class="editor-canvas">
          {#if activeObjectDetail}
            {@const heroEmoji = displayObjectEmoji(activeObjectDetail.object.icon)}
            {#key activeObjectDetail.object.id}
            <div class="doc-fade">
            <div class="doc-header">
              <div class="doc-meta-controls">
                {#if heroEmoji}
                  <button
                    type="button"
                    class="doc-emoji-btn"
                    title="Change icon"
                    onclick={() => {
                      showIconPicker = !showIconPicker;
                      showCoverPicker = false;
                    }}
                  >
                    {heroEmoji}
                  </button>
                {/if}

                <div
                  class="doc-quick-add"
                  class:visible={showIconPicker || showCoverPicker}
                >
                  {#if !heroEmoji}
                    <button
                      type="button"
                      class="subtle-meta-btn"
                      onclick={() => {
                        showIconPicker = !showIconPicker;
                        showCoverPicker = false;
                      }}
                    >
                      Add icon
                    </button>
                  {/if}
                  {#if !activeObjectDetail.cover}
                    <button
                      type="button"
                      class="subtle-meta-btn"
                      onclick={() => {
                        showCoverPicker = !showCoverPicker;
                        showIconPicker = false;
                      }}
                    >
                      Add cover
                    </button>
                  {/if}
                </div>

                {#if showIconPicker}
                  <div class="picker-popover">
                    <div class="picker-grid">
                      {#each OBJECT_ICON_PRESETS as em}
                        <button
                          type="button"
                          class="picker-emoji"
                          onclick={() => handleUpdateIcon(em)}
                        >
                          {em}
                        </button>
                      {/each}
                    </div>
                    {#if heroEmoji}
                      <button
                        type="button"
                        class="picker-clear-btn"
                        onclick={() => handleUpdateIcon("")}
                      >
                        Remove icon
                      </button>
                    {/if}
                  </div>
                {/if}

                {#if showCoverPicker}
                  <div class="picker-popover">
                    <div class="cover-swatches">
                      {#each COVER_PRESETS as preset (preset.id)}
                        <button
                          type="button"
                          class="cover-swatch"
                          style={`background: ${preset.value}`}
                          onclick={() => handleUpdateCover(preset.value)}
                        >
                          <span>{preset.label}</span>
                        </button>
                      {/each}
                    </div>
                  </div>
                {/if}
              </div>

              <input
                bind:this={titleInputEl}
                class="doc-title-input"
                type="text"
                placeholder="Untitled"
                value={titleDraft}
                oninput={handleTitleInput}
                onblur={handleTitleBlur}
                onkeydown={handleTitleKeydown}
              />

              <div class="doc-inline-meta">
                <button
                  type="button"
                  class="meta-link"
                  onclick={() => openCollection(selectedType?.id ?? null)}
                >
                  {selectedType?.name ?? "Object"}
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
              objectId={activeObjectDetail.object.id}
              initialBlocks={activeObjectDetail.blocks}
              allObjects={snapshot?.objects ?? []}
              onSaveBlocks={handleSaveBlocks}
              onNavigateObject={(oid) => selectObject(oid)}
              onHeadingsChange={handleHeadingsChange}
            />
            </div>
            {/key}
          {:else if snapshot && snapshot.objects.length === 0}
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
      {#if activeObjectDetail && !isBoardObject && pageHeadings.length > 0}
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
    class:closed={!showInspector || viewMode.kind !== "object"}
    aria-hidden={!showInspector || viewMode.kind !== "object"}
    inert={!showInspector || viewMode.kind !== "object" ? true : undefined}
  >
    <div class="panel-inner">
      <InspectorPanel
        spaceId={snapshot?.active_space_id ?? ""}
        spaceName={activeSpace?.name ?? "—"}
        objectDetail={activeObjectDetail}
        objectTypes={snapshot?.object_types ?? []}
        propertyDefs={snapshot?.property_defs ?? []}
        allObjects={snapshot?.objects ?? []}
        {backlinks}
        onChangeType={handleChangeObjectType}
        onSaveProperty={handleSaveProperty}
        onCreatePropertyDef={handleCreatePropertyDef}
        onNavigateObject={(oid) => selectObject(oid)}
      />
    </div>
  </div>
  </div>
</div>

<ToastHost {toasts} onDismiss={dismissToast} />

{#if showCommandPalette && snapshot}
  <CommandPalette
    spaceId={snapshot.active_space_id}
    objectTypes={snapshot.object_types}
    onClose={() => (showCommandPalette = false)}
    onOpenObject={(oid) => selectObject(oid)}
    onOpenCollection={(tid) => openCollection(tid)}
    onCreateObject={(tid) => handleCreateObject(tid)}
  />
{/if}

{#if showArchiveModal && snapshot}
  <ArchiveModal
    items={archivedItems}
    objectTypes={snapshot.object_types}
    onRestore={handleRestoreArchived}
    onDeleteForever={handleDeleteArchived}
    onClose={() => (showArchiveModal = false)}
  />
{/if}

{#if showCreateSpaceModal}
  <CreateSpaceModal
    onCreateSpace={handleCreateSpace}
    onOpenLinkedFolder={handleOpenLinkedFolder}
    onImportSpaceFolder={handleImportSpaceFromFolder}
    onClose={() => (showCreateSpaceModal = false)}
  />
{/if}

{#if showSettingsModal}
  <SettingsModal
    spaces={snapshot?.spaces ?? []}
    activeSpaceId={snapshot?.active_space_id ?? ""}
    objectCount={snapshot?.objects.length ?? 0}
    initialTab={settingsInitialTab}
    onClose={() => {
      showSettingsModal = false;
      settingsInitialTab = "space";
    }}
  />
{/if}

{#if incomingPairing && !showSettingsModal}
  <div class="pairing-toast" role="alertdialog" aria-label="Agent pairing request">
    <div class="pairing-toast-head">
      <div>
        <div class="pairing-toast-title">Agent pairing: {incomingPairing.app_name}</div>
        <div class="pairing-toast-sub">Review spaces &amp; permissions in Local API</div>
      </div>
      <div class="pairing-toast-code">{incomingPairing.code}</div>
    </div>
    <div class="pairing-toast-actions">
      <button
        type="button"
        class="pairing-toast-dismiss"
        onclick={() => (incomingPairing = null)}
      >
        Dismiss
      </button>
      <button
        type="button"
        class="pairing-toast-open"
        onclick={() => openSettingsToTab("local_api")}
      >
        Review in Settings
      </button>
    </div>
  </div>
{/if}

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

  .topbar {
    height: 40px;
    flex-shrink: 0;
    display: flex;
    align-items: center;
    justify-content: flex-end;
    padding: 0 14px;
    gap: 8px;
  }

  .topbar.is-board {
    justify-content: space-between;
    padding: 0 14px 0 18px;
    border-bottom: 1px solid var(--border-subtle);
  }

  .topbar-left {
    flex: 1;
    min-width: 0;
    display: flex;
    align-items: center;
    gap: 10px;
  }

  .topbar-right {
    display: flex;
    align-items: center;
    gap: 2px;
    flex-shrink: 0;
  }

  .ghost-btn {
    width: 28px;
    height: 28px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    border-radius: var(--radius-sm);
    color: var(--text-secondary);
  }

  .ghost-btn:hover,
  .ghost-btn.active {
    background: var(--bg-surface);
    color: var(--text-primary);
  }

  .more-wrap {
    position: relative;
  }

  .more-menu {
    position: absolute;
    top: calc(100% + 6px);
    right: 0;
    z-index: 50;
    width: 204px;
    background: var(--bg-surface);
    border: 1px solid var(--border-strong);
    border-radius: var(--radius-md);
    padding: 5px;
    box-shadow: 0 16px 36px rgba(0, 0, 0, 0.6);
    display: flex;
    flex-direction: column;
    gap: 2px;
    transform-origin: top right;
    animation: menuPopIn var(--dur-fast) var(--ease-out);
  }

  @keyframes menuPopIn {
    from {
      opacity: 0;
      transform: translateY(-4px) scale(0.97);
    }
    to {
      opacity: 1;
      transform: translateY(0) scale(1);
    }
  }

  .more-item {
    display: flex;
    align-items: center;
    gap: 9px;
    width: 100%;
    padding: 7px 9px;
    border-radius: var(--radius-sm);
    font-size: 13px;
    color: var(--text-primary);
    text-align: left;
  }

  .more-item:hover {
    background: var(--bg-surface-hover);
  }

  .more-item.danger {
    color: #fca5a5;
  }

  .more-item.danger.armed {
    background: rgba(239, 68, 68, 0.22);
    color: #fecaca;
    font-weight: 600;
    animation: confirmShake 220ms var(--ease-out);
  }

  @keyframes confirmShake {
    0%,
    100% {
      transform: translateX(0);
    }
    25% {
      transform: translateX(-3px);
    }
    75% {
      transform: translateX(3px);
    }
  }

  .more-divider {
    height: 1px;
    background: var(--border-subtle);
    margin: 3px 4px;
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

  .cover-banner {
    position: relative;
    width: 100%;
    height: 140px;
    flex-shrink: 0;
  }

  .cover-actions {
    position: absolute;
    right: 20px;
    bottom: 12px;
    display: flex;
    gap: 6px;
    opacity: 0;
    transition: opacity 140ms ease;
  }

  .cover-banner:hover .cover-actions {
    opacity: 1;
  }

  .cover-btn {
    padding: 4px 10px;
    border-radius: var(--radius-sm);
    background: rgba(20, 20, 20, 0.78);
    border: 1px solid rgba(var(--ink-rgb), 0.18);
    color: #ececec;
    font-size: 11px;
    backdrop-filter: blur(6px);
  }

  .cover-btn:hover {
    background: rgba(20, 20, 20, 0.94);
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

  .doc-emoji-btn {
    font-size: 54px;
    line-height: 1.05;
    padding: 2px 4px;
    border-radius: var(--radius-md);
  }

  .doc-emoji-btn:hover {
    background: var(--bg-surface);
  }

  .doc-quick-add {
    display: flex;
    align-items: center;
    gap: 8px;
    opacity: 0;
    transition: opacity 130ms ease;
  }

  .doc-header:hover .doc-quick-add,
  .doc-quick-add.visible {
    opacity: 1;
  }

  .subtle-meta-btn {
    font-size: 12px;
    color: var(--text-muted);
    padding: 2px 6px;
    border-radius: var(--radius-sm);
  }

  .subtle-meta-btn:hover {
    color: var(--text-primary);
    background: var(--bg-surface);
  }

  .picker-popover {
    position: absolute;
    top: calc(100% + 4px);
    left: 0;
    z-index: 35;
    background: var(--bg-surface);
    border: 1px solid var(--border-strong);
    border-radius: var(--radius-md);
    padding: 10px;
    box-shadow: 0 14px 36px rgba(0, 0, 0, 0.55);
    display: flex;
    flex-direction: column;
    gap: 8px;
    transform-origin: top left;
    animation: menuPopIn var(--dur-fast) var(--ease-out);
  }

  .picker-grid {
    display: grid;
    grid-template-columns: repeat(6, 1fr);
    gap: 4px;
  }

  .picker-emoji {
    width: 34px;
    height: 34px;
    border-radius: 6px;
    font-size: 18px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
  }

  .picker-emoji:hover {
    background: var(--bg-surface-hover);
  }

  .picker-clear-btn {
    padding: 4px 8px;
    border-radius: var(--radius-sm);
    font-size: 11px;
    color: var(--text-secondary);
    border: 1px solid var(--border-subtle);
  }

  .picker-clear-btn:hover {
    color: #fca5a5;
  }

  .cover-swatches {
    display: grid;
    grid-template-columns: repeat(5, 84px);
    gap: 6px;
  }

  .cover-swatch {
    height: 46px;
    border-radius: 6px;
    border: 1px solid rgba(var(--ink-rgb), 0.16);
    display: flex;
    align-items: flex-end;
    padding: 4px 6px;
    font-size: 10px;
    color: #ececec;
  }

  .cover-swatch:hover {
    border-color: rgba(255, 255, 255, 0.55);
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

  .meta-link {
    padding: 0;
    color: var(--text-secondary);
    font-size: 13px;
  }

  .meta-link:hover {
    color: var(--text-primary);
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

  .board-title-input {
    flex: 0 1 auto;
    width: auto;
    min-width: 120px;
    max-width: 100%;
    margin: 0;
    padding: 2px 4px;
    margin-left: -4px;
    border: none;
    border-radius: var(--radius-sm);
    background: transparent;
    color: var(--text-primary);
    font-family: inherit;
    font-size: 14px;
    font-weight: 600;
    letter-spacing: -0.01em;
    outline: none;
    field-sizing: content;
  }

  .board-title-input:hover,
  .board-title-input:focus {
    background: var(--bg-surface);
  }

  .board-title-input::placeholder {
    color: var(--text-muted);
  }

  .board-type-badge {
    font-size: 12px;
    flex-shrink: 0;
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

  .save-status {
    margin-right: 8px;
    font-size: 12px;
    font-weight: 400;
    color: var(--text-muted);
    user-select: none;
    transition: color var(--dur-fast) var(--ease-out);
  }

  .save-status.saving {
    color: var(--text-secondary);
  }

  .save-status.saved {
    color: var(--text-muted);
  }

  .pairing-toast {
    position: fixed;
    right: 20px;
    bottom: 20px;
    z-index: 95;
    width: min(360px, calc(100vw - 32px));
    padding: 12px 14px;
    border-radius: 12px;
    border: 1px solid rgba(96, 165, 250, 0.45);
    background: var(--bg-card);
    box-shadow: 0 18px 46px rgba(0, 0, 0, 0.65);
    display: flex;
    flex-direction: column;
    gap: 10px;
  }

  .pairing-toast-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
  }

  .pairing-toast-title {
    font-size: 13px;
    font-weight: 600;
    color: var(--text-primary);
  }

  .pairing-toast-sub {
    font-size: 11.5px;
    color: var(--text-secondary);
    margin-top: 2px;
  }

  .pairing-toast-code {
    font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
    font-size: 18px;
    font-weight: 700;
    letter-spacing: 0.14em;
    padding: 4px 10px;
    border-radius: 8px;
    background: var(--bg-input);
    border: 1px solid rgba(96, 165, 250, 0.5);
    color: #93c5fd;
    flex-shrink: 0;
  }

  .pairing-toast-actions {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
  }

  .pairing-toast-dismiss,
  .pairing-toast-open {
    height: 28px;
    padding: 0 10px;
    border-radius: 7px;
    font-size: 12px;
    font-weight: 500;
    cursor: pointer;
  }

  .pairing-toast-dismiss {
    color: var(--text-secondary);
  }

  .pairing-toast-dismiss:hover {
    background: var(--bg-surface-hover);
    color: var(--text-primary);
  }

  .pairing-toast-open {
    background: #60a5fa;
    color: #0e1726;
  }

  .pairing-toast-open:hover {
    opacity: 0.92;
  }
</style>
