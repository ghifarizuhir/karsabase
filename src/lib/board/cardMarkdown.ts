// Pure block-level Markdown helpers for Board cards.

export type CardBlock =
  | { kind: "heading"; level: 1 | 2 | 3; text: string; lineIndex: number }
  | { kind: "checkbox"; checked: boolean; text: string; lineIndex: number }
  | { kind: "bullet"; text: string; lineIndex: number }
  | { kind: "numbered"; marker: string; text: string; lineIndex: number }
  | { kind: "quote"; text: string; lineIndex: number }
  | { kind: "divider"; lineIndex: number }
  | { kind: "empty"; lineIndex: number }
  | { kind: "paragraph"; text: string; lineIndex: number };

const HEADING_RE = /^(#{1,3})\s+(.*)$/;
const CHECKBOX_RE = /^(?:[-*]\s+)?\[([ xX])\]\s?(.*)$/;
const BULLET_RE = /^[-*]\s+(.*)$/;
const NUMBERED_RE = /^(\d+\.)\s+(.*)$/;
const QUOTE_RE = /^>\s?(.*)$/;
const DIVIDER_RE = /^(?:---+|\*\*\*+)\s*$/;

export function parseCardBlocks(text: string): CardBlock[] {
  if (!text) return [];
  const lines = text.split("\n");
  return lines.map((line, lineIndex): CardBlock => {
    if (line.trim() === "") {
      return { kind: "empty", lineIndex };
    }
    if (DIVIDER_RE.test(line.trim())) {
      return { kind: "divider", lineIndex };
    }
    const h = HEADING_RE.exec(line);
    if (h) {
      return {
        kind: "heading",
        level: h[1].length as 1 | 2 | 3,
        text: h[2],
        lineIndex,
      };
    }
    const cb = CHECKBOX_RE.exec(line);
    if (cb) {
      return {
        kind: "checkbox",
        checked: cb[1].toLowerCase() === "x",
        text: cb[2],
        lineIndex,
      };
    }
    const b = BULLET_RE.exec(line);
    if (b) {
      return { kind: "bullet", text: b[1], lineIndex };
    }
    const n = NUMBERED_RE.exec(line);
    if (n) {
      return { kind: "numbered", marker: n[1], text: n[2], lineIndex };
    }
    const q = QUOTE_RE.exec(line);
    if (q) {
      return { kind: "quote", text: q[1], lineIndex };
    }
    return { kind: "paragraph", text: line, lineIndex };
  });
}

/** Toggles `[ ]` <-> `[x]` on the given line index and returns the updated text. */
export function toggleCheckboxLine(text: string, lineIndex: number): string {
  const lines = text.split("\n");
  const line = lines[lineIndex];
  if (line === undefined) return text;
  const next = line.replace(
    /^((?:[-*]\s+)?\[)([ xX])(\])/,
    (_, open: string, mark: string, close: string) =>
      `${open}${mark.toLowerCase() === "x" ? " " : "x"}${close}`
  );
  if (next === line) return text;
  lines[lineIndex] = next;
  return lines.join("\n");
}

export interface TextEditResult {
  value: string;
  selectionStart: number;
  selectionEnd: number;
}

/**
 * Smart Enter behavior for bullet, checkbox, numbered, and quote lines.
 * Returns null when normal newline insertion should proceed.
 */
export function continueListOnEnter(
  value: string,
  selectionStart: number,
  selectionEnd: number
): TextEditResult | null {
  if (selectionStart !== selectionEnd) return null;
  const lineStart = value.lastIndexOf("\n", selectionStart - 1) + 1;
  const lineEndIdx = value.indexOf("\n", selectionStart);
  const lineEnd = lineEndIdx === -1 ? value.length : lineEndIdx;
  const lineBefore = value.slice(lineStart, selectionStart);
  const lineRest = value.slice(selectionStart, lineEnd);

  const cbMatch = /^([-*]\s+\[[ xX]\]\s|\[[ xX]\]\s)(.*)$/.exec(lineBefore);
  if (cbMatch) {
    const prefix = cbMatch[1];
    const body = cbMatch[2];
    if (body === "" && lineRest === "") {
      return {
        value: value.slice(0, lineStart) + value.slice(lineEnd),
        selectionStart: lineStart,
        selectionEnd: lineStart,
      };
    }
    const nextPrefix = prefix.replace(/\[[ xX]\]/, "[ ]");
    const insert = `\n${nextPrefix}`;
    return {
      value: value.slice(0, selectionStart) + insert + value.slice(selectionEnd),
      selectionStart: selectionStart + insert.length,
      selectionEnd: selectionStart + insert.length,
    };
  }

  const bulletMatch = /^([-*]\s+)(.*)$/.exec(lineBefore);
  if (bulletMatch) {
    const prefix = bulletMatch[1];
    const body = bulletMatch[2];
    if (body === "" && lineRest === "") {
      return {
        value: value.slice(0, lineStart) + value.slice(lineEnd),
        selectionStart: lineStart,
        selectionEnd: lineStart,
      };
    }
    const insert = `\n${prefix}`;
    return {
      value: value.slice(0, selectionStart) + insert + value.slice(selectionEnd),
      selectionStart: selectionStart + insert.length,
      selectionEnd: selectionStart + insert.length,
    };
  }

  const numMatch = /^(\d+)(\.\s+)(.*)$/.exec(lineBefore);
  if (numMatch) {
    const num = Number(numMatch[1]);
    const sep = numMatch[2];
    const body = numMatch[3];
    if (body === "" && lineRest === "") {
      return {
        value: value.slice(0, lineStart) + value.slice(lineEnd),
        selectionStart: lineStart,
        selectionEnd: lineStart,
      };
    }
    const insert = `\n${num + 1}${sep}`;
    return {
      value: value.slice(0, selectionStart) + insert + value.slice(selectionEnd),
      selectionStart: selectionStart + insert.length,
      selectionEnd: selectionStart + insert.length,
    };
  }

  const quoteMatch = /^(>\s+)(.*)$/.exec(lineBefore);
  if (quoteMatch) {
    const prefix = quoteMatch[1];
    const body = quoteMatch[2];
    if (body === "" && lineRest === "") {
      return {
        value: value.slice(0, lineStart) + value.slice(lineEnd),
        selectionStart: lineStart,
        selectionEnd: lineStart,
      };
    }
    const insert = `\n${prefix}`;
    return {
      value: value.slice(0, selectionStart) + insert + value.slice(selectionEnd),
      selectionStart: selectionStart + insert.length,
      selectionEnd: selectionStart + insert.length,
    };
  }

  return null;
}

/** Wraps (or unwraps) the selected range with a symmetric inline markdown marker. */
export function wrapSelection(
  value: string,
  start: number,
  end: number,
  marker: string
): TextEditResult {
  const mLen = marker.length;
  const selected = value.slice(start, end);
  // Unwrap if marker already surrounds selection.
  if (
    start >= mLen &&
    value.slice(start - mLen, start) === marker &&
    value.slice(end, end + mLen) === marker
  ) {
    const next = value.slice(0, start - mLen) + selected + value.slice(end + mLen);
    return { value: next, selectionStart: start - mLen, selectionEnd: end - mLen };
  }
  const next = value.slice(0, start) + marker + selected + marker + value.slice(end);
  return {
    value: next,
    selectionStart: start + mLen,
    selectionEnd: end + mLen,
  };
}

export type UrlSegment = { kind: "text" | "url"; text: string };
const URL_RE = /(https?:\/\/[^\s<]+)/g;

/** Splits a plain text segment into text and clickable http(s) URL segments. */
export function splitUrls(text: string): UrlSegment[] {
  const out: UrlSegment[] = [];
  let last = 0;
  for (const match of text.matchAll(URL_RE)) {
    const idx = match.index ?? 0;
    if (idx > last) out.push({ kind: "text", text: text.slice(last, idx) });
    // Trim trailing punctuation commonly attached in prose.
    let url = match[0];
    while (url.length > 0 && /[.,;:!?)]$/.test(url)) {
      url = url.slice(0, -1);
    }
    if (url) out.push({ kind: "url", text: url });
    last = idx + url.length;
  }
  if (last < text.length) out.push({ kind: "text", text: text.slice(last) });
  return out;
}

