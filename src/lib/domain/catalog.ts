import type { BlockTypeMeta, PropertyDataType } from "./types";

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
  {
    id: "image",
    label: "Image",
    shortcut: "Img",
    description: "Embed a local image (PNG, JPG, GIF, WebP)",
  },
];

export function typeColorForKey(key: string | undefined): string {
  switch ((key ?? "").toLowerCase()) {
    case "brief":
      return "#fbbf24"; // amber
    case "board":
      return "#2dd4bf"; // teal
    case "spec":
      return "#60a5fa"; // blue
    case "task":
      return "#4ade80"; // green
    case "decision":
      return "#a78bfa"; // violet
    case "page":
      return "#60a5fa"; // blue (legacy)
    case "note":
      return "#fbbf24"; // amber (legacy)
    case "bookmark":
      return "#f87171"; // coral red (legacy)
    default:
      return "#a78bfa"; // violet
  }
}

export function spaceInitial(name: string | undefined): string {
  const trimmed = (name ?? "").trim();
  return trimmed ? trimmed.charAt(0).toUpperCase() : "S";
}

export const SORT_UPDATED_AT_KEY = "__updated_at__";

export const SORT_TITLE_KEY = "__title__";
