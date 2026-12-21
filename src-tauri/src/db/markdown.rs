use super::*;
use rusqlite::{Connection, Result};

fn yaml_escape(raw: &str) -> String {
    raw.replace('\\', "\\\\").replace('"', "\\\"")
}

pub fn export_object_markdown(conn: &Connection, object_id: &str) -> Result<String> {
    let detail = get_object_detail(conn, object_id)?;
    let type_name: String = conn
        .query_row(
            "SELECT name FROM object_types WHERE id = ?1",
            [&detail.object.type_id],
            |row| row.get(0),
        )
        .unwrap_or_else(|_| "Object".to_string());

    let mut prop_names: std::collections::HashMap<String, String> =
        std::collections::HashMap::new();
    let mut prop_stmt = conn.prepare("SELECT id, name FROM property_defs WHERE space_id = ?1")?;
    for row in prop_stmt.query_map([&detail.object.space_id], |r| {
        Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))
    })? {
        let (id, name) = row?;
        prop_names.insert(id, name);
    }

    let mut out = String::new();
    out.push_str("---\n");
    out.push_str(&format!(
        "title: \"{}\"\n",
        yaml_escape(&detail.object.title)
    ));
    out.push_str(&format!("type: \"{}\"\n", yaml_escape(&type_name)));
    for pv in &detail.property_values {
        if let Some(name) = prop_names.get(&pv.property_id) {
            if let Ok(val) = serde_json::from_str::<serde_json::Value>(&pv.value_json) {
                match val {
                    serde_json::Value::Null => {}
                    serde_json::Value::Bool(b) => {
                        out.push_str(&format!("{}: {}\n", slugify_key(name), b));
                    }
                    serde_json::Value::Number(n) => {
                        out.push_str(&format!("{}: {}\n", slugify_key(name), n));
                    }
                    serde_json::Value::String(s) => {
                        if !s.is_empty() {
                            out.push_str(&format!(
                                "{}: \"{}\"\n",
                                slugify_key(name),
                                yaml_escape(&s)
                            ));
                        }
                    }
                    serde_json::Value::Array(arr) => {
                        let rendered: Vec<String> = arr
                            .iter()
                            .filter_map(|v| v.as_str().map(|s| format!("\"{}\"", yaml_escape(s))))
                            .collect();
                        if !rendered.is_empty() {
                            out.push_str(&format!(
                                "{}: [{}]\n",
                                slugify_key(name),
                                rendered.join(", ")
                            ));
                        }
                    }
                    _ => {}
                }
            }
        }
    }
    out.push_str("---\n\n");

    let tuples: Vec<(String, String, String)> = detail
        .blocks
        .iter()
        .map(|b| {
            (
                b.block_type.clone(),
                b.content_json.clone(),
                b.props_json.clone(),
            )
        })
        .collect();
    out.push_str(&render_markdown_body(&tuples));
    Ok(out.trim_end().to_string() + "\n")
}

