import { invoke } from "@tauri-apps/api/core";
import type { CreateSpaceInput, ObjectSummary, Space, UpdateSpaceInput, WorkspaceSnapshot } from "../domain/types";
import { isTauriRuntime } from "./client";

const loadSpaces = () => import("../preview/spaces");

export async function loadWorkspaceSnapshot(
  spaceId?: string | null
): Promise<WorkspaceSnapshot> {
  if (isTauriRuntime()) {
    return await invoke<WorkspaceSnapshot>("get_workspace_snapshot", {
      spaceId: spaceId ?? null,
    });
  }
  return await (await loadSpaces()).previewLoadWorkspaceSnapshot(spaceId);
}

export async function createSpace(input: CreateSpaceInput): Promise<Space> {
  if (isTauriRuntime()) {
    return await invoke<Space>("create_space_cmd", { input });
  }
  return await (await loadSpaces()).previewCreateSpace(input);
}

export async function updateSpace(input: UpdateSpaceInput): Promise<Space> {
  if (isTauriRuntime()) {
    return await invoke<Space>("update_space_cmd", { input });
  }
  return await (await loadSpaces()).previewUpdateSpace(input);
}

export async function deleteSpace(spaceId: string): Promise<void> {
  if (isTauriRuntime()) {
    return await invoke<void>("delete_space_cmd", { spaceId });
  }
  return await (await loadSpaces()).previewDeleteSpace(spaceId);
}

export async function listArchivedObjects(
  spaceId: string
): Promise<ObjectSummary[]> {
  if (isTauriRuntime()) {
    return await invoke<ObjectSummary[]>("list_archived_objects_cmd", { spaceId });
  }
  return await (await loadSpaces()).previewListArchivedObjects(spaceId);
}
