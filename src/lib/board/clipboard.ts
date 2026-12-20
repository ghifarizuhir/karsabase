import { isEdge, isRectElement, newId, type EdgeElement, type RectElement } from "./elements";
import type { BoardElement } from "./types";

export interface ClipboardPayload {
  sourceBoardId: string;
  elements: BoardElement[];
}

let memoryClip: ClipboardPayload | null = null;

export function copyBoardElements(
  sourceBoardId: string,
  allElements: BoardElement[],
  selectedIds: string[]
): number {
  const idSet = new Set(selectedIds);
  const picked: BoardElement[] = [];

  for (const el of allElements) {
    if (idSet.has(el.id)) {
      picked.push(structuredCloneSafe(el));
    }
  }
  // Also include edges whose endpoints are both in the copied set.
  for (const el of allElements) {
    if (isEdge(el) && !idSet.has(el.id) && idSet.has(el.from.id) && idSet.has(el.to.id)) {
      picked.push(structuredCloneSafe(el));
    }
  }

  if (picked.length === 0) return 0;
  memoryClip = { sourceBoardId, elements: picked };
  return picked.length;
}

export function hasBoardClipboard(): boolean {
  return memoryClip !== null && memoryClip.elements.length > 0;
}

/**
 * Returns cloned elements with fresh IDs, remapped internal edges, and offset
 * positioning (either +28px on same board or centered on target board).
 */
export function buildPastedElements(
  targetBoardId: string,
  targetCenter: { x: number; y: number }
): { elements: BoardElement[]; selectIds: string[] } | null {
  if (!memoryClip || memoryClip.elements.length === 0) return null;

  const sameBoard = memoryClip.sourceBoardId === targetBoardId;
  const rects = memoryClip.elements.filter(isRectElement) as RectElement[];

  let dx = 28;
  let dy = 28;
  if (!sameBoard && rects.length > 0) {
    let minX = Infinity;
    let minY = Infinity;
    let maxX = -Infinity;
    let maxY = -Infinity;
    for (const r of rects) {
      minX = Math.min(minX, r.x);
      minY = Math.min(minY, r.y);
      maxX = Math.max(maxX, r.x + r.w);
      maxY = Math.max(maxY, r.y + r.h);
    }
    const cx = (minX + maxX) / 2;
    const cy = (minY + maxY) / 2;
    dx = Math.round(targetCenter.x - cx);
    dy = Math.round(targetCenter.y - cy);
  }

  const idMap = new Map<string, string>();
  for (const el of memoryClip.elements) {
    idMap.set(el.id, newId());
  }

  const out: BoardElement[] = [];
  const selectIds: string[] = [];

  for (const raw of memoryClip.elements) {
    const newIdVal = idMap.get(raw.id)!;
    if (isRectElement(raw)) {
      out.push({
        ...structuredCloneSafe(raw),
        id: newIdVal,
        x: Math.round(raw.x + dx),
        y: Math.round(raw.y + dy),
      });
      selectIds.push(newIdVal);
    } else if (isEdge(raw)) {
      const fromId = idMap.get(raw.from.id);
      const toId = idMap.get(raw.to.id);
      if (!fromId || !toId) continue;
      const edge: EdgeElement = {
        ...structuredCloneSafe(raw),
        id: newIdVal,
        from: { ...raw.from, id: fromId },
        to: { ...raw.to, id: toId },
      };
      out.push(edge);
    }
  }

  return { elements: out, selectIds };
}

function structuredCloneSafe<T>(val: T): T {
  return JSON.parse(JSON.stringify(val)) as T;
}