pub(super) fn render_markdown_body(blocks: &[(String, String, String)]) -> String {
    let mut out = String::new();
    let mut numbered_index: usize = 0;
    for (block_type, content_json, props_json) in blocks {
        let props: serde_json::Value =
            serde_json::from_str(props_json).unwrap_or(serde_json::Value::Null);
        let text = extract_span_plain_text(content_json);

        if block_type != "numbered_list" {
            numbered_index = 0;
        }

        match block_type.as_str() {
            "heading_1" => {
                out.push_str("# ");
                out.push_str(&text);
                out.push_str("\n\n");
            }
            "heading_2" => {
                out.push_str("## ");
                out.push_str(&text);
                out.push_str("\n\n");
            }
            "heading_3" => {
                out.push_str("### ");
                out.push_str(&text);
                out.push_str("\n\n");
            }
            "todo" => {
                let checked = props
                    .get("checked")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false);
                out.push_str(if checked { "- [x] " } else { "- [ ] " });
                out.push_str(&text);
                out.push('\n');
            }
            "bullet_list" => {
                out.push_str("- ");
                out.push_str(&text);
                out.push('\n');
            }
            "numbered_list" => {
                numbered_index += 1;
                out.push_str(&format!("{}. {}\n", numbered_index, text));
            }
            "quote" => {
                out.push_str("> ");
                out.push_str(&text);
                out.push_str("\n\n");
            }
            "code" => {
                let lang = props.get("language").and_then(|v| v.as_str()).unwrap_or("");
                out.push_str("```");
                out.push_str(lang);
                out.push('\n');
                out.push_str(&text);
                out.push_str("\n```\n\n");
            }
            "divider" => {
                out.push_str("---\n\n");
            }
            "image" => {
                let alt = if !text.trim().is_empty() {
                    text.trim().to_string()
                } else {
                    props
                        .get("alt")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string()
                };
                let src = props
                    .get("src")
                    .and_then(|v| v.as_str())
                    .filter(|s| !s.trim().is_empty())
                    .map(String::from)
                    .or_else(|| {
                        props
                            .get("attachmentId")
                            .and_then(|v| v.as_str())
                            .filter(|s| !s.trim().is_empty())
                            .map(|id| format!("attachment://{}", id))
                    })
                    .unwrap_or_default();
                if !src.is_empty() {
                    out.push_str(&format!("![{}]({})\n\n", alt, src));
                }
            }
            "table" => {
                let headers: Vec<String> = props
                    .get("headers")
                    .and_then(|v| v.as_array())
                    .map(|arr| {
                        arr.iter()
                            .map(|c| escape_table_cell(c.as_str().unwrap_or("")))
                            .collect()
                    })
                    .unwrap_or_default();
                if !headers.is_empty() {
                    let col_count = headers.len();
                    out.push_str(&format!("| {} |\n", headers.join(" | ")));
                    let seps: Vec<&str> = vec!["---"; col_count];
                    out.push_str(&format!("| {} |\n", seps.join(" | ")));
                    if let Some(rows) = props.get("rows").and_then(|v| v.as_array()) {
                        for row in rows {
                            let mut cells: Vec<String> = row
                                .as_array()
                                .map(|arr| {
                                    arr.iter()
                                        .map(|c| escape_table_cell(c.as_str().unwrap_or("")))
                                        .collect()
                                })
                                .unwrap_or_default();
                            cells.resize(col_count, String::new());
                            out.push_str(&format!("| {} |\n", cells.join(" | ")));
                        }
                    }
                    out.push('\n');
                }
            }
            _ => {
                if !text.trim().is_empty() {
                    out.push_str(&text);
                    out.push_str("\n\n");
                }
            }
        }
    }

    out.trim_end().to_string()
}

fn strip_frontmatter(raw: &str) -> &str {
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

fn escape_table_cell(raw: &str) -> String {
    raw.replace("\r\n", " ")
        .replace(['\n', '\r'], " ")
        .replace('|', "\\|")
}

fn split_table_row(line: &str) -> Vec<String> {
    let mut s = line.trim();
    if let Some(rest) = s.strip_prefix('|') {
        s = rest;
    }
    if s.ends_with('|') {
        let before = &s[..s.len() - 1];
        let backslashes = before.chars().rev().take_while(|&c| c == '\\').count();
        if backslashes % 2 == 0 {
            s = before;
        }
    }

    let mut cells: Vec<String> = Vec::new();
    let mut current = String::new();
    let mut chars = s.chars().peekable();

    while let Some(ch) = chars.next() {
        if ch == '\\' {
            if let Some(&next_ch) = chars.peek() {
                if next_ch == '|' {
                    current.push('|');
                    chars.next();
                    continue;
                }
            }
            current.push(ch);
        } else if ch == '|' {
            cells.push(current.trim().to_string());
            current.clear();
        } else {
            current.push(ch);
        }
    }
    cells.push(current.trim().to_string());
    cells
}

fn is_table_separator_line(line: &str) -> bool {
    if !line.contains('|') {
        return false;
    }
    let cells = split_table_row(line);
    if cells.is_empty() {
        return false;
    }
    cells.iter().all(|cell| {
        let trimmed = cell.trim();
        if trimmed.is_empty() {
            return false;
        }
        let inner = trimmed.strip_prefix(':').unwrap_or(trimmed);
        let inner = inner.strip_suffix(':').unwrap_or(inner);
        !inner.is_empty() && inner.chars().all(|c| c == '-')
    })
}

fn parse_markdown_image_line(line: &str) -> Option<(String, String)> {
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

fn strip_numbered_prefix(line: &str) -> Option<&str> {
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
