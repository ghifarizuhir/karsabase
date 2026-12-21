use super::table::escape_table_cell;
use crate::db::*;
use rusqlite::Connection;
use rusqlite::Result;

pub fn yaml_escape(raw: &str) -> String {
    raw.replace('\\', "\\\\").replace('"', "\\\"")
}

pub fn render_markdown_body(blocks: &[(String, String, String)]) -> String {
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
