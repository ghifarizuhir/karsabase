pub mod agent_connect;
pub mod agent_ops;
pub mod auth;
pub mod board_ops;
pub mod db;
pub mod local_api;
pub mod mcp;
pub mod update_check;
pub mod vault;
pub mod watcher;

use agent_connect::{
    connect_agent, disconnect_agent, list_agent_integrations, AgentIntegrationStatus,
    ConnectAgentInput, ConnectAgentResult,
};

use auth::{
    create_api_key, delete_api_key, list_api_keys, revoke_api_key, ApiKeyRecord, CreateApiKeyInput,
    CreatedApiKey,
};
use local_api::{
    ApprovePairingInput, LocalApiState, LocalApiStatus, PendingPairingView, DEFAULT_LOCAL_API_PORT,
};

use db::{
    add_attachment_from_path, archive_object, check_object_disk_status, clear_audit_log,
    create_folder, create_object, create_object_type, create_property_def, create_space,
    create_view, delete_attachment, delete_folder, delete_object, delete_space, delete_view,
    export_audit_log, export_object_markdown, get_attachment_abs_path,
    get_attachment_image_data_url, get_board, get_db_data_version, get_linked_space_root,
    get_object_backlinks, get_object_detail, get_object_file_rel_path, get_setting,
    import_markdown_object, import_space_from_folder, list_archived_objects,
    list_audit_log_filtered, list_object_attachments, list_objects_with_properties,
    list_space_templates, list_views, load_workspace_snapshot_for_space, open_and_init,
    open_linked_folder_space, record_audit, record_local_event, reload_object_from_disk,
    rename_folder, resolve_db_path, save_board, save_object_blocks, search_objects,
    set_property_value, set_setting, sync_linked_space, update_object, update_space, update_view,
    AttachmentRecord, AuditLogEntry, AuditLogFilter, BacklinkItem, Block, BoardData,
    CreateObjectInput, CreateObjectTypeInput, CreatePropertyDefInput, CreateSpaceInput,
    CreateViewInput, FolderPathInput, ImportMarkdownInput, ImportSpaceFromFolderInput,
    ImportSpaceFromFolderResult, LinkedSyncResult, NewAuditLog, ObjectDetail, ObjectDiskStatus,
    ObjectSummary, ObjectType, ObjectWithProperties, OpenLinkedFolderInput, PropertyDef,
    PropertyValue, RenameFolderInput, SaveBlocksInput, SaveBoardInput, SearchResult,
    SetPropertyValueInput, Space, SpaceTemplateInfo, UpdateObjectInput, UpdateSpaceInput,
    UpdateViewInput, ViewDef, WorkspaceSnapshot,
};
use rusqlite::Connection;
use std::path::PathBuf;
use std::sync::Mutex;
use tauri::Manager;
use watcher::WatcherState;

pub struct DbState {
    pub conn: Mutex<Connection>,
}

struct AppDataDirState(PathBuf);

fn lock_conn<'a>(
    state: &'a tauri::State<'_, DbState>,
) -> Result<std::sync::MutexGuard<'a, Connection>, String> {
    state
        .conn
        .lock()
        .map_err(|_| "database lock poisoned".to_string())
}

fn record_local_audit(
    conn: &Connection,
    action: &str,
    result: &str,
    actor_id: Option<&str>,
    actor_name: Option<&str>,
    detail: serde_json::Value,
) {
    let _ = record_local_event(conn, action, result, actor_id, actor_name, detail);
}

#[tauri::command]
fn get_workspace_snapshot(
    state: tauri::State<'_, DbState>,
    space_id: Option<String>,
) -> Result<WorkspaceSnapshot, String> {
    let conn = lock_conn(&state)?;
    load_workspace_snapshot_for_space(&conn, space_id.as_deref()).map_err(|err| err.to_string())
}

