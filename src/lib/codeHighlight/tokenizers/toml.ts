import type { CodeToken } from "../types";
import { pushToken } from "../scanners";
import { tokenizeYamlValue } from "./yaml";

export function tokenizeTOML(src: string): CodeToken[] {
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
