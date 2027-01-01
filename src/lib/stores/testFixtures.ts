import type {
  ObjectDetail,
  ObjectSummary,
  ObjectType,
  Space,
  ViewDef,
  WorkspaceSnapshot,
} from "$lib/domain/types";

export const SPACE_ID = "space-1";
export const OTHER_SPACE_ID = "space-2";
export const FOLDER_SPACE_ID = "space-folder";

export function makeSpace(overrides: Partial<Space> = {}): Space {
  return {
    id: SPACE_ID,
    name: "Personal",
    icon: "📁",
    source_kind: "db",
    root_path: null,
    repo_root: null,
    created_at: 1,
    updated_at: 1,
    ...overrides,
  };
}

export const PAGE_TYPE: ObjectType = {
  id: "type-page",
  space_id: SPACE_ID,
  key: "page",
  name: "Page",
  icon: "file-text",
  default_properties_json: "[]",
  layout: "document",
};

export const BOARD_TYPE: ObjectType = {
  id: "type-board",
  space_id: SPACE_ID,
  key: "board",
  name: "Board",
  icon: "layout-dashboard",
  default_properties_json: "[]",
  layout: "board",
};

export const TASK_TYPE: ObjectType = {
  id: "type-task",
  space_id: SPACE_ID,
  key: "task",
  name: "Task",
  icon: "check-square",
  default_properties_json: "[]",
  layout: "task",
};

export function makeObject(overrides: Partial<ObjectSummary> = {}): ObjectSummary {
  return {
    id: "obj-a",
    space_id: SPACE_ID,
    type_id: PAGE_TYPE.id,
    title: "Alpha",
    icon: "📄",
    folder_path: "",
    file_rel_path: null,
    is_archived: false,
    created_at: 1,
    updated_at: 1,
    ...overrides,
  };
}

export const OBJ_A = makeObject({ id: "obj-a", title: "Alpha" });
export const OBJ_B = makeObject({ id: "obj-b", title: "Beta" });
export const OBJ_BOARD = makeObject({
  id: "obj-board",
  title: "Board",
  type_id: BOARD_TYPE.id,
});
export const FOLDER_OBJ_A = makeObject({
  id: "folder-a",
  space_id: FOLDER_SPACE_ID,
  title: "Folder Alpha",
  file_rel_path: "notes/alpha.md",
});
export const FOLDER_OBJ_B = makeObject({
  id: "folder-b",
  space_id: FOLDER_SPACE_ID,
  title: "Folder Beta",
  file_rel_path: "notes/beta.md",
});

export function makeDetail(
  object: ObjectSummary,
  overrides: Partial<ObjectDetail> = {}
): ObjectDetail {
  return {
    object,
    property_values: [],
    blocks: [],
    file_mtime_ms: null,
    file_hash: null,
    has_frontmatter: false,
    ...overrides,
  };
}

export function makeDetailFor(
  id: string,
  overrides: Partial<ObjectDetail> = {}
): ObjectDetail {
  const object =
    id === OBJ_B.id
      ? OBJ_B
      : id === OBJ_BOARD.id
        ? OBJ_BOARD
        : id === FOLDER_OBJ_A.id
          ? FOLDER_OBJ_A
          : id === FOLDER_OBJ_B.id
            ? FOLDER_OBJ_B
            : id === OBJ_A.id
              ? OBJ_A
              : makeObject({ id, title: id });
  return makeDetail({ ...object }, overrides);
}

export function makeSnapshot(overrides: Partial<WorkspaceSnapshot> = {}): WorkspaceSnapshot {
  return {
    spaces: [makeSpace()],
    active_space_id: SPACE_ID,
    object_types: [PAGE_TYPE, BOARD_TYPE],
    property_defs: [],
    objects: [OBJ_A, OBJ_B, OBJ_BOARD],
    folders: [],
    ...overrides,
  };
}

export function makeFolderSpace(id = FOLDER_SPACE_ID): Space {
  return makeSpace({
    id,
    name: "Linked Folder",
    source_kind: "folder",
    root_path: "C:/notes",
  });
}

export function makeFolderSnapshot(
  overrides: Partial<WorkspaceSnapshot> = {}
): WorkspaceSnapshot {
  return makeSnapshot({
    spaces: [makeSpace(), makeFolderSpace()],
    active_space_id: FOLDER_SPACE_ID,
    objects: [FOLDER_OBJ_A, FOLDER_OBJ_B],
    ...overrides,
  });
}

export function makeView(overrides: Partial<ViewDef> = {}): ViewDef {
  return {
    id: "view-1",
    space_id: SPACE_ID,
    source_type_id: null,
    name: "All",
    view_type: "table",
    filters_json: "[]",
    sorts_json: "[]",
    group_by_property_id: null,
    visible_properties_json: "[]",
    ...overrides,
  };
}

export function deferred<T>() {
  let resolve!: (value: T) => void;
  let reject!: (reason?: unknown) => void;
  const promise = new Promise<T>((res, rej) => {
    resolve = res;
    reject = rej;
  });
  return { promise, resolve, reject };
}

export async function flushMicrotasks() {
  await Promise.resolve();
  await Promise.resolve();
  await Promise.resolve();
}
