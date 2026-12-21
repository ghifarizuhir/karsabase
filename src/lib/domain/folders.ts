import type { FolderTreeNode, ObjectSummary } from "./types";

export function normalizeFolderPath(raw: string): string {
  return raw
    .replace(/\\/g, "/")
    .split("/")
    .map((s) => s.trim())
    .filter((s) => s.length > 0 && s !== "." && s !== "..")
    .join("/");
}

export function collectAncestorFolderPaths(raw: string): string[] {
  const norm = normalizeFolderPath(raw);
  if (!norm) return [];
  const parts = norm.split("/");
  const out: string[] = [];
  for (let i = 0; i < parts.length; i++) {
    out.push(parts.slice(0, i + 1).join("/"));
  }
  return out;
}

export function parentFolderPath(raw: string): string {
  const norm = normalizeFolderPath(raw);
  const idx = norm.lastIndexOf("/");
  return idx === -1 ? "" : norm.slice(0, idx);
}

/** Builds a sorted recursive folder + object tree for the sidebar. */
export function buildFolderTree(
  objects: ObjectSummary[],
  folders: string[]
): { rootFolders: FolderTreeNode[]; rootObjects: ObjectSummary[] } {
  const nodeMap = new Map<string, FolderTreeNode>();
  const rootFolders: FolderTreeNode[] = [];
  const rootObjects: ObjectSummary[] = [];

  const ensureFolder = (rawPath: string): FolderTreeNode | null => {
    const norm = normalizeFolderPath(rawPath);
    if (!norm) return null;
    const key = norm.toLowerCase();
    const existing = nodeMap.get(key);
    if (existing) return existing;

    const parts = norm.split("/");
    const name = parts[parts.length - 1];
    const node: FolderTreeNode = {
      kind: "folder",
      name,
      path: norm,
      children: [],
      objects: [],
      objectCount: 0,
    };
    nodeMap.set(key, node);

    if (parts.length === 1) {
      rootFolders.push(node);
    } else {
      const parent = ensureFolder(parts.slice(0, -1).join("/"));
      parent?.children.push(node);
    }
    return node;
  };

  for (const f of folders) {
    ensureFolder(f);
  }

  for (const obj of objects) {
    const norm = normalizeFolderPath(obj.folder_path || "");
    if (!norm) {
      rootObjects.push(obj);
    } else {
      const target = ensureFolder(norm);
      target?.objects.push(obj);
    }
  }

  const sortNode = (node: FolderTreeNode): number => {
    node.children.sort((a, b) => a.name.toLowerCase().localeCompare(b.name.toLowerCase()));
    node.objects.sort((a, b) => (a.title || "Untitled").toLowerCase().localeCompare((b.title || "Untitled").toLowerCase()));
    let total = node.objects.length;
    for (const child of node.children) {
      total += sortNode(child);
    }
    node.objectCount = total;
    return total;
  };

  rootFolders.sort((a, b) => a.name.toLowerCase().localeCompare(b.name.toLowerCase()));
  for (const root of rootFolders) {
    sortNode(root);
  }

  return { rootFolders, rootObjects };
}

export function isSupportedImportName(name: string): boolean {
  const lower = name.toLowerCase();
  return lower.endsWith(".md") || lower.endsWith(".markdown") || lower.endsWith(".txt");
}

export function stripImportExt(name: string): string {
  return name.replace(/\.(markdown|md|txt)$/i, "").trim() || "Untitled";
}
