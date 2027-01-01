import { afterEach, beforeEach, describe, expect, it, vi, type Mock } from "vitest";
import type {
  CreateObjectTypeInput,
  CreatePropertyDefInput,
  ObjectDetail,
  WorkspaceSnapshot,
} from "$lib/domain/types";
import {
  BOARD_TYPE,
  FOLDER_OBJ_A,
  FOLDER_OBJ_B,
  FOLDER_SPACE_ID,
  OBJ_A,
  OBJ_B,
  OBJ_BOARD,
  OTHER_SPACE_ID,
  PAGE_TYPE,
  SPACE_ID,
  TASK_TYPE,
  deferred,
  flushMicrotasks,
  makeDetail,
  makeDetailFor,
  makeFolderSnapshot,
  makeObject,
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
  openLinkedFolderSpace: vi.fn(),
  pickNativeFolder: vi.fn(),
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
  openLinkedFolderSpace: api.openLinkedFolderSpace,
  pickNativeFolder: api.pickNativeFolder,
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

import { WorkspaceStore } from "./workspace.svelte";
import { disposeToasts, toastState } from "./toasts.svelte";

type Hooks = {
  beforeNavigate: Mock<() => void | Promise<void>>;
  closeMenus: Mock<() => void>;
  focusTitleInput: Mock<() => void>;
};

let hooks: Hooks;
let store: WorkspaceStore;

function titleInputEvent(value: string): Event {
  return { currentTarget: { value } } as unknown as Event;
}

beforeEach(() => {
  vi.resetAllMocks();
  hooks = {
    beforeNavigate: vi.fn(),
    closeMenus: vi.fn(),
    focusTitleInput: vi.fn(),
  };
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
  toastState.items = [];
  store = new WorkspaceStore(hooks);
});

afterEach(() => {
  store.dispose();
  disposeToasts();
  toastState.items = [];
  vi.useRealTimers();
});

describe("navigation, tabs, and history", () => {
  it("refreshSnapshot selects the first object and updates tabs/history", async () => {
    await store.refreshSnapshot();

    expect(api.loadWorkspaceSnapshot).toHaveBeenCalledWith(undefined);
    expect(store.snapshot?.active_space_id).toBe(SPACE_ID);
    expect(store.selectedObjectId).toBe("obj-a");
    expect(store.activeObjectDetail?.object.id).toBe("obj-a");
    expect(store.titleDraft).toBe("Alpha");
    expect(store.viewMode).toEqual({ kind: "object", objectId: "obj-a" });
    expect(store.openTabs).toEqual([
      { id: "obj:obj-a", kind: "object", objectId: "obj-a" },
    ]);
    expect(store.activeTabId).toBe("obj:obj-a");
    expect(store.historyStack).toEqual([{ kind: "object", objectId: "obj-a" }]);
    expect(store.historyIndex).toBe(0);
    expect(hooks.beforeNavigate).toHaveBeenCalled();
    expect(hooks.closeMenus).toHaveBeenCalled();
  });

  it("refreshSnapshot selects an explicit preferred object", async () => {
    await store.refreshSnapshot("obj-b");

    expect(store.selectedObjectId).toBe("obj-b");
    expect(store.activeObjectDetail?.object.title).toBe("Beta");
  });

  it("refreshSnapshot with preferredObjectId null opens All Objects collection", async () => {
    const items = [{ object: OBJ_A, property_values: [] }];
    const views = [makeView()];
    api.listObjectsWithProperties.mockResolvedValue(items);
    api.listViews.mockResolvedValue(views);

    await store.refreshSnapshot(null);

    expect(api.listObjectsWithProperties).toHaveBeenCalledWith(SPACE_ID, null);
    expect(api.listViews).toHaveBeenCalledWith(SPACE_ID, null);
    expect(store.viewMode).toEqual({ kind: "collection", typeId: null });
    expect(store.activeTypeFilter).toBeNull();
    expect(store.collectionItems).toEqual(items);
    expect(store.collectionViews).toEqual(views);
    expect(store.openTabs).toEqual([
      { id: "col:all", kind: "collection", typeId: null },
    ]);
    expect(store.historyStack).toEqual([{ kind: "collection", typeId: null }]);
  });

  it("openCollection and handleSetTypeFilter switch type filters without extra history", async () => {
    await store.refreshSnapshot();
    await store.openCollection(TASK_TYPE.id);

    expect(api.listObjectsWithProperties).toHaveBeenLastCalledWith(SPACE_ID, TASK_TYPE.id);
    expect(store.openTabs.map((t) => t.id)).toEqual(["obj:obj-a", "col:type-task"]);
    expect(store.historyStack).toHaveLength(2);
    expect(store.historyIndex).toBe(1);
    expect(store.activeTypeFilter).toBe(TASK_TYPE.id);

    await store.handleSetTypeFilter(PAGE_TYPE.id);

    expect(store.viewMode).toEqual({ kind: "collection", typeId: PAGE_TYPE.id });
    expect(store.activeTypeFilter).toBe(PAGE_TYPE.id);
    expect(store.historyStack).toHaveLength(2);
    expect(store.historyIndex).toBe(1);
  });

  it("ignores a stale object detail response after another object is selected", async () => {
    store.snapshot = makeSnapshot();
    const detailA = deferred<ObjectDetail>();
    const detailB = deferred<ObjectDetail>();
    api.getObjectDetail.mockImplementation((id: string) =>
      id === "obj-a" ? detailA.promise : detailB.promise
    );

    const first = store.selectObject("obj-a");
    const second = store.selectObject("obj-b");
    detailB.resolve(makeDetailFor("obj-b"));
    await second;
    detailA.resolve(makeDetailFor("obj-a"));
    await first;

    expect(store.selectedObjectId).toBe("obj-b");
    expect(store.activeObjectDetail?.object.id).toBe("obj-b");
    expect(store.titleDraft).toBe("Beta");
  });

  it("selects and closes tabs with neighbour fallback", async () => {
    await store.refreshSnapshot();
    await store.selectObject("obj-b");
    expect(store.openTabs.map((t) => t.id)).toEqual(["obj:obj-a", "obj:obj-b"]);
    expect(store.activeTabId).toBe("obj:obj-b");

    await store.handleSelectTab("obj:obj-a");
    expect(store.selectedObjectId).toBe("obj-a");
    expect(store.activeTabId).toBe("obj:obj-a");

    await store.handleCloseTab("obj:obj-a");
    expect(store.openTabs.map((t) => t.id)).toEqual(["obj:obj-b"]);
    expect(store.activeTabId).toBe("obj:obj-b");
    expect(store.selectedObjectId).toBe("obj-b");

    await store.handleCloseTab("obj:obj-b");
    expect(store.openTabs).toHaveLength(1);
  });

  it("navigates back and forward through history without adding entries", async () => {
    await store.refreshSnapshot();
    await store.openCollection("type-page");
    await store.selectObject("obj-b");

    expect(
      store.historyStack.map((e) =>
        e.kind === "object" ? e.objectId : `col:${e.typeId}`
      )
    ).toEqual(["obj-a", "col:type-page", "obj-b"]);
    expect(store.canGoBack).toBe(true);
    expect(store.canGoForward).toBe(false);

    await store.navigateHistory(-1);
    expect(store.viewMode).toEqual({ kind: "collection", typeId: "type-page" });
    expect(store.activeTypeFilter).toBe("type-page");
    expect(store.historyIndex).toBe(1);
    expect(store.canGoForward).toBe(true);

    await store.navigateHistory(1);
    expect(store.selectedObjectId).toBe("obj-b");
    expect(store.historyIndex).toBe(2);
    expect(store.historyStack).toHaveLength(3);

    await store.navigateHistory(1);
    expect(store.historyIndex).toBe(2);
  });

  it("handleSwitchSpace flushes edits, resets navigation, and loads the target space", async () => {
    const space2 = makeSpace({ id: OTHER_SPACE_ID, name: "Second" });
    const snap1 = makeSnapshot({
      spaces: [makeSpace(), space2],
      active_space_id: SPACE_ID,
    });
    const snap2 = makeSnapshot({
      spaces: [makeSpace(), space2],
      active_space_id: OTHER_SPACE_ID,
      objects: [OBJ_B],
    });
    api.loadWorkspaceSnapshot.mockResolvedValueOnce(snap1).mockResolvedValueOnce(snap2);
    await store.refreshSnapshot();
    await store.selectObject("obj-b");

    await store.handleSwitchSpace(OTHER_SPACE_ID);

    expect(api.loadWorkspaceSnapshot).toHaveBeenLastCalledWith(OTHER_SPACE_ID);
    expect(store.snapshot?.active_space_id).toBe(OTHER_SPACE_ID);
    expect(store.selectedObjectId).toBeNull();
    expect(store.activeObjectDetail).toBeNull();
    expect(store.viewMode).toEqual({ kind: "collection", typeId: null });
    expect(store.openTabs).toEqual([{ id: "col:all", kind: "collection", typeId: null }]);
    expect(store.historyStack).toEqual([{ kind: "collection", typeId: null }]);
    expect(store.historyIndex).toBe(0);
  });

  it("handleSwitchSpace is a no-op for the active space", async () => {
    store.snapshot = makeSnapshot();
    hooks.beforeNavigate.mockClear();

    await store.handleSwitchSpace(SPACE_ID);

    expect(hooks.beforeNavigate).not.toHaveBeenCalled();
    expect(api.loadWorkspaceSnapshot).not.toHaveBeenCalled();
  });

  it("checks disk status on linked-space selection and reports modified/missing", async () => {
    store.snapshot = makeFolderSnapshot();
    api.getObjectDetail.mockResolvedValue(makeDetail(FOLDER_OBJ_A));
    api.checkObjectDiskStatus.mockResolvedValueOnce({
      status: "modified",
      file_rel_path: "notes/alpha.md",
      disk_mtime_ms: 2,
      db_mtime_ms: 1,
    });

    await store.selectObject("folder-a");
    await flushMicrotasks();

    expect(api.checkObjectDiskStatus).toHaveBeenCalledWith("folder-a");
    expect(store.diskConflict).toMatchObject({
      objectId: "folder-a",
      kind: "modified",
      message: "This file changed on disk outside karsabase.",
    });

    api.getObjectDetail.mockResolvedValue(makeDetail(FOLDER_OBJ_B));
    api.checkObjectDiskStatus.mockResolvedValueOnce({
      status: "missing",
      file_rel_path: "notes/beta.md",
      disk_mtime_ms: null,
      db_mtime_ms: null,
    });

    await store.selectObject("folder-b");
    await flushMicrotasks();

    expect(store.diskConflict).toMatchObject({
      objectId: "folder-b",
      kind: "modified",
      message: "This file is missing on disk. Click Refresh in the sidebar to sync.",
    });
  });
});

describe("title editing and save status", () => {
  it("debounces title edits, persists them, and updates snapshot/detail/collection/status", async () => {
    vi.useFakeTimers();
    store.snapshot = makeSnapshot();
    store.selectedObjectId = "obj-a";
    store.activeObjectDetail = makeDetailFor("obj-a");
    store.collectionItems = [{ object: OBJ_A, property_values: [] }];
    api.updateObject.mockResolvedValue({ ...OBJ_A, title: "Renamed" });

    store.handleTitleInput(titleInputEvent("Renamed"));
    expect(store.titleDraft).toBe("Renamed");
    expect(store.snapshot.objects[0].title).toBe("Renamed");
    expect(api.updateObject).not.toHaveBeenCalled();

    await vi.advanceTimersByTimeAsync(299);
    expect(api.updateObject).not.toHaveBeenCalled();

    await vi.advanceTimersByTimeAsync(1);
    await flushMicrotasks();
    expect(api.updateObject).toHaveBeenCalledWith({ id: "obj-a", title: "Renamed" });
    expect(store.activeObjectDetail?.object.title).toBe("Renamed");
    expect(store.collectionItems[0].object.title).toBe("Renamed");
    expect(store.saveStatus).toBe("saved");

    await vi.advanceTimersByTimeAsync(1600);
    expect(store.saveStatus).toBe("idle");
  });

  it("handleTitleBlur cancels the pending debounce and saves immediately", async () => {
    vi.useFakeTimers();
    store.snapshot = makeSnapshot();
    store.selectedObjectId = "obj-a";
    store.activeObjectDetail = makeDetailFor("obj-a");
    api.updateObject.mockResolvedValue({ ...OBJ_A, title: "Blurred" });

    store.handleTitleInput(titleInputEvent("Blurred"));
    store.handleTitleBlur();
    await flushMicrotasks();

    expect(api.updateObject).toHaveBeenCalledTimes(1);
    expect(api.updateObject).toHaveBeenCalledWith({ id: "obj-a", title: "Blurred" });

    await vi.advanceTimersByTimeAsync(300);
    expect(api.updateObject).toHaveBeenCalledTimes(1);
  });

  it("flushPendingTitle flushes a pending title timer once", async () => {
    vi.useFakeTimers();
    store.snapshot = makeSnapshot();
    store.selectedObjectId = "obj-a";
    store.activeObjectDetail = makeDetailFor("obj-a");
    api.updateObject.mockResolvedValue({ ...OBJ_A, title: "Flushed" });

    store.handleTitleInput(titleInputEvent("Flushed"));
    await store.flushPendingTitle();
    expect(api.updateObject).toHaveBeenCalledTimes(1);

    await vi.advanceTimersByTimeAsync(300);
    await store.flushPendingTitle();
    expect(api.updateObject).toHaveBeenCalledTimes(1);
  });

  it("coalesces concurrent saves and resets saved status after 1600ms", () => {
    vi.useFakeTimers();
    store.beginSaving();
    store.beginSaving();
    expect(store.saveStatus).toBe("saving");

    store.finishSaving(true);
    expect(store.saveStatus).toBe("saving");
    store.finishSaving(true);
    expect(store.saveStatus).toBe("saved");

    vi.advanceTimersByTime(1599);
    expect(store.saveStatus).toBe("saved");
    vi.advanceTimersByTime(1);
    expect(store.saveStatus).toBe("idle");

    store.beginSaving();
    store.finishSaving(false);
    expect(store.saveStatus).toBe("idle");
  });

  it("handleTitleKeydown blurs the input on Enter only", () => {
    const preventDefault = vi.fn();
    const blur = vi.fn();
    store.handleTitleKeydown({
      key: "Enter",
      preventDefault,
      currentTarget: { blur },
    } as unknown as KeyboardEvent);
    expect(preventDefault).toHaveBeenCalled();
    expect(blur).toHaveBeenCalled();

    const otherPrevent = vi.fn();
    const otherBlur = vi.fn();
    store.handleTitleKeydown({
      key: "a",
      preventDefault: otherPrevent,
      currentTarget: { blur: otherBlur },
    } as unknown as KeyboardEvent);
    expect(otherPrevent).not.toHaveBeenCalled();
    expect(otherBlur).not.toHaveBeenCalled();
  });
});

describe("object CRUD and archive flows", () => {
  it("creates an object with initial property and folder ancestors, updates tabs/history, and focuses title", async () => {
    store.snapshot = makeSnapshot({ folders: ["Docs"] });
    store.activeTypeFilter = TASK_TYPE.id;
    const createdObject = makeObject({
      id: "obj-new",
      title: "",
      folder_path: "Projects/Alpha",
    });
    const createdDetail = makeDetail(createdObject);
    api.createObject.mockResolvedValue(createdDetail);
    const pv = {
      object_id: "obj-new",
      property_id: "prop-status",
      value_json: '"Done"',
    };
    api.setPropertyValue.mockResolvedValue(pv);

    await store.handleCreateObject(
      PAGE_TYPE.id,
      { propertyId: "prop-status", valueJson: '"Done"' },
      "Projects/Alpha"
    );

    expect(api.createObject).toHaveBeenCalledWith({
      space_id: SPACE_ID,
      type_id: PAGE_TYPE.id,
      title: "",
      folder_path: "Projects/Alpha",
    });
    expect(api.setPropertyValue).toHaveBeenCalledWith({
      object_id: "obj-new",
      property_id: "prop-status",
      value_json: '"Done"',
    });
    expect(createdDetail.property_values).toEqual([pv]);
    expect(store.snapshot?.objects[0].id).toBe("obj-new");
    expect(store.snapshot?.folders).toEqual(["Docs", "Projects", "Projects/Alpha"]);
    expect(store.activeTypeFilter).toBe(PAGE_TYPE.id);
    expect(store.selectedObjectId).toBe("obj-new");
    expect(store.activeObjectDetail).toBe(createdDetail);
    expect(store.viewMode).toEqual({ kind: "object", objectId: "obj-new" });
    expect(store.openTabs.at(-1)?.id).toBe("obj:obj-new");
    expect(store.activeTabId).toBe("obj:obj-new");
    expect(store.historyStack.at(-1)).toEqual({ kind: "object", objectId: "obj-new" });
    expect(hooks.beforeNavigate).toHaveBeenCalled();
    expect(hooks.closeMenus).toHaveBeenCalled();
    expect(hooks.focusTitleInput).toHaveBeenCalled();
  });

  it("imports markdown into the active type and opens the imported object", async () => {
    store.snapshot = makeSnapshot();
    const importedObject = makeObject({ id: "obj-import", title: "My Note" });
    const importedDetail = makeDetail(importedObject);
    api.importMarkdownObject.mockResolvedValue(importedDetail);
    const file = {
      name: "My Note.md",
      text: vi.fn().mockResolvedValue("# Hello"),
    } as unknown as File;

    await store.handleImportMarkdown(file);

    expect(api.importMarkdownObject).toHaveBeenCalledWith({
      space_id: SPACE_ID,
      type_id: PAGE_TYPE.id,
      title: "My Note",
      markdown: "# Hello",
    });
    expect(store.snapshot?.objects[0].id).toBe("obj-import");
    expect(store.selectedObjectId).toBe("obj-import");
    expect(store.activeObjectDetail).toBe(importedDetail);
    expect(store.titleDraft).toBe("My Note");
    expect(store.viewMode).toEqual({ kind: "object", objectId: "obj-import" });
    expect(store.historyStack.at(-1)).toEqual({ kind: "object", objectId: "obj-import" });
    expect(toastState.items.at(-1)?.message).toBe('Imported "My Note"');
  });

  it("archives the selected object, selects a fallback, and supports undo from the toast", async () => {
    await store.refreshSnapshot("obj-a");
    api.archiveObject.mockResolvedValue({ ...OBJ_A, is_archived: true });

    await store.handleArchiveObjectById("obj-a");

    expect(api.archiveObject).toHaveBeenCalledWith("obj-a", true);
    expect(store.snapshot?.objects.some((o) => o.id === "obj-a")).toBe(false);
    expect(store.openTabs.some((t) => t.id === "obj:obj-a")).toBe(false);
    expect(store.selectedObjectId).toBe("obj-b");
    expect(store.activeObjectDetail?.object.id).toBe("obj-b");
    const toast = toastState.items.at(-1);
    expect(toast?.message).toBe('Archived "Alpha"');
    expect(toast?.actionLabel).toBe("Undo");

    api.archiveObject.mockResolvedValue({ ...OBJ_A, is_archived: false });
    await toast?.onAction?.();

    expect(api.archiveObject).toHaveBeenLastCalledWith("obj-a", false);
    expect(store.snapshot?.objects[0].id).toBe("obj-a");
    expect(store.selectedObjectId).toBe("obj-a");
    expect(store.activeObjectDetail?.object.id).toBe("obj-a");
    expect(toastState.items.at(-1)?.message).toBe('Restored "Alpha"');
  });

  it("deletes an object and falls back to the collection when none remain", async () => {
    store.snapshot = makeSnapshot({ objects: [OBJ_A] });
    store.selectedObjectId = "obj-a";
    store.activeObjectDetail = makeDetailFor("obj-a");
    store.viewMode = { kind: "object", objectId: "obj-a" };
    store.historyStack = [{ kind: "object", objectId: "obj-a" }];
    store.historyIndex = 0;
    store.ensureTab({ kind: "object", objectId: "obj-a" });
    store.activeTypeFilter = PAGE_TYPE.id;
    api.deleteObject.mockResolvedValue(undefined);

    await store.handleDeleteObjectById("obj-a");

    expect(api.deleteObject).toHaveBeenCalledWith("obj-a");
    expect(store.snapshot?.objects).toEqual([]);
    expect(store.viewMode).toEqual({ kind: "collection", typeId: PAGE_TYPE.id });
    expect(store.activeTypeFilter).toBe(PAGE_TYPE.id);
    expect(store.openTabs.map((t) => t.id)).toContain("col:type-page");
    expect(toastState.items.at(-1)?.message).toBe('Deleted "Alpha"');
    expect(toastState.items.at(-1)?.tone).toBe("danger");
  });

  it("loads archived items, restores them, and deletes archived objects", async () => {
    const archived = { ...OBJ_A, is_archived: true };
    store.snapshot = makeSnapshot({ objects: [OBJ_B] });
    api.listArchivedObjects.mockResolvedValue([archived]);

    expect(await store.loadArchivedItems()).toBe(true);
    expect(store.archivedItems).toEqual([archived]);
    expect(api.listArchivedObjects).toHaveBeenCalledWith(SPACE_ID);

    store.viewMode = { kind: "collection", typeId: null };
    api.archiveObject.mockResolvedValue({ ...OBJ_A, is_archived: false });
    await store.handleRestoreArchived("obj-a");

    expect(store.archivedItems).toEqual([]);
    expect(store.snapshot?.objects[0].id).toBe("obj-a");
    expect(api.listObjectsWithProperties).toHaveBeenCalledWith(SPACE_ID, null);
    expect(toastState.items.at(-1)?.message).toBe('Restored "Alpha"');

    store.archivedItems = [archived];
    api.deleteObject.mockResolvedValue(undefined);
    await store.handleDeleteArchived("obj-a");

    expect(api.deleteObject).toHaveBeenCalledWith("obj-a");
    expect(store.archivedItems).toEqual([]);
    expect(toastState.items.at(-1)?.message).toBe('Deleted "Alpha"');
  });

  it("loadArchivedItems reports errors and returns false", async () => {
    store.snapshot = makeSnapshot();
    api.listArchivedObjects.mockRejectedValue(new Error("db down"));

    expect(await store.loadArchivedItems()).toBe(false);
    expect(store.errorBanner).toBe("db down");
  });

  it("changes object type and updates snapshot + active detail", async () => {
    store.snapshot = makeSnapshot();
    store.selectedObjectId = "obj-a";
    store.activeObjectDetail = makeDetailFor("obj-a");
    const updated = { ...OBJ_A, type_id: TASK_TYPE.id };
    api.updateObject.mockResolvedValue(updated);

    await store.handleChangeObjectType(TASK_TYPE.id);

    expect(api.updateObject).toHaveBeenCalledWith({
      id: "obj-a",
      type_id: TASK_TYPE.id,
    });
    expect(store.snapshot?.objects[0].type_id).toBe(TASK_TYPE.id);
    expect(store.activeObjectDetail?.object.type_id).toBe(TASK_TYPE.id);
  });

  it("creates types/property defs and saves/deletes views", async () => {
    store.snapshot = makeSnapshot();
    const newType = {
      ...TASK_TYPE,
      id: "type-custom",
      key: "custom",
      name: "Custom",
    };
    const typeInput: CreateObjectTypeInput = {
      space_id: SPACE_ID,
      key: "custom",
      name: "Custom",
    };
    api.createObjectType.mockResolvedValue(newType);

    expect(await store.handleCreateType(typeInput)).toEqual(newType);
    expect(store.snapshot?.object_types).toContainEqual(newType);

    const propDef = {
      id: "prop-new",
      space_id: SPACE_ID,
      key: "owner",
      name: "Owner",
      data_type: "text",
      options_json: "[]",
    };
    const propInput: CreatePropertyDefInput = {
      space_id: SPACE_ID,
      key: "owner",
      name: "Owner",
      data_type: "text",
    };
    api.createPropertyDef.mockResolvedValue(propDef);
    api.loadWorkspaceSnapshot.mockResolvedValue(
      makeSnapshot({ property_defs: [propDef] })
    );

    expect(await store.handleCreatePropertyDef(propInput)).toEqual(propDef);
    expect(store.snapshot?.property_defs).toEqual([propDef]);

    const view = makeView({ id: "view-new", name: "New" });
    api.createView.mockResolvedValue(view);
    expect(
      await store.handleSaveView({ space_id: SPACE_ID, name: "New", view_type: "table" })
    ).toEqual(view);
    expect(store.collectionViews).toContainEqual(view);

    api.deleteView.mockResolvedValue(undefined);
    await store.handleDeleteView("view-new");
    expect(store.collectionViews).toEqual([]);
  });
});

describe("state mutation and refresh helpers", () => {
  it("applySnapshotIfActiveSpace ignores stale snapshots and refreshSnapshotFromDb returns null without overwriting", async () => {
    const snapA = makeSnapshot();
    const otherSpace = makeSpace({ id: OTHER_SPACE_ID, name: "Other" });
    const snapB = makeSnapshot({
      spaces: [makeSpace(), otherSpace],
      active_space_id: OTHER_SPACE_ID,
    });
    store.applySnapshot(snapA);

    expect(store.applySnapshotIfActiveSpace(OTHER_SPACE_ID, snapB)).toBe(false);
    expect(store.snapshot).toBe(snapA);
    expect(store.applySnapshotIfActiveSpace(SPACE_ID, snapB)).toBe(true);
    expect(store.snapshot).toBe(snapB);

    const pending = deferred<WorkspaceSnapshot>();
    store.applySnapshot(snapA);
    api.loadWorkspaceSnapshot.mockReturnValue(pending.promise);
    const load = store.refreshSnapshotFromDb(SPACE_ID);
    store.applySnapshot(snapB);
    pending.resolve(makeSnapshot({ objects: [] }));

    expect(await load).toBeNull();
    expect(store.snapshot).toBe(snapB);

    const applied = makeSnapshot({ objects: [OBJ_B] });
    const pending2 = deferred<WorkspaceSnapshot>();
    api.loadWorkspaceSnapshot.mockReturnValue(pending2.promise);
    store.applySnapshot(snapA);
    const load2 = store.refreshSnapshotFromDb(SPACE_ID);
    pending2.resolve(applied);
    expect(await load2).toBe(applied);
    expect(store.snapshot).toBe(applied);
  });

  it("replaceActiveDetail syncs titleDraft by default and preserves it when asked", () => {
    const fresh = makeDetail({ ...OBJ_A, title: "Fresh" });
    store.titleDraft = "Draft";

    store.replaceActiveDetail(fresh);
    expect(store.activeObjectDetail).toBe(fresh);
    expect(store.titleDraft).toBe("Fresh");

    store.titleDraft = "Draft Again";
    const blocksOnly = makeDetail(fresh.object, {
      blocks: [
        {
          id: "b1",
          object_id: "obj-a",
          parent_block_id: null,
          position: 0,
          block_type: "paragraph",
          content_json: "[]",
          props_json: "{}",
        },
      ],
    });
    store.replaceActiveDetail(blocksOnly, false);
    expect(store.activeObjectDetail).toBe(blocksOnly);
    expect(store.titleDraft).toBe("Draft Again");
  });

  it("exposes mutation helpers for error, disk conflict, and syncing flags", () => {
    store.setError("boom");
    expect(store.errorBanner).toBe("boom");
    store.setError(null);
    expect(store.errorBanner).toBeNull();

    store.setDiskConflict({ objectId: "obj-a", kind: "modified", message: "m" });
    store.clearDiskConflictFor("obj-b");
    expect(store.diskConflict?.objectId).toBe("obj-a");
    store.clearDiskConflictFor("obj-a");
    expect(store.diskConflict).toBeNull();

    store.setSyncingSpace(true);
    expect(store.isSyncingSpace).toBe(true);
    store.setSyncingSpace(false);
    expect(store.isSyncingSpace).toBe(false);
  });

  it("refreshSelectedObjectDetail handles dirty guards for docs/boards and ignores stale detail", async () => {
    store.snapshot = makeSnapshot();
    store.selectedObjectId = "obj-a";
    store.activeObjectDetail = makeDetailFor("obj-a");
    store.viewMode = { kind: "object", objectId: "obj-a" };
    const reloadBoard = vi.fn().mockResolvedValue(undefined);
    const opts = {
      isBlockDirty: vi.fn().mockReturnValue(false),
      isBoardDirty: vi.fn().mockReturnValue(false),
      reloadBoard,
    };

    expect(await store.refreshSelectedObjectDetail("obj-b", opts)).toBe("none");

    const fresh = makeDetail({ ...OBJ_A, title: "Reloaded" });
    api.getObjectDetail.mockResolvedValue(fresh);
    expect(await store.refreshSelectedObjectDetail("obj-a", opts)).toBe("reloaded");
    expect(store.activeObjectDetail).toBe(fresh);
    expect(store.titleDraft).toBe("Reloaded");

    opts.isBlockDirty.mockReturnValue(true);
    expect(await store.refreshSelectedObjectDetail("obj-a", opts)).toBe("skipped");
    expect(api.getObjectDetail).toHaveBeenCalledTimes(1);

    store.titleDraft = "Keep";
    const pending = deferred<ObjectDetail>();
    api.getObjectDetail.mockReturnValue(pending.promise);
    opts.isBlockDirty.mockReturnValue(false);
    const req = store.refreshSelectedObjectDetail("obj-a", opts);
    store.selectedObjectId = "obj-b";
    pending.resolve(makeDetail({ ...OBJ_A, title: "Stale" }));
    expect(await req).toBe("none");
    expect(store.activeObjectDetail).toBe(fresh);
    expect(store.titleDraft).toBe("Keep");

    store.selectedObjectId = "obj-board";
    store.activeObjectDetail = makeDetailFor("obj-board");
    store.viewMode = { kind: "object", objectId: "obj-board" };
    opts.isBoardDirty.mockReturnValue(true);
    expect(await store.refreshSelectedObjectDetail("obj-board", opts)).toBe("skipped");
    expect(reloadBoard).not.toHaveBeenCalled();
    opts.isBoardDirty.mockReturnValue(false);
    expect(await store.refreshSelectedObjectDetail("obj-board", opts)).toBe("reloaded");
    expect(reloadBoard).toHaveBeenCalledTimes(1);

    store.viewMode = { kind: "collection", typeId: null };
    expect(await store.refreshSelectedObjectDetail("obj-board", opts)).toBe("none");
  });
});

describe("properties, blocks, folders, and spaces", () => {
  it("saves property values into active detail and collection items with save status", async () => {
    store.snapshot = makeSnapshot();
    store.selectedObjectId = "obj-a";
    store.activeObjectDetail = makeDetailFor("obj-a", {
      property_values: [
        { object_id: "obj-a", property_id: "prop-1", value_json: '"old"' },
      ],
    });
    store.collectionItems = [
      {
        object: OBJ_A,
        property_values: [
          { object_id: "obj-a", property_id: "prop-1", value_json: '"old"' },
        ],
      },
    ];
    const saved = {
      object_id: "obj-a",
      property_id: "prop-1",
      value_json: '"new"',
    };
    const saved2 = {
      object_id: "obj-a",
      property_id: "prop-2",
      value_json: '"added"',
    };
    api.setPropertyValue.mockResolvedValueOnce(saved).mockResolvedValueOnce(saved2);

    await store.handleSavePropertyForObject("obj-a", "prop-1", '"new"');

    expect(api.setPropertyValue).toHaveBeenCalledWith({
      object_id: "obj-a",
      property_id: "prop-1",
      value_json: '"new"',
    });
    expect(store.activeObjectDetail?.property_values).toEqual([saved]);
    expect(store.collectionItems[0].property_values).toEqual([saved]);
    expect(store.saveStatus).toBe("saved");

    await store.handleSaveProperty("prop-2", '"added"');

    expect(api.setPropertyValue).toHaveBeenLastCalledWith({
      object_id: "obj-a",
      property_id: "prop-2",
      value_json: '"added"',
    });
    expect(store.activeObjectDetail?.property_values.map((p) => p.property_id)).toEqual([
      "prop-1",
      "prop-2",
    ]);
  });

  it("saves blocks into active detail and clears matching disk conflict", async () => {
    store.snapshot = makeSnapshot();
    store.selectedObjectId = "obj-a";
    store.activeObjectDetail = makeDetailFor("obj-a", { blocks: [] });
    store.diskConflict = { objectId: "obj-a", kind: "conflict", message: "old" };
    const blocks = [
      {
        block_type: "paragraph" as const,
        content_json: JSON.stringify([{ text: "new" }]),
        props_json: "{}",
      },
    ];
    const saved = [
      {
        id: "block-new",
        object_id: "obj-a",
        parent_block_id: null,
        position: 0,
        block_type: "paragraph",
        content_json: blocks[0].content_json,
        props_json: "{}",
      },
    ];
    api.saveObjectBlocks.mockResolvedValue(saved);

    await store.handleSaveBlocks(blocks);

    expect(api.saveObjectBlocks).toHaveBeenCalledWith({
      object_id: "obj-a",
      blocks,
    });
    expect(store.activeObjectDetail?.blocks).toEqual(saved);
    expect(store.diskConflict).toBeNull();
    expect(store.saveStatus).toBe("saved");
  });

  it("captures disk conflicts from block saves and reports other errors", async () => {
    store.snapshot = makeSnapshot();
    store.selectedObjectId = "obj-a";
    store.activeObjectDetail = makeDetailFor("obj-a");
    const blocks = [
      {
        block_type: "paragraph" as const,
        content_json: JSON.stringify([{ text: "conflict" }]),
        props_json: "{}",
      },
    ];
    api.saveObjectBlocks.mockRejectedValue(new Error("CONFLICT: hash mismatch"));

    await store.handleSaveBlocks(blocks);

    expect(store.diskConflict).toMatchObject({
      objectId: "obj-a",
      kind: "conflict",
      pendingBlocks: blocks,
    });
    expect(store.diskConflict?.message).toContain("File changed on disk");
    expect(store.errorBanner).toBeNull();
    expect(store.saveStatus).toBe("idle");

    api.saveObjectBlocks.mockRejectedValue(new Error("disk full"));
    await store.handleSaveBlocks(blocks);
    expect(store.errorBanner).toBe("disk full");
  });

  it("creates, renames, deletes folders and moves objects with snapshot/detail updates", async () => {
    store.snapshot = makeSnapshot({ folders: [] });
    store.selectedObjectId = "obj-a";
    store.activeObjectDetail = makeDetailFor("obj-a");
    api.createFolder.mockResolvedValue("Projects");
    api.loadWorkspaceSnapshot.mockResolvedValueOnce(
      makeSnapshot({ folders: ["Projects"] })
    );

    expect(await store.handleCreateFolder("Projects")).toBe(true);
    expect(api.createFolder).toHaveBeenCalledWith({
      space_id: SPACE_ID,
      path: "Projects",
    });
    expect(store.snapshot?.folders).toEqual(["Projects"]);
    expect(toastState.items.at(-1)?.message).toBe('Created folder "Projects"');

    api.renameFolder.mockResolvedValue("Docs");
    const renamedObj = { ...OBJ_A, folder_path: "Docs" };
    api.loadWorkspaceSnapshot.mockResolvedValueOnce(
      makeSnapshot({
        folders: ["Docs"],
        objects: [renamedObj, OBJ_B, OBJ_BOARD],
      })
    );
    expect(await store.handleRenameFolder("Projects", "Docs")).toBe(true);
    expect(api.renameFolder).toHaveBeenCalledWith({
      space_id: SPACE_ID,
      old_path: "Projects",
      new_path: "Docs",
    });
    expect(store.snapshot?.folders).toEqual(["Docs"]);
    expect(store.activeObjectDetail?.object.folder_path).toBe("Docs");

    api.deleteFolder.mockResolvedValue(undefined);
    api.loadWorkspaceSnapshot.mockResolvedValueOnce(makeSnapshot({ folders: [] }));
    await store.handleDeleteFolder("Docs");
    expect(store.snapshot?.folders).toEqual([]);
    expect(toastState.items.at(-1)?.message).toBe('Removed folder "Docs" (files kept)');

    const moved = { ...OBJ_B, folder_path: "Area/Sub" };
    api.updateObject.mockResolvedValue(moved);
    store.selectedObjectId = "obj-b";
    store.activeObjectDetail = makeDetailFor("obj-b");
    await store.handleMoveObjectToFolder("obj-b", "Area\\Sub");
    expect(api.updateObject).toHaveBeenCalledWith({
      id: "obj-b",
      folder_path: "Area/Sub",
    });
    expect(store.activeObjectDetail?.object.folder_path).toBe("Area/Sub");
    expect(store.snapshot?.folders).toEqual(["Area", "Area/Sub"]);
    expect(toastState.items.at(-1)?.message).toBe('Moved to "Area/Sub"');

    api.updateObject.mockClear();
    await store.handleMoveObjectToFolder("obj-b", "Area/Sub");
    expect(api.updateObject).not.toHaveBeenCalled();
  });

  it("creates a space and switches to it, returning null on errors", async () => {
    const created = makeSpace({ id: OTHER_SPACE_ID, name: "Work" });
    api.createSpace.mockResolvedValue(created);
    api.loadWorkspaceSnapshot.mockResolvedValue(
      makeSnapshot({
        spaces: [makeSpace(), created],
        active_space_id: OTHER_SPACE_ID,
        objects: [],
      })
    );

    const result = await store.handleCreateSpace({ name: "Work" });

    expect(result).toEqual(created);
    expect(api.createSpace).toHaveBeenCalledWith({ name: "Work" });
    expect(store.snapshot?.active_space_id).toBe(OTHER_SPACE_ID);
    expect(store.viewMode).toEqual({ kind: "collection", typeId: null });

    api.createSpace.mockRejectedValue(new Error("limit"));
    expect(await store.handleCreateSpace({ name: "Oops" })).toBeNull();
    expect(store.errorBanner).toBe("limit");
  });
});
