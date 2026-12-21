import type { CodeToken } from "../types";
import { pushToken, isDigit, isHexDigit, readQuotedString, readNumber, nextNonSpaceIndex } from "../scanners";

export function tokenizeCSS(src: string): CodeToken[] {
  const out: CodeToken[] = [];
  let i = 0;
  let inBlock = 0;

  while (i < src.length) {
    const ch = src[i];
    const next = src[i + 1] ?? "";

    if (ch === "/" && next === "*") {
      const end = src.indexOf("*/", i + 2);
      const stop = end === -1 ? src.length : end + 2;
      pushToken(out, "comment", src.slice(i, stop));
      i = stop;
      continue;
    }

    if (ch === '"' || ch === "'") {
      const stop = readQuotedString(src, i, ch);
      pushToken(out, "string", src.slice(i, stop));
      i = stop;
      continue;
    }

    if (ch === "{") {
      inBlock++;
      pushToken(out, "punct", "{");
      i++;
      continue;
    }
    if (ch === "}") {
      inBlock = Math.max(0, inBlock - 1);
      pushToken(out, "punct", "}");
      i++;
      continue;
    }

    if (ch === "@" && /[A-Za-z-]/.test(next)) {
      let j = i + 1;
      while (j < src.length && /[A-Za-z0-9_-]/.test(src[j])) j++;
      pushToken(out, "keyword", src.slice(i, j));
      i = j;
      continue;
    }

    // Hex color inside declarations
    if (inBlock > 0 && ch === "#" && isHexDigit(next)) {
      let j = i + 1;
      while (j < src.length && isHexDigit(src[j])) j++;
      pushToken(out, "number", src.slice(i, j));
      i = j;
      continue;
    }

    // CSS custom properties --foo or properties before :
    if (inBlock > 0 && /[A-Za-z-]/.test(ch)) {
      let j = i + 1;
      while (j < src.length && /[A-Za-z0-9_-]/.test(src[j])) j++;
      const word = src.slice(i, j);
      const afterIdx = nextNonSpaceIndex(src, j);
      if (src[afterIdx] === ":") {
        pushToken(out, "prop", word);
      } else if (src[j] === "(") {
        pushToken(out, "fn", word);
      } else if (word.startsWith("--")) {
        pushToken(out, "var", word);
      } else {
        pushToken(out, "string", word);
      }
      i = j;
      continue;
    }

    // Selectors outside block
    if (inBlock === 0 && /[.#A-Za-z*]/.test(ch)) {
      let j = i + 1;
      while (j < src.length && /[A-Za-z0-9_-]/.test(src[j])) j++;
      pushToken(out, ch === "." || ch === "#" ? "type" : "tag", src.slice(i, j));
      i = j;
      continue;
    }

    if (inBlock > 0 && isDigit(ch)) {
      let j = readNumber(src, i);
      if (src[j] === "%") j++;
      pushToken(out, "number", src.slice(i, j));
      i = j;
      continue;
    }

    if (ch === "!" && src.slice(i, i + 10) === "!important") {
      pushToken(out, "keyword", "!important");
      i += 10;
      continue;
    }

    if (/[:;,()]/.test(ch)) {
      pushToken(out, "punct", ch);
      i++;
      continue;
    }

    pushToken(out, "plain", ch);
    i++;
  }

  return out;
}
