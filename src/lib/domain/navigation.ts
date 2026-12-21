// Pure navigation model for the workspace shell: tabs + back/forward history.
// App.svelte keeps the reactive state; these helpers hold the transition rules.

export type NavEntry =
  | { kind: "object"; objectId: string }
  | { kind: "collection"; typeId: string | null };

export type WorkspaceTab =
  | { id: string; kind: "object"; objectId: string }
  | { id: string; kind: "collection"; typeId: string | null };

export function tabIdForEntry(entry: NavEntry): string {
  return entry.kind === "object"
    ? `obj:${entry.objectId}`
    : `col:${entry.typeId ?? "all"}`;
}

export function tabForEntry(entry: NavEntry): WorkspaceTab {
  const id = tabIdForEntry(entry);
  return entry.kind === "object"
    ? { id, kind: "object", objectId: entry.objectId }
    : { id, kind: "collection", typeId: entry.typeId };
}

/** Adds a tab for `entry` if no tab with the same id exists yet. */
export function addTabIfMissing(
  tabs: WorkspaceTab[],
  entry: NavEntry
): { tabs: WorkspaceTab[]; tabId: string } {
  const tabId = tabIdForEntry(entry);
  if (tabs.some((t) => t.id === tabId)) return { tabs, tabId };
  return { tabs: [...tabs, tabForEntry(entry)], tabId };
}

/** Removes a tab; returns the neighbour tab to activate when the active tab was closed. */
export function removeTab(
  tabs: WorkspaceTab[],
  tabId: string
): { tabs: WorkspaceTab[]; fallback: WorkspaceTab | null } {
  const idx = tabs.findIndex((t) => t.id === tabId);
  if (idx === -1) return { tabs, fallback: null };
  const nextTabs = tabs.filter((t) => t.id !== tabId);
  const fallback = nextTabs[Math.max(0, idx - 1)] ?? nextTabs[0] ?? null;
  return { tabs: nextTabs, fallback };
}

/** Drops the object tab for `objectId` (if present). */
export function removeObjectTab(tabs: WorkspaceTab[], objectId: string): WorkspaceTab[] {
  const id = `obj:${objectId}`;
  if (!tabs.some((t) => t.id === id)) return tabs;
  return tabs.filter((t) => t.id !== id);
}

export function sameEntry(a: NavEntry | undefined, b: NavEntry): boolean {
  if (!a || a.kind !== b.kind) return false;
  if (a.kind === "object" && b.kind === "object") return a.objectId === b.objectId;
  if (a.kind === "collection" && b.kind === "collection") return a.typeId === b.typeId;
  return false;
}

/**
 * Pushes `entry` onto the history stack (truncating forward history). Returns the
 * same stack/index when the current entry is already `entry`.
 */
export function pushHistoryEntry(
  stack: NavEntry[],
  index: number,
  entry: NavEntry
): { stack: NavEntry[]; index: number } {
  if (sameEntry(stack[index], entry)) return { stack, index };
  const next = [...stack.slice(0, index + 1), entry];
  return { stack: next, index: next.length - 1 };
}

export function canGoBack(index: number): boolean {
  return index > 0;
}

export function canGoForward(index: number, stackLength: number): boolean {
  return index >= 0 && index < stackLength - 1;
}
