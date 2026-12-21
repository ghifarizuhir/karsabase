import { CODE_LANGUAGES, type CodeLanguageMeta } from "$lib/codeHighlight";

export interface TextEditResult {
  value: string;
  selectionStart: number;
  selectionEnd: number;
}

/**
 * Applies Tab / Shift+Tab indentation to the current textarea selection.
 * `tabSize` controls spaces per indent level and the maximum outdent width.
 */
export function applyTabIndent(
  value: string,
  start: number,
  end: number,
  outdent: boolean,
  tabSize: number
): TextEditResult {
  const size = Math.max(1, tabSize);
  if (!outdent) {
    const indent = " ".repeat(size);
    if (start === end) {
      return {
        value: value.slice(0, start) + indent + value.slice(end),
        selectionStart: start + indent.length,
        selectionEnd: start + indent.length,
      };
    }
    const lineStart = value.lastIndexOf("\n", start - 1) + 1;
    const lines = value.slice(lineStart, end).split("\n");
    const indented = lines.map((l) => indent + l).join("\n");
    return {
      value: value.slice(0, lineStart) + indented + value.slice(end),
      selectionStart: start + indent.length,
      selectionEnd: end + indent.length * lines.length,
    };
  }

  const lineStart = value.lastIndexOf("\n", start - 1) + 1;
  const lines = value.slice(lineStart, end).split("\n");
  let firstRemoved = 0;
  let totalRemoved = 0;
  const outdentPattern = new RegExp(`^ {1,${size}}|^\\t`);
  const outdented = lines
    .map((l, idx) => {
      const match = l.match(outdentPattern);
      const removed = match ? match[0].length : 0;
      if (idx === 0) firstRemoved = removed;
      totalRemoved += removed;
      return l.slice(removed);
    })
    .join("\n");
  return {
    value: value.slice(0, lineStart) + outdented + value.slice(end),
    selectionStart: Math.max(lineStart, start - firstRemoved),
    selectionEnd: Math.max(lineStart, end - totalRemoved),
  };
}

/** Filters `CODE_LANGUAGES` by label, short name, or alias. */
export function filterLanguages(query: string): CodeLanguageMeta[] {
  const q = query.trim().toLowerCase();
  if (!q) return CODE_LANGUAGES;
  return CODE_LANGUAGES.filter(
    (item) =>
      item.label.toLowerCase().includes(q) ||
      item.short.toLowerCase().includes(q) ||
      item.aliases.some((a) => a.includes(q))
  );
}
