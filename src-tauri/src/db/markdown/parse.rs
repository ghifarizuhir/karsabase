use super::table::{is_table_separator_line, split_table_row};
use crate::db::*;
use rusqlite::Connection;
use rusqlite::Result;

pub fn strip_frontmatter(raw: &str) -> &str {
    let trimmed = raw.trim_start_matches('\u{feff}');
    if let Some(rest) = trimmed
        .strip_prefix("---\r\n")
        .or_else(|| trimmed.strip_prefix("---\n"))
    {
        if let Some(end_idx) = rest.find("\n---") {
            let after = &rest[end_idx + 4..];
            if let Some(s) = after
                .strip_prefix("\r\n")
                .or_else(|| after.strip_prefix('\n'))
            {
                return s;
            }
            return after;
        }
    }
    trimmed
}

pub fn parse_markdown_image_line(line: &str) -> Option<(String, String)> {
    let rest = line.strip_prefix("![")?;
    let close_bracket = rest.find("](")?;
    let alt = rest[..close_bracket].to_string();
    let after = &rest[close_bracket + 2..];
    let src = after.strip_suffix(')')?.trim().to_string();
    if src.is_empty() || src.contains(' ') {
        return None;
    }
    Some((alt, src))
}

pub fn strip_numbered_prefix(line: &str) -> Option<&str> {
    let digit_len = line.bytes().take_while(|b| b.is_ascii_digit()).count();
    if digit_len == 0 {
        return None;
    }
    line[digit_len..].strip_prefix(". ")
}