#[tauri::command]
fn get_object_detail_cmd(
    state: tauri::State<'_, DbState>,
    object_id: String,
) -> Result<ObjectDetail, String> {
    let conn = lock_conn(&state)?;
    get_object_detail(&conn, &object_id).map_err(|err| err.to_string())
}

#[tauri::command]
fn create_object_cmd(
    state: tauri::State<'_, DbState>,
    watcher: tauri::State<'_, WatcherState>,
    input: CreateObjectInput,
) -> Result<ObjectDetail, String> {
    watcher.mark_self_write(None);
    let conn = lock_conn(&state)?;
    create_object(&conn, input).map_err(|err| err.to_string())
}

#[tauri::command]
fn update_object_cmd(
    state: tauri::State<'_, DbState>,
    watcher: tauri::State<'_, WatcherState>,
    input: UpdateObjectInput,
) -> Result<ObjectSummary, String> {
    if input.folder_path.is_some() {
        watcher.mark_self_write(None);
    }
    let conn = lock_conn(&state)?;
    update_object(&conn, input).map_err(|err| err.to_string())
}

#[tauri::command]
fn archive_object_cmd(
    state: tauri::State<'_, DbState>,
    object_id: String,
    archived: bool,
) -> Result<ObjectSummary, String> {
    let conn = lock_conn(&state)?;
    archive_object(&conn, &object_id, archived).map_err(|err| err.to_string())
}

#[tauri::command]
fn delete_object_cmd(
    state: tauri::State<'_, DbState>,
    watcher: tauri::State<'_, WatcherState>,
    object_id: String,
) -> Result<(), String> {
    let conn = lock_conn(&state)?;
    let rel = get_object_file_rel_path(&conn, &object_id);
    watcher.mark_self_write(rel.as_deref());
    delete_object(&conn, &object_id).map_err(|err| err.to_string())
}

#[tauri::command]
fn set_property_value_cmd(
    state: tauri::State<'_, DbState>,
    input: SetPropertyValueInput,
) -> Result<PropertyValue, String> {
    let conn = lock_conn(&state)?;
    set_property_value(&conn, input).map_err(|err| err.to_string())
}

#[tauri::command]
fn create_object_type_cmd(
    state: tauri::State<'_, DbState>,
    input: CreateObjectTypeInput,
) -> Result<ObjectType, String> {
    let conn = lock_conn(&state)?;
    create_object_type(&conn, input).map_err(|err| err.to_string())
}

#[tauri::command]
fn create_property_def_cmd(
    state: tauri::State<'_, DbState>,
    input: CreatePropertyDefInput,
) -> Result<PropertyDef, String> {
    let conn = lock_conn(&state)?;
    create_property_def(&conn, input).map_err(|err| err.to_string())
}

#[tauri::command]
fn save_object_blocks_cmd(
    state: tauri::State<'_, DbState>,
    watcher: tauri::State<'_, WatcherState>,
    input: SaveBlocksInput,
) -> Result<Vec<Block>, String> {
    let mut conn = lock_conn(&state)?;
    if let Some(rel) = get_object_file_rel_path(&conn, &input.object_id) {
        watcher.mark_self_write(Some(&rel));
    }
    save_object_blocks(&mut conn, input).map_err(|err| err.to_string())
}

#[tauri::command]
fn get_board_cmd(state: tauri::State<'_, DbState>, object_id: String) -> Result<BoardData, String> {
    let conn = lock_conn(&state)?;
    get_board(&conn, &object_id).map_err(|err| err.to_string())
}

#[tauri::command]
fn save_board_cmd(
    state: tauri::State<'_, DbState>,
    watcher: tauri::State<'_, WatcherState>,
    input: SaveBoardInput,
) -> Result<BoardData, String> {
    let conn = lock_conn(&state)?;
    if let Some(rel) = get_object_file_rel_path(&conn, &input.object_id) {
        watcher.mark_self_write(Some(&rel));
    }
    save_board(&conn, input).map_err(|err| err.to_string())
}

