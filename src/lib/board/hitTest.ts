import {
  GROUP_HEADER_H,
  isGroup,
  rectOf,
  type RectElement,
  type StrokeElement,
} from "./elements";
import {
  polylineHit,
  rectContains,
  rectsIntersect,
  type Point,
  type Rect,
} from "./geometry";

/**
 * Marquee hit-test. Groups are only selected when the marquee fully contains
 * them or crosses their header/border, so dragging inside a group selects its
 * children instead.
 */
export function marqueeHitsElement(box: Rect, el: RectElement): boolean {
  const r = rectOf(el);
  if (!isGroup(el)) return rectsIntersect(box, r);
  if (rectContains(box, r)) return true;
  const header: Rect = {
    x: r.x,
    y: r.y - GROUP_HEADER_H,
    w: Math.min(r.w, 220),
    h: GROUP_HEADER_H,
  };
  if (rectsIntersect(box, header)) return true;
  return rectsIntersect(box, r) && !rectContains(r, box);
}

/** Topmost stroke hit by world point `p` (tolerance scales with zoom and stroke size). */
export function findStrokeAtPoint(
  strokes: StrokeElement[],
  p: Point,
  zoom: number,
  extraTol = 0
): StrokeElement | null {
  // Walk top-to-bottom so the topmost visible ink wins.
  for (let i = strokes.length - 1; i >= 0; i--) {
    const s = strokes[i];
    const tol = Math.max(8 / zoom, s.size * 0.6) + extraTol;
    if (
      p.x < s.x - tol ||
      p.x > s.x + s.w + tol ||
      p.y < s.y - tol ||
      p.y > s.y + s.h + tol
    ) {
      continue;
    }
    if (polylineHit(s.points, s.x, s.y, p, tol)) return s;
  }
  return null;
}

/** Pen pressure for a pointer event: real stylus pressure, otherwise simulated 0.5. */
export function pointerPressure(pointerType: string, pressure: number): number {
  if (pointerType === "pen") {
    return pressure > 0 ? Math.min(1, pressure) : 0.5;
  }
  return 0.5;
}
