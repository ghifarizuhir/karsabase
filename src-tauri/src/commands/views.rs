use crate::db::create_view;
use crate::db::delete_view;
use crate::db::list_views;
use crate::db::update_view;
use crate::db::CreateViewInput;
use crate::db::UpdateViewInput;
use crate::db::ViewDef;
use crate::state::{lock_conn, DbState};

#[tauri::command]
pub fn list_views_cmd(
    state: tauri::State<'_, DbState>,
    space_id: String,
    source_type_id: Option<String>,
) -> Result<Vec<ViewDef>, String> {
    let conn = lock_conn(&state)?;
    list_views(&conn, &space_id, source_type_id.as_deref()).map_err(|err| err.to_string())
}

#[tauri::command]
pub fn create_view_cmd(
    state: tauri::State<'_, DbState>,
    input: CreateViewInput,
) -> Result<ViewDef, String> {
    let conn = lock_conn(&state)?;
    create_view(&conn, input).map_err(|err| err.to_string())
}

#[tauri::command]
pub fn update_view_cmd(
    state: tauri::State<'_, DbState>,
    input: UpdateViewInput,
) -> Result<ViewDef, String> {
    let conn = lock_conn(&state)?;
    update_view(&conn, input).map_err(|err| err.to_string())
}

#[tauri::command]
pub fn delete_view_cmd(state: tauri::State<'_, DbState>, view_id: String) -> Result<(), String> {
    let conn = lock_conn(&state)?;
    delete_view(&conn, &view_id).map_err(|err| err.to_string())
}
