import { getStroke } from "perfect-freehand";

/** Converts a closed outline polygon into a smooth SVG path (quadratic midpoints). */
function pathFromOutline(outline: number[][]): string {
  if (outline.length === 0) return "";
  const parts: (string | number)[] = ["M", outline[0][0], outline[0][1], "Q"];
  for (let i = 0; i < outline.length; i++) {
    const [x0, y0] = outline[i];
    const [x1, y1] = outline[(i + 1) % outline.length];
    parts.push(x0, y0, (x0 + x1) / 2, (y0 + y1) / 2);
  }
  parts.push("Z");
  return parts.join(" ");
}

/**
 * Builds an SVG path for a pen stroke.
 * @param points flat [x, y, pressure, ...] list
 * @param last   false while the stroke is still being drawn
 */
export function strokeOutlinePath(
  points: number[],
  size: number,
  simulatePressure: boolean,
  last = true
): string {
  const input: number[][] = [];
  for (let i = 0; i + 2 < points.length; i += 3) {
    input.push([points[i], points[i + 1], points[i + 2]]);
  }
  if (input.length === 0) return "";
  const outline = getStroke(input, {
    size,
    thinning: 0.55,
    smoothing: 0.55,
    streamline: 0.5,
    simulatePressure,
    last,
  });
  return pathFromOutline(outline);
}

/** Builds a Canvas 2D Path2D for a pen stroke (returns null when empty). */
export function strokePath2D(
  points: number[],
  size: number,
  simulatePressure: boolean,
  last = true
): Path2D | null {
  const d = strokeOutlinePath(points, size, simulatePressure, last);
  return d ? new Path2D(d) : null;
}

function round1(n: number): number {
  return Math.round(n * 10) / 10;
}

function round2(n: number): number {
  return Math.round(n * 100) / 100;
}

export interface NormalizedStroke {
  x: number;
  y: number;
  w: number;
  h: number;
  points: number[];
}

/**
 * Converts flat world-space [x, y, pressure, ...] points into a quantized,
 * origin-relative stroke with its padded bounding box.
 */
export function normalizeStrokePoints(worldPoints: number[], size: number): NormalizedStroke | null {
  const n = Math.floor(worldPoints.length / 3);
  if (n === 0) return null;

  let minX = Infinity;
  let minY = Infinity;
  let maxX = -Infinity;
  let maxY = -Infinity;

  for (let i = 0; i < n; i++) {
    const px = worldPoints[i * 3];
    const py = worldPoints[i * 3 + 1];
    if (px < minX) minX = px;
    if (py < minY) minY = py;
    if (px > maxX) maxX = px;
    if (py > maxY) maxY = py;
  }

  const pad = Math.max(4, size * 0.75 + 2);
  const x = round1(minX - pad);
  const y = round1(minY - pad);
  const w = round1(Math.max(pad * 2, maxX - minX + pad * 2));
  const h = round1(Math.max(pad * 2, maxY - minY + pad * 2));

  const points: number[] = [];
  for (let i = 0; i < n; i++) {
    const dx = round1(worldPoints[i * 3] - x);
    const dy = round1(worldPoints[i * 3 + 1] - y);
    const p = round2(Math.min(1, Math.max(0.05, worldPoints[i * 3 + 2])));
    points.push(dx, dy, p);
  }

  return { x, y, w, h, points };
}

export const PEN_SIZES = [2, 4, 8] as const;
export const DEFAULT_PEN_SIZE = 4;
