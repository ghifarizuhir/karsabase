use crate::auth::ApiKeyRecord;
use crate::db::record_audit;
use crate::db::set_setting;
use crate::db::NewAuditLog;
use crate::local_api::ApprovePairingInput;
use crate::local_api::LocalApiState;
use crate::local_api::LocalApiStatus;
use crate::local_api::PendingPairingView;
use crate::state::{lock_conn, record_local_audit, DbState};

#[tauri::command]
pub fn get_local_api_status_cmd(
    local_api: tauri::State<'_, LocalApiState>,
) -> Result<LocalApiStatus, String> {
    Ok(local_api.status())
}

#[tauri::command]
pub fn set_local_api_enabled_cmd(
    app_handle: tauri::AppHandle,
    state: tauri::State<'_, DbState>,
    local_api: tauri::State<'_, LocalApiState>,
    enabled: bool,
    port: Option<u16>,
) -> Result<LocalApiStatus, String> {
    let target_port = port.unwrap_or_else(|| local_api.configured_port());
    local_api.set_configured_port(target_port);
    let action = if enabled {
        "local_api.enable"
    } else {
        "local_api.disable"
    };
    let status_result: Result<LocalApiStatus, String> = if enabled {
        local_api.start(app_handle, target_port)
    } else {
        Ok(local_api.stop())
    };
    if let Ok(conn) = lock_conn(&state) {
        let mut detail = serde_json::json!({ "port": target_port });
        let audit_result = match &status_result {
            Ok(_) => {
                let _ = set_setting(
                    &conn,
                    "local_api_enabled",
                    if enabled { "true" } else { "false" },
                );
                let _ = set_setting(&conn, "local_api_port", &target_port.to_string());
                "ok"
            }
            Err(err) => {
                detail["reason"] = serde_json::json!(err);
                "error"
            }
        };
        record_local_audit(&conn, action, audit_result, None, None, detail);
    }
    status_result
}

#[tauri::command]
pub fn list_pending_pairings_cmd(
    local_api: tauri::State<'_, LocalApiState>,
) -> Result<Vec<PendingPairingView>, String> {
    Ok(local_api.list_pending_pairings())
}

#[tauri::command]
pub fn approve_pairing_cmd(
    state: tauri::State<'_, DbState>,
    local_api: tauri::State<'_, LocalApiState>,
    input: ApprovePairingInput,
) -> Result<ApiKeyRecord, String> {
    let conn = lock_conn(&state)?;
    let request_id = input.request_id.clone();
    let result = local_api.approve_pairing(&conn, input);
    let mut entry = NewAuditLog::new(
        "local",
        "pairing.approve",
        if result.is_ok() { "ok" } else { "error" },
    );
    entry.actor_id = Some(request_id);
    if let Err(err) = &result {
        entry.detail = serde_json::json!({ "reason": err });
    }
    let _ = record_audit(&conn, &entry);
    result
}

#[tauri::command]
pub fn reject_pairing_cmd(
    state: tauri::State<'_, DbState>,
    local_api: tauri::State<'_, LocalApiState>,
    request_id: String,
) -> Result<(), String> {
    let conn = lock_conn(&state)?;
    let result = local_api.reject_pairing(&request_id);
    let mut entry = NewAuditLog::new(
        "local",
        "pairing.reject",
        if result.is_ok() { "ok" } else { "error" },
    );
    entry.actor_id = Some(request_id);
    if let Err(err) = &result {
        entry.detail = serde_json::json!({ "reason": err });
    }
    let _ = record_audit(&conn, &entry);
    result
}
