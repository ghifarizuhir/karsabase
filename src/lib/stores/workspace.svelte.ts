import { saveObjectBlocks } from "$lib/api/blocks";
import {
  createFolder,
  deleteFolder,
  importSpaceFromFolder,
  prepareFolderImport,
  renameFolder,
} from "$lib/api/folders";
import { checkObjectDiskStatus, openLinkedFolderSpace, pickNativeFolder } from "$lib/api/linked";
import {
  archiveObject,
  createObject,
  createObjectType,
  createPropertyDef,
  deleteObject,
  exportObjectMarkdown,
  getObjectBacklinks,
  getObjectDetail,
  importMarkdownObject,
  listObjectsWithProperties,
  setPropertyValue,
  updateObject,
} from "$lib/api/objects";
import { createSpace, deleteSpace, listArchivedObjects, loadWorkspaceSnapshot } from "$lib/api/spaces";
import { createView, deleteView, listViews } from "$lib/api/views";
import { cardTextToNote } from "$lib/board/cardMarkdown";
import type { CardElement } from "$lib/board/elements";
import { collectAncestorFolderPaths, normalizeFolderPath } from "$lib/domain/folders";
import {
  addTabIfMissing,
  canGoBack as canGoBackIndex,
  canGoForward as canGoForwardIndex,
  pushHistoryEntry,
  removeObjectTab,
  removeTab,
  type NavEntry,
  type WorkspaceTab,
} from "$lib/domain/navigation";
import type {
  BacklinkItem,
  BlockInput,
  CreateObjectTypeInput,
  CreatePropertyDefInput,
  CreateSpaceInput,
  CreateViewInput,
  ObjectDetail,
  ObjectSummary,
  ObjectType,
  ObjectWithProperties,
  PropertyDef,
  Space,
  ViewDef,
  WorkspaceSnapshot,
} from "$lib/domain/types";
import { pushToast } from "./toasts.svelte";

export type SaveStatus = "idle" | "saving" | "saved";

export interface DiskConflict {
  objectId: string;
  kind: "modified" | "conflict";
  message: string;
  pendingBlocks?: BlockInput[];
}

export interface WorkspaceHooks {
  /** Flushes pending title/editor/board edits before switching context. */
  beforeNavigate?: () => Promise<void> | void;
  /** Closes transient menus/popovers when navigating. */
  closeMenus?: () => void;
  /** Focuses the title input after a new object opens (after DOM update). */
  focusTitleInput?: () => Promise<void> | void;
}

export interface DetailRefreshOptions {
  isBlockDirty?: () => boolean;
  isBoardDirty?: () => boolean;
  reloadBoard?: () => Promise<void> | void;
}

/**
 * Core workspace navigation + data store: snapshot, selection, tabs, history,
 * collection data, title editing, save status, and error/conflict banners.
 * Owned by App.svelte for the lifetime of the window.
 */
export class WorkspaceStore {
  snapshot = $state<WorkspaceSnapshot | null>(null);
  selectedObjectId = $state<string | null>(null);
  activeObjectDetail = $state<ObjectDetail | null>(null);
  backlinks = $state<BacklinkItem[]>([]);
  activeTypeFilter = $state<string | null>(null);

  viewMode = $state<NavEntry>({ kind: "object", objectId: "" });
  historyStack = $state<NavEntry[]>([]);
  historyIndex = $state(-1);
  openTabs = $state<WorkspaceTab[]>([]);
  activeTabId = $state<string | null>(null);

  collectionItems = $state<ObjectWithProperties[]>([]);
  collectionViews = $state<ViewDef[]>([]);
  archivedItems = $state<ObjectSummary[]>([]);

  saveStatus = $state<SaveStatus>("idle");
  errorBanner = $state<string | null>(null);
  diskConflict = $state<DiskConflict | null>(null);
  isSyncingSpace = $state(false);

  titleDraft = $state("");

  private hooks: WorkspaceHooks;
  private saveStatusTimer: ReturnType<typeof setTimeout> | null = null;
  private activeSaves = 0;
  private titleSaveTimer: ReturnType<typeof setTimeout> | null = null;

  constructor(hooks: WorkspaceHooks = {}) {
    this.hooks = hooks;
  }

  get activeSpace(): Space | null {
    const snap = this.snapshot;
    return snap?.spaces.find((s) => s.id === snap.active_space_id) ?? null;
  }

  get isLinkedSpace(): boolean {
    return this.activeSpace?.source_kind === "folder";
  }

