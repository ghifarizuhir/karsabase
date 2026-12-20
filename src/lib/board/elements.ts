import type { Rect, Side } from "./geometry";
import type { BoardElement } from "./types";

export type BoardColorId = "default" | "red" | "orange" | "yellow" | "green" | "blue" | "purple";

export type CardVariant = "filled" | "sticky" | "outline" | "text";
export type CardTextSize = "sm" | "md" | "lg";
export type CardAlign = "left" | "center" | "right";

export interface BoardColor {
  id: BoardColorId;
  label: string;
  /** Solid swatch shown in the toolbar. */
  swatch: string;
  /** Card background. */
  fill: string;
  /** Solid sticky-note background. */
  stickyFill: string;
  /** High-contrast text color for sticky-note variant. */
  stickyText: string;
  /** Border / accent. */
  border: string;
}

export const BOARD_COLORS: BoardColor[] = [
  {
    id: "default",
    label: "Default",
    swatch: "#3a3a3a",
    fill: "#222222",
    stickyFill: "#2c2c2c",
    stickyText: "#f4f4f5",
    border: "rgba(255,255,255,0.16)",
  },
  {
    id: "red",
    label: "Red",
    swatch: "#f87171",
    fill: "rgba(248,113,113,0.16)",
    stickyFill: "#fca5a5",
    stickyText: "#231212",
    border: "#f87171",
  },
  {
    id: "orange",
    label: "Orange",
    swatch: "#fb923c",
    fill: "rgba(251,146,60,0.16)",
    stickyFill: "#fdba74",
    stickyText: "#24160d",
    border: "#fb923c",
  },
  {
    id: "yellow",
    label: "Yellow",
    swatch: "#fbbf24",
    fill: "rgba(251,191,36,0.16)",
    stickyFill: "#fde68a",
    stickyText: "#231e0d",
    border: "#fbbf24",
  },
  {
    id: "green",
    label: "Green",
    swatch: "#4ade80",
    fill: "rgba(74,222,128,0.14)",
    stickyFill: "#86efac",
    stickyText: "#0f2216",
    border: "#4ade80",
  },
  {
    id: "blue",
    label: "Blue",
    swatch: "#60a5fa",
    fill: "rgba(96,165,250,0.16)",
    stickyFill: "#93c5fd",
    stickyText: "#0f1a28",
    border: "#60a5fa",
  },
  {
    id: "purple",
    label: "Purple",
    swatch: "#a78bfa",
    fill: "rgba(167,139,250,0.16)",
    stickyFill: "#c4b5fd",
    stickyText: "#181228",
    border: "#a78bfa",
  },
];

export function colorById(id: unknown): BoardColor {
  return BOARD_COLORS.find((c) => c.id === id) ?? BOARD_COLORS[0];
}

export const CARD_MIN_W = 120;
export const CARD_MIN_H = 56;
export const CARD_DEFAULT_W = 240;
export const CARD_DEFAULT_H = 110;
export const OBJECT_REF_DEFAULT_W = 280;
export const OBJECT_REF_DEFAULT_H = 180;
export const GROUP_MIN_W = 160;
export const GROUP_MIN_H = 100;
export const GROUP_HEADER_H = 30;
export const GROUP_PADDING = 24;

export interface CardElement extends BoardElement {
  type: "card";
  x: number;
  y: number;
  w: number;
  h: number;
  text: string;
  label?: string;
  color?: BoardColorId;
  variant?: CardVariant;
  textSize?: CardTextSize;
  align?: CardAlign;
}

export interface GroupElement extends BoardElement {
  type: "group";
  x: number;
  y: number;
  w: number;
  h: number;
  label: string;
  color?: BoardColorId;
}

/**
 * Freehand pen stroke. `x, y, w, h` is its bounding box (including pen width), set once at
 * creation; `points` is a flat [dx, dy, pressure, ...] list relative to (x, y), so moving a
 * stroke only changes `x` and `y`.
 */
export interface StrokeElement extends BoardElement {
  type: "stroke";
  x: number;
  y: number;
  w: number;
  h: number;
  points: number[];
  size: number;
  /** True when pressure is simulated from speed (mouse/touch) rather than a real stylus. */
  sim: boolean;
  color?: BoardColorId;
}

export interface ObjectRefElement extends BoardElement {
  type: "object";
  x: number;
  y: number;
  w: number;
  h: number;
  objectId: string;
  color?: BoardColorId;
}

export type RectElement = CardElement | GroupElement | StrokeElement | ObjectRefElement;

export function isObjectRef(el: BoardElement): el is ObjectRefElement {
  return el.type === "object";
}

export function isStroke(el: BoardElement): el is StrokeElement {
  return el.type === "stroke";
}

/** Ink color of a stroke or edge. */
export function inkColor(color: unknown): string {
  return color && color !== "default" ? colorById(color).border : "#ececec";
}

export interface EdgeEnd {
  id: string;
  side: Side;
}

export interface EdgeElement extends BoardElement {
  type: "edge";
  from: EdgeEnd;
  to: EdgeEnd;
  label?: string;
  color?: BoardColorId;
}

export function isEdge(el: BoardElement): el is EdgeElement {
  return el.type === "edge";
}

export function makeEdge(init: { from: EdgeEnd; to: EdgeEnd; z: string } & Partial<EdgeElement>): EdgeElement {
  return { id: newId(), type: "edge", ...init };
}

export function isCard(el: BoardElement): el is CardElement {
  return el.type === "card";
}

export function isGroup(el: BoardElement): el is GroupElement {
  return el.type === "group";
}

export function isRectElement(el: BoardElement): el is RectElement {
  return isCard(el) || isGroup(el) || isStroke(el) || isObjectRef(el);
}

export function rectOf(el: RectElement): Rect {
  return { x: el.x, y: el.y, w: el.w, h: el.h };
}

export function newId(): string {
  if (typeof crypto !== "undefined" && "randomUUID" in crypto) {
    return crypto.randomUUID();
  }
  return `el-${Date.now().toString(36)}-${Math.random().toString(36).slice(2, 10)}`;
}

export function makeCard(init: { x: number; y: number; z: string } & Partial<CardElement>): CardElement {
  return {
    id: newId(),
    type: "card",
    w: CARD_DEFAULT_W,
    h: CARD_DEFAULT_H,
    text: "",
    ...init,
  };
}

export function makeGroup(init: { x: number; y: number; w: number; h: number; z: string } & Partial<GroupElement>): GroupElement {
  return {
    id: newId(),
    type: "group",
    label: "Group",
    ...init,
  };
}

export function makeObjectRef(
  init: { x: number; y: number; objectId: string; z: string } & Partial<ObjectRefElement>
): ObjectRefElement {
  return {
    id: newId(),
    type: "object",
    w: OBJECT_REF_DEFAULT_W,
    h: OBJECT_REF_DEFAULT_H,
    ...init,
  };
}

export function makeStroke(
  init: {
    x: number;
    y: number;
    w: number;
    h: number;
    points: number[];
    size: number;
    sim: boolean;
    z: string;
  } & Partial<StrokeElement>
): StrokeElement {
  return {
    id: newId(),
    type: "stroke",
    ...init,
  };
}
