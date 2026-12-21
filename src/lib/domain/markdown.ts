import type { ContentSpan, InlineToken, TableData } from "./types";

export function parseBlockSpans(contentJson: string): ContentSpan[] {
  try {
    const parsed = JSON.parse(contentJson);
    if (Array.isArray(parsed)) {
      const spans: ContentSpan[] = [];
      for (const item of parsed) {
        if (
          item &&
          typeof item === "object" &&
          item.type === "mention" &&
          typeof item.object_id === "string"
        ) {
          spans.push({
            type: "mention",
            object_id: item.object_id,
            label: typeof item.label === "string" ? item.label : "Untitled",
          });
        } else if (item && typeof item === "object" && typeof item.text === "string") {
          spans.push({ text: item.text });
        }
      }
      return spans;
    }
  } catch {
    // ignore malformed JSON
  }
  return [];
}

export function parseTableProps(props: Record<string, unknown>): TableData {
  const rawHeaders = Array.isArray(props.headers)
    ? props.headers.map((h) => (typeof h === "string" ? h : String(h ?? "")))
    : [];
  const headers =
    rawHeaders.length > 0 ? rawHeaders : ["Column 1", "Column 2", "Column 3"];
  const colCount = headers.length;

  const rawRows = Array.isArray(props.rows) ? props.rows : [];
  const rows: string[][] = rawRows.map((row) => {
    const arr = Array.isArray(row)
      ? row.map((c) => (typeof c === "string" ? c : String(c ?? "")))
      : [];
    const normalized = arr.slice(0, colCount);
    while (normalized.length < colCount) {
      normalized.push("");
    }
    return normalized;
  });

  if (rows.length === 0) {
    rows.push(Array.from({ length: colCount }, () => ""));
  }

  return { headers, rows };
}

export function parseInlineMarkdown(text: string): InlineToken[] {
  const tokens: InlineToken[] = [];
  let i = 0;
  let plain = "";

  const flushPlain = () => {
    if (plain.length > 0) {
      tokens.push({ kind: "text", text: plain });
      plain = "";
    }
  };

  while (i < text.length) {
    const ch = text[i];

    // Multi-backtick inline code spans (CommonMark-style)
    if (ch === "`") {
      let tickLen = 0;
      while (i + tickLen < text.length && text[i + tickLen] === "`") {
        tickLen++;
      }
      const fence = "`".repeat(tickLen);
      let searchFrom = i + tickLen;
      let closeIdx = -1;
      while (searchFrom <= text.length - tickLen) {
        const idx = text.indexOf(fence, searchFrom);
        if (idx === -1) break;
        const afterEnd = idx + tickLen;
        if (afterEnd < text.length && text[afterEnd] === "`") {
          let runEnd = afterEnd;
          while (runEnd < text.length && text[runEnd] === "`") {
            runEnd++;
          }
          searchFrom = runEnd;
          continue;
        }
        closeIdx = idx;
        break;
      }
      if (closeIdx !== -1) {
        let codeText = text.slice(i + tickLen, closeIdx);
        if (
          codeText.length >= 2 &&
          codeText.startsWith(" ") &&
          codeText.endsWith(" ") &&
          codeText.trim().length > 0
        ) {
          codeText = codeText.slice(1, -1);
        }
        flushPlain();
        tokens.push({ kind: "code", text: codeText });
        i = closeIdx + tickLen;
        continue;
      }
      plain += fence;
      i += tickLen;
      continue;
    }

    // **bold**
    if (ch === "*" && text[i + 1] === "*") {
      const closeIdx = text.indexOf("**", i + 2);
      if (closeIdx > i + 2) {
        flushPlain();
        tokens.push({ kind: "bold", text: text.slice(i + 2, closeIdx) });
        i = closeIdx + 2;
        continue;
      }
    }

    // ~~strike~~
    if (ch === "~" && text[i + 1] === "~") {
      const closeIdx = text.indexOf("~~", i + 2);
      if (closeIdx > i + 2) {
        flushPlain();
        tokens.push({ kind: "strike", text: text.slice(i + 2, closeIdx) });
        i = closeIdx + 2;
        continue;
      }
    }

    // *italic* (avoid lone '*' or whitespace right after opening '*')
    if (ch === "*" && text[i + 1] !== "*" && text[i + 1] !== undefined && !/\s/.test(text[i + 1])) {
      let closeIdx = -1;
      for (let j = i + 2; j < text.length; j++) {
        if (text[j] === "*" && text[j + 1] !== "*" && text[j - 1] !== "*" && !/\s/.test(text[j - 1])) {
          closeIdx = j;
          break;
        }
      }
      if (closeIdx > i + 1) {
        flushPlain();
        tokens.push({ kind: "italic", text: text.slice(i + 1, closeIdx) });
        i = closeIdx + 1;
        continue;
      }
    }

    plain += ch;
    i++;
  }

  flushPlain();
  return tokens;
}

export function hasInlineMarkdown(text: string): boolean {
  if (!text.includes("`") && !text.includes("*") && !text.includes("~")) {
    return false;
  }
  return parseInlineMarkdown(text).some((t) => t.kind !== "text");
}

export function parseBlockProps(propsJson: string): Record<string, unknown> {
  try {
    const parsed = JSON.parse(propsJson);
    if (parsed && typeof parsed === "object" && !Array.isArray(parsed)) {
      return parsed as Record<string, unknown>;
    }
  } catch {
    // ignore malformed JSON
  }
  return {};
}

export function parseBlockPlainText(contentJson: string): string {
  const spans = parseBlockSpans(contentJson);
  let out = "";
  for (const span of spans) {
    if ("type" in span && span.type === "mention") {
      if (out && !/\s$/.test(out)) out += " ";
      out += `@${span.label}`;
    } else if ("text" in span) {
      out += span.text;
    }
  }
  return out;
}

export function parsePropertyValue(raw: string | undefined): unknown {
  if (raw === undefined) return null;
  try {
    return JSON.parse(raw);
  } catch {
    return null;
  }
}

export function escapeTableCell(raw: string): string {
  return raw.replace(/\r?\n/g, " ").replace(/\|/g, "\\|");
}

export function splitTableRow(line: string): string[] {
  let s = line.trim();
  if (s.startsWith("|")) s = s.slice(1);
  if (s.endsWith("|")) {
    let backslashes = 0;
    for (let k = s.length - 2; k >= 0 && s[k] === "\\"; k--) backslashes++;
    if (backslashes % 2 === 0) s = s.slice(0, -1);
  }
  const cells: string[] = [];
  let current = "";
  for (let i = 0; i < s.length; i++) {
    const ch = s[i];
    if (ch === "\\" && s[i + 1] === "|") {
      current += "|";
      i++;
    } else if (ch === "|") {
      cells.push(current.trim());
      current = "";
    } else {
      current += ch;
    }
  }
  cells.push(current.trim());
  return cells;
}

export function isTableSeparatorLine(line: string): boolean {
  if (!line.includes("|")) return false;
  const cells = splitTableRow(line);
  if (cells.length === 0) return false;
  return cells.every((c) => /^:?-{1,}:?$/.test(c.trim()));
}
