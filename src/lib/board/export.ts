import { parseBlockPlainText } from "$lib/domain/markdown";
import {
  type ObjectDetail,
  type ObjectSummary,
  type ObjectType,
} from "$lib/domain/types";
import {
  colorById,
  inkColor,
  isCard,
  isEdge,
  isGroup,
  isObjectRef,
  isRectElement,
  isStroke,
  rectOf,
  type CardElement,
  type EdgeElement,
  type GroupElement,
  type ObjectRefElement,
  type StrokeElement,
} from "./elements";
import { curveEndDirection, curveMidpoint, edgeCurve, sideAnchor, unionRects } from "./geometry";
import { strokePath2D } from "./stroke";
import type { BoardDoc } from "./types";
import { compareZ } from "./zindex";

function roundRect(
  ctx: CanvasRenderingContext2D,
  x: number,
  y: number,
  w: number,
  h: number,
  r: number
) {
  const rad = Math.min(r, w / 2, h / 2);
  ctx.beginPath();
  ctx.moveTo(x + rad, y);
  ctx.arcTo(x + w, y, x + w, y + h, rad);
  ctx.arcTo(x + w, y + h, x, y + h, rad);
  ctx.arcTo(x, y + h, x, y, rad);
  ctx.arcTo(x, y, x + w, y, rad);
  ctx.closePath();
}

function drawWrappedText(
  ctx: CanvasRenderingContext2D,
  text: string,
  x: number,
  y: number,
  maxWidth: number,
  maxHeight: number,
  lineHeight: number,
  align: "left" | "center" | "right"
) {
  const lines = text.split("\n");
  let cy = y;
  ctx.textAlign = align;
  ctx.textBaseline = "top";
  const tx = align === "center" ? x + maxWidth / 2 : align === "right" ? x + maxWidth : x;

  for (const rawLine of lines) {
    const words = rawLine.split(/\s+/);
    let current = "";
    for (const word of words) {
      const test = current ? `${current} ${word}` : word;
      if (ctx.measureText(test).width > maxWidth && current) {
        if (cy + lineHeight > y + maxHeight) return;
        ctx.fillText(current, tx, cy);
        cy += lineHeight;
        current = word;
      } else {
        current = test;
      }
    }
    if (cy + lineHeight > y + maxHeight) return;
    ctx.fillText(current, tx, cy);
    cy += lineHeight;
  }
}

export interface ExportPngOptions {
  doc: BoardDoc;
  objectsById: Map<string, ObjectSummary>;
  typesById: Map<string, ObjectType>;
  objectDetailsById?: Map<string, ObjectDetail>;
  title?: string;
}

