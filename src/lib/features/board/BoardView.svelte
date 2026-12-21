<script lang="ts">
  import { onDestroy, onMount } from "svelte";
  import { getBoard, saveBoard } from "$lib/api/boards";
  import { getObjectDetail } from "$lib/api/objects";
  import { typeColorForKey } from "$lib/domain/catalog";
  import {
    type ObjectDetail,
    type ObjectSummary,
    type ObjectType,
  } from "$lib/domain/types";
  import Icon from "$lib/shared/Icon.svelte";
  import { BoardStore } from "$lib/board/store.svelte";
  import type { BoardOp } from "$lib/board/ops";
  import {
    BOARD_SCHEMA_VERSION,
    MAX_ZOOM,
    MIN_ZOOM,
    clampZoom,
    parseBoardDoc,
    type BoardDoc,
    type BoardElement,
  } from "$lib/board/types";
  import {
    BOARD_COLORS,
    CARD_MIN_H,
    CARD_MIN_W,
    GROUP_HEADER_H,
    GROUP_MIN_H,
    GROUP_MIN_W,
    GROUP_PADDING,
    colorById,
    CARD_DEFAULT_H,
    CARD_DEFAULT_W,
    OBJECT_REF_DEFAULT_H,
    OBJECT_REF_DEFAULT_W,
    isCard,
    isEdge,
    isGroup,
    isObjectRef,
    isRectElement,
    isStroke,
    inkColor,
    makeCard,
    makeEdge,
    makeGroup,
    makeObjectRef,
    makeStroke,
    newId,
    rectOf,
    type BoardColorId,
    type CardAlign,
    type CardElement,
    type CardTextSize,
    type CardVariant,
    type EdgeElement,
    type GroupElement,
    type ObjectRefElement,
    type RectElement,
    type StrokeElement,
  } from "$lib/board/elements";
  import {
    SIDES,
    curveEndDirection,
    curveMidpoint,
    edgeCurve,
    nearestSide,
    oppositeSide,
    polylineHit,
    sideAnchor,
    type Curve,
    type Point,
    type Side,
    rectContains,
    rectFromPoints,
    rectsIntersect,
    resizeRect,
    unionRects,
    type Rect,
    type ResizeHandle,
  } from "$lib/board/geometry";
  import { compareZ, zBetween } from "$lib/board/zindex";
  import { DEFAULT_PEN_SIZE, PEN_SIZES, normalizeStrokePoints } from "$lib/board/stroke";
  import StrokeCanvas from "$lib/features/board/StrokeCanvas.svelte";
  import BoardCard from "$lib/features/board/BoardCard.svelte";
  import BoardObjectCard from "$lib/features/board/BoardObjectCard.svelte";
  import BoardMinimap from "$lib/features/board/BoardMinimap.svelte";
  import { buildPastedElements, copyBoardElements } from "$lib/board/clipboard";
  import { downloadBlob, renderBoardToPngBlob, safeFileName } from "$lib/board/export";
  import { edgeGeometry, edgeStroke, curveShape } from "$lib/board/edges";
  import { edgeMidpoint, findBoardMatches } from "$lib/board/search";
  import { findStrokeAtPoint, marqueeHitsElement, pointerPressure } from "$lib/board/hitTest";
  import { focusField } from "$lib/board/actions";
  import type { BoardTool } from "$lib/board/types";
  import BoardCardMenu from "$lib/features/board/BoardCardMenu.svelte";
  import BoardControls from "$lib/features/board/BoardControls.svelte";
  import BoardFindBar from "$lib/features/board/BoardFindBar.svelte";
  import BoardLinkPicker from "$lib/features/board/BoardLinkPicker.svelte";
  import BoardMoreMenu from "$lib/features/board/BoardMoreMenu.svelte";
  import BoardObjectMenu from "$lib/features/board/BoardObjectMenu.svelte";
  import BoardPenPanel from "$lib/features/board/BoardPenPanel.svelte";
  import BoardSelectionPanel from "$lib/features/board/BoardSelectionPanel.svelte";
  import BoardToolbar from "$lib/features/board/BoardToolbar.svelte";
  import "$lib/board/board-chrome.css";

  const OBJECT_DND_MIME = "text/x-karsabase-object-id";

  interface Props {
    objectId: string;
    boardTitle?: string;
    allObjects?: ObjectSummary[];
    objectTypes?: ObjectType[];
    onOpenObject?: (objectId: string) => void;
    onPromoteCard?: (card: CardElement) => Promise<ObjectSummary | null>;
    onSaveStart?: () => void;
    onSaveEnd?: (ok: boolean, error?: unknown) => void;
  }

  let {
    objectId,
    boardTitle = "board",
    allObjects = [],
    objectTypes = [],
    onOpenObject,
    onPromoteCard,
    onSaveStart,
    onSaveEnd,
  }: Props = $props();

  const AUTOSAVE_MS = 800;
  const DRAG_THRESHOLD_PX = 3;
  const CARD_PAD = 12;
  const HANDLES: ResizeHandle[] = ["nw", "ne", "sw", "se"];
  const CARD_HANDLES: ResizeHandle[] = ["nw", "ne", "sw", "se", "w", "e"];
  const store = new BoardStore(scheduleSave);

  let loaded = $state(false);
  let surface = $state<HTMLDivElement | null>(null);
  let surfaceW = $state(800);
  let surfaceH = $state(600);
  let cardMenuW = $state(340);
  let cardMenuH = $state(68);
  let isInteracting = $state(false);
  let isFileDragOver = $state(false);
  let showLinkPicker = $state(false);
  let linkQuery = $state("");
  let promotingId = $state<string | null>(null);
  let showMinimap = $state(false);
  let showMoreMenu = $state(false);
  let moreMenuPos = $state({ top: 0, left: 0 });
  let showFindBar = $state(false);
  let findQuery = $state("");
  let findIndex = $state(0);
  let exportingPng = $state(false);
  let importInputEl = $state<HTMLInputElement | null>(null);
  let objMenuW = $state(260);
  let objMenuH = $state(36);
  let spaceDown = $state(false);
  let panning = $state(false);

  let selectedIds = $state<string[]>([]);
  /** Live geometry while dragging/resizing; committed as one undoable transaction. */
  let preview = $state<Record<string, Rect>>({});
  let marquee = $state<Rect | null>(null);
  let editingId = $state<string | null>(null);
  let editingLabelId = $state<string | null>(null);
  let hoveredElId = $state<string | null>(null);
  let createdEditing: string | null = null;

  type Tool = BoardTool;
  let tool = $state<Tool>("select");
  let penColor = $state<BoardColorId>("default");
  let penSize = $state<number>(DEFAULT_PEN_SIZE);
  /** In-progress stroke in world coordinates: flat [x, y, pressure, ...]. */
  let livePoints = $state<number[]>([]);
  let liveSim = $state(true);
  /** Strokes touched by the eraser during the current drag (removed on release). */
  let erasing = $state<string[]>([]);
  let lastErasePt: Point | null = null;

  const GROUP_DEFAULT_W = 360;
  const GROUP_DEFAULT_H = 240;

  interface PaletteDrag {
    kind: "card" | "group";
    pointerId: number;
    startX: number;
    startY: number;
    clientX: number;
    clientY: number;
    active: boolean;
    insideSurface: boolean;
    wx: number;
    wy: number;
  }
  let paletteDrag = $state<PaletteDrag | null>(null);

  type Drag =
    | { kind: "pan"; px: number; py: number; vx: number; vy: number; moved: boolean; clearOnClick: boolean }
    | { kind: "move"; px: number; py: number; origins: Record<string, Rect>; moved: boolean }
    | { kind: "resize"; px: number; py: number; id: string; handle: ResizeHandle; orig: Rect }
    | { kind: "marquee"; px: number; py: number; sx: number; sy: number; base: string[]; additive: boolean; moved: boolean }
    | { kind: "connect"; fromId: string; fromSide: Side }
    | { kind: "draw" }
    | { kind: "erase" };
  let drag: Drag | null = null;

  interface ConnectPreview {
    p0: Point;
    fromSide: Side;
    p1: Point;
    toSide: Side | null;
    targetId: string | null;
  }
  let connectPreview = $state<ConnectPreview | null>(null);

  let dirty = false;
  let saveTimer: ReturnType<typeof setTimeout> | null = null;
  let saving: Promise<void> | null = null;

  const vp = $derived(store.doc.viewport);
  const zoomPercent = $derived(Math.round(vp.zoom * 100));
  const gridSize = $derived(24 * vp.zoom);

  const allElements = $derived(Object.values(store.doc.elements));
  const groups = $derived(
    allElements.filter(isGroup).sort((a, b) => compareZ(a.z, b.z)) as GroupElement[]
  );
  const cards = $derived(
    allElements.filter(isCard).sort((a, b) => compareZ(a.z, b.z)) as CardElement[]
  );
  const objectRefs = $derived(
    allElements.filter(isObjectRef).sort((a, b) => compareZ(a.z, b.z)) as ObjectRefElement[]
  );
  const cardLayer = $derived(
    [...cards, ...objectRefs].sort((a, b) => compareZ(a.z, b.z))
  );
  const objectsById = $derived(new Map(allObjects.map((o) => [o.id, o])));
  const typesById = $derived(new Map(objectTypes.map((t) => [t.id, t])));

  // Cached object details for live Obsidian-style previews inside embedded object cards.
  interface CachedObjectDetail {
    updatedAt: number;
    detail: ObjectDetail | null;
    loading: boolean;
  }
  let objectDetails = $state<Record<string, CachedObjectDetail>>({});
  const objectDetailVersion = new Map<string, number>();

  $effect(() => {
    const needed = new Set<string>();
    for (const ref of objectRefs) {
      const obj = objectsById.get(ref.objectId);
      if (!obj) continue;
      const t = typesById.get(obj.type_id);
      if (t?.layout === "board") continue;
      needed.add(obj.id);
      const cached = objectDetails[obj.id];
      const requestedAt = objectDetailVersion.get(obj.id);
      if (cached && cached.updatedAt === obj.updated_at) continue;
      if (requestedAt === obj.updated_at) continue;
      objectDetailVersion.set(obj.id, obj.updated_at);
      const oid = obj.id;
      const version = obj.updated_at;
      objectDetails = {
        ...objectDetails,
        [oid]: { updatedAt: version, detail: cached?.detail ?? null, loading: true },
      };
      getObjectDetail(oid)
        .then((detail) => {
          if (objectDetailVersion.get(oid) !== version) return;
          objectDetails = {
            ...objectDetails,
            [oid]: { updatedAt: version, detail, loading: false },
          };
        })
        .catch(() => {
          if (objectDetailVersion.get(oid) !== version) return;
          objectDetails = {
            ...objectDetails,
            [oid]: { updatedAt: version, detail: cached?.detail ?? null, loading: false },
          };
        });
    }
    // Note: keep cached entries for briefly-removed refs so undo restores preview instantly.
    void needed;
  });
  const linkCandidates = $derived.by(() => {
    const q = linkQuery.trim().toLowerCase();
    return allObjects
      .filter((o) => o.id !== objectId && !o.is_archived)
      .filter((o) => {
        if (!q) return true;
        const typeName = typesById.get(o.type_id)?.name ?? "";
        return (
          o.title.toLowerCase().includes(q) ||
          o.folder_path.toLowerCase().includes(q) ||
          typeName.toLowerCase().includes(q)
        );
      })
      .slice(0, 40);
  });
  const strokes = $derived(
    allElements.filter(isStroke).sort((a, b) => compareZ(a.z, b.z)) as StrokeElement[]
  );
  const erasingSet = $derived(new Set(erasing));
  const edges = $derived(
    allElements.filter(isEdge).sort((a, b) => compareZ(a.z, b.z)) as EdgeElement[]
  );
  const selection = $derived(selectedIds.filter((id) => store.doc.elements[id]));
  const selectionSet = $derived(new Set(selection));
  const focusIds = $derived.by(() => {
    const s = new Set<string>(selection);
    if (hoveredElId) s.add(hoveredElId);
    if (editingId) s.add(editingId);
    return s;
  });
  const hasEdgeFocus = $derived(focusIds.size > 0);

  function edgeFocusState(el: EdgeElement): "highlighted" | "dimmed" | "idle" {
    if (!hasEdgeFocus) return "idle";
    if (
      focusIds.has(el.id) ||
      focusIds.has(el.from.id) ||
      focusIds.has(el.to.id)
    ) {
      return "highlighted";
    }
    return "dimmed";
  }
  const soleSelected = $derived.by(() => {
    if (selection.length !== 1 || editingId) return null;
    const el = store.doc.elements[selection[0]];
    return el && isRectElement(el) ? el : null;
  });
  const hasSelection = $derived(selection.length > 0);
  const selectedCards = $derived(
    selection
      .map((id) => store.doc.elements[id])
      .filter((el): el is CardElement => Boolean(el) && isCard(el))
  );
  const selectedCardsOnly = $derived(
    selectedCards.length > 0 && selectedCards.length === selection.length
  );
  const selectedObjRefs = $derived(
    selection
      .map((id) => store.doc.elements[id])
      .filter((el): el is ObjectRefElement => Boolean(el) && isObjectRef(el))
  );
  const selectedObjRefsOnly = $derived(
    selectedObjRefs.length > 0 && selectedObjRefs.length === selection.length
  );
  const activeObjColor = $derived(selectedObjRefs[0]?.color ?? "default");
  const objMenuPos = $derived.by(() => {
    if (!selectedObjRefsOnly || editingId || editingLabelId || store.readOnly || isInteracting || connectPreview) {
      return null;
    }
    const box = unionRects(selectedObjRefs.map(rectFor));
    if (!box) return null;
    const menuW = objMenuW || 260;
    const menuH = objMenuH || 36;
    const margin = 12;
    const rawCx = vp.x + (box.x + box.w / 2) * vp.zoom;
    const cx = Math.min(
      Math.max(rawCx, menuW / 2 + margin),
      Math.max(menuW / 2 + margin, surfaceW - menuW / 2 - margin)
    );
    const topScreen = vp.y + box.y * vp.zoom;
    const botScreen = vp.y + (box.y + box.h) * vp.zoom;
    const gap = 44;
    let top = topScreen - gap - menuH;
    if (top < 56) {
      const below = botScreen + 30;
      top = below + menuH < surfaceH - 52 ? below : 56;
    }
    return { left: Math.round(cx), top: Math.round(top) };
  });
  const showPenPanel = $derived(tool === "pen" && !store.readOnly && !showLinkPicker && !showMoreMenu);
  const showGenericSelectionPanel = $derived(
    hasSelection &&
      !selectedCardsOnly &&
      !selectedObjRefsOnly &&
      !editingId &&
      !store.readOnly &&
      !isInteracting &&
      !connectPreview &&
      !showLinkPicker &&
      !showMoreMenu &&
      tool === "select"
  );
  const rectElements = $derived(allElements.filter(isRectElement) as RectElement[]);
  const findMatches = $derived(findBoardMatches(allElements, findQuery, objectsById, typesById));
  const activeCardVariant = $derived(selectedCards[0]?.variant ?? "filled");
  const activeCardSize = $derived(selectedCards[0]?.textSize ?? "md");
  const activeCardAlign = $derived(selectedCards[0]?.align ?? "left");
  const activeCardColor = $derived(selectedCards[0]?.color ?? "default");
  const cardMenuPos = $derived.by(() => {
    if (!selectedCardsOnly || editingId || editingLabelId || store.readOnly || isInteracting || connectPreview) {
      return null;
    }
    const box = unionRects(selectedCards.map(rectFor));
    if (!box) return null;
    const menuW = cardMenuW || 340;
    const menuH = cardMenuH || 68;
    const margin = 12;
    const rawCx = vp.x + (box.x + box.w / 2) * vp.zoom;
    const cx = Math.min(Math.max(rawCx, menuW / 2 + margin), Math.max(menuW / 2 + margin, surfaceW - menuW / 2 - margin));
    const topScreen = vp.y + box.y * vp.zoom;
    const botScreen = vp.y + (box.y + box.h) * vp.zoom;
    const hasTopLabel = selectedCards.some((c) => Boolean(c.label));
    const gap = hasTopLabel ? 44 : 30; // clear the top connect handle and optional external title
    let top = topScreen - gap - menuH;
    if (top < 56) {
      const below = botScreen + 30;
      top = below + menuH < surfaceH - 52 ? below : 56;
    }
    return { left: Math.round(cx), top: Math.round(top) };
  });

  onMount(() => {
    // Svelte registers wheel listeners as passive; we need preventDefault to
    // stop the page from scrolling/zooming, so attach it manually.
    surface?.addEventListener("wheel", onWheel, { passive: false });
    const updateBounds = () => {
      if (!surface) return;
      const r = surface.getBoundingClientRect();
      surfaceW = r.width;
      surfaceH = r.height;
    };
    updateBounds();
    const ro = new ResizeObserver(updateBounds);
    if (surface) ro.observe(surface);
    void init();
    return () => {
      surface?.removeEventListener("wheel", onWheel);
      ro.disconnect();
    };
  });

  async function init() {
    try {
      const data = await getBoard(objectId);
      store.load(data.doc_json);
    } catch (err) {
      store.loadError = err instanceof Error ? err.message : String(err);
    } finally {
      loaded = true;
      const active = document.activeElement;
      const editingField =
        active instanceof HTMLElement &&
        (active.matches("input, textarea, select") || active.isContentEditable);
      if (!editingField) surface?.focus({ preventScroll: true });
    }
  }

  onDestroy(() => {
    void flush();
  });

  // ---------------------------------------------------------------- persistence

  function scheduleSave() {
    dirty = true;
    if (saveTimer) clearTimeout(saveTimer);
    saveTimer = setTimeout(() => {
      saveTimer = null;
      void persist();
    }, AUTOSAVE_MS);
  }

  async function persist(): Promise<void> {
    if (!dirty || store.readOnly) return;
    // Serialize writes so a slow save can never overwrite a newer one.
    if (saving) {
      await saving;
      if (!dirty) return;
    }
    dirty = false;
    const json = store.serialize();
    onSaveStart?.();
    const run = saveBoard(objectId, json, BOARD_SCHEMA_VERSION)
      .then(() => onSaveEnd?.(true))
      .catch((err) => {
        dirty = true;
        onSaveEnd?.(false, err);
      })
      .finally(() => {
        saving = null;
      });
    saving = run;
    await run;
  }

  /** Persists pending changes immediately. Called by the parent before navigation. */
  export async function flush(): Promise<void> {
    if (saveTimer) {
      clearTimeout(saveTimer);
      saveTimer = null;
    }
    await persist();
  }

  export function isDirty(): boolean {
    return dirty;
  }

  /** Reloads board state from storage when updated externally (e.g. Local API / MCP). */
  export async function reload(): Promise<void> {
    if (dirty || saving) return;
    try {
      const data = await getBoard(objectId);
      if (dirty || saving) return;
      store.load(data.doc_json);
    } catch {
      // Ignore transient reload errors.
    }
  }

  // ------------------------------------------------------------------- viewport

  function worldPoint(clientX: number, clientY: number): { x: number; y: number } {
    const rect = surface?.getBoundingClientRect();
    const sx = clientX - (rect?.left ?? 0);
    const sy = clientY - (rect?.top ?? 0);
    return { x: (sx - vp.x) / vp.zoom, y: (sy - vp.y) / vp.zoom };
  }

  function viewCenterWorld(): { x: number; y: number } {
    const rect = surface?.getBoundingClientRect();
    if (!rect) return { x: 0, y: 0 };
    return worldPoint(rect.left + rect.width / 2, rect.top + rect.height / 2);
  }

  function zoomAt(clientX: number, clientY: number, nextZoom: number) {
    if (!surface) return;
    const rect = surface.getBoundingClientRect();
    const sx = clientX - rect.left;
    const sy = clientY - rect.top;
    const zoom = clampZoom(nextZoom);
    // Keep the world point under the cursor fixed while zooming.
    const wx = (sx - vp.x) / vp.zoom;
    const wy = (sy - vp.y) / vp.zoom;
    store.setViewport({ x: sx - wx * zoom, y: sy - wy * zoom, zoom });
  }

  function zoomCentered(factor: number) {
    if (!surface) return;
    const rect = surface.getBoundingClientRect();
    zoomAt(rect.left + rect.width / 2, rect.top + rect.height / 2, vp.zoom * factor);
  }

  function resetView() {
    store.setViewport({ x: 0, y: 0, zoom: 1 });
  }

  function fitToContent() {
    if (!surface || rectElements.length === 0) {
      resetView();
      return;
    }
    const box = unionRects(rectElements.map(rectOf));
    if (!box) return;
    const pad = 64;
    const availW = Math.max(120, surfaceW - pad * 2);
    const availH = Math.max(120, surfaceH - pad * 2);
    const zoom = clampZoom(Math.min(1.5, availW / Math.max(1, box.w), availH / Math.max(1, box.h)));
    const x = surfaceW / 2 - (box.x + box.w / 2) * zoom;
    const y = surfaceH / 2 - (box.y + box.h / 2) * zoom;
    store.setViewport({ x, y, zoom });
  }

  function centerOnWorld(wx: number, wy: number) {
    store.setViewport({
      x: surfaceW / 2 - wx * vp.zoom,
      y: surfaceH / 2 - wy * vp.zoom,
      zoom: vp.zoom,
    });
  }

  function jumpToElement(id: string) {
    const el = store.doc.elements[id];
    if (!el) return;
    selectedIds = [id];
    if (isRectElement(el)) {
      centerOnWorld(el.x + el.w / 2, el.y + el.h / 2);
    } else if (isEdge(el)) {
      const mid = edgeMidpoint(store.doc.elements, el);
      if (mid) centerOnWorld(mid.x, mid.y);
    }
  }

  function stepFindMatch(delta: number) {
    if (findMatches.length === 0) return;
    findIndex = (findIndex + delta + findMatches.length) % findMatches.length;
    jumpToElement(findMatches[findIndex].id);
  }

  async function handleExportPng() {
    showMoreMenu = false;
    if (exportingPng) return;
    exportingPng = true;
    try {
      const detailsMap = new Map<string, ObjectDetail>();
      for (const [oid, entry] of Object.entries(objectDetails)) {
        if (entry.detail) detailsMap.set(oid, entry.detail);
      }
      const blob = await renderBoardToPngBlob({
        doc: $state.snapshot(store.doc) as BoardDoc,
        objectsById,
        typesById,
        objectDetailsById: detailsMap,
        title: boardTitle,
      });
      if (blob) {
        downloadBlob(blob, `${safeFileName(boardTitle)}.png`);
      }
    } finally {
      exportingPng = false;
      surface?.focus({ preventScroll: true });
    }
  }

  function handleExportJson() {
    showMoreMenu = false;
    const blob = new Blob([store.serialize()], { type: "application/json" });
    downloadBlob(blob, `${safeFileName(boardTitle)}.board.json`);
    surface?.focus({ preventScroll: true });
  }

  async function handleImportJsonFile(e: Event) {
    const input = e.currentTarget as HTMLInputElement;
    const file = input.files?.[0];
    input.value = "";
    showMoreMenu = false;
    if (!file || store.readOnly) return;
    try {
      const text = await file.text();
      const parsed = parseBoardDoc(text);
      if (parsed.error) {
        store.loadError = parsed.error;
        return;
      }
      const ops: BoardOp[] = [
        ...Object.keys(store.doc.elements).map((id) => ({ kind: "remove", id }) as BoardOp),
        ...Object.values(parsed.doc.elements).map((element) => ({ kind: "add", element }) as BoardOp),
      ];
      store.transact(ops);
      selectedIds = [];
      fitToContent();
    } finally {
      surface?.focus({ preventScroll: true });
    }
  }

  function copySelection() {
    if (selection.length === 0) return;
    copyBoardElements(objectId, allElements, selection);
  }

  function pasteFromClipboard() {
    if (store.readOnly) return;
    const pasted = buildPastedElements(objectId, viewCenterWorld());
    if (!pasted || pasted.elements.length === 0) return;
    store.transact(pasted.elements.map((element) => ({ kind: "add", element }) as BoardOp));
    selectedIds = pasted.selectIds;
  }

  function onWheel(e: WheelEvent) {
    e.preventDefault();
    if (e.ctrlKey || e.metaKey) {
      zoomAt(e.clientX, e.clientY, vp.zoom * Math.exp(-e.deltaY * 0.0015));
    } else {
      store.setViewport({ x: vp.x - e.deltaX, y: vp.y - e.deltaY, zoom: vp.zoom });
    }
  }

  // ----------------------------------------------------------------- helpers

  function rectFor(el: RectElement): Rect {
    return preview[el.id] ?? rectOf(el);
  }

  function maxZ(list: BoardElement[]): string | null {
    return list.length ? list[list.length - 1].z : null;
  }

  function minZ(list: BoardElement[]): string | null {
    return list.length ? list[0].z : null;
  }

  function selectedRectElements(): RectElement[] {
    return selection
      .map((id) => store.doc.elements[id])
      .filter((el): el is RectElement => Boolean(el) && isRectElement(el))
      .sort((a, b) => compareZ(a.z, b.z));
  }

  function selectTool(next: Tool) {
    tool = next;
    showMoreMenu = false;
    showLinkPicker = false;
    if (next !== "select") {
      selectedIds = [];
    }
    surface?.focus({ preventScroll: true });
  }

  function markErasedAt(p: Point) {
    const tol = 6 / vp.zoom;
    for (const s of strokes) {
      if (erasingSet.has(s.id)) continue;
      const hitTol = Math.max(8 / vp.zoom, s.size * 0.6) + tol;
      if (
        p.x < s.x - hitTol ||
        p.x > s.x + s.w + hitTol ||
        p.y < s.y - hitTol ||
        p.y > s.y + s.h + hitTol
      ) {
        continue;
      }
      if (polylineHit(s.points, s.x, s.y, p, hitTol)) {
        erasing = [...erasing, s.id];
      }
    }
  }

  function markErasedSegment(a: Point, b: Point) {
    const dist = Math.hypot(b.x - a.x, b.y - a.y);
    const step = Math.max(2, 6 / vp.zoom);
    const steps = Math.max(1, Math.ceil(dist / step));
    for (let i = 0; i <= steps; i++) {
      const t = i / steps;
      markErasedAt({ x: a.x + (b.x - a.x) * t, y: a.y + (b.y - a.y) * t });
    }
  }

  function appendLiveEvent(e: PointerEvent) {
    const events = typeof e.getCoalescedEvents === "function" ? e.getCoalescedEvents() : [];
    const list = events.length > 0 ? events : [e];
    const minDist = 0.5 / vp.zoom;
    const added: number[] = [];
    let lastX = livePoints.length >= 3 ? livePoints[livePoints.length - 3] : NaN;
    let lastY = livePoints.length >= 3 ? livePoints[livePoints.length - 2] : NaN;
    for (const ev of list) {
      const p = worldPoint(ev.clientX, ev.clientY);
      if (Number.isFinite(lastX) && Math.hypot(p.x - lastX, p.y - lastY) < minDist) {
        continue;
      }
      added.push(p.x, p.y, pointerPressure(ev.pointerType, ev.pressure));
      lastX = p.x;
      lastY = p.y;
    }
    if (added.length > 0) {
      livePoints = [...livePoints, ...added];
    }
  }

  function isTypingTarget(target: EventTarget | null): boolean {
    const el = target as HTMLElement | null;
    if (!el) return false;
    return el.isContentEditable || ["INPUT", "TEXTAREA", "SELECT"].includes(el.tagName);
  }

  // ------------------------------------------------------------------ pointer

  function onPointerDown(e: PointerEvent) {
    const target = e.target as HTMLElement;
    if (target.closest("textarea, input")) return;

    if (e.button === 1 || (e.button === 0 && (spaceDown || tool === "pan"))) {
      e.preventDefault();
      if (showLinkPicker) showLinkPicker = false;
      if (showMoreMenu) showMoreMenu = false;
      surface?.focus({ preventScroll: true });
      beginPan(e, false);
      return;
    }
    if (e.button !== 0) return;

    e.preventDefault();
    if (showLinkPicker) showLinkPicker = false;
    if (showMoreMenu) showMoreMenu = false;
    // Focusing the surface also blurs (and thereby commits) any active text edit.
    surface?.focus({ preventScroll: true });

    if (tool === "pen" && !store.readOnly) {
      const p = worldPoint(e.clientX, e.clientY);
      selectedIds = [];
      liveSim = e.pointerType !== "pen";
      livePoints = [p.x, p.y, pointerPressure(e.pointerType, e.pressure)];
      surface?.setPointerCapture(e.pointerId);
      drag = { kind: "draw" };
      return;
    }

    if (tool === "eraser" && !store.readOnly) {
      const p = worldPoint(e.clientX, e.clientY);
      selectedIds = [];
      erasing = [];
      lastErasePt = p;
      surface?.setPointerCapture(e.pointerId);
      drag = { kind: "erase" };
      markErasedSegment(p, p);
      return;
    }

    const handleNode = target.closest<HTMLElement>("[data-handle]");
    const connectNode = target.closest<HTMLElement>("[data-connect]");
    const elNode = target.closest<HTMLElement>("[data-el-id]");
    const id = elNode?.dataset.elId;

    if (connectNode && id && !store.readOnly) {
      const el = store.doc.elements[id];
      if (el && isRectElement(el)) {
        const side = connectNode.dataset.connect as Side;
        const anchor = sideAnchor(rectFor(el), side);
        selectedIds = [id];
        surface?.setPointerCapture(e.pointerId);
        drag = { kind: "connect", fromId: id, fromSide: side };
        connectPreview = { p0: anchor, fromSide: side, p1: anchor, toSide: null, targetId: null };
        return;
      }
    }

    if (handleNode && id && !store.readOnly) {
      const el = store.doc.elements[id];
      if (el && isRectElement(el)) {
        surface?.setPointerCapture(e.pointerId);
        isInteracting = true;
        drag = {
          kind: "resize",
          px: e.clientX,
          py: e.clientY,
          id,
          handle: handleNode.dataset.handle as ResizeHandle,
          orig: rectOf(el),
        };
        return;
      }
    }

    if (id && store.doc.elements[id]) {
      beginMove(e, id);
      return;
    }

    if (!e.shiftKey) {
      const hitStroke = findStrokeAtPoint(strokes, worldPoint(e.clientX, e.clientY), vp.zoom);
      if (hitStroke) {
        beginMove(e, hitStroke.id);
        return;
      }
    }

    // Empty canvas in Select mode: drag to box-select (click clears selection).
    const p = worldPoint(e.clientX, e.clientY);
    surface?.setPointerCapture(e.pointerId);
    drag = {
      kind: "marquee",
      px: e.clientX,
      py: e.clientY,
      sx: p.x,
      sy: p.y,
      base: e.shiftKey ? [...selection] : [],
      additive: e.shiftKey,
      moved: false,
    };
  }

  function beginPan(e: PointerEvent, clearOnClick: boolean) {
    surface?.setPointerCapture(e.pointerId);
    panning = true;
    drag = {
      kind: "pan",
      px: e.clientX,
      py: e.clientY,
      vx: vp.x,
      vy: vp.y,
      moved: false,
      clearOnClick,
    };
  }

  function beginMove(e: PointerEvent, id: string) {
    if (e.shiftKey) {
      if (selectionSet.has(id)) {
        selectedIds = selection.filter((s) => s !== id);
        return;
      }
      selectedIds = [...selection, id];
    } else if (!selectionSet.has(id)) {
      selectedIds = [id];
    }
    if (store.readOnly) return;

    const moveIds = new Set(selection);
    // Moving a group carries every element fully inside it.
    for (const sid of [...moveIds]) {
      const el = store.doc.elements[sid];
      if (!el || !isGroup(el)) continue;
      const gr = rectOf(el);
      for (const other of allElements) {
        if (moveIds.has(other.id) || !isRectElement(other)) continue;
        if (rectContains(gr, rectOf(other))) moveIds.add(other.id);
      }
    }
    const origins: Record<string, Rect> = {};
    for (const mid of moveIds) {
      const el = store.doc.elements[mid];
      if (el && isRectElement(el)) origins[mid] = rectOf(el);
    }
    // Edges (and other non-rect elements) are selectable but not draggable.
    if (Object.keys(origins).length === 0) return;
    surface?.setPointerCapture(e.pointerId);
    drag = { kind: "move", px: e.clientX, py: e.clientY, origins, moved: false };
  }

  function onPointerMove(e: PointerEvent) {
    if (!drag) {
      const hitEl = (e.target as HTMLElement | null)?.closest("[data-el-id]") as HTMLElement | null;
      const nextHover = hitEl?.dataset.elId ?? null;
      if (nextHover !== hoveredElId) hoveredElId = nextHover;
      return;
    }
    switch (drag.kind) {
      case "pan": {
        const dx = e.clientX - drag.px;
        const dy = e.clientY - drag.py;
        if (!drag.moved && Math.hypot(dx, dy) < DRAG_THRESHOLD_PX) return;
        drag.moved = true;
        store.setViewport({ x: drag.vx + dx, y: drag.vy + dy, zoom: vp.zoom });
        return;
      }
      case "move": {
        const sdx = e.clientX - drag.px;
        const sdy = e.clientY - drag.py;
        if (!drag.moved && Math.hypot(sdx, sdy) < DRAG_THRESHOLD_PX) return;
        drag.moved = true;
        const dx = sdx / vp.zoom;
        const dy = sdy / vp.zoom;
        isInteracting = true;
        const next: Record<string, Rect> = {};
        for (const [id, r] of Object.entries(drag.origins)) {
          next[id] = { x: r.x + dx, y: r.y + dy, w: r.w, h: r.h };
        }
        preview = next;
        return;
      }
      case "resize": {
        const el = store.doc.elements[drag.id];
        const group = el ? isGroup(el) : false;
        const dx = (e.clientX - drag.px) / vp.zoom;
        const dy = (e.clientY - drag.py) / vp.zoom;
        preview = {
          [drag.id]: resizeRect(
            drag.orig,
            drag.handle,
            dx,
            dy,
            group ? GROUP_MIN_W : CARD_MIN_W,
            group ? GROUP_MIN_H : CARD_MIN_H
          ),
        };
        return;
      }
      case "connect": {
        const from = store.doc.elements[drag.fromId];
        if (!from || !isRectElement(from)) return;
        const p0 = sideAnchor(rectFor(from), drag.fromSide);
        const p = worldPoint(e.clientX, e.clientY);
        const hitId = document
          .elementFromPoint(e.clientX, e.clientY)
          ?.closest<HTMLElement>("[data-el-id]")?.dataset.elId;
        const target = hitId && hitId !== drag.fromId ? store.doc.elements[hitId] : undefined;
        if (target && isRectElement(target)) {
          const toSide = nearestSide(rectFor(target), p);
          connectPreview = {
            p0,
            fromSide: drag.fromSide,
            p1: sideAnchor(rectFor(target), toSide),
            toSide,
            targetId: target.id,
          };
        } else {
          connectPreview = { p0, fromSide: drag.fromSide, p1: p, toSide: null, targetId: null };
        }
        return;
      }
      case "draw": {
        appendLiveEvent(e);
        return;
      }
      case "erase": {
        const p = worldPoint(e.clientX, e.clientY);
        markErasedSegment(lastErasePt ?? p, p);
        lastErasePt = p;
        return;
      }
      case "marquee": {
        if (!drag.moved && Math.hypot(e.clientX - drag.px, e.clientY - drag.py) < DRAG_THRESHOLD_PX) {
          return;
        }
        drag.moved = true;
        isInteracting = true;
        const p = worldPoint(e.clientX, e.clientY);
        const box = rectFromPoints(drag.sx, drag.sy, p.x, p.y);
        marquee = box;
        const hits = allElements
          .filter(isRectElement)
          .filter((el) => marqueeHitsElement(box, el))
          .map((el) => el.id);
        selectedIds = Array.from(new Set([...drag.base, ...hits]));
        return;
      }
    }
  }

  function endDrag(e: PointerEvent) {
    const d = drag;
    if (!d) return;
    drag = null;
    panning = false;
    isInteracting = false;
    if (surface?.hasPointerCapture(e.pointerId)) {
      surface.releasePointerCapture(e.pointerId);
    }

    if (d.kind === "pan") {
      if (!d.moved && d.clearOnClick) selectedIds = [];
    } else if (d.kind === "move" || d.kind === "resize") {
      const ops: BoardOp[] = [];
      for (const [id, r] of Object.entries(preview)) {
        const el = store.doc.elements[id];
        if (!el || !isRectElement(el)) continue;
        const patch: Record<string, unknown> = {};
        if (r.x !== el.x) patch.x = r.x;
        if (r.y !== el.y) patch.y = r.y;
        if (r.w !== el.w) patch.w = r.w;
        if (r.h !== el.h) patch.h = r.h;
        if (Object.keys(patch).length) ops.push({ kind: "update", id, patch });
      }
      store.transact(ops);
      preview = {};
    } else if (d.kind === "draw") {
      const norm = normalizeStrokePoints(livePoints, penSize);
      const sim = liveSim;
      livePoints = [];
      if (norm) {
        const stroke = makeStroke({
          ...norm,
          size: penSize,
          sim,
          color: penColor === "default" ? undefined : penColor,
          z: zBetween(maxZ(strokes), null),
        });
        store.transact([{ kind: "add", element: stroke }]);
      }
    } else if (d.kind === "erase") {
      const ids = erasing;
      erasing = [];
      lastErasePt = null;
      if (ids.length > 0) {
        store.transact(ids.map((id) => ({ kind: "remove", id }) as BoardOp));
      }
    } else if (d.kind === "marquee") {
      marquee = null;
      if (!d.moved && !d.additive) {
        selectedIds = [];
      }
    } else if (d.kind === "connect") {
      const cp = connectPreview;
      connectPreview = null;
      if (!cp) return;
      const from = { id: d.fromId, side: d.fromSide };
      if (cp.targetId && cp.toSide) {
        const edge = makeEdge({
          from,
          to: { id: cp.targetId, side: cp.toSide },
          z: zBetween(maxZ(edges), null),
        });
        store.transact([{ kind: "add", element: edge }]);
        selectedIds = [edge.id];
      } else if (Math.hypot(cp.p1.x - cp.p0.x, cp.p1.y - cp.p0.y) > 30 / vp.zoom) {
        // Dropped on empty canvas: create a new card there and connect to it.
        const toSide = oppositeSide(d.fromSide);
        const w = CARD_DEFAULT_W;
        const h = CARD_DEFAULT_H;
        const pos = {
          left: { x: cp.p1.x, y: cp.p1.y - h / 2 },
          right: { x: cp.p1.x - w, y: cp.p1.y - h / 2 },
          top: { x: cp.p1.x - w / 2, y: cp.p1.y },
          bottom: { x: cp.p1.x - w / 2, y: cp.p1.y - h },
        }[toSide];
        const card = makeCard({
          x: Math.round(pos.x),
          y: Math.round(pos.y),
          z: zBetween(maxZ(cards), null),
        });
        const edge = makeEdge({
          from,
          to: { id: card.id, side: toSide },
          z: zBetween(maxZ(edges), null),
        });
        store.transact([
          { kind: "add", element: card },
          { kind: "add", element: edge },
        ]);
        selectedIds = [card.id];
        createdEditing = card.id;
        editingId = card.id;
      }
    }
  }

  function onDblClick(e: MouseEvent) {
    if (tool !== "select") return;
    // Use elementFromPoint because setPointerCapture on surface can retarget dblclick away from small labels.
    const hit = document.elementFromPoint(e.clientX, e.clientY) as HTMLElement | null;
    const target = hit ?? (e.target as HTMLElement);
    if (target.closest("textarea, input") || store.readOnly) return;
    const id = target.closest<HTMLElement>("[data-el-id]")?.dataset.elId;
    if (id) {
      const el = store.doc.elements[id];
      if (!el) return;
      if (isCard(el) && target.closest(".card-ext-label")) {
        startCardLabelEdit(el.id);
        return;
      }
      if (isObjectRef(el)) {
        if (objectsById.has(el.objectId)) onOpenObject?.(el.objectId);
        return;
      }
      if (!isStroke(el) && (isRectElement(el) || isEdge(el))) startCardEdit(el.id);
      return;
    }
    const p = worldPoint(e.clientX, e.clientY);
    addCardAt(p.x, p.y);
  }

  // ------------------------------------------------------- object integration

  function addObjectRefAt(targetObjectId: string, wx: number, wy: number) {
    if (store.readOnly || targetObjectId === objectId) return;
    if (!objectsById.has(targetObjectId)) return;
    const ref = makeObjectRef({
      x: Math.round(wx - OBJECT_REF_DEFAULT_W / 2),
      y: Math.round(wy - OBJECT_REF_DEFAULT_H / 2),
      objectId: targetObjectId,
      z: zBetween(maxZ(cardLayer), null),
    });
    store.transact([{ kind: "add", element: ref }]);
    selectedIds = [ref.id];
    tool = "select";
    showLinkPicker = false;
    linkQuery = "";
    surface?.focus({ preventScroll: true });
  }

  function toggleLinkPicker() {
    showLinkPicker = !showLinkPicker;
    if (showLinkPicker) {
      linkQuery = "";
    } else {
      surface?.focus({ preventScroll: true });
    }
  }

  function onBoardDragOver(e: DragEvent) {
    if (store.readOnly || !e.dataTransfer?.types.includes(OBJECT_DND_MIME)) return;
    e.preventDefault();
    e.dataTransfer.dropEffect = "move";
    isFileDragOver = true;
  }

  function onBoardDragLeave(e: DragEvent) {
    const current = e.currentTarget as HTMLElement;
    const next = e.relatedTarget as Node | null;
    if (next && current.contains(next)) return;
    isFileDragOver = false;
  }

  function onBoardDrop(e: DragEvent) {
    isFileDragOver = false;
    if (store.readOnly) return;
    const droppedId = e.dataTransfer?.getData(OBJECT_DND_MIME);
    if (!droppedId) return;
    e.preventDefault();
    const p = worldPoint(e.clientX, e.clientY);
    addObjectRefAt(droppedId, p.x, p.y);
  }

  async function promoteCardToNote(card: CardElement) {
    if (store.readOnly || !onPromoteCard || promotingId) return;
    promotingId = card.id;
    try {
      const created = await onPromoteCard(card);
      if (!created) return;
      // Preserve element id, position, size, z, and color so every arrow stays attached.
      store.transact([
        {
          kind: "update",
          id: card.id,
          patch: {
            type: "object",
            objectId: created.id,
            text: undefined,
            label: undefined,
            variant: undefined,
            textSize: undefined,
            align: undefined,
          },
        },
      ]);
      selectedIds = [card.id];
      surface?.focus({ preventScroll: true });
    } finally {
      promotingId = null;
    }
  }

  // ------------------------------------------------------------------ editing

  function startCardEdit(id: string) {
    if (store.readOnly) return;
    selectedIds = [id];
    editingLabelId = null;
    editingId = id;
  }

  function startCardLabelEdit(id: string) {
    if (store.readOnly) return;
    selectedIds = [id];
    editingId = null;
    editingLabelId = id;
  }

  function commitCardLabel(el: CardElement, label: string) {
    if (editingLabelId !== el.id) return;
    editingLabelId = null;
    const next = label || undefined;
    if (next !== (el.label || undefined)) {
      store.transact([{ kind: "update", id: el.id, patch: { label: next } }]);
    }
  }

  function commitCardEdit(el: CardElement, text: string, neededHeight: number) {
    if (editingId !== el.id) return;
    editingId = null;
    const wasNew = createdEditing === el.id;
    createdEditing = null;
    if (wasNew && text.trim() === "") {
      // Nothing was typed into a brand-new card: undo its creation.
      store.undo();
      selectedIds = [];
      return;
    }
    const patch: Record<string, unknown> = {};
    if (text !== el.text) patch.text = text;
    if (neededHeight > el.h) patch.h = neededHeight;
    if (Object.keys(patch).length) {
      store.transact([{ kind: "update", id: el.id, patch }]);
    }
  }

  function toggleCardCheckbox(el: CardElement, nextText: string) {
    if (store.readOnly || nextText === el.text) return;
    store.transact([{ kind: "update", id: el.id, patch: { text: nextText } }]);
  }

  function setCardVariant(variant: CardVariant) {
    if (store.readOnly || selectedCards.length === 0) return;
    store.transact(
      selectedCards.map(
        (el) =>
          ({
            kind: "update",
            id: el.id,
            patch: { variant: variant === "filled" ? undefined : variant },
          }) as BoardOp
      )
    );
  }

  function setCardTextSize(textSize: CardTextSize) {
    if (store.readOnly || selectedCards.length === 0) return;
    store.transact(
      selectedCards.map(
        (el) =>
          ({
            kind: "update",
            id: el.id,
            patch: { textSize: textSize === "md" ? undefined : textSize },
          }) as BoardOp
      )
    );
  }

  function setCardAlign(align: CardAlign) {
    if (store.readOnly || selectedCards.length === 0) return;
    store.transact(
      selectedCards.map(
        (el) =>
          ({
            kind: "update",
            id: el.id,
            patch: { align: align === "left" ? undefined : align },
          }) as BoardOp
      )
    );
  }

  function commitEdgeLabel(el: EdgeElement, input: HTMLInputElement) {
    if (editingId !== el.id) return;
    editingId = null;
    createdEditing = null;
    const label = input.value.trim();
    if (label !== (el.label ?? "")) {
      store.transact([{ kind: "update", id: el.id, patch: { label: label || undefined } }]);
    }
  }

  // -------------------------------------------------------------- connectors

  /** Geometry of an edge, or null when an endpoint no longer exists. */
  function edgeGeom(el: EdgeElement) {
    return edgeGeometry(store.doc.elements, el, vp.zoom, rectFor);
  }

  function commitGroupLabel(el: GroupElement, input: HTMLInputElement) {
    if (editingId !== el.id) return;
    editingId = null;
    createdEditing = null;
    const label = input.value.trim() || "Group";
    if (label !== el.label) {
      store.transact([{ kind: "update", id: el.id, patch: { label } }]);
    }
  }

  function onGroupKeydown(e: KeyboardEvent) {
    e.stopPropagation();
    const input = e.currentTarget as HTMLInputElement;
    if (e.key === "Escape" || e.key === "Enter") {
      e.preventDefault();
      input.blur();
      surface?.focus({ preventScroll: true });
    }
  }

  // ------------------------------------------------------------------ actions

  function addCardAt(wx: number, wy: number) {
    if (store.readOnly) return;
    tool = "select";
    const card = makeCard({
      x: Math.round(wx - CARD_DEFAULT_W / 2),
      y: Math.round(wy - CARD_DEFAULT_H / 2),
      z: zBetween(maxZ(cards), null),
    });
    store.transact([{ kind: "add", element: card }]);
    selectedIds = [card.id];
    createdEditing = card.id;
    editingId = card.id;
  }

  function addCardAtCenter() {
    const c = viewCenterWorld();
    addCardAt(c.x, c.y);
  }

  function addGroupAt(wx: number, wy: number) {
    if (store.readOnly) return;
    tool = "select";
    const group = makeGroup({
      x: Math.round(wx - GROUP_DEFAULT_W / 2),
      y: Math.round(wy - GROUP_DEFAULT_H / 2),
      w: GROUP_DEFAULT_W,
      h: GROUP_DEFAULT_H,
      z: zBetween(maxZ(groups), null),
    });
    store.transact([{ kind: "add", element: group }]);
    selectedIds = [group.id];
    createdEditing = null;
    editingId = group.id;
  }

  function groupSelection() {
    if (store.readOnly) return;
    const members = selectedRectElements();
    if (members.length === 0) {
      const c = viewCenterWorld();
      addGroupAt(c.x, c.y);
      return;
    }
    const box = unionRects(members.map(rectOf)) as Rect;
    const group = makeGroup({
      x: Math.round(box.x - GROUP_PADDING),
      y: Math.round(box.y - GROUP_PADDING),
      w: Math.round(box.w + GROUP_PADDING * 2),
      h: Math.round(box.h + GROUP_PADDING * 2),
      z: zBetween(maxZ(groups), null),
    });
    store.transact([{ kind: "add", element: group }]);
    selectedIds = [group.id];
    createdEditing = null;
    editingId = group.id;
  }

  function isPointInSurface(clientX: number, clientY: number): boolean {
    if (!surface) return false;
    const r = surface.getBoundingClientRect();
    return clientX >= r.left && clientX <= r.right && clientY >= r.top && clientY <= r.bottom;
  }

  function beginPaletteDrag(e: PointerEvent, kind: "card" | "group") {
    if (e.button !== 0 || store.readOnly) return;
    e.preventDefault();
    e.stopPropagation();
    showMoreMenu = false;
    showLinkPicker = false;
    surface?.focus({ preventScroll: true });
    const p = worldPoint(e.clientX, e.clientY);
    paletteDrag = {
      kind,
      pointerId: e.pointerId,
      startX: e.clientX,
      startY: e.clientY,
      clientX: e.clientX,
      clientY: e.clientY,
      active: false,
      insideSurface: isPointInSurface(e.clientX, e.clientY),
      wx: p.x,
      wy: p.y,
    };
  }

  function onPalettePointerMove(e: PointerEvent) {
    const pd = paletteDrag;
    if (!pd || e.pointerId !== pd.pointerId) return;
    const active = pd.active || Math.hypot(e.clientX - pd.startX, e.clientY - pd.startY) >= DRAG_THRESHOLD_PX;
    const p = worldPoint(e.clientX, e.clientY);
    paletteDrag = {
      ...pd,
      active,
      clientX: e.clientX,
      clientY: e.clientY,
      insideSurface: isPointInSurface(e.clientX, e.clientY),
      wx: p.x,
      wy: p.y,
    };
  }

  function onPalettePointerUp(e: PointerEvent) {
    const pd = paletteDrag;
    if (!pd || e.pointerId !== pd.pointerId) return;
    paletteDrag = null;
    if (!pd.active) {
      if (pd.kind === "card") addCardAtCenter();
      else groupSelection();
      return;
    }
    if (isPointInSurface(e.clientX, e.clientY)) {
      const p = worldPoint(e.clientX, e.clientY);
      if (pd.kind === "card") addCardAt(p.x, p.y);
      else addGroupAt(p.x, p.y);
    }
    surface?.focus({ preventScroll: true });
  }

  function cancelPaletteDrag() {
    if (paletteDrag) paletteDrag = null;
  }

  function deleteSelection() {
    if (store.readOnly || selection.length === 0) return;
    // Removing an element also removes the connectors attached to it.
    const ids = new Set(selection);
    for (const el of allElements) {
      if (isEdge(el) && (ids.has(el.from.id) || ids.has(el.to.id))) ids.add(el.id);
    }
    store.transact([...ids].map((id) => ({ kind: "remove", id }) as BoardOp));
    selectedIds = [];
  }

  function duplicateSelection() {
    if (store.readOnly) return;
    const members = selectedRectElements();
    if (members.length === 0) return;
    let topCard = maxZ(cardLayer);
    let topGroup = maxZ(groups);
    let topStroke = maxZ(strokes);
    const ops: BoardOp[] = [];
    const ids: string[] = [];
    for (const el of members) {
      const z = isGroup(el)
        ? (topGroup = zBetween(topGroup, null))
        : isStroke(el)
          ? (topStroke = zBetween(topStroke, null))
          : (topCard = zBetween(topCard, null));
      const copy = { ...el, id: newId(), x: el.x + 24, y: el.y + 24, z } as BoardElement;
      ops.push({ kind: "add", element: copy });
      ids.push(copy.id);
    }
    store.transact(ops);
    selectedIds = ids;
  }

  function setSelectionColor(color: BoardColorId) {
    if (store.readOnly) return;
    const styleable = selection
      .map((id) => store.doc.elements[id])
      .filter((el): el is RectElement | EdgeElement => Boolean(el) && (isRectElement(el) || isEdge(el)));
    store.transact(
      styleable.map(
        (el) =>
          ({
            kind: "update",
            id: el.id,
            patch: { color: color === "default" ? undefined : color },
          }) as BoardOp
      )
    );
  }

  function reorderSelection(toFront: boolean) {
    if (store.readOnly) return;
    const members = selectedRectElements();
    if (members.length === 0) return;
    let cardEdge = toFront ? maxZ(cardLayer) : minZ(cardLayer);
    let groupEdge = toFront ? maxZ(groups) : minZ(groups);
    let strokeEdge = toFront ? maxZ(strokes) : minZ(strokes);
    const ops: BoardOp[] = [];
    // Keep relative order: front processes bottom→top, back processes top→bottom.
    const ordered = toFront ? members : [...members].reverse();
    for (const el of ordered) {
      const edge = isGroup(el) ? groupEdge : isStroke(el) ? strokeEdge : cardEdge;
      const z = toFront ? zBetween(edge, null) : zBetween(null, edge);
      if (isGroup(el)) groupEdge = z;
      else if (isStroke(el)) strokeEdge = z;
      else cardEdge = z;
      ops.push({ kind: "update", id: el.id, patch: { z } });
    }
    store.transact(ops);
  }

  // ----------------------------------------------------------------- keyboard

  function onKeyDown(e: KeyboardEvent) {
    if (isTypingTarget(e.target)) return;
    if (e.code === "Space") {
      spaceDown = true;
      e.preventDefault();
      return;
    }
    const mod = e.ctrlKey || e.metaKey;
    const key = e.key.toLowerCase();

    if (!mod) {
      if (key === "v") {
        e.preventDefault();
        selectTool("select");
      } else if (key === "h") {
        e.preventDefault();
        selectTool("pan");
      } else if (key === "p") {
        e.preventDefault();
        selectTool("pen");
      } else if (key === "e") {
        e.preventDefault();
        selectTool("eraser");
      } else if (key === "delete" || key === "backspace") {
        e.preventDefault();
        deleteSelection();
      } else if (key === "escape") {
        if (paletteDrag) {
          paletteDrag = null;
        } else if (selection.length > 0) {
          selectedIds = [];
        } else if (tool !== "select") {
          selectTool("select");
        }
      } else if (key === "enter" && soleSelected && !isStroke(soleSelected) && !isObjectRef(soleSelected)) {
        e.preventDefault();
        startCardEdit(soleSelected.id);
      } else if (key === "!" && e.shiftKey) {
        e.preventDefault();
        fitToContent();
      }
      return;
    }

    if (key === "z" && !e.shiftKey) {
      e.preventDefault();
      store.undo();
    } else if ((key === "z" && e.shiftKey) || key === "y") {
      e.preventDefault();
      store.redo();
    } else if (key === "f") {
      e.preventDefault();
      showFindBar = true;
      showMoreMenu = false;
      findIndex = 0;
    } else if (key === "c") {
      e.preventDefault();
      copySelection();
    } else if (key === "v") {
      e.preventDefault();
      pasteFromClipboard();
    } else if (key === "a") {
      e.preventDefault();
      selectedIds = allElements.filter(isRectElement).map((el) => el.id);
    } else if (key === "d") {
      e.preventDefault();
      duplicateSelection();
    } else if (key === "=" || key === "+") {
      e.preventDefault();
      zoomCentered(1.2);
    } else if (key === "-") {
      e.preventDefault();
      zoomCentered(1 / 1.2);
    } else if (key === "0") {
      e.preventDefault();
      resetView();
    }
  }

  function onKeyUp(e: KeyboardEvent) {
    if (e.code === "Space") spaceDown = false;
  }

  /** Toolbar clicks must not steal keyboard focus from the canvas (Ctrl+Z etc. keep working). */
  function keepCanvasFocus(e: PointerEvent) {
    e.preventDefault();
    surface?.focus({ preventScroll: true });
  }

  function handleMoreClick(button: HTMLButtonElement) {
    if (!showMoreMenu) {
      const rect = button.getBoundingClientRect();
      const menuWidth = 216;
      const estimatedHeight = 220;
      let left = Math.round(rect.right + 12);
      if (left + menuWidth > window.innerWidth - 8) {
        left = Math.max(8, Math.round(rect.left - menuWidth - 12));
      }
      let top = Math.round(rect.top - 5);
      if (top + estimatedHeight > window.innerHeight - 8) {
        top = Math.max(8, window.innerHeight - estimatedHeight - 8);
      }
      moreMenuPos = { top, left };
    }
    showMoreMenu = !showMoreMenu;
    showLinkPicker = false;
  }

  // Selection and edit state must not point at elements removed by undo/redo.
  $effect(() => {
    if (editingId && !store.doc.elements[editingId]) {
      editingId = null;
      createdEditing = null;
    }
    if (editingLabelId && !store.doc.elements[editingLabelId]) {
      editingLabelId = null;
    }
  });
