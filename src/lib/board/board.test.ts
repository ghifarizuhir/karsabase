import { describe, expect, it } from "vitest";
import {
  cardTextToNote,
  continueListOnEnter,
  parseCardBlocks,
  splitUrls,
  toggleCheckboxLine,
  wrapSelection,
} from "./cardMarkdown";
import {
  buildPastedElements,
  copyBoardElements,
  hasBoardClipboard,
} from "./clipboard";
import {
  BOARD_COLORS,
  CARD_DEFAULT_H,
  CARD_DEFAULT_W,
  CARD_MIN_H,
  CARD_MIN_W,
  colorById,
  inkColor,
  isCard,
  isEdge,
  isGroup,
  isObjectRef,
  isRectElement,
  isStroke,
  makeCard,
  makeEdge,
  makeGroup,
  makeObjectRef,
  makeStroke,
  rectOf,
  type EdgeElement,
} from "./elements";
import {
  curveEndDirection,
  curveMidpoint,
  distToSegment,
  edgeCurve,
  nearestSide,
  oppositeSide,
  polylineHit,
  rectContains,
  rectFromPoints,
  rectsIntersect,
  resizeRect,
  sideAnchor,
  sideNormal,
  unionRects,
} from "./geometry";
import { applyOp, OpHistory, type BoardOp } from "./ops";
import { normalizeStrokePoints, strokeOutlinePath } from "./stroke";
import {
  BOARD_SCHEMA_VERSION,
  clampZoom,
  emptyBoardDoc,
  MAX_ZOOM,
  MIN_ZOOM,
  parseBoardDoc,
  serializeBoardDoc,
} from "./types";
import { compareZ, zBetween } from "./zindex";

describe("board/types", () => {
  it("creates an empty document and clamps zoom", () => {
    const doc = emptyBoardDoc();
    expect(doc).toEqual({ v: BOARD_SCHEMA_VERSION, viewport: { x: 0, y: 0, zoom: 1 }, elements: {} });
    expect(clampZoom(0)).toBe(MIN_ZOOM);
    expect(clampZoom(100)).toBe(MAX_ZOOM);
    expect(clampZoom(Number.NaN)).toBe(1);
  });

  it("parses empty, malformed, newer and legacy documents", () => {
    expect(parseBoardDoc("")).toEqual({ doc: emptyBoardDoc(), error: null });
    expect(parseBoardDoc("not json").error).toMatch(/Could not read board data/);
    expect(parseBoardDoc("[]").error).toMatch(/Could not read board data/);
    const newer = parseBoardDoc(JSON.stringify({ v: 99, viewport: {}, elements: {} }));
    expect(newer.error).toMatch(/newer version/);
    expect(newer.doc).toEqual(emptyBoardDoc());
    const parsed = parseBoardDoc(
      JSON.stringify({
        v: 1,
        viewport: { x: "bad", y: 4, zoom: 999 },
        elements: {
          a: { type: "card", x: 1, y: 2 },
          broken: { x: 1 },
        },
      })
    );
    expect(parsed.error).toBeNull();
    expect(parsed.doc.viewport).toEqual({ x: 0, y: 4, zoom: MAX_ZOOM });
    expect(parsed.doc.elements.a).toEqual({ id: "a", type: "card", x: 1, y: 2, z: "a0" });
    expect(parsed.doc.elements.broken).toBeUndefined();
    expect(parseBoardDoc(serializeBoardDoc(parsed.doc)).doc).toEqual(parsed.doc);
  });
});

