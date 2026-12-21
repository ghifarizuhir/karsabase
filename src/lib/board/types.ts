// Board document model.
//
// Designed to be CRDT-friendly so real-time collaboration (e.g. Yjs) can replace
// the operation layer later without touching the UI:
//  - elements live in an id -> element map (never an ordered array)
//  - stacking order uses a fractional-index string (`z`), not array position
//  - no derived state (bounding boxes, etc.) is persisted
//  - every mutation goes through `ops.ts`

export const BOARD_SCHEMA_VERSION = 1;

export const MIN_ZOOM = 0.1;
export const MAX_ZOOM = 4;

export type BoardTool = "select" | "pan" | "pen" | "eraser";

export interface Viewport {
  x: number;
  y: number;
  zoom: number;
}

/** Fields shared by every element. Concrete element shapes arrive in later phases. */
export interface BoardElement {
  id: string;
  /** Fractional index controlling stacking order. */
  z: string;
  type: string;
  [key: string]: unknown;
}

export interface BoardDoc {
  v: number;
  viewport: Viewport;
  elements: Record<string, BoardElement>;
}

export function emptyBoardDoc(): BoardDoc {
  return {
    v: BOARD_SCHEMA_VERSION,
    viewport: { x: 0, y: 0, zoom: 1 },
    elements: {},
  };
}

export function clampZoom(zoom: number): number {
  if (!Number.isFinite(zoom)) return 1;
  return Math.min(MAX_ZOOM, Math.max(MIN_ZOOM, zoom));
}

export interface ParsedBoard {
  doc: BoardDoc;
  /** Set when stored JSON exists but cannot be understood. Callers must not overwrite it. */
  error: string | null;
}

/** Parses the persisted JSON. An empty string means a brand-new board. */
export function parseBoardDoc(json: string): ParsedBoard {
  if (!json || !json.trim()) {
    return { doc: emptyBoardDoc(), error: null };
  }
  try {
    const raw = JSON.parse(json) as Partial<BoardDoc> | null;
    if (!raw || typeof raw !== "object" || Array.isArray(raw)) {
      throw new Error("Board document is not an object");
    }
    if (typeof raw.v === "number" && raw.v > BOARD_SCHEMA_VERSION) {
      return {
        doc: emptyBoardDoc(),
        error: `This board was created by a newer version of karsabase (schema v${raw.v}).`,
      };
    }
    const vp = raw.viewport;
    const viewport: Viewport = {
      x: typeof vp?.x === "number" && Number.isFinite(vp.x) ? vp.x : 0,
      y: typeof vp?.y === "number" && Number.isFinite(vp.y) ? vp.y : 0,
      zoom: clampZoom(typeof vp?.zoom === "number" ? vp.zoom : 1),
    };
    const elements: Record<string, BoardElement> = {};
    if (raw.elements && typeof raw.elements === "object") {
      for (const [id, el] of Object.entries(raw.elements)) {
        if (el && typeof el === "object" && typeof el.type === "string") {
          elements[id] = { ...el, id, z: typeof el.z === "string" ? el.z : "a0" };
        }
      }
    }
    return { doc: { v: BOARD_SCHEMA_VERSION, viewport, elements }, error: null };
  } catch (err) {
    return {
      doc: emptyBoardDoc(),
      error: `Could not read board data: ${err instanceof Error ? err.message : String(err)}`,
    };
  }
}

export function serializeBoardDoc(doc: BoardDoc): string {
  return JSON.stringify(doc);
}
