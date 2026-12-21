import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { LinkedSyncResult, PendingPairingView } from "$lib/domain/types";
import {
  FOLDER_OBJ_A,
  FOLDER_OBJ_B,
  FOLDER_SPACE_ID,
  OBJ_A,
  OBJ_B,
  OBJ_BOARD,
  OTHER_SPACE_ID,
  PAGE_TYPE,
  SPACE_ID,
  deferred,
  flushMicrotasks,
  makeDetail,
  makeDetailFor,
  makeFolderSnapshot,
  makeFolderSpace,
  makeSnapshot,
  makeSpace,
  makeView,
} from "./testFixtures";

const api = vi.hoisted(() => ({
  saveObjectBlocks: vi.fn(),
  createFolder: vi.fn(),
  deleteFolder: vi.fn(),
  importSpaceFromFolder: vi.fn(),
  prepareFolderImport: vi.fn(),
  renameFolder: vi.fn(),
  checkObjectDiskStatus: vi.fn(),
  listenVaultFsChanged: vi.fn(),
  reloadObjectFromDisk: vi.fn(),
  syncLinkedSpace: vi.fn(),
  unwatchLinkedSpace: vi.fn(),
  watchLinkedSpace: vi.fn(),
  openLinkedFolderSpace: vi.fn(),
  pickNativeFolder: vi.fn(),
  listenLocalApiDataChanged: vi.fn(),
  listenPairingRequested: vi.fn(),
  archiveObject: vi.fn(),
  createObject: vi.fn(),
  createObjectType: vi.fn(),
  createPropertyDef: vi.fn(),
  deleteObject: vi.fn(),
  exportObjectMarkdown: vi.fn(),
  getObjectBacklinks: vi.fn(),
  getObjectDetail: vi.fn(),
  importMarkdownObject: vi.fn(),
  listObjectsWithProperties: vi.fn(),
  setPropertyValue: vi.fn(),
  updateObject: vi.fn(),
  getDbDataVersion: vi.fn(),
  createSpace: vi.fn(),
  deleteSpace: vi.fn(),
  listArchivedObjects: vi.fn(),
  loadWorkspaceSnapshot: vi.fn(),
  createView: vi.fn(),
  deleteView: vi.fn(),
  listViews: vi.fn(),
}));

vi.mock("$lib/api/blocks", () => ({ saveObjectBlocks: api.saveObjectBlocks }));
vi.mock("$lib/api/folders", () => ({
  createFolder: api.createFolder,
  deleteFolder: api.deleteFolder,
  importSpaceFromFolder: api.importSpaceFromFolder,
  prepareFolderImport: api.prepareFolderImport,
  renameFolder: api.renameFolder,
}));
vi.mock("$lib/api/linked", () => ({
  checkObjectDiskStatus: api.checkObjectDiskStatus,
  listenVaultFsChanged: api.listenVaultFsChanged,
  reloadObjectFromDisk: api.reloadObjectFromDisk,
  syncLinkedSpace: api.syncLinkedSpace,
  unwatchLinkedSpace: api.unwatchLinkedSpace,
  watchLinkedSpace: api.watchLinkedSpace,
  openLinkedFolderSpace: api.openLinkedFolderSpace,
  pickNativeFolder: api.pickNativeFolder,
}));
vi.mock("$lib/api/localApi", () => ({
  listenLocalApiDataChanged: api.listenLocalApiDataChanged,
  listenPairingRequested: api.listenPairingRequested,
}));
vi.mock("$lib/api/objects", () => ({
  archiveObject: api.archiveObject,
  createObject: api.createObject,
  createObjectType: api.createObjectType,
  createPropertyDef: api.createPropertyDef,
  deleteObject: api.deleteObject,
  exportObjectMarkdown: api.exportObjectMarkdown,
  getObjectBacklinks: api.getObjectBacklinks,
  getObjectDetail: api.getObjectDetail,
  importMarkdownObject: api.importMarkdownObject,
  listObjectsWithProperties: api.listObjectsWithProperties,
  setPropertyValue: api.setPropertyValue,
  updateObject: api.updateObject,
}));
vi.mock("$lib/api/settings", () => ({
  getDbDataVersion: api.getDbDataVersion,
}));
vi.mock("$lib/api/spaces", () => ({
  createSpace: api.createSpace,
  deleteSpace: api.deleteSpace,
  listArchivedObjects: api.listArchivedObjects,
  loadWorkspaceSnapshot: api.loadWorkspaceSnapshot,
}));
vi.mock("$lib/api/views", () => ({
  createView: api.createView,
  deleteView: api.deleteView,
  listViews: api.listViews,
}));