#[tauri::command]
fn get_object_backlinks_cmd(
    state: tauri::State<'_, DbState>,
    object_id: String,
) -> Result<Vec<BacklinkItem>, String> {
    let conn = lock_conn(&state)?;
    get_object_backlinks(&conn, &object_id).map_err(|err| err.to_string())
}

#[tauri::command]
fn search_objects_cmd(
    state: tauri::State<'_, DbState>,
    space_id: String,
    query: String,
    limit: Option<i64>,
) -> Result<Vec<SearchResult>, String> {
    let conn = lock_conn(&state)?;
    search_objects(&conn, &space_id, &query, limit).map_err(|err| err.to_string())
}

#[tauri::command]
fn list_objects_with_properties_cmd(
    state: tauri::State<'_, DbState>,
    space_id: String,
    type_id: Option<String>,
) -> Result<Vec<ObjectWithProperties>, String> {
    let conn = lock_conn(&state)?;
    list_objects_with_properties(&conn, &space_id, type_id.as_deref())
        .map_err(|err| err.to_string())
}

#[tauri::command]
fn list_views_cmd(
    state: tauri::State<'_, DbState>,
    space_id: String,
    source_type_id: Option<String>,
) -> Result<Vec<ViewDef>, String> {
    let conn = lock_conn(&state)?;
    list_views(&conn, &space_id, source_type_id.as_deref()).map_err(|err| err.to_string())
}

#[tauri::command]
fn create_view_cmd(
    state: tauri::State<'_, DbState>,
    input: CreateViewInput,
) -> Result<ViewDef, String> {
    let conn = lock_conn(&state)?;
    create_view(&conn, input).map_err(|err| err.to_string())
}

#[tauri::command]
fn update_view_cmd(
    state: tauri::State<'_, DbState>,
    input: UpdateViewInput,
) -> Result<ViewDef, String> {
    let conn = lock_conn(&state)?;
    update_view(&conn, input).map_err(|err| err.to_string())
}

#[tauri::command]
fn delete_view_cmd(state: tauri::State<'_, DbState>, view_id: String) -> Result<(), String> {
    let conn = lock_conn(&state)?;
    delete_view(&conn, &view_id).map_err(|err| err.to_string())
}

#[tauri::command]
fn list_space_templates_cmd() -> Vec<SpaceTemplateInfo> {
    list_space_templates()
}

#[tauri::command]
fn list_attachments_cmd(
    state: tauri::State<'_, DbState>,
    object_id: String,
) -> Result<Vec<AttachmentRecord>, String> {
    let conn = lock_conn(&state)?;
    list_object_attachments(&conn, &object_id).map_err(|err| err.to_string())
}

#[tauri::command]
fn attach_file_cmd(
    state: tauri::State<'_, DbState>,
    data_dir: tauri::State<'_, AppDataDirState>,
    object_id: String,
    source_path: String,
) -> Result<AttachmentRecord, String> {
    let conn = lock_conn(&state)?;
    let rec = add_attachment_from_path(
        &conn,
        &data_dir.0,
        &object_id,
        std::path::Path::new(&source_path),
    )
    .map_err(|err| err.to_string())?;
    record_local_audit(
        &conn,
        "attachment.add",
        "ok",
        None,
        None,
        serde_json::json!({ "space_id": rec.space_id, "object_id": rec.object_id, "attachment_id": rec.id, "mime_type": rec.mime_type, "size_bytes": rec.size_bytes }),
    );
    Ok(rec)
}

#[tauri::command]
fn delete_attachment_cmd(
    state: tauri::State<'_, DbState>,
    data_dir: tauri::State<'_, AppDataDirState>,
    attachment_id: String,
) -> Result<(), String> {
    let conn = lock_conn(&state)?;
    let rec =
        delete_attachment(&conn, &data_dir.0, &attachment_id).map_err(|err| err.to_string())?;
    record_local_audit(
        &conn,
        "attachment.delete",
        "ok",
        None,
        None,
        serde_json::json!({ "space_id": rec.space_id, "object_id": rec.object_id, "attachment_id": rec.id }),
    );
    Ok(())
}

