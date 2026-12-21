use super::access::{
    log_op, lookup_object_meta, require_accessible_space, require_read, require_write, ObjectLookup,
};
use super::error::{AgentOpError, OpResult};
use super::listing::resolve_object_file_path;
use super::properties::{
    apply_prepared_properties, resolve_document_type_id, validate_and_prepare_properties,
};
use super::schema::{build_properties_map, load_space_property_defs};
use crate::auth::AccessContext;
use crate::db::create_object;
use crate::db::delete_object;
use crate::db::export_object_markdown;
use crate::db::get_object_backlinks;
use crate::db::get_object_detail;
use crate::db::parse_markdown_to_blocks;
use crate::db::save_object_blocks;
use crate::db::update_object;
use crate::db::CreateObjectInput;
use crate::db::ObjectSummary;
use crate::db::SaveBlocksInput;
use crate::db::UpdateObjectInput;
use crate::vault::split_frontmatter_verbatim;
use rusqlite::Connection;
use serde::Deserialize;
use serde::Serialize;
use serde_json::json;
use serde_json::Map;
use serde_json::Value;

#[derive(Debug, Clone, Copy, Default)]
pub struct DocumentPayloadOptions {
    pub full: bool,
    pub include_blocks: bool,
    pub include_property_values: bool,
    pub include_backlinks: bool,
}

impl DocumentPayloadOptions {
    pub fn full() -> Self {
        Self {
            full: true,
            include_blocks: true,
            include_property_values: true,
            include_backlinks: true,
        }
    }
}

pub fn get_document_payload(
    conn: &Connection,
    access: Option<&AccessContext>,
    object_id: &str,
) -> OpResult<Value> {
    get_document_payload_with_options(conn, access, object_id, DocumentPayloadOptions::full())
}

pub fn get_document_payload_with_options(
    conn: &Connection,
    access: Option<&AccessContext>,
    object_id: &str,
    opts: DocumentPayloadOptions,
) -> OpResult<Value> {
    let meta = lookup_object_meta(conn, object_id)?;
    require_read(access, &meta.space_id)?;
    let detail =
        get_object_detail(conn, &meta.id).map_err(|e| AgentOpError::internal(e.to_string()))?;
    let markdown = export_object_markdown(conn, &meta.id)
        .map_err(|e| AgentOpError::internal(e.to_string()))?;
    let prop_defs = load_space_property_defs(conn, &meta.space_id)?;
    let properties = build_properties_map(&prop_defs, &detail.property_values);
    let file_path =
        resolve_object_file_path(conn, &meta.space_id, detail.object.file_rel_path.as_deref());
    let mut object_val =
        serde_json::to_value(&detail.object).map_err(|e| AgentOpError::internal(e.to_string()))?;
    if let Value::Object(ref mut map) = object_val {
        map.insert("type_key".to_string(), json!(meta.type_key));
        map.insert("type_name".to_string(), json!(meta.type_name));
        map.insert("layout".to_string(), json!(meta.layout));
        map.insert("file_path".to_string(), json!(file_path));
    }

    let mut payload = json!({
        "object": object_val,
        "markdown": markdown,
        "properties": Value::Object(properties),
        "file_hash": detail.file_hash,
    });

    if let Value::Object(ref mut map) = payload {
        if opts.full {
            let (frontmatter_raw, body_after) = split_frontmatter_verbatim(&markdown);
            let body_markdown = body_after
                .strip_prefix("\r\n")
                .or_else(|| body_after.strip_prefix('\n'))
                .unwrap_or(&body_after)
                .to_string();
            let has_frontmatter = detail.has_frontmatter || !frontmatter_raw.is_empty();
            map.insert("body_markdown".to_string(), json!(body_markdown));
            map.insert("frontmatter_raw".to_string(), json!(frontmatter_raw));
            map.insert("has_frontmatter".to_string(), json!(has_frontmatter));
            map.insert("file_mtime_ms".to_string(), json!(detail.file_mtime_ms));
        }
        if opts.full || opts.include_blocks {
            map.insert("blocks".to_string(), json!(detail.blocks));
        }
        if opts.full || opts.include_property_values {
            map.insert("property_values".to_string(), json!(detail.property_values));
        }
        if opts.full || opts.include_backlinks {
            let backlinks = get_object_backlinks(conn, &meta.id)
                .map_err(|e| AgentOpError::internal(e.to_string()))?;
            map.insert("backlinks".to_string(), json!(backlinks));
        }
    }
    Ok(payload)
}

