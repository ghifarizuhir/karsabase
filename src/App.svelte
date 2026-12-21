<script lang="ts">
  import { onDestroy, onMount, tick } from "svelte";
  import { fade } from "svelte/transition";
  import Icon, { iconNameForTypeKey } from "$lib/shared/Icon.svelte";
  import TitleBar, { type TitleBarTab } from "$lib/shared/TitleBar.svelte";
  import EditorTopbar from "$lib/features/workspace/EditorTopbar.svelte";
  import Sidebar from "$lib/features/sidebar/Sidebar.svelte";
  import InspectorPanel from "$lib/features/inspector/InspectorPanel.svelte";
  import BlockEditor from "$lib/features/editor/BlockEditor.svelte";
  import HeadingOutline, { type HeadingOutlineItem } from "$lib/shared/HeadingOutline.svelte";
  import BoardView from "$lib/features/board/BoardView.svelte";
  import { cardTextToNote } from "$lib/board/cardMarkdown";
  import type { CardElement } from "$lib/board/elements";
  import CollectionView from "$lib/features/collection/CollectionView.svelte";
  import type { SettingsTab } from "$lib/features/settings/settingsTabs";
  import { initSettings } from "$lib/settings.svelte";
  import { pushToast, disposeToasts } from "$lib/stores/toasts.svelte";
  import { updateState, checkForAppUpdate, openUpdateReleaseUrl } from "$lib/stores/updateState.svelte";
  import type { NavEntry } from "$lib/domain/navigation";
  import { WorkspaceStore } from "$lib/stores/workspace.svelte";
  import AppOverlays from "$lib/features/workspace/AppOverlays.svelte";
  import {
    archiveObject,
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
    exportObjectMarkdown,
    getDbDataVersion,
    getObjectDetail,
    importMarkdownObject,
    importSpaceFromFolder,
    listArchivedObjects,
    listenLocalApiDataChanged,
    listenPairingRequested,
    listenVaultFsChanged,
    loadWorkspaceSnapshot,
    normalizeFolderPath,
    openLinkedFolderSpace,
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

  const workspace = new WorkspaceStore({
    beforeNavigate: () => flushPendingEdits(),
    closeMenus: () => closeMenus(),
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
  let archivedItems = $state<ObjectSummary[]>([]);

  let showIconPicker = $state(false);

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
  let queuedWatcherSync = false;
  let unlistenVaultFs: (() => void) | null = null;
  let unlistenPairingReq: (() => void) | null = null;
  let unlistenLocalApiData: (() => void) | null = null;
  let watchedSpaceId: string | null = null;
  let confirmDelete = $state(false);

  $effect(() => {
    const spaceId = workspace.snapshot?.active_space_id ?? null;
    const isFolder = workspace.activeSpace?.source_kind === "folder";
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

  let boardViewRef = $state<{ flush: () => Promise<void>; isDirty: () => boolean; reload: () => Promise<void> } | null>(null);

  const activeHeader = $derived.by(() => {
    if (workspace.viewMode.kind === "collection") {
      return {
        title: workspace.activeCollectionType
          ? `${workspace.activeCollectionType.name}s`
          : "All Objects",
        emoji: null as string | null,
        iconName: iconNameForTypeKey(workspace.activeCollectionType?.key),
        iconColor: typeColorForKey(workspace.activeCollectionType?.key),
      };
    }
    if (workspace.selectedObject) {
      return {
        title: workspace.titleDraft || "Untitled",
        emoji: null as string | null,
        iconName: iconNameForTypeKey(workspace.selectedType?.key),
        iconColor: typeColorForKey(workspace.selectedType?.key),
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
    showIconPicker = false;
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

  async function handleCreateSpace(input: CreateSpaceInput): Promise<Space | null> {
    workspace.errorBanner = null;
    try {
      const created = await createSpace(input);
      await workspace.handleSwitchSpace(created.id);
      return created;
    } catch (err) {
      workspace.showError(err);
      return null;
    }
  }

  async function handleImportSpaceFromFolder(
    fileList: FileList,
    preferredName?: string,
    preferredIcon?: string
  ): Promise<boolean> {
    workspace.errorBanner = null;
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
      workspace.historyStack = [];
      workspace.historyIndex = -1;
      workspace.selectedObjectId = null;
      workspace.activeObjectDetail = null;
      workspace.backlinks = [];
      await workspace.refreshSnapshot(result.first_object_id, result.space.id);
      const skipSuffix =
        result.skipped_count > 0 ? ` · ${result.skipped_count} skipped` : "";
      pushToast(
        `Imported "${result.space.name}" (${result.imported_count} files${skipSuffix})`,
        { tone: "success", durationMs: 4200 }
      );
      return true;
    } catch (err) {
      workspace.showError(err);
      return false;
    }
  }

  async function handleOpenLinkedFolder(
    preferredName?: string,
    preferredIcon?: string
  ): Promise<boolean> {
    workspace.errorBanner = null;
    try {
      const pickedPath = await pickNativeFolder();
      if (!pickedPath) return false;
      await flushPendingEdits();
      const result = await openLinkedFolderSpace({
        root_path: pickedPath,
        name: preferredName,
        icon: preferredIcon,
      });
      workspace.historyStack = [];
      workspace.historyIndex = -1;
      workspace.selectedObjectId = null;
      workspace.activeObjectDetail = null;
      workspace.backlinks = [];
      workspace.diskConflict = null;
      await workspace.refreshSnapshot(result.first_object_id, result.space.id);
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
      workspace.showError(err);
      return false;
    }
  }

  async function handleSyncActiveSpace() {
    if (!workspace.snapshot || !workspace.isLinkedSpace || workspace.isSyncingSpace) return;
    workspace.isSyncingSpace = true;
    workspace.errorBanner = null;
    try {
      if (!workspace.diskConflict) {
        await flushPendingEdits();
      }
      const res = await syncLinkedSpace(workspace.snapshot.active_space_id);
      const updatedSnap = await loadWorkspaceSnapshot(workspace.snapshot.active_space_id);
      workspace.snapshot = updatedSnap;
      if (workspace.selectedObjectId && updatedSnap.objects.some((o) => o.id === workspace.selectedObjectId)) {
        const fresh = await getObjectDetail(workspace.selectedObjectId);
        workspace.activeObjectDetail = fresh;
        workspace.titleDraft = fresh.object.title;
        workspace.diskConflict = null;
      } else if (workspace.selectedObjectId) {
        workspace.diskConflict = null;
        await workspace.selectObject(updatedSnap.objects[0]?.id ?? null, false);
      }
      const changes = res.added + res.updated + res.removed;
      const msg =
        changes === 0
          ? "Folder is up to date"
          : `Synced folder (+${res.added} · ~${res.updated} · -${res.removed})`;
      pushToast(msg, { tone: changes === 0 ? "default" : "success", durationMs: 3200 });
    } catch (err) {
      workspace.showError(err);
    } finally {
      workspace.isSyncingSpace = false;
    }
  }

  async function handleReloadFromDisk() {
    if (!workspace.diskConflict) return;
    const targetId = workspace.diskConflict.objectId;
    workspace.errorBanner = null;
    try {
      blockEditorRef?.discardPending?.();
      const fresh = await reloadObjectFromDisk(targetId);
      if (workspace.selectedObjectId === targetId) {
        workspace.activeObjectDetail = fresh;
        workspace.titleDraft = fresh.object.title;
      }
      workspace.diskConflict = null;
      pushToast("Reloaded latest file from disk", { tone: "success", durationMs: 2600 });
    } catch (err) {
      workspace.showError(err);
    }
  }

  async function handleExternalVaultChange(spaceId: string) {
    if (!workspace.snapshot || workspace.snapshot.active_space_id !== spaceId || !workspace.isLinkedSpace) return;
    if (workspace.isSyncingSpace) {
      queuedWatcherSync = true;
      return;
    }
    workspace.isSyncingSpace = true;
    try {
      const openId = workspace.viewMode.kind === "object" ? workspace.selectedObjectId : null;
      const res = await syncLinkedSpace(spaceId, openId);
      const updatedSnap = await loadWorkspaceSnapshot(spaceId);
      if (workspace.snapshot?.active_space_id !== spaceId) return;
      workspace.snapshot = updatedSnap;

      if (openId) {
        const disk = await checkObjectDiskStatus(openId).catch(() => null);
        if (workspace.selectedObjectId === openId && disk) {
          const isEditorDirty = Boolean(blockEditorRef?.isDirty?.());
          if (disk.status === "modified") {
            if (!isEditorDirty && !workspace.diskConflict) {
              const fresh = await reloadObjectFromDisk(openId);
              if (workspace.selectedObjectId === openId) {
                workspace.activeObjectDetail = fresh;
                workspace.titleDraft = fresh.object.title;
              }
              pushToast(`Updated "${fresh.object.title || "Untitled"}" from disk`, {
                durationMs: 2600,
              });
            } else {
              workspace.diskConflict = {
                objectId: openId,
                kind: isEditorDirty ? "conflict" : "modified",
                message: isEditorDirty
                  ? "This file changed on disk while you have unsaved edits."
                  : "This file changed on disk outside karsabase.",
                pendingBlocks: workspace.diskConflict?.pendingBlocks,
              };
            }
          } else if (disk.status === "missing") {
            if (isEditorDirty || workspace.diskConflict) {
              workspace.diskConflict = {
                objectId: openId,
                kind: "modified",
                message: "This file was removed or moved on disk.",
                pendingBlocks: workspace.diskConflict?.pendingBlocks,
              };
            } else {
              await syncLinkedSpace(spaceId, null);
              const cleanSnap = await loadWorkspaceSnapshot(spaceId);
              if (workspace.snapshot?.active_space_id === spaceId) {
                workspace.snapshot = cleanSnap;
                workspace.diskConflict = null;
                await workspace.selectObject(cleanSnap.objects[0]?.id ?? null, false);
                pushToast("Open file was removed on disk", { durationMs: 3000 });
              }
            }
          }
        }
      } else if (workspace.viewMode.kind === "collection") {
        await workspace.loadCollectionData(workspace.viewMode.typeId);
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
      workspace.isSyncingSpace = false;
      if (queuedWatcherSync) {
        queuedWatcherSync = false;
        void handleExternalVaultChange(spaceId);
      }
    }
  }

  async function handleOverwriteDisk() {
    if (!workspace.diskConflict?.pendingBlocks) return;
    const targetId = workspace.diskConflict.objectId;
    const blocksToWrite = workspace.diskConflict.pendingBlocks;
    workspace.errorBanner = null;
    workspace.beginSaving();
    let ok = false;
    try {
      const saved = await saveObjectBlocks({
        object_id: targetId,
        blocks: blocksToWrite,
        force_overwrite: true,
      });
      ok = true;
      if (workspace.activeObjectDetail?.object.id === targetId) {
        workspace.activeObjectDetail = { ...workspace.activeObjectDetail, blocks: saved };
      }
      workspace.diskConflict = null;
      pushToast("Overwrote file on disk with your version", { tone: "success", durationMs: 2600 });
    } catch (err) {
      workspace.showError(err);
    } finally {
      workspace.finishSaving(ok);
    }
  }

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

  async function handleDeleteSpace(spaceId: string) {
    workspace.errorBanner = null;
    const target = workspace.snapshot?.spaces.find((s) => s.id === spaceId);
    try {
      await deleteSpace(spaceId);
      const nextSpaceId =
        workspace.snapshot?.active_space_id === spaceId ? null : workspace.snapshot?.active_space_id;
      const updated = await loadWorkspaceSnapshot(nextSpaceId);
      workspace.snapshot = updated;
      if (target?.source_kind === "folder") {
        pushToast(`Unlinked "${target.name}" (files untouched on disk)`, { durationMs: 3600 });
      }
    } catch (err) {
      workspace.showError(err);
    }
  }

  async function handleOpenArchive() {
    if (!workspace.snapshot) return;
    workspace.errorBanner = null;
    try {
      archivedItems = await listArchivedObjects(workspace.snapshot.active_space_id);
      showArchiveModal = true;
    } catch (err) {
      workspace.showError(err);
    }
  }

  async function handleRestoreArchived(objectId: string) {
    workspace.errorBanner = null;
    try {
      const restored = await archiveObject(objectId, false);
      archivedItems = archivedItems.filter((item) => item.id !== objectId);
      if (workspace.snapshot) {
        workspace.snapshot = {
          ...workspace.snapshot,
          objects: [restored, ...workspace.snapshot.objects],
        };
      }
      if (workspace.viewMode.kind === "collection") {
        await workspace.loadCollectionData(workspace.viewMode.typeId);
      }
      pushToast(`Restored "${restored.title || "Untitled"}"`, { tone: "success" });
    } catch (err) {
      workspace.showError(err);
    }
  }

  async function handleDeleteArchived(objectId: string) {
    workspace.errorBanner = null;
    const deletedTitle =
      archivedItems.find((item) => item.id === objectId)?.title || "Untitled";
    try {
      await deleteObject(objectId);
      archivedItems = archivedItems.filter((item) => item.id !== objectId);
      pushToast(
        workspace.isLinkedSpace
          ? `Moved "${deletedTitle}" to Recycle Bin`
          : `Deleted "${deletedTitle}"`,
        { tone: "danger" }
      );
    } catch (err) {
      workspace.showError(err);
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
      const spaceId = workspace.snapshot?.active_space_id;
      if (!spaceId) return;
      const updatedSnap = await loadWorkspaceSnapshot(spaceId);
      if (workspace.snapshot?.active_space_id !== spaceId) return;
      workspace.snapshot = updatedSnap;
      if (workspace.viewMode.kind === "object" && workspace.selectedObjectId) {
        if (workspace.isBoardObject) {
          if (!boardViewRef?.isDirty?.()) {
            await boardViewRef?.reload?.();
          }
        } else if (!blockEditorRef?.isDirty?.()) {
          const fresh = await getObjectDetail(workspace.selectedObjectId).catch(() => null);
          if (fresh && workspace.selectedObjectId === fresh.object.id) {
            workspace.activeObjectDetail = fresh;
            workspace.titleDraft = fresh.object.title;
          }
        }
      }
    } catch {
      // Ignore transient polling errors.
    }
  }

  async function handleLocalApiDataChange(spaceId: string, objectId: string) {
    if (!workspace.snapshot || workspace.snapshot.active_space_id !== spaceId) return;
    try {
      const updatedSnap = await loadWorkspaceSnapshot(spaceId);
      if (workspace.snapshot?.active_space_id !== spaceId) return;
      workspace.snapshot = updatedSnap;
      if (workspace.viewMode.kind === "object" && workspace.selectedObjectId === objectId) {
        if (workspace.isBoardObject) {
          if (!boardViewRef?.isDirty?.()) {
            await boardViewRef?.reload?.();
          }
        } else {
          const isEditorDirty = Boolean(blockEditorRef?.isDirty?.());
          if (!isEditorDirty) {
            const fresh = await getObjectDetail(objectId).catch(() => null);
            if (fresh && workspace.selectedObjectId === objectId) {
              workspace.activeObjectDetail = fresh;
              workspace.titleDraft = fresh.object.title;
            }
          }
        }
      }
    } catch {
      // Ignore transient refresh errors while editing.
    }
  }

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
    workspace.dispose();
    disposeToasts();
  });

  async function handleCreateObject(
    typeId: string,
    initialProp?: { propertyId: string; valueJson: string },
    folderPath?: string
  ) {
    if (!workspace.snapshot) return;
    workspace.errorBanner = null;
    try {
      await flushPendingEdits();
      const created = await createObject({
        space_id: workspace.snapshot.active_space_id,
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
              ...workspace.snapshot.folders,
              ...collectAncestorFolderPaths(created.object.folder_path),
            ])
          ).sort((a, b) => a.toLowerCase().localeCompare(b.toLowerCase()))
        : workspace.snapshot.folders;
      workspace.snapshot = {
        ...workspace.snapshot,
        objects: [created.object, ...workspace.snapshot.objects],
        folders: nextFolders,
      };
      if (workspace.activeTypeFilter && workspace.activeTypeFilter !== typeId) {
        workspace.activeTypeFilter = typeId;
      }
      workspace.selectedObjectId = created.object.id;
      workspace.activeObjectDetail = created;
      workspace.backlinks = [];
      workspace.titleDraft = created.object.title;
      closeMenus();

      const entry: NavEntry = { kind: "object", objectId: created.object.id };
      workspace.viewMode = entry;
      workspace.ensureTab(entry);
      workspace.pushHistory(entry);

      await tick();
      titleInputEl?.focus();
    } catch (err) {
      workspace.showError(err);
    }
  }

  async function handleUpdateIcon(icon: string) {
    if (!workspace.selectedObjectId || !workspace.snapshot) return;
    showIconPicker = false;
    try {
      const updated = await updateObject({ id: workspace.selectedObjectId, icon });
      workspace.snapshot = {
        ...workspace.snapshot,
        objects: workspace.snapshot.objects.map((o) => (o.id === updated.id ? updated : o)),
      };
      if (workspace.activeObjectDetail?.object.id === updated.id) {
        workspace.activeObjectDetail = { ...workspace.activeObjectDetail, object: updated };
      }
    } catch (err) {
      workspace.showError(err);
    }
  }

  async function handleExportMarkdownById(objectId: string) {
    const targetObj = workspace.snapshot?.objects.find((o) => o.id === objectId);
    if (!targetObj) return;
    showMoreMenu = false;
    workspace.errorBanner = null;
    try {
      if (objectId === workspace.selectedObjectId) {
        await flushPendingEdits();
      }
      const md = await exportObjectMarkdown(objectId);
      const rawTitle = (
        objectId === workspace.selectedObjectId ? workspace.titleDraft || targetObj.title : targetObj.title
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
      workspace.showError(err);
    }
  }

  async function handleExportMarkdown() {
    if (!workspace.activeObjectDetail) return;
    await handleExportMarkdownById(workspace.activeObjectDetail.object.id);
  }

  async function handleImportMarkdown(file: File) {
    if (!workspace.snapshot) return;
    workspace.errorBanner = null;
    try {
      const markdown = await file.text();
      const title = file.name.replace(/\.(md|markdown|txt)$/i, "").trim() || "Imported Note";
      const targetTypeId =
        workspace.activeTypeFilter ??
        workspace.snapshot.object_types.find((t) => t.key === "page")?.id ??
        workspace.snapshot.object_types[0]?.id;
      if (!targetTypeId) return;

      const imported = await importMarkdownObject({
        space_id: workspace.snapshot.active_space_id,
        type_id: targetTypeId,
        title,
        markdown,
      });

      workspace.snapshot = {
        ...workspace.snapshot,
        objects: [imported.object, ...workspace.snapshot.objects],
      };
      workspace.selectedObjectId = imported.object.id;
      workspace.activeObjectDetail = imported;
      workspace.backlinks = [];
      workspace.titleDraft = imported.object.title;
      const entry: NavEntry = { kind: "object", objectId: imported.object.id };
      workspace.viewMode = entry;
      workspace.pushHistory(entry);
      pushToast(`Imported "${imported.object.title || "Untitled"}"`, { tone: "success" });
    } catch (err) {
      workspace.showError(err);
    }
  }

  async function handleChangeObjectType(newTypeId: string) {
    if (!workspace.selectedObjectId || !workspace.snapshot) return;
    workspace.errorBanner = null;
    try {
      const updated = await updateObject({
        id: workspace.selectedObjectId,
        type_id: newTypeId,
      });
      workspace.snapshot = {
        ...workspace.snapshot,
        objects: workspace.snapshot.objects.map((o) =>
          o.id === updated.id ? updated : o
        ),
      };
      if (workspace.activeObjectDetail?.object.id === updated.id) {
        workspace.activeObjectDetail = { ...workspace.activeObjectDetail, object: updated };
      }
    } catch (err) {
      workspace.showError(err);
    }
  }

  async function handleArchiveObjectById(id: string) {
    if (!workspace.snapshot) return;
    showMoreMenu = false;
    workspace.errorBanner = null;
    try {
      const wasSelected = id === workspace.selectedObjectId;
      const archivedTitle =
        workspace.snapshot.objects.find((o) => o.id === id)?.title || "Untitled";
      await archiveObject(id, true);
      workspace.removeObjectFromTabs(id);
      const remaining = workspace.snapshot.objects.filter((o) => o.id !== id);
      workspace.snapshot = { ...workspace.snapshot, objects: remaining };
      if (wasSelected) {
        const nextList = workspace.activeTypeFilter
          ? remaining.filter((o) => o.type_id === workspace.activeTypeFilter)
          : remaining;
        if (nextList[0] ?? remaining[0]) {
          await workspace.selectObject((nextList[0] ?? remaining[0]).id);
        } else {
          await workspace.openCollection(workspace.activeTypeFilter);
        }
      }
      pushToast(`Archived "${archivedTitle}"`, {
        actionLabel: "Undo",
        durationMs: 4800,
        onAction: async () => {
          try {
            const restored = await archiveObject(id, false);
            if (workspace.snapshot && !workspace.snapshot.objects.some((o) => o.id === restored.id)) {
              workspace.snapshot = { ...workspace.snapshot, objects: [restored, ...workspace.snapshot.objects] };
            }
            await workspace.selectObject(restored.id);
            pushToast(`Restored "${restored.title || "Untitled"}"`, { tone: "success" });
          } catch (undoErr) {
            workspace.showError(undoErr);
          }
        },
      });
    } catch (err) {
      workspace.showError(err);
    }
  }

  async function handleArchiveCurrent() {
    if (!workspace.selectedObjectId) return;
    await handleArchiveObjectById(workspace.selectedObjectId);
  }

  async function handleDeleteObjectById(id: string) {
    if (!workspace.snapshot) return;
    showMoreMenu = false;
    confirmDelete = false;
    workspace.errorBanner = null;
    try {
      const wasSelected = id === workspace.selectedObjectId;
      const deletedTitle =
        workspace.snapshot.objects.find((o) => o.id === id)?.title || "Untitled";
      await deleteObject(id);
      workspace.removeObjectFromTabs(id);
      const remaining = workspace.snapshot.objects.filter((o) => o.id !== id);
      workspace.snapshot = { ...workspace.snapshot, objects: remaining };
      if (wasSelected) {
        const nextList = workspace.activeTypeFilter
          ? remaining.filter((o) => o.type_id === workspace.activeTypeFilter)
          : remaining;
        if (nextList[0] ?? remaining[0]) {
          await workspace.selectObject((nextList[0] ?? remaining[0]).id);
        } else {
          await workspace.openCollection(workspace.activeTypeFilter);
        }
      }
      pushToast(
        workspace.isLinkedSpace
          ? `Moved "${deletedTitle}" to Recycle Bin`
          : `Deleted "${deletedTitle}"`,
        { tone: "danger" }
      );
    } catch (err) {
      workspace.showError(err);
    }
  }

  async function handleDeleteCurrent() {
    if (!workspace.selectedObjectId || !workspace.snapshot) return;
    if (!confirmDelete) {
      confirmDelete = true;
      return;
    }
    await handleDeleteObjectById(workspace.selectedObjectId);
  }

  async function handleSavePropertyForObject(
    objectId: string,
    propertyId: string,
    valueJson: string
  ) {
    workspace.errorBanner = null;
    workspace.beginSaving();
    let ok = false;
    try {
      const saved = await setPropertyValue({
        object_id: objectId,
        property_id: propertyId,
        value_json: valueJson,
      });
      ok = true;

      if (workspace.activeObjectDetail?.object.id === objectId) {
        const exists = workspace.activeObjectDetail.property_values.some(
          (pv) => pv.property_id === propertyId
        );
        const nextValues = exists
          ? workspace.activeObjectDetail.property_values.map((pv) =>
              pv.property_id === propertyId ? saved : pv
            )
          : [...workspace.activeObjectDetail.property_values, saved];
        workspace.activeObjectDetail = {
          ...workspace.activeObjectDetail,
          property_values: nextValues,
        };
      }

      workspace.collectionItems = workspace.collectionItems.map((ci) => {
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
      workspace.showError(err);
    } finally {
      workspace.finishSaving(ok);
    }
  }

  async function handleSaveProperty(propertyId: string, valueJson: string) {
    if (!workspace.selectedObjectId) return;
    await handleSavePropertyForObject(workspace.selectedObjectId, propertyId, valueJson);
  }

  async function handlePromoteBoardCard(card: CardElement): Promise<ObjectSummary | null> {
    if (!workspace.snapshot) return null;
    workspace.errorBanner = null;
    const noteType =
      workspace.snapshot.object_types.find((t) => t.key === "note") ??
      workspace.snapshot.object_types.find((t) => t.key === "page") ??
      workspace.snapshot.object_types.find((t) => t.layout !== "board");
    if (!noteType) {
      workspace.showError("No Note or Page object type found in this space.");
      return null;
    }
    try {
      const { title, blocks } = cardTextToNote(card.text);
      const created = await createObject({
        space_id: workspace.snapshot.active_space_id,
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
      workspace.snapshot = {
        ...workspace.snapshot,
        objects: [created.object, ...workspace.snapshot.objects],
      };
      pushToast(`Created ${noteType.name}: ${title}`, {
        tone: "success",
        actionLabel: "Open",
        onAction: () => workspace.selectObject(created.object.id),
      });
      return created.object;
    } catch (err) {
      workspace.showError(err);
      return null;
    }
  }

  async function handleSaveBlocks(blocks: BlockInput[]) {
    const objectId = workspace.activeObjectDetail?.object.id;
    if (!objectId) return;
    workspace.errorBanner = null;
    workspace.beginSaving();
    let ok = false;
    try {
      const saved = await saveObjectBlocks({ object_id: objectId, blocks });
      ok = true;
      if (workspace.activeObjectDetail?.object.id === objectId) {
        workspace.activeObjectDetail = { ...workspace.activeObjectDetail, blocks: saved };
      }
      if (workspace.diskConflict?.objectId === objectId) {
        workspace.diskConflict = null;
      }
    } catch (err) {
      const msg = err instanceof Error ? err.message : String(err);
      if (msg.includes("CONFLICT:")) {
        workspace.diskConflict = {
          objectId,
          kind: "conflict",
          message: "File changed on disk outside karsabase. Changes were not overwritten.",
          pendingBlocks: blocks,
        };
      } else {
        workspace.showError(err);
      }
    } finally {
      workspace.finishSaving(ok);
    }
  }

  async function handleCreateFolder(path: string): Promise<boolean> {
    if (!workspace.snapshot) return false;
    workspace.errorBanner = null;
    try {
      const normalized = await createFolder({
        space_id: workspace.snapshot.active_space_id,
        path,
      });
      const updated = await loadWorkspaceSnapshot(workspace.snapshot.active_space_id);
      workspace.snapshot = updated;
      pushToast(`Created folder "${normalized}"`, { tone: "success" });
      return true;
    } catch (err) {
      workspace.showError(err);
      return false;
    }
  }

  async function handleRenameFolder(oldPath: string, newPath: string): Promise<boolean> {
    if (!workspace.snapshot) return false;
    workspace.errorBanner = null;
    try {
      await renameFolder({
        space_id: workspace.snapshot.active_space_id,
        old_path: oldPath,
        new_path: newPath,
      });
      const updated = await loadWorkspaceSnapshot(workspace.snapshot.active_space_id);
      workspace.snapshot = updated;
      if (workspace.activeObjectDetail) {
        const fresh = updated.objects.find((o) => o.id === workspace.activeObjectDetail?.object.id);
        if (fresh) {
          workspace.activeObjectDetail = { ...workspace.activeObjectDetail, object: fresh };
        }
      }
      return true;
    } catch (err) {
      workspace.showError(err);
      return false;
    }
  }

  async function handleDeleteFolder(path: string) {
    if (!workspace.snapshot) return;
    workspace.errorBanner = null;
    try {
      await deleteFolder({
        space_id: workspace.snapshot.active_space_id,
        path,
      });
      const updated = await loadWorkspaceSnapshot(workspace.snapshot.active_space_id);
      workspace.snapshot = updated;
      if (workspace.activeObjectDetail) {
        const fresh = updated.objects.find((o) => o.id === workspace.activeObjectDetail?.object.id);
        if (fresh) {
          workspace.activeObjectDetail = { ...workspace.activeObjectDetail, object: fresh };
        }
      }
      pushToast(`Removed folder "${path}" (files kept)`, { tone: "default" });
    } catch (err) {
      workspace.showError(err);
    }
  }

  async function handleMoveObjectToFolder(objectId: string, folderPath: string) {
    if (!workspace.snapshot) return;
    const norm = normalizeFolderPath(folderPath);
    const existing = workspace.snapshot.objects.find((o) => o.id === objectId);
    if (!existing || normalizeFolderPath(existing.folder_path || "") === norm) return;
    workspace.errorBanner = null;
    try {
      const updatedObj = await updateObject({ id: objectId, folder_path: norm });
      const nextFolders = norm
        ? Array.from(
            new Set([...workspace.snapshot.folders, ...collectAncestorFolderPaths(norm)])
          ).sort((a, b) => a.toLowerCase().localeCompare(b.toLowerCase()))
        : workspace.snapshot.folders;
      workspace.snapshot = {
        ...workspace.snapshot,
        objects: workspace.snapshot.objects.map((o) => (o.id === objectId ? updatedObj : o)),
        folders: nextFolders,
      };
      if (workspace.activeObjectDetail?.object.id === objectId) {
        workspace.activeObjectDetail = { ...workspace.activeObjectDetail, object: updatedObj };
      }
      pushToast(
        norm ? `Moved to "${norm}"` : "Moved to root",
        { tone: "success", durationMs: 2200 }
      );
    } catch (err) {
      workspace.showError(err);
    }
  }

  async function handleCreateType(
    input: CreateObjectTypeInput
  ): Promise<ObjectType | null> {
    workspace.errorBanner = null;
    try {
      const created = await createObjectType(input);
      if (workspace.snapshot) {
        workspace.snapshot = {
          ...workspace.snapshot,
          object_types: [...workspace.snapshot.object_types, created],
        };
      }
      return created;
    } catch (err) {
      workspace.showError(err);
      return null;
    }
  }

  async function handleCreatePropertyDef(
    input: CreatePropertyDefInput
  ): Promise<PropertyDef | null> {
    workspace.errorBanner = null;
    try {
      const created = await createPropertyDef(input);
      const updatedSnap = await loadWorkspaceSnapshot(workspace.snapshot?.active_space_id);
      workspace.snapshot = updatedSnap;
      return created;
    } catch (err) {
      workspace.showError(err);
      return null;
    }
  }

  async function handleSaveView(
    input: CreateViewInput
  ): Promise<ViewDef | null> {
    workspace.errorBanner = null;
    try {
      const created = await createView(input);
      workspace.collectionViews = [...workspace.collectionViews, created];
      return created;
    } catch (err) {
      workspace.showError(err);
      return null;
    }
  }

  async function handleDeleteView(viewId: string) {
    workspace.errorBanner = null;
    try {
      await deleteView(viewId);
      workspace.collectionViews = workspace.collectionViews.filter((v) => v.id !== viewId);
    } catch (err) {
      workspace.showError(err);
    }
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
    onCreateSpace={handleCreateSpace}
    onOpenCreateSpaceModal={() => (showCreateSpaceModal = true)}
    onOpenLinkedFolder={handleOpenLinkedFolder}
    onImportSpaceFolder={handleImportSpaceFromFolder}
    onDeleteSpace={handleDeleteSpace}
    onNavigateBack={() => workspace.navigateHistory(-1)}
    onNavigateForward={() => workspace.navigateHistory(1)}
    onOpenSearch={() => (showCommandPalette = true)}
    onOpenSettings={() => (showSettingsModal = true)}
    onSelectTab={(tabId) => workspace.handleSelectTab(tabId)}
    onCloseTab={(tabId) => workspace.handleCloseTab(tabId)}
    onCreateObject={(typeId) => handleCreateObject(typeId)}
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
        onSyncSpace={handleSyncActiveSpace}
        availableUpdateVersion={updateState.available?.available
          ? updateState.available.latest_version
          : null}
        onOpenUpdate={openUpdateReleaseUrl}
        onOpenCollection={(tid) => workspace.openCollection(tid)}
        onSetTypeFilter={(typeId) => workspace.handleSetTypeFilter(typeId)}
        onOpenArchive={handleOpenArchive}
        onOpenSettings={() => (showSettingsModal = true)}
        onImportMarkdown={handleImportMarkdown}
        onSelectObject={(oid) => workspace.selectObject(oid)}
        onCreateObject={(tid, fp) => handleCreateObject(tid, undefined, fp)}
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
          <button type="button" class="conflict-btn primary" onclick={handleReloadFromDisk}>
            Reload from disk
          </button>
          {#if workspace.diskConflict.kind === "conflict" && workspace.diskConflict.pendingBlocks}
            <button type="button" class="conflict-btn warn" onclick={handleOverwriteDisk}>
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
            onUpdateProperty={handleSavePropertyForObject}
            onCreateObject={handleCreateObject}
            onSaveView={handleSaveView}
            onDeleteView={handleDeleteView}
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
            onPromoteCard={handlePromoteBoardCard}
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
              onSaveBlocks={handleSaveBlocks}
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
        onChangeType={handleChangeObjectType}
        onSaveProperty={handleSaveProperty}
        onCreatePropertyDef={handleCreatePropertyDef}
        onNavigateObject={(oid) => workspace.selectObject(oid)}
      />
    </div>
  </div>
  </div>
</div>

<AppOverlays
  snapshot={workspace.snapshot}
  {archivedItems}
  {incomingPairing}
  {settingsInitialTab}
  {showCommandPalette}
  {showArchiveModal}
  {showCreateSpaceModal}
  {showSettingsModal}
  onCloseCommandPalette={() => (showCommandPalette = false)}
  onOpenObject={(oid) => workspace.selectObject(oid)}
  onOpenCollection={(tid) => workspace.openCollection(tid)}
  onCreateObject={(tid) => handleCreateObject(tid)}
  onRestoreArchived={handleRestoreArchived}
  onDeleteArchived={handleDeleteArchived}
  onCloseArchive={() => (showArchiveModal = false)}
  onCreateSpace={handleCreateSpace}
  onOpenLinkedFolder={handleOpenLinkedFolder}
  onImportSpaceFolder={handleImportSpaceFromFolder}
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
