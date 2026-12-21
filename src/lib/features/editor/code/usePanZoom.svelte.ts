export interface DiagramSize {
  width: number;
  height: number;
}

const ZOOM_MIN = 0.2;
const ZOOM_MAX = 4;
const ZOOM_STEP = 1.25;

/**
 * Pan / zoom state machine for the full-screen Mermaid editor:
 * fit-to-canvas scale, manual zoom, wheel zoom/pan, pointer panning and
 * double-click reset. `getDiagramSize` returns the current rendered diagram
 * dimensions (or null while nothing is rendered).
 */
export function createPanZoom(getDiagramSize: () => DiagramSize | null) {
  let zoomMode = $state<"fit" | "manual">("fit");
  let manualScale = $state(1);
  let panX = $state(0);
  let panY = $state(0);
  let isPanning = $state(false);

  let canvasW = $state(640);
  let canvasH = $state(480);

  let panDrag: {
    pointerId: number;
    startX: number;
    startY: number;
    origPanX: number;
    origPanY: number;
    moved: boolean;
  } | null = null;

  let fitScale = $derived.by(() => {
    const size = getDiagramSize();
    if (!size || size.width <= 0 || size.height <= 0) return 1;
    const availW = Math.max(120, canvasW - 56);
    const availH = Math.max(120, canvasH - 72);
    const raw = Math.min(availW / size.width, availH / size.height);
    return Math.min(1.15, Math.max(ZOOM_MIN, raw));
  });

  let activeScale = $derived(zoomMode === "fit" ? fitScale : manualScale);
  let zoomPercent = $derived(Math.round(activeScale * 100));
  let isTransformed = $derived(
    zoomMode === "manual" || panX !== 0 || panY !== 0
  );

  function resetView() {
    zoomMode = "fit";
    manualScale = 1;
    panX = 0;
    panY = 0;
  }

  function zoomIn() {
    const base = zoomMode === "fit" ? fitScale : manualScale;
    zoomMode = "manual";
    manualScale = Math.min(ZOOM_MAX, base * ZOOM_STEP);
  }

  function zoomOut() {
    const base = zoomMode === "fit" ? fitScale : manualScale;
    zoomMode = "manual";
    manualScale = Math.max(ZOOM_MIN, base / ZOOM_STEP);
  }

  function toggleFitOr100() {
    if (zoomMode === "fit") {
      zoomMode = "manual";
      manualScale = 1;
      panX = 0;
      panY = 0;
    } else {
      resetView();
    }
  }

  /** Svelte action: tracks the canvas element size with a ResizeObserver. */
  function observeCanvas(el: HTMLDivElement) {
    let observer: ResizeObserver | null = null;
    const updateSize = () => {
      const rect = el.getBoundingClientRect();
      if (rect.width > 0) canvasW = rect.width;
      if (rect.height > 0) canvasH = rect.height;
    };
    updateSize();
    observer = new ResizeObserver(updateSize);
    observer.observe(el);
    return {
      destroy() {
        observer?.disconnect();
        observer = null;
      },
    };
  }

  /** Svelte action: ctrl/cmd + wheel zooms, plain wheel pans when zoomed manually. */
  function attachWheel(el: HTMLDivElement) {
    const handler = (e: WheelEvent) => {
      if (!getDiagramSize()) return;
      if (e.ctrlKey || e.metaKey) {
        e.preventDefault();
        const factor = e.deltaY < 0 ? 1.12 : 1 / 1.12;
        const base = zoomMode === "fit" ? fitScale : manualScale;
        const next = Math.min(ZOOM_MAX, Math.max(ZOOM_MIN, base * factor));
        zoomMode = "manual";
        manualScale = next;
      } else if (zoomMode === "manual") {
        e.preventDefault();
        panX -= e.deltaX;
        panY -= e.deltaY;
      }
    };
    el.addEventListener("wheel", handler, { passive: false });
    return {
      destroy() {
        el.removeEventListener("wheel", handler);
      },
    };
  }

  function onPointerDown(e: PointerEvent) {
    if (e.button !== 0 || !getDiagramSize()) return;
    const target = e.target as HTMLElement | null;
    if (target?.closest("button")) return;
    const el = e.currentTarget as HTMLDivElement;
    el.setPointerCapture(e.pointerId);
    panDrag = {
      pointerId: e.pointerId,
      startX: e.clientX,
      startY: e.clientY,
      origPanX: panX,
      origPanY: panY,
      moved: false,
    };
    isPanning = true;
  }

  function onPointerMove(e: PointerEvent) {
    if (!panDrag || panDrag.pointerId !== e.pointerId) return;
    const dx = e.clientX - panDrag.startX;
    const dy = e.clientY - panDrag.startY;
    if (!panDrag.moved && Math.hypot(dx, dy) < 2) return;
    if (!panDrag.moved) {
      panDrag.moved = true;
      if (zoomMode === "fit") {
        manualScale = fitScale;
        zoomMode = "manual";
      }
    }
    panX = panDrag.origPanX + dx;
    panY = panDrag.origPanY + dy;
  }

  function onPointerUp(e: PointerEvent) {
    if (!panDrag || panDrag.pointerId !== e.pointerId) return;
    const el = e.currentTarget as HTMLDivElement;
    if (el.hasPointerCapture(e.pointerId)) {
      el.releasePointerCapture(e.pointerId);
    }
    panDrag = null;
    isPanning = false;
  }

  return {
    get zoomMode() {
      return zoomMode;
    },
    get activeScale() {
      return activeScale;
    },
    get zoomPercent() {
      return zoomPercent;
    },
    get isTransformed() {
      return isTransformed;
    },
    get panX() {
      return panX;
    },
    get panY() {
      return panY;
    },
    get isPanning() {
      return isPanning;
    },
    observeCanvas,
    attachWheel,
    onPointerDown,
    onPointerMove,
    onPointerUp,
    resetView,
    zoomIn,
    zoomOut,
    toggleFitOr100,
  };
}

export type PanZoomApi = ReturnType<typeof createPanZoom>;
