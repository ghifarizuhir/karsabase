import { describe, expect, it } from "vitest";
import { highlightCode } from "./highlight";
import {
  CODE_LANGUAGES,
  getCodeLanguageMeta,
  normalizeCodeLanguage,
  parseCodeProps,
} from "./languages";
import type { CodeLanguage, CodeToken } from "./types";

const SAMPLES: Record<CodeLanguage, string> = {
  plaintext: "just some plain text 123 !@#",
  typescript:
    '// comment\nimport { x } from "y";\nconst n = 0x1f + 3.14e2;\nexport function fn(a: number): string { return `v=${a}`; }',
  javascript: "/* block */\nlet a = 'single';\nconst f = (x) => x * 2;",
  rust: 'fn main() -> Result<(), String> {\n    let s = "hi";\n    // c\n    Ok(())\n}',
  python: 'def foo(x: int) -> str:\n    """doc"""\n    return f"val={x + 1}"  # comment\n',
  sql: "SELECT id, name FROM users WHERE age >= 18 AND name LIKE 'a%' -- c\n/* block */",
  json: '{"a": 1, "b": [true, null, "x"], // c\n "c": -2.5e3}',
  bash: '#!/bin/bash\necho "hi $USER"\nif [ -f foo ]; then\n  ls -la | grep x\nfi',
  powershell: '$env:PATH = "C:\\\\x"; Write-Host \'ok\'',
  html: '<div class="x" data-id=\'1\'><!-- c --><script>const y = 1;</script><style>.a{color:#fff}</style></div>',
  css: '.foo, #bar:hover { color: #ff00aa; margin: 10px 2.5em; background: url("a.png"); }',
  yaml: 'key: value\nlist:\n  - 1\n  - "two"\n  - {a: 1}\nnested:\n  flag: true # c',
  toml: 'title = "x"\n[section]\ncount = 3\non = true # comment',
  go: 'package main\nfunc main() {\n\tx := 1\n\tfmt.Println("hi", x)\n}',
  markdown: '# Heading\n- item **bold** `code`\n> quote\n[link](http://x)\n```ts\nconst a = 1;\n```',
  diff: "@@ -1,2 +1,2 @@\n-old line\n+new line\n context\n--- a/file\n+++ b/file",
  mermaid: '%%{init: {"theme": "dark"}}%%\nflowchart LR\n  A[Start] --> B{Check}\n  B -->|yes| C(End)\n  style A fill:#f9f',
};

function kinds(tokens: CodeToken[]): string[] {
  return tokens.map((t) => t.kind);
}

function hasToken(tokens: CodeToken[], kind: string, text: string): boolean {
  return tokens.some((t) => t.kind === kind && t.text.includes(text));
}

describe("codeHighlight/languages", () => {
  it("normalizes language aliases and falls back to plaintext", () => {
    expect(normalizeCodeLanguage("ts")).toBe("typescript");
    expect(normalizeCodeLanguage(" TSX ")).toBe("typescript");
    expect(normalizeCodeLanguage("rs")).toBe("rust");
    expect(normalizeCodeLanguage("pwsh")).toBe("powershell");
    expect(normalizeCodeLanguage("svelte")).toBe("html");
    expect(normalizeCodeLanguage("md")).toBe("markdown");
    expect(normalizeCodeLanguage("unknown-lang")).toBe("plaintext");
    expect(normalizeCodeLanguage(undefined)).toBe("plaintext");
  });

  it("keeps metadata and aliases consistent", () => {
    const ids = CODE_LANGUAGES.map((l) => l.id);
    expect(new Set(ids).size).toBe(ids.length);
    for (const meta of CODE_LANGUAGES) {
      expect(getCodeLanguageMeta(meta.id)).toBe(meta);
      for (const alias of meta.aliases) {
        expect(normalizeCodeLanguage(alias)).toBe(meta.id);
      }
    }
    expect(getCodeLanguageMeta("nope")).toBe(CODE_LANGUAGES[0]);
  });

  it("parses code block props", () => {
    expect(parseCodeProps({ language: "ts", title: "demo", variant: "terminal" })).toEqual({
      language: "ts",
      title: "demo",
      isTerminal: true,
    });
    expect(parseCodeProps({})).toEqual({ language: "", title: "", isTerminal: false });
  });
});