import { SyncController, type SyncHooks } from "./sync.svelte";
import { WorkspaceStore } from "./workspace.svelte";
import { disposeToasts, toastState } from "./toasts.svelte";

type MockedSyncHooks = {
  [K in keyof Required<SyncHooks>]: ReturnType<typeof vi.fn>;
};

let hooks: MockedSyncHooks;
let ws: WorkspaceStore;
let sync: SyncController;
let unlisten: {
  vault: ReturnType<typeof vi.fn>;
  pairing: ReturnType<typeof vi.fn>;
  local: ReturnType<typeof vi.fn>;
};
let listeners: {
  vault?: (payload: { space_id: string }) => void;
  pairing?: (pairing: PendingPairingView) => void;
  local?: (payload: { space_id: string; object_id: string }) => void;
};

function emptySyncResult(overrides: Partial<LinkedSyncResult> = {}): LinkedSyncResult {
  return {
    space: makeFolderSpace(),
    added: 0,
    updated: 0,
    removed: 0,
    skipped_count: 0,
    truncated: false,
    first_object_id: null,
    ...overrides,
  };
}

async function setupFolderWorkspace() {
  const snap = makeFolderSnapshot();
  api.loadWorkspaceSnapshot.mockResolvedValue(snap);
  api.getObjectDetail.mockImplementation(async (id: string) => makeDetailFor(id));
  await ws.refreshSnapshot(FOLDER_OBJ_A.id, FOLDER_SPACE_ID);
  await flushMicrotasks();
  return snap;
}

beforeEach(() => {
  vi.resetAllMocks();
  unlisten = {
    vault: vi.fn(),
    pairing: vi.fn(),
    local: vi.fn(),
  };
  listeners = {};
  hooks = {
    flushPendingEdits: vi.fn(),
    isBlockDirty: vi.fn().mockReturnValue(false),
    discardBlockPending: vi.fn(),
    isBoardDirty: vi.fn().mockReturnValue(false),
    reloadBoard: vi.fn().mockResolvedValue(undefined),
    onPairingRequested: vi.fn(),
  };
  api.getDbDataVersion.mockResolvedValue(null);
  api.listenVaultFsChanged.mockImplementation(async (cb) => {
    listeners.vault = cb;
    return unlisten.vault;
  });
  api.listenPairingRequested.mockImplementation(async (cb) => {
    listeners.pairing = cb;
    return unlisten.pairing;
  });
  api.listenLocalApiDataChanged.mockImplementation(async (cb) => {
    listeners.local = cb;
    return unlisten.local;
  });
  api.loadWorkspaceSnapshot.mockResolvedValue(makeSnapshot());
  api.getObjectDetail.mockImplementation(async (id: string) => makeDetailFor(id));
  api.getObjectBacklinks.mockResolvedValue([]);
  api.listObjectsWithProperties.mockResolvedValue([]);
  api.listViews.mockResolvedValue([]);
  api.checkObjectDiskStatus.mockResolvedValue({
    status: "db",
    file_rel_path: null,
    disk_mtime_ms: null,
    db_mtime_ms: null,
  });
  api.watchLinkedSpace.mockResolvedValue(true);
  api.unwatchLinkedSpace.mockResolvedValue(undefined);
  api.syncLinkedSpace.mockResolvedValue(emptySyncResult());
  toastState.items = [];
  ws = new WorkspaceStore({
    beforeNavigate: vi.fn(),
    closeMenus: vi.fn(),
    focusTitleInput: vi.fn(),
  });
  sync = new SyncController(ws, hooks);
});

afterEach(() => {
  sync.dispose();
  ws.dispose();
  disposeToasts();
  toastState.items = [];
  vi.useRealTimers();
  vi.unstubAllGlobals();
});

