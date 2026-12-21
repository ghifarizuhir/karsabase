import { invoke } from "@tauri-apps/api/core";
import type { LinkedSyncResult, ObjectDetail, ObjectDiskStatus, OpenLinkedFolderInput, Space, VaultFsChangedPayload } from "../domain/types";
import { previewCheckObjectDiskStatus, previewOpenLinkedFolderSpace, previewReloadObjectFromDisk, previewSyncLinkedSpace } from "../preview/linked";
import { isTauriRuntime } from "./client";

export async function pickNativeFolder(): Promise<string | null> {
  if (!isTauriRuntime()) {
    return null;
  }
  const { open } = await import("@tauri-apps/plugin-dialog");
  const selected = await open({
    directory: true,
    multiple: false,
    title: "Select folder to link as a live karsabase Space",
  });
  return typeof selected === "string" && selected.trim() ? selected : null;
}

export async function openLinkedFolderSpace(
  input: OpenLinkedFolderInput
): Promise<LinkedSyncResult> {
  if (isTauriRuntime()) {
    return await invoke<LinkedSyncResult>("open_linked_folder_space_cmd", { input });
  }
  return await previewOpenLinkedFolderSpace(input);
}

export async function syncLinkedSpace(
  spaceId: string,
  preserveObjectId?: string | null
): Promise<LinkedSyncResult> {
  if (isTauriRuntime()) {
    return await invoke<LinkedSyncResult>("sync_linked_space_cmd", {
      spaceId,
      preserveObjectId: preserveObjectId ?? null,
    });
  }
  return await previewSyncLinkedSpace(spaceId, preserveObjectId);
}

export async function watchLinkedSpace(spaceId: string): Promise<boolean> {
  if (!isTauriRuntime()) return false;
  return await invoke<boolean>("watch_linked_space_cmd", { spaceId });
}

export async function unwatchLinkedSpace(): Promise<void> {
  if (!isTauriRuntime()) return;
  await invoke<void>("unwatch_linked_space_cmd");
}

export async function listenVaultFsChanged(
  handler: (payload: VaultFsChangedPayload) => void
): Promise<() => void> {
  if (!isTauriRuntime()) {
    return () => {};
  }
  const { listen } = await import("@tauri-apps/api/event");
  const unlisten = await listen<VaultFsChangedPayload>("vault-fs-changed", (event) => {
    handler(event.payload);
  });
  return unlisten;
}

export async function checkObjectDiskStatus(objectId: string): Promise<ObjectDiskStatus> {
  if (isTauriRuntime()) {
    return await invoke<ObjectDiskStatus>("check_object_disk_status_cmd", { objectId });
  }
  return await previewCheckObjectDiskStatus(objectId);
}

export async function reloadObjectFromDisk(objectId: string): Promise<ObjectDetail> {
  if (isTauriRuntime()) {
    return await invoke<ObjectDetail>("reload_object_from_disk_cmd", { objectId });
  }
  return await previewReloadObjectFromDisk(objectId);
}
