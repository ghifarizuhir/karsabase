import { describe, expect, it } from "vitest";
import { applyTabIndent, filterLanguages } from "./editorKeys";

describe("editor/code/applyTabIndent", () => {
  it("inserts spaces at a collapsed cursor", () => {
    expect(applyTabIndent("abc", 1, 1, false, 2)).toEqual({
      value: "a  bc",
      selectionStart: 3,
      selectionEnd: 3,
    });
    expect(applyTabIndent("abc", 3, 3, false, 4)).toEqual({
      value: "abc    ",
      selectionStart: 7,
      selectionEnd: 7,
    });
  });

  it("indents every line touched by a selection", () => {
    const value = "one\ntwo\nthree";
    // selection starts mid-line on "two" and ends mid-line on "three"
    const res = applyTabIndent(value, 5, 11, false, 2);
    expect(res).toEqual({
      value: "one\n  two\n  three",
      selectionStart: 7,
      selectionEnd: 15,
    });
  });

  it("outdents up to tabSize spaces or a leading tab", () => {
    expect(applyTabIndent("  one\n    two", 0, 13, true, 2)).toEqual({
      value: "one\n  two",
      selectionStart: 0,
      selectionEnd: 9,
    });
    expect(applyTabIndent("\tone\n two", 0, 9, true, 4)).toEqual({
      value: "one\ntwo",
      selectionStart: 0,
      selectionEnd: 7,
    });
    // Nothing to outdent: value stays the same.
    expect(applyTabIndent("plain", 0, 5, true, 2)).toEqual({
      value: "plain",
      selectionStart: 0,
      selectionEnd: 5,
    });
  });

  it("respects tabSize for outdent width", () => {
    expect(applyTabIndent("    one", 4, 4, true, 4)).toEqual({
      value: "one",
      selectionStart: 0,
      selectionEnd: 0,
    });
    expect(applyTabIndent("    one", 4, 4, true, 2).value).toBe("  one");
  });
});

describe("editor/code/filterLanguages", () => {
  it("returns all languages for an empty query", () => {
    const all = filterLanguages("");
    expect(all.length).toBeGreaterThan(10);
    expect(filterLanguages("  ")).toEqual(all);
  });

  it("matches labels, short names and aliases", () => {
    expect(filterLanguages("typescript").map((l) => l.id)).toContain("typescript");
    expect(filterLanguages("tsx").map((l) => l.id)).toContain("typescript");
    expect(filterLanguages("PY").map((l) => l.id)).toEqual(["python"]);
    expect(filterLanguages("ps1").map((l) => l.id)).toEqual(["powershell"]);
    expect(filterLanguages("zzz-nope")).toEqual([]);
  });
});
