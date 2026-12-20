export type CodeLanguage =
  | "plaintext"
  | "typescript"
  | "javascript"
  | "rust"
  | "python"
  | "sql"
  | "json"
  | "bash"
  | "powershell"
  | "html"
  | "css"
  | "yaml"
  | "toml"
  | "go"
  | "markdown"
  | "diff"
  | "mermaid";

export type CodeVariant = "editor" | "minimal" | "terminal" | "bordered";

export type CodeTheme =
  | "tokyo-night"
  | "one-dark"
  | "github-dark"
  | "monokai"
  | "gruvbox";

export interface CodeProps {
  language: string;
  title: string;
  isTerminal: boolean;
}

export interface CodeLanguageMeta {
  id: CodeLanguage;
  label: string;
  short: string;
  color: string;
  tabSize: number;
  aliases: string[];
}

export interface CodeVariantMeta {
  id: CodeVariant;
  label: string;
  description: string;
}

export interface CodeThemeMeta {
  id: CodeTheme;
  label: string;
  bg: string;
  swatches: [string, string, string, string];
}

export type CodeTokenKind =
  | "plain"
  | "keyword"
  | "string"
  | "comment"
  | "number"
  | "fn"
  | "type"
  | "prop"
  | "operator"
  | "punct"
  | "tag"
  | "attr"
  | "builtin"
  | "var"
  | "diff-add"
  | "diff-del"
  | "diff-hunk";

export interface CodeToken {
  kind: CodeTokenKind;
  text: string;
}

export const CODE_LANGUAGES: CodeLanguageMeta[] = [
  { id: "plaintext", label: "Plain Text", short: "TXT", color: "#94a3b8", tabSize: 2, aliases: ["", "txt", "text", "plain", "plaintext"] },
  { id: "typescript", label: "TypeScript", short: "TS", color: "#3b82f6", tabSize: 2, aliases: ["ts", "tsx", "mts", "cts", "typescript"] },
  { id: "javascript", label: "JavaScript", short: "JS", color: "#facc15", tabSize: 2, aliases: ["js", "jsx", "mjs", "cjs", "javascript"] },
  { id: "rust", label: "Rust", short: "RS", color: "#fb923c", tabSize: 4, aliases: ["rs", "rust"] },
  { id: "python", label: "Python", short: "PY", color: "#38bdf8", tabSize: 4, aliases: ["py", "pyw", "python"] },
  { id: "sql", label: "SQL", short: "SQL", color: "#34d399", tabSize: 2, aliases: ["sql", "sqlite", "postgres", "postgresql", "mysql"] },
  { id: "json", label: "JSON", short: "JSON", color: "#a78bfa", tabSize: 2, aliases: ["json", "jsonc", "json5"] },
  { id: "bash", label: "Bash / Shell", short: "SH", color: "#4ade80", tabSize: 2, aliases: ["sh", "bash", "zsh", "shell", "console", "terminal"] },
  { id: "powershell", label: "PowerShell", short: "PS1", color: "#60a5fa", tabSize: 2, aliases: ["ps1", "pwsh", "powershell"] },
  { id: "html", label: "HTML / Svelte", short: "HTML", color: "#f87171", tabSize: 2, aliases: ["html", "htm", "xml", "svg", "svelte", "vue"] },
  { id: "css", label: "CSS", short: "CSS", color: "#818cf8", tabSize: 2, aliases: ["css", "scss", "sass", "less"] },
  { id: "yaml", label: "YAML", short: "YML", color: "#f472b6", tabSize: 2, aliases: ["yaml", "yml"] },
  { id: "toml", label: "TOML", short: "TOML", color: "#c084fc", tabSize: 2, aliases: ["toml", "ini", "cfg"] },
  { id: "go", label: "Go", short: "GO", color: "#22d3ee", tabSize: 4, aliases: ["go", "golang"] },
  { id: "markdown", label: "Markdown", short: "MD", color: "#cbd5e1", tabSize: 2, aliases: ["md", "markdown"] },
  { id: "diff", label: "Diff", short: "DIFF", color: "#a3e635", tabSize: 2, aliases: ["diff", "patch"] },
  { id: "mermaid", label: "Mermaid", short: "MMD", color: "#ff3670", tabSize: 2, aliases: ["mermaid", "mmd"] },
];

