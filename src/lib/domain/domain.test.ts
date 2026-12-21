import { describe, expect, it } from "vitest";
import {
  BLOCK_TYPE_META,
  PROPERTY_DATA_TYPES,
  SORT_TITLE_KEY,
  SORT_UPDATED_AT_KEY,
  spaceInitial,
  typeColorForKey,
} from "./catalog";
import {
  buildFolderTree,
  collectAncestorFolderPaths,
  isSupportedImportName,
  normalizeFolderPath,
  parentFolderPath,
  stripImportExt,
} from "./folders";
import {
  hasInlineMarkdown,
  parseBlockPlainText,
  parseBlockProps,
  parseBlockSpans,
  parseInlineMarkdown,
  parsePropertyValue,
  parseTableProps,
} from "./markdown";
import type { ObjectSummary, ObjectWithProperties } from "./types";
import {
  compareBySortRule,
  matchesViewFilter,
  parseJsonStringArray,
  parseViewFilters,
  parseViewSorts,
} from "./viewFilters";

function obj(partial: Partial<ObjectSummary> & { id: string }): ObjectSummary {
  return {
    space_id: "s1",
    type_id: "t1",
    title: "",
    icon: "file",
    folder_path: "",
    file_rel_path: null,
    is_archived: false,
    created_at: 0,
    updated_at: 0,
    ...partial,
  };
}

function item(o: ObjectSummary, values: Record<string, unknown> = {}): ObjectWithProperties {
  return {
    object: o,
    property_values: Object.entries(values).map(([property_id, v]) => ({
      object_id: o.id,
      property_id,
      value_json: JSON.stringify(v),
    })),
  };
}

describe("domain/catalog", () => {
  it("maps type keys to colors case-insensitively with violet fallback", () => {
    expect(typeColorForKey("page")).toBe("#60a5fa");
    expect(typeColorForKey("TASK")).toBe("#4ade80");
    expect(typeColorForKey("board")).toBe("#2dd4bf");
    expect(typeColorForKey("unknown")).toBe("#a78bfa");
    expect(typeColorForKey(undefined)).toBe("#a78bfa");
  });

  it("builds space initials", () => {
    expect(spaceInitial("karsabase")).toBe("K");
    expect(spaceInitial("  hello")).toBe("H");
    expect(spaceInitial("")).toBe("S");
    expect(spaceInitial(undefined)).toBe("S");
  });

  it("exposes stable metadata tables", () => {
    expect(PROPERTY_DATA_TYPES.map((p) => p.value)).toEqual([
      "text",
      "number",
      "checkbox",
      "select",
      "multi_select",
      "date",
      "url",
      "relation",
    ]);
    expect(BLOCK_TYPE_META.map((b) => b.id)).toContain("paragraph");
    expect(BLOCK_TYPE_META.map((b) => b.id)).toContain("image");
    expect(SORT_TITLE_KEY).toBe("__title__");
    expect(SORT_UPDATED_AT_KEY).toBe("__updated_at__");
  });
});