#[tauri::command]
fn open_attachment_cmd(
    state: tauri::State<'_, DbState>,
    data_dir: tauri::State<'_, AppDataDirState>,
    attachment_id: String,
) -> Result<(), String> {
    let conn = lock_conn(&state)?;
    let (_, abs_path) = get_attachment_abs_path(&conn, &data_dir.0, &attachment_id)
        .map_err(|err| err.to_string())?;
    drop(conn);

    #[cfg(target_os = "windows")]
    let spawn_res = std::process::Command::new("explorer.exe")
        .arg(&abs_path)
        .spawn();
    #[cfg(target_os = "macos")]
    let spawn_res = std::process::Command::new("open").arg(&abs_path).spawn();
    #[cfg(all(unix, not(target_os = "macos")))]
    let spawn_res = std::process::Command::new("xdg-open")
        .arg(&abs_path)
        .spawn();

    spawn_res
        .map(|_| ())
        .map_err(|err| format!("failed to open attachment: {}", err))
}

#[tauri::command]
fn get_attachment_preview_cmd(
    state: tauri::State<'_, DbState>,
    data_dir: tauri::State<'_, AppDataDirState>,
    attachment_id: String,
) -> Result<String, String> {
    let conn = lock_conn(&state)?;
    get_attachment_image_data_url(&conn, &data_dir.0, &attachment_id).map_err(|err| err.to_string())
}

#[tauri::command]
fn create_space_cmd(
    state: tauri::State<'_, DbState>,
    input: CreateSpaceInput,
) -> Result<Space, String> {
    let mut conn = lock_conn(&state)?;
    create_space(&mut conn, input).map_err(|err| err.to_string())
}

#[tauri::command]
fn update_space_cmd(
    state: tauri::State<'_, DbState>,
    input: UpdateSpaceInput,
) -> Result<Space, String> {
    let conn = lock_conn(&state)?;
    update_space(&conn, input).map_err(|err| err.to_string())
}

#[tauri::command]
fn delete_space_cmd(
    state: tauri::State<'_, DbState>,
    watcher: tauri::State<'_, WatcherState>,
    space_id: String,
) -> Result<(), String> {
    watcher.stop_if_space(&space_id);
    let conn = lock_conn(&state)?;
    delete_space(&conn, &space_id).map_err(|err| err.to_string())
}

#[tauri::command]
fn list_archived_objects_cmd(
    state: tauri::State<'_, DbState>,
    space_id: String,
) -> Result<Vec<ObjectSummary>, String> {
    let conn = lock_conn(&state)?;
    list_archived_objects(&conn, &space_id).map_err(|err| err.to_string())
}

#[tauri::command]
fn export_object_markdown_cmd(
    state: tauri::State<'_, DbState>,
    object_id: String,
) -> Result<String, String> {
    let conn = lock_conn(&state)?;
    export_object_markdown(&conn, &object_id).map_err(|err| err.to_string())
}

#[tauri::command]
fn get_setting_cmd(
    state: tauri::State<'_, DbState>,
    key: String,
) -> Result<Option<String>, String> {
    let conn = lock_conn(&state)?;
    get_setting(&conn, &key).map_err(|err| err.to_string())
}

#[tauri::command]
fn set_setting_cmd(
    state: tauri::State<'_, DbState>,
    key: String,
    value_json: String,
) -> Result<(), String> {
    let conn = lock_conn(&state)?;
    set_setting(&conn, &key, &value_json).map_err(|err| err.to_string())
}

#[tauri::command]
fn import_markdown_object_cmd(
    state: tauri::State<'_, DbState>,
    input: ImportMarkdownInput,
) -> Result<ObjectDetail, String> {
    let mut conn = lock_conn(&state)?;
    import_markdown_object(&mut conn, input).map_err(|err| err.to_string())
}

