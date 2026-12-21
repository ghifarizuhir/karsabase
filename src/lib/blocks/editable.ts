// Pure block-editor model helpers: editable block shape, (de)serialization,
// slash/mention trigger detection, and placeholders.

import { parseCodeProps } from "$lib/codeHighlight";
import { BLOCK_TYPE_META } from "$lib/domain/catalog";
import {
  parseBlockProps,
  parseBlockSpans,
  parseTableProps,
} from "$lib/domain/markdown";
import type {
  Block,
  BlockInput,
  BlockType,
  ContentSpan,
  MentionSpan,
} from "$lib/domain/types";

export interface EditableBlock {
  id: string;
  block_type: BlockType;
  text: string;
  mentions: MentionSpan[];
  checked: boolean;
  language: string;
  isTerminal: boolean;
  codeTitle: string;
  headers: string[];
  rows: string[][];
  imageAttachmentId: string;
  imageSrc: string;
  imageAlt: string;
  imageFileName: string;
}

export interface TriggerState {
  blockIndex: number;
  kind: "slash" | "mention";
  query: string;
  startOffset: number;
  endOffset: number;
}

export interface TriggerMatch {
  kind: "slash" | "mention";
  query: string;
  startOffset: number;
  endOffset: number;
}

const VALID_BLOCK_TYPES = new Set<string>(BLOCK_TYPE_META.map((m) => m.id));

export function makeBlockId(): string {
  if (typeof crypto !== "undefined" && "randomUUID" in crypto) {
    return `blk-${crypto.randomUUID()}`;
  }
  return `blk-${Math.random().toString(36).slice(2, 10)}`;
}

export function toEditableBlock(b: Block): EditableBlock {
  const spans = parseBlockSpans(b.content_json);
  const props = parseBlockProps(b.props_json);
  let text = "";
  const mentions: MentionSpan[] = [];

  for (const span of spans) {
    if ("type" in span && span.type === "mention") {
      mentions.push({ ...span });
    } else if ("text" in span) {
      text += span.text;
    }
  }

  const blockType: BlockType = VALID_BLOCK_TYPES.has(b.block_type)
    ? (b.block_type as BlockType)
    : "paragraph";

  const tableData =
    blockType === "table" ? parseTableProps(props) : { headers: [], rows: [] };
  const codeProps = parseCodeProps(props);

  return {
    id: b.id,
    block_type: blockType,
    text,
    mentions,
    checked: props.checked === true,
    language: codeProps.language,
    isTerminal: codeProps.isTerminal,
    codeTitle: codeProps.title,
    headers: tableData.headers,
    rows: tableData.rows,
    imageAttachmentId:
      typeof props.attachmentId === "string" ? props.attachmentId : "",
    imageSrc: typeof props.src === "string" ? props.src : "",
    imageAlt: typeof props.alt === "string" ? props.alt : "",
    imageFileName: typeof props.fileName === "string" ? props.fileName : "",
  };
}

export function createEmptyBlock(blockType: BlockType = "paragraph"): EditableBlock {
  if (blockType === "table") {
    return {
      id: makeBlockId(),
      block_type: "table",
      text: "",
      mentions: [],
      checked: false,
      language: "",
      isTerminal: false,
      codeTitle: "",
      headers: ["Column 1", "Column 2", "Column 3"],
      rows: [
        ["", "", ""],
        ["", "", ""],
      ],
      imageAttachmentId: "",
      imageSrc: "",
      imageAlt: "",
      imageFileName: "",
    };
  }
  return {
    id: makeBlockId(),
    block_type: blockType,
    text: "",
    mentions: [],
    checked: false,
    language: "",
    isTerminal: false,
    codeTitle: "",
    headers: [],
    rows: [],
    imageAttachmentId: "",
    imageSrc: "",
    imageAlt: "",
    imageFileName: "",
  };
}

/** Initial snapshot of blocks for a keyed editor instance. */
export function initBlocks(initialBlocks: Block[] | null | undefined): EditableBlock[] {
  if (!initialBlocks || initialBlocks.length === 0) {
    return [createEmptyBlock("paragraph")];
  }
  return initialBlocks.map(toEditableBlock);
}

export function serializeBlocks(blocks: EditableBlock[]): BlockInput[] {
  return blocks.map((b) => {
    if (b.block_type === "table") {
      return {
        id: b.id,
        parent_block_id: null,
        block_type: "table",
        content_json: "[]",
        props_json: JSON.stringify({
          headers: b.headers,
          rows: b.rows,
        }),
      };
    }

    const spans: ContentSpan[] = [];
    if (b.text.length > 0) {
      spans.push({ text: b.text });
    }
    for (const m of b.mentions) {
      spans.push({
        type: "mention",
        object_id: m.object_id,
        label: m.label,
      });
    }

    const propsObj: Record<string, unknown> = {};
    if (b.block_type === "todo") {
      propsObj.checked = b.checked;
    } else if (b.block_type === "code") {
      if (b.language) propsObj.language = b.language;
      if (b.isTerminal) propsObj.variant = "terminal";
      if (b.codeTitle) propsObj.title = b.codeTitle;
    } else if (b.block_type === "image") {
      if (b.imageAttachmentId) propsObj.attachmentId = b.imageAttachmentId;
      const src = b.imageSrc || (b.imageAttachmentId ? `attachment://${b.imageAttachmentId}` : "");
      if (src) propsObj.src = src;
      if (b.imageAlt || b.text) propsObj.alt = b.text || b.imageAlt;
      if (b.imageFileName) propsObj.fileName = b.imageFileName;
    }

    return {
      id: b.id,
      parent_block_id: null,
      block_type: b.block_type,
      content_json: JSON.stringify(spans),
      props_json: JSON.stringify(propsObj),
    };
  });
}

/**
 * Detects a `/` (slash) or `@` (mention) trigger ending at `caret`.
 * The symbol must be at the start of the line or after whitespace.
 */
export function detectTriggerInValue(value: string, caret: number): TriggerMatch | null {
  const before = value.slice(0, caret);
  const match = before.match(/(?:^|\s)([/@])([^\s/@]*)$/);
  if (!match) return null;
  const symbol = match[1];
  const query = match[2] ?? "";
  return {
    kind: symbol === "/" ? "slash" : "mention",
    query,
    startOffset: caret - query.length - 1,
    endOffset: caret,
  };
}

export function stripTriggerText(
  text: string,
  trig: { startOffset: number; endOffset: number }
): string {
  return text.slice(0, trig.startOffset) + text.slice(trig.endOffset);
}

/** 1-based number of a numbered list item based on consecutive siblings above it. */
export function getNumberedIndex(blocks: EditableBlock[], index: number): number {
  let n = 1;
  for (let i = index - 1; i >= 0; i--) {
    if (blocks[i]?.block_type === "numbered_list") {
      n++;
    } else {
      break;
    }
  }
  return n;
}

export function placeholderFor(blockType: BlockType, index: number): string {
  switch (blockType) {
    case "heading_1":
      return "Heading 1";
    case "heading_2":
      return "Heading 2";
    case "heading_3":
      return "Heading 3";
    case "todo":
      return "To-do item...";
    case "bullet_list":
    case "numbered_list":
      return "List item...";
    case "quote":
      return "Quote...";
    case "code":
      return "Write code (Ctrl+Enter for next block)...";
    default:
      return index === 0
        ? "Type '/' for commands, '@' to link an object..."
        : "Write something, or '/' for commands...";
  }
}