describe("board/ops + history", () => {
  const card = makeCard({ x: 10, y: 20, z: "a0", text: "hello" });

  it("applies add/remove/update and returns inverses", () => {
    const doc = emptyBoardDoc();
    const invAdd = applyOp(doc, { kind: "add", element: card })!;
    expect(invAdd).toEqual({ kind: "remove", id: card.id });
    expect(doc.elements[card.id]).toEqual(card);
    expect(applyOp(doc, { kind: "add", element: card })).toBeNull();

    const invUpdate = applyOp(doc, { kind: "update", id: card.id, patch: { text: "changed", id: "ignored" } })!;
    expect(invUpdate).toEqual({ kind: "update", id: card.id, patch: { text: "hello" } });
    expect(doc.elements[card.id].text).toBe("changed");
    expect(doc.elements[card.id].id).toBe(card.id);

    applyOp(doc, invUpdate);
    expect(doc.elements[card.id].text).toBe("hello");

    const invRemove = applyOp(doc, { kind: "remove", id: card.id })!;
    expect(invRemove).toEqual({ kind: "add", element: doc.elements[card.id] ?? card });
    expect(doc.elements[card.id]).toBeUndefined();
    expect(applyOp(doc, { kind: "remove", id: "missing" })).toBeNull();
    expect(applyOp(doc, { kind: "update", id: "missing", patch: { text: "x" } })).toBeNull();
  });

  it("undoes and redoes transactions in order", () => {
    const doc = emptyBoardDoc();
    const history = new OpHistory();
    const run = (ops: BoardOp[]) => {
      const inverses: BoardOp[] = [];
      for (const op of ops) {
        const inv = applyOp(doc, op);
        if (inv) inverses.push(inv);
      }
      history.record(inverses);
    };
    expect(history.canUndo).toBe(false);
    run([{ kind: "add", element: card }]);
    run([{ kind: "update", id: card.id, patch: { text: "v2" } }]);
    expect(history.canUndo).toBe(true);
    expect(history.canRedo).toBe(false);
    history.undo(doc);
    expect(doc.elements[card.id].text).toBe("hello");
    expect(history.canRedo).toBe(true);
    history.undo(doc);
    expect(doc.elements[card.id]).toBeUndefined();
    history.redo(doc);
    expect(doc.elements[card.id].text).toBe("hello");
    history.redo(doc);
    expect(doc.elements[card.id].text).toBe("v2");
    expect(history.redo(doc)).toBe(false);
    history.clear();
    expect(history.canUndo).toBe(false);
  });

  it("bounds history by limit", () => {
    const doc = emptyBoardDoc();
    const history = new OpHistory(2);
    const el = makeCard({ x: 0, y: 0, z: "a0", text: "0" });
    applyOp(doc, { kind: "add", element: el });
    for (let i = 1; i <= 3; i++) {
      history.record([applyOp(doc, { kind: "update", id: el.id, patch: { text: String(i) } })!]);
    }
    expect(history.undo(doc)).toBe(true);
    expect(history.undo(doc)).toBe(true);
    expect(history.undo(doc)).toBe(false);
    expect(doc.elements[el.id].text).toBe("1");
  });
});

describe("board/zindex", () => {
  it("generates ordered keys between bounds", () => {
    expect(compareZ("a", "b")).toBe(-1);
    expect(compareZ("a", "a")).toBe(0);
    const first = zBetween(null, null);
    const mid = zBetween(first, null);
    expect(first < mid).toBe(true);
    const between = zBetween(first, mid);
    expect(first < between && between < mid).toBe(true);
    const before = zBetween(null, first);
    expect(before < first).toBe(true);
    // Repeated insertions at the bottom keep a strict order.
    let lo: string | null = null;
    let prev = zBetween(null, null);
    for (let i = 0; i < 20; i++) {
      const next = zBetween(lo, prev);
      expect(next < prev).toBe(true);
      prev = next;
    }
    expect(() => zBetween("b", "a")).toThrow();
  });
});

describe("board/elements", () => {
  it("constructs elements with defaults and type guards", () => {
    const card = makeCard({ x: 1, y: 2, z: "a0" });
    expect(card).toMatchObject({ type: "card", x: 1, y: 2, z: "a0", w: CARD_DEFAULT_W, h: CARD_DEFAULT_H, text: "" });
    const group = makeGroup({ x: 0, y: 0, w: 200, h: 120, z: "a1" });
    expect(group).toMatchObject({ type: "group", label: "Group" });
    const ref = makeObjectRef({ x: 0, y: 0, objectId: "obj", z: "a2" });
    expect(ref).toMatchObject({ type: "object", objectId: "obj" });
    const stroke = makeStroke({ x: 0, y: 0, w: 10, h: 10, points: [1, 2, 0.5], size: 4, sim: true, z: "a3" });
    expect(stroke.type).toBe("stroke");
    const edge = makeEdge({ from: { id: card.id, side: "right" }, to: { id: group.id, side: "left" }, z: "a4" });
    expect(isEdge(edge)).toBe(true);
    expect(isCard(card)).toBe(true);
    expect(isGroup(group)).toBe(true);
    expect(isObjectRef(ref)).toBe(true);
    expect(isStroke(stroke)).toBe(true);
    expect(isRectElement(card)).toBe(true);
    expect(isRectElement(edge)).toBe(false);
    expect(rectOf(card)).toEqual({ x: 1, y: 2, w: CARD_DEFAULT_W, h: CARD_DEFAULT_H });
    expect(new Set(BOARD_COLORS.map((c) => c.id)).size).toBe(BOARD_COLORS.length);
    expect(colorById("nope").id).toBe("default");
    expect(colorById("red").id).toBe("red");
    expect(inkColor(undefined)).toBe("#ececec");
    expect(inkColor("red")).toBe(colorById("red").border);
  });
});

