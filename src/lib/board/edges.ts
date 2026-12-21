import {
  colorById,
  isRectElement,
  rectOf,
  type EdgeElement,
  type RectElement,
} from "./elements";
import {
  curveEndDirection,
  curveMidpoint,
  edgeCurve,
  sideAnchor,
  type Curve,
  type Point,
  type Rect,
} from "./geometry";
import type { BoardElement } from "./types";

/** Stroke color for an edge (fixed grey for "default"). */
export function edgeStroke(color: unknown): string {
  return color && color !== "default" ? colorById(color).border : "#8b8b8b";
}

export interface EdgeShape {
  /** SVG path for the curve (stopping at the arrow base). */
  d: string;
  /** Triangle points for the arrowhead. */
  arrow: string;
  /** Curve midpoint in world space (used for labels). */
  mid: Point;
}

/** Converts a cubic bezier into SVG path + arrowhead geometry at the given zoom. */
export function curveShape(c: Curve, zoom: number): EdgeShape {
  const s = 12 / zoom;
  const u = curveEndDirection(c);
  const v = { x: -u.y, y: u.x };
  const base = { x: c.p1.x - u.x * s, y: c.p1.y - u.y * s };
  const w = s * 0.45;
  return {
    d: `M ${c.p0.x} ${c.p0.y} C ${c.c1.x} ${c.c1.y}, ${c.c2.x} ${c.c2.y}, ${base.x} ${base.y}`,
    arrow: `${c.p1.x},${c.p1.y} ${base.x + v.x * w},${base.y + v.y * w} ${base.x - v.x * w},${base.y - v.y * w}`,
    mid: curveMidpoint(c),
  };
}

/**
 * Geometry of an edge, or null when an endpoint no longer exists.
 * `rectFor` lets callers substitute live drag/resize preview rectangles.
 */
export function edgeGeometry(
  elements: Record<string, BoardElement>,
  el: EdgeElement,
  zoom: number,
  rectFor: (el: RectElement) => Rect = rectOf
): EdgeShape | null {
  const a = elements[el.from.id];
  const b = elements[el.to.id];
  if (!a || !b || !isRectElement(a) || !isRectElement(b)) return null;
  return curveShape(
    edgeCurve(
      sideAnchor(rectFor(a), el.from.side),
      el.from.side,
      sideAnchor(rectFor(b), el.to.side),
      el.to.side
    ),
    zoom
  );
}