#[tauri::command]
fn import_space_from_folder_cmd(
    state: tauri::State<'_, DbState>,
    input: ImportSpaceFromFolderInput,
) -> Result<ImportSpaceFromFolderResult, String> {
    let mut conn = lock_conn(&state)?;
    import_space_from_folder(&mut conn, input).map_err(|err| err.to_string())
}

#[tauri::command]
fn create_folder_cmd(
    state: tauri::State<'_, DbState>,
    watcher: tauri::State<'_, WatcherState>,
    input: FolderPathInput,
) -> Result<String, String> {
    watcher.mark_self_write(Some(&input.path));
    let conn = lock_conn(&state)?;
    create_folder(&conn, input).map_err(|err| err.to_string())
}

#[tauri::command]
fn rename_folder_cmd(
    state: tauri::State<'_, DbState>,
    watcher: tauri::State<'_, WatcherState>,
    input: RenameFolderInput,
) -> Result<String, String> {
    watcher.mark_self_write(None);
    let mut conn = lock_conn(&state)?;
    rename_folder(&mut conn, input).map_err(|err| err.to_string())
}

#[tauri::command]
fn delete_folder_cmd(
    state: tauri::State<'_, DbState>,
    watcher: tauri::State<'_, WatcherState>,
    input: FolderPathInput,
) -> Result<(), String> {
    watcher.mark_self_write(None);
    let mut conn = lock_conn(&state)?;
    delete_folder(&mut conn, input).map_err(|err| err.to_string())
}

#[tauri::command]
fn open_linked_folder_space_cmd(
    state: tauri::State<'_, DbState>,
    input: OpenLinkedFolderInput,
) -> Result<LinkedSyncResult, String> {
    let mut conn = lock_conn(&state)?;
    open_linked_folder_space(&mut conn, input).map_err(|err| err.to_string())
}

#[tauri::command]
fn sync_linked_space_cmd(
    state: tauri::State<'_, DbState>,
    space_id: String,
    preserve_object_id: Option<String>,
) -> Result<LinkedSyncResult, String> {
    let mut conn = lock_conn(&state)?;
    sync_linked_space(&mut conn, &space_id, preserve_object_id.as_deref())
        .map_err(|err| err.to_string())
}

#[tauri::command]
fn watch_linked_space_cmd(
    app: tauri::AppHandle,
    state: tauri::State<'_, DbState>,
    watcher: tauri::State<'_, WatcherState>,
    space_id: String,
) -> Result<bool, String> {
    let root_opt = {
        let conn = lock_conn(&state)?;
        get_linked_space_root(&conn, &space_id).map_err(|err| err.to_string())?
    };
    let Some(root) = root_opt else {
        watcher.stop();
        return Ok(false);
    };
    watcher.watch_space(app, space_id, PathBuf::from(root))?;
    Ok(true)
}

#[tauri::command]
fn unwatch_linked_space_cmd(watcher: tauri::State<'_, WatcherState>) -> Result<(), String> {
    watcher.stop();
    Ok(())
}

#[tauri::command]
fn check_object_disk_status_cmd(
    state: tauri::State<'_, DbState>,
    object_id: String,
) -> Result<ObjectDiskStatus, String> {
    let conn = lock_conn(&state)?;
    check_object_disk_status(&conn, &object_id).map_err(|err| err.to_string())
}

#[tauri::command]
fn reload_object_from_disk_cmd(
    state: tauri::State<'_, DbState>,
    object_id: String,
) -> Result<ObjectDetail, String> {
    let mut conn = lock_conn(&state)?;
    reload_object_from_disk(&mut conn, &object_id).map_err(|err| err.to_string())
}

#[tauri::command]
fn list_api_keys_cmd(state: tauri::State<'_, DbState>) -> Result<Vec<ApiKeyRecord>, String> {
    let conn = lock_conn(&state)?;
    list_api_keys(&conn).map_err(|err| err.to_string())
}

