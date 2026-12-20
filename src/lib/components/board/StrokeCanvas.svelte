<script lang="ts">
  import { onMount } from "svelte";
  import { inkColor, type BoardColorId, type StrokeElement } from "$lib/board/elements";
  import { rectsIntersect, type Rect } from "$lib/board/geometry";
  import { strokePath2D } from "$lib/board/stroke";
  import type { Viewport } from "$lib/board/types";

  interface Props {
    strokes: StrokeElement[];
    viewport: Viewport;
    preview: Record<string, Rect>;
    selectionSet: Set<string>;
    erasingSet: Set<string>;
    livePoints: number[];
    liveColor: BoardColorId;
    liveSize: number;
    liveSim: boolean;
  }

  let {
    strokes,
    viewport,
    preview,
    selectionSet,
    erasingSet,
    livePoints,
    liveColor,
    liveSize,
    liveSim,
  }: Props = $props();

  let canvas = $state<HTMLCanvasElement | null>(null);
  let width = $state(0);
  let height = $state(0);
  let dpr = $state(1);

  interface CachedPath {
    points: number[];
    size: number;
    sim: boolean;
    path: Path2D;
  }
  const pathCache = new Map<string, CachedPath>();

  function getCachedPath(el: StrokeElement): Path2D | null {
    const existing = pathCache.get(el.id);
    if (
      existing &&
      existing.points === el.points &&
      existing.size === el.size &&
      existing.sim === el.sim
    ) {
      return existing.path;
    }
    const path = strokePath2D(el.points, el.size, el.sim, true);
    if (!path) return null;
    pathCache.set(el.id, { points: el.points, size: el.size, sim: el.sim, path });
    return path;
  }

  onMount(() => {
    if (!canvas) return;
    const updateSize = () => {
      if (!canvas) return;
      const rect = canvas.getBoundingClientRect();
      width = Math.max(0, Math.round(rect.width));
      height = Math.max(0, Math.round(rect.height));
      dpr = Math.min(3, window.devicePixelRatio || 1);
    };
    updateSize();
    const ro = new ResizeObserver(updateSize);
    ro.observe(canvas);
    return () => {
      ro.disconnect();
      pathCache.clear();
    };
  });

  $effect(() => {
    const el = canvas;
    if (!el || width === 0 || height === 0) return;

    const targetW = Math.round(width * dpr);
    const targetH = Math.round(height * dpr);
    if (el.width !== targetW || el.height !== targetH) {
      el.width = targetW;
      el.height = targetH;
    }

    const ctx = el.getContext("2d");
    if (!ctx) return;

    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    ctx.clearRect(0, 0, width, height);

    ctx.translate(viewport.x, viewport.y);
    ctx.scale(viewport.zoom, viewport.zoom);

    const viewRect: Rect = {
      x: -viewport.x / viewport.zoom - 16,
      y: -viewport.y / viewport.zoom - 16,
      w: width / viewport.zoom + 32,
      h: height / viewport.zoom + 32,
    };

    const activeIds = new Set<string>();
    const inv = 1 / viewport.zoom;

    for (const s of strokes) {
      activeIds.add(s.id);
      const pv = preview[s.id];
      const rx = pv ? pv.x : s.x;
      const ry = pv ? pv.y : s.y;
      const rw = pv ? pv.w : s.w;
      const rh = pv ? pv.h : s.h;

      if (!rectsIntersect({ x: rx, y: ry, w: rw, h: rh }, viewRect)) {
        continue;
      }

      const path = getCachedPath(s);
      if (!path) continue;

      const isErasing = erasingSet.has(s.id);
      const isSelected = selectionSet.has(s.id);

      ctx.save();
      if (isErasing) ctx.globalAlpha = 0.25;
      ctx.translate(rx, ry);
      if (isSelected) {
        ctx.save();
        ctx.strokeStyle = "rgba(59, 130, 246, 0.45)";
        ctx.lineWidth = 4 * inv;
        ctx.lineJoin = "round";
        ctx.stroke(path);
        ctx.restore();
      }
      ctx.fillStyle = inkColor(s.color);
      ctx.fill(path);
      ctx.restore();

      if (isSelected && !isErasing) {
        ctx.save();
        ctx.strokeStyle = "#3b82f6";
        ctx.lineWidth = 1.5 * inv;
        ctx.setLineDash([4 * inv, 3 * inv]);
        ctx.strokeRect(rx, ry, rw, rh);
        ctx.restore();
      }
    }

    // Prune deleted strokes from the Path2D cache.
    if (pathCache.size > activeIds.size) {
      for (const id of pathCache.keys()) {
        if (!activeIds.has(id)) pathCache.delete(id);
      }
    }

    // Live in-progress stroke.
    if (livePoints.length >= 3) {
      const livePath = strokePath2D(livePoints, liveSize, liveSim, false);
      if (livePath) {
        ctx.fillStyle = inkColor(liveColor);
        ctx.fill(livePath);
      }
    }
  });
</script>

<canvas class="stroke-canvas" bind:this={canvas} aria-hidden="true"></canvas>

<style>
  .stroke-canvas {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    pointer-events: none;
  }
</style>
