import type { CodeToken, CodeTokenKind } from "../types";
import { pushToken, isDigit, readQuotedString, readNumber } from "../scanners";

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


export function tokenizeShell(src: string, isPowerShell: boolean): CodeToken[] {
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