describe("lifecycle and watcher", () => {
  it("start registers listeners and polling once; dispose cleans everything up", async () => {
    vi.useFakeTimers();
    api.getDbDataVersion.mockResolvedValue(1);

    sync.start();
    sync.start();
    await flushMicrotasks();

    expect(api.listenVaultFsChanged).toHaveBeenCalledTimes(1);
    expect(api.listenPairingRequested).toHaveBeenCalledTimes(1);
    expect(api.listenLocalApiDataChanged).toHaveBeenCalledTimes(1);
    expect(api.getDbDataVersion).toHaveBeenCalledTimes(1);
    expect(typeof listeners.vault).toBe("function");
    expect(typeof listeners.pairing).toBe("function");
    expect(typeof listeners.local).toBe("function");

    const pairing = { id: "pairing-1" } as PendingPairingView;
    listeners.pairing?.(pairing);
    expect(hooks.onPairingRequested).toHaveBeenCalledWith(pairing);

    await vi.advanceTimersByTimeAsync(4000);
    expect(api.getDbDataVersion).toHaveBeenCalledTimes(2);

    sync.dispose();
    expect(unlisten.vault).toHaveBeenCalledTimes(1);
    expect(unlisten.pairing).toHaveBeenCalledTimes(1);
    expect(unlisten.local).toHaveBeenCalledTimes(1);

    await vi.advanceTimersByTimeAsync(8000);
    expect(api.getDbDataVersion).toHaveBeenCalledTimes(2);
  });

  it("unlistens immediately when a listener promise resolves after dispose", async () => {
    const late = deferred<() => void>();
    api.listenVaultFsChanged.mockReturnValue(late.promise);

    sync.start();
    await flushMicrotasks();
    sync.dispose();
    late.resolve(unlisten.vault);
    await flushMicrotasks();

    expect(unlisten.vault).toHaveBeenCalledTimes(1);
  });

  it("attaches and detaches the linked-folder watcher as the active space changes", () => {
    ws.snapshot = makeSnapshot();
    sync.watchActiveSpace();
    expect(api.watchLinkedSpace).not.toHaveBeenCalled();

    ws.snapshot = makeFolderSnapshot();
    sync.watchActiveSpace();
    expect(api.watchLinkedSpace).toHaveBeenCalledWith(FOLDER_SPACE_ID);

    sync.watchActiveSpace();
    expect(api.watchLinkedSpace).toHaveBeenCalledTimes(1);
    expect(api.unwatchLinkedSpace).not.toHaveBeenCalled();

    ws.snapshot = makeSnapshot();
    sync.watchActiveSpace();
    expect(api.unwatchLinkedSpace).toHaveBeenCalledTimes(1);

    sync.watchActiveSpace();
    expect(api.unwatchLinkedSpace).toHaveBeenCalledTimes(1);
  });

  it("resets the watched space when watchLinkedSpace rejects so a retry can attach", async () => {
    ws.snapshot = makeFolderSnapshot();
    api.watchLinkedSpace.mockRejectedValueOnce(new Error("watcher unavailable"));

    sync.watchActiveSpace();
    await flushMicrotasks();
    sync.watchActiveSpace();

    expect(api.watchLinkedSpace).toHaveBeenCalledTimes(2);
  });
});

