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
