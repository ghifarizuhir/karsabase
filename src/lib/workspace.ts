import { invoke } from "@tauri-apps/api/core";

export type PropertyDataType =
  | "text"
  | "number"
  | "checkbox"
  | "select"
  | "multi_select"
  | "date"
  | "url"
  | "relation";

export const PROPERTY_DATA_TYPES: { value: PropertyDataType; label: string }[] = [
  { value: "text", label: "Text" },
  { value: "number", label: "Number" },
  { value: "checkbox", label: "Checkbox" },
  { value: "select", label: "Select" },
  { value: "multi_select", label: "Multi-Select Tags" },
  { value: "date", label: "Date" },
  { value: "url", label: "URL" },
  { value: "relation", label: "Relation" },
];

export interface Space {
  id: string;
  name: string;
  icon: string;
  source_kind: "db" | "folder" | string;
  root_path: string | null;
  created_at: number;
  updated_at: number;
}

export interface ObjectType {
  id: string;
  space_id: string;
  key: string;
  name: string;
  icon: string;
  default_properties_json: string;
  layout: string;
}

export interface PropertyDef {
  id: string;
  space_id: string;
  key: string;
  name: string;
  data_type: PropertyDataType | string;
  options_json: string;
}

export interface ObjectSummary {
  id: string;
  space_id: string;
  type_id: string;
  title: string;
  icon: string;
  folder_path: string;
  file_rel_path: string | null;
  is_archived: boolean;
  created_at: number;
  updated_at: number;
}

export interface PropertyValue {
  object_id: string;
  property_id: string;
  value_json: string;
}

export type BlockType =
  | "paragraph"
  | "heading_1"
  | "heading_2"
  | "heading_3"
  | "todo"
  | "bullet_list"
  | "numbered_list"
  | "quote"
  | "code"
  | "divider"
  | "table";

export interface BlockTypeMeta {
  id: BlockType;
  label: string;
  shortcut: string;
  description: string;
}

export const BLOCK_TYPE_META: BlockTypeMeta[] = [
  {
    id: "paragraph",
    label: "Text",
    shortcut: "P",
    description: "Plain paragraph text",
  },
  {
    id: "heading_1",
    label: "Heading 1",
    shortcut: "H1",
    description: "Large section heading",
  },
  {
    id: "heading_2",
    label: "Heading 2",
    shortcut: "H2",
    description: "Medium section heading",
  },
  {
    id: "heading_3",
    label: "Heading 3",
    shortcut: "H3",
    description: "Small subsection heading",
  },
  {
    id: "todo",
    label: "To-do",
    shortcut: "[]",
    description: "Track tasks with a checkbox",
  },
  {
    id: "bullet_list",
    label: "Bullet list",
    shortcut: "•",
    description: "Simple bulleted item",
  },
  {
    id: "numbered_list",
    label: "Numbered list",
    shortcut: "1.",
    description: "Ordered numbered item",
  },
  {
    id: "quote",
    label: "Quote",
    shortcut: "“",
    description: "Capture a callout or quote",
  },
  {
    id: "code",
    label: "Code",
    shortcut: "</>",
    description: "Monospace code snippet",
  },
  {
    id: "divider",
    label: "Divider",
    shortcut: "—",
    description: "Visual horizontal separator",
  },
  {
    id: "table",
    label: "Table",
    shortcut: "⊞",
    description: "Structured rows and columns",
  },
];

export interface TextSpan {
  text: string;
}

export interface MentionSpan {
  type: "mention";
  object_id: string;
  label: string;
}

export type ContentSpan = TextSpan | MentionSpan;

export interface Block {
  id: string;
  object_id: string;
  parent_block_id: string | null;
  position: number;
  block_type: BlockType | string;
  content_json: string;
  props_json: string;
}

export interface BlockInput {
  id?: string | null;
  parent_block_id?: string | null;
  block_type: BlockType;
  content_json: string;
  props_json: string;
}

export interface SaveBlocksInput {
  object_id: string;
  blocks: BlockInput[];
  expected_hash?: string | null;
  force_overwrite?: boolean;
}

export interface OpenLinkedFolderInput {
  root_path: string;
  name?: string;
  icon?: string;
}

export interface LinkedSyncResult {
  space: Space;
  added: number;
  updated: number;
  removed: number;
  skipped_count: number;
  truncated: boolean;
  first_object_id: string | null;
}

export interface ObjectDiskStatus {
  status: "db" | "unchanged" | "modified" | "missing" | string;
  file_rel_path: string | null;
  disk_mtime_ms: number | null;
  db_mtime_ms: number | null;
}

export type ViewType = "table" | "kanban" | "list" | "gallery";

export interface SearchResult {
  object_id: string;
  title: string;
  type_id: string;
  icon: string;
  snippet: string;
  updated_at: number;
}

export interface ObjectWithProperties {
  object: ObjectSummary;
  cover: string;
  property_values: PropertyValue[];
}

export interface ViewDef {
  id: string;
  space_id: string;
  source_type_id: string | null;
  name: string;
  view_type: ViewType | string;
  filters_json: string;
  sorts_json: string;
  group_by_property_id: string | null;
  visible_properties_json: string;
}

export interface CreateViewInput {
  space_id: string;
  source_type_id?: string | null;
  name: string;
  view_type: ViewType;
  filters_json?: string;
  sorts_json?: string;
  group_by_property_id?: string | null;
  visible_properties_json?: string;
}

export interface UpdateViewInput {
  id: string;
  name?: string;
  view_type?: ViewType;
  filters_json?: string;
  sorts_json?: string;
  group_by_property_id?: string | null;
  visible_properties_json?: string;
}

export function typeColorForKey(key: string | undefined): string {
  switch ((key ?? "").toLowerCase()) {
    case "page":
      return "#60a5fa"; // blue
    case "task":
      return "#4ade80"; // green
    case "note":
      return "#fbbf24"; // amber
    case "bookmark":
      return "#f87171"; // coral red
    case "board":
      return "#2dd4bf"; // teal
    default:
      return "#a78bfa"; // violet
  }
}

export const OBJECT_ICON_PRESETS: string[] = [
  "📝", "📄", "✅", "💡", "🚀", "🌍", "📌", "⚡", "🎯",
  "📚", "🔥", "🧪", "🎨", "🔖", "📅", "🧠", "🛠️", "✨",
];

export const COVER_PRESETS: { id: string; label: string; value: string }[] = [
  {
    id: "obsidian-violet",
    label: "Violet",
    value: "linear-gradient(135deg, #2e1065 0%, #1e1b4b 55%, #0f172a 100%)",
  },
  {
    id: "deep-ocean",
    label: "Ocean",
    value: "linear-gradient(135deg, #0c4a6e 0%, #1e3a5f 55%, #0f172a 100%)",
  },
  {
    id: "emerald-dusk",
    label: "Emerald",
    value: "linear-gradient(135deg, #064e3b 0%, #134e4a 55%, #0f172a 100%)",
  },
  {
    id: "warm-amber",
    label: "Amber",
    value: "linear-gradient(135deg, #78350f 0%, #451a03 55%, #1c1917 100%)",
  },
  {
    id: "rose-night",
    label: "Rose",
    value: "linear-gradient(135deg, #881337 0%, #4c0519 55%, #18181b 100%)",
  },
];

export function isEmojiIcon(icon: string | undefined): boolean {
  if (!icon) return false;
  const trimmed = icon.trim();
  if (!trimmed) return false;
  // Seeded ASCII icon slugs (e.g. "sparkles", "file-text") should not render as raw text.
  return !/^[a-z0-9_-]+$/i.test(trimmed);
}

/** Resolves an object's visual emoji (maps the seeded "sparkles" slug to 🌍, respects removal). */
export function displayObjectEmoji(icon: string | undefined): string | null {
  if (!icon) return null;
  const trimmed = icon.trim();
  if (!trimmed) return null;
  if (trimmed === "sparkles") return "🌍";
  if (isEmojiIcon(trimmed)) return trimmed;
  return null;
}

export interface SpaceTemplateInfo {
  key: string;
  name: string;
  tagline: string;
  icon: string;
  recommended_for: string;
  default_space_name: string;
  landing_type_key: string | null;
  object_type_names: string[];
  view_names: string[];
  folders: string[];
  sample_doc_titles: string[];
  sample_board_title: string | null;
}

export interface CreateSpaceInput {
  name: string;
  icon?: string;
  template_key?: string;
  include_samples?: boolean;
}

export interface UpdateSpaceInput {
  id: string;
  name?: string;
  icon?: string;
}

export interface ImportMarkdownInput {
  space_id: string;
  type_id: string;
  title: string;
  markdown: string;
}

export interface BacklinkItem {
  source_object_id: string;
  source_title: string;
  source_type_id: string;
  source_block_id: string;
  snippet: string;
}

export interface ObjectDetail {
  object: ObjectSummary;
  cover: string;
  property_values: PropertyValue[];
  blocks: Block[];
  file_mtime_ms: number | null;
  file_hash: string | null;
  has_frontmatter: boolean;
}

export interface WorkspaceSnapshot {
  spaces: Space[];
  active_space_id: string;
  object_types: ObjectType[];
  property_defs: PropertyDef[];
  objects: ObjectSummary[];
  folders: string[];
}

export interface CreateObjectInput {
  space_id: string;
  type_id: string;
  title?: string;
  icon?: string;
  folder_path?: string;
}

export interface UpdateObjectInput {
  id: string;
  title?: string;
  icon?: string;
  cover?: string;
  type_id?: string;
  folder_path?: string;
}

export interface FolderPathInput {
  space_id: string;
  path: string;
}

export interface RenameFolderInput {
  space_id: string;
  old_path: string;
  new_path: string;
}

export interface FolderTreeNode {
  kind: "folder";
  name: string;
  path: string;
  children: FolderTreeNode[];
  objects: ObjectSummary[];
  objectCount: number;
}

export function normalizeFolderPath(raw: string): string {
  return raw
    .replace(/\\/g, "/")
    .split("/")
    .map((s) => s.trim())
    .filter((s) => s.length > 0 && s !== "." && s !== "..")
    .join("/");
}

export function collectAncestorFolderPaths(raw: string): string[] {
  const norm = normalizeFolderPath(raw);
  if (!norm) return [];
  const parts = norm.split("/");
  const out: string[] = [];
  for (let i = 0; i < parts.length; i++) {
    out.push(parts.slice(0, i + 1).join("/"));
  }
  return out;
}

export function parentFolderPath(raw: string): string {
  const norm = normalizeFolderPath(raw);
  const idx = norm.lastIndexOf("/");
  return idx === -1 ? "" : norm.slice(0, idx);
}

/** Builds a sorted recursive folder + object tree for the sidebar. */
export function buildFolderTree(
  objects: ObjectSummary[],
  folders: string[]
): { rootFolders: FolderTreeNode[]; rootObjects: ObjectSummary[] } {
  const nodeMap = new Map<string, FolderTreeNode>();
  const rootFolders: FolderTreeNode[] = [];
  const rootObjects: ObjectSummary[] = [];

  const ensureFolder = (rawPath: string): FolderTreeNode | null => {
    const norm = normalizeFolderPath(rawPath);
    if (!norm) return null;
    const key = norm.toLowerCase();
    const existing = nodeMap.get(key);
    if (existing) return existing;

    const parts = norm.split("/");
    const name = parts[parts.length - 1];
    const node: FolderTreeNode = {
      kind: "folder",
      name,
      path: norm,
      children: [],
      objects: [],
      objectCount: 0,
    };
    nodeMap.set(key, node);

    if (parts.length === 1) {
      rootFolders.push(node);
    } else {
      const parent = ensureFolder(parts.slice(0, -1).join("/"));
      parent?.children.push(node);
    }
    return node;
  };

  for (const f of folders) {
    ensureFolder(f);
  }

  for (const obj of objects) {
    const norm = normalizeFolderPath(obj.folder_path || "");
    if (!norm) {
      rootObjects.push(obj);
    } else {
      const target = ensureFolder(norm);
      target?.objects.push(obj);
    }
  }

  const sortNode = (node: FolderTreeNode): number => {
    node.children.sort((a, b) => a.name.toLowerCase().localeCompare(b.name.toLowerCase()));
    node.objects.sort((a, b) => (a.title || "Untitled").toLowerCase().localeCompare((b.title || "Untitled").toLowerCase()));
    let total = node.objects.length;
    for (const child of node.children) {
      total += sortNode(child);
    }
    node.objectCount = total;
    return total;
  };

  rootFolders.sort((a, b) => a.name.toLowerCase().localeCompare(b.name.toLowerCase()));
  for (const root of rootFolders) {
    sortNode(root);
  }

  return { rootFolders, rootObjects };
}