describe("manual sync and disk conflict flows", () => {
  it("ignores manual sync when not a linked folder space", async () => {
    ws.snapshot = makeSnapshot();

    await sync.handleSyncActiveSpace();

    expect(api.syncLinkedSpace).not.toHaveBeenCalled();
    expect(hooks.flushPendingEdits).not.toHaveBeenCalled();
  });

  it("manual sync flushes edits, refreshes selected detail, and shows result toast", async () => {
    await setupFolderWorkspace();
    const updatedObj = { ...FOLDER_OBJ_A, title: "Updated Alpha" };
    api.syncLinkedSpace.mockResolvedValue(
      emptySyncResult({ added: 1, updated: 2, removed: 3, first_object_id: FOLDER_OBJ_A.id })
    );
    api.loadWorkspaceSnapshot.mockResolvedValue(
      makeFolderSnapshot({ objects: [updatedObj, FOLDER_OBJ_B] })
    );
    api.getObjectDetail.mockResolvedValue(makeDetail(updatedObj));

    await sync.handleSyncActiveSpace();

    expect(hooks.flushPendingEdits).toHaveBeenCalledTimes(1);
    expect(api.syncLinkedSpace).toHaveBeenCalledWith(FOLDER_SPACE_ID);
    expect(api.loadWorkspaceSnapshot).toHaveBeenLastCalledWith(FOLDER_SPACE_ID);
    expect(ws.snapshot?.objects[0].title).toBe("Updated Alpha");
    expect(ws.activeObjectDetail?.object.title).toBe("Updated Alpha");
    expect(ws.titleDraft).toBe("Updated Alpha");
    expect(ws.diskConflict).toBeNull();
    expect(ws.isSyncingSpace).toBe(false);
    expect(toastState.items.at(-1)?.message).toBe("Synced folder (+1 · ~2 · -3)");
  });

  it("manual sync skips flushing while a disk conflict exists and falls back when selected object disappears", async () => {
    await setupFolderWorkspace();
    ws.diskConflict = { objectId: FOLDER_OBJ_A.id, kind: "modified", message: "changed" };
    api.syncLinkedSpace.mockResolvedValue(
      emptySyncResult({ removed: 1, first_object_id: FOLDER_OBJ_B.id })
    );
    api.loadWorkspaceSnapshot.mockResolvedValue(
      makeFolderSnapshot({ objects: [FOLDER_OBJ_B] })
    );

    await sync.handleSyncActiveSpace();

    expect(hooks.flushPendingEdits).not.toHaveBeenCalled();
    expect(ws.selectedObjectId).toBe(FOLDER_OBJ_B.id);
    expect(ws.activeObjectDetail?.object.id).toBe(FOLDER_OBJ_B.id);
    expect(ws.diskConflict).toBeNull();
    expect(ws.isSyncingSpace).toBe(false);
    expect(toastState.items.at(-1)?.message).toBe("Synced folder (+0 · ~0 · -1)");
  });

  it("manual sync is a no-op while a sync is already in progress", async () => {
    await setupFolderWorkspace();
    ws.isSyncingSpace = true;

    await sync.handleSyncActiveSpace();

    expect(api.syncLinkedSpace).not.toHaveBeenCalled();
    expect(hooks.flushPendingEdits).not.toHaveBeenCalled();
  });

  it("manual sync reports errors and resets the syncing flag", async () => {
    await setupFolderWorkspace();
    api.syncLinkedSpace.mockRejectedValue(new Error("sync failed"));

    await sync.handleSyncActiveSpace();

    expect(ws.errorBanner).toBe("sync failed");
    expect(ws.isSyncingSpace).toBe(false);
  });

  it("handleReloadFromDisk discards pending blocks, reloads detail, and clears conflict", async () => {
    ws.snapshot = makeSnapshot();
    ws.selectedObjectId = "obj-a";
    ws.activeObjectDetail = makeDetailFor("obj-a");
    ws.diskConflict = { objectId: "obj-a", kind: "modified", message: "changed" };
    const fresh = makeDetail({ ...OBJ_A, title: "Fresh From Disk" });
    api.reloadObjectFromDisk.mockResolvedValue(fresh);

    await sync.handleReloadFromDisk();

    expect(hooks.discardBlockPending).toHaveBeenCalledTimes(1);
    expect(api.reloadObjectFromDisk).toHaveBeenCalledWith("obj-a");
    expect(ws.activeObjectDetail).toBe(fresh);
    expect(ws.titleDraft).toBe("Fresh From Disk");
    expect(ws.diskConflict).toBeNull();
    expect(toastState.items.at(-1)?.message).toBe("Reloaded latest file from disk");
  });

  it("handleReloadFromDisk no-ops without conflict and reports errors", async () => {
    await sync.handleReloadFromDisk();
    expect(api.reloadObjectFromDisk).not.toHaveBeenCalled();

    ws.diskConflict = { objectId: "obj-a", kind: "modified", message: "changed" };
    api.reloadObjectFromDisk.mockRejectedValue(new Error("read failed"));

    await sync.handleReloadFromDisk();

    expect(ws.errorBanner).toBe("read failed");
    expect(ws.diskConflict?.objectId).toBe("obj-a");
  });

  it("handleOverwriteDisk saves pending blocks with force_overwrite and clears conflict", async () => {
    ws.snapshot = makeSnapshot();
    ws.selectedObjectId = "obj-a";
    ws.activeObjectDetail = makeDetailFor("obj-a");
    const blocks = [
      { block_type: "paragraph" as const, content_json: "[]", props_json: "{}" },
    ];
    ws.diskConflict = {
      objectId: "obj-a",
      kind: "conflict",
      message: "conflict",
      pendingBlocks: blocks,
    };
    const saved = [
      {
        id: "b1",
        object_id: "obj-a",
        parent_block_id: null,
        position: 0,
        block_type: "paragraph",
        content_json: "[]",
        props_json: "{}",
      },
    ];
    api.saveObjectBlocks.mockResolvedValue(saved);

    await sync.handleOverwriteDisk();

    expect(api.saveObjectBlocks).toHaveBeenCalledWith({
      object_id: "obj-a",
      blocks,
      force_overwrite: true,
    });
    expect(ws.activeObjectDetail?.blocks).toEqual(saved);
    expect(ws.diskConflict).toBeNull();
    expect(ws.saveStatus).toBe("saved");
    expect(toastState.items.at(-1)?.message).toBe("Overwrote file on disk with your version");
  });

  it("handleOverwriteDisk no-ops without pending blocks and reports errors", async () => {
    await sync.handleOverwriteDisk();
    expect(api.saveObjectBlocks).not.toHaveBeenCalled();

    const blocks = [
      { block_type: "paragraph" as const, content_json: "[]", props_json: "{}" },
    ];
    ws.diskConflict = {
      objectId: "obj-a",
      kind: "conflict",
      message: "conflict",
      pendingBlocks: blocks,
    };
    api.saveObjectBlocks.mockRejectedValue(new Error("write failed"));

    await sync.handleOverwriteDisk();

    expect(ws.errorBanner).toBe("write failed");
    expect(ws.saveStatus).toBe("idle");
    expect(ws.diskConflict?.objectId).toBe("obj-a");
  });
});

