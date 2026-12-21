use super::access::{log_op, lookup_object_meta, require_read, require_write, ObjectLookup};
use super::error::{AgentOpError, OpResult};
use crate::auth::AccessContext;
use crate::board_ops::apply_board_ops;
use crate::board_ops::inspect_board_summary;
use crate::board_ops::BoardMutationOp;
use crate::db::get_board;
use crate::db::save_board;
use crate::db::SaveBoardInput;
use rusqlite::Connection;
use serde_json::json;
use serde_json::Value;

pub fn inspect_board_op(
    conn: &Connection,
    access: Option<&AccessContext>,
    object_id: &str,
) -> OpResult<(ObjectLookup, Value)> {
    let meta = lookup_object_meta(conn, object_id)?;
    require_read(access, &meta.space_id)?;
    if meta.layout != "board" {
        return Err(AgentOpError::bad_request(
            "not_a_board",
            format!(
                "object '{}' is not a board (layout: {})",
                meta.id, meta.layout
            ),
        )
        .with_hint("use GET /v1/objects/:id to read document objects"));
    }
    let board = get_board(conn, &meta.id).map_err(|e| AgentOpError::internal(e.to_string()))?;
    let summary = inspect_board_summary(&board.doc_json, &meta.title, board.schema_version)
        .map_err(AgentOpError::internal)?;
    let payload = json!({
        "id": meta.id,
        "object_id": meta.id,
        "layout": meta.layout,
        "title": meta.title,
        "summary": summary,
    });
    Ok((meta, payload))
}

pub fn mutate_board_op(
    conn: &Connection,
    access: Option<&AccessContext>,
    object_id: &str,
    ops: &[BoardMutationOp],
) -> OpResult<(ObjectLookup, Value)> {
    let space_hint = lookup_object_meta(conn, object_id)
        .ok()
        .map(|meta| meta.space_id);
    let result = mutate_board_op_inner(conn, access, object_id, ops);
    let space_id = result
        .as_ref()
        .ok()
        .map(|(meta, _)| meta.space_id.clone())
        .or(space_hint);
    log_op(
        conn,
        access,
        "board.mutate",
        space_id.as_deref(),
        Some(object_id),
        &result,
    );
    result
}

pub fn mutate_board_op_inner(
    conn: &Connection,
    access: Option<&AccessContext>,
    object_id: &str,
    ops: &[BoardMutationOp],
) -> OpResult<(ObjectLookup, Value)> {
    let meta = lookup_object_meta(conn, object_id)?;
    require_write(access, &meta.space_id)?;
    if meta.layout != "board" {
        return Err(AgentOpError::bad_request(
            "not_a_board",
            format!(
                "object '{}' is not a board (layout: {})",
                meta.id, meta.layout
            ),
        )
        .with_hint("use PATCH /v1/objects/:id for document objects"));
    }
    let current = get_board(conn, &meta.id).map_err(|e| AgentOpError::internal(e.to_string()))?;
    let (next_doc, touched) =
        apply_board_ops(&current.doc_json, &meta.title, current.schema_version, ops)
            .map_err(|e| AgentOpError::bad_request("invalid_ops", e))?;
    let saved = save_board(
        conn,
        SaveBoardInput {
            object_id: meta.id.clone(),
            doc_json: next_doc,
            schema_version: Some(current.schema_version),
        },
    )
    .map_err(|e| AgentOpError::internal(e.to_string()))?;
    let payload = json!({
        "id": meta.id,
        "object_id": meta.id,
        "updated_at": saved.updated_at,
        "element_ids": touched,
    });
    Ok((meta, payload))
}