export interface SetPropertyValueInput {
  object_id: string;
  property_id: string;
  value_json: string;
}

export interface CreateObjectTypeInput {
  space_id: string;
  key?: string;
  name: string;
  icon?: string;
  layout?: string;
  default_properties_json?: string;
}

export interface CreatePropertyDefInput {
  space_id: string;
  key?: string;
  name: string;
  data_type: PropertyDataType;
  options_json?: string;
  attach_to_type_id?: string;
}

export type ViewFilterOp =
  | "equals"
  | "not_equals"
  | "contains"
  | "is_empty"
  | "is_not_empty"
  | "gt"
  | "lt";

export interface ViewFilterRule {
  propertyId: string;
  op: ViewFilterOp;
  value?: string | number | boolean | null;
}

export interface ViewSortRule {
  propertyId: string;
  direction: "asc" | "desc";
}

export const SORT_UPDATED_AT_KEY = "__updated_at__";
export const SORT_TITLE_KEY = "__title__";

export function parseViewSorts(raw: string | undefined): ViewSortRule[] {
  if (!raw) return [];
  try {
    const parsed = JSON.parse(raw);
    if (!Array.isArray(parsed)) return [];
    const rules: ViewSortRule[] = [];
    for (const item of parsed) {
      if (
        item &&
        typeof item === "object" &&
        typeof item.propertyId === "string" &&
        item.propertyId.trim().length > 0
      ) {
        const direction = item.direction === "asc" ? "asc" : "desc";
        rules.push({ propertyId: item.propertyId.trim(), direction });
      }
    }
    return rules;
  } catch {
    return [];
  }
}

export function parseViewFilters(raw: string | undefined): ViewFilterRule[] {
  if (!raw) return [];
  const validOps = new Set<string>([
    "equals",
    "not_equals",
    "contains",
    "is_empty",
    "is_not_empty",
    "gt",
    "lt",
  ]);
  try {
    const parsed = JSON.parse(raw);
    if (!Array.isArray(parsed)) return [];
    const rules: ViewFilterRule[] = [];
    for (const item of parsed) {
      if (
        item &&
        typeof item === "object" &&
        typeof item.propertyId === "string" &&
        item.propertyId.trim().length > 0 &&
        typeof item.op === "string" &&
        validOps.has(item.op)
      ) {
        rules.push({
          propertyId: item.propertyId.trim(),
          op: item.op as ViewFilterOp,
          value: item.value ?? null,
        });
      }
    }
    return rules;
  } catch {
    return [];
  }
}

function getParsedItemPropValue(
  item: ObjectWithProperties,
  propertyId: string
): unknown {
  const pv = item.property_values.find((p) => p.property_id === propertyId);
  if (!pv) return null;
  try {
    return JSON.parse(pv.value_json);
  } catch {
    return pv.value_json;
  }
}

function isEmptyPropValue(val: unknown): boolean {
  if (val === null || val === undefined) return true;
  if (typeof val === "string") return val.trim() === "";
  if (Array.isArray(val)) return val.length === 0;
  return false;
}

export function matchesViewFilter(
  item: ObjectWithProperties,
  rule: ViewFilterRule
): boolean {
  const val = getParsedItemPropValue(item, rule.propertyId);
  if (rule.op === "is_empty") return isEmptyPropValue(val);
  if (rule.op === "is_not_empty") return !isEmptyPropValue(val);

  const target = rule.value;
  if (target === null || target === undefined || String(target).trim() === "") {
    return true;
  }

  if (rule.op === "equals") {
    if (Array.isArray(val)) {
      return val.some((x) => String(x).toLowerCase() === String(target).toLowerCase());
    }
    if (typeof val === "boolean") {
      return val === (String(target).toLowerCase() === "true");
    }
    if (typeof val === "number") {
      const n = Number(target);
      return !Number.isNaN(n) && val === n;
    }
    return !isEmptyPropValue(val) && String(val).toLowerCase() === String(target).toLowerCase();
  }

  if (rule.op === "not_equals") {
    if (Array.isArray(val)) {
      return !val.some((x) => String(x).toLowerCase() === String(target).toLowerCase());
    }
    if (typeof val === "boolean") {
      return val !== (String(target).toLowerCase() === "true");
    }
    if (typeof val === "number") {
      const n = Number(target);
      return Number.isNaN(n) || val !== n;
    }
    return isEmptyPropValue(val) || String(val).toLowerCase() !== String(target).toLowerCase();
  }

  if (rule.op === "contains") {
    const needle = String(target).toLowerCase();
    if (Array.isArray(val)) {
      return val.some((x) => String(x).toLowerCase().includes(needle));
    }
    return !isEmptyPropValue(val) && String(val).toLowerCase().includes(needle);
  }

  if (rule.op === "gt" || rule.op === "lt") {
    if (isEmptyPropValue(val)) return false;
    const numVal = typeof val === "number" ? val : Number(val);
    const numTarget = Number(target);
    if (!Number.isNaN(numVal) && !Number.isNaN(numTarget)) {
      return rule.op === "gt" ? numVal > numTarget : numVal < numTarget;
    }
    const cmp = String(val).localeCompare(String(target));
    return rule.op === "gt" ? cmp > 0 : cmp < 0;
  }

  return true;
}

export function compareBySortRule(
  a: ObjectWithProperties,
  b: ObjectWithProperties,
  rule: ViewSortRule
): number {
  const dir = rule.direction === "asc" ? 1 : -1;
  if (rule.propertyId === SORT_UPDATED_AT_KEY) {
    return (a.object.updated_at - b.object.updated_at) * dir;
  }
  if (rule.propertyId === SORT_TITLE_KEY) {
    return (
      (a.object.title || "Untitled").localeCompare(b.object.title || "Untitled") *
      dir
    );
  }

  const av = getParsedItemPropValue(a, rule.propertyId);
  const bv = getParsedItemPropValue(b, rule.propertyId);
  const aEmpty = isEmptyPropValue(av);
  const bEmpty = isEmptyPropValue(bv);
  if (aEmpty && bEmpty) return 0;
  // Always keep empty values at the bottom regardless of sort direction.
  if (aEmpty) return 1;
  if (bEmpty) return -1;

  if (typeof av === "number" && typeof bv === "number") {
    return (av - bv) * dir;
  }
  if (typeof av === "boolean" && typeof bv === "boolean") {
    return ((av ? 1 : 0) - (bv ? 1 : 0)) * dir;
  }
  const as = Array.isArray(av) ? av.join(", ") : String(av);
  const bs = Array.isArray(bv) ? bv.join(", ") : String(bv);
  return as.localeCompare(bs) * dir;
}

export function parseJsonStringArray(raw: string | undefined): string[] {
  if (!raw) return [];
  try {
    const parsed = JSON.parse(raw);
    if (Array.isArray(parsed)) {
      return parsed.filter((item): item is string => typeof item === "string");
    }
  } catch {
    // ignore malformed JSON
  }
  return [];
}

export function parseBlockSpans(contentJson: string): ContentSpan[] {
  try {
    const parsed = JSON.parse(contentJson);
    if (Array.isArray(parsed)) {
      const spans: ContentSpan[] = [];
      for (const item of parsed) {
        if (
          item &&
          typeof item === "object" &&
          item.type === "mention" &&
          typeof item.object_id === "string"
        ) {
          spans.push({
            type: "mention",
            object_id: item.object_id,
            label: typeof item.label === "string" ? item.label : "Untitled",
          });
        } else if (item && typeof item === "object" && typeof item.text === "string") {
          spans.push({ text: item.text });
        }
      }
      return spans;
    }
  } catch {
    // ignore malformed JSON
  }
  return [];
}

export interface TableData {
  headers: string[];
  rows: string[][];
}

export function parseTableProps(props: Record<string, unknown>): TableData {
  const rawHeaders = Array.isArray(props.headers)
    ? props.headers.map((h) => (typeof h === "string" ? h : String(h ?? "")))
    : [];
  const headers =
    rawHeaders.length > 0 ? rawHeaders : ["Column 1", "Column 2", "Column 3"];
  const colCount = headers.length;

  const rawRows = Array.isArray(props.rows) ? props.rows : [];
  const rows: string[][] = rawRows.map((row) => {
    const arr = Array.isArray(row)
      ? row.map((c) => (typeof c === "string" ? c : String(c ?? "")))
      : [];
    const normalized = arr.slice(0, colCount);
    while (normalized.length < colCount) {
      normalized.push("");
    }
    return normalized;
  });

  if (rows.length === 0) {
    rows.push(Array.from({ length: colCount }, () => ""));
  }

  return { headers, rows };
}

export interface InlineToken {
  kind: "text" | "bold" | "italic" | "code" | "strike";
  text: string;
}

export function parseInlineMarkdown(text: string): InlineToken[] {
  const tokens: InlineToken[] = [];
  let i = 0;
  let plain = "";

  const flushPlain = () => {
    if (plain.length > 0) {
      tokens.push({ kind: "text", text: plain });
      plain = "";
    }
  };

  while (i < text.length) {
    const ch = text[i];

    // Multi-backtick inline code spans (CommonMark-style)
    if (ch === "`") {
      let tickLen = 0;
      while (i + tickLen < text.length && text[i + tickLen] === "`") {
        tickLen++;
      }
      const fence = "`".repeat(tickLen);
      let searchFrom = i + tickLen;
      let closeIdx = -1;
      while (searchFrom <= text.length - tickLen) {
        const idx = text.indexOf(fence, searchFrom);
        if (idx === -1) break;
        const afterEnd = idx + tickLen;
        if (afterEnd < text.length && text[afterEnd] === "`") {
          let runEnd = afterEnd;
          while (runEnd < text.length && text[runEnd] === "`") {
            runEnd++;
          }
          searchFrom = runEnd;
          continue;
        }
        closeIdx = idx;
        break;
      }
      if (closeIdx !== -1) {
        let codeText = text.slice(i + tickLen, closeIdx);
        if (
          codeText.length >= 2 &&
          codeText.startsWith(" ") &&
          codeText.endsWith(" ") &&
          codeText.trim().length > 0
        ) {
          codeText = codeText.slice(1, -1);
        }
        flushPlain();
        tokens.push({ kind: "code", text: codeText });
        i = closeIdx + tickLen;
        continue;
      }
      plain += fence;
      i += tickLen;
      continue;
    }

    // **bold**
    if (ch === "*" && text[i + 1] === "*") {
      const closeIdx = text.indexOf("**", i + 2);
      if (closeIdx > i + 2) {
        flushPlain();
        tokens.push({ kind: "bold", text: text.slice(i + 2, closeIdx) });
        i = closeIdx + 2;
        continue;
      }
    }

    // ~~strike~~
    if (ch === "~" && text[i + 1] === "~") {
      const closeIdx = text.indexOf("~~", i + 2);
      if (closeIdx > i + 2) {
        flushPlain();
        tokens.push({ kind: "strike", text: text.slice(i + 2, closeIdx) });
        i = closeIdx + 2;
        continue;
      }
    }

    // *italic* (avoid lone '*' or whitespace right after opening '*')
    if (ch === "*" && text[i + 1] !== "*" && text[i + 1] !== undefined && !/\s/.test(text[i + 1])) {
      let closeIdx = -1;
      for (let j = i + 2; j < text.length; j++) {
        if (text[j] === "*" && text[j + 1] !== "*" && text[j - 1] !== "*" && !/\s/.test(text[j - 1])) {
          closeIdx = j;
          break;
        }
      }
      if (closeIdx > i + 1) {
        flushPlain();
        tokens.push({ kind: "italic", text: text.slice(i + 1, closeIdx) });
        i = closeIdx + 1;
        continue;
      }
    }

    plain += ch;
    i++;
  }

  flushPlain();
  return tokens;
}

export function hasInlineMarkdown(text: string): boolean {
  if (!text.includes("`") && !text.includes("*") && !text.includes("~")) {
    return false;
  }
  return parseInlineMarkdown(text).some((t) => t.kind !== "text");
}

export function parseBlockProps(propsJson: string): Record<string, unknown> {
  try {
    const parsed = JSON.parse(propsJson);
    if (parsed && typeof parsed === "object" && !Array.isArray(parsed)) {
      return parsed as Record<string, unknown>;
    }
  } catch {
    // ignore malformed JSON
  }
  return {};
}

