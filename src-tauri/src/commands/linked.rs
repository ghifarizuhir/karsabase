use crate::db::check_object_disk_status;
use crate::db::get_linked_space_root;
use crate::db::open_linked_folder_space;
use crate::db::reload_object_from_disk;
use crate::db::sync_linked_space;
use crate::db::LinkedSyncResult;
use crate::db::ObjectDetail;
use crate::db::ObjectDiskStatus;
use crate::db::OpenLinkedFolderInput;
use crate::state::{lock_conn, DbState};
use crate::watcher::WatcherState;
use std::path::PathBuf;

#[tauri::command]
pub fn open_linked_folder_space_cmd(
    state: tauri::State<'_, DbState>,
    input: OpenLinkedFolderInput,
) -> Result<LinkedSyncResult, String> {
    let mut conn = lock_conn(&state)?;
    open_linked_folder_space(&mut conn, input).map_err(|err| err.to_string())
}

#[tauri::command]
pub fn sync_linked_space_cmd(
    state: tauri::State<'_, DbState>,
    space_id: String,
    preserve_object_id: Option<String>,
) -> Result<LinkedSyncResult, String> {
    let mut conn = lock_conn(&state)?;
    sync_linked_space(&mut conn, &space_id, preserve_object_id.as_deref())
        .map_err(|err| err.to_string())
}

#[tauri::command]
pub fn watch_linked_space_cmd(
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
pub fn unwatch_linked_space_cmd(watcher: tauri::State<'_, WatcherState>) -> Result<(), String> {
    watcher.stop();
    Ok(())
}

#[tauri::command]
pub fn check_object_disk_status_cmd(
    state: tauri::State<'_, DbState>,
    object_id: String,
) -> Result<ObjectDiskStatus, String> {
    let conn = lock_conn(&state)?;
    check_object_disk_status(&conn, &object_id).map_err(|err| err.to_string())
}

#[tauri::command]
pub fn reload_object_from_disk_cmd(
    state: tauri::State<'_, DbState>,
    object_id: String,
) -> Result<ObjectDetail, String> {
    let mut conn = lock_conn(&state)?;
    reload_object_from_disk(&mut conn, &object_id).map_err(|err| err.to_string())
}
