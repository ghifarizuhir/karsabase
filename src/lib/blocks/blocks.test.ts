import { describe, expect, it } from "vitest";
import {
  createEmptyBlock,
  detectTriggerInValue,
  getNumberedIndex,
  initBlocks,
  placeholderFor,
  serializeBlocks,
  stripTriggerText,
  toEditableBlock,
  type EditableBlock,
} from "./editable";
import {
  appendTableColumn,
  appendTableRow,
  removeTableColumn,
  removeTableRow,
} from "./table";
import type { Block } from "$lib/domain/types";

function block(partial: Partial<Block> & { id: string }): Block {
  return {
    object_id: "obj",
    parent_block_id: null,
    position: 0,
    block_type: "paragraph",
    content_json: "[]",
    props_json: "{}",
    ...partial,
  };
}

describe("blocks/editable", () => {
  it("converts stored blocks into editable blocks", () => {
    const editable = toEditableBlock(
      block({
        id: "b1",
        block_type: "todo",
        content_json: JSON.stringify([{ text: "hello " }, { type: "mention", object_id: "o1", label: "Doc" }]),
        props_json: JSON.stringify({ checked: true }),
      })
    );
    expect(editable).toMatchObject({
      id: "b1",
      block_type: "todo",
      text: "hello ",
      checked: true,
      mentions: [{ type: "mention", object_id: "o1", label: "Doc" }],
    });

    const code = toEditableBlock(
      block({
        id: "b2",
        block_type: "code",
        content_json: JSON.stringify([{ text: "const a = 1;" }]),
        props_json: JSON.stringify({ language: "ts", variant: "terminal", title: "Demo" }),
      })
    );
    expect(code).toMatchObject({ language: "ts", isTerminal: true, codeTitle: "Demo" });

    const image = toEditableBlock(
      block({
        id: "b3",
        block_type: "image",
        props_json: JSON.stringify({ attachmentId: "att1", src: "attachment://att1", alt: "Cat", fileName: "cat.png" }),
      })
    );
    expect(image).toMatchObject({
      imageAttachmentId: "att1",
      imageSrc: "attachment://att1",
      imageAlt: "Cat",
      imageFileName: "cat.png",
    });

    const table = toEditableBlock(
      block({
        id: "b4",
        block_type: "table",
        props_json: JSON.stringify({ headers: ["A"], rows: [["1"]] }),
      })
    );
    expect(table.headers).toEqual(["A"]);
    expect(table.rows).toEqual([["1"]]);

    // Unknown block types fall back to paragraph.
    expect(toEditableBlock(block({ id: "b5", block_type: "mystery" })).block_type).toBe("paragraph");
  });

  it("creates empty blocks with type-specific defaults", () => {
    const p = createEmptyBlock();
    expect(p).toMatchObject({ block_type: "paragraph", text: "", mentions: [], headers: [], rows: [] });
    expect(p.id.startsWith("blk-")).toBe(true);
    const t = createEmptyBlock("table");
    expect(t.headers).toEqual(["Column 1", "Column 2", "Column 3"]);
    expect(t.rows).toEqual([
      ["", "", ""],
      ["", "", ""],
    ]);
  });

  it("initializes blocks from stored data and serializes back", () => {
    const empty = initBlocks([]);
    expect(empty).toHaveLength(1);
    expect(empty[0].block_type).toBe("paragraph");

    const initial = [
      block({ id: "p1", content_json: JSON.stringify([{ text: "plain" }]) }),
      block({ id: "t1", block_type: "todo", content_json: JSON.stringify([{ text: "task" }]), props_json: JSON.stringify({ checked: true }) }),
      block({ id: "m1", block_type: "code", content_json: JSON.stringify([{ text: "flowchart LR" }]), props_json: JSON.stringify({ language: "mermaid", title: "Diagram" }) }),
      block({ id: "tb1", block_type: "table", props_json: JSON.stringify({ headers: ["A", "B"], rows: [["1", "2"]] }) }),
      block({ id: "i1", block_type: "image", props_json: JSON.stringify({ attachmentId: "att9", alt: "Pic" }) }),
    ];
    const editable = initBlocks(initial);
    expect(editable).toHaveLength(5);
    const out = serializeBlocks(editable);
    expect(out.map((b) => b.block_type)).toEqual(["paragraph", "todo", "code", "table", "image"]);
    expect(out[0]).toMatchObject({ id: "p1", content_json: JSON.stringify([{ text: "plain" }]), props_json: "{}" });
    expect(JSON.parse(out[1].props_json)).toEqual({ checked: true });
    expect(JSON.parse(out[2].props_json)).toEqual({ language: "mermaid", title: "Diagram" });
    expect(out[3]).toMatchObject({ content_json: "[]" });
    expect(JSON.parse(out[3].props_json)).toEqual({ headers: ["A", "B"], rows: [["1", "2"]] });
    expect(JSON.parse(out[4].props_json)).toEqual({ attachmentId: "att9", src: "attachment://att9", alt: "Pic" });

    // Mentions are appended after text spans.
    const withMention: EditableBlock = {
      ...createEmptyBlock("paragraph"),
      id: "with-mention",
      text: "see ",
      mentions: [{ type: "mention", object_id: "o1", label: "Doc" }],
    };
    const serialized = serializeBlocks([withMention])[0];
    expect(JSON.parse(serialized.content_json)).toEqual([
      { text: "see " },
      { type: "mention", object_id: "o1", label: "Doc" },
    ]);
  });

  it("detects slash and mention triggers at line start or after whitespace", () => {
    expect(detectTriggerInValue("/", 1)).toEqual({ kind: "slash", query: "", startOffset: 0, endOffset: 1 });
    expect(detectTriggerInValue("/head", 5)).toEqual({ kind: "slash", query: "head", startOffset: 0, endOffset: 5 });
    expect(detectTriggerInValue("hello /me", 9)).toEqual({ kind: "slash", query: "me", startOffset: 6, endOffset: 9 });
    expect(detectTriggerInValue("line one\n@Do", 12)).toEqual({ kind: "mention", query: "Do", startOffset: 9, endOffset: 12 });
    // Only the text before the caret matters.
    expect(detectTriggerInValue("/head more", 5)).toEqual({ kind: "slash", query: "head", startOffset: 0, endOffset: 5 });
    // Not a trigger: no whitespace before symbol, or trailing space.
    expect(detectTriggerInValue("a@b", 3)).toBeNull();
    expect(detectTriggerInValue("hello / ", 8)).toBeNull();
    expect(detectTriggerInValue("plain text", 10)).toBeNull();
  });

  it("strips the trigger text and computes numbered indices", () => {
    expect(stripTriggerText("hello /head world", { startOffset: 6, endOffset: 11 })).toBe("hello  world");
    expect(stripTriggerText("hello /head world", { startOffset: 6, endOffset: 12 })).toBe("hello world");
    const blocks = [
      createEmptyBlock("paragraph"),
      createEmptyBlock("numbered_list"),
      createEmptyBlock("numbered_list"),
      createEmptyBlock("numbered_list"),
      createEmptyBlock("paragraph"),
      createEmptyBlock("numbered_list"),
    ];
    expect([0, 1, 2, 3, 4, 5].map((i) => getNumberedIndex(blocks, i))).toEqual([1, 1, 2, 3, 4, 1]);
  });

  it("returns placeholders by block type and position", () => {
    expect(placeholderFor("heading_1", 0)).toBe("Heading 1");
    expect(placeholderFor("todo", 0)).toBe("To-do item...");
    expect(placeholderFor("numbered_list", 2)).toBe("List item...");
    expect(placeholderFor("quote", 0)).toBe("Quote...");
    expect(placeholderFor("code", 0)).toContain("Write code");
    expect(placeholderFor("paragraph", 0)).toContain("Type '/'");
    expect(placeholderFor("paragraph", 1)).toContain("Write something");
  });
});

