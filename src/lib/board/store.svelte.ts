import { applyOp, OpHistory, type BoardOp } from "./ops";
import {
  clampZoom,
  emptyBoardDoc,
  parseBoardDoc,
  serializeBoardDoc,
  type BoardDoc,
  type Viewport,
} from "./types";

/** Reactive board state: document, viewport, undo/redo. */
export class BoardStore {
  doc = $state<BoardDoc>(emptyBoardDoc());
  /** Non-null when stored data was unreadable; the board is then read-only. */
  loadError = $state<string | null>(null);
  version = $state(0);

  private history = new OpHistory();
  private onChange: () => void;

  constructor(onChange: () => void) {
    this.onChange = onChange;
  }

  get readOnly(): boolean {
    return this.loadError !== null;
  }

  get canUndo(): boolean {
    this.version;
    return this.history.canUndo;
  }

  get canRedo(): boolean {
    this.version;
    return this.history.canRedo;
  }

  load(json: string): void {
    const parsed = parseBoardDoc(json);
    this.doc = parsed.doc;
    this.loadError = parsed.error;
    this.history.clear();
    this.version++;
  }

  serialize(): string {
    return serializeBoardDoc($state.snapshot(this.doc) as BoardDoc);
  }

  /** Runs one user action (a transaction) made of one or more ops. */
  transact(ops: BoardOp[]): void {
    if (this.readOnly) return;
    const inverses: BoardOp[] = [];
    for (const op of ops) {
      const inv = applyOp(this.doc, op);
      if (inv) inverses.push(inv);
    }
    if (inverses.length === 0) return;
    // Inverses must be replayed in reverse order; OpHistory handles that.
    this.history.record(inverses);
    this.version++;
    this.onChange();
  }

  undo(): void {
    if (this.readOnly) return;
    if (this.history.undo(this.doc)) {
      this.version++;
      this.onChange();
    }
  }

  redo(): void {
    if (this.readOnly) return;
    if (this.history.redo(this.doc)) {
      this.version++;
      this.onChange();
    }
  }

  /** Viewport changes are not undoable but are persisted. */
  setViewport(viewport: Viewport): void {
    this.doc.viewport = {
      x: viewport.x,
      y: viewport.y,
      zoom: clampZoom(viewport.zoom),
    };
    if (!this.readOnly) this.onChange();
  }
}