pub fn parse_markdown_to_blocks(markdown: &str) -> Vec<BlockInput> {
    let body = strip_frontmatter(markdown);
    let mut blocks: Vec<BlockInput> = Vec::new();
    let mut in_code = false;
    let mut code_lang = String::new();
    let mut code_lines: Vec<&str> = Vec::new();

    let lines: Vec<&str> = body.lines().collect();
    let mut i = 0;

    while i < lines.len() {
        let line = lines[i];
        let trimmed = line.trim();

        if in_code {
            if trimmed.starts_with("```") {
                let props = if code_lang.is_empty() {
                    "{}".to_string()
                } else {
                    serde_json::json!({ "language": code_lang }).to_string()
                };
                blocks.push(BlockInput {
                    id: None,
                    parent_block_id: None,
                    block_type: "code".to_string(),
                    content_json: serde_json::json!([{ "text": code_lines.join("\n") }])
                        .to_string(),
                    props_json: props,
                });
                in_code = false;
                code_lang.clear();
                code_lines.clear();
            } else {
                code_lines.push(line);
            }
            i += 1;
            continue;
        }

        if let Some(lang) = trimmed.strip_prefix("```") {
            in_code = true;
            code_lang = lang.trim().to_string();
            code_lines.clear();
            i += 1;
            continue;
        }

        if trimmed.is_empty() {
            i += 1;
            continue;
        }

        // GFM table detection (header row + separator row)
        if i + 1 < lines.len() && line.contains('|') && is_table_separator_line(lines[i + 1]) {
            let headers = split_table_row(line);
            if !headers.is_empty() {
                let col_count = headers.len();
                let mut rows: Vec<Vec<String>> = Vec::new();
                i += 2;
                while i < lines.len() {
                    let row_line = lines[i];
                    let row_trimmed = row_line.trim();
                    if row_trimmed.is_empty()
                        || row_trimmed.starts_with("```")
                        || !row_line.contains('|')
                    {
                        break;
                    }
                    let mut row = split_table_row(row_line);
                    row.resize(col_count, String::new());
                    rows.push(row);
                    i += 1;
                }
                blocks.push(BlockInput {
                    id: None,
                    parent_block_id: None,
                    block_type: "table".to_string(),
                    content_json: "[]".to_string(),
                    props_json: serde_json::json!({ "headers": headers, "rows": rows }).to_string(),
                });
                continue;
            }
        }

        if trimmed == "---" || trimmed == "***" {
            blocks.push(BlockInput {
                id: None,
                parent_block_id: None,
                block_type: "divider".to_string(),
                content_json: "[]".to_string(),
                props_json: "{}".to_string(),
            });
        } else if let Some(rest) = trimmed.strip_prefix("### ") {
            blocks.push(BlockInput {
                id: None,
                parent_block_id: None,
                block_type: "heading_3".to_string(),
                content_json: serde_json::json!([{ "text": rest.trim() }]).to_string(),
                props_json: "{}".to_string(),
            });
        } else if let Some(rest) = trimmed.strip_prefix("## ") {
            blocks.push(BlockInput {
                id: None,
                parent_block_id: None,
                block_type: "heading_2".to_string(),
                content_json: serde_json::json!([{ "text": rest.trim() }]).to_string(),
                props_json: "{}".to_string(),
            });
        } else if let Some(rest) = trimmed.strip_prefix("# ") {
            blocks.push(BlockInput {
                id: None,
                parent_block_id: None,
                block_type: "heading_1".to_string(),
                content_json: serde_json::json!([{ "text": rest.trim() }]).to_string(),
                props_json: "{}".to_string(),
            });
        } else if let Some(rest) = trimmed
            .strip_prefix("- [x] ")
            .or_else(|| trimmed.strip_prefix("- [X] "))
        {
            blocks.push(BlockInput {
                id: None,
                parent_block_id: None,
                block_type: "todo".to_string(),
                content_json: serde_json::json!([{ "text": rest }]).to_string(),
                props_json: r#"{"checked":true}"#.to_string(),
            });
        } else if let Some(rest) = trimmed.strip_prefix("- [ ] ") {
            blocks.push(BlockInput {
                id: None,
                parent_block_id: None,
                block_type: "todo".to_string(),
                content_json: serde_json::json!([{ "text": rest }]).to_string(),
                props_json: r#"{"checked":false}"#.to_string(),
            });
        } else if let Some(rest) = trimmed
            .strip_prefix("- ")
            .or_else(|| trimmed.strip_prefix("* "))
        {
            blocks.push(BlockInput {
                id: None,
                parent_block_id: None,
                block_type: "bullet_list".to_string(),
                content_json: serde_json::json!([{ "text": rest }]).to_string(),
                props_json: "{}".to_string(),
            });
        } else if let Some(rest) = strip_numbered_prefix(trimmed) {
            blocks.push(BlockInput {
                id: None,
                parent_block_id: None,
                block_type: "numbered_list".to_string(),
                content_json: serde_json::json!([{ "text": rest }]).to_string(),
                props_json: "{}".to_string(),
            });
        } else if let Some((alt, src)) = parse_markdown_image_line(trimmed) {
            let mut props = serde_json::Map::new();
            props.insert("alt".to_string(), serde_json::json!(alt));
            props.insert("src".to_string(), serde_json::json!(src));
            if let Some(att_id) = src.strip_prefix("attachment://") {
                if !att_id.trim().is_empty() {
                    props.insert("attachmentId".to_string(), serde_json::json!(att_id.trim()));
                }
            }
            blocks.push(BlockInput {
                id: None,
                parent_block_id: None,
                block_type: "image".to_string(),
                content_json: serde_json::json!([{ "text": alt }]).to_string(),
                props_json: serde_json::Value::Object(props).to_string(),
            });
        } else if let Some(rest) = trimmed.strip_prefix("> ") {
            blocks.push(BlockInput {
                id: None,
                parent_block_id: None,
                block_type: "quote".to_string(),
                content_json: serde_json::json!([{ "text": rest }]).to_string(),
                props_json: "{}".to_string(),
            });
        } else {
            blocks.push(BlockInput {
                id: None,
                parent_block_id: None,
                block_type: "paragraph".to_string(),
                content_json: serde_json::json!([{ "text": trimmed }]).to_string(),
                props_json: "{}".to_string(),
            });
        }

        i += 1;
    }

    if in_code {
        let props = if code_lang.is_empty() {
            "{}".to_string()
        } else {
            serde_json::json!({ "language": code_lang }).to_string()
        };
        blocks.push(BlockInput {
            id: None,
            parent_block_id: None,
            block_type: "code".to_string(),
            content_json: serde_json::json!([{ "text": code_lines.join("\n") }]).to_string(),
            props_json: props,
        });
    }

    if blocks.is_empty() {
        blocks.push(BlockInput {
            id: None,
            parent_block_id: None,
            block_type: "paragraph".to_string(),
            content_json: "[]".to_string(),
            props_json: "{}".to_string(),
        });
    }

    blocks
}

pub fn import_markdown_object(
    conn: &mut Connection,
    input: ImportMarkdownInput,
) -> Result<ObjectDetail> {
    let created = create_object(
        conn,
        CreateObjectInput {
            space_id: input.space_id,
            type_id: input.type_id,
            title: Some(input.title.trim().to_string()),
            icon: None,
            folder_path: None,
        },
    )?;

    let blocks = parse_markdown_to_blocks(&input.markdown);
    save_object_blocks(
        conn,
        SaveBlocksInput {
            object_id: created.object.id.clone(),
            blocks,
            expected_hash: None,
            force_overwrite: None,
        },
    )?;

    get_object_detail(conn, &created.object.id)
}