describe("board/geometry", () => {
  it("handles rect intersection, containment, union and points", () => {
    const a = { x: 0, y: 0, w: 10, h: 10 };
    expect(rectsIntersect(a, { x: 5, y: 5, w: 10, h: 10 })).toBe(true);
    expect(rectsIntersect(a, { x: 10, y: 0, w: 5, h: 5 })).toBe(false);
    expect(rectContains({ x: 0, y: 0, w: 20, h: 20 }, a)).toBe(true);
    expect(rectContains(a, { x: 0, y: 0, w: 20, h: 20 })).toBe(false);
    expect(unionRects([])).toBeNull();
    expect(unionRects([a, { x: 20, y: 5, w: 10, h: 10 }])).toEqual({ x: 0, y: 0, w: 30, h: 15 });
    expect(rectFromPoints(10, 20, 4, 8)).toEqual({ x: 4, y: 8, w: 6, h: 12 });
  });

  it("measures distances and polyline hits", () => {
    const p = { x: 5, y: 3 };
    expect(distToSegment(p, { x: 0, y: 0 }, { x: 10, y: 0 })).toBe(3);
    expect(distToSegment(p, { x: 5, y: 5 }, { x: 5, y: 5 })).toBe(2);
    expect(polylineHit([], 0, 0, p, 1)).toBe(false);
    expect(polylineHit([5, 3, 0.5], 0, 0, { x: 5, y: 4 }, 2)).toBe(true);
    expect(polylineHit([0, 0, 0.5, 10, 0, 0.5], 0, 0, { x: 5, y: 1 }, 2)).toBe(true);
    expect(polylineHit([0, 0, 0.5, 10, 0, 0.5], 0, 0, { x: 5, y: 5 }, 2)).toBe(false);
  });

  it("computes anchors, normals, sides and curves", () => {
    const r = { x: 10, y: 20, w: 100, h: 60 };
    expect(sideAnchor(r, "top")).toEqual({ x: 60, y: 20 });
    expect(sideAnchor(r, "right")).toEqual({ x: 110, y: 50 });
    expect(sideAnchor(r, "bottom")).toEqual({ x: 60, y: 80 });
    expect(sideAnchor(r, "left")).toEqual({ x: 10, y: 50 });
    expect(sideNormal("top")).toEqual({ x: 0, y: -1 });
    expect(sideNormal("left")).toEqual({ x: -1, y: 0 });
    for (const side of ["top", "right", "bottom", "left"] as const) {
      expect(oppositeSide(oppositeSide(side))).toBe(side);
    }
    expect(nearestSide(r, { x: 60, y: 10 })).toBe("top");
    expect(nearestSide(r, { x: 200, y: 50 })).toBe("right");

    const c = edgeCurve({ x: 0, y: 0 }, "right", { x: 200, y: 0 }, "left");
    expect(c.p0).toEqual({ x: 0, y: 0 });
    expect(c.c1).toEqual({ x: 80, y: 0 });
    expect(c.c2).toEqual({ x: 120, y: 0 });
    expect(curveMidpoint(c)).toEqual({ x: 100, y: 0 });
    expect(curveEndDirection(c)).toEqual({ x: 1, y: 0 });
    const free = edgeCurve({ x: 0, y: 0 }, "bottom", { x: 0, y: 100 }, null);
    expect(free.c2).toEqual({ x: 0, y: 100 });
    expect(free.c1.y).toBeGreaterThan(0);
  });

  it("resizes rects from handles while enforcing minimum size", () => {
    const r = { x: 100, y: 100, w: 200, h: 100 };
    expect(resizeRect(r, "se", 20, 10, CARD_MIN_W, CARD_MIN_H)).toEqual({ x: 100, y: 100, w: 220, h: 110 });
    expect(resizeRect(r, "nw", 10, 20, CARD_MIN_W, CARD_MIN_H)).toEqual({ x: 110, y: 120, w: 190, h: 80 });
    expect(resizeRect(r, "e", -500, 0, CARD_MIN_W, CARD_MIN_H)).toEqual({ x: 100, y: 100, w: CARD_MIN_W, h: 100 });
    expect(resizeRect(r, "w", 500, 0, CARD_MIN_W, CARD_MIN_H)).toEqual({ x: 300 - CARD_MIN_W, y: 100, w: CARD_MIN_W, h: 100 });
    expect(resizeRect(r, "ne", 0, -500, CARD_MIN_W, CARD_MIN_H)).toEqual({ x: 100, y: -400, w: 200, h: 600 });
    expect(resizeRect(r, "ne", 0, 500, CARD_MIN_W, CARD_MIN_H)).toEqual({ x: 100, y: 200 - CARD_MIN_H, w: 200, h: CARD_MIN_H });
    expect(resizeRect(r, "se", 0, -500, CARD_MIN_W, CARD_MIN_H)).toEqual({ x: 100, y: 100, w: 200, h: CARD_MIN_H });
  });
});