export function parseBlockPlainText(contentJson: string): string {
  const spans = parseBlockSpans(contentJson);
  let out = "";
  for (const span of spans) {
    if ("type" in span && span.type === "mention") {
      if (out && !/\s$/.test(out)) out += " ";
      out += `@${span.label}`;
    } else if ("text" in span) {
      out += span.text;
    }
  }
  return out;
}

export function parsePropertyValue(raw: string | undefined): unknown {
  if (raw === undefined) return null;
  try {
    return JSON.parse(raw);
  } catch {
    return null;
  }
}

function isTauriRuntime(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

// --- In-memory fallback store for browser-only Vite preview ---

const previewState: {
  snapshot: WorkspaceSnapshot;
  details: Map<string, ObjectDetail>;
  views: ViewDef[];
  foldersBySpace: Map<string, Set<string>>;
} = (() => {
  const now = Math.floor(Date.now() / 1000);
  const spaceId = "preview-space";
  const statusId = "prop-status";
  const priorityId = "prop-priority";
  const dueId = "prop-due";
  const tagsId = "prop-tags";
  const urlId = "prop-url";

  const snapshot: WorkspaceSnapshot = {
    spaces: [
      {
        id: spaceId,
        name: "Personal Space",
        icon: "sparkles",
        source_kind: "db",
        root_path: null,
        created_at: now,
        updated_at: now,
      },
    ],
    active_space_id: spaceId,
    object_types: [
      {
        id: "type-page",
        space_id: spaceId,
        key: "page",
        name: "Page",
        icon: "file-text",
        default_properties_json: "[]",
        layout: "document",
      },
      {
        id: "type-note",
        space_id: spaceId,
        key: "note",
        name: "Note",
        icon: "sticky-note",
        default_properties_json: JSON.stringify([tagsId]),
        layout: "note",
      },
      {
        id: "type-task",
        space_id: spaceId,
        key: "task",
        name: "Task",
        icon: "check-square",
        default_properties_json: JSON.stringify([statusId, priorityId, dueId]),
        layout: "task",
      },
      {
        id: "type-bookmark",
        space_id: spaceId,
        key: "bookmark",
        name: "Bookmark",
        icon: "bookmark",
        default_properties_json: JSON.stringify([urlId, tagsId]),
        layout: "card",
      },
      {
        id: "type-board",
        space_id: spaceId,
        key: "board",
        name: "Board",
        icon: "layout-dashboard",
        default_properties_json: "[]",
        layout: "board",
      },
    ],
    property_defs: [
      {
        id: statusId,
        space_id: spaceId,
        key: "status",
        name: "Status",
        data_type: "select",
        options_json: JSON.stringify(["Todo", "In Progress", "Done"]),
      },
      {
        id: priorityId,
        space_id: spaceId,
        key: "priority",
        name: "Priority",
        data_type: "select",
        options_json: JSON.stringify(["Low", "Medium", "High"]),
      },
      {
        id: dueId,
        space_id: spaceId,
        key: "due_date",
        name: "Due Date",
        data_type: "date",
        options_json: "[]",
      },
      {
        id: tagsId,
        space_id: spaceId,
        key: "tags",
        name: "Tags",
        data_type: "multi_select",
        options_json: JSON.stringify(["local-first", "design", "rust"]),
      },
      {
        id: urlId,
        space_id: spaceId,
        key: "url",
        name: "URL",
        data_type: "url",
        options_json: "[]",
      },
    ],
    objects: [
      {
        id: "obj-welcome",
        space_id: spaceId,
        type_id: "type-page",
        title: "Welcome to karsabase",
        icon: "sparkles",
        folder_path: "",
        file_rel_path: null,
        is_archived: false,
        created_at: now,
        updated_at: now,
      },
      {
        id: "obj-guide-editor",
        space_id: spaceId,
        type_id: "type-page",
        title: "Editor & Rich Blocks",
        icon: "page",
        folder_path: "Getting Started",
        file_rel_path: null,
        is_archived: false,
        created_at: now + 1,
        updated_at: now + 1,
      },
      {
        id: "obj-guide-objects",
        space_id: spaceId,
        type_id: "type-page",
        title: "Objects, Tasks & Views",
        icon: "layers",
        folder_path: "Getting Started",
        file_rel_path: null,
        is_archived: false,
        created_at: now + 2,
        updated_at: now + 2,
      },
      {
        id: "obj-guide-boards",
        space_id: spaceId,
        type_id: "type-page",
        title: "Canvas Boards & Linked Folders",
        icon: "board",
        folder_path: "Getting Started",
        file_rel_path: null,
        is_archived: false,
        created_at: now + 3,
        updated_at: now + 3,
      },
      {
        id: "obj-guide-ai",
        space_id: spaceId,
        type_id: "type-page",
        title: "Shortcuts & AI / MCP Integration",
        icon: "keyboard",
        folder_path: "Getting Started",
        file_rel_path: null,
        is_archived: false,
        created_at: now + 4,
        updated_at: now + 4,
      },
    ],
    folders: ["Getting Started"],
  };

  const makeBlocks = (
    objectId: string,
    defs: Array<{ type: string; text?: string; props?: Record<string, unknown> }>
  ) =>
    defs.map((d, idx) => ({
      id: `blk-${objectId}-${idx}`,
      object_id: objectId,
      parent_block_id: null,
      position: idx,
      block_type: d.type,
      content_json:
        d.type === "divider" || d.type === "table"
          ? "[]"
          : JSON.stringify([{ text: d.text ?? "" }]),
      props_json: JSON.stringify(d.props ?? {}),
    }));

  const details = new Map<string, ObjectDetail>();
  details.set("obj-welcome", {
    object: { ...snapshot.objects[0] },
    cover: "",
    property_values: [],
    file_mtime_ms: null,
    file_hash: null,
    has_frontmatter: false,
    blocks: makeBlocks("obj-welcome", [
      {
        type: "paragraph",
        text: "Local-first object workspace built with Tauri, Svelte 5, and SQLite. Everything stays on your computer — fast, private, and offline-ready.",
      },
      { type: "heading_2", text: "What's inside the Getting Started folder" },
      {
        type: "bullet_list",
        text: "Editor & Rich Blocks — headings, checklists, tables, syntax-highlighted code, and live Mermaid diagrams.",
      },
      {
        type: "bullet_list",
        text: "Objects, Tasks & Views — organize Pages, Notes, Tasks, Bookmarks, and Boards with Table, Kanban, List, and Gallery views.",
      },
      {
        type: "bullet_list",
        text: "Canvas Boards & Linked Folders — sketch freely on infinite boards or sync directly with local Markdown folders.",
      },
      {
        type: "bullet_list",
        text: "Shortcuts & AI / MCP Integration — move quickly with keyboard shortcuts and connect AI agents safely via MCP or Local API.",
      },
      { type: "divider" },
      { type: "heading_2", text: "Quick start checklist" },
      {
        type: "todo",
        text: "Open the Getting Started folder in the sidebar to explore each feature guide.",
        props: { checked: false },
      },
      {
        type: "todo",
        text: "Type / inside any editor line to open the slash command menu.",
        props: { checked: false },
      },
      {
        type: "todo",
        text: "Press Ctrl+K to jump between docs, commands, and actions.",
        props: { checked: false },
      },
      {
        type: "todo",
        text: "Archive or delete these starter docs whenever you are ready to build your own space.",
        props: { checked: false },
      },
    ]),
  });

  details.set("obj-guide-editor", {
    object: { ...snapshot.objects[1] },
    cover: "",
    property_values: [],
    file_mtime_ms: null,
    file_hash: null,
    has_frontmatter: false,
    blocks: makeBlocks("obj-guide-editor", [
      {
        type: "paragraph",
        text: "karsabase uses a block-based editor that feels like plain text and exports cleanly to Markdown. Type / on any empty line to insert a block, or @ to mention another object.",
      },
      { type: "heading_2", text: "Formatting & structure" },
      {
        type: "bullet_list",
        text: "Headings (H1–H3) automatically populate the heading outline.",
      },
      {
        type: "bullet_list",
        text: "Bullet lists, numbered lists, checklists, quotes, and dividers keep long notes scannable.",
      },
      {
        type: "quote",
        text: "Tip: You can import existing .md files from the sidebar or export any document back to Markdown anytime.",
      },
      { type: "heading_2", text: "Tables" },
      {
        type: "table",
        props: {
          headers: ["Block", "How to insert", "Best for"],
          rows: [
            ["Heading", "/h1, /h2, /h3", "Structuring sections"],
            ["Checklist", "/todo", "Action items & steps"],
            ["Code Block", "/code", "Snippets with highlighting"],
            ["Mermaid", "/mermaid", "Flowcharts & diagrams"],
            ["Table", "/table", "Structured comparisons"],
          ],
        },
      },
      { type: "heading_2", text: "Code & Mermaid diagrams" },
      {
        type: "code",
        text: 'const workspace = {\n  name: "karsabase",\n  storage: "SQLite (local-first)",\n  diagrams: "Mermaid live preview",\n};',
        props: { language: "typescript", title: "example.ts" },
      },
      {
        type: "code",
        text: "flowchart LR\n  A[Idea] --> B[Note / Page]\n  B --> C[Task]\n  B --> D[Canvas Board]\n  C --> E[Done]",
        props: { language: "mermaid", title: "Workflow" },
      },
    ]),
  });

  details.set("obj-guide-objects", {
    object: { ...snapshot.objects[2] },
    cover: "",
    property_values: [],
    file_mtime_ms: null,
    file_hash: null,
    has_frontmatter: false,
    blocks: makeBlocks("obj-guide-objects", [
      {
        type: "paragraph",
        text: "Every item in karsabase is an object with a type and optional properties. Instead of forcing everything into flat files, you can combine long-form docs with structured data.",
      },
      { type: "heading_2", text: "Built-in object types" },
      {
        type: "table",
        props: {
          headers: ["Type", "Default Properties", "Use Case"],
          rows: [
            ["Page", "None", "Docs, guides, project specs"],
            ["Note", "Tags", "Quick thoughts & meeting notes"],
            ["Task", "Status, Priority, Due Date", "Trackable work items"],
            ["Bookmark", "URL, Tags", "Saved links & references"],
            ["Board", "Freeform Canvas", "Diagrams, brainstorming & cards"],
          ],
        },
      },
      { type: "heading_2", text: "Collection views" },
      {
        type: "numbered_list",
        text: "Table View — inspect and edit properties side by side across all objects of a type.",
      },
      {
        type: "numbered_list",
        text: "Kanban View — group Tasks by Status (Todo, In Progress, Done) and drag items between columns.",
      },
      {
        type: "numbered_list",
        text: "List & Gallery Views — browse collections quickly with clean layouts.",
      },
      {
        type: "quote",
        text: "Use the Inspector panel on the right to view or update any object's properties without leaving the editor.",
      },
    ]),
  });

  details.set("obj-guide-boards", {
    object: { ...snapshot.objects[3] },
    cover: "",
    property_values: [],
    file_mtime_ms: null,
    file_hash: null,
    has_frontmatter: false,
    blocks: makeBlocks("obj-guide-boards", [
      {
        type: "paragraph",
        text: "Need space to think visually or want your notes to stay directly on disk as Markdown files? karsabase supports both.",
      },
      { type: "heading_2", text: "Canvas Boards" },
      {
        type: "bullet_list",
        text: "Create a Board object to get an infinite zoomable canvas with a minimap.",
      },
      {
        type: "bullet_list",
        text: "Add Markdown cards, sketch freehand strokes with pen and eraser tools, and convert cards into Note objects.",
      },
      {
        type: "bullet_list",
        text: "Drag existing objects straight from the sidebar onto a board to link them visually.",
      },
      { type: "heading_2", text: "Live Folder Spaces" },
      {
        type: "bullet_list",
        text: "Open the Spaces menu to link any local folder as a live karsabase space.",
      },
      {
        type: "bullet_list",
        text: "karsabase watches files on disk and alerts you before overwriting external edits.",
      },
      {
        type: "bullet_list",
        text: "You can also copy Markdown files into the local SQLite database if you prefer an all-in-one vault.",
      },
    ]),
  });

  details.set("obj-guide-ai", {
    object: { ...snapshot.objects[4] },
    cover: "",
    property_values: [],
    file_mtime_ms: null,
    file_hash: null,
    has_frontmatter: false,
    blocks: makeBlocks("obj-guide-ai", [
      {
        type: "paragraph",
        text: "karsabase is designed for fast keyboard navigation and safe local-first integration with AI coding agents.",
      },
      { type: "heading_2", text: "Essential shortcuts" },
      {
        type: "table",
        props: {
          headers: ["Shortcut", "Action"],
          rows: [
            ["Ctrl + K", "Open Command Palette & global search"],
            ["/ (in editor)", "Open Slash Menu to insert blocks"],
            ["@ (in editor)", "Mention and link another object"],
            ["Settings → Shortcuts", "View the complete shortcut reference"],
          ],
        },
      },
      { type: "heading_2", text: "Local API, CLI & MCP" },
      {
        type: "bullet_list",
        text: "Open Settings → AI & Local API to connect tools like Claude Code, Codex, or Gemini CLI.",
      },
      {
        type: "bullet_list",
        text: "Scoped API keys let you control exactly which spaces an AI agent can read or update.",
      },
      {
        type: "code",
        text: "# Run the karsabase MCP server over stdio\nkarsabase-cli mcp --api-key <YOUR_KARSABASE_API_KEY>",
        props: { language: "bash", title: "terminal", variant: "terminal" },
      },
      {
        type: "quote",
        text: "Your data stays on this computer. External agents only see what you explicitly approve.",
      },
    ]),
  });

  const views: ViewDef[] = [
    {
      id: "view-tasks-all",
      space_id: spaceId,
      source_type_id: "type-task",
      name: "All",
      view_type: "table",
      filters_json: "[]",
      sorts_json: "[]",
      group_by_property_id: null,
      visible_properties_json: JSON.stringify([statusId, priorityId, dueId]),
    },
    {
      id: "view-tasks-board",
      space_id: spaceId,
      source_type_id: "type-task",
      name: "Board",
      view_type: "kanban",
      filters_json: "[]",
      sorts_json: "[]",
      group_by_property_id: statusId,
      visible_properties_json: JSON.stringify([priorityId, dueId]),
    },
  ];

  const foldersBySpace = new Map<string, Set<string>>();

  return { snapshot, details, views, foldersBySpace };
})();

function makeId(prefix: string): string {
  if (typeof crypto !== "undefined" && "randomUUID" in crypto) {
    return `${prefix}-${crypto.randomUUID()}`;
  }
  return `${prefix}-${Math.random().toString(36).slice(2, 10)}`;
}

function slugify(name: string): string {
  const s = name
    .trim()
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, "_")
    .replace(/^_+|_+$/g, "");
  return s || makeId("key");
}

