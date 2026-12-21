import { normalizeCodeLanguage } from "./languages";
import type { CodeToken } from "./types";
import { tokenizeCLike } from "./tokenizers/clike";
import { tokenizePython } from "./tokenizers/python";
import { tokenizeSQL } from "./tokenizers/sql";
import { tokenizeJSON } from "./tokenizers/json";
import { tokenizeShell } from "./tokenizers/shell";
import { tokenizeHTML } from "./tokenizers/html";
import { tokenizeCSS } from "./tokenizers/css";
import { tokenizeYAML } from "./tokenizers/yaml";
import { tokenizeTOML } from "./tokenizers/toml";
import { tokenizeMarkdown } from "./tokenizers/markdown";
import { tokenizeDiff } from "./tokenizers/diff";
import { tokenizeMermaid } from "./tokenizers/mermaid";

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
