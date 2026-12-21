use crate::db::clear_audit_log;
use crate::db::export_audit_log;
use crate::db::list_audit_log_filtered;
use crate::db::AuditLogEntry;
use crate::db::AuditLogFilter;
use crate::state::{lock_conn, DbState};

#[tauri::command]
pub fn list_audit_log_cmd(
    state: tauri::State<'_, DbState>,
    limit: Option<i64>,
    before_ts: Option<i64>,
    before_id: Option<String>,
    action_prefix: Option<String>,
    result_filter: Option<String>,
) -> Result<Vec<AuditLogEntry>, String> {
    let conn = lock_conn(&state)?;
    let filter = AuditLogFilter {
        limit,
        before_ts,
        before_id,
        action_prefix,
        result: result_filter,
    };
    list_audit_log_filtered(&conn, &filter).map_err(|err| err.to_string())
}

#[tauri::command]
pub fn export_audit_log_cmd(
    state: tauri::State<'_, DbState>,
    format: String,
    action_prefix: Option<String>,
    result_filter: Option<String>,
) -> Result<String, String> {
    let conn = lock_conn(&state)?;
    export_audit_log(
        &conn,
        &format,
        action_prefix.as_deref(),
        result_filter.as_deref(),
    )
    .map_err(|err| err.to_string())
}

#[tauri::command]
pub fn clear_audit_log_cmd(state: tauri::State<'_, DbState>) -> Result<(), String> {
    let conn = lock_conn(&state)?;
    clear_audit_log(&conn)
        .map(|_| ())
        .map_err(|err| err.to_string())
}