/** Renders the entire board content to a crisp 2x PNG Blob. */
export async function renderBoardToPngBlob(opts: ExportPngOptions): Promise<Blob | null> {
  const all = Object.values(opts.doc.elements);
  const rects = all.filter(isRectElement).map(rectOf);
  const bounds = unionRects(rects) ?? { x: 0, y: 0, w: 800, h: 500 };

  const pad = 56;
  const scale = 2;
  const worldW = Math.max(200, Math.ceil(bounds.w + pad * 2));
  const worldH = Math.max(150, Math.ceil(bounds.h + pad * 2));
  // Guard against absurdly huge exports.
  const maxDim = 4096;
  const fit = Math.min(1, maxDim / Math.max(worldW * scale, worldH * scale));
  const effectiveScale = scale * fit;

  const canvas = document.createElement("canvas");
  canvas.width = Math.max(1, Math.round(worldW * effectiveScale));
  canvas.height = Math.max(1, Math.round(worldH * effectiveScale));
  const ctx = canvas.getContext("2d");
  if (!ctx) return null;

  ctx.scale(effectiveScale, effectiveScale);

  // Background + subtle dot grid.
  ctx.fillStyle = "#171717";
  ctx.fillRect(0, 0, worldW, worldH);
  ctx.fillStyle = "rgba(255,255,255,0.09)";
  for (let gx = 24; gx < worldW; gx += 24) {
    for (let gy = 24; gy < worldH; gy += 24) {
      ctx.beginPath();
      ctx.arc(gx, gy, 1, 0, Math.PI * 2);
      ctx.fill();
    }
  }

  ctx.translate(-bounds.x + pad, -bounds.y + pad);

  const groups = all.filter(isGroup).sort((a, b) => compareZ(a.z, b.z)) as GroupElement[];
  const edges = all.filter(isEdge).sort((a, b) => compareZ(a.z, b.z)) as EdgeElement[];
  const cards = all.filter(isCard).sort((a, b) => compareZ(a.z, b.z)) as CardElement[];
  const objRefs = all.filter(isObjectRef).sort((a, b) => compareZ(a.z, b.z)) as ObjectRefElement[];
  const strokes = all.filter(isStroke).sort((a, b) => compareZ(a.z, b.z)) as StrokeElement[];

  // 1. Groups
  for (const g of groups) {
    const c = colorById(g.color);
    ctx.save();
    roundRect(ctx, g.x, g.y, g.w, g.h, 12);
    ctx.fillStyle = c.fill;
    ctx.globalAlpha = 0.45;
    ctx.fill();
    ctx.globalAlpha = 1;
    ctx.strokeStyle = c.border;
    ctx.lineWidth = 1.5;
    ctx.setLineDash([6, 4]);
    ctx.stroke();
    ctx.setLineDash([]);
    ctx.fillStyle = "#9b9b9b";
    ctx.font = '600 12.5px "Inter", "Segoe UI", system-ui, sans-serif';
    ctx.textBaseline = "bottom";
    ctx.textAlign = "left";
    ctx.fillText(g.label, g.x + 2, g.y - 6, g.w);
    ctx.restore();
  }

  // 2. Edges
  for (const edge of edges) {
    const a = opts.doc.elements[edge.from.id];
    const b = opts.doc.elements[edge.to.id];
    if (!a || !b || !isRectElement(a) || !isRectElement(b)) continue;
    const curve = edgeCurve(
      sideAnchor(rectOf(a), edge.from.side),
      edge.from.side,
      sideAnchor(rectOf(b), edge.to.side),
      edge.to.side
    );
    const u = curveEndDirection(curve);
    const v = { x: -u.y, y: u.x };
    const s = 12;
    const base = { x: curve.p1.x - u.x * s, y: curve.p1.y - u.y * s };
    const strokeCol =
      edge.color && edge.color !== "default" ? colorById(edge.color).border : "#8b8b8b";

    ctx.save();
    ctx.strokeStyle = strokeCol;
    ctx.lineWidth = 2;
    ctx.lineCap = "round";
    ctx.beginPath();
    ctx.moveTo(curve.p0.x, curve.p0.y);
    ctx.bezierCurveTo(curve.c1.x, curve.c1.y, curve.c2.x, curve.c2.y, base.x, base.y);
    ctx.stroke();

    ctx.fillStyle = strokeCol;
    ctx.beginPath();
    ctx.moveTo(curve.p1.x, curve.p1.y);
    ctx.lineTo(base.x + v.x * s * 0.45, base.y + v.y * s * 0.45);
    ctx.lineTo(base.x - v.x * s * 0.45, base.y - v.y * s * 0.45);
    ctx.closePath();
    ctx.fill();

    if (edge.label) {
      const mid = curveMidpoint(curve);
      ctx.font = '500 12px "Inter", "Segoe UI", system-ui, sans-serif';
      const tw = ctx.measureText(edge.label).width;
      roundRect(ctx, mid.x - tw / 2 - 8, mid.y - 11, tw + 16, 22, 11);
      ctx.fillStyle = "#222222";
      ctx.fill();
      ctx.strokeStyle = "rgba(255,255,255,0.14)";
      ctx.lineWidth = 1;
      ctx.stroke();
      ctx.fillStyle = "#ececec";
      ctx.textAlign = "center";
      ctx.textBaseline = "middle";
      ctx.fillText(edge.label, mid.x, mid.y);
    }
    ctx.restore();
  }

  // 3. Text cards
  for (const card of cards) {
    const c = colorById(card.color);
    const variant = card.variant ?? "filled";
    const fontSize = card.textSize === "lg" ? 18 : card.textSize === "sm" ? 12 : 13.5;
    const align = card.align ?? "left";

    ctx.save();
    if (card.label) {
      ctx.fillStyle = "#8e8e93";
      ctx.font = '500 12px "Inter", "Segoe UI", system-ui, sans-serif';
      ctx.textBaseline = "bottom";
      ctx.textAlign = "left";
      ctx.fillText(card.label, card.x, card.y - 6, card.w);
    }
    if (variant !== "text") {
      roundRect(ctx, card.x, card.y, card.w, card.h, variant === "sticky" ? 6 : 10);
      ctx.fillStyle =
        variant === "sticky" ? c.stickyFill : variant === "outline" ? "#1a1a1a" : c.fill;
      ctx.fill();
      ctx.strokeStyle = variant === "sticky" ? "rgba(0,0,0,0.08)" : c.border;
      ctx.lineWidth = 1.5;
      ctx.stroke();
      if (variant === "outline") {
        ctx.fillStyle = c.border;
        ctx.fillRect(card.x, card.y + 4, 3.5, card.h - 8);
      }
    }
    ctx.fillStyle = variant === "sticky" ? c.stickyText : "#ececec";
    ctx.font = `400 ${fontSize}px "Inter", "Segoe UI", system-ui, sans-serif`;
    if (card.text) {
      drawWrappedText(
        ctx,
        card.text,
        card.x + 12,
        card.y + 12,
        card.w - 24,
        card.h - 24,
        fontSize * 1.45,
        align
      );
    }
    ctx.restore();
  }

  // 4. Embedded object cards
  for (const ref of objRefs) {
    const obj = opts.objectsById.get(ref.objectId);
    const objType = obj ? opts.typesById.get(obj.type_id) : undefined;
    const c = colorById(ref.color);
    const accent = ref.color && ref.color !== "default" ? c.border : "#60a5fa";

    ctx.save();
    const extTitle = obj ? obj.title.trim() || "Untitled" : "Missing object";
    ctx.fillStyle = "#8e8e93";
    ctx.font = '500 12px "Inter", "Segoe UI", system-ui, sans-serif';
    ctx.textBaseline = "bottom";
    ctx.textAlign = "left";
    ctx.fillText(extTitle, ref.x, ref.y - 6, ref.w);

    roundRect(ctx, ref.x, ref.y, ref.w, ref.h, 10);
    ctx.fillStyle = ref.color && ref.color !== "default" ? c.fill : "#1a1a1a";
    ctx.fill();
    ctx.strokeStyle = ref.color && ref.color !== "default" ? c.border : "rgba(255,255,255,0.14)";
    ctx.lineWidth = 1.5;
    ctx.stroke();
    ctx.fillStyle = accent;
    ctx.fillRect(ref.x, ref.y + 4, 3.5, ref.h - 8);

    ctx.fillStyle = "#d4d4d8";
    ctx.font = '600 11px "Inter", "Segoe UI", system-ui, sans-serif';
    ctx.textBaseline = "top";
    ctx.textAlign = "left";
    ctx.fillText(obj ? objType?.name ?? "Object" : "Missing object", ref.x + 12, ref.y + 8);

    // Subtle divider under compact header strip.
    ctx.strokeStyle = "rgba(255,255,255,0.08)";
    ctx.lineWidth = 1;
    ctx.beginPath();
    ctx.moveTo(ref.x + 3.5, ref.y + 26);
    ctx.lineTo(ref.x + ref.w, ref.y + 26);
    ctx.stroke();

    const detail = opts.objectDetailsById?.get(ref.objectId);
    const bodyText =
      !obj
        ? "Archived or deleted"
        : detail && detail.blocks.length > 0
          ? [...detail.blocks]
              .sort((a, b) => a.position - b.position)
              .map((b) => parseBlockPlainText(b.content_json).trim())
              .filter(Boolean)
              .slice(0, 10)
              .join("\n")
          : `Linked ${objType?.name?.toLowerCase() ?? "object"}`;

    ctx.fillStyle = obj ? "rgba(236,236,236,0.85)" : "#666666";
    ctx.font = '400 12px "Inter", "Segoe UI", system-ui, sans-serif';
    if (ref.h > 44) {
      drawWrappedText(
        ctx,
        bodyText,
        ref.x + 12,
        ref.y + 34,
        ref.w - 24,
        ref.h - 44,
        17,
        "left"
      );
    }
    ctx.restore();
  }

  // 5. Freehand strokes
  for (const s of strokes) {
    const path = strokePath2D(s.points, s.size, s.sim, true);
    if (!path) continue;
    ctx.save();
    ctx.translate(s.x, s.y);
    ctx.fillStyle = inkColor(s.color);
    ctx.fill(path);
    ctx.restore();
  }

  return await new Promise<Blob | null>((resolve) => canvas.toBlob(resolve, "image/png"));
}

export function downloadBlob(blob: Blob, filename: string) {
  const url = URL.createObjectURL(blob);
  const a = document.createElement("a");
  a.href = url;
  a.download = filename;
  document.body.appendChild(a);
  a.click();
  a.remove();
  setTimeout(() => URL.revokeObjectURL(url), 1000);
}

export function safeFileName(raw: string | undefined, fallback = "board"): string {
  const cleaned = (raw ?? "")
    .trim()
    .toLowerCase()
    .replace(/[^a-z0-9-_]+/g, "-")
    .replace(/^-+|-+$/g, "");
  return cleaned || fallback;
}
