// Operation layer for board documents. All element mutations must go through
// `applyOp`, which returns the inverse operation (used for undo/redo and, later,
// can be swapped for a CRDT-backed implementation).

import type { BoardDoc, BoardElement } from "./types";

export type BoardOp =
  | { kind: "add"; element: BoardElement }
  | { kind: "remove"; id: string }
  | { kind: "update"; id: string; patch: Record<string, unknown> };

/**
 * Applies `op` to `doc` (mutating it) and returns the inverse operation,
 * or `null` when the op was a no-op (e.g. unknown id).
 */
export function applyOp(doc: BoardDoc, op: BoardOp): BoardOp | null {
  switch (op.kind) {
    case "add": {
      if (doc.elements[op.element.id]) return null;
      doc.elements[op.element.id] = { ...op.element };
      return { kind: "remove", id: op.element.id };
    }
    case "remove": {
      const existing = doc.elements[op.id];
      if (!existing) return null;
      delete doc.elements[op.id];
      return { kind: "add", element: existing };
    }
    case "update": {
      const existing = doc.elements[op.id];
      if (!existing) return null;
      const prev: Record<string, unknown> = {};
      const next: BoardElement = { ...existing };
      for (const [key, value] of Object.entries(op.patch)) {
        if (key === "id") continue;
        prev[key] = existing[key];
        if (value === undefined) {
          delete next[key];
        } else {
          next[key] = value;
        }
      }
      doc.elements[op.id] = next;
      return { kind: "update", id: op.id, patch: prev };
    }
  }
}

/** Bounded undo/redo history of inverse operations. */
export class OpHistory {
  private undoStack: BoardOp[][] = [];
  private redoStack: BoardOp[][] = [];

  private readonly limit: number;

  constructor(limit = 200) {
    this.limit = limit;
  }

  get canUndo(): boolean {
    return this.undoStack.length > 0;
  }

  get canRedo(): boolean {
    return this.redoStack.length > 0;
  }

  /** Records the inverse ops of one user action (a transaction). */
  record(inverses: BoardOp[]): void {
    if (inverses.length === 0) return;
    this.undoStack.push(inverses);
    if (this.undoStack.length > this.limit) this.undoStack.shift();
    this.redoStack = [];
  }

  undo(doc: BoardDoc): boolean {
    const tx = this.undoStack.pop();
    if (!tx) return false;
    this.redoStack.push(runInverse(doc, tx));
    return true;
  }

  redo(doc: BoardDoc): boolean {
    const tx = this.redoStack.pop();
    if (!tx) return false;
    this.undoStack.push(runInverse(doc, tx));
    return true;
  }

  clear(): void {
    this.undoStack = [];
    this.redoStack = [];
  }
}

/** Applies a transaction's inverses in reverse order; returns the new inverses. */
function runInverse(doc: BoardDoc, tx: BoardOp[]): BoardOp[] {
  const out: BoardOp[] = [];
  for (let i = tx.length - 1; i >= 0; i--) {
    const inv = applyOp(doc, tx[i]);
    if (inv) out.push(inv);
  }
  return out;
}
