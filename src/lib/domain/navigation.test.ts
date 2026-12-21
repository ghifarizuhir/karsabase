import { describe, expect, it } from "vitest";
import {
  addTabIfMissing,
  canGoBack,
  canGoForward,
  pushHistoryEntry,
  removeObjectTab,
  removeTab,
  sameEntry,
  tabForEntry,
  tabIdForEntry,
  type NavEntry,
  type WorkspaceTab,
} from "./navigation";

const objEntry = (id: string): NavEntry => ({ kind: "object", objectId: id });
const colEntry = (typeId: string | null): NavEntry => ({ kind: "collection", typeId });

describe("domain/navigation tabs", () => {
  it("derives stable tab ids and shapes", () => {
    expect(tabIdForEntry(objEntry("o1"))).toBe("obj:o1");
    expect(tabIdForEntry(colEntry("t1"))).toBe("col:t1");
    expect(tabIdForEntry(colEntry(null))).toBe("col:all");
    expect(tabForEntry(objEntry("o1"))).toEqual({ id: "obj:o1", kind: "object", objectId: "o1" });
    expect(tabForEntry(colEntry(null))).toEqual({ id: "col:all", kind: "collection", typeId: null });
  });

  it("adds tabs only once", () => {
    let tabs: WorkspaceTab[] = [];
    const first = addTabIfMissing(tabs, objEntry("o1"));
    expect(first.tabId).toBe("obj:o1");
    expect(first.tabs).toHaveLength(1);
    tabs = first.tabs;
    const again = addTabIfMissing(tabs, objEntry("o1"));
    expect(again.tabs).toBe(tabs);
    expect(again.tabId).toBe("obj:o1");
    const col = addTabIfMissing(again.tabs, colEntry("t1"));
    expect(col.tabs.map((t) => t.id)).toEqual(["obj:o1", "col:t1"]);
  });

  it("removes tabs and picks the left neighbour as fallback", () => {
    const tabs: WorkspaceTab[] = [
      tabForEntry(objEntry("a")),
      tabForEntry(objEntry("b")),
      tabForEntry(objEntry("c")),
    ];
    const mid = removeTab(tabs, "obj:b");
    expect(mid.tabs.map((t) => t.id)).toEqual(["obj:a", "obj:c"]);
    expect(mid.fallback?.id).toBe("obj:a");
    const first = removeTab(tabs, "obj:a");
    expect(first.fallback?.id).toBe("obj:b");
    const unknown = removeTab(tabs, "obj:zzz");
    expect(unknown.tabs).toBe(tabs);
    expect(unknown.fallback).toBeNull();
    expect(removeTab([tabs[0]], "obj:a").fallback).toBeNull();
  });

  it("drops object tabs by object id", () => {
    const tabs: WorkspaceTab[] = [tabForEntry(objEntry("a")), tabForEntry(colEntry(null))];
    expect(removeObjectTab(tabs, "a").map((t) => t.id)).toEqual(["col:all"]);
    expect(removeObjectTab(tabs, "missing")).toBe(tabs);
  });
});

describe("domain/navigation history", () => {
  it("compares entries", () => {
    expect(sameEntry(objEntry("a"), objEntry("a"))).toBe(true);
    expect(sameEntry(objEntry("a"), objEntry("b"))).toBe(false);
    expect(sameEntry(colEntry(null), colEntry(null))).toBe(true);
    expect(sameEntry(colEntry("t"), colEntry(null))).toBe(false);
    expect(sameEntry(objEntry("a"), colEntry("a"))).toBe(false);
    expect(sameEntry(undefined, objEntry("a"))).toBe(false);
  });

  it("pushes history, ignores duplicates and truncates forward entries", () => {
    const a = pushHistoryEntry([], -1, objEntry("a"));
    expect(a.stack).toEqual([objEntry("a")]);
    expect(a.index).toBe(0);

    const dup = pushHistoryEntry(a.stack, a.index, objEntry("a"));
    expect(dup.stack).toBe(a.stack);
    expect(dup.index).toBe(0);

    const b = pushHistoryEntry(a.stack, a.index, colEntry("t1"));
    expect(b.stack).toHaveLength(2);
    expect(b.index).toBe(1);

    // Navigate back, then push a new entry: forward history is dropped.
    const c = pushHistoryEntry(b.stack, 0, objEntry("c"));
    expect(c.stack).toEqual([objEntry("a"), objEntry("c")]);
    expect(c.index).toBe(1);
  });

  it("computes back/forward availability", () => {
    expect(canGoBack(0)).toBe(false);
    expect(canGoBack(1)).toBe(true);
    expect(canGoForward(0, 2)).toBe(true);
    expect(canGoForward(1, 2)).toBe(false);
    expect(canGoForward(-1, 2)).toBe(false);
    expect(canGoForward(0, 1)).toBe(false);
  });
});
