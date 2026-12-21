import type { CodeToken } from "../types";
import { pushToken } from "../scanners";

export function tokenizeDiff(src: string): CodeToken[] {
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
