import { getObjectBacklinks, getObjectDetail, listObjectsWithProperties, updateObject } from "$lib/api/objects";
import { checkObjectDiskStatus } from "$lib/api/linked";
import { loadWorkspaceSnapshot } from "$lib/api/spaces";
import { listViews } from "$lib/api/views";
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
  ObjectDetail,
  ObjectSummary,
  ObjectWithProperties,
  Space,
  ViewDef,
  WorkspaceSnapshot,
} from "$lib/domain/types";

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
    this.errorBanner = err instanceof Error ? err.message : String(err);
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
