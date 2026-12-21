import { invoke } from "@tauri-apps/api/core";
import type { AttachmentRecord } from "../domain/types";
import { isTauriRuntime } from "./client";

const loadAttachments = () => import("../preview/attachments");

export function formatBytes(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
  return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
}

export async function listAttachments(objectId: string): Promise<AttachmentRecord[]> {
  if (isTauriRuntime()) {
    return await invoke<AttachmentRecord[]>("list_attachments_cmd", { objectId });
  }
  return await (await loadAttachments()).previewListAttachments(objectId);
}

export async function pickNativeAttachmentFile(): Promise<string | null> {
  if (!isTauriRuntime()) return null;
  const { open } = await import("@tauri-apps/plugin-dialog");
  const selected = await open({
    directory: false,
    multiple: false,
    title: "Attach local file",
    filters: [
      {
        name: "Supported files",
        extensions: [
          "pdf", "png", "jpg", "jpeg", "gif", "webp",
          "txt", "md", "markdown", "csv", "json",
          "doc", "docx", "xls", "xlsx", "ppt", "pptx", "zip",
        ],
      },
    ],
  });
  return typeof selected === "string" && selected.trim() ? selected : null;
}

export async function attachFile(objectId: string, sourcePath: string): Promise<AttachmentRecord> {
  return await invoke<AttachmentRecord>("attach_file_cmd", { objectId, sourcePath });
}

export async function attachImageBytes(
  objectId: string,
  fileName: string,
  bytes: Uint8Array | number[]
): Promise<AttachmentRecord> {
  const payload = Array.isArray(bytes) ? bytes : Array.from(bytes);
  return await invoke<AttachmentRecord>("attach_image_bytes_cmd", {
    objectId,
    fileName,
    bytes: payload,
  });
}

export function isImageFileName(name: string): boolean {
  return /\.(png|jpe?g|gif|webp)$/i.test(name.trim());
}

export async function pickNativeImageFile(): Promise<string | null> {
  if (!isTauriRuntime()) return null;
  const { open } = await import("@tauri-apps/plugin-dialog");
  const selected = await open({
    directory: false,
    multiple: false,
    title: "Insert image",
    filters: [
      {
        name: "Images",
        extensions: ["png", "jpg", "jpeg", "gif", "webp"],
      },
    ],
  });
  return typeof selected === "string" && selected.trim() ? selected : null;
}

export async function deleteAttachment(attachmentId: string): Promise<void> {
  await invoke<void>("delete_attachment_cmd", { attachmentId });
}

export async function openAttachment(attachmentId: string): Promise<void> {
  await invoke<void>("open_attachment_cmd", { attachmentId });
}

export async function getAttachmentPreview(attachmentId: string): Promise<string> {
  return await invoke<string>("get_attachment_preview_cmd", { attachmentId });
}
