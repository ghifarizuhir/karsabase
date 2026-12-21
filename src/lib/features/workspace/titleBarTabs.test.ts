import { describe, expect, it } from "vitest";
import { typeColorForKey } from "$lib/domain/catalog";
import { iconNameForTypeKey } from "$lib/shared/iconNames";
import {
  OBJ_A,
  OBJ_B,
  OBJ_BOARD,
  PAGE_TYPE,
  TASK_TYPE,
  makeSnapshot,
} from "$lib/stores/testFixtures";
import { buildTitleBarTabs } from "./titleBarTabs";

describe("buildTitleBarTabs", () => {
  it("returns an empty list when there are no open tabs", () => {
    expect(
      buildTitleBarTabs({
        snapshot: makeSnapshot(),
        openTabs: [],
        selectedObjectId: null,
        titleDraft: "",
      })
    ).toEqual([]);
  });

  it("resolves collection tabs to plural type titles and fallbacks", () => {
    const tabs = buildTitleBarTabs({
      snapshot: makeSnapshot({ object_types: [PAGE_TYPE, TASK_TYPE] }),
      openTabs: [
        { id: "col:type-task", kind: "collection", typeId: TASK_TYPE.id },
        { id: "col:all", kind: "collection", typeId: null },
        { id: "col:missing", kind: "collection", typeId: "missing-type" },
      ],
      selectedObjectId: null,
      titleDraft: "",
    });

    expect(tabs.map((tab) => tab.title)).toEqual(["Tasks", "All Objects", "All Objects"]);
    expect(tabs[0]).toMatchObject({
      id: "col:type-task",
      emoji: null,
      iconName: iconNameForTypeKey(TASK_TYPE.key),
      iconColor: typeColorForKey(TASK_TYPE.key),
    });
    expect(tabs[1]).toMatchObject({
      id: "col:all",
      iconName: "layers",
      iconColor: typeColorForKey(undefined),
    });
    expect(tabs[2]).toMatchObject({ id: "col:missing", iconName: "layers" });
  });

  it("uses live title draft for the selected object and stored titles for others", () => {
    const tabs = buildTitleBarTabs({
      snapshot: makeSnapshot(),
      openTabs: [
        { id: "obj:obj-a", kind: "object", objectId: OBJ_A.id },
        { id: "obj:obj-b", kind: "object", objectId: OBJ_B.id },
        { id: "obj:obj-board", kind: "object", objectId: OBJ_BOARD.id },
        { id: "obj:missing", kind: "object", objectId: "missing" },
      ],
      selectedObjectId: OBJ_A.id,
      titleDraft: "Live Draft",
    });

    expect(tabs[0]).toMatchObject({
      id: "obj:obj-a",
      title: "Live Draft",
      emoji: null,
      iconName: "page",
      iconColor: typeColorForKey("page"),
    });
    expect(tabs[1]).toMatchObject({
      id: "obj:obj-b",
      title: "Beta",
      iconName: "page",
    });
    expect(tabs[2]).toMatchObject({
      id: "obj:obj-board",
      title: "Board",
      iconName: "board",
      iconColor: typeColorForKey("board"),
    });
    expect(tabs[3]).toMatchObject({
      id: "obj:missing",
      title: "Untitled",
      iconName: "layers",
      iconColor: typeColorForKey(undefined),
    });
  });

  it("falls back to the stored title when the selected object has an empty draft", () => {
    const tabs = buildTitleBarTabs({
      snapshot: makeSnapshot(),
      openTabs: [{ id: "obj:obj-a", kind: "object", objectId: OBJ_A.id }],
      selectedObjectId: OBJ_A.id,
      titleDraft: "",
    });

    expect(tabs[0].title).toBe("Alpha");
  });
});