describe("domain/folders", () => {
  it("normalizes folder paths", () => {
    expect(normalizeFolderPath(" /a//b/../c ")).toBe("a/b/c");
    expect(normalizeFolderPath("a\\b\\c")).toBe("a/b/c");
    expect(normalizeFolderPath("///")).toBe("");
  });

  it("lists ancestors and parents", () => {
    expect(collectAncestorFolderPaths("a/b/c")).toEqual(["a", "a/b", "a/b/c"]);
    expect(collectAncestorFolderPaths("")).toEqual([]);
    expect(parentFolderPath("a/b/c")).toBe("a/b");
    expect(parentFolderPath("a")).toBe("");
    expect(parentFolderPath("")).toBe("");
  });

  it("builds a sorted recursive folder tree with object counts", () => {
    const objects = [
      obj({ id: "1", title: "Zeta", folder_path: "Projects/Alpha" }),
      obj({ id: "2", title: "Root B", folder_path: "" }),
      obj({ id: "3", title: "alpha", folder_path: "projects/alpha" }),
      obj({ id: "4", title: "Root A", folder_path: "" }),
      obj({ id: "5", title: "Inbox note", folder_path: "Inbox" }),
    ];
    const tree = buildFolderTree(objects, ["Projects/Alpha", "Archive"]);
    expect(tree.rootFolders.map((f) => f.name)).toEqual(["Archive", "Inbox", "Projects"]);
    expect(tree.rootObjects.map((o) => o.title)).toEqual(["Root B", "Root A"]);
    const projects = tree.rootFolders.find((f) => f.name === "Projects")!;
    expect(projects.objectCount).toBe(2);
    expect(projects.children[0].name).toBe("Alpha");
    expect(projects.children[0].objects.map((o) => o.title)).toEqual(["alpha", "Zeta"]);
    expect(tree.rootFolders.find((f) => f.name === "Archive")!.objectCount).toBe(0);
  });

  it("recognizes supported import filenames", () => {
    expect(isSupportedImportName("note.md")).toBe(true);
    expect(isSupportedImportName("NOTE.MARKDOWN")).toBe(true);
    expect(isSupportedImportName("plain.txt")).toBe(true);
    expect(isSupportedImportName("image.png")).toBe(false);
    expect(stripImportExt("My Note.md")).toBe("My Note");
    expect(stripImportExt(".md")).toBe("Untitled");
  });
});

describe("domain/viewFilters", () => {
  it("parses sort rules safely", () => {
    expect(parseViewSorts(undefined)).toEqual([]);
    expect(parseViewSorts("not json")).toEqual([]);
    expect(
      parseViewSorts(
        JSON.stringify([
          { propertyId: " status ", direction: "asc" },
          { propertyId: "", direction: "desc" },
          { propertyId: "x", direction: "weird" },
        ])
      )
    ).toEqual([
      { propertyId: "status", direction: "asc" },
      { propertyId: "x", direction: "desc" },
    ]);
  });

  it("parses filter rules and drops unknown operators", () => {
    expect(parseViewFilters("bad")).toEqual([]);
    expect(
      parseViewFilters(
        JSON.stringify([
          { propertyId: "status", op: "equals", value: "Done" },
          { propertyId: "x", op: "bogus", value: 1 },
          { propertyId: "y", op: "is_empty" },
        ])
      )
    ).toEqual([
      { propertyId: "status", op: "equals", value: "Done" },
      { propertyId: "y", op: "is_empty", value: null },
    ]);
  });

  it("matches filter operators across value types", () => {
    const row = item(obj({ id: "1" }), {
      status: "In Progress",
      tags: ["rust", "design"],
      done: true,
      score: 10,
    });
    expect(matchesViewFilter(row, { propertyId: "status", op: "equals", value: "in progress" })).toBe(true);
    expect(matchesViewFilter(row, { propertyId: "status", op: "contains", value: "prog" })).toBe(true);
    expect(matchesViewFilter(row, { propertyId: "status", op: "not_equals", value: "Done" })).toBe(true);
    expect(matchesViewFilter(row, { propertyId: "tags", op: "equals", value: "rust" })).toBe(true);
    expect(matchesViewFilter(row, { propertyId: "tags", op: "not_equals", value: "rust" })).toBe(false);
    expect(matchesViewFilter(row, { propertyId: "done", op: "equals", value: "true" })).toBe(true);
    expect(matchesViewFilter(row, { propertyId: "score", op: "gt", value: 5 })).toBe(true);
    expect(matchesViewFilter(row, { propertyId: "score", op: "lt", value: 5 })).toBe(false);
    expect(matchesViewFilter(row, { propertyId: "missing", op: "is_empty" })).toBe(true);
    expect(matchesViewFilter(row, { propertyId: "status", op: "is_not_empty" })).toBe(true);
    // Blank target is a no-op filter.
    expect(matchesViewFilter(row, { propertyId: "status", op: "equals", value: "  " })).toBe(true);
  });

  it("sorts by title, updated_at, numbers and keeps empties last", () => {
    const a = item(obj({ id: "a", title: "Alpha", updated_at: 10 }), { score: 5 });
    const b = item(obj({ id: "b", title: "beta", updated_at: 20 }), { score: 10 });
    const c = item(obj({ id: "c", title: "Gamma", updated_at: 30 }), {});
    const byTitle = (x: ObjectWithProperties, y: ObjectWithProperties) =>
      compareBySortRule(x, y, { propertyId: SORT_TITLE_KEY, direction: "asc" });
    expect([b, c, a].sort(byTitle).map((x) => x.object.id)).toEqual(["a", "b", "c"]);
    expect(compareBySortRule(a, b, { propertyId: SORT_UPDATED_AT_KEY, direction: "desc" })).toBeGreaterThan(0);
    const byScore = (x: ObjectWithProperties, y: ObjectWithProperties) =>
      compareBySortRule(x, y, { propertyId: "score", direction: "desc" });
    expect([c, a, b].sort(byScore).map((x) => x.object.id)).toEqual(["b", "a", "c"]);
  });

  it("parses JSON string arrays", () => {
    expect(parseJsonStringArray('["a", 1, "b"]')).toEqual(["a", "b"]);
    expect(parseJsonStringArray("nope")).toEqual([]);
    expect(parseJsonStringArray(undefined)).toEqual([]);
  });
});