describe("blocks/table", () => {
  it("appends rows with the current column count", () => {
    const rows = [["a", "b"]];
    expect(appendTableRow(rows, 2)).toEqual([["a", "b"], ["", ""]]);
    expect(appendTableRow([], 0)).toEqual([[""]]);
  });

  it("removes rows but keeps at least one", () => {
    const rows = [["a"], ["b"], ["c"]];
    expect(removeTableRow(rows, 1)).toEqual([["a"], ["c"]]);
    expect(removeTableRow([["only"]], 0)).toEqual([["only"]]);
    expect(removeTableRow(rows, 9)).toBe(rows);
  });

  it("appends and removes columns while keeping at least one", () => {
    const headers = ["A", "B"];
    const rows = [["1", "2"], ["3", "4"]];
    const added = appendTableColumn(headers, rows);
    expect(added).toEqual({ headers: ["A", "B", "Column 3"], rows: [["1", "2", ""], ["3", "4", ""]] });
    expect(appendTableColumn(["A"], [["1"]])).toEqual({ headers: ["A", "Column 2"], rows: [["1", ""]] });

    const removed = removeTableColumn(headers, rows, 0);
    expect(removed).toEqual({ headers: ["B"], rows: [["2"], ["4"]] });
    expect(removeTableColumn(["only"], [["x"]], 0)).toEqual({ headers: ["only"], rows: [["x"]] });
    expect(removeTableColumn(headers, rows, 5)).toEqual({ headers, rows });
  });
});