function cloneSnapshot(requestedSpaceId?: string | null): WorkspaceSnapshot {
  const activeSpace =
    (requestedSpaceId
      ? previewState.snapshot.spaces.find((s) => s.id === requestedSpaceId)
      : undefined) ?? previewState.snapshot.spaces[0];
  const activeSpaceId = activeSpace?.id ?? "";
  const spaceObjects = previewState.snapshot.objects
    .filter((o) => o.space_id === activeSpaceId && !o.is_archived)
    .map((o) => ({ ...o }));
  const folderMap = new Map<string, string>();
  for (const f of previewState.foldersBySpace.get(activeSpaceId) ?? []) {
    for (const anc of collectAncestorFolderPaths(f)) {
      folderMap.set(anc.toLowerCase(), anc);
    }
  }
  for (const o of spaceObjects) {
    for (const anc of collectAncestorFolderPaths(o.folder_path || "")) {
      folderMap.set(anc.toLowerCase(), anc);
    }
  }
  return {
    spaces: previewState.snapshot.spaces.map((s) => ({ ...s })),
    active_space_id: activeSpaceId,
    object_types: previewState.snapshot.object_types
      .filter((t) => t.space_id === activeSpaceId)
      .map((t) => ({ ...t })),
    property_defs: previewState.snapshot.property_defs
      .filter((p) => p.space_id === activeSpaceId)
      .map((p) => ({ ...p })),
    objects: spaceObjects,
    folders: [...folderMap.values()].sort((a, b) => a.toLowerCase().localeCompare(b.toLowerCase())),
  };
}

export async function loadWorkspaceSnapshot(
  spaceId?: string | null
): Promise<WorkspaceSnapshot> {
  if (isTauriRuntime()) {
    return await invoke<WorkspaceSnapshot>("get_workspace_snapshot", {
      spaceId: spaceId ?? null,
    });
  }
  return cloneSnapshot(spaceId);
}

export interface BoardData {
  object_id: string;
  doc_json: string;
  schema_version: number;
  updated_at: number;
}

const previewBoards = new Map<string, BoardData>();

export async function getBoard(objectId: string): Promise<BoardData> {
  if (isTauriRuntime()) {
    return await invoke<BoardData>("get_board_cmd", { objectId });
  }
  return (
    previewBoards.get(objectId) ?? {
      object_id: objectId,
      doc_json: "",
      schema_version: 1,
      updated_at: 0,
    }
  );
}

export async function saveBoard(
  objectId: string,
  docJson: string,
  schemaVersion = 1
): Promise<BoardData> {
  if (isTauriRuntime()) {
    return await invoke<BoardData>("save_board_cmd", {
      input: {
        object_id: objectId,
        doc_json: docJson,
        schema_version: schemaVersion,
      },
    });
  }
  const data: BoardData = {
    object_id: objectId,
    doc_json: docJson,
    schema_version: schemaVersion,
    updated_at: Math.floor(Date.now() / 1000),
  };
  previewBoards.set(objectId, data);
  return data;
}

export async function getObjectDetail(objectId: string): Promise<ObjectDetail> {
  if (isTauriRuntime()) {
    return await invoke<ObjectDetail>("get_object_detail_cmd", { objectId });
  }
  const detail = previewState.details.get(objectId);
  if (!detail) {
    throw new Error(`Object not found: ${objectId}`);
  }
  return {
    object: { ...detail.object },
    cover: detail.cover,
    property_values: detail.property_values.map((pv) => ({ ...pv })),
    blocks: detail.blocks.map((b) => ({ ...b })),
    file_mtime_ms: detail.file_mtime_ms,
    file_hash: detail.file_hash,
    has_frontmatter: detail.has_frontmatter,
  };
}

export async function createObject(
  input: CreateObjectInput
): Promise<ObjectDetail> {
  if (isTauriRuntime()) {
    return await invoke<ObjectDetail>("create_object_cmd", { input });
  }
  const now = Math.floor(Date.now() / 1000);
  const typeObj = previewState.snapshot.object_types.find(
    (t) => t.id === input.type_id
  );
  const folderPath = normalizeFolderPath(input.folder_path ?? "");
  const obj: ObjectSummary = {
    id: makeId("obj"),
    space_id: input.space_id,
    type_id: input.type_id,
    title: input.title ?? "",
    icon: input.icon ?? typeObj?.icon ?? "file",
    folder_path: folderPath,
    file_rel_path: null,
    is_archived: false,
    created_at: now,
    updated_at: now,
  };
  if (folderPath) {
    let set = previewState.foldersBySpace.get(input.space_id);
    if (!set) {
      set = new Set<string>();
      previewState.foldersBySpace.set(input.space_id, set);
    }
    for (const anc of collectAncestorFolderPaths(folderPath)) {
      set.add(anc);
    }
  }
  previewState.snapshot.objects = [obj, ...previewState.snapshot.objects];
  const detail: ObjectDetail = {
    object: { ...obj },
    cover: "",
    property_values: [],
    file_mtime_ms: null,
    file_hash: null,
    has_frontmatter: false,
    blocks: [
      {
        id: makeId("blk"),
        object_id: obj.id,
        parent_block_id: null,
        position: 0,
        block_type: "paragraph",
        content_json: "[]",
        props_json: "{}",
      },
    ],
  };
  previewState.details.set(obj.id, detail);
  return getObjectDetail(obj.id);
}

export async function updateObject(
  input: UpdateObjectInput
): Promise<ObjectSummary> {
  if (isTauriRuntime()) {
    return await invoke<ObjectSummary>("update_object_cmd", { input });
  }
  const now = Math.floor(Date.now() / 1000);
  const detail = previewState.details.get(input.id);
  if (!detail) throw new Error(`Object not found: ${input.id}`);

  if (input.title !== undefined) detail.object.title = input.title;
  if (input.icon !== undefined) detail.object.icon = input.icon;
  if (input.cover !== undefined) detail.cover = input.cover;
  if (input.type_id !== undefined) detail.object.type_id = input.type_id;
  if (input.folder_path !== undefined) {
    const nextFolder = normalizeFolderPath(input.folder_path);
    detail.object.folder_path = nextFolder;
    if (nextFolder) {
      let set = previewState.foldersBySpace.get(detail.object.space_id);
      if (!set) {
        set = new Set<string>();
        previewState.foldersBySpace.set(detail.object.space_id, set);
      }
      for (const anc of collectAncestorFolderPaths(nextFolder)) {
        set.add(anc);
      }
    }
  }
  detail.object.updated_at = now;

  previewState.snapshot.objects = previewState.snapshot.objects.map((o) =>
    o.id === input.id ? { ...detail.object } : o
  );
  return { ...detail.object };
}

export async function archiveObject(
  objectId: string,
  archived: boolean
): Promise<ObjectSummary> {
  if (isTauriRuntime()) {
    return await invoke<ObjectSummary>("archive_object_cmd", {
      objectId,
      archived,
    });
  }
  const detail = previewState.details.get(objectId);
  if (!detail) throw new Error(`Object not found: ${objectId}`);
  detail.object.is_archived = archived;
  detail.object.updated_at = Math.floor(Date.now() / 1000);
  previewState.snapshot.objects = previewState.snapshot.objects.map((o) =>
    o.id === objectId ? { ...detail.object } : o
  );
  return { ...detail.object };
}

export async function deleteObject(objectId: string): Promise<void> {
  if (isTauriRuntime()) {
    return await invoke<void>("delete_object_cmd", { objectId });
  }
  previewState.details.delete(objectId);
  previewState.snapshot.objects = previewState.snapshot.objects.filter(
    (o) => o.id !== objectId
  );
}

export async function setPropertyValue(
  input: SetPropertyValueInput
): Promise<PropertyValue> {
  if (isTauriRuntime()) {
    return await invoke<PropertyValue>("set_property_value_cmd", { input });
  }
  const detail = previewState.details.get(input.object_id);
  if (!detail) throw new Error(`Object not found: ${input.object_id}`);
  const pv: PropertyValue = {
    object_id: input.object_id,
    property_id: input.property_id,
    value_json: input.value_json,
  };
  const idx = detail.property_values.findIndex(
    (p) => p.property_id === input.property_id
  );
  if (idx >= 0) {
    detail.property_values[idx] = pv;
  } else {
    detail.property_values.push(pv);
  }
  return { ...pv };
}

export async function createObjectType(
  input: CreateObjectTypeInput
): Promise<ObjectType> {
  if (isTauriRuntime()) {
    return await invoke<ObjectType>("create_object_type_cmd", { input });
  }
  const created: ObjectType = {
    id: makeId("type"),
    space_id: input.space_id,
    key: slugify(input.key || input.name),
    name: input.name.trim(),
    icon: input.icon?.trim() || "file",
    default_properties_json: input.default_properties_json ?? "[]",
    layout: input.layout?.trim() || "document",
  };
  previewState.snapshot.object_types = [
    ...previewState.snapshot.object_types,
    created,
  ];
  return { ...created };
}

export async function createPropertyDef(
  input: CreatePropertyDefInput
): Promise<PropertyDef> {
  if (isTauriRuntime()) {
    return await invoke<PropertyDef>("create_property_def_cmd", { input });
  }
  const created: PropertyDef = {
    id: makeId("prop"),
    space_id: input.space_id,
    key: slugify(input.key || input.name),
    name: input.name.trim(),
    data_type: input.data_type,
    options_json: input.options_json ?? "[]",
  };
  previewState.snapshot.property_defs = [
    ...previewState.snapshot.property_defs,
    created,
  ];
  if (input.attach_to_type_id) {
    previewState.snapshot.object_types = previewState.snapshot.object_types.map(
      (t) => {
        if (t.id !== input.attach_to_type_id) return t;
        const ids = parseJsonStringArray(t.default_properties_json);
        if (!ids.includes(created.id)) {
          ids.push(created.id);
        }
        return { ...t, default_properties_json: JSON.stringify(ids) };
      }
    );
  }
  return { ...created };
}