#[tauri::command]
fn create_api_key_cmd(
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
fn revoke_api_key_cmd(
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
fn delete_api_key_cmd(state: tauri::State<'_, DbState>, id: String) -> Result<(), String> {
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

#[tauri::command]
fn get_local_api_status_cmd(
    local_api: tauri::State<'_, LocalApiState>,
) -> Result<LocalApiStatus, String> {
    Ok(local_api.status())
}

#[tauri::command]
fn set_local_api_enabled_cmd(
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
fn get_db_data_version_cmd(state: tauri::State<'_, DbState>) -> Result<i64, String> {
    let conn = lock_conn(&state)?;
    get_db_data_version(&conn).map_err(|err| err.to_string())
}

#[tauri::command]
async fn check_for_update_cmd(
    app: tauri::AppHandle,
    state: tauri::State<'_, DbState>,
    force: Option<bool>,
) -> Result<update_check::UpdateCheckResult, String> {
    let force = force.unwrap_or(false);
    let current_version = app.package_info().version.to_string();
    let now = update_check::unix_now();
    let cached = {
        let conn = lock_conn(&state)?;
        update_check::load_cache(&conn)
    };

    if !force {
        if let Some(cache) = cached.as_ref() {
            if update_check::is_cache_fresh(cache.last_checked_at, now) {
                return Ok(update_check::result_from_cache(
                    cache,
                    &current_version,
                    true,
                ));
            }
        }
    }

    match update_check::fetch_latest_release(&current_version).await {
        Ok(cache) => {
            if let Ok(conn) = lock_conn(&state) {
                if let Err(err) = update_check::save_cache(&conn, &cache) {
                    eprintln!("failed to persist update check cache: {}", err);
                }
            }
            Ok(update_check::result_from_cache(
                &cache,
                &current_version,
                false,
            ))
        }
        Err(err) => {
            // Offline / GitHub unreachable: keep showing a previously known
            // newer version instead of making the button flicker away.
            if let Some(cache) = cached.as_ref() {
                let cached_result = update_check::result_from_cache(cache, &current_version, true);
                if cached_result.available {
                    return Ok(cached_result);
                }
            }
            Err(err)
        }
    }
}

#[tauri::command]
fn open_release_page_cmd(url: String) -> Result<(), String> {
    update_check::open_release_page(&url)
}

#[tauri::command]
fn list_pending_pairings_cmd(
    local_api: tauri::State<'_, LocalApiState>,
) -> Result<Vec<PendingPairingView>, String> {
    Ok(local_api.list_pending_pairings())
}

#[tauri::command]
fn approve_pairing_cmd(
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
fn reject_pairing_cmd(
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

#[tauri::command]
fn list_audit_log_cmd(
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
fn export_audit_log_cmd(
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
fn clear_audit_log_cmd(state: tauri::State<'_, DbState>) -> Result<(), String> {
    let conn = lock_conn(&state)?;
    clear_audit_log(&conn)
        .map(|_| ())
        .map_err(|err| err.to_string())
}

#[tauri::command]
fn list_agent_integrations_cmd() -> Result<Vec<AgentIntegrationStatus>, String> {
    Ok(list_agent_integrations())
}

#[tauri::command]
fn connect_agent_cmd(
    state: tauri::State<'_, DbState>,
    local_api: tauri::State<'_, LocalApiState>,
    input: ConnectAgentInput,
) -> Result<ConnectAgentResult, String> {
    let conn = lock_conn(&state)?;
    let db_path = local_api.get_db_path();
    let agent_id = input.agent_id.clone();
    let result = connect_agent(&conn, db_path.as_deref(), input);
    match &result {
        Ok(connected) => record_local_audit(
            &conn,
            "agent.connect",
            "ok",
            Some(&connected.agent.id),
            Some(&connected.agent.name),
            serde_json::json!({
                "agent_id": connected.agent.id,
                "key_id": connected.key.id,
                "access": connected.key.access,
                "allowed_space_ids": connected.key.allowed_space_ids,
            }),
        ),
        Err(err) => record_local_audit(
            &conn,
            "agent.connect",
            "error",
            Some(&agent_id),
            None,
            serde_json::json!({ "reason": err }),
        ),
    }
    result
}

#[tauri::command]
fn disconnect_agent_cmd(
    state: tauri::State<'_, DbState>,
    agent_id: String,
) -> Result<AgentIntegrationStatus, String> {
    let conn = lock_conn(&state)?;
    let result = disconnect_agent(&conn, &agent_id);
    match &result {
        Ok(status) => record_local_audit(
            &conn,
            "agent.disconnect",
            "ok",
            Some(&status.id),
            Some(&status.name),
            serde_json::json!({}),
        ),
        Err(err) => record_local_audit(
            &conn,
            "agent.disconnect",
            "error",
            Some(&agent_id),
            None,
            serde_json::json!({ "reason": err }),
        ),
    }
    result
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let app_data = app.path().app_data_dir().ok();
            let db_path = resolve_db_path(app_data.as_deref());
            let conn = open_and_init(&db_path)?;
            let auto_enable = get_setting(&conn, "local_api_enabled")
                .ok()
                .flatten()
                .map(|v| v == "true")
                .unwrap_or(false);
            let saved_port = get_setting(&conn, "local_api_port")
                .ok()
                .flatten()
                .and_then(|v| v.parse::<u16>().ok())
                .unwrap_or(DEFAULT_LOCAL_API_PORT);

            let data_dir = db_path
                .parent()
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("."));
            app.manage(DbState {
                conn: Mutex::new(conn),
            });
            app.manage(AppDataDirState(data_dir));
            app.manage(WatcherState::default());

            let local_api_state = LocalApiState::default();
            local_api_state.set_db_path(db_path);
            local_api_state.set_configured_port(saved_port);
            if auto_enable {
                let _ = local_api_state.start(app.handle().clone(), saved_port);
            }
            app.manage(local_api_state);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_workspace_snapshot,
            get_object_detail_cmd,
            create_object_cmd,
            update_object_cmd,
            archive_object_cmd,
            delete_object_cmd,
            set_property_value_cmd,
            create_object_type_cmd,
            create_property_def_cmd,
            save_object_blocks_cmd,
            get_board_cmd,
            save_board_cmd,
            get_object_backlinks_cmd,
            search_objects_cmd,
            list_objects_with_properties_cmd,
            list_views_cmd,
            create_view_cmd,
            update_view_cmd,
            delete_view_cmd,
            list_space_templates_cmd,
            list_attachments_cmd,
            attach_file_cmd,
            delete_attachment_cmd,
            open_attachment_cmd,
            get_attachment_preview_cmd,
            create_space_cmd,
            update_space_cmd,
            delete_space_cmd,
            list_archived_objects_cmd,
            export_object_markdown_cmd,
            import_markdown_object_cmd,
            import_space_from_folder_cmd,
            create_folder_cmd,
            rename_folder_cmd,
            delete_folder_cmd,
            open_linked_folder_space_cmd,
            sync_linked_space_cmd,
            watch_linked_space_cmd,
            unwatch_linked_space_cmd,
            check_object_disk_status_cmd,
            reload_object_from_disk_cmd,
            get_setting_cmd,
            set_setting_cmd,
            list_api_keys_cmd,
            clear_audit_log_cmd,
            list_audit_log_cmd,
            export_audit_log_cmd,
            create_api_key_cmd,
            revoke_api_key_cmd,
            delete_api_key_cmd,
            get_local_api_status_cmd,
            set_local_api_enabled_cmd,
            get_db_data_version_cmd,
            check_for_update_cmd,
            open_release_page_cmd,
            list_pending_pairings_cmd,
            approve_pairing_cmd,
            reject_pairing_cmd,
            list_agent_integrations_cmd,
            connect_agent_cmd,
            disconnect_agent_cmd,
        ])
        .run(tauri::generate_context!())
        .expect("error while running karsabase");
}