describe("external vault changes", () => {
  it("ignores inactive spaces and db spaces", async () => {
    ws.snapshot = makeSnapshot();
    await sync.handleExternalVaultChange(SPACE_ID);
    expect(api.syncLinkedSpace).not.toHaveBeenCalled();

    ws.snapshot = makeFolderSnapshot();
    await sync.handleExternalVaultChange(SPACE_ID);
    expect(api.syncLinkedSpace).not.toHaveBeenCalled();
  });

  it("reloads a modified file when the editor is clean", async () => {
    await setupFolderWorkspace();
    api.syncLinkedSpace.mockResolvedValue(emptySyncResult({ updated: 1 }));
    api.checkObjectDiskStatus.mockResolvedValue({
      status: "modified",
      file_rel_path: "notes/alpha.md",
      disk_mtime_ms: 2,
      db_mtime_ms: 1,
    });
    const fresh = makeDetail({ ...FOLDER_OBJ_A, title: "Fresh Title" });
    api.reloadObjectFromDisk.mockResolvedValue(fresh);
    hooks.isBlockDirty.mockReturnValue(false);

    await sync.handleExternalVaultChange(FOLDER_SPACE_ID);

    expect(api.syncLinkedSpace).toHaveBeenCalledWith(FOLDER_SPACE_ID, FOLDER_OBJ_A.id);
    expect(api.checkObjectDiskStatus).toHaveBeenCalledWith(FOLDER_OBJ_A.id);
    expect(api.reloadObjectFromDisk).toHaveBeenCalledWith(FOLDER_OBJ_A.id);
    expect(ws.activeObjectDetail).toBe(fresh);
    expect(ws.titleDraft).toBe("Fresh Title");
    expect(ws.diskConflict).toBeNull();
    expect(ws.isSyncingSpace).toBe(false);
    expect(toastState.items.at(-1)?.message).toBe('Updated "Fresh Title" from disk');
  });

  it("marks a conflict when the file changed while the editor is dirty", async () => {
    await setupFolderWorkspace();
    const existingPending = [
      { block_type: "paragraph" as const, content_json: "[]", props_json: "{}" },
    ];
    ws.diskConflict = {
      objectId: FOLDER_OBJ_A.id,
      kind: "conflict",
      message: "old",
      pendingBlocks: existingPending,
    };
    api.checkObjectDiskStatus.mockResolvedValue({
      status: "modified",
      file_rel_path: "notes/alpha.md",
      disk_mtime_ms: 2,
      db_mtime_ms: 1,
    });
    hooks.isBlockDirty.mockReturnValue(true);

    await sync.handleExternalVaultChange(FOLDER_SPACE_ID);

    expect(api.reloadObjectFromDisk).not.toHaveBeenCalled();
    expect(ws.diskConflict).toEqual({
      objectId: FOLDER_OBJ_A.id,
      kind: "conflict",
      message: "This file changed on disk while you have unsaved edits.",
      pendingBlocks: existingPending,
    });
    expect(ws.isSyncingSpace).toBe(false);
  });

  it("handles a missing file by cleaning up when clean and flagging conflict when dirty", async () => {
    await setupFolderWorkspace();
    api.syncLinkedSpace.mockResolvedValue(
      emptySyncResult({ removed: 1, first_object_id: FOLDER_OBJ_B.id })
    );
    api.checkObjectDiskStatus.mockResolvedValueOnce({
      status: "missing",
      file_rel_path: "notes/alpha.md",
      disk_mtime_ms: null,
      db_mtime_ms: null,
    });
    const cleanSnap = makeFolderSnapshot({ objects: [FOLDER_OBJ_B] });
    api.loadWorkspaceSnapshot.mockResolvedValue(cleanSnap);
    hooks.isBlockDirty.mockReturnValue(false);

    await sync.handleExternalVaultChange(FOLDER_SPACE_ID);

    expect(api.syncLinkedSpace).toHaveBeenNthCalledWith(1, FOLDER_SPACE_ID, FOLDER_OBJ_A.id);
    expect(api.syncLinkedSpace).toHaveBeenNthCalledWith(2, FOLDER_SPACE_ID, null);
    expect(ws.snapshot).toBe(cleanSnap);
    expect(ws.selectedObjectId).toBe(FOLDER_OBJ_B.id);
    expect(ws.diskConflict).toBeNull();
    expect(toastState.items.at(-1)?.message).toBe("Open file was removed on disk");

    await setupFolderWorkspace();
    api.checkObjectDiskStatus.mockResolvedValueOnce({
      status: "missing",
      file_rel_path: "notes/alpha.md",
      disk_mtime_ms: null,
      db_mtime_ms: null,
    });
    hooks.isBlockDirty.mockReturnValue(true);
    api.syncLinkedSpace.mockClear();

    await sync.handleExternalVaultChange(FOLDER_SPACE_ID);

    expect(ws.diskConflict).toMatchObject({
      objectId: FOLDER_OBJ_A.id,
      kind: "modified",
      message: "This file was removed or moved on disk.",
    });
    expect(api.syncLinkedSpace).toHaveBeenCalledTimes(1);
  });

  it("refreshes collection data and reports synced delta when no object is open", async () => {
    const snap = makeFolderSnapshot();
    api.loadWorkspaceSnapshot.mockResolvedValue(snap);
    ws.snapshot = snap;
    ws.viewMode = { kind: "collection", typeId: null };
    ws.selectedObjectId = null;
    api.syncLinkedSpace.mockResolvedValue(
      emptySyncResult({ added: 2, updated: 1, removed: 0 })
    );
    api.listObjectsWithProperties.mockResolvedValue([
      { object: FOLDER_OBJ_A, property_values: [] },
    ]);
    api.listViews.mockResolvedValue([makeView({ space_id: FOLDER_SPACE_ID })]);

    await sync.handleExternalVaultChange(FOLDER_SPACE_ID);

    expect(api.syncLinkedSpace).toHaveBeenCalledWith(FOLDER_SPACE_ID, null);
    expect(api.listObjectsWithProperties).toHaveBeenCalledWith(FOLDER_SPACE_ID, null);
    expect(ws.collectionItems).toHaveLength(1);
    expect(toastState.items.at(-1)?.message).toBe("Synced (+2 · ~1 · -0)");
  });

  it("swallows background errors without setting the error banner", async () => {
    await setupFolderWorkspace();
    api.syncLinkedSpace.mockRejectedValue(new Error("transient"));

    await sync.handleExternalVaultChange(FOLDER_SPACE_ID);

    expect(ws.errorBanner).toBeNull();
    expect(ws.isSyncingSpace).toBe(false);
  });

  it("queues a watcher tick that arrives while a sync is already running", async () => {
    await setupFolderWorkspace();
    const firstSync = deferred<LinkedSyncResult>();
    api.syncLinkedSpace
      .mockReturnValueOnce(firstSync.promise)
      .mockResolvedValue(emptySyncResult());

    const first = sync.handleExternalVaultChange(FOLDER_SPACE_ID);
    await flushMicrotasks();
    expect(ws.isSyncingSpace).toBe(true);

    await sync.handleExternalVaultChange(FOLDER_SPACE_ID);
    expect(api.syncLinkedSpace).toHaveBeenCalledTimes(1);

    firstSync.resolve(emptySyncResult());
    await first;
    await vi.waitFor(() => expect(api.syncLinkedSpace).toHaveBeenCalledTimes(2));
    await flushMicrotasks();

    expect(ws.isSyncingSpace).toBe(false);
  });
});