pub fn get_document_raw_markdown(
    conn: &Connection,
    access: Option<&AccessContext>,
    object_id: &str,
) -> OpResult<(ObjectLookup, String, Option<String>, Option<String>)> {
    let meta = lookup_object_meta(conn, object_id)?;
    require_read(access, &meta.space_id)?;
    let detail =
        get_object_detail(conn, &meta.id).map_err(|e| AgentOpError::internal(e.to_string()))?;
    let markdown = export_object_markdown(conn, &meta.id)
        .map_err(|e| AgentOpError::internal(e.to_string()))?;
    let file_path =
        resolve_object_file_path(conn, &meta.space_id, detail.object.file_rel_path.as_deref());
    Ok((meta, markdown, detail.file_hash, file_path))
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateDocParams {
    pub space_id: String,
    pub title: String,
    pub folder_path: Option<String>,
    pub markdown: Option<String>,
    #[serde(default)]
    pub type_key: Option<String>,
    #[serde(default)]
    pub properties: Option<Map<String, Value>>,
}

pub fn create_document_op(
    conn: &mut Connection,
    access: Option<&AccessContext>,
    params: CreateDocParams,
) -> OpResult<ObjectSummary> {
    let space_id = params.space_id.clone();
    let result = create_document_op_inner(conn, access, params);
    let object_id = result.as_ref().ok().map(|o| o.id.clone());
    log_op(
        conn,
        access,
        "doc.create",
        Some(&space_id),
        object_id.as_deref(),
        &result,
    );
    result
}

pub fn create_document_op_inner(
    conn: &mut Connection,
    access: Option<&AccessContext>,
    params: CreateDocParams,
) -> OpResult<ObjectSummary> {
    let title = params.title.trim();
    if title.is_empty() {
        return Err(AgentOpError::bad_request("missing_title", "missing title"));
    }
    let space_id = require_accessible_space(conn, access, &params.space_id, true)?;

    // Validate type_key and properties BEFORE creating the object so errors leave no orphans.
    let target_type_id = resolve_document_type_id(conn, &space_id, params.type_key.as_deref())?;
    let prepared_props = match params.properties.as_ref() {
        Some(map) => validate_and_prepare_properties(conn, &space_id, map)?,
        None => Vec::new(),
    };

    let created = create_object(
        conn,
        CreateObjectInput {
            space_id,
            type_id: target_type_id,
            title: Some(title.to_string()),
            icon: None,
            folder_path: params.folder_path,
        },
    )
    .map_err(|e| AgentOpError::internal(e.to_string()))?;

    apply_prepared_properties(conn, &created.object.id, &prepared_props)?;

    if let Some(md) = params.markdown.as_deref() {
        save_object_blocks(
            conn,
            SaveBlocksInput {
                object_id: created.object.id.clone(),
                blocks: parse_markdown_to_blocks(md),
                expected_hash: None,
                force_overwrite: Some(true),
            },
        )
        .map_err(|e| AgentOpError::internal(e.to_string()))?;
    }

    let refreshed = get_object_detail(conn, &created.object.id)
        .map_err(|e| AgentOpError::internal(e.to_string()))?;
    Ok(refreshed.object)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateBoardParams {
    pub space_id: String,
    pub title: String,
    pub folder_path: Option<String>,
}

pub fn create_board_op(
    conn: &Connection,
    access: Option<&AccessContext>,
    params: CreateBoardParams,
) -> OpResult<ObjectSummary> {
    let space_id = params.space_id.clone();
    let result = create_board_op_inner(conn, access, params);
    let object_id = result.as_ref().ok().map(|o| o.id.clone());
    log_op(
        conn,
        access,
        "board.create",
        Some(&space_id),
        object_id.as_deref(),
        &result,
    );
    result
}

pub fn create_board_op_inner(
    conn: &Connection,
    access: Option<&AccessContext>,
    params: CreateBoardParams,
) -> OpResult<ObjectSummary> {
    let title = params.title.trim();
    if title.is_empty() {
        return Err(AgentOpError::bad_request("missing_title", "missing title"));
    }
    let space_id = require_accessible_space(conn, access, &params.space_id, true)?;

    let board_type_id: String = conn
        .query_row(
            "SELECT id FROM object_types WHERE space_id = ?1 AND layout = 'board' ORDER BY CASE WHEN key='board' THEN 0 ELSE 1 END LIMIT 1",
            [&space_id],
            |r| r.get(0),
        )
        .map_err(|_| {
            AgentOpError::bad_request("missing_board_type", "no board type found in space")
                .with_hint("create a board object type in this space first")
        })?;

    let created = create_object(
        conn,
        CreateObjectInput {
            space_id,
            type_id: board_type_id,
            title: Some(title.to_string()),
            icon: None,
            folder_path: params.folder_path,
        },
    )
    .map_err(|e| AgentOpError::internal(e.to_string()))?;

    let refreshed = get_object_detail(conn, &created.object.id)
        .map_err(|e| AgentOpError::internal(e.to_string()))?;
    Ok(refreshed.object)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TextEdit {
    pub old_text: String,
    pub new_text: String,
    #[serde(default)]
    pub replace_all: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateDocParams {
    pub object_id: String,
    pub title: Option<String>,
    pub markdown: Option<String>,
    #[serde(default)]
    pub edits: Option<Vec<TextEdit>>,
    #[serde(default)]
    pub append_markdown: Option<String>,
    pub folder_path: Option<String>,
    pub expected_hash: Option<String>,
    #[serde(default)]
    pub type_key: Option<String>,
    #[serde(default)]
    pub properties: Option<Map<String, Value>>,
}

pub fn apply_text_edits(markdown: &str, edits: &[TextEdit]) -> OpResult<String> {
    let mut content = markdown.to_string();
    for (idx, edit) in edits.iter().enumerate() {
        if edit.old_text.is_empty() {
            return Err(AgentOpError::bad_request(
                "invalid_edit",
                format!("edit[{}].old_text must not be empty", idx),
            ));
        }
        let matches = content.matches(&edit.old_text).count();
        if matches == 0 {
            return Err(AgentOpError::conflict(
                "edit_not_found",
                format!("edit[{}].old_text was not found in document", idx),
            )
            .with_hint("read the current document and ensure old_text matches verbatim"));
        }
        if matches > 1 && !edit.replace_all {
            return Err(AgentOpError::conflict(
                "edit_ambiguous",
                format!(
                    "edit[{}].old_text matched {} times; provide more context or set replace_all: true",
                    idx, matches
                ),
            ));
        }
        if edit.replace_all {
            content = content.replace(&edit.old_text, &edit.new_text);
        } else {
            content = content.replacen(&edit.old_text, &edit.new_text, 1);
        }
    }
    Ok(content)
}

pub fn update_document_op(
    conn: &mut Connection,
    access: Option<&AccessContext>,
    params: UpdateDocParams,
) -> OpResult<(ObjectSummary, ObjectLookup)> {
    let object_id = params.object_id.clone();
    let space_hint = lookup_object_meta(conn, &object_id)
        .ok()
        .map(|meta| meta.space_id);
    let result = update_document_op_inner(conn, access, params);
    let space_id = result
        .as_ref()
        .ok()
        .map(|(_, meta)| meta.space_id.clone())
        .or(space_hint);
    log_op(
        conn,
        access,
        "doc.update",
        space_id.as_deref(),
        Some(&object_id),
        &result,
    );
    result
}

pub fn update_document_op_inner(
    conn: &mut Connection,
    access: Option<&AccessContext>,
    params: UpdateDocParams,
) -> OpResult<(ObjectSummary, ObjectLookup)> {
    let meta = lookup_object_meta(conn, &params.object_id)?;
    require_write(access, &meta.space_id)?;
    let object_id = meta.id.clone();

    // Check optimistic concurrency BEFORE modifying title/folder_path/type/properties too.
    if let Some(ref expected) = params.expected_hash {
        let current = get_object_detail(conn, &object_id)
            .map_err(|e| AgentOpError::internal(e.to_string()))?;
        if let Some(ref cur_hash) = current.file_hash {
            if cur_hash != expected {
                return Err(AgentOpError::conflict(
                    "hash_conflict",
                    format!(
                        "document '{}' has changed on disk (expected hash {}, current hash {})",
                        object_id, expected, cur_hash
                    ),
                ));
            }
        }
    }

    // Validate type_key and properties BEFORE applying any mutations (all-or-nothing).
    let next_type_id = match params.type_key.as_deref() {
        Some(raw) if !raw.trim().is_empty() => {
            if meta.layout == "board" {
                return Err(AgentOpError::bad_request(
                    "invalid_type",
                    "cannot change a board object into a document type",
                ));
            }
            Some(resolve_document_type_id(conn, &meta.space_id, Some(raw))?)
        }
        _ => None,
    };
    let prepared_props = match params.properties.as_ref() {
        Some(map) => validate_and_prepare_properties(conn, &meta.space_id, map)?,
        None => Vec::new(),
    };

    // Reject combining full markdown replacement with partial edits/append.
    let has_partial =
        params.edits.as_ref().is_some_and(|e| !e.is_empty()) || params.append_markdown.is_some();
    if params.markdown.is_some() && has_partial {
        return Err(AgentOpError::bad_request(
            "conflicting_edit_fields",
            "cannot combine 'markdown' with 'edits' or 'append_markdown'",
        )
        .with_hint(
            "send either 'markdown' (full replace), 'edits' (targeted patch), or 'append_markdown'",
        ));
    }

    // Resolve target markdown BEFORE mutating metadata so patch errors remain all-or-nothing.
    let next_markdown: Option<String> = if let Some(md) = params.markdown.clone() {
        Some(md)
    } else if has_partial {
        let current_md = export_object_markdown(conn, &object_id)
            .map_err(|e| AgentOpError::internal(e.to_string()))?;
        let (_, body_after) = split_frontmatter_verbatim(&current_md);
        let mut working = body_after
            .strip_prefix("\r\n")
            .or_else(|| body_after.strip_prefix('\n'))
            .unwrap_or(&body_after)
            .to_string();
        if let Some(ref edits) = params.edits {
            working = apply_text_edits(&working, edits)?;
        }
        if let Some(ref append) = params.append_markdown {
            if !working.is_empty() && !working.ends_with('\n') && !append.starts_with('\n') {
                working.push('\n');
            }
            working.push_str(append);
        }
        Some(working)
    } else {
        None
    };

    if params.title.is_some() || params.folder_path.is_some() || next_type_id.is_some() {
        update_object(
            conn,
            UpdateObjectInput {
                id: object_id.clone(),
                title: params.title,
                icon: None,
                type_id: next_type_id,
                folder_path: params.folder_path,
            },
        )
        .map_err(|e| AgentOpError::internal(e.to_string()))?;
    }

    apply_prepared_properties(conn, &object_id, &prepared_props)?;

    if let Some(md) = next_markdown.as_deref() {
        let use_force = params.expected_hash.is_none();
        save_object_blocks(
            conn,
            SaveBlocksInput {
                object_id: object_id.clone(),
                blocks: parse_markdown_to_blocks(md),
                expected_hash: params.expected_hash,
                force_overwrite: Some(use_force),
            },
        )
        .map_err(|e| {
            let msg = e.to_string();
            if msg.to_ascii_lowercase().contains("conflict") {
                AgentOpError::conflict("hash_conflict", msg)
            } else {
                AgentOpError::internal(msg)
            }
        })?;
    }

    let refreshed =
        get_object_detail(conn, &object_id).map_err(|e| AgentOpError::internal(e.to_string()))?;
    let refreshed_meta = lookup_object_meta(conn, &object_id)?;
    Ok((refreshed.object, refreshed_meta))
}

pub fn delete_object_op(
    conn: &Connection,
    access: Option<&AccessContext>,
    object_id: &str,
) -> OpResult<ObjectLookup> {
    let space_hint = lookup_object_meta(conn, object_id)
        .ok()
        .map(|meta| meta.space_id);
    let result = delete_object_op_inner(conn, access, object_id);
    let space_id = result
        .as_ref()
        .ok()
        .map(|meta| meta.space_id.clone())
        .or(space_hint);
    log_op(
        conn,
        access,
        "object.delete",
        space_id.as_deref(),
        Some(object_id),
        &result,
    );
    result
}

pub fn delete_object_op_inner(
    conn: &Connection,
    access: Option<&AccessContext>,
    object_id: &str,
) -> OpResult<ObjectLookup> {
    let meta = lookup_object_meta(conn, object_id)?;
    require_write(access, &meta.space_id)?;
    delete_object(conn, &meta.id).map_err(|e| {
        let msg = e.to_string();
        if msg.contains("failed to move file to Recycle Bin") {
            eprintln!("[agent_ops] recycle bin error: {}", msg);
            AgentOpError::conflict(
                "recycle_bin_unavailable",
                "could not move linked file to Recycle Bin",
            )
            .with_hint(
                "delete this linked object from the desktop UI or check OS Recycle Bin access",
            )
        } else {
            AgentOpError::internal(msg)
        }
    })?;
    Ok(meta)
}
