import type { CodeToken, CodeTokenKind } from "../types";
import { pushToken, isDigit, readQuotedString, readNumber, nextNonSpaceIndex } from "../scanners";

const SQL_KEYWORDS = new Set([
  "select", "from", "where", "and", "or", "not", "in", "is", "null", "as", "join",
  "inner", "left", "right", "full", "outer", "cross", "on", "group", "by", "having",
  "order", "asc", "desc", "limit", "offset", "union", "all", "distinct", "insert",
  "into", "values", "update", "set", "delete", "create", "table", "virtual", "index",
  "view", "drop", "alter", "add", "column", "primary", "key", "foreign", "references",
  "unique", "default", "check", "constraint", "if", "exists", "case", "when", "then",
  "else", "end", "like", "ilike", "glob", "between", "returning", "conflict", "do",
  "nothing", "begin", "commit", "rollback", "transaction", "pragma", "with", "recursive",
  "using", "cascade", "explain", "analyze",
]);

const SQL_BUILTINS = new Set([
  "integer", "int", "bigint", "real", "float", "numeric", "text", "varchar", "blob",
  "boolean", "bool", "date", "datetime", "timestamp", "json", "count", "sum", "avg",
  "min", "max", "coalesce", "nullif", "lower", "upper", "length", "substr", "trim",
  "replace", "strftime", "now", "rank", "row_number", "fts5", "true", "false",
]);


export function tokenizeSQL(src: string): CodeToken[] {
  const out: CodeToken[] = [];
  let i = 0;

  while (i < src.length) {
    const ch = src[i];
    const next = src[i + 1] ?? "";

    if (ch === "-" && next === "-") {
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

    if (ch === "'") {
      let j = i + 1;
      while (j < src.length) {
        if (src[j] === "'" && src[j + 1] === "'") {
          j += 2;
          continue;
        }
        if (src[j] === "'") {
          j++;
          break;
        }
        j++;
      }
      pushToken(out, "string", src.slice(i, j));
      i = j;
      continue;
    }

    if (ch === '"' || ch === "`") {
      const stop = readQuotedString(src, i, ch);
      pushToken(out, "prop", src.slice(i, stop));
      i = stop;
      continue;
    }

    if (ch === "?" || (ch === ":" && /[A-Za-z_]/.test(next))) {
      let j = i + 1;
      while (j < src.length && /[A-Za-z0-9_]/.test(src[j])) j++;
      pushToken(out, "var", src.slice(i, j));
      i = j;
      continue;
    }

    if (isDigit(ch)) {
      const stop = readNumber(src, i);
      pushToken(out, "number", src.slice(i, stop));
      i = stop;
      continue;
    }

    if (/[A-Za-z_]/.test(ch)) {
      let j = i + 1;
      while (j < src.length && /[A-Za-z0-9_]/.test(src[j])) j++;
      const word = src.slice(i, j);
      const lower = word.toLowerCase();
      const afterChar = src[nextNonSpaceIndex(src, j)] ?? "";

      let kind: CodeTokenKind = "plain";
      if (SQL_KEYWORDS.has(lower)) kind = "keyword";
      else if (SQL_BUILTINS.has(lower)) kind = afterChar === "(" ? "fn" : "builtin";
      else if (afterChar === "(") kind = "fn";

      pushToken(out, kind, word);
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

    if (/[+\-*/%=<>!|]/.test(ch)) {
      pushToken(out, "operator", ch);
      i++;
      continue;
    }

    if (/[(),.;]/.test(ch)) {
      pushToken(out, "punct", ch);
      i++;
      continue;
    }

    pushToken(out, "plain", ch);
    i++;
  }

  return out;
}