export async function saveObjectBlocks(
  input: SaveBlocksInput
): Promise<Block[]> {
  if (isTauriRuntime()) {
    return await invoke<Block[]>("save_object_blocks_cmd", { input });
  }
  const detail = previewState.details.get(input.object_id);
  if (!detail) throw new Error(`Object not found: ${input.object_id}`);

  const saved: Block[] = input.blocks.map((b, idx) => ({
    id: b.id && b.id.trim() ? b.id : makeId("blk"),
    object_id: input.object_id,
    parent_block_id: b.parent_block_id ?? null,
    position: idx,
    block_type: b.block_type,
    content_json: b.content_json,
    props_json: b.props_json,
  }));
  detail.blocks = saved;
  const now = Math.floor(Date.now() / 1000);
  detail.object.updated_at = now;
  previewState.snapshot.objects = previewState.snapshot.objects.map((o) =>
    o.id === input.object_id ? { ...detail.object } : o
  );
  return saved.map((b) => ({ ...b }));
}

export async function getObjectBacklinks(
  objectId: string
): Promise<BacklinkItem[]> {
  if (isTauriRuntime()) {
    return await invoke<BacklinkItem[]>("get_object_backlinks_cmd", {
      objectId,
    });
  }
  const results: BacklinkItem[] = [];
  for (const [srcId, detail] of previewState.details.entries()) {
    if (srcId === objectId || detail.object.is_archived) continue;
    for (const block of detail.blocks) {
      const spans = parseBlockSpans(block.content_json);
      const hasMention = spans.some(
        (s) => "type" in s && s.type === "mention" && s.object_id === objectId
      );
      if (hasMention) {
        const raw = parseBlockPlainText(block.content_json).trim();
        const snippet =
          raw.length > 140 ? `${raw.slice(0, 140).trimEnd()}…` : raw;
        results.push({
          source_object_id: srcId,
          source_title: detail.object.title,
          source_type_id: detail.object.type_id,
          source_block_id: block.id,
          snippet,
        });
      }
    }
  }
  return results;
}

export async function searchObjects(
  spaceId: string,
  query: string,
  limit?: number
): Promise<SearchResult[]> {
  if (isTauriRuntime()) {
    return await invoke<SearchResult[]>("search_objects_cmd", {
      spaceId,
      query,
      limit,
    });
  }
  const safeLimit = Math.min(Math.max(limit ?? 20, 1), 50);
  const q = query.trim().toLowerCase();
  const active = previewState.snapshot.objects.filter(
    (o) => o.space_id === spaceId && !o.is_archived
  );

  if (!q) {
    return active.slice(0, safeLimit).map((o) => ({
      object_id: o.id,
      title: o.title,
      type_id: o.type_id,
      icon: o.icon,
      snippet: "",
      updated_at: o.updated_at,
    }));
  }

  const hits: SearchResult[] = [];
  for (const obj of active) {
    const detail = previewState.details.get(obj.id);
    const body = (detail?.blocks ?? [])
      .map((b) => parseBlockPlainText(b.content_json))
      .join(" ");
    const inTitle = obj.title.toLowerCase().includes(q);
    const bodyIdx = body.toLowerCase().indexOf(q);
    if (inTitle || bodyIdx >= 0) {
      let snippet = "";
      if (bodyIdx >= 0) {
        const start = Math.max(0, bodyIdx - 32);
        const end = Math.min(body.length, bodyIdx + q.length + 48);
        const before = body.slice(start, bodyIdx);
        const matched = body.slice(bodyIdx, bodyIdx + q.length);
        const after = body.slice(bodyIdx + q.length, end);
        snippet = `${start > 0 ? "…" : ""}${before}[${matched}]${after}${end < body.length ? "…" : ""}`;
      }
      hits.push({
        object_id: obj.id,
        title: obj.title,
        type_id: obj.type_id,
        icon: obj.icon,
        snippet,
        updated_at: obj.updated_at,
      });
    }
  }
  return hits.slice(0, safeLimit);
}

export async function listObjectsWithProperties(
  spaceId: string,
  typeId?: string | null
): Promise<ObjectWithProperties[]> {
  if (isTauriRuntime()) {
    return await invoke<ObjectWithProperties[]>(
      "list_objects_with_properties_cmd",
      {
        spaceId,
        typeId: typeId ?? null,
      }
    );
  }
  return previewState.snapshot.objects
    .filter(
      (o) =>
        o.space_id === spaceId &&
        !o.is_archived &&
        (!typeId || o.type_id === typeId)
    )
    .map((o) => {
      const detail = previewState.details.get(o.id);
      return {
        object: { ...o },
        cover: detail?.cover ?? "",
        property_values: (detail?.property_values ?? []).map((pv) => ({ ...pv })),
      };
    });
}

export async function listViews(
  spaceId: string,
  sourceTypeId?: string | null
): Promise<ViewDef[]> {
  if (isTauriRuntime()) {
    return await invoke<ViewDef[]>("list_views_cmd", {
      spaceId,
      sourceTypeId: sourceTypeId ?? null,
    });
  }
  return previewState.views
    .filter(
      (v) =>
        v.space_id === spaceId &&
        (!sourceTypeId || v.source_type_id === sourceTypeId)
    )
    .map((v) => ({ ...v }));
}

export async function createView(input: CreateViewInput): Promise<ViewDef> {
  if (isTauriRuntime()) {
    return await invoke<ViewDef>("create_view_cmd", { input });
  }
  const created: ViewDef = {
    id: makeId("view"),
    space_id: input.space_id,
    source_type_id: input.source_type_id ?? null,
    name: input.name.trim(),
    view_type: input.view_type,
    filters_json: input.filters_json ?? "[]",
    sorts_json: input.sorts_json ?? "[]",
    group_by_property_id: input.group_by_property_id ?? null,
    visible_properties_json: input.visible_properties_json ?? "[]",
  };
  previewState.views = [...previewState.views, created];
  return { ...created };
}

export async function updateView(input: UpdateViewInput): Promise<ViewDef> {
  if (isTauriRuntime()) {
    return await invoke<ViewDef>("update_view_cmd", { input });
  }
  const idx = previewState.views.findIndex((v) => v.id === input.id);
  if (idx < 0) throw new Error(`View not found: ${input.id}`);
  const existing = previewState.views[idx];
  const updated: ViewDef = {
    ...existing,
    name: input.name !== undefined ? input.name.trim() : existing.name,
    view_type: input.view_type ?? existing.view_type,
    filters_json: input.filters_json ?? existing.filters_json,
    sorts_json: input.sorts_json ?? existing.sorts_json,
    group_by_property_id:
      input.group_by_property_id !== undefined
        ? input.group_by_property_id
        : existing.group_by_property_id,
    visible_properties_json:
      input.visible_properties_json ?? existing.visible_properties_json,
  };
  previewState.views[idx] = updated;
  return { ...updated };
}

export async function deleteView(viewId: string): Promise<void> {
  if (isTauriRuntime()) {
    return await invoke<void>("delete_view_cmd", { viewId });
  }
  previewState.views = previewState.views.filter((v) => v.id !== viewId);
}

export async function listSpaceTemplates(): Promise<SpaceTemplateInfo[]> {
  if (isTauriRuntime()) {
    return await invoke<SpaceTemplateInfo[]>("list_space_templates_cmd");
  }
  return [
    {
      key: "blank",
      name: "Blank Space",
      tagline: "Flexible starter with Page, Note, Task, Bookmark, and Board.",
      icon: "✨",
      recommended_for: "Custom workflows from scratch",
      default_space_name: "New Space",
      landing_type_key: null,
      object_type_names: ["Page", "Note", "Task", "Bookmark", "Board"],
      view_names: ["All (Table)", "Board (Kanban)"],
      folders: [],
      sample_doc_titles: ["Getting Started"],
      sample_board_title: null,
    },
    {
      key: "engineering",
      name: "Engineering",
      tagline: "ADRs, RFCs, runbooks, and system architecture boards.",
      icon: "🛠️",
      recommended_for: "Developers, engineers, and architects",
      default_space_name: "Engineering",
      landing_type_key: "adr",
      object_type_names: ["Page", "ADR", "RFC", "Runbook", "Board"],
      view_names: [
        "ADR Register (table)",
        "ADR Decision Board (kanban)",
        "RFC Register (table)",
        "Runbooks (table)",
      ],
      folders: ["adr", "rfc", "runbooks", "architecture"],
      sample_doc_titles: [
        "ADR-001 Local-First Storage with SQLite + FTS5",
        "RFC-001 Linked Folder Sync with Self-Write Tracking",
        "Runbook: Rebuild Search Index",
        "Getting Started — Engineering",
      ],
      sample_board_title: "System Architecture",
    },
    {
      key: "product_pm",
      name: "Product / PM",
      tagline: "Sprint boards, task tracking, meeting notes, and risk registers.",
      icon: "🚀",
      recommended_for: "Project managers and product leads",
      default_space_name: "Product Delivery",
      landing_type_key: "task",
      object_type_names: ["Page", "Task", "Meeting Note", "Risk", "Board"],
      view_names: [
        "Sprint Board (kanban)",
        "Master Tracker (table)",
        "Risk Register (table)",
        "Meeting Notes (table)",
      ],
      folders: ["tasks", "meetings", "risks", "reports", "roadmap"],
      sample_doc_titles: [
        "Plan Sprint 1 Scope",
        "Draft Sprint 1 Delivery Checklist",
        "Set Up Sprint 1 Tracking Board",
        "Sprint 1 Kickoff Notes",
        "Risk: Sprint 1 Scope Creep",
        "Getting Started — Product & PM",
      ],
      sample_board_title: "Roadmap",
    },
    {
      key: "hr_hiring",
      name: "HR & Hiring",
      tagline: "Private local candidate pipeline, interview notes, and onboarding plans.",
      icon: "👥",
      recommended_for: "HR, recruiters, and people ops",
      default_space_name: "People & HR",
      landing_type_key: "candidate",
      object_type_names: ["Page", "Candidate", "Onboarding Plan", "Board"],
      view_names: [
        "Recruitment Pipeline (kanban)",
        "Candidate Directory (table)",
        "Candidate Cards (gallery)",
        "Onboarding Tracker (table)",
      ],
      folders: ["candidates", "onboarding", "sop", "shortlists", "flows"],
      sample_doc_titles: [
        "Jordan Lee — Senior Backend Engineer",
        "Maya Patel — Product Designer",
        "Sam Rivera — Operations Coordinator",
        "Day-1 to Day-30 Onboarding Plan",
        "Getting Started — HR & Hiring",
      ],
      sample_board_title: "Hiring & Onboarding Flow",
    },
    {
      key: "finance_ops",
      name: "Finance & Ops",
      tagline: "Vendor directory, budget requests, approval flows, and SOPs.",
      icon: "💰",
      recommended_for: "Finance, procurement, and operations",
      default_space_name: "Finance Ops",
      landing_type_key: "budget_request",
      object_type_names: ["Page", "Vendor", "Budget Request", "Board"],
      view_names: [
        "Approval Queue (kanban)",
        "Request Register (table)",
        "Active Vendors (table)",
      ],
      folders: ["vendors", "requests", "sop", "reports", "flows"],
      sample_doc_titles: [
        "Vendor: CloudHost Infrastructure",
        "Vendor: TeamDocs Workspace",
        "Budget Request: Q1 Observability Tooling",
        "Budget Request: Team Offsite Venue",
        "SOP Reimbursement & Approval",
        "Getting Started — Finance & Ops",
      ],
      sample_board_title: "Procurement Approval Flow",
    },
  ];
}

