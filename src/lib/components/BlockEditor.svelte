<script lang="ts">
  import { onDestroy, onMount, tick } from "svelte";
  import Icon from "./Icon.svelte";
  import CodeBlock from "./CodeBlock.svelte";
  import ImageBlock from "./ImageBlock.svelte";
  import MermaidBlock from "./MermaidBlock.svelte";
  import SlashMenu, { type SlashMenuItem } from "./SlashMenu.svelte";
  import MentionMenu from "./MentionMenu.svelte";
  import type { HeadingOutlineItem } from "./HeadingOutline.svelte";
  import {
    normalizeCodeLanguage,
    parseCodeProps,
    type CodeProps,
  } from "$lib/codeHighlight";
  import { DEFAULT_MERMAID_STARTER } from "$lib/mermaid";
  import {
    BLOCK_TYPE_META,
    attachFile,
    attachImageBytes,
    hasInlineMarkdown,
    isImageFileName,
    parseBlockProps,
    parseBlockSpans,
    parseInlineMarkdown,
    parseTableProps,
    pickNativeImageFile,
    type Block,
    type BlockInput,
    type BlockType,
    type ContentSpan,
    type MentionSpan,
    type ObjectSummary,
  } from "$lib/workspace";

  interface Props {
    objectId: string;
    initialBlocks: Block[];
    allObjects: ObjectSummary[];
    fileDropActive?: boolean;
    onSaveBlocks: (blocks: BlockInput[]) => Promise<void>;
    onNavigateObject: (objectId: string) => void;
    onHeadingsChange?: (headings: HeadingOutlineItem[]) => void;
  }

  interface EditableBlock {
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

  interface TriggerState {
    blockIndex: number;
    kind: "slash" | "mention";
    query: string;
    startOffset: number;
    endOffset: number;
  }

  let {
    objectId,
    initialBlocks,
    allObjects,
    fileDropActive = false,
    onSaveBlocks,
    onNavigateObject,
    onHeadingsChange,
  }: Props = $props();

  const VALID_BLOCK_TYPES = new Set<string>(BLOCK_TYPE_META.map((m) => m.id));

  function makeBlockId(): string {
    if (typeof crypto !== "undefined" && "randomUUID" in crypto) {
      return `blk-${crypto.randomUUID()}`;
    }
    return `blk-${Math.random().toString(36).slice(2, 10)}`;
  }

  function toEditableBlock(b: Block): EditableBlock {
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

  function createEmptyBlock(blockType: BlockType = "paragraph"): EditableBlock {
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

  // Initial snapshot of blocks for this keyed editor instance
  let blocks = $state<EditableBlock[]>(initBlocks());
  let trigger = $state<TriggerState | null>(null);
  let menuIndex = $state(0);
  let draggedIndex = $state<number | null>(null);
  let dropTargetIdx = $state<number | null>(null);
  let pointerDrag = $state<{
    fromIdx: number;
    blockId: string;
    startY: number;
    offsetY: number;
    active: boolean;
    midpoints: number[];
    startScrollTop: number;
    lastClientY: number;
  } | null>(null);
  let autoScrollRaf: number | null = null;
  let dragScrollEl: HTMLElement | null = null;
  let editorEl: HTMLElement | null = null;
  let dragDepth = 0;
  let localFileDropActive = $state(false);
  let isFileDropShowing = $derived(fileDropActive || localFileDropActive);

  function hasDraggedFiles(e: DragEvent): boolean {
    const dt = e.dataTransfer;
    if (!dt) return false;
    return Array.from(dt.types ?? []).includes("Files");
  }

  function handleFileDragEnter(e: DragEvent) {
    if (!hasDraggedFiles(e)) return;
    e.preventDefault();
    dragDepth += 1;
    localFileDropActive = true;
  }

  function handleFileDragOver(e: DragEvent) {
    if (!hasDraggedFiles(e)) return;
    e.preventDefault();
    if (e.dataTransfer) {
      e.dataTransfer.dropEffect = "copy";
    }
    localFileDropActive = true;
  }

  function handleFileDragLeave(e: DragEvent) {
    if (!hasDraggedFiles(e)) return;
    dragDepth = Math.max(0, dragDepth - 1);
    if (dragDepth === 0) {
      localFileDropActive = false;
    }
  }

  async function handleFileDrop(e: DragEvent) {
    if (!hasDraggedFiles(e)) return;
    e.preventDefault();
    dragDepth = 0;
    localFileDropActive = false;
    const files = Array.from(e.dataTransfer?.files ?? []).filter(
      (f) => f.type.startsWith("image/") || isImageFileName(f.name)
    );
    if (files.length === 0) return;
    const inserted: Array<{ attachmentId: string; alt: string; fileName: string }> = [];
    for (const file of files) {
      const ext = file.type.split("/")[1]?.replace("jpeg", "jpg") || "png";
      const fileName =
        file.name && isImageFileName(file.name)
          ? file.name
          : `dropped-image-${Date.now()}.${ext}`;
      const buf = new Uint8Array(await file.arrayBuffer());
      const rec = await attachImageBytes(objectId, fileName, buf);
      inserted.push({
        attachmentId: rec.id,
        alt: rec.file_name.replace(/\.[^.]+$/, ""),
        fileName: rec.file_name,
      });
    }
    insertImageBlocks(inserted);
  }
  let suppressNextClickId: string | null = null;
  let focusedBlockId = $state<string | null>(null);
  let focusedCellKey = $state<string | null>(null);
  let openBlockMenuId = $state<string | null>(null);

  let rowRefs: Record<string, HTMLElement | null> = {};
  let textareaRefs: Record<string, HTMLTextAreaElement | null> = {};
  let codeRefs: Record<string, { focus: (toEnd?: boolean) => Promise<void> } | null> = {};
  let cellRefs: Record<string, HTMLTextAreaElement | null> = {};
  let saveTimer: ReturnType<typeof setTimeout> | null = null;
  let dirty = false;

  const SLASH_ITEMS: SlashMenuItem[] = BLOCK_TYPE_META.flatMap<SlashMenuItem>((meta) => {
    if (meta.id === "code") {
      return [
        {
          ...meta,
          key: "code-editor",
          description: "Syntax-highlighted code block",
        },
        {
          id: "code",
          key: "code-terminal",
          label: "Terminal",
          shortcut: ">_",
          description: "Shell command console window",
          codePreset: {
            isTerminal: true,
            language: "bash",
          },
        },
        {
          id: "code",
          key: "code-diff",
          label: "Diff",
          shortcut: "±",
          description: "Added/removed code changes",
          codePreset: {
            language: "diff",
          },
        },
        {
          id: "code",
          key: "code-mermaid",
          label: "Mermaid Diagram",
          shortcut: "◇",
          description: "Flowchart, sequence, ER, gantt & more",
          codePreset: {
            language: "mermaid",
          },
        },
      ];
    }
    return [{ ...meta, key: meta.id }];
  });

  function initBlocks(): EditableBlock[] {
    if (!initialBlocks || initialBlocks.length === 0) {
      return [createEmptyBlock("paragraph")];
    }
    return initialBlocks.map(toEditableBlock);
  }

  let filteredSlashItems = $derived.by(() => {
    if (!trigger || trigger.kind !== "slash") return [];
    const q = trigger.query.trim().toLowerCase();
    if (!q) return SLASH_ITEMS;
    return SLASH_ITEMS.filter(
      (item) =>
        item.label.toLowerCase().includes(q) ||
        item.id.toLowerCase().includes(q) ||
        item.description.toLowerCase().includes(q) ||
        item.shortcut.toLowerCase().includes(q)
    );
  });

  let filteredMentionItems = $derived.by(() => {
    if (!trigger || trigger.kind !== "mention") return [];
    const q = trigger.query.trim().toLowerCase();
    return allObjects
      .filter((o) => o.id !== objectId)
      .filter((o) =>
        !q ? true : (o.title || "Untitled").toLowerCase().includes(q)
      )
      .slice(0, 12);
  });

  function serializeBlocks(): BlockInput[] {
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

  export async function flush() {
    if (saveTimer) {
      clearTimeout(saveTimer);
      saveTimer = null;
    }
    if (!dirty) return;
    dirty = false;
    await onSaveBlocks(serializeBlocks());
  }

  export function isDirty(): boolean {
    return dirty;
  }

  export function discardPending(): void {
    if (saveTimer) {
      clearTimeout(saveTimer);
      saveTimer = null;
    }
    dirty = false;
  }

  let headings = $derived.by((): HeadingOutlineItem[] => {
    const items: HeadingOutlineItem[] = [];
    for (const b of blocks) {
      if (b.block_type === "heading_1" || b.block_type === "heading_2" || b.block_type === "heading_3") {
        const text = b.text.trim();
        if (!text) continue;
        const level: 1 | 2 | 3 =
          b.block_type === "heading_1" ? 1 : b.block_type === "heading_2" ? 2 : 3;
        items.push({ id: b.id, level, text });
      }
    }
    return items;
  });

  $effect(() => {
    onHeadingsChange?.(headings);
  });

  export function getBlockElement(blockId: string): HTMLElement | null {
    return rowRefs[blockId] ?? null;
  }

  export function scrollToBlock(blockId: string): void {
    const el = rowRefs[blockId];
    if (!el) return;
    el.scrollIntoView({ behavior: "smooth", block: "start" });
    el.classList.remove("outline-flash");
    void el.offsetWidth;
    el.classList.add("outline-flash");
    setTimeout(() => {
      el.classList.remove("outline-flash");
    }, 900);
  }

  export function insertImageBlocks(
    items: Array<{ attachmentId: string; alt: string; fileName: string }>
  ): void {
    if (items.length === 0) return;
    const focusedIdx = focusedBlockId
      ? blocks.findIndex((b) => b.id === focusedBlockId)
      : -1;
    let insertAt = focusedIdx >= 0 ? focusedIdx + 1 : blocks.length;
    if (
      focusedIdx >= 0 &&
      blocks[focusedIdx].block_type === "paragraph" &&
      !blocks[focusedIdx].text.trim() &&
      blocks[focusedIdx].mentions.length === 0
    ) {
      blocks.splice(focusedIdx, 1);
      insertAt = focusedIdx;
    }
    const newBlocks = items.map((item) => {
      const blk = createEmptyBlock("image");
      blk.text = item.alt;
      blk.imageAttachmentId = item.attachmentId;
      blk.imageSrc = `attachment://${item.attachmentId}`;
      blk.imageAlt = item.alt;
      blk.imageFileName = item.fileName;
      return blk;
    });
    blocks.splice(insertAt, 0, ...newBlocks);
    if (insertAt + newBlocks.length === blocks.length) {
      blocks.push(createEmptyBlock("paragraph"));
    }
    commitSaveNow();
  }

  async function replaceImageAt(index: number): Promise<void> {
    const block = blocks[index];
    if (!block) return;
    const path = await pickNativeImageFile();
    if (!path) return;
    const rec = await attachFile(objectId, path);
    block.block_type = "image";
    block.imageAttachmentId = rec.id;
    block.imageSrc = `attachment://${rec.id}`;
    block.imageFileName = rec.file_name;
    block.imageAlt = rec.file_name.replace(/\.[^.]+$/, "");
    if (!block.text.trim()) block.text = block.imageAlt;
    commitSaveNow();
  }

  async function handleEditorPaste(e: ClipboardEvent) {
    const items = e.clipboardData?.items;
    if (!items) return;
    const imageFiles: File[] = [];
    for (let i = 0; i < items.length; i++) {
      const item = items[i];
      if (item.kind === "file" && item.type.startsWith("image/")) {
        const f = item.getAsFile();
        if (f) imageFiles.push(f);
      }
    }
    if (imageFiles.length === 0) return;
    e.preventDefault();
    const inserted: Array<{ attachmentId: string; alt: string; fileName: string }> = [];
    for (const file of imageFiles) {
      const ext = file.type.split("/")[1]?.replace("jpeg", "jpg") || "png";
      const fileName =
        file.name && /\.(png|jpe?g|gif|webp)$/i.test(file.name)
          ? file.name
          : `pasted-image-${Date.now()}.${ext}`;
      const buf = new Uint8Array(await file.arrayBuffer());
      const rec = await attachImageBytes(objectId, fileName, buf);
      inserted.push({
        attachmentId: rec.id,
        alt: rec.file_name.replace(/\.[^.]+$/, ""),
        fileName: rec.file_name,
      });
    }
    insertImageBlocks(inserted);
  }

  function scheduleSave() {
    dirty = true;
    if (saveTimer) clearTimeout(saveTimer);
    saveTimer = setTimeout(() => {
      saveTimer = null;
      dirty = false;
      void onSaveBlocks(serializeBlocks());
    }, 300);
  }

  function commitSaveNow() {
    if (saveTimer) {
      clearTimeout(saveTimer);
      saveTimer = null;
    }
    dirty = false;
    void onSaveBlocks(serializeBlocks());
  }

  function autoResize(el: HTMLTextAreaElement | null) {
    if (!el) return;
    el.style.height = "auto";
    el.style.height = `${el.scrollHeight}px`;
  }

  function resizeAll() {
    for (const b of blocks) {
      autoResize(textareaRefs[b.id] ?? null);
    }
  }

  onMount(() => {
    void tick().then(resizeAll);
  });

  onDestroy(() => {
    stopAutoScroll();
    if (saveTimer) {
      clearTimeout(saveTimer);
      saveTimer = null;
    }
    if (dirty) {
      dirty = false;
      void onSaveBlocks(serializeBlocks());
    }
  });

  function autosize(node: HTMLTextAreaElement, _val?: string) {
    const resize = () => {
      node.style.height = "auto";
      node.style.height = `${node.scrollHeight}px`;
    };
    resize();
    return {
      update(_nextVal?: string) {
        resize();
      },
    };
  }

  function getNumberedIndex(index: number): number {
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

  function cellKey(
    blockId: string,
    section: "h" | "r",
    rowIdx: number,
    colIdx: number
  ): string {
    return `${blockId}:${section}:${rowIdx}:${colIdx}`;
  }

  async function focusTableCell(
    blockId: string,
    section: "h" | "r",
    rowIdx: number,
    colIdx: number
  ) {
    const key = cellKey(blockId, section, rowIdx, colIdx);
    focusedCellKey = key;
    await tick();
    const el = cellRefs[key];
    if (!el) return;
    el.focus();
    const pos = el.value.length;
    el.setSelectionRange(pos, pos);
    autoResize(el);
  }

  function updateTableHeader(blockIdx: number, colIdx: number, value: string) {
    blocks[blockIdx].headers[colIdx] = value;
    scheduleSave();
  }

  function updateTableCell(
    blockIdx: number,
    rowIdx: number,
    colIdx: number,
    value: string
  ) {
    blocks[blockIdx].rows[rowIdx][colIdx] = value;
    scheduleSave();
  }

  async function addTableRow(blockIdx: number, focusCol?: number) {
    const block = blocks[blockIdx];
    if (!block) return;
    const colCount = Math.max(1, block.headers.length);
    block.rows.push(Array.from({ length: colCount }, () => ""));
    commitSaveNow();
    if (focusCol !== undefined) {
      await focusTableCell(block.id, "r", block.rows.length - 1, focusCol);
    }
  }

  function deleteTableRow(blockIdx: number, rowIdx: number) {
    const block = blocks[blockIdx];
    if (!block || block.rows.length <= 1) return;
    block.rows.splice(rowIdx, 1);
    commitSaveNow();
  }

  function addTableColumn(blockIdx: number) {
    const block = blocks[blockIdx];
    if (!block) return;
    block.headers.push(`Column ${block.headers.length + 1}`);
    for (const row of block.rows) {
      row.push("");
    }
    commitSaveNow();
  }

  function deleteTableColumn(blockIdx: number, colIdx: number) {
    const block = blocks[blockIdx];
    if (!block || block.headers.length <= 1) return;
    block.headers.splice(colIdx, 1);
    for (const row of block.rows) {
      row.splice(colIdx, 1);
    }
    commitSaveNow();
  }

  async function handleTableCellKeydown(
    blockIdx: number,
    section: "h" | "r",
    rowIdx: number,
    colIdx: number,
    e: KeyboardEvent
  ) {
    const block = blocks[blockIdx];
    if (!block) return;
    const colCount = block.headers.length;

    if (e.key === "Tab") {
      e.preventDefault();
      if (e.shiftKey) {
        if (section === "r") {
          if (colIdx > 0) {
            await focusTableCell(block.id, "r", rowIdx, colIdx - 1);
          } else if (rowIdx > 0) {
            await focusTableCell(block.id, "r", rowIdx - 1, colCount - 1);
          } else {
            await focusTableCell(block.id, "h", 0, colCount - 1);
          }
        } else if (colIdx > 0) {
          await focusTableCell(block.id, "h", 0, colIdx - 1);
        }
      } else {
        if (section === "h") {
          if (colIdx < colCount - 1) {
            await focusTableCell(block.id, "h", 0, colIdx + 1);
          } else {
            await focusTableCell(block.id, "r", 0, 0);
          }
        } else {
          if (colIdx < colCount - 1) {
            await focusTableCell(block.id, "r", rowIdx, colIdx + 1);
          } else if (rowIdx < block.rows.length - 1) {
            await focusTableCell(block.id, "r", rowIdx + 1, 0);
          } else {
            await addTableRow(blockIdx, 0);
          }
        }
      }
      return;
    }

    if (e.key === "Enter" && !e.shiftKey) {
      e.preventDefault();
      if (section === "h") {
        await focusTableCell(block.id, "r", 0, colIdx);
      } else if (rowIdx < block.rows.length - 1) {
        await focusTableCell(block.id, "r", rowIdx + 1, colIdx);
      } else {
        await addTableRow(blockIdx, colIdx);
      }
    } else if (e.key === "Escape") {
      (e.currentTarget as HTMLTextAreaElement).blur();
    }
  }

  function updateCodeProps(index: number, patch: Partial<CodeProps>) {
    const block = blocks[index];
    if (!block) return;
    if (patch.language !== undefined) block.language = patch.language;
    if (patch.isTerminal !== undefined) block.isTerminal = patch.isTerminal;
    if (patch.title !== undefined) block.codeTitle = patch.title;
    commitSaveNow();
  }

  async function focusBlock(index: number, toEnd = true) {
    const target = blocks[index];
    if (!target) return;
    if (target.block_type === "table") {
      await focusTableCell(target.id, "h", 0, 0);
      return;
    }
    if (target.block_type === "code") {
      focusedBlockId = target.id;
      await tick();
      await codeRefs[target.id]?.focus(toEnd);
      return;
    }
    focusedBlockId = target.id;
    await tick();
    const el = textareaRefs[target.id];
    if (!el) return;
    el.focus();
    const pos = toEnd ? el.value.length : 0;
    el.setSelectionRange(pos, pos);
    autoResize(el);
  }

  function detectTrigger(blockIndex: number, el: HTMLTextAreaElement) {
    const caret = el.selectionStart ?? el.value.length;
    const before = el.value.slice(0, caret);

    // Match `/` or `@` at start of line or after whitespace
    const match = before.match(/(?:^|\s)([/@])([^\s/@]*)$/);
    if (!match) {
      if (trigger?.blockIndex === blockIndex) {
        trigger = null;
      }
      return;
    }

    const symbol = match[1];
    const query = match[2] ?? "";
    const startOffset = caret - query.length - 1;
    const kind = symbol === "/" ? "slash" : "mention";

    if (
      !trigger ||
      trigger.blockIndex !== blockIndex ||
      trigger.kind !== kind ||
      trigger.query !== query
    ) {
      menuIndex = 0;
    }

    trigger = {
      blockIndex,
      kind,
      query,
      startOffset,
      endOffset: caret,
    };
  }

  function handleTextInput(index: number, e: Event) {
    const el = e.currentTarget as HTMLTextAreaElement;
    blocks[index].text = el.value;
    autoResize(el);
    if (blocks[index].block_type !== "code") {
      detectTrigger(index, el);
    }
    scheduleSave();
  }

  function stripTriggerText(block: EditableBlock, trig: TriggerState): string {
    return (
      block.text.slice(0, trig.startOffset) + block.text.slice(trig.endOffset)
    );
  }

  async function applySlashType(
    blockType: BlockType,
    codePreset?: Partial<CodeProps>
  ) {
    if (!trigger || trigger.kind !== "slash") return;
    const idx = trigger.blockIndex;
    const block = blocks[idx];
    if (!block) return;

    block.text = stripTriggerText(block, trigger).replace(/^\s+/, "");
    block.block_type = blockType;
    const caretPos = trigger.startOffset;
    trigger = null;

    if (blockType === "code") {
      block.isTerminal = codePreset?.isTerminal === true;
      if (codePreset?.language !== undefined) block.language = codePreset.language;
      if (codePreset?.title !== undefined) block.codeTitle = codePreset.title;
      if (
        normalizeCodeLanguage(block.language) === "mermaid" &&
        !block.text.trim()
      ) {
        block.text = DEFAULT_MERMAID_STARTER;
      }
    }

    if (blockType === "table") {
      block.text = "";
      block.mentions = [];
      if (block.headers.length === 0) {
        block.headers = ["Column 1", "Column 2", "Column 3"];
        block.rows = [
          ["", "", ""],
          ["", "", ""],
        ];
      }
      commitSaveNow();
      await focusTableCell(block.id, "h", 0, 0);
      return;
    }

    if (blockType === "image") {
      const path = await pickNativeImageFile();
      if (!path) {
        block.block_type = "paragraph";
        commitSaveNow();
        await focusBlock(idx, false);
        return;
      }
      const rec = await attachFile(objectId, path);
      block.text = rec.file_name.replace(/\.[^.]+$/, "");
      block.mentions = [];
      block.imageAttachmentId = rec.id;
      block.imageSrc = `attachment://${rec.id}`;
      block.imageAlt = block.text;
      block.imageFileName = rec.file_name;
      if (idx === blocks.length - 1) {
        blocks.push(createEmptyBlock("paragraph"));
      }
      commitSaveNow();
      return;
    }

    commitSaveNow();
    if (blockType === "divider") {
      // Automatically create a paragraph below a newly inserted divider
      const next = createEmptyBlock("paragraph");
      blocks.splice(idx + 1, 0, next);
      commitSaveNow();
      await focusBlock(idx + 1, false);
    } else if (blockType === "code") {
      focusedBlockId = block.id;
      await tick();
      await codeRefs[block.id]?.focus(true);
    } else {
      focusedBlockId = block.id;
      await tick();
      const el = textareaRefs[block.id];
      if (el) {
        el.focus();
        const safePos = Math.min(caretPos, el.value.length);
        el.setSelectionRange(safePos, safePos);
        autoResize(el);
      }
    }
  }

  async function applyMention(obj: ObjectSummary) {
    if (!trigger || trigger.kind !== "mention") return;
    const idx = trigger.blockIndex;
    const block = blocks[idx];
    if (!block) return;

    block.text = stripTriggerText(block, trigger);
    const alreadyLinked = block.mentions.some((m) => m.object_id === obj.id);
    if (!alreadyLinked) {
      block.mentions = [
        ...block.mentions,
        {
          type: "mention",
          object_id: obj.id,
          label: obj.title || "Untitled",
        },
      ];
    }
    const caretPos = trigger.startOffset;
    trigger = null;

    commitSaveNow();
    await tick();
    const el = textareaRefs[block.id];
    if (el) {
      el.focus();
      const safePos = Math.min(caretPos, el.value.length);
      el.setSelectionRange(safePos, safePos);
      autoResize(el);
    }
  }

  function removeMention(blockIndex: number, targetObjectId: string) {
    const block = blocks[blockIndex];
    if (!block) return;
    block.mentions = block.mentions.filter((m) => m.object_id !== targetObjectId);
    commitSaveNow();
  }

  function toggleTodo(blockIndex: number) {
    const block = blocks[blockIndex];
    if (!block) return;
    block.checked = !block.checked;
    commitSaveNow();
  }

  async function addBlockAfter(index: number, blockType: BlockType = "paragraph") {
    const next = createEmptyBlock(blockType);
    blocks.splice(index + 1, 0, next);
    commitSaveNow();
    await focusBlock(index + 1, false);
  }

  async function deleteBlockAt(index: number) {
    if (blocks.length <= 1) {
      blocks[0] = createEmptyBlock("paragraph");
      commitSaveNow();
      await focusBlock(0, false);
      return;
    }
    blocks.splice(index, 1);
    if (trigger?.blockIndex === index) trigger = null;
    commitSaveNow();
    const targetIdx = Math.max(0, index - 1);
    await focusBlock(targetIdx, true);
  }

  function moveBlock(fromIdx: number, toIdx: number) {
    if (
      fromIdx === toIdx ||
      fromIdx < 0 ||
      toIdx < 0 ||
      fromIdx >= blocks.length ||
      toIdx >= blocks.length
    ) {
      return;
    }
    const [moved] = blocks.splice(fromIdx, 1);
    blocks.splice(toIdx, 0, moved);
    trigger = null;
    commitSaveNow();
  }

  async function handleKeydown(index: number, e: KeyboardEvent) {
    const el = e.currentTarget as HTMLTextAreaElement;
    const block = blocks[index];
    if (!block) return;

    // Handle active slash / mention menu keyboard navigation
    if (trigger && trigger.blockIndex === index) {
      const count =
        trigger.kind === "slash"
          ? filteredSlashItems.length
          : filteredMentionItems.length;

      if (e.key === "ArrowDown") {
        e.preventDefault();
        if (count > 0) menuIndex = (menuIndex + 1) % count;
        return;
      }
      if (e.key === "ArrowUp") {
        e.preventDefault();
        if (count > 0) menuIndex = (menuIndex - 1 + count) % count;
        return;
      }
      if (e.key === "Escape") {
        e.preventDefault();
        trigger = null;
        return;
      }
      if ((e.key === "Enter" || e.key === "Tab") && count > 0) {
        e.preventDefault();
        if (trigger.kind === "slash") {
          const picked = filteredSlashItems[menuIndex];
          await applySlashType(picked.id, picked.codePreset);
        } else {
          await applyMention(filteredMentionItems[menuIndex]);
        }
        return;
      }
    }

    // Enter handling
    if (e.key === "Enter") {
      if (block.block_type === "code") {
        if (e.ctrlKey || e.metaKey) {
          e.preventDefault();
          await addBlockAfter(index, "paragraph");
        }
        return;
      }

      if (!e.shiftKey) {
        e.preventDefault();
        if (
          (block.block_type === "todo" ||
            block.block_type === "bullet_list" ||
            block.block_type === "numbered_list") &&
          block.text.trim() === "" &&
          block.mentions.length === 0
        ) {
          block.block_type = "paragraph";
          commitSaveNow();
          return;
        }
        const nextType: BlockType =
          block.block_type === "todo" ||
          block.block_type === "bullet_list" ||
          block.block_type === "numbered_list"
            ? block.block_type
            : "paragraph";
        await addBlockAfter(index, nextType);
        return;
      }
    }

    // Backspace on empty block
    if (
      e.key === "Backspace" &&
      block.text === "" &&
      block.mentions.length === 0
    ) {
      if (block.block_type !== "paragraph") {
        e.preventDefault();
        block.block_type = "paragraph";
        commitSaveNow();
        await focusBlock(index, false);
        return;
      }
      if (blocks.length > 1) {
        e.preventDefault();
        await deleteBlockAt(index);
        return;
      }
    }

    // ArrowUp / ArrowDown across blocks when caret is at boundary
    if (
      e.key === "ArrowUp" &&
      !e.shiftKey &&
      el.selectionStart === 0 &&
      el.selectionEnd === 0 &&
      index > 0
    ) {
      e.preventDefault();
      await focusBlock(index - 1, true);
      return;
    }

    if (
      e.key === "ArrowDown" &&
      !e.shiftKey &&
      el.selectionStart === el.value.length &&
      el.selectionEnd === el.value.length &&
      index < blocks.length - 1
    ) {
      e.preventDefault();
      await focusBlock(index + 1, false);
    }
  }

  function placeholderFor(blockType: BlockType, index: number): string {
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

  function stopAutoScroll() {
    if (autoScrollRaf !== null) {
      cancelAnimationFrame(autoScrollRaf);
      autoScrollRaf = null;
    }
    dragScrollEl = null;
  }

  function updateDragTarget(clientY: number) {
    if (!pointerDrag || !pointerDrag.active) return;
    const scrollDelta = dragScrollEl
      ? dragScrollEl.scrollTop - pointerDrag.startScrollTop
      : 0;
    pointerDrag.offsetY = clientY - pointerDrag.startY + scrollDelta;
    pointerDrag.lastClientY = clientY;

    let gap = blocks.length;
    for (let i = 0; i < pointerDrag.midpoints.length; i++) {
      if (clientY < pointerDrag.midpoints[i] - scrollDelta) {
        gap = i;
        break;
      }
    }
    dropTargetIdx = gap;
  }

  function autoScrollTick() {
    if (!pointerDrag?.active || !dragScrollEl) {
      autoScrollRaf = null;
      return;
    }
    const rect = dragScrollEl.getBoundingClientRect();
    const edge = 56;
    const y = pointerDrag.lastClientY;
    let delta = 0;
    if (y < rect.top + edge) {
      const intensity = Math.min(1, (rect.top + edge - y) / edge);
      delta = -Math.ceil(intensity * 10);
    } else if (y > rect.bottom - edge) {
      const intensity = Math.min(1, (y - (rect.bottom - edge)) / edge);
      delta = Math.ceil(intensity * 10);
    }

    if (delta !== 0) {
      const prev = dragScrollEl.scrollTop;
      dragScrollEl.scrollTop = prev + delta;
      if (dragScrollEl.scrollTop !== prev) {
        updateDragTarget(y);
      }
    }
    autoScrollRaf = requestAnimationFrame(autoScrollTick);
  }

  function handleGripPointerDown(index: number, blockId: string, e: PointerEvent) {
    if (e.button !== 0) return;
    e.preventDefault();
    e.stopPropagation();
    stopAutoScroll();
    pointerDrag = {
      fromIdx: index,
      blockId,
      startY: e.clientY,
      offsetY: 0,
      active: false,
      midpoints: [],
      startScrollTop: 0,
      lastClientY: e.clientY,
    };
    dropTargetIdx = null;
  }

  function handleWindowPointerMove(e: PointerEvent) {
    if (!pointerDrag) return;
    const dy = e.clientY - pointerDrag.startY;
    if (!pointerDrag.active) {
      if (Math.abs(dy) < 5) return;
      const midpoints = blocks.map((b) => {
        const el = rowRefs[b.id];
        if (!el) return 0;
        const rect = el.getBoundingClientRect();
        return rect.top + rect.height / 2;
      });
      dragScrollEl = editorEl?.closest(".editor-scroll") as HTMLElement | null;
      pointerDrag = {
        ...pointerDrag,
        active: true,
        offsetY: dy,
        midpoints,
        startScrollTop: dragScrollEl?.scrollTop ?? 0,
        lastClientY: e.clientY,
      };
      openBlockMenuId = null;
      draggedIndex = pointerDrag.fromIdx;
      if (dragScrollEl && autoScrollRaf === null) {
        autoScrollRaf = requestAnimationFrame(autoScrollTick);
      }
    }
    updateDragTarget(e.clientY);
  }

  function handleWindowPointerUp() {
    stopAutoScroll();
    if (!pointerDrag) return;
    if (pointerDrag.active) {
      suppressNextClickId = pointerDrag.blockId;
      const fromIdx = pointerDrag.fromIdx;
      const gap = dropTargetIdx;
      if (gap !== null) {
        const toIdx = fromIdx < gap ? gap - 1 : gap;
        if (toIdx !== fromIdx && toIdx >= 0 && toIdx < blocks.length) {
          moveBlock(fromIdx, toIdx);
        }
      }
    }
    pointerDrag = null;
    draggedIndex = null;
    dropTargetIdx = null;
  }

  function isValidDropGap(gap: number | null, dragIdx: number | null): boolean {
    return (
      gap !== null &&
      dragIdx !== null &&
      gap !== dragIdx &&
      gap !== dragIdx + 1
    );
  }

  function handleWindowClick() {
    if (openBlockMenuId !== null) {
      openBlockMenuId = null;
    }
  }
</script>

<svelte:window
  onclick={handleWindowClick}
  onpointermove={handleWindowPointerMove}
  onpointerup={handleWindowPointerUp}
  onpointercancel={handleWindowPointerUp}
/>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div
  bind:this={editorEl}
  class="block-editor"
  class:is-reordering={pointerDrag?.active}
  class:is-file-drop={isFileDropShowing}
  onpaste={(e) => void handleEditorPaste(e)}
  ondragenter={handleFileDragEnter}
  ondragover={handleFileDragOver}
  ondragleave={handleFileDragLeave}
  ondrop={(e) => void handleFileDrop(e)}
>
  {#if isFileDropShowing}
    <div class="file-drop-overlay" aria-hidden="true">
      <span>Drop image to embed in this page</span>
    </div>
  {/if}
  {#each blocks as block, idx (block.id)}
    {@const validGap = isValidDropGap(dropTargetIdx, draggedIndex)}
    {@const isDropBefore = validGap && dropTargetIdx === idx}
    {@const isDropAfter =
      validGap && idx === blocks.length - 1 && dropTargetIdx === blocks.length}
    {@const nudgeUp =
      validGap &&
      draggedIndex !== idx &&
      dropTargetIdx !== null &&
      idx === dropTargetIdx - 1}
    {@const nudgeDown =
      validGap &&
      draggedIndex !== idx &&
      dropTargetIdx !== null &&
      idx === dropTargetIdx}
    <div
      bind:this={rowRefs[block.id]}
      class="block-row"
      class:dragging={draggedIndex === idx}
      class:drop-before={isDropBefore}
      class:drop-after={isDropAfter}
      class:nudge-up={nudgeUp}
      class:nudge-down={nudgeDown}
      style={draggedIndex === idx && pointerDrag?.active
        ? `transform: translate3d(0, ${pointerDrag.offsetY}px, 0);`
        : undefined}
      role="listitem"
    >
      <div
        class="block-gutter"
        class:menu-open={openBlockMenuId === block.id}
        class:heading-gutter={block.block_type === "heading_1" || block.block_type === "heading_2" || block.block_type === "heading_3"}
        class:code-gutter={block.block_type === "code"}
      >
        <button
          type="button"
          class="gutter-btn"
          title="Add block below"
          onclick={(e) => {
            e.stopPropagation();
            openBlockMenuId = null;
            void addBlockAfter(idx, "paragraph");
          }}
        >
          <Icon name="plus" size={14} />
        </button>
        <button
          type="button"
          class="gutter-btn drag-handle"
          class:active={openBlockMenuId === block.id || draggedIndex === idx}
          title="Drag to reorder or click for options"
          onpointerdown={(e) => handleGripPointerDown(idx, block.id, e)}
          onclick={(e) => {
            e.stopPropagation();
            if (suppressNextClickId === block.id) {
              suppressNextClickId = null;
              return;
            }
            openBlockMenuId = openBlockMenuId === block.id ? null : block.id;
          }}
        >
          <Icon name="grip" size={15} />
        </button>

        {#if openBlockMenuId === block.id}
          <!-- svelte-ignore a11y_click_events_have_key_events -->
          <!-- svelte-ignore a11y_no_static_element_interactions -->
          <div class="block-action-menu" onclick={(e) => e.stopPropagation()}>
            <button
              type="button"
              class="block-menu-item"
              disabled={idx === 0}
              onclick={() => {
                openBlockMenuId = null;
                moveBlock(idx, idx - 1);
              }}
            >
              <Icon name="arrow-up" size={14} />
              <span>Move up</span>
            </button>
            <button
              type="button"
              class="block-menu-item"
              disabled={idx >= blocks.length - 1}
              onclick={() => {
                openBlockMenuId = null;
                moveBlock(idx, idx + 1);
              }}
            >
              <Icon name="arrow-down" size={14} />
              <span>Move down</span>
            </button>
            <div class="block-menu-divider"></div>
            <button
              type="button"
              class="block-menu-item danger"
              onclick={() => {
                openBlockMenuId = null;
                void deleteBlockAt(idx);
              }}
            >
              <Icon name="trash" size={14} />
              <span>Delete</span>
            </button>
          </div>
        {/if}
      </div>

      <div class="block-body" class:quote-body={block.block_type === "quote"}>
        {#if block.block_type === "divider"}
          <div class="divider-wrap">
            <hr class="block-divider" />
          </div>
        {:else if block.block_type === "image"}
          <ImageBlock
            propsJson={JSON.stringify({
              attachmentId: block.imageAttachmentId || undefined,
              src: block.imageSrc || undefined,
              alt: block.imageAlt || undefined,
              fileName: block.imageFileName || undefined,
            })}
            caption={block.text}
            onCaptionChange={(next) => {
              blocks[idx].text = next;
              blocks[idx].imageAlt = next;
              scheduleSave();
            }}
            onReplace={() => void replaceImageAt(idx)}
            onDelete={() => void deleteBlockAt(idx)}
          />
        {:else if block.block_type === "code"}
          {#if normalizeCodeLanguage(block.language) === "mermaid"}
            <MermaidBlock
              bind:this={codeRefs[block.id]}
              text={block.text}
              title={block.codeTitle}
              focused={focusedBlockId === block.id}
              placeholder={placeholderFor("code", idx)}
              onChangeText={(nextText) => {
                blocks[idx].text = nextText;
                scheduleSave();
              }}
              onChangeProps={(patch) => updateCodeProps(idx, patch)}
              onFocus={() => (focusedBlockId = block.id)}
              onBlur={() => {
                if (focusedBlockId === block.id) {
                  focusedBlockId = null;
                }
              }}
              onKeydown={(e) => handleKeydown(idx, e)}
            />
          {:else}
            <CodeBlock
              bind:this={codeRefs[block.id]}
              text={block.text}
              language={block.language}
              isTerminal={block.isTerminal}
              title={block.codeTitle}
              focused={focusedBlockId === block.id}
              placeholder={placeholderFor("code", idx)}
              onChangeText={(nextText) => {
                blocks[idx].text = nextText;
                scheduleSave();
              }}
              onChangeProps={(patch) => updateCodeProps(idx, patch)}
              onFocus={() => (focusedBlockId = block.id)}
              onBlur={() => {
                if (focusedBlockId === block.id) {
                  focusedBlockId = null;
                }
              }}
              onKeydown={(e) => handleKeydown(idx, e)}
            />
          {/if}
        {:else if block.block_type === "table"}
          <div class="table-block-wrap">
            <div class="table-scroll">
              <table class="md-table">
                <thead>
                  <tr>
                    {#each block.headers as header, colIdx (colIdx)}
                      {@const hKey = cellKey(block.id, "h", 0, colIdx)}
                      <th class="md-th">
                        {#if focusedCellKey !== hKey && header.length > 0 && hasInlineMarkdown(header)}
                          <!-- svelte-ignore a11y_click_events_have_key_events -->
                          <!-- svelte-ignore a11y_no_static_element_interactions -->
                          <div
                            class="table-cell-rendered header-cell-rendered"
                            onclick={() => focusTableCell(block.id, "h", 0, colIdx)}
                          >
                            {#each parseInlineMarkdown(header) as tok}
                              {#if tok.kind === "code"}<code class="inline-code">{tok.text}</code>{:else if tok.kind === "bold"}<strong>{tok.text}</strong>{:else if tok.kind === "italic"}<em>{tok.text}</em>{:else if tok.kind === "strike"}<s>{tok.text}</s>{:else}{tok.text}{/if}
                            {/each}
                          </div>
                        {:else}
                          <textarea
                            bind:this={cellRefs[hKey]}
                            use:autosize={header}
                            rows="1"
                            class="table-cell-input header-cell-input"
                            placeholder={`Column ${colIdx + 1}`}
                            value={header}
                            onfocus={() => (focusedCellKey = hKey)}
                            onblur={() => {
                              if (focusedCellKey === hKey) focusedCellKey = null;
                            }}
                            oninput={(e) => {
                              const el = e.currentTarget as HTMLTextAreaElement;
                              autoResize(el);
                              updateTableHeader(idx, colIdx, el.value);
                            }}
                            onkeydown={(e) => handleTableCellKeydown(idx, "h", 0, colIdx, e)}
                          ></textarea>
                        {/if}
                        {#if block.headers.length > 1}
                          <button
                            type="button"
                            class="table-col-del"
                            title="Delete column"
                            onclick={() => deleteTableColumn(idx, colIdx)}
                          >
                            ×
                          </button>
                        {/if}
                      </th>
                    {/each}
                    <th class="md-th-action" aria-label="Row actions"></th>
                  </tr>
                </thead>
                <tbody>
                  {#each block.rows as row, rowIdx (rowIdx)}
                    <tr class="md-tr">
                      {#each block.headers as _h, colIdx (colIdx)}
                        {@const rKey = cellKey(block.id, "r", rowIdx, colIdx)}
                        {@const cellVal = row[colIdx] ?? ""}
                        <td class="md-td">
                          {#if focusedCellKey !== rKey && cellVal.length > 0 && hasInlineMarkdown(cellVal)}
                            <!-- svelte-ignore a11y_click_events_have_key_events -->
                            <!-- svelte-ignore a11y_no_static_element_interactions -->
                            <div
                              class="table-cell-rendered"
                              onclick={() => focusTableCell(block.id, "r", rowIdx, colIdx)}
                            >
                              {#each parseInlineMarkdown(cellVal) as tok}
                                {#if tok.kind === "code"}<code class="inline-code">{tok.text}</code>{:else if tok.kind === "bold"}<strong>{tok.text}</strong>{:else if tok.kind === "italic"}<em>{tok.text}</em>{:else if tok.kind === "strike"}<s>{tok.text}</s>{:else}{tok.text}{/if}
                              {/each}
                            </div>
                          {:else}
                            <textarea
                              bind:this={cellRefs[rKey]}
                              use:autosize={cellVal}
                              rows="1"
                              class="table-cell-input"
                              value={cellVal}
                              onfocus={() => (focusedCellKey = rKey)}
                              onblur={() => {
                                if (focusedCellKey === rKey) focusedCellKey = null;
                              }}
                              oninput={(e) => {
                                const el = e.currentTarget as HTMLTextAreaElement;
                                autoResize(el);
                                updateTableCell(idx, rowIdx, colIdx, el.value);
                              }}
                              onkeydown={(e) => handleTableCellKeydown(idx, "r", rowIdx, colIdx, e)}
                            ></textarea>
                          {/if}
                        </td>
                      {/each}
                      <td class="md-td-action">
                        {#if block.rows.length > 1}
                          <button
                            type="button"
                            class="table-row-del"
                            title="Delete row"
                            onclick={() => deleteTableRow(idx, rowIdx)}
                          >
                            ×
                          </button>
                        {/if}
                      </td>
                    </tr>
                  {/each}
                </tbody>
              </table>
            </div>
            <div class="table-controls">
              <button
                type="button"
                class="table-ctrl-btn"
                onclick={() => addTableRow(idx, 0)}
              >
                + Row
              </button>
              <button
                type="button"
                class="table-ctrl-btn"
                onclick={() => addTableColumn(idx)}
              >
                + Column
              </button>
            </div>
          </div>
        {:else}
          <div class="input-line">
            {#if block.block_type === "todo"}
              <input
                type="checkbox"
                class="todo-checkbox"
                checked={block.checked}
                onchange={() => toggleTodo(idx)}
              />
            {:else if block.block_type === "bullet_list"}
              <span class="bullet-dot" aria-hidden="true">•</span>
            {:else if block.block_type === "numbered_list"}
              <span class="numbered-marker" aria-hidden="true">{getNumberedIndex(idx)}.</span>
            {/if}

            {#if focusedBlockId !== block.id && block.text.length > 0 && hasInlineMarkdown(block.text)}
              <!-- svelte-ignore a11y_click_events_have_key_events -->
              <!-- svelte-ignore a11y_no_static_element_interactions -->
              <div
                class={`block-rendered type-${block.block_type}`}
                class:todo-done={block.block_type === "todo" && block.checked}
                onclick={() => focusBlock(idx, true)}
              >
                {#each parseInlineMarkdown(block.text) as tok}
                  {#if tok.kind === "code"}<code class="inline-code">{tok.text}</code>{:else if tok.kind === "bold"}<strong>{tok.text}</strong>{:else if tok.kind === "italic"}<em>{tok.text}</em>{:else if tok.kind === "strike"}<s>{tok.text}</s>{:else}{tok.text}{/if}
                {/each}
              </div>
            {:else}
              <textarea
                bind:this={textareaRefs[block.id]}
                use:autosize={block.text}
                rows="1"
                class={`block-input type-${block.block_type}`}
                class:todo-done={block.block_type === "todo" && block.checked}
                class:sole-empty={blocks.length === 1 && idx === 0}
                placeholder={placeholderFor(block.block_type, idx)}
                value={block.text}
                onfocus={() => (focusedBlockId = block.id)}
                oninput={(e) => handleTextInput(idx, e)}
                onkeydown={(e) => handleKeydown(idx, e)}
                onblur={() => {
                  if (focusedBlockId === block.id) {
                    focusedBlockId = null;
                  }
                  if (trigger?.blockIndex === idx) {
                    setTimeout(() => {
                      if (trigger?.blockIndex === idx) trigger = null;
                    }, 120);
                  }
                }}
              ></textarea>
            {/if}
          </div>

          {#if block.mentions.length > 0}
            <div class="mention-chips">
              {#each block.mentions as mention (mention.object_id)}
                <span class="mention-pill">
                  <button
                    type="button"
                    class="mention-link"
                    onclick={() => onNavigateObject(mention.object_id)}
                  >
                    @{mention.label}
                  </button>
                  <button
                    type="button"
                    class="mention-remove"
                    title="Remove link"
                    onclick={() => removeMention(idx, mention.object_id)}
                  >
                    ×
                  </button>
                </span>
              {/each}
            </div>
          {/if}
        {/if}

        {#if trigger && trigger.blockIndex === idx}
          {#if trigger.kind === "slash"}
            <SlashMenu
              items={filteredSlashItems}
              selectedIndex={menuIndex}
              onSelect={applySlashType}
            />
          {:else}
            <MentionMenu
              items={filteredMentionItems}
              selectedIndex={menuIndex}
              onSelect={applyMention}
            />
          {/if}
        {/if}
      </div>
    </div>
  {/each}

  <!-- svelte-ignore a11y_click_events_have_key_events -->
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div
    class="canvas-click-pad"
    onclick={() => {
      const last = blocks[blocks.length - 1];
      if (
        last &&
        last.block_type === "paragraph" &&
        last.text === "" &&
        last.mentions.length === 0
      ) {
        void focusBlock(blocks.length - 1, true);
      } else {
        void addBlockAfter(blocks.length - 1, "paragraph");
      }
    }}
  ></div>
</div>

<style>
  .block-editor {
    display: flex;
    flex-direction: column;
    gap: 4px;
    overflow: visible;
  }

  .block-row {
    position: relative;
    display: flex;
    align-items: flex-start;
    border-radius: var(--radius-sm);
    padding: 2px 0;
    transition: transform var(--dur-med) var(--ease-out);
  }

  .block-editor.is-reordering {
    cursor: grabbing;
    user-select: none;
  }

  .block-editor.is-file-drop {
    position: relative;
  }

  .file-drop-overlay {
    position: absolute;
    inset: -8px -12px;
    z-index: 90;
    pointer-events: none;
    border: 2px dashed var(--accent-blue, #3b82f6);
    border-radius: 12px;
    background: color-mix(in srgb, var(--bg-frame) 78%, transparent);
    backdrop-filter: blur(4px);
    display: flex;
    align-items: center;
    justify-content: center;
    font-size: 14px;
    font-weight: 600;
    color: var(--text-primary);
  }

  .block-row.nudge-up {
    transform: translate3d(0, -3px, 0);
  }

  .block-row.nudge-down {
    transform: translate3d(0, 3px, 0);
  }

  .block-row:global(.outline-flash) {
    animation: outlineFlash 850ms var(--ease-out);
    border-radius: var(--radius-sm);
  }

  @keyframes outlineFlash {
    0% {
      background: rgba(59, 130, 246, 0.22);
    }
    100% {
      background: transparent;
    }
  }

  .block-row.dragging {
    z-index: 50;
    pointer-events: none;
    transition: none;
    background: rgba(34, 34, 38, 0.94);
    border-radius: 8px;
    box-shadow:
      0 14px 32px rgba(0, 0, 0, 0.5),
      0 0 0 1px rgba(var(--ink-rgb), 0.09);
    padding: 2px 8px;
    margin: 0 -8px;
    opacity: 0.96;
  }

  .block-row.dragging .block-gutter {
    opacity: 1;
    left: -56px;
  }

  .block-row.drop-before::before,
  .block-row.drop-after::before {
    content: "";
    position: absolute;
    left: 6px;
    right: 0;
    height: 2px;
    border-radius: 2px;
    background: var(--accent-blue);
    pointer-events: none;
    z-index: 25;
  }

  .block-row.drop-before::after,
  .block-row.drop-after::after {
    content: "";
    position: absolute;
    left: 0;
    width: 7px;
    height: 7px;
    border-radius: 999px;
    background: var(--accent-blue);
    box-shadow: 0 0 0 2px var(--bg-canvas);
    pointer-events: none;
    z-index: 26;
  }

  .block-row.drop-before::before {
    top: -4px;
  }

  .block-row.drop-before::after {
    top: -6.5px;
  }

  .block-row.drop-after::before {
    bottom: -4px;
  }

  .block-row.drop-after::after {
    bottom: -6.5px;
  }

  .block-gutter {
    position: absolute;
    left: -64px;
    top: 2px;
    display: flex;
    align-items: center;
    gap: 2px;
    padding: 2px;
    border-radius: 8px;
    opacity: 0;
    transition: opacity 130ms ease;
    z-index: 15;
  }

  .block-gutter.heading-gutter {
    top: 10px;
  }

  .block-gutter.code-gutter {
    top: 11px;
  }

  .block-row:hover .block-gutter,
  .block-row:focus-within .block-gutter,
  .block-gutter.menu-open {
    opacity: 1;
  }

  .gutter-btn {
    width: 26px;
    height: 26px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    border-radius: 6px;
    color: var(--text-muted);
    transition: background-color 110ms ease, color 110ms ease;
  }

  .gutter-btn:hover,
  .gutter-btn.active {
    background: var(--bg-surface-hover);
    color: var(--text-primary);
  }

  .drag-handle {
    cursor: grab;
  }

  .drag-handle:active {
    cursor: grabbing;
  }

  .block-action-menu {
    position: absolute;
    top: calc(100% + 4px);
    left: 0;
    min-width: 152px;
    background: var(--bg-surface);
    border: 1px solid var(--border-strong);
    border-radius: 10px;
    padding: 4px;
    box-shadow: 0 12px 28px rgba(0, 0, 0, 0.55);
    display: flex;
    flex-direction: column;
    gap: 1px;
    z-index: 40;
    transform-origin: top left;
    animation: blockMenuPopIn var(--dur-fast) var(--ease-out);
  }

  @keyframes blockMenuPopIn {
    from {
      opacity: 0;
      transform: translateY(-4px) scale(0.97);
    }
    to {
      opacity: 1;
      transform: translateY(0) scale(1);
    }
  }

  .block-menu-item {
    display: flex;
    align-items: center;
    gap: 8px;
    width: 100%;
    padding: 6px 8px;
    border-radius: 6px;
    font-size: 13px;
    color: var(--text-primary);
    text-align: left;
  }

  .block-menu-item:hover:not(:disabled) {
    background: var(--bg-surface-hover);
  }

  .block-menu-item:disabled {
    opacity: 0.35;
    cursor: default;
  }

  .block-menu-item.danger {
    color: #fca5a5;
  }

  .block-menu-item.danger:hover:not(:disabled) {
    background: rgba(239, 68, 68, 0.16);
    color: #fecaca;
  }

  .block-menu-divider {
    height: 1px;
    background: var(--border-subtle);
    margin: 3px 4px;
  }

  .block-body {
    position: relative;
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .quote-body {
    border-left: 3px solid var(--accent-violet);
    padding-left: 12px;
    margin: 4px 0;
  }

  .input-line {
    display: flex;
    align-items: flex-start;
    gap: 8px;
    width: 100%;
  }

  .todo-checkbox {
    appearance: none;
    -webkit-appearance: none;
    position: relative;
    margin: 5px 0 0;
    width: 16px;
    height: 16px;
    flex-shrink: 0;
    border-radius: 5px;
    border: 1.5px solid rgba(var(--ink-rgb), 0.28);
    background: transparent;
    cursor: pointer;
    transition:
      background-color var(--dur-fast) var(--ease-out),
      border-color var(--dur-fast) var(--ease-out),
      transform var(--dur-fast) var(--ease-out);
  }

  .todo-checkbox:hover {
    border-color: var(--accent-violet);
    background: rgba(167, 139, 250, 0.1);
  }

  .todo-checkbox:checked {
    background: var(--accent-violet);
    border-color: var(--accent-violet);
    animation: checkboxPop 180ms var(--ease-spring);
  }

  .todo-checkbox:checked::after {
    content: "";
    position: absolute;
    left: 4.5px;
    top: 1.5px;
    width: 4px;
    height: 8px;
    border: solid #14121a;
    border-width: 0 2px 2px 0;
    transform: rotate(45deg);
  }

  @keyframes checkboxPop {
    0% {
      transform: scale(0.82);
    }
    60% {
      transform: scale(1.1);
    }
    100% {
      transform: scale(1);
    }
  }

  .bullet-dot {
    color: var(--accent-violet);
    font-size: 18px;
    line-height: 1.25;
    padding-left: 2px;
    flex-shrink: 0;
    user-select: none;
  }

  .numbered-marker {
    color: var(--text-secondary);
    font-size: 14px;
    font-weight: 500;
    font-variant-numeric: tabular-nums;
    line-height: 1.65;
    min-width: 18px;
    text-align: right;
    padding-top: 1px;
    flex-shrink: 0;
    user-select: none;
  }

  .block-input,
  .block-rendered {
    width: 100%;
    border: none;
    outline: none;
    background: transparent;
    color: var(--text-primary);
    font-family: var(--font-sans);
    padding: 1px 0;
    margin: 0;
    line-height: 1.54;
  }

  .block-input {
    resize: none;
    overflow: hidden;
  }

  .block-rendered {
    white-space: pre-wrap;
    word-break: break-word;
    cursor: text;
    min-height: 1.54em;
  }

  .inline-code {
    font-family: var(--font-mono);
    font-size: 0.875em;
    background: var(--inline-code-bg);
    border: 1px solid var(--inline-code-border);
    border-radius: 4px;
    padding: 0.1em 0.35em;
    color: var(--inline-code-color);
  }

  .block-input::placeholder {
    color: var(--text-muted);
    opacity: 0;
    transition: opacity 100ms ease;
  }

  .block-input:focus::placeholder,
  .block-input.sole-empty::placeholder {
    opacity: 0.7;
  }

  .type-paragraph {
    font-size: 15px;
  }

  .type-heading_1 {
    font-size: 22px;
    font-weight: 700;
    letter-spacing: -0.02em;
    line-height: 1.3;
    margin-top: 10px;
  }

  .type-heading_2 {
    font-size: 18px;
    font-weight: 600;
    letter-spacing: -0.015em;
    line-height: 1.35;
    margin-top: 8px;
  }

  .type-heading_3 {
    font-size: 15.5px;
    font-weight: 600;
    line-height: 1.4;
    margin-top: 6px;
  }

  .type-todo,
  .type-bullet_list,
  .type-numbered_list {
    font-size: 15px;
  }

  .type-todo {
    transition: color var(--dur-med) var(--ease-out), opacity var(--dur-med) var(--ease-out);
  }

  .type-todo.todo-done {
    color: var(--text-muted);
    text-decoration: line-through;
    opacity: 0.78;
  }

  .type-quote {
    font-size: 15px;
    font-style: italic;
    color: var(--text-secondary);
  }

  .divider-wrap {
    padding: 12px 0;
  }

  .block-divider {
    border: none;
    border-top: 1px solid var(--border-strong);
    margin: 0;
  }

  .table-block-wrap {
    margin: 8px 0;
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .table-scroll {
    overflow-x: auto;
    border: 1px solid var(--border-subtle);
    border-radius: 10px;
    background: var(--bg-surface);
  }

  .md-table {
    width: 100%;
    border-collapse: collapse;
    table-layout: auto;
    font-size: 13.5px;
    line-height: 1.5;
  }

  .md-th,
  .md-td {
    position: relative;
    border-right: 1px solid var(--border-subtle);
    border-bottom: 1px solid var(--border-subtle);
    vertical-align: top;
    padding: 0;
    min-width: 110px;
  }

  .md-th {
    background: rgba(var(--ink-rgb), 0.035);
    text-align: left;
  }

  .md-tr {
    animation: tableRowIn 160ms var(--ease-out);
  }

  @keyframes tableRowIn {
    from {
      opacity: 0;
      transform: translateY(-3px);
    }
    to {
      opacity: 1;
      transform: translateY(0);
    }
  }

  .md-tr:last-child .md-td,
  .md-tr:last-child .md-td-action {
    border-bottom: none;
  }

  .md-th-action,
  .md-td-action {
    width: 28px;
    min-width: 28px;
    border-bottom: 1px solid var(--border-subtle);
    vertical-align: middle;
    text-align: center;
    padding: 0 2px;
  }

  .md-th-action {
    background: rgba(var(--ink-rgb), 0.035);
  }

  .table-cell-input,
  .table-cell-rendered {
    display: block;
    width: 100%;
    box-sizing: border-box;
    padding: 8px 11px;
    font-family: var(--font-sans);
    font-size: 13.5px;
    line-height: 1.5;
    color: var(--text-primary);
    background: transparent;
    border: none;
    outline: none;
    margin: 0;
  }

  .table-cell-input {
    resize: none;
    overflow: hidden;
    transition:
      background-color var(--dur-fast) var(--ease-out),
      box-shadow var(--dur-fast) var(--ease-out);
  }

  .table-cell-input:focus {
    background: rgba(96, 165, 250, 0.06);
    box-shadow: inset 0 0 0 1px rgba(96, 165, 250, 0.45);
  }

  .table-cell-rendered {
    white-space: pre-wrap;
    word-break: break-word;
    cursor: text;
    min-height: 36px;
  }

  .header-cell-input,
  .header-cell-rendered {
    font-weight: 600;
    color: var(--text-primary);
    padding-right: 24px;
  }

  .table-col-del,
  .table-row-del {
    padding: 0 4px;
    border-radius: 4px;
    color: var(--text-muted);
    font-size: 12px;
    line-height: 1.3;
    opacity: 0;
    transition: opacity 120ms ease;
  }

  .table-col-del {
    position: absolute;
    top: 6px;
    right: 4px;
  }

  .md-th:hover .table-col-del,
  .md-th:focus-within .table-col-del,
  .md-tr:hover .table-row-del,
  .md-tr:focus-within .table-row-del {
    opacity: 0.9;
  }

  .table-col-del:hover,
  .table-row-del:hover {
    background: var(--bg-surface-hover);
    color: #fca5a5;
    opacity: 1;
  }

  .table-controls {
    display: flex;
    align-items: center;
    gap: 6px;
    opacity: 0.7;
    transition: opacity 120ms ease;
  }

  .table-block-wrap:hover .table-controls,
  .table-block-wrap:focus-within .table-controls {
    opacity: 1;
  }

  .table-ctrl-btn {
    padding: 3px 9px;
    border-radius: 6px;
    font-size: 12px;
    color: var(--text-secondary);
    background: rgba(var(--ink-rgb), 0.03);
    border: 1px solid var(--border-subtle);
  }

  .table-ctrl-btn:hover {
    background: var(--bg-surface-hover);
    color: var(--text-primary);
  }

  .mention-chips {
    display: flex;
    flex-wrap: wrap;
    gap: 5px;
    padding-top: 2px;
  }

  .mention-pill {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    padding: 1px 7px;
    border-radius: 999px;
    background: rgba(96, 165, 250, 0.14);
    border: 1px solid rgba(96, 165, 250, 0.28);
    color: var(--accent-blue);
    font-size: 12px;
  }

  .mention-link {
    padding: 0;
    color: inherit;
    font-weight: 500;
  }

  .mention-link:hover {
    text-decoration: underline;
    text-underline-offset: 2px;
  }

  .mention-remove {
    padding: 0 2px;
    font-size: 12px;
    opacity: 0.7;
  }

  .mention-remove:hover {
    opacity: 1;
  }

  .canvas-click-pad {
    min-height: 180px;
    cursor: text;
  }
</style>
