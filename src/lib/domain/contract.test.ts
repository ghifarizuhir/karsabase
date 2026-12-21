import fs from "node:fs";
import path from "node:path";
import { describe, expect, it } from "vitest";
import { BLOCK_TYPE_META, PROPERTY_DATA_TYPES } from "./catalog";
import type { BlockType, PropertyDataType, ViewType } from "./types";

// Contract tests: the Rust backend owns the validation enums (see AGENTS.md);
// these tests fail when the TypeScript catalogs drift from the Rust constants.

const rustSrc = (rel: string) =>
  fs.readFileSync(path.resolve(process.cwd(), "src-tauri/src", rel), "utf8");

function extractRustStrList(src: string, constName: string): string[] {
  const m = src.match(new RegExp(`const ${constName}[^=]*=\\s*&?\\[([\\s\\S]*?)\\];`));
  if (!m) throw new Error(`Rust const ${constName} not found`);
  return [...m[1].matchAll(/"([^"]+)"/g)].map((x) => x[1]);
}

describe("TS ↔ Rust validation enum contract", () => {
  it("block types match db/blocks.rs VALID_BLOCK_TYPES", () => {
    const rust = extractRustStrList(rustSrc("db/blocks.rs"), "VALID_BLOCK_TYPES");
    const tsBlockTypes: BlockType[] = BLOCK_TYPE_META.map((m) => m.id);
    expect([...tsBlockTypes].sort()).toEqual([...rust].sort());
  });

  it("property data types match db/objects.rs VALID_PROPERTY_TYPES", () => {
    const rust = extractRustStrList(rustSrc("db/objects.rs"), "VALID_PROPERTY_TYPES");
    const tsTypes: PropertyDataType[] = PROPERTY_DATA_TYPES.map((p) => p.value);
    expect([...tsTypes].sort()).toEqual([...rust].sort());
  });

  it("view types match db/views.rs VALID_VIEW_TYPES", () => {
    const rust = extractRustStrList(rustSrc("db/views.rs"), "VALID_VIEW_TYPES");
    const tsViewTypes: ViewType[] = ["table", "kanban", "list", "gallery"];
    expect([...tsViewTypes].sort()).toEqual([...rust].sort());
  });
});
