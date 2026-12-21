use crate::db::create_space;
use crate::db::delete_space;
use crate::db::load_workspace_snapshot_for_space;
use crate::db::update_space;
use crate::db::CreateSpaceInput;
use crate::db::Space;
use crate::db::UpdateSpaceInput;
use crate::db::WorkspaceSnapshot;
use crate::state::{lock_conn, DbState};
use crate::watcher::WatcherState;

#[tauri::command]
pub fn get_workspace_snapshot(
    state: tauri::State<'_, DbState>,
    space_id: Option<String>,
) -> Result<WorkspaceSnapshot, String> {
    let conn = lock_conn(&state)?;
    load_workspace_snapshot_for_space(&conn, space_id.as_deref()).map_err(|err| err.to_string())
}

#[tauri::command]
pub fn create_space_cmd(
    state: tauri::State<'_, DbState>,
    input: CreateSpaceInput,
) -> Result<Space, String> {
    let mut conn = lock_conn(&state)?;
    create_space(&mut conn, input).map_err(|err| err.to_string())
}

#[tauri::command]
pub fn update_space_cmd(
    state: tauri::State<'_, DbState>,
    input: UpdateSpaceInput,
) -> Result<Space, String> {
    let conn = lock_conn(&state)?;
    update_space(&conn, input).map_err(|err| err.to_string())
}

#[tauri::command]
pub fn delete_space_cmd(
    state: tauri::State<'_, DbState>,
    watcher: tauri::State<'_, WatcherState>,
    space_id: String,
) -> Result<(), String> {
    watcher.stop_if_space(&space_id);
    let conn = lock_conn(&state)?;
    delete_space(&conn, &space_id).map_err(|err| err.to_string())
}