export const CODE_VARIANTS: CodeVariantMeta[] = [
  { id: "editor", label: "Editor", description: "Header bar with line numbers" },
  { id: "minimal", label: "Minimal", description: "Clean frame; controls appear on hover" },
  { id: "terminal", label: "Terminal", description: "Window dots and dark console" },
  { id: "bordered", label: "Accent", description: "Colored left border by language" },
];

export const CODE_THEMES: CodeThemeMeta[] = [
  { id: "tokyo-night", label: "Tokyo Night", bg: "#141620", swatches: ["#bb9af7", "#7aa2f7", "#9ece6a", "#ff9e64"] },
  { id: "one-dark", label: "One Dark", bg: "#1e2127", swatches: ["#c678dd", "#61afef", "#98c379", "#e5c07b"] },
  { id: "github-dark", label: "GitHub Dark", bg: "#12161c", swatches: ["#ff7b72", "#d2a8ff", "#a5d6ff", "#ffa657"] },
  { id: "monokai", label: "Monokai", bg: "#1d1c19", swatches: ["#f92672", "#66d9ef", "#a6e22e", "#e6db74"] },
  { id: "gruvbox", label: "Gruvbox", bg: "#1d1b19", swatches: ["#fb4934", "#8ec07c", "#b8bb26", "#fabd2f"] },
];

const LANG_BY_ID = new Map<CodeLanguage, CodeLanguageMeta>(
  CODE_LANGUAGES.map((l) => [l.id, l])
);

const ALIAS_TO_LANG = new Map<string, CodeLanguage>();
for (const lang of CODE_LANGUAGES) {
  for (const alias of lang.aliases) {
    ALIAS_TO_LANG.set(alias, lang.id);
  }
}

export function normalizeCodeLanguage(raw: string | undefined): CodeLanguage {
  const key = (raw ?? "").trim().toLowerCase();
  return ALIAS_TO_LANG.get(key) ?? "plaintext";
}

export function getCodeLanguageMeta(raw: string | undefined): CodeLanguageMeta {
  const id = normalizeCodeLanguage(raw);
  return LANG_BY_ID.get(id) ?? CODE_LANGUAGES[0];
}

export function parseCodeProps(props: Record<string, unknown>): CodeProps {
  const language = typeof props.language === "string" ? props.language : "";
  const title = typeof props.title === "string" ? props.title : "";
  const isTerminal = props.variant === "terminal";

  return {
    language,
    title,
    isTerminal,
  };
}

// ---------- Keyword tables ----------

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

const BASH_KEYWORDS = new Set([
  "if", "then", "else", "elif", "fi", "for", "while", "until", "do", "done", "in",
  "case", "esac", "function", "return", "local", "export", "readonly", "unset",
  "source", "alias", "exit", "break", "continue", "select", "time", "trap",
]);

const BASH_BUILTINS = new Set([
  "echo", "printf", "cd", "pwd", "ls", "cp", "mv", "rm", "mkdir", "rmdir", "touch",
  "cat", "head", "tail", "grep", "rg", "sed", "awk", "find", "chmod", "chown",
  "curl", "wget", "tar", "zip", "unzip", "git", "npm", "npx", "pnpm", "yarn",
  "node", "bun", "deno", "cargo", "rustc", "rustup", "python", "python3", "pip",
  "go", "docker", "kubectl", "ssh", "scp", "sudo", "apt", "brew", "winget",
  "true", "false", "test", "clear", "env", "which", "kill", "ps", "sqlite3",
]);

const PS_KEYWORDS = new Set([
  "if", "else", "elseif", "switch", "for", "foreach", "while", "do", "until",
  "break", "continue", "return", "function", "filter", "param", "begin", "process",
  "end", "try", "catch", "finally", "throw", "class", "enum", "using", "in",
  "and", "or", "not", "eq", "ne", "gt", "ge", "lt", "le", "like", "match",
]);

// ---------- Helper scanners ----------

function pushToken(out: CodeToken[], kind: CodeTokenKind, text: string) {
  if (!text) return;
  const last = out[out.length - 1];
  if (last && last.kind === kind) {
    last.text += text;
  } else {
    out.push({ kind, text });
  }
}

function isIdentStart(ch: string): boolean {
  return /[A-Za-z_$]/.test(ch);
}

function isIdentPart(ch: string): boolean {
  return /[A-Za-z0-9_$]/.test(ch);
}