export async function createSpace(input: CreateSpaceInput): Promise<Space> {
  if (isTauriRuntime()) {
    return await invoke<Space>("create_space_cmd", { input });
  }
  const now = Math.floor(Date.now() / 1000);
  const spaceId = makeId("space");
  const created: Space = {
    id: spaceId,
    name: input.name.trim(),
    icon: input.icon?.trim() || "📁",
    source_kind: "db",
    root_path: null,
    created_at: now,
    updated_at: now,
  };
  previewState.snapshot.spaces = [...previewState.snapshot.spaces, created];

  const statusId = makeId("prop");
  const priorityId = makeId("prop");
  const dueId = makeId("prop");
  const tagsId = makeId("prop");
  const urlId = makeId("prop");
  previewState.snapshot.property_defs.push(
    { id: statusId, space_id: spaceId, key: "status", name: "Status", data_type: "select", options_json: JSON.stringify(["Todo", "In Progress", "Done"]) },
    { id: priorityId, space_id: spaceId, key: "priority", name: "Priority", data_type: "select", options_json: JSON.stringify(["Low", "Medium", "High"]) },
    { id: dueId, space_id: spaceId, key: "due_date", name: "Due Date", data_type: "date", options_json: "[]" },
    { id: tagsId, space_id: spaceId, key: "tags", name: "Tags", data_type: "multi_select", options_json: "[]" },
    { id: urlId, space_id: spaceId, key: "url", name: "URL", data_type: "url", options_json: "[]" }
  );

  const taskId = makeId("type");
  previewState.snapshot.object_types.push(
    { id: makeId("type"), space_id: spaceId, key: "page", name: "Page", icon: "file-text", default_properties_json: "[]", layout: "document" },
    { id: makeId("type"), space_id: spaceId, key: "note", name: "Note", icon: "sticky-note", default_properties_json: JSON.stringify([tagsId]), layout: "note" },
    { id: taskId, space_id: spaceId, key: "task", name: "Task", icon: "check-square", default_properties_json: JSON.stringify([statusId, priorityId, dueId]), layout: "task" },
    { id: makeId("type"), space_id: spaceId, key: "bookmark", name: "Bookmark", icon: "bookmark", default_properties_json: JSON.stringify([urlId, tagsId]), layout: "card" }
  );

  previewState.views.push(
    { id: makeId("view"), space_id: spaceId, source_type_id: taskId, name: "All", view_type: "table", filters_json: "[]", sorts_json: "[]", group_by_property_id: null, visible_properties_json: JSON.stringify([statusId, priorityId, dueId]) },
    { id: makeId("view"), space_id: spaceId, source_type_id: taskId, name: "Board", view_type: "kanban", filters_json: "[]", sorts_json: "[]", group_by_property_id: statusId, visible_properties_json: JSON.stringify([priorityId, dueId]) }
  );

  return { ...created };
}

export async function updateSpace(input: UpdateSpaceInput): Promise<Space> {
  if (isTauriRuntime()) {
    return await invoke<Space>("update_space_cmd", { input });
  }
  const idx = previewState.snapshot.spaces.findIndex((s) => s.id === input.id);
  if (idx < 0) throw new Error(`Space not found: ${input.id}`);
  const existing = previewState.snapshot.spaces[idx];
  const updated: Space = {
    ...existing,
    name: input.name !== undefined ? input.name.trim() : existing.name,
    icon: input.icon?.trim() || existing.icon,
    updated_at: Math.floor(Date.now() / 1000),
  };
  previewState.snapshot.spaces[idx] = updated;
  return { ...updated };
}

export async function deleteSpace(spaceId: string): Promise<void> {
  if (isTauriRuntime()) {
    return await invoke<void>("delete_space_cmd", { spaceId });
  }
  if (previewState.snapshot.spaces.length <= 1) {
    throw new Error("cannot delete the last space");
  }
  previewState.snapshot.spaces = previewState.snapshot.spaces.filter((s) => s.id !== spaceId);
  previewState.snapshot.object_types = previewState.snapshot.object_types.filter((t) => t.space_id !== spaceId);
  previewState.snapshot.property_defs = previewState.snapshot.property_defs.filter((p) => p.space_id !== spaceId);
  for (const obj of previewState.snapshot.objects.filter((o) => o.space_id === spaceId)) {
    previewState.details.delete(obj.id);
  }
  previewState.snapshot.objects = previewState.snapshot.objects.filter((o) => o.space_id !== spaceId);
  previewState.views = previewState.views.filter((v) => v.space_id !== spaceId);
}

export async function listArchivedObjects(
  spaceId: string
): Promise<ObjectSummary[]> {
  if (isTauriRuntime()) {
    return await invoke<ObjectSummary[]>("list_archived_objects_cmd", { spaceId });
  }
  return previewState.snapshot.objects
    .filter((o) => o.space_id === spaceId && o.is_archived)
    .map((o) => ({ ...o }));
}

function escapeTableCell(raw: string): string {
  return raw.replace(/\r?\n/g, " ").replace(/\|/g, "\\|");
}

function splitTableRow(line: string): string[] {
  let s = line.trim();
  if (s.startsWith("|")) s = s.slice(1);
  if (s.endsWith("|")) {
    let backslashes = 0;
    for (let k = s.length - 2; k >= 0 && s[k] === "\\"; k--) backslashes++;
    if (backslashes % 2 === 0) s = s.slice(0, -1);
  }
  const cells: string[] = [];
  let current = "";
  for (let i = 0; i < s.length; i++) {
    const ch = s[i];
    if (ch === "\\" && s[i + 1] === "|") {
      current += "|";
      i++;
    } else if (ch === "|") {
      cells.push(current.trim());
      current = "";
    } else {
      current += ch;
    }
  }
  cells.push(current.trim());
  return cells;
}

function isTableSeparatorLine(line: string): boolean {
  if (!line.includes("|")) return false;
  const cells = splitTableRow(line);
  if (cells.length === 0) return false;
  return cells.every((c) => /^:?-{1,}:?$/.test(c.trim()));
}

export async function getSetting(key: string): Promise<string | null> {
  if (isTauriRuntime()) {
    return await invoke<string | null>("get_setting_cmd", { key });
  }
  if (typeof window !== "undefined" && "localStorage" in window) {
    try {
      return window.localStorage.getItem(`karsabase.setting.${key}`);
    } catch {
      return null;
    }
  }
  return null;
}

export async function setSetting(key: string, valueJson: string): Promise<void> {
  if (isTauriRuntime()) {
    await invoke("set_setting_cmd", { key, valueJson });
    return;
  }
  if (typeof window !== "undefined" && "localStorage" in window) {
    try {
      window.localStorage.setItem(`karsabase.setting.${key}`, valueJson);
    } catch {
      // ignore storage failures in preview mode
    }
  }
}

export async function exportObjectMarkdown(objectId: string): Promise<string> {
  if (isTauriRuntime()) {
    return await invoke<string>("export_object_markdown_cmd", { objectId });
  }
  const detail = await getObjectDetail(objectId);
  const typeObj = previewState.snapshot.object_types.find((t) => t.id === detail.object.type_id);
  const lines: string[] = [
    "---",
    `title: "${detail.object.title.replace(/"/g, '\\"')}"`,
    `type: "${(typeObj?.name ?? "Object").replace(/"/g, '\\"')}"`,
    "---",
    "",
  ];
  let numberedIndex = 0;
  for (const b of detail.blocks) {
    const text = parseBlockPlainText(b.content_json);
    const props = parseBlockProps(b.props_json);
    if (b.block_type !== "numbered_list") numberedIndex = 0;
    if (b.block_type === "heading_1") lines.push(`# ${text}`, "");
    else if (b.block_type === "heading_2") lines.push(`## ${text}`, "");
    else if (b.block_type === "heading_3") lines.push(`### ${text}`, "");
    else if (b.block_type === "todo") lines.push(`- [${props.checked === true ? "x" : " "}] ${text}`);
    else if (b.block_type === "bullet_list") lines.push(`- ${text}`);
    else if (b.block_type === "numbered_list") {
      numberedIndex++;
      lines.push(`${numberedIndex}. ${text}`);
    } else if (b.block_type === "quote") lines.push(`> ${text}`, "");
    else if (b.block_type === "code") lines.push("```" + (typeof props.language === "string" ? props.language : ""), text, "```", "");
    else if (b.block_type === "divider") lines.push("---", "");
    else if (b.block_type === "table") {
      const table = parseTableProps(props);
      lines.push(`| ${table.headers.map(escapeTableCell).join(" | ")} |`);
      lines.push(`| ${table.headers.map(() => "---").join(" | ")} |`);
      for (const row of table.rows) {
        lines.push(`| ${row.map(escapeTableCell).join(" | ")} |`);
      }
      lines.push("");
    } else if (text.trim()) lines.push(text, "");
  }
  return lines.join("\n").trimEnd() + "\n";
}

export async function importMarkdownObject(
  input: ImportMarkdownInput
): Promise<ObjectDetail> {
  if (isTauriRuntime()) {
    return await invoke<ObjectDetail>("import_markdown_object_cmd", { input });
  }
  const created = await createObject({
    space_id: input.space_id,
    type_id: input.type_id,
    title: input.title,
    icon: "📄",
  });
  const body = input.markdown.replace(/^---\r?\n[\s\S]*?\r?\n---\r?\n?/, "");
  const blockInputs: BlockInput[] = [];
  const rawLines = body.split(/\r?\n/);
  let inCode = false;
  let codeLang = "";
  let codeLines: string[] = [];

  for (let i = 0; i < rawLines.length; i++) {
    const rawLine = rawLines[i];
    const t = rawLine.trim();

    if (inCode) {
      if (t.startsWith("```")) {
        blockInputs.push({
          block_type: "code",
          content_json: JSON.stringify([{ text: codeLines.join("\n") }]),
          props_json: codeLang ? JSON.stringify({ language: codeLang }) : "{}",
        });
        inCode = false;
        codeLang = "";
        codeLines = [];
      } else {
        codeLines.push(rawLine);
      }
      continue;
    }

    if (t.startsWith("```")) {
      inCode = true;
      codeLang = t.slice(3).trim();
      codeLines = [];
      continue;
    }

    if (!t) continue;

    if (i + 1 < rawLines.length && rawLine.includes("|") && isTableSeparatorLine(rawLines[i + 1])) {
      const headers = splitTableRow(rawLine);
      if (headers.length > 0) {
        const rows: string[][] = [];
        i += 2;
        while (i < rawLines.length) {
          const rowLine = rawLines[i];
          const rt = rowLine.trim();
          if (!rt || rt.startsWith("```") || !rowLine.includes("|")) break;
          const row = splitTableRow(rowLine).slice(0, headers.length);
          while (row.length < headers.length) row.push("");
          rows.push(row);
          i++;
        }
        i--;
        blockInputs.push({
          block_type: "table",
          content_json: "[]",
          props_json: JSON.stringify({ headers, rows }),
        });
        continue;
      }
    }

    const numMatch = t.match(/^\d+\.\s+(.*)$/);
    if (t === "---" || t === "***") {
      blockInputs.push({ block_type: "divider", content_json: "[]", props_json: "{}" });
    } else if (t.startsWith("### ")) {
      blockInputs.push({ block_type: "heading_3", content_json: JSON.stringify([{ text: t.slice(4) }]), props_json: "{}" });
    } else if (t.startsWith("## ")) {
      blockInputs.push({ block_type: "heading_2", content_json: JSON.stringify([{ text: t.slice(3) }]), props_json: "{}" });
    } else if (t.startsWith("# ")) {
      blockInputs.push({ block_type: "heading_1", content_json: JSON.stringify([{ text: t.slice(2) }]), props_json: "{}" });
    } else if (t.startsWith("- [x] ") || t.startsWith("- [X] ")) {
      blockInputs.push({ block_type: "todo", content_json: JSON.stringify([{ text: t.slice(6) }]), props_json: JSON.stringify({ checked: true }) });
    } else if (t.startsWith("- [ ] ")) {
      blockInputs.push({ block_type: "todo", content_json: JSON.stringify([{ text: t.slice(6) }]), props_json: JSON.stringify({ checked: false }) });
    } else if (t.startsWith("- ") || t.startsWith("* ")) {
      blockInputs.push({ block_type: "bullet_list", content_json: JSON.stringify([{ text: t.slice(2) }]), props_json: "{}" });
    } else if (numMatch) {
      blockInputs.push({ block_type: "numbered_list", content_json: JSON.stringify([{ text: numMatch[1] }]), props_json: "{}" });
    } else if (t.startsWith("> ")) {
      blockInputs.push({ block_type: "quote", content_json: JSON.stringify([{ text: t.slice(2) }]), props_json: "{}" });
    } else {
      blockInputs.push({ block_type: "paragraph", content_json: JSON.stringify([{ text: t }]), props_json: "{}" });
    }
  }
  if (inCode) {
    blockInputs.push({
      block_type: "code",
      content_json: JSON.stringify([{ text: codeLines.join("\n") }]),
      props_json: codeLang ? JSON.stringify({ language: codeLang }) : "{}",
    });
  }
  await saveObjectBlocks({
    object_id: created.object.id,
    blocks: blockInputs.length > 0 ? blockInputs : [{ block_type: "paragraph", content_json: "[]", props_json: "{}" }],
  });
  return getObjectDetail(created.object.id);
}

