import type { CodeToken } from "../types";
import { pushToken } from "../scanners";

export function tokenizeMarkdown(src: string): CodeToken[] {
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