describe("board/clipboard", () => {
  it("copies selected rects plus edges between them and pastes with remapped ids", () => {
    const a = makeCard({ x: 0, y: 0, z: "a0", text: "A" });
    const b = makeCard({ x: 100, y: 0, z: "a1", text: "B" });
    const c = makeCard({ x: 200, y: 0, z: "a2", text: "C" });
    const edgeAB: EdgeElement = makeEdge({ from: { id: a.id, side: "right" }, to: { id: b.id, side: "left" }, z: "a3" });
    const edgeBC = makeEdge({ from: { id: b.id, side: "right" }, to: { id: c.id, side: "left" }, z: "a4" });
    const all = [a, b, c, edgeAB, edgeBC];

    // An empty selection leaves the clipboard unchanged (nothing stored yet).
    expect(copyBoardElements("board-1", all, [])).toBe(0);

    expect(copyBoardElements("board-1", all, [a.id, b.id])).toBe(3);
    expect(hasBoardClipboard()).toBe(true);

    const sameBoard = buildPastedElements("board-1", { x: 0, y: 0 })!;
    expect(sameBoard.elements).toHaveLength(3);
    const pastedCards = sameBoard.elements.filter(isCard);
    expect(pastedCards.map((el) => [el.x, el.y])).toEqual([
      [28, 28],
      [128, 28],
    ]);
    expect(pastedCards.every((el) => el.id !== a.id && el.id !== b.id)).toBe(true);
    expect(sameBoard.selectIds).toEqual(pastedCards.map((el) => el.id));
    const pastedEdge = sameBoard.elements.find(isEdge)!;
    expect(sameBoard.selectIds).not.toContain(pastedEdge.id);
    expect(pastedEdge.from.id).toBe(pastedCards[0].id);
    expect(pastedEdge.to.id).toBe(pastedCards[1].id);

    const otherBoard = buildPastedElements("board-2", { x: 500, y: 600 })!;
    const centered = otherBoard.elements.filter(isCard);
    // Source rects span x 0..340 (center 170) and y 0..110 (center 55).
    expect(centered.map((el) => [el.x, el.y])).toEqual([
      [330, 545],
      [430, 545],
    ]);
  });
});

