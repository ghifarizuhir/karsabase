import { describe, expect, it } from "vitest";
import { curveShape, edgeGeometry, edgeStroke } from "./edges";
import { makeCard, makeEdge, makeGroup, makeObjectRef, makeStroke } from "./elements";
import { edgeCurve } from "./geometry";
import { findStrokeAtPoint, marqueeHitsElement, pointerPressure } from "./hitTest";
import { edgeMidpoint, findBoardMatches } from "./search";
import type { BoardElement } from "./types";

describe("board/edges", () => {
  it("resolves edge stroke colors", () => {
    expect(edgeStroke(undefined)).toBe("#8b8b8b");
    expect(edgeStroke("default")).toBe("#8b8b8b");
    expect(edgeStroke("red")).toMatch(/^#/);
    expect(edgeStroke("red")).not.toBe("#8b8b8b");
  });

  it("builds arrow geometry that scales with zoom", () => {
    const c = edgeCurve({ x: 0, y: 0 }, "right", { x: 200, y: 0 }, "left");
    const shape = curveShape(c, 1);
    expect(shape.d.startsWith("M 0 0 C")).toBe(true);
    expect(shape.mid).toEqual({ x: 100, y: 0 });
    expect(shape.arrow.split(" ")).toHaveLength(3);
    // At 2x zoom the arrowhead is half as long in world units.
    const zoomed = curveShape(c, 2);
    const tipX = Number(zoomed.arrow.split(" ")[0].split(",")[0]);
    expect(tipX).toBe(200);
    expect(zoomed.d).not.toBe(shape.d);
  });

  it("computes edge geometry from elements and returns null for missing endpoints", () => {
    const a = makeCard({ x: 0, y: 0, z: "a0" });
    const b = makeCard({ x: 200, y: 0, z: "a1" });
    const edge = makeEdge({ from: { id: a.id, side: "right" }, to: { id: b.id, side: "left" }, z: "a2" });
    const elements: Record<string, BoardElement> = { [a.id]: a, [b.id]: b, [edge.id]: edge };
    const geom = edgeGeometry(elements, edge, 1);
    expect(geom).not.toBeNull();
    expect(geom!.mid).toEqual({ x: 220, y: 55 });
    // Live preview override shifts the target.
    const shifted = edgeGeometry(elements, edge, 1, (el) =>
      el.id === b.id ? { x: 400, y: 0, w: 240, h: 110 } : { x: el.x, y: el.y, w: el.w, h: el.h }
    );
    expect(shifted!.mid.x).toBeGreaterThan(geom!.mid.x);
    const broken = { ...edge, to: { ...edge.to, id: "missing" } };
    expect(edgeGeometry(elements, broken, 1)).toBeNull();
  });
});

describe("board/search", () => {
  const card = makeCard({ x: 0, y: 0, z: "a0", text: "Hello World\nsecond line" });
  const labeled = makeCard({ x: 0, y: 0, z: "a1", text: "body", label: "Roadmap" });
  const group = makeGroup({ x: 0, y: 0, w: 300, h: 200, z: "a2", label: "Planning" });
  const ref = makeObjectRef({ x: 0, y: 0, objectId: "obj1", z: "a3" });
  const edge = makeEdge({ from: { id: card.id, side: "right" }, to: { id: labeled.id, side: "left" }, z: "a4", label: "blocks" });
  const elements = [card, labeled, group, ref, edge];
  const objectsById = new Map([["obj1", { title: "Spec Doc", type_id: "t1" }]]);
  const typesById = new Map([["t1", { name: "Document" }]]);

  it("returns nothing for blank queries", () => {
    expect(findBoardMatches(elements, "  ", objectsById, typesById)).toEqual([]);
  });

  it("matches cards by text/label, groups, linked objects and edges", () => {
    expect(findBoardMatches(elements, "hello", objectsById, typesById)).toEqual([
      { id: card.id, label: "Hello World" },
    ]);
    expect(findBoardMatches(elements, "roadmap", objectsById, typesById)).toEqual([
      { id: labeled.id, label: "Roadmap" },
    ]);
    expect(findBoardMatches(elements, "plan", objectsById, typesById)).toEqual([
      { id: group.id, label: "Planning" },
    ]);
    expect(findBoardMatches(elements, "spec", objectsById, typesById)).toEqual([
      { id: ref.id, label: "Spec Doc" },
    ]);
    expect(findBoardMatches(elements, "document", objectsById, typesById)).toEqual([
      { id: ref.id, label: "Spec Doc" },
    ]);
    expect(findBoardMatches(elements, "blocks", objectsById, typesById)).toEqual([
      { id: edge.id, label: "blocks" },
    ]);
    expect(findBoardMatches(elements, "zzz", objectsById, typesById)).toEqual([]);
  });

  it("computes edge midpoints and tolerates missing endpoints", () => {
    const a = makeCard({ x: 0, y: 0, z: "a0" });
    const b = makeCard({ x: 100, y: 0, z: "a1" });
    const e = makeEdge({ from: { id: a.id, side: "right" }, to: { id: b.id, side: "left" }, z: "a2" });
    const elementsMap: Record<string, BoardElement> = { [a.id]: a, [b.id]: b, [e.id]: e };
    const mid = edgeMidpoint(elementsMap, e);
    expect(mid).not.toBeNull();
    expect(mid!.y).toBeCloseTo(55);
    expect(edgeMidpoint(elementsMap, { ...e, to: { ...e.to, id: "missing" } })).toBeNull();
  });
});

describe("board/hitTest", () => {
  it("marquee selects rects on intersection but groups only on full contain or border/header", () => {
    const card = makeCard({ x: 100, y: 100, z: "a0" });
    const group = makeGroup({ x: 100, y: 100, w: 300, h: 200, z: "a1" });
    const inside = { x: 150, y: 150, w: 20, h: 20 };
    // Inside the group body: hits card, not group.
    expect(marqueeHitsElement(inside, card)).toBe(true);
    expect(marqueeHitsElement(inside, group)).toBe(false);
    // Marquee fully containing the group.
    expect(marqueeHitsElement({ x: 0, y: 0, w: 500, h: 500 }, group)).toBe(true);
    // Crossing the group header (above y=100).
    expect(marqueeHitsElement({ x: 110, y: 80, w: 20, h: 30 }, group)).toBe(true);
    // Crosses the right border without containing it or touching the header.
    expect(marqueeHitsElement({ x: 350, y: 150, w: 100, h: 20 }, group)).toBe(true);
    // Card far away.
    expect(marqueeHitsElement({ x: 0, y: 0, w: 10, h: 10 }, card)).toBe(false);
  });

  it("finds the topmost stroke under a point", () => {
    // Horizontal stroke at y=100 (world), from x=100 to 200; bbox padded.
    const s1 = makeStroke({ x: 90, y: 90, w: 120, h: 20, points: [10, 10, 0.5, 110, 10, 0.5], size: 4, sim: true, z: "a0" });
    const s2 = makeStroke({ x: 90, y: 90, w: 120, h: 20, points: [10, 10, 0.5, 110, 10, 0.5], size: 4, sim: true, z: "a1" });
    expect(findStrokeAtPoint([s1, s2], { x: 150, y: 101 }, 1)).toBe(s2);
    expect(findStrokeAtPoint([s1], { x: 150, y: 130 }, 1)).toBeNull();
    expect(findStrokeAtPoint([], { x: 0, y: 0 }, 1)).toBeNull();
    // Extra tolerance lets a farther point hit.
    expect(findStrokeAtPoint([s1], { x: 150, y: 112 }, 1)).toBeNull();
    expect(findStrokeAtPoint([s1], { x: 150, y: 112 }, 1, 20)).toBe(s1);
  });

  it("maps pointer pressure for pen vs mouse/touch", () => {
    expect(pointerPressure("pen", 0.8)).toBe(0.8);
    expect(pointerPressure("pen", 0)).toBe(0.5);
    expect(pointerPressure("pen", 2)).toBe(1);
    expect(pointerPressure("mouse", 0.9)).toBe(0.5);
    expect(pointerPressure("touch", 0)).toBe(0.5);
  });
});