export interface FolderImportFile {
  relative_path: string;
  content: string;
}

export interface ImportSpaceFromFolderInput {
  space_name: string;
  icon?: string;
  files: FolderImportFile[];
}

export interface ImportSpaceFromFolderResult {
  space: Space;
  imported_count: number;
  skipped_count: number;
  first_object_id: string | null;
}

const IGNORED_IMPORT_DIRS = new Set([
  "node_modules",
  "target",
  "dist",
  "build",
  "__pycache__",
]);

const MAX_IMPORT_FILE_BYTES = 2 * 1024 * 1024;

function isSupportedImportName(name: string): boolean {
  const lower = name.toLowerCase();
  return lower.endsWith(".md") || lower.endsWith(".markdown") || lower.endsWith(".txt");
}

function stripImportExt(name: string): string {
  return name.replace(/\.(markdown|md|txt)$/i, "").trim() || "Untitled";
}

export interface PreparedFolderImport {
  folderName: string;
  files: FolderImportFile[];
  skippedCount: number;
}

/** Filters a `FileList` from `<input webkitdirectory>` before reading text contents. */
export async function prepareFolderImport(
  fileList: FileList | File[]
): Promise<PreparedFolderImport> {
  const entries = Array.from(fileList);
  let folderName = "";
  const files: FolderImportFile[] = [];
  let skippedCount = 0;

  for (const file of entries) {
    const rawRel = (file as File & { webkitRelativePath?: string }).webkitRelativePath || file.name;
    const normalized = rawRel.replace(/\\/g, "/");
    const parts = normalized.split("/").filter((p) => p.length > 0 && p !== ".");
    if (parts.length === 0) {
      skippedCount++;
      continue;
    }

    if (!folderName && parts.length > 1) {
      folderName = parts[0];
    }

    const relParts = parts.length > 1 ? parts.slice(1) : parts;
    const filename = relParts[relParts.length - 1];
    const dirParts = relParts.slice(0, -1);

    const hasIgnoredDir = dirParts.some(
      (seg) => seg.startsWith(".") || seg === ".." || IGNORED_IMPORT_DIRS.has(seg.toLowerCase())
    );
    if (hasIgnoredDir || !isSupportedImportName(filename) || file.size > MAX_IMPORT_FILE_BYTES) {
      skippedCount++;
      continue;
    }

    const content = await file.text();
    files.push({
      relative_path: relParts.join("/"),
      content,
    });
  }

  return {
    folderName: folderName || "Imported Folder",
    files,
    skippedCount,
  };
}

export async function importSpaceFromFolder(
  input: ImportSpaceFromFolderInput,
  preSkippedCount = 0
): Promise<ImportSpaceFromFolderResult> {
  if (isTauriRuntime()) {
    const res = await invoke<ImportSpaceFromFolderResult>("import_space_from_folder_cmd", { input });
    return {
      ...res,
      skipped_count: res.skipped_count + preSkippedCount,
    };
  }

  if (input.files.length === 0) {
    throw new Error("No supported markdown or text files found in folder.");
  }

  const space = await createSpace({
    name: input.space_name,
    icon: input.icon || "📁",
  });
  const pageType = previewState.snapshot.object_types.find(
    (t) => t.space_id === space.id && t.key === "page"
  );
  if (!pageType) {
    throw new Error("Failed to initialize default Page type for imported space.");
  }

  const sorted = [...input.files].sort((a, b) =>
    a.relative_path.toLowerCase().localeCompare(b.relative_path.toLowerCase())
  );
  let firstObjectId: string | null = null;
  for (const file of sorted) {
    const parts = file.relative_path.replace(/\\/g, "/").split("/").filter(Boolean);
    const filename = parts[parts.length - 1] || "Untitled";
    const dirParts = parts.slice(0, -1);
    const folderPath = normalizeFolderPath(dirParts.join("/"));
    const detail = await importMarkdownObject({
      space_id: space.id,
      type_id: pageType.id,
      title: stripImportExt(filename),
      markdown: file.content,
    });
    if (!firstObjectId) firstObjectId = detail.object.id;
    if (folderPath) {
      await updateObject({
        id: detail.object.id,
        folder_path: folderPath,
      });
    }
  }

  return {
    space,
    imported_count: sorted.length,
    skipped_count: preSkippedCount,
    first_object_id: firstObjectId,
  };
}

export async function createFolder(input: FolderPathInput): Promise<string> {
  if (isTauriRuntime()) {
    return await invoke<string>("create_folder_cmd", { input });
  }
  const normalized = normalizeFolderPath(input.path);
  if (!normalized) throw new Error("Folder path cannot be empty.");
  let set = previewState.foldersBySpace.get(input.space_id);
  if (!set) {
    set = new Set<string>();
    previewState.foldersBySpace.set(input.space_id, set);
  }
  for (const anc of collectAncestorFolderPaths(normalized)) {
    set.add(anc);
  }
  return normalized;
}

export async function renameFolder(input: RenameFolderInput): Promise<string> {
  if (isTauriRuntime()) {
    return await invoke<string>("rename_folder_cmd", { input });
  }
  const oldNorm = normalizeFolderPath(input.old_path);
  const newNorm = normalizeFolderPath(input.new_path);
  if (!oldNorm || !newNorm) throw new Error("Folder paths cannot be empty.");
  if (oldNorm === newNorm) return newNorm;
  const oldPrefix = `${oldNorm}/`;
  if (newNorm.startsWith(oldPrefix)) throw new Error("Cannot move a folder into itself.");

  let set = previewState.foldersBySpace.get(input.space_id);
  if (!set) {
    set = new Set<string>();
    previewState.foldersBySpace.set(input.space_id, set);
  }
  const nextSet = new Set<string>();
  for (const f of set) {
    if (f === oldNorm) nextSet.add(newNorm);
    else if (f.startsWith(oldPrefix)) nextSet.add(`${newNorm}/${f.slice(oldPrefix.length)}`);
    else nextSet.add(f);
  }
  for (const anc of collectAncestorFolderPaths(newNorm)) {
    nextSet.add(anc);
  }
  previewState.foldersBySpace.set(input.space_id, nextSet);

  previewState.snapshot.objects = previewState.snapshot.objects.map((o) => {
    if (o.space_id !== input.space_id) return o;
    const fp = normalizeFolderPath(o.folder_path || "");
    if (fp === oldNorm) return { ...o, folder_path: newNorm };
    if (fp.startsWith(oldPrefix)) return { ...o, folder_path: `${newNorm}/${fp.slice(oldPrefix.length)}` };
    return o;
  });
  for (const detail of previewState.details.values()) {
    if (detail.object.space_id !== input.space_id) continue;
    const fp = normalizeFolderPath(detail.object.folder_path || "");
    if (fp === oldNorm) detail.object.folder_path = newNorm;
    else if (fp.startsWith(oldPrefix)) detail.object.folder_path = `${newNorm}/${fp.slice(oldPrefix.length)}`;
  }
  return newNorm;
}

export async function deleteFolder(input: FolderPathInput): Promise<void> {
  if (isTauriRuntime()) {
    await invoke<void>("delete_folder_cmd", { input });
    return;
  }
  const target = normalizeFolderPath(input.path);
  if (!target) throw new Error("Folder path cannot be empty.");
  const prefix = `${target}/`;
  const fallback = parentFolderPath(target);
  const set = previewState.foldersBySpace.get(input.space_id);
  if (set) {
    for (const f of [...set]) {
      if (f === target || f.startsWith(prefix)) set.delete(f);
    }
  }
  previewState.snapshot.objects = previewState.snapshot.objects.map((o) => {
    if (o.space_id !== input.space_id) return o;
    const fp = normalizeFolderPath(o.folder_path || "");
    if (fp === target || fp.startsWith(prefix)) return { ...o, folder_path: fallback };
    return o;
  });
  for (const detail of previewState.details.values()) {
    if (detail.object.space_id !== input.space_id) continue;
    const fp = normalizeFolderPath(detail.object.folder_path || "");
    if (fp === target || fp.startsWith(prefix)) detail.object.folder_path = fallback;
  }
}

export interface AttachmentRecord {
  id: string;
  space_id: string;
  object_id: string;
  file_name: string;
  mime_type: string;
  size_bytes: number;
  sha256: string;
  created_at: number;
}

export function formatBytes(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
  return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
}

export async function listAttachments(objectId: string): Promise<AttachmentRecord[]> {
  if (isTauriRuntime()) {
    return await invoke<AttachmentRecord[]>("list_attachments_cmd", { objectId });
  }
  return [];
}

export async function pickNativeAttachmentFile(): Promise<string | null> {
  if (!isTauriRuntime()) return null;
  const { open } = await import("@tauri-apps/plugin-dialog");
  const selected = await open({
    directory: false,
    multiple: false,
    title: "Attach local file",
    filters: [
      {
        name: "Supported files",
        extensions: [
          "pdf", "png", "jpg", "jpeg", "gif", "webp",
          "txt", "md", "markdown", "csv", "json",
          "doc", "docx", "xls", "xlsx", "ppt", "pptx", "zip",
        ],
      },
    ],
  });
  return typeof selected === "string" && selected.trim() ? selected : null;
}

export async function attachFile(objectId: string, sourcePath: string): Promise<AttachmentRecord> {
  return await invoke<AttachmentRecord>("attach_file_cmd", { objectId, sourcePath });
}

export async function deleteAttachment(attachmentId: string): Promise<void> {
  await invoke<void>("delete_attachment_cmd", { attachmentId });
}

export async function openAttachment(attachmentId: string): Promise<void> {
  await invoke<void>("open_attachment_cmd", { attachmentId });
}

export async function getAttachmentPreview(attachmentId: string): Promise<string> {
  return await invoke<string>("get_attachment_preview_cmd", { attachmentId });
}

export async function pickNativeFolder(): Promise<string | null> {
  if (!isTauriRuntime()) {
    return null;
  }
  const { open } = await import("@tauri-apps/plugin-dialog");
  const selected = await open({
    directory: true,
    multiple: false,
    title: "Select folder to link as a live karsabase Space",
  });
  return typeof selected === "string" && selected.trim() ? selected : null;
}

export async function openLinkedFolderSpace(
  input: OpenLinkedFolderInput
): Promise<LinkedSyncResult> {
  if (isTauriRuntime()) {
    return await invoke<LinkedSyncResult>("open_linked_folder_space_cmd", { input });
  }
  throw new Error("Live folder spaces require the karsabase desktop app.");
}

export interface VaultFsChangedPayload {
  space_id: string;
  rel_paths: string[];
}

export async function syncLinkedSpace(
  spaceId: string,
  preserveObjectId?: string | null
): Promise<LinkedSyncResult> {
  if (isTauriRuntime()) {
    return await invoke<LinkedSyncResult>("sync_linked_space_cmd", {
      spaceId,
      preserveObjectId: preserveObjectId ?? null,
    });
  }
  throw new Error("Live folder sync requires the karsabase desktop app.");
}

export async function watchLinkedSpace(spaceId: string): Promise<boolean> {
  if (!isTauriRuntime()) return false;
  return await invoke<boolean>("watch_linked_space_cmd", { spaceId });
}

export async function unwatchLinkedSpace(): Promise<void> {
  if (!isTauriRuntime()) return;
  await invoke<void>("unwatch_linked_space_cmd");
}

export async function listenVaultFsChanged(
  handler: (payload: VaultFsChangedPayload) => void
): Promise<() => void> {
  if (!isTauriRuntime()) {
    return () => {};
  }
  const { listen } = await import("@tauri-apps/api/event");
  const unlisten = await listen<VaultFsChangedPayload>("vault-fs-changed", (event) => {
    handler(event.payload);
  });
  return unlisten;
}

export async function checkObjectDiskStatus(objectId: string): Promise<ObjectDiskStatus> {
  if (isTauriRuntime()) {
    return await invoke<ObjectDiskStatus>("check_object_disk_status_cmd", { objectId });
  }
  return {
    status: "db",
    file_rel_path: null,
    disk_mtime_ms: null,
    db_mtime_ms: null,
  };
}

export async function reloadObjectFromDisk(objectId: string): Promise<ObjectDetail> {
  if (isTauriRuntime()) {
    return await invoke<ObjectDetail>("reload_object_from_disk_cmd", { objectId });
  }
  return getObjectDetail(objectId);
}