  get selectedObject(): ObjectSummary | null {
    return this.snapshot?.objects.find((o) => o.id === this.selectedObjectId) ?? null;
  }

  get selectedType() {
    return this.snapshot?.object_types.find((t) => t.id === this.selectedObject?.type_id) ?? null;
  }

  get isBoardObject(): boolean {
    const detail = this.activeObjectDetail;
    return Boolean(
      detail &&
        this.snapshot?.object_types.find((t) => t.id === detail.object.type_id)?.layout ===
          "board"
    );
  }

  get activeCollectionType() {
    if (this.viewMode.kind !== "collection" || !this.viewMode.typeId) return null;
    const targetId = this.viewMode.typeId;
    return this.snapshot?.object_types.find((t) => t.id === targetId) ?? null;
  }

  get canGoBack(): boolean {
    return canGoBackIndex(this.historyIndex);
  }

  get canGoForward(): boolean {
    return canGoForwardIndex(this.historyIndex, this.historyStack.length);
  }

  showError(err: unknown) {
    this.setError(err instanceof Error ? err.message : String(err));
  }

  setError(message: string | null) {
    this.errorBanner = message;
  }

  setDiskConflict(conflict: DiskConflict | null) {
    this.diskConflict = conflict;
  }

  clearDiskConflictFor(objectId: string) {
    if (this.diskConflict?.objectId === objectId) {
      this.diskConflict = null;
    }
  }

  setSyncingSpace(syncing: boolean) {
    this.isSyncingSpace = syncing;
  }

  applySnapshot(next: WorkspaceSnapshot) {
    this.snapshot = next;
  }

  /** Applies a loaded snapshot only if the user is still on `spaceId`. */
  applySnapshotIfActiveSpace(spaceId: string, next: WorkspaceSnapshot): boolean {
    if (this.snapshot?.active_space_id !== spaceId) return false;
    this.snapshot = next;
    return true;
  }

  /**
   * Loads and applies the snapshot for `spaceId`. Returns null when the active
   * space changed while loading (stale response), leaving current state intact.
   */
  async refreshSnapshotFromDb(spaceId: string): Promise<WorkspaceSnapshot | null> {
    const next = await loadWorkspaceSnapshot(spaceId);
    return this.applySnapshotIfActiveSpace(spaceId, next) ? next : null;
  }

  /**
   * Replaces the active object detail. By default also syncs `titleDraft` to the
   * loaded title; pass `syncTitle = false` when only non-title fields changed.
   */
  replaceActiveDetail(detail: ObjectDetail, syncTitle = true) {
    this.activeObjectDetail = detail;
    if (syncTitle) {
      this.titleDraft = detail.object.title;
    }
  }

  /**
   * Refreshes the selected object after an external DB/API change, respecting
   * editor dirty guards. Boards reload through the hook; documents reload detail.
   */
  async refreshSelectedObjectDetail(
    objectId: string,
    options: DetailRefreshOptions = {}
  ): Promise<"reloaded" | "skipped" | "none"> {
    if (this.viewMode.kind !== "object" || this.selectedObjectId !== objectId) {
      return "none";
    }
    if (this.isBoardObject) {
      if (options.isBoardDirty?.()) return "skipped";
      await options.reloadBoard?.();
      return "reloaded";
    }
    if (options.isBlockDirty?.()) return "skipped";
    const fresh = await getObjectDetail(objectId).catch(() => null);
    if (fresh && this.selectedObjectId === objectId) {
      this.replaceActiveDetail(fresh);
      return "reloaded";
    }
    return "none";
  }

  beginSaving() {
    this.activeSaves++;
    if (this.saveStatusTimer) {
      clearTimeout(this.saveStatusTimer);
      this.saveStatusTimer = null;
    }
    this.saveStatus = "saving";
  }

  finishSaving(succeeded: boolean) {
    this.activeSaves = Math.max(0, this.activeSaves - 1);
    if (this.activeSaves > 0) return;
    if (!succeeded) {
      this.saveStatus = "idle";
      return;
    }
    this.saveStatus = "saved";
    if (this.saveStatusTimer) clearTimeout(this.saveStatusTimer);
    this.saveStatusTimer = setTimeout(() => {
      this.saveStatus = "idle";
      this.saveStatusTimer = null;
    }, 1600);
  }

  ensureTab(entry: NavEntry) {
    const res = addTabIfMissing(this.openTabs, entry);
    this.openTabs = res.tabs;
    this.activeTabId = res.tabId;
  }

