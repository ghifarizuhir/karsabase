import type { CodeLanguage, CodeLanguageMeta, CodeProps } from "./types";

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