function isDigit(ch: string): boolean {
  return ch >= "0" && ch <= "9";
}

function isHexDigit(ch: string): boolean {
  return /[0-9a-fA-F]/.test(ch);
}

function readQuotedString(src: string, start: number, quote: string): number {
  let i = start + 1;
  while (i < src.length) {
    const ch = src[i];
    if (ch === "\\" && i + 1 < src.length) {
      i += 2;
      continue;
    }
    if (ch === quote) {
      return i + 1;
    }
    if (quote !== "`" && ch === "\n") {
      return i;
    }
    i++;
  }
  return src.length;
}

function readNumber(src: string, start: number): number {
  let i = start;
  if (src[i] === "0" && i + 1 < src.length) {
    const next = src[i + 1];
    if (next === "x" || next === "X") {
      i += 2;
      while (i < src.length && (isHexDigit(src[i]) || src[i] === "_")) i++;
      return i;
    }
    if (next === "b" || next === "B" || next === "o" || next === "O") {
      i += 2;
      while (i < src.length && (/[0-7]/.test(src[i]) || src[i] === "_")) i++;
      return i;
    }
  }
  while (i < src.length && (isDigit(src[i]) || src[i] === "_")) i++;
  if (i + 1 < src.length && src[i] === "." && isDigit(src[i + 1])) {
    i++;
    while (i < src.length && (isDigit(src[i]) || src[i] === "_")) i++;
  }
  if (i < src.length && (src[i] === "e" || src[i] === "E")) {
    let j = i + 1;
    if (j < src.length && (src[j] === "+" || src[j] === "-")) j++;
    if (j < src.length && isDigit(src[j])) {
      i = j;
      while (i < src.length && isDigit(src[i])) i++;
    }
  }
  // Numeric suffixes (Rust u32/f64/usize, JS n)
  while (i < src.length && /[A-Za-z0-9]/.test(src[i])) i++;
  return i;
}

function nextNonSpaceIndex(src: string, start: number): number {
  let i = start;
  while (i < src.length && (src[i] === " " || src[i] === "\t")) i++;
  return i;
}

function nextNonWhitespaceIndex(src: string, start: number): number {
  let i = start;
  while (i < src.length && /\s/.test(src[i])) i++;
  return i;
}

// ---------- Tokenizers ----------

