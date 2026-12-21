import type { CodeToken } from "../types";
import { pushToken } from "../scanners";
import { tokenizeJSON } from "./json";

export function tokenizeYAML(src: string): CodeToken[] {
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

export function tokenizeYamlValue(out: CodeToken[], raw: string) {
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
