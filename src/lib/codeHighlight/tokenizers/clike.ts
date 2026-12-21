import type { CodeToken, CodeTokenKind } from "../types";
import { pushToken, isIdentStart, isIdentPart, isDigit, readQuotedString, readNumber, nextNonSpaceIndex } from "../scanners";

const TS_KEYWORDS = new Set([
  "as", "async", "await", "break", "case", "catch", "class", "const", "continue",
  "debugger", "declare", "default", "delete", "do", "else", "enum", "export",
  "extends", "finally", "for", "from", "function", "get", "if", "implements",
  "import", "in", "infer", "instanceof", "interface", "is", "keyof", "let",
  "module", "namespace", "new", "of", "override", "package", "private", "protected",
  "public", "readonly", "return", "satisfies", "set", "static", "super", "switch",
  "this", "throw", "try", "type", "typeof", "using", "var", "void", "while", "with", "yield",
]);

const TS_BUILTINS = new Set([
  "true", "false", "null", "undefined", "NaN", "Infinity", "console", "window",
  "document", "globalThis", "process", "Promise", "Array", "Object", "Map", "Set",
  "Date", "Error", "RegExp", "JSON", "Math", "Symbol", "Number", "String", "Boolean",
  "BigInt", "Record", "Partial", "Required", "Pick", "Omit", "Readonly", "never",
  "unknown", "any", "string", "number", "boolean", "object", "symbol", "bigint",
]);

const RUST_KEYWORDS = new Set([
  "as", "async", "await", "break", "const", "continue", "crate", "dyn", "else",
  "enum", "extern", "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod",
  "move", "mut", "pub", "ref", "return", "self", "Self", "static", "struct", "super",
  "trait", "type", "unsafe", "use", "where", "while",
]);

const RUST_BUILTINS = new Set([
  "true", "false", "Some", "None", "Ok", "Err", "String", "str", "Vec", "Option",
  "Result", "Box", "Rc", "Arc", "HashMap", "HashSet", "BTreeMap", "BTreeSet",
  "bool", "char", "usize", "isize", "u8", "u16", "u32", "u64", "u128",
  "i8", "i16", "i32", "i64", "i128", "f32", "f64", "println", "eprintln", "format",
  "vec", "panic", "assert", "assert_eq", "todo", "unimplemented", "dbg", "macro_rules",
]);

const GO_KEYWORDS = new Set([
  "break", "case", "chan", "const", "continue", "default", "defer", "else",
  "fallthrough", "for", "func", "go", "goto", "if", "import", "interface", "map",
  "package", "range", "return", "select", "struct", "switch", "type", "var",
]);

const GO_BUILTINS = new Set([
  "true", "false", "nil", "iota", "bool", "byte", "complex64", "complex128",
  "error", "float32", "float64", "int", "int8", "int16", "int32", "int64", "rune",
  "string", "uint", "uint8", "uint16", "uint32", "uint64", "uintptr", "any",
  "append", "cap", "clear", "close", "copy", "delete", "len", "make", "max", "min",
  "new", "panic", "print", "println", "recover",
]);