  async handleSelectTab(tabId: string) {
    const target = this.openTabs.find((t) => t.id === tabId);
    if (!target) return;
    if (target.id === this.activeTabId) return;
    if (target.kind === "object") {
      await this.selectObject(target.objectId);
    } else {
      await this.openCollection(target.typeId);
    }
  }

  async handleCloseTab(tabId: string) {
    if (this.openTabs.length <= 1) return;
    const wasActive = this.activeTabId === tabId;
    const res = removeTab(this.openTabs, tabId);
    if (res.tabs === this.openTabs) return;
    this.openTabs = res.tabs;
    if (wasActive && res.fallback) {
      if (res.fallback.kind === "object") {
        await this.selectObject(res.fallback.objectId);
      } else {
        await this.openCollection(res.fallback.typeId);
      }
    }
  }

  removeObjectFromTabs(objectId: string) {
    const id = `obj:${objectId}`;
    const next = removeObjectTab(this.openTabs, objectId);
    if (next === this.openTabs) return;
    this.openTabs = next;
    if (this.activeTabId === id) {
      this.activeTabId = null;
    }
  }

  pushHistory(entry: NavEntry) {
    const res = pushHistoryEntry(this.historyStack, this.historyIndex, entry);
    if (res.stack === this.historyStack) return;
    this.historyStack = res.stack;
    this.historyIndex = res.index;
  }

  /** Flushes a debounced title edit (if any) before leaving the current object. */
  async flushPendingTitle() {
    if (!this.titleSaveTimer) return;
    clearTimeout(this.titleSaveTimer);
    this.titleSaveTimer = null;
    if (this.selectedObjectId) {
      await this.persistTitle(this.selectedObjectId, this.titleDraft);
    }
  }

  async persistTitle(objectId: string, nextTitle: string) {
    if (!this.snapshot) return;
    this.beginSaving();
    let ok = false;
    try {
      const updated = await updateObject({ id: objectId, title: nextTitle });
      ok = true;
      if (!this.snapshot) return;
      this.snapshot = {
        ...this.snapshot,
        objects: this.snapshot.objects.map((o) => (o.id === objectId ? updated : o)),
      };
      if (this.activeObjectDetail?.object.id === objectId) {
        this.activeObjectDetail = { ...this.activeObjectDetail, object: updated };
      }
      this.collectionItems = this.collectionItems.map((ci) =>
        ci.object.id === objectId ? { ...ci, object: updated } : ci
      );
    } catch (err) {
      this.showError(err);
    } finally {
      this.finishSaving(ok);
    }
  }

  handleTitleInput(e: Event) {
    const val = (e.currentTarget as HTMLInputElement).value;
    this.titleDraft = val;
    const targetId = this.selectedObjectId;
    if (!targetId || !this.snapshot) return;

    this.snapshot = {
      ...this.snapshot,
      objects: this.snapshot.objects.map((o) =>
        o.id === targetId ? { ...o, title: val } : o
      ),
    };

    if (this.titleSaveTimer) clearTimeout(this.titleSaveTimer);
    this.titleSaveTimer = setTimeout(() => {
      this.titleSaveTimer = null;
      void this.persistTitle(targetId, val);
    }, 300);
  }

  handleTitleBlur() {
    if (this.titleSaveTimer) {
      clearTimeout(this.titleSaveTimer);
      this.titleSaveTimer = null;
    }
    if (this.selectedObjectId) {
      void this.persistTitle(this.selectedObjectId, this.titleDraft);
    }
  }

  handleTitleKeydown(e: KeyboardEvent) {
    if (e.key === "Enter") {
      e.preventDefault();
      (e.currentTarget as HTMLInputElement).blur();
    }
  }

  async loadCollectionData(typeId: string | null) {
    const snap = this.snapshot;
    if (!snap) return;
    try {
      const [items, views] = await Promise.all([
        listObjectsWithProperties(snap.active_space_id, typeId),
        listViews(snap.active_space_id, typeId),
      ]);
      this.collectionItems = items;
      this.collectionViews = views;
    } catch (err) {
      this.showError(err);
    }
  }

  async openCollection(typeId: string | null, recordHistory = true) {
    await this.hooks.beforeNavigate?.();
    this.hooks.closeMenus?.();
    this.activeTypeFilter = typeId;
    const entry: NavEntry = { kind: "collection", typeId };
    this.viewMode = entry;
    this.ensureTab(entry);
    if (recordHistory) this.pushHistory(entry);
    await this.loadCollectionData(typeId);
  }