export interface ConvertedBlock {
  block_type:
    | "paragraph"
    | "heading_1"
    | "heading_2"
    | "heading_3"
    | "todo"
    | "bullet_list"
    | "numbered_list"
    | "quote"
    | "divider";
  text: string;
  checked?: boolean;
}

/**
 * Extracts a Note title (first heading or first non-empty line) and converts
 * the remaining markdown lines into structured karsabase blocks.
 */
export function cardTextToNote(raw: string): { title: string; blocks: ConvertedBlock[] } {
  const parsed = parseCardBlocks(raw);
  let title = "";
  let titleIdx = -1;

  const firstHeading = parsed.find((b) => b.kind === "heading" && b.text.trim() !== "");
  if (firstHeading && firstHeading.kind === "heading") {
    title = firstHeading.text.trim();
    titleIdx = firstHeading.lineIndex;
  } else {
    const firstNonEmpty = parsed.find(
      (b) => b.kind !== "empty" && b.kind !== "divider" && "text" in b && b.text.trim() !== ""
    );
    if (firstNonEmpty && "text" in firstNonEmpty) {
      title = firstNonEmpty.text.trim().slice(0, 80);
      titleIdx = firstNonEmpty.lineIndex;
    }
  }

  const blocks: ConvertedBlock[] = [];
  for (const b of parsed) {
    if (b.lineIndex === titleIdx) continue;
    if (b.kind === "empty") continue;
    switch (b.kind) {
      case "heading":
        blocks.push({
          block_type: `heading_${b.level}` as "heading_1" | "heading_2" | "heading_3",
          text: b.text,
        });
        break;
      case "checkbox":
        blocks.push({ block_type: "todo", text: b.text, checked: b.checked });
        break;
      case "bullet":
        blocks.push({ block_type: "bullet_list", text: b.text });
        break;
      case "numbered":
        blocks.push({ block_type: "numbered_list", text: b.text });
        break;
      case "quote":
        blocks.push({ block_type: "quote", text: b.text });
        break;
      case "divider":
        blocks.push({ block_type: "divider", text: "" });
        break;
      case "paragraph":
        blocks.push({ block_type: "paragraph", text: b.text });
        break;
    }
  }

  if (blocks.length === 0) {
    blocks.push({ block_type: "paragraph", text: "" });
  }

  return { title: title || "Untitled note", blocks };
}
