import {
  isCard,
  isEdge,
  isGroup,
  isObjectRef,
  isRectElement,
  rectOf,
  type EdgeElement,
} from "./elements";
import { curveMidpoint, edgeCurve, sideAnchor, type Point } from "./geometry";
import type { BoardElement } from "./types";

export interface BoardMatch {
  id: string;
  label: string;
}

export interface SearchObject {
  title: string;
  type_id: string;
}

export interface SearchType {
  name: string;
}

/** Finds cards, groups, linked objects, and edges whose text matches `rawQuery`. */
export function findBoardMatches(
  elements: BoardElement[],
  rawQuery: string,
  objectsById: ReadonlyMap<string, SearchObject>,
  typesById: ReadonlyMap<string, SearchType>
): BoardMatch[] {
  const q = rawQuery.trim().toLowerCase();
  if (!q) return [];
  const out: BoardMatch[] = [];
  for (const el of elements) {
    if (
      isCard(el) &&
      (el.text.toLowerCase().includes(q) || (el.label ?? "").toLowerCase().includes(q))
    ) {
      out.push({ id: el.id, label: el.label || el.text.split("\n")[0] || "Card" });
    } else if (isGroup(el) && el.label.toLowerCase().includes(q)) {
      out.push({ id: el.id, label: el.label });
    } else if (isObjectRef(el)) {
      const obj = objectsById.get(el.objectId);
      const typeName = obj ? typesById.get(obj.type_id)?.name ?? "" : "";
      const title = obj?.title ?? "";
      if (title.toLowerCase().includes(q) || typeName.toLowerCase().includes(q)) {
        out.push({ id: el.id, label: title || typeName || "Object" });
      }
    } else if (isEdge(el) && (el.label ?? "").toLowerCase().includes(q)) {
      out.push({ id: el.id, label: el.label! });
    }
  }
  return out;
}

/** Midpoint of an edge curve in world space, or null when an endpoint is missing. */
export function edgeMidpoint(
  elements: Record<string, BoardElement>,
  el: EdgeElement
): Point | null {
  const a = elements[el.from.id];
  const b = elements[el.to.id];
  if (!a || !b || !isRectElement(a) || !isRectElement(b)) return null;
  return curveMidpoint(
    edgeCurve(
      sideAnchor(rectOf(a), el.from.side),
      el.from.side,
      sideAnchor(rectOf(b), el.to.side),
      el.to.side
    )
  );
}