describe("codeHighlight/highlightCode", () => {
  it("returns no tokens for empty input and plain token for unknown languages", () => {
    expect(highlightCode("", "ts")).toEqual([]);
    expect(highlightCode("hello", "unknown")).toEqual([{ kind: "plain", text: "hello" }]);
  });

  it("preserves the source text exactly and merges adjacent tokens for every language", () => {
    for (const meta of CODE_LANGUAGES) {
      const code = SAMPLES[meta.id];
      const tokens = highlightCode(code, meta.id);
      expect(tokens.length, meta.id).toBeGreaterThan(0);
      expect(tokens.map((t) => t.text).join(""), meta.id).toBe(code);
      for (let i = 1; i < tokens.length; i++) {
        expect(tokens[i].kind, `${meta.id} adjacent kind at ${i}`).not.toBe(tokens[i - 1].kind);
      }
      for (const token of tokens) {
        expect(token.text.length, meta.id).toBeGreaterThan(0);
      }
    }
  });

  it("tokenizes representative constructs per language family", () => {
    const ts = highlightCode(SAMPLES.typescript, "ts");
    expect(hasToken(ts, "comment", "// comment")).toBe(true);
    expect(hasToken(ts, "keyword", "const")).toBe(true);
    expect(hasToken(ts, "string", '"y"')).toBe(true);
    expect(hasToken(ts, "number", "0x1f")).toBe(true);
    expect(kinds(ts)).toContain("fn");

    const rust = highlightCode(SAMPLES.rust, "rs");
    expect(hasToken(rust, "keyword", "fn")).toBe(true);
    expect(hasToken(rust, "comment", "// c")).toBe(true);

    const py = highlightCode(SAMPLES.python, "py");
    expect(hasToken(py, "keyword", "def")).toBe(true);
    expect(hasToken(py, "comment", "# comment")).toBe(true);
    expect(hasToken(py, "string", "doc")).toBe(true);

    const sql = highlightCode(SAMPLES.sql, "sql");
    expect(hasToken(sql, "keyword", "SELECT")).toBe(true);
    expect(hasToken(sql, "comment", "-- c")).toBe(true);

    const json = highlightCode(SAMPLES.json, "json");
    expect(hasToken(json, "comment", "// c")).toBe(true);
    expect(hasToken(json, "builtin", "true")).toBe(true);

    const sh = highlightCode(SAMPLES.bash, "bash");
    expect(hasToken(sh, "comment", "#!/bin/bash")).toBe(true);
    const ps = highlightCode(SAMPLES.powershell, "powershell");
    expect(hasToken(ps, "var", "$env")).toBe(true);

    const html = highlightCode(SAMPLES.html, "html");
    expect(hasToken(html, "comment", "<!-- c -->")).toBe(true);
    expect(hasToken(html, "tag", "div")).toBe(true);
    expect(hasToken(html, "attr", "class")).toBe(true);
    expect(hasToken(html, "plain", "const y = 1;")).toBe(true); // embedded script body

    const css = highlightCode(SAMPLES.css, "css");
    expect(hasToken(css, "number", "#ff00aa")).toBe(true);

    const yaml = highlightCode(SAMPLES.yaml, "yaml");
    expect(hasToken(yaml, "prop", "key")).toBe(true);
    expect(hasToken(yaml, "comment", "# c")).toBe(true);

    const toml = highlightCode(SAMPLES.toml, "toml");
    expect(hasToken(toml, "prop", "title")).toBe(true);

    const diff = highlightCode(SAMPLES.diff, "diff");
    expect(kinds(diff)).toContain("diff-add");
    expect(kinds(diff)).toContain("diff-del");
    expect(kinds(diff)).toContain("diff-hunk");

    const mermaid = highlightCode(SAMPLES.mermaid, "mermaid");
    expect(kinds(mermaid)).toContain("keyword");
    expect(hasToken(mermaid, "keyword", "flowchart")).toBe(true);

    const md = highlightCode(SAMPLES.markdown, "markdown");
    expect(md.length).toBeGreaterThan(3);
  });
});