// ---------------------------------------------------------------------------
// Local API & Agent Keys
// ---------------------------------------------------------------------------

export interface ApiKeyRecord {
  id: string;
  name: string;
  key_prefix: string;
  allowed_space_ids: string[];
  access: "read" | "read_write" | string;
  expires_at: number | null;
  last_used_at: number | null;
  revoked_at: number | null;
  created_at: number;
}

export interface CreatedApiKey {
  key: ApiKeyRecord;
  plaintext_key: string;
}

export interface CreateApiKeyInput {
  name: string;
  allowed_space_ids: string[];
  access: "read" | "read_write";
  expires_in_days: number | null;
}

const PREVIEW_API_KEYS: ApiKeyRecord[] = [];

export async function listApiKeys(): Promise<ApiKeyRecord[]> {
  if (isTauriRuntime()) {
    return await invoke<ApiKeyRecord[]>("list_api_keys_cmd");
  }
  return [...PREVIEW_API_KEYS];
}

export async function createApiKey(input: CreateApiKeyInput): Promise<CreatedApiKey> {
  if (isTauriRuntime()) {
    return await invoke<CreatedApiKey>("create_api_key_cmd", { input });
  }
  const now = Math.floor(Date.now() / 1000);
  const rand = crypto.randomUUID().replace(/-/g, "");
  const plaintext = `krt_${rand}${rand.slice(0, 16)}`;
  const rec: ApiKeyRecord = {
    id: crypto.randomUUID(),
    name: input.name.trim(),
    key_prefix: `${plaintext.slice(0, 7)}...${plaintext.slice(-4)}`,
    allowed_space_ids: input.allowed_space_ids.includes("*")
      ? ["*"]
      : [...input.allowed_space_ids],
    access: input.access,
    expires_at: input.expires_in_days ? now + input.expires_in_days * 86400 : null,
    last_used_at: null,
    revoked_at: null,
    created_at: now,
  };
  PREVIEW_API_KEYS.unshift(rec);
  return { key: rec, plaintext_key: plaintext };
}

export async function revokeApiKey(id: string): Promise<ApiKeyRecord> {
  if (isTauriRuntime()) {
    return await invoke<ApiKeyRecord>("revoke_api_key_cmd", { id });
  }
  const found = PREVIEW_API_KEYS.find((k) => k.id === id);
  if (!found) throw new Error("API key not found");
  found.revoked_at = Math.floor(Date.now() / 1000);
  return { ...found };
}

export async function deleteApiKey(id: string): Promise<void> {
  if (isTauriRuntime()) {
    await invoke("delete_api_key_cmd", { id });
    return;
  }
  const idx = PREVIEW_API_KEYS.findIndex((k) => k.id === id);
  if (idx >= 0) PREVIEW_API_KEYS.splice(idx, 1);
}

// ---------------------------------------------------------------------------
// Security Audit Log
// ---------------------------------------------------------------------------

export interface AuditLogEntry {
  id: string;
  ts: number;
  actor_kind: string;
  actor_id: string | null;
  actor_name: string | null;
  action: string;
  space_id: string | null;
  object_id: string | null;
  result: "ok" | "denied" | "error" | string;
  detail: unknown;
}

export interface AuditLogFilter {
  limit?: number;
  beforeTs?: number | null;
  beforeId?: string | null;
  actionPrefix?: string | null;
  result?: string | null;
}

export async function listAuditLog(
  filter: AuditLogFilter = {}
): Promise<AuditLogEntry[]> {
  if (isTauriRuntime()) {
    return await invoke<AuditLogEntry[]>("list_audit_log_cmd", {
      limit: filter.limit ?? 100,
      beforeTs: filter.beforeTs ?? null,
      beforeId: filter.beforeId ?? null,
      actionPrefix: filter.actionPrefix ?? null,
      resultFilter: filter.result ?? null,
    });
  }
  return [];
}

export async function exportAuditLog(
  format: "json" | "csv",
  filter: Pick<AuditLogFilter, "actionPrefix" | "result"> = {}
): Promise<string> {
  if (isTauriRuntime()) {
    return await invoke<string>("export_audit_log_cmd", {
      format,
      actionPrefix: filter.actionPrefix ?? null,
      resultFilter: filter.result ?? null,
    });
  }
  return format === "json"
    ? "[]"
    : "id,ts,actor_kind,actor_id,actor_name,action,space_id,object_id,result,detail_json\n";
}

export async function clearAuditLog(): Promise<void> {
  if (isTauriRuntime()) {
    await invoke("clear_audit_log_cmd");
  }
}

// ---------------------------------------------------------------------------
// Local HTTP API & Interactive Pairing
// ---------------------------------------------------------------------------

export interface PendingPairingView {
  id: string;
  app_name: string;
  code: string;
  created_at: number;
  expires_at: number;
  status: "pending" | "approved" | "rejected" | string;
}

export interface LocalApiStatus {
  enabled: boolean;
  port: number;
  address: string;
  pending_pairings: PendingPairingView[];
}

export interface ApprovePairingInput {
  request_id: string;
  allowed_space_ids: string[];
  access: "read" | "read_write";
  expires_in_days: number | null;
}

let previewLocalApiEnabled = false;
let previewLocalApiPort = 31019;

export async function getLocalApiStatus(): Promise<LocalApiStatus> {
  if (isTauriRuntime()) {
    return await invoke<LocalApiStatus>("get_local_api_status_cmd");
  }
  return {
    enabled: previewLocalApiEnabled,
    port: previewLocalApiPort,
    address: `127.0.0.1:${previewLocalApiPort}`,
    pending_pairings: [],
  };
}

export async function getDbDataVersion(): Promise<number | null> {
  if (!isTauriRuntime()) return null;
  return await invoke<number>("get_db_data_version_cmd");
}

export interface UpdateCheckResult {
  available: boolean;
  current_version: string;
  latest_version: string | null;
  release_url: string | null;
  last_checked_at: number | null;
  from_cache: boolean;
}

export async function checkForUpdate(force = false): Promise<UpdateCheckResult | null> {
  if (!isTauriRuntime()) return null;
  return await invoke<UpdateCheckResult>("check_for_update_cmd", { force });
}

export async function openReleasePage(url: string): Promise<void> {
  if (!isTauriRuntime()) return;
  await invoke("open_release_page_cmd", { url });
}

export async function setLocalApiEnabled(
  enabled: boolean,
  port?: number
): Promise<LocalApiStatus> {
  if (isTauriRuntime()) {
    return await invoke<LocalApiStatus>("set_local_api_enabled_cmd", {
      enabled,
      port: port ?? null,
    });
  }
  previewLocalApiEnabled = enabled;
  if (port) previewLocalApiPort = port;
  return getLocalApiStatus();
}

export async function approvePairing(
  input: ApprovePairingInput
): Promise<ApiKeyRecord> {
  if (isTauriRuntime()) {
    return await invoke<ApiKeyRecord>("approve_pairing_cmd", { input });
  }
  const created = await createApiKey({
    name: "Paired Agent",
    allowed_space_ids: input.allowed_space_ids,
    access: input.access,
    expires_in_days: input.expires_in_days,
  });
  return created.key;
}

export async function rejectPairing(requestId: string): Promise<void> {
  if (isTauriRuntime()) {
    await invoke("reject_pairing_cmd", { requestId });
  }
}

export async function listenPairingRequested(
  handler: (pairing: PendingPairingView) => void
): Promise<() => void> {
  if (!isTauriRuntime()) {
    return () => {};
  }
  const { listen } = await import("@tauri-apps/api/event");
  const unlisten = await listen<PendingPairingView>(
    "local-api-pairing-requested",
    (event) => handler(event.payload)
  );
  return unlisten;
}

export interface LocalApiDataChangedPayload {
  space_id: string;
  object_id: string;
}

export async function listenLocalApiDataChanged(
  handler: (payload: LocalApiDataChangedPayload) => void
): Promise<() => void> {
  if (!isTauriRuntime()) {
    return () => {};
  }
  const { listen } = await import("@tauri-apps/api/event");
  const unlisten = await listen<LocalApiDataChangedPayload>(
    "local-api-data-changed",
    (event) => handler(event.payload)
  );
  return unlisten;
}

// ---------------------------------------------------------------------------
// One-click Desktop Agent MCP Connectors
// ---------------------------------------------------------------------------

export interface AgentIntegrationStatus {
  id:
    | "antigravity"
    | "opencode"
    | "claude_desktop"
    | "claude_code"
    | "chatgpt"
    | "codex"
    | "cursor"
    | string;
  name: string;
  config_path: string;
  config_exists: boolean;
  installed: boolean;
  connected: boolean;
  supports_auto_connect: boolean;
  download_url: string;
  cli_command: string;
}

export interface ConnectAgentInput {
  agent_id: string;
  allowed_space_ids: string[];
  access: "read" | "read_write";
  expires_in_days: number | null;
}

export interface ConnectAgentResult {
  agent: AgentIntegrationStatus;
  key: ApiKeyRecord;
}

const PREVIEW_AGENTS: AgentIntegrationStatus[] = [
  {
    id: "antigravity",
    name: "Antigravity",
    config_path: "~/.gemini/antigravity/mcp_config.json",
    config_exists: true,
    installed: true,
    connected: false,
    supports_auto_connect: true,
    download_url: "https://antigravity.google",
    cli_command: "karsabase-cli",
  },
  {
    id: "opencode",
    name: "OpenCode",
    config_path: "~/.config/opencode/opencode.json",
    config_exists: true,
    installed: true,
    connected: false,
    supports_auto_connect: true,
    download_url: "https://opencode.ai",
    cli_command: "karsabase-cli",
  },
  {
    id: "claude_desktop",
    name: "Claude Desktop",
    config_path: "%APPDATA%\\Claude\\claude_desktop_config.json",
    config_exists: false,
    installed: false,
    connected: false,
    supports_auto_connect: true,
    download_url: "https://claude.ai/download",
    cli_command: "karsabase-cli",
  },
  {
    id: "claude_code",
    name: "Claude Code",
    config_path: "~/.claude.json",
    config_exists: false,
    installed: false,
    connected: false,
    supports_auto_connect: true,
    download_url: "https://docs.anthropic.com/en/docs/claude-code",
    cli_command: "karsabase-cli",
  },
  {
    id: "chatgpt",
    name: "ChatGPT",
    config_path: "~/.config/chatgpt",
    config_exists: false,
    installed: false,
    connected: false,
    supports_auto_connect: false,
    download_url: "https://chatgpt.com/download",
    cli_command: "karsabase-cli",
  },
  {
    id: "codex",
    name: "Codex",
    config_path: "~/.codex/config.toml",
    config_exists: false,
    installed: false,
    connected: false,
    supports_auto_connect: false,
    download_url: "https://openai.com/codex",
    cli_command: "karsabase-cli",
  },
  {
    id: "cursor",
    name: "Cursor",
    config_path: "~/.cursor/mcp.json",
    config_exists: false,
    installed: false,
    connected: false,
    supports_auto_connect: true,
    download_url: "https://cursor.com",
    cli_command: "karsabase-cli",
  },
];

export async function listAgentIntegrations(): Promise<AgentIntegrationStatus[]> {
  if (isTauriRuntime()) {
    return await invoke<AgentIntegrationStatus[]>("list_agent_integrations_cmd");
  }
  return PREVIEW_AGENTS.map((a) => ({ ...a }));
}

export async function connectAgent(
  input: ConnectAgentInput
): Promise<ConnectAgentResult> {
  if (isTauriRuntime()) {
    return await invoke<ConnectAgentResult>("connect_agent_cmd", { input });
  }
  const target = PREVIEW_AGENTS.find((a) => a.id === input.agent_id);
  if (!target) throw new Error("Unsupported agent");
  const created = await createApiKey({
    name: target.name,
    allowed_space_ids: input.allowed_space_ids,
    access: input.access,
    expires_in_days: input.expires_in_days,
  });
  target.connected = true;
  target.config_exists = true;
  return { agent: { ...target }, key: created.key };
}

export async function disconnectAgent(
  agentId: string
): Promise<AgentIntegrationStatus> {
  if (isTauriRuntime()) {
    return await invoke<AgentIntegrationStatus>("disconnect_agent_cmd", {
      agentId,
    });
  }
  const target = PREVIEW_AGENTS.find((a) => a.id === agentId);
  if (!target) throw new Error("Unsupported agent");
  target.connected = false;
  return { ...target };
}
