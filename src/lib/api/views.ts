import { invoke } from "@tauri-apps/api/core";
import type { CreateViewInput, UpdateViewInput, ViewDef } from "../domain/types";
import { previewCreateView, previewDeleteView, previewListViews, previewUpdateView } from "../preview/views";
import { isTauriRuntime } from "./client";

export async function listViews(
  spaceId: string,
  sourceTypeId?: string | null
): Promise<ViewDef[]> {
  if (isTauriRuntime()) {
    return await invoke<ViewDef[]>("list_views_cmd", {
      spaceId,
      sourceTypeId: sourceTypeId ?? null,
    });
  }
  return await previewListViews(spaceId, sourceTypeId);
}

export async function createView(input: CreateViewInput): Promise<ViewDef> {
  if (isTauriRuntime()) {
    return await invoke<ViewDef>("create_view_cmd", { input });
  }
  return await previewCreateView(input);
}

export async function updateView(input: UpdateViewInput): Promise<ViewDef> {
  if (isTauriRuntime()) {
    return await invoke<ViewDef>("update_view_cmd", { input });
  }
  return await previewUpdateView(input);
}

export async function deleteView(viewId: string): Promise<void> {
  if (isTauriRuntime()) {
    return await invoke<void>("delete_view_cmd", { viewId });
  }
  return await previewDeleteView(viewId);
}
