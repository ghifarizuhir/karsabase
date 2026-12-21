import type { CodeToken } from "../types";
import { pushToken } from "../scanners";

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

export function tokenizeMermaid(src: string): CodeToken[] {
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
