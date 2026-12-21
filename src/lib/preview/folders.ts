import type { FolderPathInput, ImportSpaceFromFolderInput, ImportSpaceFromFolderResult, RenameFolderInput } from "../domain/types";
import { collectAncestorFolderPaths, normalizeFolderPath, parentFolderPath, stripImportExt } from "../domain/folders";
import { previewImportMarkdownObject } from "./markdown";
import { previewUpdateObject } from "./objects";
import { previewCreateSpace } from "./spaces";
import { previewState } from "./state";

export async function previewImportSpaceFromFolder(
  input: ImportSpaceFromFolderInput,
  preSkippedCount = 0
): Promise<ImportSpaceFromFolderResult> {
  if (input.files.length === 0) {
    throw new Error("No supported markdown or text files found in folder.");
  }

  const space = await previewCreateSpace({
    name: input.space_name,
    icon: input.icon || "",
  });
  const pageType = previewState.snapshot.object_types.find(
    (t) => t.space_id === space.id && t.key === "page"
  );
  if (!pageType) {
    throw new Error("Failed to initialize default Page type for imported space.");
  }

  const sorted = [...input.files].sort((a, b) =>
    a.relative_path.toLowerCase().localeCompare(b.relative_path.toLowerCase())
  );
  let firstObjectId: string | null = null;
  for (const file of sorted) {
    const parts = file.relative_path.replace(/\\/g, "/").split("/").filter(Boolean);
    const filename = parts[parts.length - 1] || "Untitled";
    const dirParts = parts.slice(0, -1);
    const folderPath = normalizeFolderPath(dirParts.join("/"));
    const detail = await previewImportMarkdownObject({
      space_id: space.id,
      type_id: pageType.id,
      title: stripImportExt(filename),
      markdown: file.content,
    });
    if (!firstObjectId) firstObjectId = detail.object.id;
    if (folderPath) {
      await previewUpdateObject({
        id: detail.object.id,
        folder_path: folderPath,
      });
    }
  }

  return {
    space,
    imported_count: sorted.length,
    skipped_count: preSkippedCount,
    first_object_id: firstObjectId,
  };
}

export async function previewCreateFolder(input: FolderPathInput): Promise<string> {
  const normalized = normalizeFolderPath(input.path);
  if (!normalized) throw new Error("Folder path cannot be empty.");
  let set = previewState.foldersBySpace.get(input.space_id);
  if (!set) {
    set = new Set<string>();
    previewState.foldersBySpace.set(input.space_id, set);
  }
  for (const anc of collectAncestorFolderPaths(normalized)) {
    set.add(anc);
  }
  return normalized;
}

export async function previewRenameFolder(input: RenameFolderInput): Promise<string> {
  const oldNorm = normalizeFolderPath(input.old_path);
  const newNorm = normalizeFolderPath(input.new_path);
  if (!oldNorm || !newNorm) throw new Error("Folder paths cannot be empty.");
  if (oldNorm === newNorm) return newNorm;
  const oldPrefix = `${oldNorm}/`;
  if (newNorm.startsWith(oldPrefix)) throw new Error("Cannot move a folder into itself.");

  let set = previewState.foldersBySpace.get(input.space_id);
  if (!set) {
    set = new Set<string>();
    previewState.foldersBySpace.set(input.space_id, set);
  }
  const nextSet = new Set<string>();
  for (const f of set) {
    if (f === oldNorm) nextSet.add(newNorm);
    else if (f.startsWith(oldPrefix)) nextSet.add(`${newNorm}/${f.slice(oldPrefix.length)}`);
    else nextSet.add(f);
  }
  for (const anc of collectAncestorFolderPaths(newNorm)) {
    nextSet.add(anc);
  }
  previewState.foldersBySpace.set(input.space_id, nextSet);

  previewState.snapshot.objects = previewState.snapshot.objects.map((o) => {
    if (o.space_id !== input.space_id) return o;
    const fp = normalizeFolderPath(o.folder_path || "");
    if (fp === oldNorm) return { ...o, folder_path: newNorm };
    if (fp.startsWith(oldPrefix)) return { ...o, folder_path: `${newNorm}/${fp.slice(oldPrefix.length)}` };
    return o;
  });
  for (const detail of previewState.details.values()) {
    if (detail.object.space_id !== input.space_id) continue;
    const fp = normalizeFolderPath(detail.object.folder_path || "");
    if (fp === oldNorm) detail.object.folder_path = newNorm;
    else if (fp.startsWith(oldPrefix)) detail.object.folder_path = `${newNorm}/${fp.slice(oldPrefix.length)}`;
  }
  return newNorm;
}

export async function previewDeleteFolder(input: FolderPathInput): Promise<void> {
  const target = normalizeFolderPath(input.path);
  if (!target) throw new Error("Folder path cannot be empty.");
  const prefix = `${target}/`;
  const fallback = parentFolderPath(target);
  const set = previewState.foldersBySpace.get(input.space_id);
  if (set) {
    for (const f of [...set]) {
      if (f === target || f.startsWith(prefix)) set.delete(f);
    }
  }
  previewState.snapshot.objects = previewState.snapshot.objects.map((o) => {
    if (o.space_id !== input.space_id) return o;
    const fp = normalizeFolderPath(o.folder_path || "");
    if (fp === target || fp.startsWith(prefix)) return { ...o, folder_path: fallback };
    return o;
  });
  for (const detail of previewState.details.values()) {
    if (detail.object.space_id !== input.space_id) continue;
    const fp = normalizeFolderPath(detail.object.folder_path || "");
    if (fp === target || fp.startsWith(prefix)) detail.object.folder_path = fallback;
  }
}
