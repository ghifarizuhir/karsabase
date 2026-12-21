use crate::auth::create_api_key;
use crate::auth::delete_api_key;
use crate::auth::list_api_keys;
use crate::auth::revoke_api_key;
use crate::auth::ApiKeyRecord;
use crate::auth::CreateApiKeyInput;
use crate::auth::CreatedApiKey;
use crate::state::{lock_conn, record_local_audit, DbState};

#[tauri::command]
pub fn list_api_keys_cmd(state: tauri::State<'_, DbState>) -> Result<Vec<ApiKeyRecord>, String> {
    let conn = lock_conn(&state)?;
    list_api_keys(&conn).map_err(|err| err.to_string())
}

#[tauri::command]
pub fn create_api_key_cmd(
    state: tauri::State<'_, DbState>,
    input: CreateApiKeyInput,
) -> Result<CreatedApiKey, String> {
    let conn = lock_conn(&state)?;
    let result = create_api_key(&conn, input);
    match &result {
        Ok(created) => record_local_audit(
            &conn,
            "apikey.create",
            "ok",
            Some(&created.key.id),
            Some(&created.key.name),
            serde_json::json!({
                "prefix": created.key.key_prefix,
                "access": created.key.access,
                "allowed_space_ids": created.key.allowed_space_ids,
                "expires_at": created.key.expires_at,
            }),
        ),
        Err(err) => record_local_audit(
            &conn,
            "apikey.create",
            "error",
            None,
            None,
            serde_json::json!({ "reason": err.to_string() }),
        ),
    }
    result.map_err(|err| err.to_string())
}

#[tauri::command]
pub fn revoke_api_key_cmd(
    state: tauri::State<'_, DbState>,
    id: String,
) -> Result<ApiKeyRecord, String> {
    let conn = lock_conn(&state)?;
    let result = revoke_api_key(&conn, &id);
    match &result {
        Ok(record) => record_local_audit(
            &conn,
            "apikey.revoke",
            "ok",
            Some(&record.id),
            Some(&record.name),
            serde_json::json!({
                "access": record.access,
                "allowed_space_ids": record.allowed_space_ids,
            }),
        ),
        Err(err) => record_local_audit(
            &conn,
            "apikey.revoke",
            "error",
            Some(&id),
            None,
            serde_json::json!({ "reason": err.to_string() }),
        ),
    }
    result.map_err(|err| err.to_string())
}

#[tauri::command]
pub fn delete_api_key_cmd(state: tauri::State<'_, DbState>, id: String) -> Result<(), String> {
    let conn = lock_conn(&state)?;
    let result = delete_api_key(&conn, &id);
    match &result {
        Ok(()) => record_local_audit(
            &conn,
            "apikey.delete",
            "ok",
            Some(&id),
            None,
            serde_json::json!({}),
        ),
        Err(err) => record_local_audit(
            &conn,
            "apikey.delete",
            "error",
            Some(&id),
            None,
            serde_json::json!({ "reason": err.to_string() }),
        ),
    }
    result.map_err(|err| err.to_string())
}
