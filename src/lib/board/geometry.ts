export interface Rect {
  x: number;
  y: number;
  w: number;
  h: number;
}

export function rectsIntersect(a: Rect, b: Rect): boolean {
  return a.x < b.x + b.w && a.x + a.w > b.x && a.y < b.y + b.h && a.y + a.h > b.y;
}

/** True when `inner` lies completely inside `outer`. */
export function rectContains(outer: Rect, inner: Rect): boolean {
  return (
    inner.x >= outer.x &&
    inner.y >= outer.y &&
    inner.x + inner.w <= outer.x + outer.w &&
    inner.y + inner.h <= outer.y + outer.h
  );
}

export function unionRects(rects: Rect[]): Rect | null {
  if (rects.length === 0) return null;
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
  return { x: minX, y: minY, w: maxX - minX, h: maxY - minY };
}

export function rectFromPoints(x1: number, y1: number, x2: number, y2: number): Rect {
  return {
    x: Math.min(x1, x2),
    y: Math.min(y1, y2),
    w: Math.abs(x2 - x1),
    h: Math.abs(y2 - y1),
  };
}

export type ResizeHandle = "nw" | "ne" | "sw" | "se" | "e" | "w";

/** Distance from point p to the segment a-b. */
export function distToSegment(p: Point, a: Point, b: Point): number {
  const dx = b.x - a.x;
  const dy = b.y - a.y;
  const len2 = dx * dx + dy * dy;
  let t = len2 === 0 ? 0 : ((p.x - a.x) * dx + (p.y - a.y) * dy) / len2;
  t = Math.max(0, Math.min(1, t));
  return Math.hypot(p.x - (a.x + t * dx), p.y - (a.y + t * dy));
}

/**
 * True when `p` lies within `tol` of a stroke path. `points` is a flat
 * [dx, dy, pressure, ...] list relative to the origin (ox, oy).
 */
export function polylineHit(points: number[], ox: number, oy: number, p: Point, tol: number): boolean {
  const n = Math.floor(points.length / 3);
  if (n === 0) return false;
  if (n === 1) return Math.hypot(ox + points[0] - p.x, oy + points[1] - p.y) <= tol;
  for (let i = 0; i < n - 1; i++) {
    const a = { x: ox + points[i * 3], y: oy + points[i * 3 + 1] };
    const b = { x: ox + points[(i + 1) * 3], y: oy + points[(i + 1) * 3 + 1] };
    if (distToSegment(p, a, b) <= tol) return true;
  }
  return false;
}

export interface Point {
  x: number;
  y: number;
}

export type Side = "top" | "right" | "bottom" | "left";

export const SIDES: Side[] = ["top", "right", "bottom", "left"];

export function sideAnchor(r: Rect, side: Side): Point {
  switch (side) {
    case "top":
      return { x: r.x + r.w / 2, y: r.y };
    case "right":
      return { x: r.x + r.w, y: r.y + r.h / 2 };
    case "bottom":
      return { x: r.x + r.w / 2, y: r.y + r.h };
    case "left":
      return { x: r.x, y: r.y + r.h / 2 };
  }
}

/** Outward unit normal of a side. */
export function sideNormal(side: Side): Point {
  switch (side) {
    case "top":
      return { x: 0, y: -1 };
    case "right":
      return { x: 1, y: 0 };
    case "bottom":
      return { x: 0, y: 1 };
    case "left":
      return { x: -1, y: 0 };
  }
}

export function oppositeSide(side: Side): Side {
  switch (side) {
    case "top":
      return "bottom";
    case "right":
      return "left";
    case "bottom":
      return "top";
    case "left":
      return "right";
  }
}

/** The side of `r` whose midpoint is closest to `p`. */
export function nearestSide(r: Rect, p: Point): Side {
  let best: Side = "top";
  let bestDist = Infinity;
  for (const side of SIDES) {
    const a = sideAnchor(r, side);
    const d = Math.hypot(a.x - p.x, a.y - p.y);
    if (d < bestDist) {
      bestDist = d;
      best = side;
    }
  }
  return best;
}

export interface Curve {
  p0: Point;
  c1: Point;
  c2: Point;
  p1: Point;
}

/**
 * Cubic bezier between two anchors. Control points extend along each side's
 * outward normal; `toSide` may be null for a free (unattached) end.
 */
export function edgeCurve(p0: Point, fromSide: Side, p1: Point, toSide: Side | null): Curve {
  const dist = Math.hypot(p1.x - p0.x, p1.y - p0.y);
  const d = Math.min(220, Math.max(40, dist * 0.4));
  const n0 = sideNormal(fromSide);
  const c1 = { x: p0.x + n0.x * d, y: p0.y + n0.y * d };
  let c2: Point = { ...p1 };
  if (toSide) {
    const n1 = sideNormal(toSide);
    c2 = { x: p1.x + n1.x * d, y: p1.y + n1.y * d };
  }
  return { p0, c1, c2, p1 };
}

export function curveMidpoint(c: Curve): Point {
  return {
    x: (c.p0.x + 3 * c.c1.x + 3 * c.c2.x + c.p1.x) / 8,
    y: (c.p0.y + 3 * c.c1.y + 3 * c.c2.y + c.p1.y) / 8,
  };
}

/** Unit vector pointing along the curve at its end (used to orient the arrowhead). */
export function curveEndDirection(c: Curve): Point {
  let dx = c.p1.x - c.c2.x;
  let dy = c.p1.y - c.c2.y;
  if (Math.hypot(dx, dy) < 0.001) {
    dx = c.p1.x - c.c1.x;
    dy = c.p1.y - c.c1.y;
  }
  const len = Math.hypot(dx, dy) || 1;
  return { x: dx / len, y: dy / len };
}


/** Resizes `orig` by a world-space drag delta, never going below the minimum size. */
export function resizeRect(
  orig: Rect,
  handle: ResizeHandle,
  dx: number,
  dy: number,
  minW: number,
  minH: number
): Rect {
  let { x, y, w, h } = orig;
  if (handle.includes("e")) {
    w = Math.max(minW, orig.w + dx);
  } else if (handle.includes("w")) {
    const nw = Math.max(minW, orig.w - dx);
    x = orig.x + (orig.w - nw);
    w = nw;
  }
  if (handle.includes("s")) {
    h = Math.max(minH, orig.h + dy);
  } else if (handle.includes("n")) {
    const nh = Math.max(minH, orig.h - dy);
    y = orig.y + (orig.h - nh);
    h = nh;
  }
  return { x, y, w, h };
}
