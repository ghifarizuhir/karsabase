import type { CreateSpaceInput, ObjectSummary, Space, UpdateSpaceInput, WorkspaceSnapshot } from "../domain/types";
import { collectAncestorFolderPaths } from "../domain/folders";
import { makeId, previewState } from "./state";

export function cloneSnapshot(requestedSpaceId?: string | null): WorkspaceSnapshot {
  const activeSpace =
    (requestedSpaceId
      ? previewState.snapshot.spaces.find((s) => s.id === requestedSpaceId)
      : undefined) ?? previewState.snapshot.spaces[0];
  const activeSpaceId = activeSpace?.id ?? "";
  const spaceObjects = previewState.snapshot.objects
    .filter((o) => o.space_id === activeSpaceId && !o.is_archived)
    .map((o) => ({ ...o }));
  const folderMap = new Map<string, string>();
  for (const f of previewState.foldersBySpace.get(activeSpaceId) ?? []) {
    for (const anc of collectAncestorFolderPaths(f)) {
      folderMap.set(anc.toLowerCase(), anc);
    }
  }
  for (const o of spaceObjects) {
    for (const anc of collectAncestorFolderPaths(o.folder_path || "")) {
      folderMap.set(anc.toLowerCase(), anc);
    }
  }
  return {
    spaces: previewState.snapshot.spaces.map((s) => ({ ...s })),
    active_space_id: activeSpaceId,
    object_types: previewState.snapshot.object_types
      .filter((t) => t.space_id === activeSpaceId)
      .map((t) => ({ ...t })),
    property_defs: previewState.snapshot.property_defs
      .filter((p) => p.space_id === activeSpaceId)
      .map((p) => ({ ...p })),
    objects: spaceObjects,
    folders: [...folderMap.values()].sort((a, b) => a.toLowerCase().localeCompare(b.toLowerCase())),
  };
}

export async function previewLoadWorkspaceSnapshot(
  spaceId?: string | null
): Promise<WorkspaceSnapshot> {
  return cloneSnapshot(spaceId);
}

export async function previewCreateSpace(input: CreateSpaceInput): Promise<Space> {
  const now = Math.floor(Date.now() / 1000);
  const spaceId = makeId("space");
  const created: Space = {
    id: spaceId,
    name: input.name.trim(),
    icon: input.icon?.trim() || "",
    source_kind: "db",
    root_path: null,
    repo_root: null,
    created_at: now,
    updated_at: now,
  };
  previewState.snapshot.spaces = [...previewState.snapshot.spaces, created];

  const statusId = makeId("prop");
  const priorityId = makeId("prop");
  const dueId = makeId("prop");
  const tagsId = makeId("prop");
  const urlId = makeId("prop");
  previewState.snapshot.property_defs.push(
    { id: statusId, space_id: spaceId, key: "status", name: "Status", data_type: "select", options_json: JSON.stringify(["Todo", "In Progress", "Done"]) },
    { id: priorityId, space_id: spaceId, key: "priority", name: "Priority", data_type: "select", options_json: JSON.stringify(["Low", "Medium", "High"]) },
    { id: dueId, space_id: spaceId, key: "due_date", name: "Due Date", data_type: "date", options_json: "[]" },
    { id: tagsId, space_id: spaceId, key: "tags", name: "Tags", data_type: "multi_select", options_json: "[]" },
    { id: urlId, space_id: spaceId, key: "url", name: "URL", data_type: "url", options_json: "[]" }
  );

  const taskId = makeId("type");
  previewState.snapshot.object_types.push(
    { id: makeId("type"), space_id: spaceId, key: "page", name: "Page", icon: "file-text", default_properties_json: JSON.stringify([tagsId]), layout: "document" },
    { id: taskId, space_id: spaceId, key: "task", name: "Task", icon: "check-square", default_properties_json: JSON.stringify([statusId, priorityId, dueId, tagsId]), layout: "task" },
    { id: makeId("type"), space_id: spaceId, key: "bookmark", name: "Bookmark", icon: "bookmark", default_properties_json: JSON.stringify([urlId, tagsId]), layout: "card" },
    { id: makeId("type"), space_id: spaceId, key: "board", name: "Board", icon: "layout-dashboard", default_properties_json: JSON.stringify([tagsId]), layout: "board" }
  );

  previewState.views.push(
    { id: makeId("view"), space_id: spaceId, source_type_id: taskId, name: "All", view_type: "table", filters_json: "[]", sorts_json: "[]", group_by_property_id: null, visible_properties_json: JSON.stringify([statusId, priorityId, dueId]) },
    { id: makeId("view"), space_id: spaceId, source_type_id: taskId, name: "Board", view_type: "kanban", filters_json: "[]", sorts_json: "[]", group_by_property_id: statusId, visible_properties_json: JSON.stringify([priorityId, dueId]) }
  );

  return { ...created };
}

export async function previewUpdateSpace(input: UpdateSpaceInput): Promise<Space> {
  const idx = previewState.snapshot.spaces.findIndex((s) => s.id === input.id);
  if (idx < 0) throw new Error(`Space not found: ${input.id}`);
  const existing = previewState.snapshot.spaces[idx];
  const updated: Space = {
    ...existing,
    name: input.name !== undefined ? input.name.trim() : existing.name,
    icon: input.icon?.trim() || existing.icon,
    updated_at: Math.floor(Date.now() / 1000),
  };
  previewState.snapshot.spaces[idx] = updated;
  return { ...updated };
}

export async function previewDeleteSpace(spaceId: string): Promise<void> {
  if (previewState.snapshot.spaces.length <= 1) {
    throw new Error("cannot delete the last space");
  }
  previewState.snapshot.spaces = previewState.snapshot.spaces.filter((s) => s.id !== spaceId);
  previewState.snapshot.object_types = previewState.snapshot.object_types.filter((t) => t.space_id !== spaceId);
  previewState.snapshot.property_defs = previewState.snapshot.property_defs.filter((p) => p.space_id !== spaceId);
  for (const obj of previewState.snapshot.objects.filter((o) => o.space_id === spaceId)) {
    previewState.details.delete(obj.id);
  }
  previewState.snapshot.objects = previewState.snapshot.objects.filter((o) => o.space_id !== spaceId);
  previewState.views = previewState.views.filter((v) => v.space_id !== spaceId);
}

export async function previewListArchivedObjects(
  spaceId: string
): Promise<ObjectSummary[]> {
  return previewState.snapshot.objects
    .filter((o) => o.space_id === spaceId && o.is_archived)
    .map((o) => ({ ...o }));
}