describe("domain/markdown", () => {
  it("parses block spans including mentions", () => {
    expect(parseBlockSpans("bad")).toEqual([]);
    expect(
      parseBlockSpans(
        JSON.stringify([
          { text: "hello " },
          { type: "mention", object_id: "o1", label: "Doc" },
          { type: "mention", object_id: "o2" },
        ])
      )
    ).toEqual([
      { text: "hello " },
      { type: "mention", object_id: "o1", label: "Doc" },
      { type: "mention", object_id: "o2", label: "Untitled" },
    ]);
  });

  it("extracts plain text from blocks", () => {
    const json = JSON.stringify([{ text: "See " }, { type: "mention", object_id: "o1", label: "Doc" }, { text: " now" }]);
    expect(parseBlockPlainText(json)).toBe("See @Doc now");
    expect(parseBlockPlainText("bad")).toBe("");
  });

  it("normalizes table props", () => {
    expect(parseTableProps({})).toEqual({
      headers: ["Column 1", "Column 2", "Column 3"],
      rows: [["", "", ""]],
    });
    expect(parseTableProps({ headers: ["A", "B"], rows: [["1"], ["x", "y", "z"]] })).toEqual({
      headers: ["A", "B"],
      rows: [
        ["1", ""],
        ["x", "y"],
      ],
    });
  });

  it("parses inline markdown tokens", () => {
    expect(parseInlineMarkdown("**b** *i* `c` ~~s~~ plain")).toEqual([
      { kind: "bold", text: "b" },
      { kind: "text", text: " " },
      { kind: "italic", text: "i" },
      { kind: "text", text: " " },
      { kind: "code", text: "c" },
      { kind: "text", text: " " },
      { kind: "strike", text: "s" },
      { kind: "text", text: " plain" },
    ]);
    expect(parseInlineMarkdown("``code ` tick``")).toEqual([{ kind: "code", text: "code ` tick" }]);
    expect(parseInlineMarkdown("plain")).toEqual([{ kind: "text", text: "plain" }]);
    expect(hasInlineMarkdown("plain text")).toBe(false);
    expect(hasInlineMarkdown("has **bold**")).toBe(true);
    expect(hasInlineMarkdown("has `code`")).toBe(true);
  });

  it("parses props and property values", () => {
    expect(parseBlockProps('{"checked":true}')).toEqual({ checked: true });
    expect(parseBlockProps("[1,2]")).toEqual({});
    expect(parseBlockProps("bad")).toEqual({});
    expect(parsePropertyValue('"x"')).toBe("x");
    expect(parsePropertyValue(undefined)).toBeNull();
    expect(parsePropertyValue("bad")).toBeNull();
  });
});