describe("board/cardMarkdown", () => {
  it("parses card blocks", () => {
    expect(parseCardBlocks("")).toEqual([]);
    expect(
      parseCardBlocks("# Title\n## H2\n### H3\n- [x] done\n[ ] open\n- bullet\n* star\n12. num\n> quote\n---\n***\ntext\n")
    ).toEqual([
      { kind: "heading", level: 1, text: "Title", lineIndex: 0 },
      { kind: "heading", level: 2, text: "H2", lineIndex: 1 },
      { kind: "heading", level: 3, text: "H3", lineIndex: 2 },
      { kind: "checkbox", checked: true, text: "done", lineIndex: 3 },
      { kind: "checkbox", checked: false, text: "open", lineIndex: 4 },
      { kind: "bullet", text: "bullet", lineIndex: 5 },
      { kind: "bullet", text: "star", lineIndex: 6 },
      { kind: "numbered", marker: "12.", text: "num", lineIndex: 7 },
      { kind: "quote", text: "quote", lineIndex: 8 },
      { kind: "divider", lineIndex: 9 },
      { kind: "divider", lineIndex: 10 },
      { kind: "paragraph", text: "text", lineIndex: 11 },
      { kind: "empty", lineIndex: 12 },
    ]);
  });

  it("toggles checkboxes on a line", () => {
    expect(toggleCheckboxLine("- [ ] one\n- [x] two", 0)).toBe("- [x] one\n- [x] two");
    expect(toggleCheckboxLine("- [ ] one\n- [X] two", 1)).toBe("- [ ] one\n- [ ] two");
    expect(toggleCheckboxLine("plain", 0)).toBe("plain");
    expect(toggleCheckboxLine("a", 5)).toBe("a");
  });

  it("continues lists on Enter and removes empty items", () => {
    expect(continueListOnEnter("- [x] done", 10, 10)).toEqual({
      value: "- [x] done\n- [ ] ",
      selectionStart: 17,
      selectionEnd: 17,
    });
    expect(continueListOnEnter("- [ ] ", 6, 6)).toEqual({ value: "", selectionStart: 0, selectionEnd: 0 });
    expect(continueListOnEnter("- one", 5, 5)).toEqual({ value: "- one\n- ", selectionStart: 8, selectionEnd: 8 });
    expect(continueListOnEnter("- item\n- ", 9, 9)).toEqual({ value: "- item\n", selectionStart: 7, selectionEnd: 7 });
    expect(continueListOnEnter("1. one", 6, 6)).toEqual({ value: "1. one\n2. ", selectionStart: 10, selectionEnd: 10 });
    expect(continueListOnEnter("> quote", 7, 7)).toEqual({ value: "> quote\n> ", selectionStart: 10, selectionEnd: 10 });
    expect(continueListOnEnter("3. ", 3, 3)).toEqual({ value: "", selectionStart: 0, selectionEnd: 0 });
    expect(continueListOnEnter("paragraph", 9, 9)).toBeNull();
    expect(continueListOnEnter("- one", 1, 4)).toBeNull();
  });

  it("wraps and unwraps selections", () => {
    const wrapped = wrapSelection("hello world", 6, 11, "**");
    expect(wrapped).toEqual({ value: "hello **world**", selectionStart: 8, selectionEnd: 13 });
    expect(wrapSelection(wrapped.value, wrapped.selectionStart, wrapped.selectionEnd, "**")).toEqual({
      value: "hello world",
      selectionStart: 6,
      selectionEnd: 11,
    });
  });

  it("splits URLs and trims trailing punctuation", () => {
    expect(splitUrls("see https://example.com, and http://a.b/c?d=1.")).toEqual([
      { kind: "text", text: "see " },
      { kind: "url", text: "https://example.com" },
      { kind: "text", text: ", and " },
      { kind: "url", text: "http://a.b/c?d=1" },
      { kind: "text", text: "." },
    ]);
    expect(splitUrls("no links here")).toEqual([{ kind: "text", text: "no links here" }]);
  });

  it("converts card text into a note title and blocks", () => {
    const note = cardTextToNote("# My Note\n\n- [x] done\n- item\n1. one\n> quote\n---\npara");
    expect(note.title).toBe("My Note");
    expect(note.blocks).toEqual([
      { block_type: "todo", text: "done", checked: true },
      { block_type: "bullet_list", text: "item" },
      { block_type: "numbered_list", text: "one" },
      { block_type: "quote", text: "quote" },
      { block_type: "divider", text: "" },
      { block_type: "paragraph", text: "para" },
    ]);
    expect(cardTextToNote("first line\nsecond line")).toEqual({
      title: "first line",
      blocks: [{ block_type: "paragraph", text: "second line" }],
    });
    expect(cardTextToNote("")).toEqual({
      title: "Untitled note",
      blocks: [{ block_type: "paragraph", text: "" }],
    });
    expect(cardTextToNote("## Sub\nbody").title).toBe("Sub");
  });
});

describe("board/stroke", () => {
  it("normalizes stroke points into a padded relative bounding box", () => {
    expect(normalizeStrokePoints([], 4)).toBeNull();
    const s = normalizeStrokePoints([10, 20, 0.5, 30, 40, 2], 4)!;
    // pad = max(4, 4*0.75+2) = 5
    expect(s).toEqual({ x: 5, y: 15, w: 30, h: 30, points: [5, 5, 0.5, 25, 25, 1] });
    const tiny = normalizeStrokePoints([0, 0, 0.01], 8)!;
    expect(tiny.w).toBe(16);
    expect(tiny.h).toBe(16);
    expect(tiny.points[2]).toBe(0.05);
  });

  it("builds an SVG path from stroke points", () => {
    const path = strokeOutlinePath([5, 5, 0.5, 25, 25, 0.5], 4, true, true);
    expect(path.startsWith("M")).toBe(true);
    expect(path.endsWith("Z")).toBe(true);
    expect(strokeOutlinePath([], 4, true)).toBe("");
  });
});
