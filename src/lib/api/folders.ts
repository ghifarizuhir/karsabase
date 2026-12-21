import { invoke } from "@tauri-apps/api/core";
import type { FolderImportFile, FolderPathInput, ImportSpaceFromFolderInput, ImportSpaceFromFolderResult, PreparedFolderImport, RenameFolderInput } from "../domain/types";
import { isSupportedImportName } from "../domain/folders";
import { isTauriRuntime } from "./client";

const loadFolders = () => import("../preview/folders");

const IGNORED_IMPORT_DIRS = new Set([
  "node_modules",
  "target",
  "dist",
  "build",
  "__pycache__",
]);

const MAX_IMPORT_FILE_BYTES = 2 * 1024 * 1024;

/** Filters a `FileList` from `<input webkitdirectory>` before reading text contents. */
export async function prepareFolderImport(
  fileList: FileList | File[]
): Promise<PreparedFolderImport> {
  const entries = Array.from(fileList);
  let folderName = "";
  const files: FolderImportFile[] = [];
  let skippedCount = 0;

  for (const file of entries) {
    const rawRel = (file as File & { webkitRelativePath?: string }).webkitRelativePath || file.name;
    const normalized = rawRel.replace(/\\/g, "/");
    const parts = normalized.split("/").filter((p) => p.length > 0 && p !== ".");
    if (parts.length === 0) {
      skippedCount++;
      continue;
    }

    if (!folderName && parts.length > 1) {
      folderName = parts[0];
    }

    const relParts = parts.length > 1 ? parts.slice(1) : parts;
    const filename = relParts[relParts.length - 1];
    const dirParts = relParts.slice(0, -1);

    const hasIgnoredDir = dirParts.some(
      (seg) => seg.startsWith(".") || seg === ".." || IGNORED_IMPORT_DIRS.has(seg.toLowerCase())
    );
    if (hasIgnoredDir || !isSupportedImportName(filename) || file.size > MAX_IMPORT_FILE_BYTES) {
      skippedCount++;
      continue;
    }

    const content = await file.text();
    files.push({
      relative_path: relParts.join("/"),
      content,
    });
  }

  return {
    folderName: folderName || "Imported Folder",
    files,
    skippedCount,
  };
}

export async function importSpaceFromFolder(
  input: ImportSpaceFromFolderInput,
  preSkippedCount = 0
): Promise<ImportSpaceFromFolderResult> {
  if (isTauriRuntime()) {
    const res = await invoke<ImportSpaceFromFolderResult>("import_space_from_folder_cmd", { input });
    return {
      ...res,
      skipped_count: res.skipped_count + preSkippedCount,
    };
  }
  return await (await loadFolders()).previewImportSpaceFromFolder(input, preSkippedCount);
}

export async function createFolder(input: FolderPathInput): Promise<string> {
  if (isTauriRuntime()) {
    return await invoke<string>("create_folder_cmd", { input });
  }
  return await (await loadFolders()).previewCreateFolder(input);
}

export async function renameFolder(input: RenameFolderInput): Promise<string> {
  if (isTauriRuntime()) {
    return await invoke<string>("rename_folder_cmd", { input });
  }
  return await (await loadFolders()).previewRenameFolder(input);
}

export async function deleteFolder(input: FolderPathInput): Promise<void> {
  if (isTauriRuntime()) {
    await invoke<void>("delete_folder_cmd", { input });
    return;
  }
  return await (await loadFolders()).previewDeleteFolder(input);
}
