import type { CodeToken, CodeTokenKind } from "../types";
import { pushToken, isDigit, readQuotedString, readNumber, nextNonWhitespaceIndex } from "../scanners";

export function tokenizeJSON(src: string): CodeToken[] {
  const out: CodeToken[] = [];
  let i = 0;

  while (i < src.length) {
    const ch = src[i];
    const next = src[i + 1] ?? "";

    // JSONC comments
    if (ch === "/" && next === "/") {
      const end = src.indexOf("\n", i);
      const stop = end === -1 ? src.length : end;
      pushToken(out, "comment", src.slice(i, stop));
      i = stop;
      continue;
    }
    if (ch === "/" && next === "*") {
      const end = src.indexOf("*/", i + 2);
      const stop = end === -1 ? src.length : end + 2;
      pushToken(out, "comment", src.slice(i, stop));
      i = stop;
      continue;
    }

    if (ch === '"') {
      const stop = readQuotedString(src, i, '"');
      const after = nextNonWhitespaceIndex(src, stop);
      const kind: CodeTokenKind = src[after] === ":" ? "prop" : "string";
      pushToken(out, kind, src.slice(i, stop));
      i = stop;
      continue;
    }

    if (isDigit(ch) || (ch === "-" && isDigit(next))) {
      let j = ch === "-" ? i + 1 : i;
      j = readNumber(src, j);
      pushToken(out, "number", src.slice(i, j));
      i = j;
      continue;
    }

    if (/[a-z]/.test(ch)) {
      let j = i + 1;
      while (j < src.length && /[a-z]/.test(src[j])) j++;
      const word = src.slice(i, j);
      const kind: CodeTokenKind =
        word === "true" || word === "false" || word === "null"
          ? "builtin"
          : "plain";
      pushToken(out, kind, word);
      i = j;
      continue;
    }

    if (/[{}[\]:,]/.test(ch)) {
      pushToken(out, "punct", ch);
      i++;
      continue;
    }

    pushToken(out, "plain", ch);
    i++;
  }

  return out;
}