export function tokenizeCLike(
  src: string,
  lang: "typescript" | "javascript" | "rust" | "go"
): CodeToken[] {
  const out: CodeToken[] = [];
  const keywords =
    lang === "rust" ? RUST_KEYWORDS : lang === "go" ? GO_KEYWORDS : TS_KEYWORDS;
  const builtins =
    lang === "rust" ? RUST_BUILTINS : lang === "go" ? GO_BUILTINS : TS_BUILTINS;
  let i = 0;
  let prevNonSpaceChar = "";

  while (i < src.length) {
    const ch = src[i];
    const next = src[i + 1] ?? "";

    // Line comment
    if (ch === "/" && next === "/") {
      const end = src.indexOf("\n", i);
      const stop = end === -1 ? src.length : end;
      pushToken(out, "comment", src.slice(i, stop));
      i = stop;
      continue;
    }

    // Block comment
    if (ch === "/" && next === "*") {
      const end = src.indexOf("*/", i + 2);
      const stop = end === -1 ? src.length : end + 2;
      pushToken(out, "comment", src.slice(i, stop));
      i = stop;
      continue;
    }

    // Rust attribute #[...] / #![...]
    if (lang === "rust" && ch === "#" && (next === "[" || (next === "!" && src[i + 2] === "["))) {
      let j = i;
      let depth = 0;
      while (j < src.length) {
        if (src[j] === "[") depth++;
        else if (src[j] === "]") {
          depth--;
          if (depth === 0) {
            j++;
            break;
          }
        }
        if (src[j] === "\n" && depth === 0) break;
        j++;
      }
      pushToken(out, "attr", src.slice(i, j));
      i = j;
      continue;
    }

    // Rust raw string r#"..."# / r"..."
    if (lang === "rust" && ch === "r" && (next === '"' || next === "#")) {
      let hashes = 0;
      let j = i + 1;
      while (src[j] === "#") {
        hashes++;
        j++;
      }
      if (src[j] === '"') {
        const close = '"' + "#".repeat(hashes);
        const end = src.indexOf(close, j + 1);
        const stop = end === -1 ? src.length : end + close.length;
        pushToken(out, "string", src.slice(i, stop));
        prevNonSpaceChar = '"';
        i = stop;
        continue;
      }
    }

    // Rust lifetime 'a
    if (
      lang === "rust" &&
      ch === "'" &&
      /[a-zA-Z_]/.test(next) &&
      src[i + 2] !== "'"
    ) {
      let j = i + 1;
      while (j < src.length && /[A-Za-z0-9_]/.test(src[j])) j++;
      pushToken(out, "attr", src.slice(i, j));
      i = j;
      continue;
    }

    // Decorator in TS/JS
    if ((lang === "typescript" || lang === "javascript") && ch === "@" && isIdentStart(next)) {
      let j = i + 1;
      while (j < src.length && isIdentPart(src[j])) j++;
      pushToken(out, "attr", src.slice(i, j));
      i = j;
      continue;
    }

    // Strings
    if (ch === '"' || ch === "'" || ch === "`") {
      if (ch === "`" && (lang === "typescript" || lang === "javascript")) {
        // Template literal with ${...} expression coloring
        let j = i + 1;
        let segStart = i;
        while (j < src.length) {
          if (src[j] === "\\" && j + 1 < src.length) {
            j += 2;
            continue;
          }
          if (src[j] === "$" && src[j + 1] === "{") {
            pushToken(out, "string", src.slice(segStart, j));
            pushToken(out, "punct", "${");
            let depth = 1;
            let k = j + 2;
            const exprStart = k;
            while (k < src.length && depth > 0) {
              if (src[k] === "{") depth++;
              else if (src[k] === "}") depth--;
              if (depth > 0) k++;
            }
            const inner = tokenizeCLike(src.slice(exprStart, k), lang);
            for (const t of inner) pushToken(out, t.kind, t.text);
            if (k < src.length && src[k] === "}") {
              pushToken(out, "punct", "}");
              k++;
            }
            segStart = k;
            j = k;
            continue;
          }
          if (src[j] === "`") {
            j++;
            break;
          }
          j++;
        }
        pushToken(out, "string", src.slice(segStart, j));
        prevNonSpaceChar = "`";
        i = j;
        continue;
      }

      const stop = readQuotedString(src, i, ch);
      pushToken(out, "string", src.slice(i, stop));
      prevNonSpaceChar = ch;
      i = stop;
      continue;
    }

    // Numbers
    if (isDigit(ch) && !isIdentPart(prevNonSpaceChar === "." ? "x" : "")) {
      const stop = readNumber(src, i);
      pushToken(out, "number", src.slice(i, stop));
      prevNonSpaceChar = src[stop - 1];
      i = stop;
      continue;
    }

    // Identifiers
    if (isIdentStart(ch)) {
      let j = i + 1;
      while (j < src.length && isIdentPart(src[j])) j++;
      const word = src.slice(i, j);
      const afterIdx = nextNonSpaceIndex(src, j);
      const afterChar = src[afterIdx] ?? "";

      let kind: CodeTokenKind = "plain";
      if (keywords.has(word)) {
        kind = "keyword";
      } else if (builtins.has(word)) {
        kind = afterChar === "!" && lang === "rust" ? "fn" : "builtin";
      } else if (lang === "rust" && afterChar === "!") {
        kind = "fn";
      } else if (afterChar === "(") {
        kind = /^[A-Z]/.test(word) ? "type" : "fn";
      } else if (prevNonSpaceChar === ".") {
        kind = "prop";
      } else if (
        /^[A-Z][A-Za-z0-9_]*$/.test(word) &&
        !(word.length > 1 && word === word.toUpperCase())
      ) {
        kind = "type";
      } else if (word.length > 1 && /^[A-Z0-9_]+$/.test(word)) {
        kind = "number"; // ALL_CAPS constants
      } else if (afterChar === ":" && src[afterIdx + 1] !== ":") {
        kind = "prop";
      }

      pushToken(out, kind, word);
      prevNonSpaceChar = word[word.length - 1];
      i = j;
      continue;
    }

    // Whitespace
    if (/\s/.test(ch)) {
      let j = i + 1;
      while (j < src.length && /\s/.test(src[j])) j++;
      pushToken(out, "plain", src.slice(i, j));
      i = j;
      continue;
    }

    // Operators
    if (/[+\-*/%=&|!<>^~?:]/.test(ch)) {
      pushToken(out, "operator", ch);
      prevNonSpaceChar = ch;
      i++;
      continue;
    }

    // Punctuation
    if (/[()[\]{}.,;@]/.test(ch)) {
      pushToken(out, "punct", ch);
      prevNonSpaceChar = ch;
      i++;
      continue;
    }

    pushToken(out, "plain", ch);
    prevNonSpaceChar = ch;
    i++;
  }

  return out;
}