</script>

<svelte:window
  onpointermove={onPalettePointerMove}
  onpointerup={onPalettePointerUp}
  onpointercancel={cancelPaletteDrag}
  onblur={cancelPaletteDrag}
/>

<div class="board-root" class:palette-dragging={paletteDrag?.active}>
  <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
  <div
    class="board-surface"
    class:panning
    class:pan-mode={tool === "pan" && !panning}
    class:space={spaceDown}
    class:pen={tool === "pen" && !spaceDown && !panning}
    class:eraser={tool === "eraser" && !spaceDown && !panning}
    class:obj-drag-over={isFileDragOver}
    bind:this={surface}
    tabindex="-1"
    role="application"
    aria-label="Board canvas"
    style={`--grid: ${gridSize}px; --gx: ${vp.x}px; --gy: ${vp.y}px;`}
    onpointerdown={onPointerDown}
    onpointermove={onPointerMove}
    onpointerleave={() => (hoveredElId = null)}
    onpointerup={endDrag}
    onpointercancel={endDrag}
    ondragover={onBoardDragOver}
    ondragleave={onBoardDragLeave}
    ondrop={onBoardDrop}
    ondblclick={onDblClick}
    onkeydown={onKeyDown}
    onkeyup={onKeyUp}
    onblur={() => (spaceDown = false)}
  >
    <div
      class="board-world"
      style={`transform: translate(${vp.x}px, ${vp.y}px) scale(${vp.zoom}); --inv: ${1 / vp.zoom};`}
    >
      {#each groups as el (el.id)}
        {@const r = rectFor(el)}
        {@const c = colorById(el.color)}
        <div
          class="board-group"
          class:selected={selectionSet.has(el.id)}
          class:connect-target={connectPreview?.targetId === el.id}
          data-el-id={el.id}
          style={`left:${r.x}px; top:${r.y}px; width:${r.w}px; height:${r.h}px; --c-fill:${c.fill}; --c-border:${c.border}; --header-h:${GROUP_HEADER_H}px;`}
        >
          <div class="group-border-hit top" data-el-id={el.id}></div>
          <div class="group-border-hit bottom" data-el-id={el.id}></div>
          <div class="group-border-hit left" data-el-id={el.id}></div>
          <div class="group-border-hit right" data-el-id={el.id}></div>
          <div class="group-header" data-el-id={el.id} title="Drag to move group · Double-click to rename">
            {#if editingId === el.id}
              <input
                class="group-label-input"
                type="text"
                value={el.label}
                use:focusField
                onblur={(e) => commitGroupLabel(el, e.currentTarget)}
                onkeydown={onGroupKeydown}
              />
            {:else}
              <span class="group-label" data-el-id={el.id}>{el.label}</span>
            {/if}
          </div>
          {#if soleSelected?.id === el.id}
            {#each HANDLES as h (h)}
              <div class={`resize-handle ${h}`} data-handle={h}></div>
            {/each}
            {#each SIDES as s (s)}
              <div class={`connect-handle ${s}`} data-connect={s} title="Drag to connect"></div>
            {/each}
          {/if}
        </div>
      {/each}

      <svg class="edge-layer" width="1" height="1" aria-hidden="true">
        {#each edges as el (el.id)}
          {@const g = edgeGeom(el)}
          {@const focus = edgeFocusState(el)}
          {#if g}
            <g
              data-el-id={el.id}
              class="edge"
              class:highlighted={focus === "highlighted"}
              class:dimmed={focus === "dimmed"}
            >
              <path class="edge-hit" d={g.d} stroke-width={14 / vp.zoom} />
              {#if selectionSet.has(el.id)}
                <path class="edge-halo" d={g.d} stroke-width={8 / vp.zoom} />
              {/if}
              <path
                class="edge-line"
                d={g.d}
                stroke={edgeStroke(el.color)}
                stroke-width={(focus === "highlighted" ? 2.5 : 1.75) / vp.zoom}
              />
              <polygon points={g.arrow} fill={edgeStroke(el.color)} />
            </g>
          {/if}
        {/each}
        {#if connectPreview}
          {@const pv = curveShape(
            edgeCurve(connectPreview.p0, connectPreview.fromSide, connectPreview.p1, connectPreview.toSide),
            vp.zoom
          )}
          <path
            d={pv.d}
            class="edge-preview"
            stroke-width={2 / vp.zoom}
            stroke-dasharray={`${6 / vp.zoom} ${5 / vp.zoom}`}
          />
          <polygon points={pv.arrow} class="edge-preview-arrow" />
        {/if}
      </svg>

      {#each edges as el (el.id)}
        {@const g = edgeGeom(el)}
        {@const focus = edgeFocusState(el)}
        {#if g && (el.label || editingId === el.id)}
          <div
            class="edge-label"
            class:selected={selectionSet.has(el.id)}
            class:highlighted={focus === "highlighted"}
            class:dimmed={focus === "dimmed"}
            data-el-id={el.id}
            style={`left:${g.mid.x}px; top:${g.mid.y}px;`}
          >
            {#if editingId === el.id}
              <input
                class="edge-label-input"
                type="text"
                value={el.label ?? ""}
                placeholder="Label"
                use:focusField
                onblur={(e) => commitEdgeLabel(el, e.currentTarget)}
                onkeydown={onGroupKeydown}
              />
            {:else}
              {el.label}
            {/if}
          </div>
        {/if}
      {/each}

      {#each cards as el (el.id)}
        <BoardCard
          {el}
          rect={rectFor(el)}
          selected={selectionSet.has(el.id)}
          soleSelected={soleSelected?.id === el.id}
          editing={editingId === el.id}
          editingLabel={editingLabelId === el.id}
          connectTarget={connectPreview?.targetId === el.id}
          readOnly={store.readOnly}
          cardPad={CARD_PAD}
          handles={CARD_HANDLES}
          onCommitEdit={commitCardEdit}
          onCommitLabel={commitCardLabel}
          onToggleCheckbox={toggleCardCheckbox}
          onStartEdit={startCardEdit}
          onStartLabelEdit={startCardLabelEdit}
          onFocusSurface={() => surface?.focus({ preventScroll: true })}
        />
      {/each}

      {#each objectRefs as el (el.id)}
        <BoardObjectCard
          {el}
          rect={rectFor(el)}
          obj={objectsById.get(el.objectId) ?? null}
          objType={typesById.get(objectsById.get(el.objectId)?.type_id ?? "") ?? null}
          detail={objectDetails[el.objectId]?.detail ?? null}
          loading={objectDetails[el.objectId]?.loading ?? false}
          selected={selectionSet.has(el.id)}
          soleSelected={soleSelected?.id === el.id}
          connectTarget={connectPreview?.targetId === el.id}
          handles={CARD_HANDLES}
          onOpen={(oid) => onOpenObject?.(oid)}
        />
      {/each}

      {#if marquee}
        <div
          class="marquee"
          style={`left:${marquee.x}px; top:${marquee.y}px; width:${marquee.w}px; height:${marquee.h}px;`}
        ></div>
      {/if}

      {#if paletteDrag?.active && paletteDrag.insideSurface}
        {#if paletteDrag.kind === "card"}
          <div
            class="palette-ghost palette-ghost-card"
            style={`left:${paletteDrag.wx - CARD_DEFAULT_W / 2}px; top:${paletteDrag.wy - CARD_DEFAULT_H / 2}px; width:${CARD_DEFAULT_W}px; height:${CARD_DEFAULT_H}px;`}
          >
            <span>New card</span>
          </div>
        {:else}
          <div
            class="palette-ghost palette-ghost-group"
            style={`left:${paletteDrag.wx - GROUP_DEFAULT_W / 2}px; top:${paletteDrag.wy - GROUP_DEFAULT_H / 2}px; width:${GROUP_DEFAULT_W}px; height:${GROUP_DEFAULT_H}px;`}
          >
            <span class="palette-ghost-header">Group</span>
          </div>
        {/if}
      {/if}
    </div>

    <StrokeCanvas
      {strokes}
      viewport={vp}
      {preview}
      {selectionSet}
      {erasingSet}
      {livePoints}
      liveColor={penColor}
      liveSize={penSize}
      {liveSim}
    />

    {#if loaded && !store.loadError && allElements.length === 0}
      <div class="board-empty">
        <strong>Empty board</strong>
        <span>Double-click to add a card · Drag to select · Space+drag to pan · P for pen</span>
      </div>
    {/if}

    {#if store.loadError}
      <div class="board-error" role="alert">
        {store.loadError} The board is read-only so your stored data is not overwritten.
      </div>
    {/if}
  </div>

  <BoardToolbar
    {tool}
    readOnly={store.readOnly}
    canUndo={store.canUndo}
    canRedo={store.canRedo}
    hasSelection={hasSelection}
    hasObjects={allObjects.length > 0}
    {showLinkPicker}
    {showMoreMenu}
    onSelectTool={selectTool}
    onBeginPaletteDrag={beginPaletteDrag}
    onAddCardCenter={addCardAtCenter}
    onGroup={groupSelection}
    onToggleLink={toggleLinkPicker}
    onUndo={() => store.undo()}
    onRedo={() => store.redo()}
    onMoreClick={handleMoreClick}
    onCanvasFocus={keepCanvasFocus}
  />

  {#if showPenPanel}
    <BoardPenPanel
      color={penColor}
      size={penSize}
      onColorChange={(color) => (penColor = color)}
      onSizeChange={(size) => (penSize = size)}
      onCanvasFocus={keepCanvasFocus}
    />
  {:else if showGenericSelectionPanel}
    <BoardSelectionPanel
      onColor={setSelectionColor}
      onFront={() => reorderSelection(true)}
      onBack={() => reorderSelection(false)}
      onCopy={duplicateSelection}
      onDelete={deleteSelection}
      onCanvasFocus={keepCanvasFocus}
    />
  {/if}

  {#if paletteDrag?.active && !paletteDrag.insideSurface}
    <div
      class="palette-drag-pill"
      style={`left:${paletteDrag.clientX + 12}px; top:${paletteDrag.clientY + 12}px;`}
    >
      {paletteDrag.kind === "card" ? "+ Card" : "+ Group"}
    </div>
  {/if}

  {#if cardMenuPos}
    <BoardCardMenu
      left={cardMenuPos.left}
      top={cardMenuPos.top}
      bind:menuW={cardMenuW}
      bind:menuH={cardMenuH}
      activeColor={activeCardColor}
      activeVariant={activeCardVariant}
      activeSize={activeCardSize}
      activeAlign={activeCardAlign}
      {selectedCards}
      {promotingId}
      canPromote={Boolean(onPromoteCard)}
      onColor={setSelectionColor}
      onVariant={setCardVariant}
      onSize={setCardTextSize}
      onAlign={setCardAlign}
      onEditLabel={startCardLabelEdit}
      onPromote={(card) => void promoteCardToNote(card)}
      onFront={() => reorderSelection(true)}
      onBack={() => reorderSelection(false)}
      onCopy={duplicateSelection}
      onDelete={deleteSelection}
      onCanvasFocus={keepCanvasFocus}
    />
  {/if}

  {#if showLinkPicker}
    <BoardLinkPicker
      bind:query={linkQuery}
      candidates={linkCandidates}
      {typesById}
      onPick={(objectId) => {
        const c = viewCenterWorld();
        addObjectRefAt(objectId, c.x, c.y);
      }}
      onClose={() => {
        showLinkPicker = false;
        surface?.focus({ preventScroll: true });
      }}
    />
  {/if}

  {#if objMenuPos}
    <BoardObjectMenu
      left={objMenuPos.left}
      top={objMenuPos.top}
      bind:menuW={objMenuW}
      bind:menuH={objMenuH}
      activeColor={activeObjColor}
      canOpen={selectedObjRefs.length === 1 && objectsById.has(selectedObjRefs[0].objectId)}
      onOpen={() => {
        const target = selectedObjRefs[0];
        if (target) onOpenObject?.(target.objectId);
      }}
      onColor={setSelectionColor}
      onFront={() => reorderSelection(true)}
      onBack={() => reorderSelection(false)}
      onCopy={duplicateSelection}
      onDelete={deleteSelection}
      onCanvasFocus={keepCanvasFocus}
    />
  {/if}

  {#if showMoreMenu}
    <BoardMoreMenu
      left={moreMenuPos.left}
      top={moreMenuPos.top}
      {showMinimap}
      {exportingPng}
      readOnly={store.readOnly}
      onFind={() => {
        showMoreMenu = false;
        showFindBar = true;
        findIndex = 0;
      }}
      onFit={() => {
        showMoreMenu = false;
        fitToContent();
      }}
      onToggleMinimap={() => {
        showMoreMenu = false;
        showMinimap = !showMinimap;
      }}
      onExportPng={() => void handleExportPng()}
      onExportJson={handleExportJson}
      onImportJson={() => importInputEl?.click()}
      onCanvasFocus={keepCanvasFocus}
    />
  {/if}

  <input
    bind:this={importInputEl}
    type="file"
    accept=".json,application/json"
    class="hidden-file-input"
    onchange={handleImportJsonFile}
  />

  {#if showFindBar}
    <BoardFindBar
      bind:query={findQuery}
      matchCount={findMatches.length}
      activeIndex={findIndex}
      onQueryChange={() => {
        findIndex = 0;
        if (findMatches.length > 0) jumpToElement(findMatches[0].id);
      }}
      onStep={stepFindMatch}
      onClose={() => {
        showFindBar = false;
        surface?.focus({ preventScroll: true });
      }}
    />
  {/if}

  {#if showMinimap}
    <BoardMinimap
      elements={rectElements}
      viewport={vp}
      {surfaceW}
      {surfaceH}
      onJumpTo={centerOnWorld}
    />
  {/if}

  <BoardControls
    {showMinimap}
    {zoomPercent}
    canZoomOut={vp.zoom > MIN_ZOOM}
    canZoomIn={vp.zoom < MAX_ZOOM}
    onToggleMinimap={() => (showMinimap = !showMinimap)}
    onFit={fitToContent}
    onZoomOut={() => zoomCentered(1 / 1.2)}
    onZoomIn={() => zoomCentered(1.2)}
    onReset={resetView}
    onCanvasFocus={keepCanvasFocus}
  />
</div>

<style>
  .board-root {
    position: relative;
    flex: 1;
    min-height: 0;
    min-width: 0;
    overflow: hidden;
    background: var(--bg-canvas);
  }

  .board-root.palette-dragging,
  .board-root.palette-dragging * {
    cursor: grabbing !important;
  }

  .board-surface {
    position: absolute;
    inset: 0;
    overflow: hidden;
    outline: none;
    touch-action: none;
    cursor: default;
    user-select: none;
    background-color: var(--bg-canvas);
    background-image: radial-gradient(circle, rgba(var(--ink-rgb), 0.12) 1px, transparent 1.3px);
    background-size: var(--grid) var(--grid);
    background-position: var(--gx) var(--gy);
  }

  .board-surface.pen {
    cursor: crosshair;
  }

  .board-surface.eraser {
    cursor: cell;
  }

  .board-surface.pan-mode,
  .board-surface.space {
    cursor: grab;
  }

  .board-surface.panning {
    cursor: grabbing;
  }

  .board-surface.obj-drag-over {
    box-shadow: inset 0 0 0 2px var(--accent-blue);
  }

  .board-world {
    position: absolute;
    left: 0;
    top: 0;
    width: 0;
    height: 0;
    transform-origin: 0 0;
    will-change: transform;
  }

  /* ---- groups: only the external label, border edges, and handles are interactive so the body is click-through ---- */
  .board-group {
    position: absolute;
    pointer-events: none;
    border: calc(1.5px * var(--inv)) dashed var(--c-border);
    border-radius: 12px;
    background: color-mix(in srgb, var(--c-fill) 55%, transparent);
  }

  .board-group.selected {
    border-style: solid;
  }

  .group-border-hit {
    position: absolute;
    pointer-events: auto;
    cursor: move;
  }

  .group-border-hit.top {
    left: 0;
    right: 0;
    top: calc(-5px * var(--inv));
    height: calc(10px * var(--inv));
  }

  .group-border-hit.bottom {
    left: 0;
    right: 0;
    bottom: calc(-5px * var(--inv));
    height: calc(10px * var(--inv));
  }

  .group-border-hit.left {
    top: 0;
    bottom: 0;
    left: calc(-5px * var(--inv));
    width: calc(10px * var(--inv));
  }

  .group-border-hit.right {
    top: 0;
    bottom: 0;
    right: calc(-5px * var(--inv));
    width: calc(10px * var(--inv));
  }

  .group-header {
    position: absolute;
    left: 0;
    bottom: calc(100% + 5px);
    max-width: 100%;
    pointer-events: auto;
    display: inline-flex;
    align-items: center;
    padding: 0 2px;
    cursor: move;
  }

  .group-label {
    font-size: 12.5px;
    font-weight: 600;
    letter-spacing: 0.005em;
    color: var(--text-muted);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    text-shadow: 0 0 6px var(--bg-canvas), 0 0 3px var(--bg-canvas);
    transition: color 120ms ease;
  }

  .board-group:hover .group-label,
  .board-group.selected .group-label {
    color: var(--text-secondary);
  }

  .group-label-input {
    width: 180px;
    padding: 1px 5px;
    margin-left: -5px;
    background: var(--bg-surface);
    border: calc(1px * var(--inv)) solid var(--accent-blue);
    border-radius: 4px;
    outline: none;
    color: var(--text-primary);
    font: inherit;
    font-size: 12.5px;
    font-weight: 600;
    user-select: text;
  }

  .board-group.selected {
    outline: calc(2px * var(--inv)) solid var(--accent-blue);
    outline-offset: calc(2px * var(--inv));
  }

  .resize-handle {
    position: absolute;
    pointer-events: auto;
    width: calc(11px * var(--inv));
    height: calc(11px * var(--inv));
    background: var(--bg-canvas);
    border: calc(1.5px * var(--inv)) solid var(--accent-blue);
    border-radius: calc(3px * var(--inv));
    z-index: 2;
  }

  .resize-handle.nw {
    left: calc(-6px * var(--inv));
    top: calc(-6px * var(--inv));
    cursor: nwse-resize;
  }

  .resize-handle.ne {
    right: calc(-6px * var(--inv));
    top: calc(-6px * var(--inv));
    cursor: nesw-resize;
  }

  .resize-handle.sw {
    left: calc(-6px * var(--inv));
    bottom: calc(-6px * var(--inv));
    cursor: nesw-resize;
  }

  .resize-handle.se {
    right: calc(-6px * var(--inv));
    bottom: calc(-6px * var(--inv));
    cursor: nwse-resize;
  }

  .edge-layer {
    position: absolute;
    left: 0;
    top: 0;
    overflow: visible;
    pointer-events: none;
  }

  .edge-hit {
    fill: none;
    stroke: transparent;
    pointer-events: stroke;
    cursor: pointer;
  }

  .edge-halo {
    fill: none;
    stroke: var(--accent-blue);
    stroke-opacity: 0.35;
    stroke-linecap: round;
    pointer-events: none;
  }

  .edge {
    opacity: var(--edge-opacity);
    transition: opacity 150ms ease;
  }

  .edge.highlighted {
    opacity: 1;
  }

  .edge.dimmed {
    opacity: 0.1;
  }

  .edge-line {
    fill: none;
    stroke-linecap: round;
    pointer-events: none;
    transition: stroke-width 150ms ease;
  }

  .edge-preview {
    fill: none;
    stroke: var(--accent-blue);
  }

  .edge-preview-arrow {
    fill: var(--accent-blue);
  }

  .edge-label {
    position: absolute;
    transform: translate(-50%, -50%) scale(var(--inv));
    transform-origin: center;
    padding: 2px 8px;
    border-radius: 999px;
    background: var(--bg-elevated);
    border: 1px solid var(--border-strong);
    color: var(--text-primary);
    font-size: 12px;
    font-weight: 500;
    white-space: nowrap;
    cursor: pointer;
    opacity: var(--edge-label-opacity);
    box-shadow: var(--shadow-xs);
    transition:
      opacity 150ms ease,
      color 150ms ease,
      border-color 150ms ease;
  }

  .edge-label.dimmed {
    opacity: 0.08;
  }

  .edge-label.highlighted {
    opacity: 1;
    z-index: 5;
    color: var(--text-primary);
    box-shadow: var(--shadow-sm);
  }

  .edge-label.selected {
    opacity: 1;
    z-index: 6;
    border-color: var(--accent-blue);
    color: var(--text-primary);
  }

  .edge-label-input {
    width: 120px;
    background: transparent;
    border: none;
    outline: none;
    color: var(--text-primary);
    font: inherit;
    text-align: center;
    user-select: text;
  }

  .connect-handle {
    position: absolute;
    pointer-events: auto;
    width: calc(12px * var(--inv));
    height: calc(12px * var(--inv));
    border-radius: 50%;
    background: var(--accent-blue);
    border: calc(2px * var(--inv)) solid var(--bg-canvas);
    cursor: crosshair;
    z-index: 3;
  }

  .connect-handle.top {
    left: 50%;
    top: calc(-32px * var(--inv));
    transform: translateX(-50%);
  }

  .connect-handle.bottom {
    left: 50%;
    bottom: calc(-20px * var(--inv));
    transform: translateX(-50%);
  }

  .connect-handle.left {
    top: 50%;
    left: calc(-20px * var(--inv));
    transform: translateY(-50%);
  }

  .connect-handle.right {
    top: 50%;
    right: calc(-20px * var(--inv));
    transform: translateY(-50%);
  }

  .board-group.connect-target {
    outline: calc(2px * var(--inv)) dashed var(--accent-green);
    outline-offset: calc(2px * var(--inv));
  }

  .marquee {
    position: absolute;
    pointer-events: none;
    border: calc(1px * var(--inv)) solid var(--accent-blue);
    background: rgba(59, 130, 246, 0.1);
    border-radius: calc(2px * var(--inv));
  }

  /* ---- palette drag ghost ---- */
  .palette-ghost {
    position: absolute;
    pointer-events: none;
    border: calc(1.5px * var(--inv)) dashed var(--accent-blue);
    background: rgba(59, 130, 246, 0.12);
    border-radius: 10px;
    display: flex;
    color: #93c5fd;
    font-size: 13px;
    font-weight: 500;
  }

  .palette-ghost-card {
    align-items: center;
    justify-content: center;
  }

  .palette-ghost-group {
    border-radius: 12px;
    background: rgba(59, 130, 246, 0.06);
  }

  .palette-ghost-header {
    position: absolute;
    left: 0;
    bottom: calc(100% + 5px);
    font-size: 12.5px;
    font-weight: 600;
    opacity: 0.9;
  }

  .palette-drag-pill {
    position: fixed;
    pointer-events: none;
    z-index: 50;
    padding: 5px 10px;
    border-radius: var(--radius-sm);
    border: 1px solid var(--accent-blue);
    background: rgba(24, 24, 24, 0.96);
    color: #93c5fd;
    font-size: 12.5px;
    font-weight: 500;
    box-shadow: 0 8px 20px rgba(0, 0, 0, 0.45);
  }

  /* ---- overlays ---- */
  .board-empty {
    position: absolute;
    left: 50%;
    top: 50%;
    transform: translate(-50%, -50%);
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 4px;
    color: var(--text-muted);
    font-size: 13px;
    pointer-events: none;
    user-select: none;
  }

  .board-empty strong {
    color: var(--text-secondary);
    font-weight: 600;
    font-size: 15px;
  }

  .board-error {
    position: absolute;
    top: 56px;
    left: 50%;
    transform: translateX(-50%);
    max-width: min(560px, 90%);
    padding: 8px 12px;
    border-radius: var(--radius-md);
    border: 1px solid var(--border-strong);
    background: var(--bg-surface);
    color: var(--text-primary);
    font-size: 13px;
  }
</style>
