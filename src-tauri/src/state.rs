use crate::db::record_local_event;
use rusqlite::Connection;
use std::path::PathBuf;
use std::sync::Mutex;

pub struct DbState {
    pub conn: Mutex<Connection>,
}

pub struct AppDataDirState(pub PathBuf);

pub fn lock_conn<'a>(
    state: &'a tauri::State<'_, DbState>,
) -> Result<std::sync::MutexGuard<'a, Connection>, String> {
    state
        .conn
        .lock()
        .map_err(|_| "database lock poisoned".to_string())
}

pub fn record_local_audit(
    conn: &Connection,
    action: &str,
    result: &str,
    actor_id: Option<&str>,
    actor_name: Option<&str>,
    detail: serde_json::Value,
) {
    let _ = record_local_event(conn, action, result, actor_id, actor_name, detail);
}
