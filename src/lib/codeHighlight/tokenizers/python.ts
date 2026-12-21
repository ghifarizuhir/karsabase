import type { CodeToken, CodeTokenKind } from "../types";
import { pushToken, isDigit, readQuotedString, readNumber, nextNonSpaceIndex } from "../scanners";

const PY_KEYWORDS = new Set([
  "and", "as", "assert", "async", "await", "break", "class", "continue", "def",
  "del", "elif", "else", "except", "finally", "for", "from", "global", "if",
  "import", "in", "is", "lambda", "match", "case", "nonlocal", "not", "or", "pass",
  "raise", "return", "try", "while", "with", "yield",
]);

const PY_BUILTINS = new Set([
  "True", "False", "None", "self", "cls", "print", "len", "range", "enumerate",
  "zip", "map", "filter", "sorted", "reversed", "sum", "min", "max", "abs", "any",
  "all", "int", "float", "str", "bool", "list", "dict", "set", "tuple", "bytes",
  "object", "type", "isinstance", "issubclass", "open", "super", "property",
  "staticmethod", "classmethod", "Exception", "ValueError", "TypeError", "KeyError",
]);


export function tokenizePython(src: string): CodeToken[] {
  const out: CodeToken[] = [];
  let i = 0;
  let prevNonSpaceChar = "";

  while (i < src.length) {
    const ch = src[i];
    const next = src[i + 1] ?? "";

    if (ch === "#") {
      const end = src.indexOf("\n", i);
      const stop = end === -1 ? src.length : end;
      pushToken(out, "comment", src.slice(i, stop));
      i = stop;
      continue;
    }

    // Triple-quoted strings
    const maybePrefix =
      /[fFrRbBuU]/.test(ch) && (next === '"' || next === "'") ? 1 : 0;
    const qStart = i + maybePrefix;
    const qChar = src[qStart];
    if (
      (qChar === '"' || qChar === "'") &&
      src.slice(qStart, qStart + 3) === qChar.repeat(3)
    ) {
      const close = qChar.repeat(3);
      const end = src.indexOf(close, qStart + 3);
      const stop = end === -1 ? src.length : end + 3;
      pushToken(out, "string", src.slice(i, stop));
      prevNonSpaceChar = qChar;
      i = stop;
      continue;
    }

    if (qChar === '"' || qChar === "'") {
      const stop = readQuotedString(src, qStart, qChar);
      pushToken(out, "string", src.slice(i, stop));
      prevNonSpaceChar = qChar;
      i = stop;
      continue;
    }

    // Decorator
    if (ch === "@" && /[A-Za-z_]/.test(next)) {
      let j = i + 1;
      while (j < src.length && /[A-Za-z0-9_.]/.test(src[j])) j++;
      pushToken(out, "attr", src.slice(i, j));
      i = j;
      continue;
    }

    if (isDigit(ch)) {
      const stop = readNumber(src, i);
      pushToken(out, "number", src.slice(i, stop));
      prevNonSpaceChar = src[stop - 1];
      i = stop;
      continue;
    }

    if (/[A-Za-z_]/.test(ch)) {
      let j = i + 1;
      while (j < src.length && /[A-Za-z0-9_]/.test(src[j])) j++;
      const word = src.slice(i, j);
      const afterChar = src[nextNonSpaceIndex(src, j)] ?? "";

      let kind: CodeTokenKind = "plain";
      if (PY_KEYWORDS.has(word)) kind = "keyword";
      else if (PY_BUILTINS.has(word)) kind = "builtin";
      else if (afterChar === "(") kind = /^[A-Z]/.test(word) ? "type" : "fn";
      else if (prevNonSpaceChar === ".") kind = "prop";
      else if (/^[A-Z][A-Za-z0-9_]*$/.test(word)) kind = "type";

      pushToken(out, kind, word);
      prevNonSpaceChar = word[word.length - 1];
      i = j;
      continue;
    }

    if (/\s/.test(ch)) {
      let j = i + 1;
      while (j < src.length && /\s/.test(src[j])) j++;
      pushToken(out, "plain", src.slice(i, j));
      i = j;
      continue;
    }

    if (/[+\-*/%=&|!<>^~:@]/.test(ch)) {
      pushToken(out, "operator", ch);
      prevNonSpaceChar = ch;
      i++;
      continue;
    }

    if (/[()[\]{}.,;]/.test(ch)) {
      pushToken(out, "punct", ch);
      prevNonSpaceChar = ch;
      i++;
      continue;
    }

    pushToken(out, "plain", ch);
    i++;
  }

  return out;
}
