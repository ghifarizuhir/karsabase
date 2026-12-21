import type { BlockInput, ImportMarkdownInput, ObjectDetail } from "../domain/types";
import { escapeTableCell, isTableSeparatorLine, parseBlockPlainText, parseBlockProps, parseTableProps, splitTableRow } from "../domain/markdown";
import { previewSaveObjectBlocks } from "./blocks";
import { previewCreateObject, previewGetObjectDetail } from "./objects";
import { previewState } from "./state";

export async function previewExportObjectMarkdown(objectId: string): Promise<string> {
  const detail = await previewGetObjectDetail(objectId);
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

export async function previewImportMarkdownObject(
  input: ImportMarkdownInput
): Promise<ObjectDetail> {
  const created = await previewCreateObject({
    space_id: input.space_id,
    type_id: input.type_id,
    title: input.title,
    icon: "",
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
  await previewSaveObjectBlocks({
    object_id: created.object.id,
    blocks: blockInputs.length > 0 ? blockInputs : [{ block_type: "paragraph", content_json: "[]", props_json: "{}" }],
  });
  return previewGetObjectDetail(created.object.id);
}
