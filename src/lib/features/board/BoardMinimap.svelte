<script lang="ts">
  import { colorById, isGroup, isObjectRef, isStroke, rectOf, type RectElement } from "$lib/board/elements";
  import { unionRects, type Rect } from "$lib/board/geometry";
  import type { Viewport } from "$lib/board/types";

  interface Props {
    elements: RectElement[];
    viewport: Viewport;
    surfaceW: number;
    surfaceH: number;
    onJumpTo: (worldX: number, worldY: number) => void;
  }

  let { elements, viewport, surfaceW, surfaceH, onJumpTo }: Props = $props();

  const MAP_W = 168;
  const MAP_H = 112;
  const PAD = 16;

  let dragging = false;
  let svgEl = $state<SVGSVGElement | null>(null);

  const viewWorld = $derived<Rect>({
    x: -viewport.x / viewport.zoom,
    y: -viewport.y / viewport.zoom,
    w: surfaceW / viewport.zoom,
    h: surfaceH / viewport.zoom,
  });

  const bounds = $derived.by(() => {
    const rects = elements.map(rectOf);
    rects.push(viewWorld);
    const u = unionRects(rects) ?? { x: -400, y: -300, w: 800, h: 600 };
    return {
      x: u.x - PAD * 4,
      y: u.y - PAD * 4,
      w: Math.max(100, u.w + PAD * 8),
      h: Math.max(100, u.h + PAD * 8),
    };
  });

  const mapScale = $derived(Math.min(MAP_W / bounds.w, MAP_H / bounds.h));
  const offsetX = $derived((MAP_W - bounds.w * mapScale) / 2);
  const offsetY = $derived((MAP_H - bounds.h * mapScale) / 2);

  function toMap(r: Rect) {
    return {
      x: offsetX + (r.x - bounds.x) * mapScale,
      y: offsetY + (r.y - bounds.y) * mapScale,
      w: Math.max(2, r.w * mapScale),
      h: Math.max(2, r.h * mapScale),
    };
  }

  function jumpAtEvent(e: PointerEvent) {
    if (!svgEl) return;
    const rect = svgEl.getBoundingClientRect();
    const mx = e.clientX - rect.left;
    const my = e.clientY - rect.top;
    const wx = bounds.x + (mx - offsetX) / mapScale;
    const wy = bounds.y + (my - offsetY) / mapScale;
    onJumpTo(wx, wy);
  }

  function onPointerDown(e: PointerEvent) {
    e.stopPropagation();
    e.preventDefault();
    dragging = true;
    svgEl?.setPointerCapture(e.pointerId);
    jumpAtEvent(e);
  }

  function onPointerMove(e: PointerEvent) {
    if (!dragging) return;
    e.stopPropagation();
    jumpAtEvent(e);
  }

  function onPointerUp(e: PointerEvent) {
    if (!dragging) return;
    dragging = false;
    if (svgEl?.hasPointerCapture(e.pointerId)) {
      svgEl.releasePointerCapture(e.pointerId);
    }
  }

  const vpRect = $derived(toMap(viewWorld));
</script>

<div class="minimap" aria-label="Board minimap">
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <svg
    bind:this={svgEl}
    width={MAP_W}
    height={MAP_H}
    onpointerdown={onPointerDown}
    onpointermove={onPointerMove}
    onpointerup={onPointerUp}
    onpointercancel={onPointerUp}
  >
    {#each elements as el (el.id)}
      {@const mr = toMap(rectOf(el))}
      {@const c = colorById(el.color)}
      {#if isGroup(el)}
        <rect
          x={mr.x}
          y={mr.y}
          width={mr.w}
          height={mr.h}
          rx="2"
          fill={c.fill}
          fill-opacity="0.35"
          stroke={c.border}
          stroke-width="0.8"
          stroke-dasharray="2 1.5"
        />
      {:else if isStroke(el)}
        <rect
          x={mr.x}
          y={mr.y}
          width={mr.w}
          height={mr.h}
          rx="1"
          fill={el.color && el.color !== "default" ? c.border : "#d4d4d8"}
          fill-opacity="0.55"
        />
      {:else if isObjectRef(el)}
        <rect
          x={mr.x}
          y={mr.y}
          width={mr.w}
          height={mr.h}
          rx="2"
          fill="#60a5fa"
          fill-opacity="0.55"
        />
      {:else}
        <rect
          x={mr.x}
          y={mr.y}
          width={mr.w}
          height={mr.h}
          rx="1.5"
          fill={el.color && el.color !== "default" ? c.swatch : "#52525b"}
        />
      {/if}
    {/each}
    <rect
      class="vp-box"
      x={vpRect.x}
      y={vpRect.y}
      width={vpRect.w}
      height={vpRect.h}
      rx="2"
    />
  </svg>
</div>

<style>
  .minimap {
    position: absolute;
    left: 14px;
    bottom: 14px;
    padding: 4px;
    border-radius: var(--radius-md);
    border: 1px solid var(--border-strong);
    background: rgba(24, 24, 24, 0.92);
    backdrop-filter: blur(8px);
    box-shadow: 0 8px 24px rgba(0, 0, 0, 0.4);
    z-index: 5;
  }

  svg {
    display: block;
    cursor: crosshair;
    border-radius: 5px;
    background: var(--bg-rail);
  }

  .vp-box {
    fill: rgba(59, 130, 246, 0.12);
    stroke: var(--accent-blue);
    stroke-width: 1.4;
  }
</style>
