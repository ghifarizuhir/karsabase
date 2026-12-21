use crate::db::get_db_data_version;
use crate::db::get_setting;
use crate::db::set_setting;
use crate::state::{lock_conn, DbState};

#[tauri::command]
pub fn get_setting_cmd(
    state: tauri::State<'_, DbState>,
    key: String,
) -> Result<Option<String>, String> {
    let conn = lock_conn(&state)?;
    get_setting(&conn, &key).map_err(|err| err.to_string())
}

#[tauri::command]
pub fn set_setting_cmd(
    state: tauri::State<'_, DbState>,
    key: String,
    value_json: String,
) -> Result<(), String> {
    let conn = lock_conn(&state)?;
    set_setting(&conn, &key, &value_json).map_err(|err| err.to_string())
}

#[tauri::command]
pub fn get_db_data_version_cmd(state: tauri::State<'_, DbState>) -> Result<i64, String> {
    let conn = lock_conn(&state)?;
    get_db_data_version(&conn).map_err(|err| err.to_string())
}
