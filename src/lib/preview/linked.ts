import type { LinkedSyncResult, ObjectDetail, ObjectDiskStatus, OpenLinkedFolderInput } from "../domain/types";
import { previewGetObjectDetail } from "./objects";

export async function previewOpenLinkedFolderSpace(
  input: OpenLinkedFolderInput
): Promise<LinkedSyncResult> {
  throw new Error("Live folder spaces require the karsabase desktop app.");
}

export async function previewSyncLinkedSpace(
  spaceId: string,
  preserveObjectId?: string | null
): Promise<LinkedSyncResult> {
  throw new Error("Live folder sync requires the karsabase desktop app.");
}

export async function previewCheckObjectDiskStatus(objectId: string): Promise<ObjectDiskStatus> {
  return {
    status: "db",
    file_rel_path: null,
    disk_mtime_ms: null,
    db_mtime_ms: null,
  };
}

export async function previewReloadObjectFromDisk(objectId: string): Promise<ObjectDetail> {
  return previewGetObjectDetail(objectId);
}