  async handleSetTypeFilter(typeId: string | null) {
    this.activeTypeFilter = typeId;
    if (this.viewMode.kind === "collection") {
      await this.openCollection(typeId, false);
    }
  }

  async selectObject(objectId: string | null, recordHistory = true) {
    await this.hooks.beforeNavigate?.();
    this.hooks.closeMenus?.();
    this.diskConflict = null;
    this.selectedObjectId = objectId;
    if (!objectId) {
      this.activeObjectDetail = null;
      this.backlinks = [];
      this.titleDraft = "";
      return;
    }
    const entry: NavEntry = { kind: "object", objectId };
    this.viewMode = entry;
    this.ensureTab(entry);
    if (recordHistory) this.pushHistory(entry);

    try {
      const [detail, incoming] = await Promise.all([
        getObjectDetail(objectId),
        getObjectBacklinks(objectId),
      ]);
      if (this.selectedObjectId === objectId) {
        this.activeObjectDetail = detail;
        this.backlinks = incoming;
        this.titleDraft = detail.object.title;
        if (detail.object.file_rel_path && this.isLinkedSpace) {
          void checkObjectDiskStatus(objectId)
            .then((st) => {
              if (this.selectedObjectId !== objectId) return;
              if (st.status === "modified") {
                this.diskConflict = {
                  objectId,
                  kind: "modified",
                  message: "This file changed on disk outside karsabase.",
                };
              } else if (st.status === "missing") {
                this.diskConflict = {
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
      this.showError(err);
    }
  }

  async navigateHistory(delta: -1 | 1) {
    const nextIdx = this.historyIndex + delta;
    if (nextIdx < 0 || nextIdx >= this.historyStack.length) return;
    this.historyIndex = nextIdx;
    const target = this.historyStack[nextIdx];
    if (target.kind === "object") {
      await this.selectObject(target.objectId, false);
    } else {
      await this.openCollection(target.typeId, false);
    }
  }

  async refreshSnapshot(
    preferredObjectId?: string | null,
    targetSpaceId?: string | null
  ) {
    const data = await loadWorkspaceSnapshot(targetSpaceId);
    this.snapshot = data;
    this.activeTypeFilter = null;
    const targetId =
      preferredObjectId !== undefined
        ? preferredObjectId
        : this.selectedObjectId && data.objects.some((o) => o.id === this.selectedObjectId)
          ? this.selectedObjectId
          : data.objects[0]?.id ?? null;
    if (targetId) {
      await this.selectObject(targetId, true);
    } else {
      await this.openCollection(null, true);
    }
  }

  resetNavigation() {
    this.historyStack = [];
    this.historyIndex = -1;
    this.openTabs = [];
    this.activeTabId = null;
    this.selectedObjectId = null;
    this.activeObjectDetail = null;
    this.backlinks = [];
  }

  async handleSwitchSpace(spaceId: string) {
    if (this.snapshot?.active_space_id === spaceId) return;
    await this.hooks.beforeNavigate?.();
    this.resetNavigation();
    try {
      await this.refreshSnapshot(null, spaceId);
    } catch (err) {
      this.showError(err);
    }
  }

  async handleCreateSpace(input: CreateSpaceInput): Promise<Space | null> {
    this.errorBanner = null;
    try {
      const created = await createSpace(input);
      await this.handleSwitchSpace(created.id);
      return created;
    } catch (err) {
      this.showError(err);
      return null;
    }
  }

  async handleImportSpaceFromFolder(
    fileList: FileList,
    preferredName?: string,
    preferredIcon?: string
  ): Promise<boolean> {
    this.errorBanner = null;
    try {
      await this.hooks.beforeNavigate?.();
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
      this.historyStack = [];
      this.historyIndex = -1;
      this.selectedObjectId = null;
      this.activeObjectDetail = null;
      this.backlinks = [];
      await this.refreshSnapshot(result.first_object_id, result.space.id);
      const skipSuffix =
        result.skipped_count > 0 ? ` · ${result.skipped_count} skipped` : "";
      pushToast(
        `Imported "${result.space.name}" (${result.imported_count} files${skipSuffix})`,
        { tone: "success", durationMs: 4200 }
      );
      return true;
    } catch (err) {
      this.showError(err);
      return false;
    }
  }

  async handleOpenLinkedFolder(
    preferredName?: string,
    preferredIcon?: string
  ): Promise<boolean> {
    this.errorBanner = null;
    try {
      const pickedPath = await pickNativeFolder();
      if (!pickedPath) return false;
      await this.hooks.beforeNavigate?.();
      const result = await openLinkedFolderSpace({
        root_path: pickedPath,
        name: preferredName,
        icon: preferredIcon,
        is_repo_root: true,
      });
      this.historyStack = [];
      this.historyIndex = -1;
      this.selectedObjectId = null;
      this.activeObjectDetail = null;
      this.backlinks = [];
      this.diskConflict = null;
      await this.refreshSnapshot(result.first_object_id, result.space.id);
      const summary =
        result.added + result.updated + result.removed > 0
          ? `+${result.added} · ~${result.updated} · -${result.removed}`
          : "blueprint ready";
      const truncSuffix = result.truncated ? " · capped at 5000 files" : "";
      pushToast(`Opened project "${result.space.name}" (${summary}${truncSuffix})`, {
        tone: "success",
        durationMs: 4200,
      });
      return true;
    } catch (err) {
      this.showError(err);
      return false;
    }
  }

  async handleDeleteSpace(spaceId: string) {
    this.errorBanner = null;
    const target = this.snapshot?.spaces.find((s) => s.id === spaceId);
    try {
      await deleteSpace(spaceId);
      const nextSpaceId =
        this.snapshot?.active_space_id === spaceId ? null : this.snapshot?.active_space_id;
      const updated = await loadWorkspaceSnapshot(nextSpaceId);
      this.snapshot = updated;
      if (target?.source_kind === "folder") {
        pushToast(`Unlinked "${target.name}" (files untouched on disk)`, { durationMs: 3600 });
      }
    } catch (err) {
      this.showError(err);
    }
  }

  async loadArchivedItems(): Promise<boolean> {
    if (!this.snapshot) return false;
    this.errorBanner = null;
    try {
      this.archivedItems = await listArchivedObjects(this.snapshot.active_space_id);
      return true;
    } catch (err) {
      this.showError(err);
      return false;
    }
  }

  async handleRestoreArchived(objectId: string) {
    this.errorBanner = null;
    try {
      const restored = await archiveObject(objectId, false);
      this.archivedItems = this.archivedItems.filter((item) => item.id !== objectId);
      if (this.snapshot) {
        this.snapshot = {
          ...this.snapshot,
          objects: [restored, ...this.snapshot.objects],
        };
      }
      if (this.viewMode.kind === "collection") {
        await this.loadCollectionData(this.viewMode.typeId);
      }
      pushToast(`Restored "${restored.title || "Untitled"}"`, { tone: "success" });
    } catch (err) {
      this.showError(err);
    }
  }

  async handleDeleteArchived(objectId: string) {
    this.errorBanner = null;
    const deletedTitle =
      this.archivedItems.find((item) => item.id === objectId)?.title || "Untitled";
    try {
      await deleteObject(objectId);
      this.archivedItems = this.archivedItems.filter((item) => item.id !== objectId);
      pushToast(
        this.isLinkedSpace
          ? `Moved "${deletedTitle}" to Recycle Bin`
          : `Deleted "${deletedTitle}"`,
        { tone: "danger" }
      );
    } catch (err) {
      this.showError(err);
    }
  }

  async handleCreateObject(
    typeId: string,
    initialProp?: { propertyId: string; valueJson: string },
    folderPath?: string
  ) {
    const snap = this.snapshot;
    if (!snap) return;
    this.errorBanner = null;
    try {
      await this.hooks.beforeNavigate?.();
      const created = await createObject({
        space_id: snap.active_space_id,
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
      const current = this.snapshot;
      if (!current) return;
      const nextFolders = created.object.folder_path
        ? Array.from(
            new Set([
              ...current.folders,
              ...collectAncestorFolderPaths(created.object.folder_path),
            ])
          ).sort((a, b) => a.toLowerCase().localeCompare(b.toLowerCase()))
        : current.folders;
      this.snapshot = {
        ...current,
        objects: [created.object, ...current.objects],
        folders: nextFolders,
      };
      if (this.activeTypeFilter && this.activeTypeFilter !== typeId) {
        this.activeTypeFilter = typeId;
      }
      this.selectedObjectId = created.object.id;
      this.activeObjectDetail = created;
      this.backlinks = [];
      this.titleDraft = created.object.title;
      this.hooks.closeMenus?.();

      const entry: NavEntry = { kind: "object", objectId: created.object.id };
      this.viewMode = entry;
      this.ensureTab(entry);
      this.pushHistory(entry);

      await this.hooks.focusTitleInput?.();
    } catch (err) {
      this.showError(err);
    }
  }

  async handleExportMarkdownById(objectId: string) {
    const targetObj = this.snapshot?.objects.find((o) => o.id === objectId);
    if (!targetObj) return;
    this.errorBanner = null;
    try {
      if (objectId === this.selectedObjectId) {
        await this.hooks.beforeNavigate?.();
      }
      const md = await exportObjectMarkdown(objectId);
      const rawTitle = (
        objectId === this.selectedObjectId ? this.titleDraft || targetObj.title : targetObj.title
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
      this.showError(err);
    }
  }

  async handleImportMarkdown(file: File) {
    if (!this.snapshot) return;
    this.errorBanner = null;
    try {
      const markdown = await file.text();
      const current = this.snapshot;
      if (!current) return;
      const title = file.name.replace(/\.(md|markdown|txt)$/i, "").trim() || "Imported Note";
      const targetTypeId =
        this.activeTypeFilter ??
        current.object_types.find((t) => t.key === "page")?.id ??
        current.object_types[0]?.id;
      if (!targetTypeId) return;

      const imported = await importMarkdownObject({
        space_id: current.active_space_id,
        type_id: targetTypeId,
        title,
        markdown,
      });

      const latest = this.snapshot;
      if (!latest) return;
      this.snapshot = {
        ...latest,
        objects: [imported.object, ...latest.objects],
      };
      this.selectedObjectId = imported.object.id;
      this.activeObjectDetail = imported;
      this.backlinks = [];
      this.titleDraft = imported.object.title;
      const entry: NavEntry = { kind: "object", objectId: imported.object.id };
      this.viewMode = entry;
      this.pushHistory(entry);
      pushToast(`Imported "${imported.object.title || "Untitled"}"`, { tone: "success" });
    } catch (err) {
      this.showError(err);
    }
  }

  async handleChangeObjectType(newTypeId: string) {
    const objectId = this.selectedObjectId;
    if (!objectId || !this.snapshot) return;
    this.errorBanner = null;
    try {
      const updated = await updateObject({
        id: objectId,
        type_id: newTypeId,
      });
      const current = this.snapshot;
      if (current) {
        this.snapshot = {
          ...current,
          objects: current.objects.map((o) => (o.id === updated.id ? updated : o)),
        };
      }
      if (this.activeObjectDetail?.object.id === updated.id) {
        this.activeObjectDetail = { ...this.activeObjectDetail, object: updated };
      }
    } catch (err) {
      this.showError(err);
    }
  }

  async handleArchiveObjectById(id: string) {
    if (!this.snapshot) return;
    this.errorBanner = null;
    try {
      const wasSelected = id === this.selectedObjectId;
      const archivedTitle =
        this.snapshot.objects.find((o) => o.id === id)?.title || "Untitled";
      await archiveObject(id, true);
      this.removeObjectFromTabs(id);
      const current = this.snapshot;
      if (!current) return;
      const remaining = current.objects.filter((o) => o.id !== id);
      this.snapshot = { ...current, objects: remaining };
      if (wasSelected) {
        const nextList = this.activeTypeFilter
          ? remaining.filter((o) => o.type_id === this.activeTypeFilter)
          : remaining;
        if (nextList[0] ?? remaining[0]) {
          await this.selectObject((nextList[0] ?? remaining[0]).id);
        } else {
          await this.openCollection(this.activeTypeFilter);
        }
      }
      pushToast(`Archived "${archivedTitle}"`, {
        actionLabel: "Undo",
        durationMs: 4800,
        onAction: async () => {
          try {
            const restored = await archiveObject(id, false);
            if (this.snapshot && !this.snapshot.objects.some((o) => o.id === restored.id)) {
              this.snapshot = {
                ...this.snapshot,
                objects: [restored, ...this.snapshot.objects],
              };
            }
            await this.selectObject(restored.id);
            pushToast(`Restored "${restored.title || "Untitled"}"`, { tone: "success" });
          } catch (undoErr) {
            this.showError(undoErr);
          }
        },
      });
    } catch (err) {
      this.showError(err);
    }
  }

  async handleDeleteObjectById(id: string) {
    if (!this.snapshot) return;
    this.errorBanner = null;
    try {
      const wasSelected = id === this.selectedObjectId;
      const deletedTitle =
        this.snapshot.objects.find((o) => o.id === id)?.title || "Untitled";
      await deleteObject(id);
      this.removeObjectFromTabs(id);
      const current = this.snapshot;
      if (!current) return;
      const remaining = current.objects.filter((o) => o.id !== id);
      this.snapshot = { ...current, objects: remaining };
      if (wasSelected) {
        const nextList = this.activeTypeFilter
          ? remaining.filter((o) => o.type_id === this.activeTypeFilter)
          : remaining;
        if (nextList[0] ?? remaining[0]) {
          await this.selectObject((nextList[0] ?? remaining[0]).id);
        } else {
          await this.openCollection(this.activeTypeFilter);
        }
      }
      pushToast(
        this.isLinkedSpace
          ? `Moved "${deletedTitle}" to Recycle Bin`
          : `Deleted "${deletedTitle}"`,
        { tone: "danger" }
      );
    } catch (err) {
      this.showError(err);
    }
  }

  async handleSavePropertyForObject(
    objectId: string,
    propertyId: string,
    valueJson: string
  ) {
    this.errorBanner = null;
    this.beginSaving();
    let ok = false;
    try {
      const saved = await setPropertyValue({
        object_id: objectId,
        property_id: propertyId,
        value_json: valueJson,
      });
      ok = true;

      if (this.activeObjectDetail?.object.id === objectId) {
        const exists = this.activeObjectDetail.property_values.some(
          (pv) => pv.property_id === propertyId
        );
        const nextValues = exists
          ? this.activeObjectDetail.property_values.map((pv) =>
              pv.property_id === propertyId ? saved : pv
            )
          : [...this.activeObjectDetail.property_values, saved];
        this.activeObjectDetail = {
          ...this.activeObjectDetail,
          property_values: nextValues,
        };
      }

      this.collectionItems = this.collectionItems.map((ci) => {
        if (ci.object.id !== objectId) return ci;
        const exists = ci.property_values.some((pv) => pv.property_id === propertyId);
        const nextValues = exists
          ? ci.property_values.map((pv) => (pv.property_id === propertyId ? saved : pv))
          : [...ci.property_values, saved];
        return { ...ci, property_values: nextValues };
      });
    } catch (err) {
      this.showError(err);
    } finally {
      this.finishSaving(ok);
    }
  }

  async handleSaveProperty(propertyId: string, valueJson: string) {
    if (!this.selectedObjectId) return;
    await this.handleSavePropertyForObject(this.selectedObjectId, propertyId, valueJson);
  }

  async handlePromoteBoardCard(card: CardElement): Promise<ObjectSummary | null> {
    if (!this.snapshot) return null;
    this.errorBanner = null;
    const noteType =
      this.snapshot.object_types.find((t) => t.key === "note") ??
      this.snapshot.object_types.find((t) => t.key === "page") ??
      this.snapshot.object_types.find((t) => t.layout !== "board");
    if (!noteType) {
      this.showError("No Note or Page object type found in this space.");
      return null;
    }
    try {
      const { title, blocks } = cardTextToNote(card.text);
      const created = await createObject({
        space_id: this.snapshot.active_space_id,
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
      const current = this.snapshot;
      if (!current) return null;
      this.snapshot = {
        ...current,
        objects: [created.object, ...current.objects],
      };
      pushToast(`Created ${noteType.name}: ${title}`, {
        tone: "success",
        actionLabel: "Open",
        onAction: () => this.selectObject(created.object.id),
      });
      return created.object;
    } catch (err) {
      this.showError(err);
      return null;
    }
  }

  async handleSaveBlocks(blocks: BlockInput[]) {
    const objectId = this.activeObjectDetail?.object.id;
    if (!objectId) return;
    this.errorBanner = null;
    this.beginSaving();
    let ok = false;
    try {
      const saved = await saveObjectBlocks({ object_id: objectId, blocks });
      ok = true;
      if (this.activeObjectDetail?.object.id === objectId) {
        this.activeObjectDetail = { ...this.activeObjectDetail, blocks: saved };
      }
      if (this.diskConflict?.objectId === objectId) {
        this.diskConflict = null;
      }
    } catch (err) {
      const msg = err instanceof Error ? err.message : String(err);
      if (msg.includes("CONFLICT:")) {
        this.diskConflict = {
          objectId,
          kind: "conflict",
          message: "File changed on disk outside karsabase. Changes were not overwritten.",
          pendingBlocks: blocks,
        };
      } else {
        this.showError(err);
      }
    } finally {
      this.finishSaving(ok);
    }
  }

  async handleCreateFolder(path: string): Promise<boolean> {
    const snap = this.snapshot;
    if (!snap) return false;
    this.errorBanner = null;
    try {
      const normalized = await createFolder({
        space_id: snap.active_space_id,
        path,
      });
      const updated = await loadWorkspaceSnapshot(snap.active_space_id);
      this.snapshot = updated;
      pushToast(`Created folder "${normalized}"`, { tone: "success" });
      return true;
    } catch (err) {
      this.showError(err);
      return false;
    }
  }

  async handleRenameFolder(oldPath: string, newPath: string): Promise<boolean> {
    const snap = this.snapshot;
    if (!snap) return false;
    this.errorBanner = null;
    try {
      await renameFolder({
        space_id: snap.active_space_id,
        old_path: oldPath,
        new_path: newPath,
      });
      const updated = await loadWorkspaceSnapshot(snap.active_space_id);
      this.snapshot = updated;
      const detail = this.activeObjectDetail;
      if (detail) {
        const fresh = updated.objects.find((o) => o.id === detail.object.id);
        if (fresh) {
          this.activeObjectDetail = { ...detail, object: fresh };
        }
      }
      return true;
    } catch (err) {
      this.showError(err);
      return false;
    }
  }

  async handleDeleteFolder(path: string) {
    const snap = this.snapshot;
    if (!snap) return;
    this.errorBanner = null;
    try {
      await deleteFolder({
        space_id: snap.active_space_id,
        path,
      });
      const updated = await loadWorkspaceSnapshot(snap.active_space_id);
      this.snapshot = updated;
      const detail = this.activeObjectDetail;
      if (detail) {
        const fresh = updated.objects.find((o) => o.id === detail.object.id);
        if (fresh) {
          this.activeObjectDetail = { ...detail, object: fresh };
        }
      }
      pushToast(`Removed folder "${path}" (files kept)`, { tone: "default" });
    } catch (err) {
      this.showError(err);
    }
  }

  async handleMoveObjectToFolder(objectId: string, folderPath: string) {
    if (!this.snapshot) return;
    const norm = normalizeFolderPath(folderPath);
    const existing = this.snapshot.objects.find((o) => o.id === objectId);
    if (!existing || normalizeFolderPath(existing.folder_path || "") === norm) return;
    this.errorBanner = null;
    try {
      const updatedObj = await updateObject({ id: objectId, folder_path: norm });
      const current = this.snapshot;
      if (!current) return;
      const nextFolders = norm
        ? Array.from(
            new Set([...current.folders, ...collectAncestorFolderPaths(norm)])
          ).sort((a, b) => a.toLowerCase().localeCompare(b.toLowerCase()))
        : current.folders;
      this.snapshot = {
        ...current,
        objects: current.objects.map((o) => (o.id === objectId ? updatedObj : o)),
        folders: nextFolders,
      };
      if (this.activeObjectDetail?.object.id === objectId) {
        this.activeObjectDetail = { ...this.activeObjectDetail, object: updatedObj };
      }
      pushToast(
        norm ? `Moved to "${norm}"` : "Moved to root",
        { tone: "success", durationMs: 2200 }
      );
    } catch (err) {
      this.showError(err);
    }
  }

  async handleCreateType(input: CreateObjectTypeInput): Promise<ObjectType | null> {
    this.errorBanner = null;
    try {
      const created = await createObjectType(input);
      const current = this.snapshot;
      if (current) {
        this.snapshot = {
          ...current,
          object_types: [...current.object_types, created],
        };
      }
      return created;
    } catch (err) {
      this.showError(err);
      return null;
    }
  }

  async handleCreatePropertyDef(
    input: CreatePropertyDefInput
  ): Promise<PropertyDef | null> {
    this.errorBanner = null;
    try {
      const created = await createPropertyDef(input);
      const updatedSnap = await loadWorkspaceSnapshot(this.snapshot?.active_space_id);
      this.snapshot = updatedSnap;
      return created;
    } catch (err) {
      this.showError(err);
      return null;
    }
  }

  async handleSaveView(input: CreateViewInput): Promise<ViewDef | null> {
    this.errorBanner = null;
    try {
      const created = await createView(input);
      this.collectionViews = [...this.collectionViews, created];
      return created;
    } catch (err) {
      this.showError(err);
      return null;
    }
  }

  async handleDeleteView(viewId: string) {
    this.errorBanner = null;
    try {
      await deleteView(viewId);
      this.collectionViews = this.collectionViews.filter((v) => v.id !== viewId);
    } catch (err) {
      this.showError(err);
    }
  }

  dispose() {
    if (this.titleSaveTimer) {
      clearTimeout(this.titleSaveTimer);
      this.titleSaveTimer = null;
    }
    if (this.saveStatusTimer) {
      clearTimeout(this.saveStatusTimer);
      this.saveStatusTimer = null;
    }
  }
}