describe("local API changes and data_version polling", () => {
  it("local API change refreshes snapshot and selected document when editor is clean", async () => {
    ws.snapshot = makeSnapshot();
    ws.selectedObjectId = "obj-a";
    ws.activeObjectDetail = makeDetailFor("obj-a");
    ws.viewMode = { kind: "object", objectId: "obj-a" };
    const updatedSnap = makeSnapshot({
      objects: [{ ...OBJ_A, title: "Snap Updated" }, OBJ_B, OBJ_BOARD],
    });
    api.loadWorkspaceSnapshot.mockResolvedValue(updatedSnap);
    const fresh = makeDetail({ ...OBJ_A, title: "Fresh" });
    api.getObjectDetail.mockResolvedValue(fresh);
    hooks.isBlockDirty.mockReturnValue(false);

    await sync.handleLocalApiDataChange(SPACE_ID, "obj-a");

    expect(ws.snapshot).toBe(updatedSnap);
    expect(api.getObjectDetail).toHaveBeenCalledWith("obj-a");
    expect(ws.activeObjectDetail).toBe(fresh);
    expect(ws.titleDraft).toBe("Fresh");
  });

  it("local API change keeps dirty document detail but still refreshes snapshot", async () => {
    ws.snapshot = makeSnapshot();
    ws.selectedObjectId = "obj-a";
    const original = makeDetailFor("obj-a");
    ws.activeObjectDetail = original;
    ws.viewMode = { kind: "object", objectId: "obj-a" };
    const updatedSnap = makeSnapshot();
    api.loadWorkspaceSnapshot.mockResolvedValue(updatedSnap);
    hooks.isBlockDirty.mockReturnValue(true);

    await sync.handleLocalApiDataChange(SPACE_ID, "obj-a");

    expect(ws.snapshot).toBe(updatedSnap);
    expect(api.getObjectDetail).not.toHaveBeenCalled();
    expect(ws.activeObjectDetail).toBe(original);
  });

  it("local API change reloads a clean board and skips a dirty board", async () => {
    ws.snapshot = makeSnapshot();
    ws.selectedObjectId = "obj-board";
    ws.activeObjectDetail = makeDetailFor("obj-board");
    ws.viewMode = { kind: "object", objectId: "obj-board" };
    api.loadWorkspaceSnapshot.mockResolvedValue(makeSnapshot());
    hooks.isBoardDirty.mockReturnValue(false);

    await sync.handleLocalApiDataChange(SPACE_ID, "obj-board");
    expect(hooks.reloadBoard).toHaveBeenCalledTimes(1);

    hooks.isBoardDirty.mockReturnValue(true);
    await sync.handleLocalApiDataChange(SPACE_ID, "obj-board");
    expect(hooks.reloadBoard).toHaveBeenCalledTimes(1);
  });

  it("local API change ignores other spaces and updates snapshot for other objects only", async () => {
    ws.snapshot = makeSnapshot();

    await sync.handleLocalApiDataChange("other-space", "obj-a");
    expect(api.loadWorkspaceSnapshot).not.toHaveBeenCalled();

    ws.viewMode = { kind: "object", objectId: "obj-b" };
    ws.selectedObjectId = "obj-b";
    ws.activeObjectDetail = makeDetailFor("obj-b");
    await sync.handleLocalApiDataChange(SPACE_ID, "obj-a");

    expect(api.loadWorkspaceSnapshot).toHaveBeenCalledTimes(1);
    expect(api.getObjectDetail).not.toHaveBeenCalled();
  });

  it("ignores a stale local API snapshot when the active space changes while loading", async () => {
    ws.snapshot = makeSnapshot();
    ws.selectedObjectId = "obj-a";
    ws.activeObjectDetail = makeDetailFor("obj-a");
    ws.viewMode = { kind: "object", objectId: "obj-a" };
    const pending = deferred<ReturnType<typeof makeSnapshot>>();
    api.loadWorkspaceSnapshot.mockReturnValue(pending.promise);

    const req = sync.handleLocalApiDataChange(SPACE_ID, "obj-a");
    const otherSnap = makeSnapshot({
      spaces: [makeSpace(), makeSpace({ id: OTHER_SPACE_ID, name: "Other" })],
      active_space_id: OTHER_SPACE_ID,
    });
    ws.snapshot = otherSnap;
    pending.resolve(makeSnapshot({ objects: [OBJ_B] }));
    await req;

    expect(ws.snapshot).toBe(otherSnap);
    expect(ws.activeObjectDetail?.object.id).toBe("obj-a");
    expect(api.getObjectDetail).not.toHaveBeenCalled();
  });

  it("polls data_version and refreshes snapshot + clean detail when version changes", async () => {
    vi.useFakeTimers();
    ws.snapshot = makeSnapshot();
    ws.selectedObjectId = "obj-a";
    ws.activeObjectDetail = makeDetailFor("obj-a");
    ws.viewMode = { kind: "object", objectId: "obj-a" };
    const updatedSnap = makeSnapshot({
      objects: [{ ...OBJ_A, title: "Polled Snap" }, OBJ_B, OBJ_BOARD],
    });
    api.getDbDataVersion
      .mockResolvedValueOnce(1)
      .mockResolvedValueOnce(1)
      .mockResolvedValueOnce(2);
    api.loadWorkspaceSnapshot.mockResolvedValue(updatedSnap);
    const fresh = makeDetail({ ...OBJ_A, title: "Polled Fresh" });
    api.getObjectDetail.mockResolvedValue(fresh);
    hooks.isBlockDirty.mockReturnValue(false);

    sync.start();
    await flushMicrotasks();
    expect(api.getDbDataVersion).toHaveBeenCalledTimes(1);

    await vi.advanceTimersByTimeAsync(4000);
    await flushMicrotasks();
    expect(api.loadWorkspaceSnapshot).not.toHaveBeenCalled();

    await vi.advanceTimersByTimeAsync(4000);
    await flushMicrotasks();

    expect(api.getDbDataVersion).toHaveBeenCalledTimes(3);
    expect(api.loadWorkspaceSnapshot).toHaveBeenCalledWith(SPACE_ID);
    expect(ws.snapshot).toBe(updatedSnap);
    expect(ws.activeObjectDetail).toBe(fresh);
    expect(ws.titleDraft).toBe("Polled Fresh");
  });

  it("polling refreshes a clean board but skips a dirty board", async () => {
    vi.useFakeTimers();
    ws.snapshot = makeSnapshot();
    ws.selectedObjectId = "obj-board";
    ws.activeObjectDetail = makeDetailFor("obj-board");
    ws.viewMode = { kind: "object", objectId: "obj-board" };
    api.getDbDataVersion.mockResolvedValueOnce(1).mockResolvedValueOnce(2).mockResolvedValueOnce(3);
    hooks.isBoardDirty.mockReturnValueOnce(false).mockReturnValueOnce(true);

    sync.start();
    await flushMicrotasks();

    await vi.advanceTimersByTimeAsync(4000);
    await flushMicrotasks();
    expect(hooks.reloadBoard).toHaveBeenCalledTimes(1);

    await vi.advanceTimersByTimeAsync(4000);
    await flushMicrotasks();
    expect(hooks.reloadBoard).toHaveBeenCalledTimes(1);
  });

  it("skips polling ticks while the document is hidden", async () => {
    vi.useFakeTimers();
    api.getDbDataVersion.mockResolvedValue(1);
    const doc = { hidden: true };
    vi.stubGlobal("document", doc);

    sync.start();
    await flushMicrotasks();
    expect(api.getDbDataVersion).toHaveBeenCalledTimes(1);

    await vi.advanceTimersByTimeAsync(4000);
    expect(api.getDbDataVersion).toHaveBeenCalledTimes(1);

    doc.hidden = false;
    await vi.advanceTimersByTimeAsync(4000);
    expect(api.getDbDataVersion).toHaveBeenCalledTimes(2);
  });
});