function tokenizeCLike(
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

function tokenizePython(src: string): CodeToken[] {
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

function tokenizeSQL(src: string): CodeToken[] {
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

function tokenizeJSON(src: string): CodeToken[] {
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

function tokenizeShell(src: string, isPowerShell: boolean): CodeToken[] {
  const out: CodeToken[] = [];
  let i = 0;
  let lineStart = true;

  while (i < src.length) {
    const ch = src[i];
    const next = src[i + 1] ?? "";

    if (ch === "\n") {
      pushToken(out, "plain", "\n");
      lineStart = true;
      i++;
      continue;
    }

    if (lineStart && (ch === " " || ch === "\t")) {
      pushToken(out, "plain", ch);
      i++;
      continue;
    }

    // Shell prompt marker at line start (`$ ` or `PS> ` or `> `)
    if (lineStart) {
      if (!isPowerShell && ch === "$" && next === " ") {
        pushToken(out, "operator", "$");
        pushToken(out, "plain", " ");
        i += 2;
        lineStart = false;
        continue;
      }
      if (isPowerShell && src.slice(i, i + 4) === "PS> ") {
        pushToken(out, "operator", "PS>");
        pushToken(out, "plain", " ");
        i += 4;
        lineStart = false;
        continue;
      }
    }

    lineStart = false;

    if (ch === "#") {
      const end = src.indexOf("\n", i);
      const stop = end === -1 ? src.length : end;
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

    // Variables $VAR / ${VAR} / $env:FOO
    if (ch === "$") {
      if (next === "{") {
        const end = src.indexOf("}", i + 2);
        const stop = end === -1 ? src.length : end + 1;
        pushToken(out, "var", src.slice(i, stop));
        i = stop;
        continue;
      }
      let j = i + 1;
      while (j < src.length && /[A-Za-z0-9_:]/.test(src[j])) j++;
      if (j > i + 1) {
        pushToken(out, "var", src.slice(i, j));
        i = j;
        continue;
      }
    }

    // Flags (--flag, -f, -Path)
    if (
      ch === "-" &&
      (next === "-" || /[A-Za-z]/.test(next)) &&
      (i === 0 || /\s/.test(src[i - 1]))
    ) {
      let j = i + 1;
      while (j < src.length && /[A-Za-z0-9_-]/.test(src[j])) j++;
      pushToken(out, "attr", src.slice(i, j));
      i = j;
      continue;
    }

    if (/[A-Za-z_]/.test(ch)) {
      let j = i + 1;
      while (j < src.length && /[A-Za-z0-9_.-]/.test(src[j])) j++;
      const word = src.slice(i, j);
      const lower = word.toLowerCase();

      let kind: CodeTokenKind = "plain";
      if (isPowerShell) {
        if (PS_KEYWORDS.has(lower)) kind = "keyword";
        else if (/^[A-Z][a-z]+-[A-Z][A-Za-z0-9]*$/.test(word)) kind = "fn"; // Get-ChildItem
        else if (BASH_BUILTINS.has(lower)) kind = "builtin";
      } else {
        if (BASH_KEYWORDS.has(word)) kind = "keyword";
        else if (BASH_BUILTINS.has(word)) kind = "builtin";
        else if (src[j] === "(" && src[j + 1] === ")") kind = "fn";
      }

      pushToken(out, kind, word);
      i = j;
      continue;
    }

    if (isDigit(ch) && (i === 0 || /[\s=:,([/]/.test(src[i - 1]))) {
      const stop = readNumber(src, i);
      pushToken(out, "number", src.slice(i, stop));
      i = stop;
      continue;
    }

    if (/[|&;<>]/.test(ch)) {
      pushToken(out, "operator", ch);
      i++;
      continue;
    }

    pushToken(out, "plain", ch);
    i++;
  }

  return out;
}

function tokenizeHTML(src: string): CodeToken[] {
  const out: CodeToken[] = [];
  let i = 0;

  while (i < src.length) {
    if (src.startsWith("<!--", i)) {
      const end = src.indexOf("-->", i + 4);
      const stop = end === -1 ? src.length : end + 3;
      pushToken(out, "comment", src.slice(i, stop));
      i = stop;
      continue;
    }

    // Svelte block tags {#if ...}, {/if}, {:else}, {@const ...}
    if (src[i] === "{" && /[#/:@]/.test(src[i + 1] ?? "")) {
      const end = src.indexOf("}", i + 1);
      const stop = end === -1 ? src.length : end + 1;
      pushToken(out, "keyword", src.slice(i, stop));
      i = stop;
      continue;
    }

    if (src[i] === "<" && (/[A-Za-z/!]/.test(src[i + 1] ?? ""))) {
      pushToken(out, "punct", src[i] === "<" && src[i + 1] === "/" ? "</" : "<");
      i += src[i + 1] === "/" ? 2 : 1;

      // Tag name
      let j = i;
      while (j < src.length && /[A-Za-z0-9:._!-]/.test(src[j])) j++;
      pushToken(out, "tag", src.slice(i, j));
      i = j;

      // Attributes until >
      while (i < src.length && src[i] !== ">") {
        const ch = src[i];
        if (ch === "/" && src[i + 1] === ">") {
          pushToken(out, "punct", "/>");
          i += 2;
          break;
        }
        if (ch === '"' || ch === "'") {
          const stop = readQuotedString(src, i, ch);
          pushToken(out, "string", src.slice(i, stop));
          i = stop;
          continue;
        }
        if (ch === "{") {
          let depth = 1;
          let k = i + 1;
          while (k < src.length && depth > 0) {
            if (src[k] === "{") depth++;
            else if (src[k] === "}") depth--;
            k++;
          }
          pushToken(out, "punct", "{");
          const inner = tokenizeCLike(src.slice(i + 1, Math.max(i + 1, k - 1)), "typescript");
          for (const t of inner) pushToken(out, t.kind, t.text);
          if (src[k - 1] === "}") pushToken(out, "punct", "}");
          i = k;
          continue;
        }
        if (ch === "=") {
          pushToken(out, "operator", "=");
          i++;
          continue;
        }
        if (/[A-Za-z:@_-]/.test(ch)) {
          let k = i + 1;
          while (k < src.length && /[A-Za-z0-9:@._|-]/.test(src[k])) k++;
          pushToken(out, "attr", src.slice(i, k));
          i = k;
          continue;
        }
        pushToken(out, "plain", ch);
        i++;
      }

      if (src[i] === ">") {
        pushToken(out, "punct", ">");
        i++;
      }
      continue;
    }

    pushToken(out, "plain", src[i]);
    i++;
  }

  return out;
}

function tokenizeCSS(src: string): CodeToken[] {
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

function tokenizeYAML(src: string): CodeToken[] {
  const out: CodeToken[] = [];
  const lines = src.split("\n");

  lines.forEach((line, lineIdx) => {
    if (lineIdx > 0) pushToken(out, "plain", "\n");
    const trimmed = line.trimStart();
    if (trimmed.startsWith("#")) {
      pushToken(out, "comment", line);
      return;
    }
    if (trimmed === "---" || trimmed === "...") {
      pushToken(out, "punct", line);
      return;
    }

    const kvMatch = line.match(/^(\s*(?:-\s+)?)([A-Za-z0-9_.-]+)(\s*:)(\s*.*)$/);
    if (kvMatch) {
      const [, prefix, key, colon, rest] = kvMatch;
      if (prefix.includes("-")) {
        const dashIdx = prefix.indexOf("-");
        pushToken(out, "plain", prefix.slice(0, dashIdx));
        pushToken(out, "operator", "-");
        pushToken(out, "plain", prefix.slice(dashIdx + 1));
      } else {
        pushToken(out, "plain", prefix);
      }
      pushToken(out, "prop", key);
      pushToken(out, "punct", colon);
      tokenizeYamlValue(out, rest);
      return;
    }

    if (trimmed.startsWith("- ")) {
      const dashIdx = line.indexOf("-");
      pushToken(out, "plain", line.slice(0, dashIdx));
      pushToken(out, "operator", "-");
      tokenizeYamlValue(out, line.slice(dashIdx + 1));
      return;
    }

    tokenizeYamlValue(out, line);
  });

  return out;
}

function tokenizeYamlValue(out: CodeToken[], raw: string) {
  const trimmed = raw.trim();
  if (!trimmed) {
    pushToken(out, "plain", raw);
    return;
  }
  const leadLen = raw.length - raw.trimStart().length;
  pushToken(out, "plain", raw.slice(0, leadLen));
  const body = raw.slice(leadLen);

  // Split trailing comment (only when preceded by space)
  let value = body;
  let comment = "";
  const hashIdx = body.search(/\s#/);
  if (hashIdx !== -1 && !body.startsWith('"') && !body.startsWith("'")) {
    value = body.slice(0, hashIdx + 1);
    comment = body.slice(hashIdx + 1);
  }

  const vt = value.trim();
  if (vt === "true" || vt === "false" || vt === "null" || vt === "~") {
    pushToken(out, "builtin", value);
  } else if (/^-?\d+(?:\.\d+)?$/.test(vt)) {
    pushToken(out, "number", value);
  } else if (vt.startsWith('"') || vt.startsWith("'")) {
    pushToken(out, "string", value);
  } else if (vt.startsWith("[") || vt.startsWith("{")) {
    const inner = tokenizeJSON(value);
    for (const t of inner) pushToken(out, t.kind, t.text);
  } else {
    pushToken(out, "string", value);
  }
  if (comment) pushToken(out, "comment", comment);
}

function tokenizeTOML(src: string): CodeToken[] {
  const out: CodeToken[] = [];
  const lines = src.split("\n");

  lines.forEach((line, lineIdx) => {
    if (lineIdx > 0) pushToken(out, "plain", "\n");
    const trimmed = line.trim();
    if (trimmed.startsWith("#")) {
      pushToken(out, "comment", line);
      return;
    }
    if (/^\[+[^\]]+\]+$/.test(trimmed)) {
      pushToken(out, "type", line);
      return;
    }
    const eqIdx = line.indexOf("=");
    if (eqIdx !== -1) {
      pushToken(out, "prop", line.slice(0, eqIdx));
      pushToken(out, "operator", "=");
      tokenizeYamlValue(out, line.slice(eqIdx + 1));
      return;
    }
    pushToken(out, "plain", line);
  });

  return out;
}

function tokenizeMarkdown(src: string): CodeToken[] {
  const out: CodeToken[] = [];
  const lines = src.split("\n");

  lines.forEach((line, lineIdx) => {
    if (lineIdx > 0) pushToken(out, "plain", "\n");
    const trimmed = line.trimStart();
    if (/^#{1,6}\s/.test(trimmed)) {
      pushToken(out, "keyword", line);
      return;
    }
    if (trimmed.startsWith(">")) {
      pushToken(out, "comment", line);
      return;
    }
    if (trimmed.startsWith("```")) {
      pushToken(out, "attr", line);
      return;
    }
    const listMatch = line.match(/^(\s*(?:[-*+]|\d+\.)\s+)(.*)$/);
    if (listMatch) {
      pushToken(out, "operator", listMatch[1]);
      pushToken(out, "plain", listMatch[2]);
      return;
    }
    pushToken(out, "plain", line);
  });

  return out;
}

function tokenizeDiff(src: string): CodeToken[] {
  const out: CodeToken[] = [];
  const lines = src.split("\n");

  lines.forEach((line, lineIdx) => {
    if (lineIdx > 0) pushToken(out, "plain", "\n");
    if (line.startsWith("@@") || line.startsWith("diff ") || line.startsWith("index ")) {
      pushToken(out, "diff-hunk", line);
    } else if (line.startsWith("+++") || line.startsWith("---")) {
      pushToken(out, "attr", line);
    } else if (line.startsWith("+")) {
      pushToken(out, "diff-add", line);
    } else if (line.startsWith("-")) {
      pushToken(out, "diff-del", line);
    } else {
      pushToken(out, "plain", line);
    }
  });

  return out;
}

const MERMAID_KEYWORDS = new Set([
  "flowchart",
  "graph",
  "sequenceDiagram",
  "classDiagram",
  "stateDiagram",
  "stateDiagram-v2",
  "erDiagram",
  "gantt",
  "pie",
  "gitGraph",
  "mindmap",
  "timeline",
  "quadrantChart",
  "journey",
  "kanban",
  "architecture-beta",
  "architecture",
  "block-beta",
  "sankey-beta",
  "xychart-beta",
  "packet-beta",
  "requirementDiagram",
  "venn-beta",
  "ishikawa-beta",
  "C4Context",
  "C4Container",
  "C4Component",
  "C4Dynamic",
  "C4Deployment",
  "radar-beta",
  "treemap-beta",
  "treeview",
  "treeview-beta",
  "treeView",
  "treeView-beta",
  "zenuml",
  "usecase",
  "wardley-beta",
  "agentflow",
  "cynefin",
  "eventmodeling",
  "railroad",
  "json",
  "axis",
  "curve",
  "max",
  "min",
  "set",
  "union",
  "columns",
  "space",
  "requirement",
  "element",
  "satisfies",
  "verifies",
  "subgraph",
  "end",
  "participant",
  "actor",
  "activate",
  "deactivate",
  "Note",
  "note",
  "over",
  "left",
  "right",
  "of",
  "loop",
  "alt",
  "else",
  "opt",
  "par",
  "and",
  "critical",
  "break",
  "rect",
  "section",
  "title",
  "dateFormat",
  "axisFormat",
  "tickInterval",
  "excludes",
  "includes",
  "todayMarker",
  "class",
  "classDef",
  "style",
  "linkStyle",
  "click",
  "direction",
  "TD",
  "TB",
  "BT",
  "RL",
  "LR",
  "state",
  "as",
  "commit",
  "branch",
  "checkout",
  "merge",
  "cherry-pick",
  "order",
  "true",
  "false",
  "accTitle",
  "accDescr",
  "x-axis",
  "y-axis",
  "bar",
  "line",
  "showData",
  "service",
  "group",
  "junction",
  "in",
  "autonumber",
  "done",
  "active",
  "crit",
  "milestone",
  "after",
  "quadrant-1",
  "quadrant-2",
  "quadrant-3",
  "quadrant-4",
]);

function tokenizeMermaidLine(line: string, out: CodeToken[]) {
  const trimmed = line.trimStart();
  if (trimmed.startsWith("%%{")) {
    pushToken(out, "attr", line);
    return;
  }
  if (trimmed.startsWith("%%")) {
    pushToken(out, "comment", line);
    return;
  }
  if (trimmed === "---") {
    pushToken(out, "attr", line);
    return;
  }

  let i = 0;
  const len = line.length;
  while (i < len) {
    const ch = line[i];

    // Whitespace
    if (ch === " " || ch === "\t") {
      let j = i + 1;
      while (j < len && (line[j] === " " || line[j] === "\t")) j++;
      pushToken(out, "plain", line.slice(i, j));
      i = j;
      continue;
    }

    // Quoted strings
    if (ch === '"' || ch === "'") {
      let j = i + 1;
      while (j < len) {
        if (line[j] === "\\" && j + 1 < len) {
          j += 2;
          continue;
        }
        if (line[j] === ch) {
          j++;
          break;
        }
        j++;
      }
      pushToken(out, "string", line.slice(i, j));
      i = j;
      continue;
    }

    // Hex colors
    if (ch === "#" && /[0-9a-fA-F]/.test(line[i + 1] ?? "")) {
      let j = i + 1;
      while (j < len && /[0-9a-fA-F]/.test(line[j])) j++;
      pushToken(out, "number", line.slice(i, j));
      i = j;
      continue;
    }

    // Arrows & Mermaid connectors
    const rest = line.slice(i);
    const arrowMatch = rest.match(
      /^(?:<<-->>|<-->|-->>|->>|-->|->|-.->|-\.-|==>|===|---|--x|--o|x--x|o--o|\|\|--o\{|\|\|--\|\{|\}o--\|\||\}\|--\|\||\|\|--o\||\}\|--o\{|\|\|\.\.o\{|\|\|\.\.\|\{)/
    );
    if (arrowMatch) {
      pushToken(out, "operator", arrowMatch[0]);
      i += arrowMatch[0].length;
      continue;
    }

    // Identifiers / keywords
    if (/[A-Za-z_]/.test(ch)) {
      let j = i + 1;
      while (j < len && /[A-Za-z0-9_-]/.test(line[j])) j++;
      const word = line.slice(i, j);
      if (MERMAID_KEYWORDS.has(word)) {
        pushToken(out, "keyword", word);
      } else {
        pushToken(out, "plain", word);
      }
      i = j;
      continue;
    }

    // Numbers
    if (/[0-9]/.test(ch)) {
      let j = i + 1;
      while (j < len && /[0-9.]/.test(line[j])) j++;
      pushToken(out, "number", line.slice(i, j));
      i = j;
      continue;
    }

    // Punctuation & shape brackets
    if ("[](){}|:;,<>".includes(ch)) {
      pushToken(out, "punct", ch);
      i++;
      continue;
    }

    pushToken(out, "plain", ch);
    i++;
  }
}

function tokenizeMermaid(src: string): CodeToken[] {
  const out: CodeToken[] = [];
  const lines = src.split("\n");
  let inFrontmatter = false;

  lines.forEach((line, lineIdx) => {
    if (lineIdx > 0) pushToken(out, "plain", "\n");
    const trimmed = line.trim();
    if (lineIdx === 0 && trimmed === "---") {
      inFrontmatter = true;
      pushToken(out, "attr", line);
      return;
    }
    if (inFrontmatter) {
      if (trimmed === "---") {
        inFrontmatter = false;
        pushToken(out, "attr", line);
        return;
      }
      const kv = line.match(/^(\s*[A-Za-z0-9_-]+)(:)(.*)$/);
      if (kv) {
        pushToken(out, "prop", kv[1]);
        pushToken(out, "punct", kv[2]);
        pushToken(out, "string", kv[3]);
      } else {
        pushToken(out, "plain", line);
      }
      return;
    }
    tokenizeMermaidLine(line, out);
  });

  return out;
}

export function highlightCode(code: string, rawLang: string | undefined): CodeToken[] {
  if (!code) return [];
  const lang = normalizeCodeLanguage(rawLang);

  switch (lang) {
    case "typescript":
    case "javascript":
    case "rust":
    case "go":
      return tokenizeCLike(code, lang);
    case "python":
      return tokenizePython(code);
    case "sql":
      return tokenizeSQL(code);
    case "json":
      return tokenizeJSON(code);
    case "bash":
      return tokenizeShell(code, false);
    case "powershell":
      return tokenizeShell(code, true);
    case "html":
      return tokenizeHTML(code);
    case "css":
      return tokenizeCSS(code);
    case "yaml":
      return tokenizeYAML(code);
    case "toml":
      return tokenizeTOML(code);
    case "markdown":
      return tokenizeMarkdown(code);
    case "diff":
      return tokenizeDiff(code);
    case "mermaid":
      return tokenizeMermaid(code);
    default:
      return [{ kind: "plain", text: code }];
  }
}
