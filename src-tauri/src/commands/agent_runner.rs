use crate::agent_runner::adapters::{detect_adapters, list_adapter_models, AgentAdapterInfo};
use crate::agent_runner::git_diff::{get_repo_git_status, RepoGitStatus};
use crate::agent_runner::secrets::{
    delete_agent_secret, list_agent_secrets, set_agent_secret, AgentSecretStatus,
};
use crate::agent_runner::AgentRunnerState;
use crate::db::{
    get_agent_run_events, list_agent_runs, AgentRunEventRecord, AgentRunRecord, StartAgentRunInput,
};
use crate::state::{lock_conn, record_local_audit, AppDataDirState, DbState};
use std::path::Path;

#[tauri::command]
pub fn detect_agent_adapters_cmd() -> Result<Vec<AgentAdapterInfo>, String> {
    Ok(detect_adapters())
}

#[tauri::command]
pub fn list_agent_models_cmd(adapter: String) -> Result<Vec<String>, String> {
    Ok(list_adapter_models(&adapter))
}

#[tauri::command]
pub fn start_agent_run_cmd(
    app: tauri::AppHandle,
    runner: tauri::State<'_, AgentRunnerState>,
    input: StartAgentRunInput,
) -> Result<AgentRunRecord, String> {
    runner.start_run(app, input)
}

#[tauri::command]
pub fn reply_agent_run_cmd(
    app: tauri::AppHandle,
    runner: tauri::State<'_, AgentRunnerState>,
    run_id: String,
    message: String,
) -> Result<AgentRunRecord, String> {
    runner.reply_run(app, &run_id, &message)
}

#[tauri::command]
pub fn cancel_agent_run_cmd(
    runner: tauri::State<'_, AgentRunnerState>,
    run_id: String,
) -> Result<AgentRunRecord, String> {
    runner.cancel_run(&run_id)
}

#[tauri::command]
pub fn list_agent_runs_cmd(
    state: tauri::State<'_, DbState>,
    space_id: String,
    limit: Option<i64>,
) -> Result<Vec<AgentRunRecord>, String> {
    let conn = lock_conn(&state)?;
    list_agent_runs(&conn, &space_id, limit).map_err(|err| err.to_string())
}

#[tauri::command]
pub fn get_agent_run_events_cmd(
    state: tauri::State<'_, DbState>,
    run_id: String,
    after_id: Option<i64>,
) -> Result<Vec<AgentRunEventRecord>, String> {
    let conn = lock_conn(&state)?;
    get_agent_run_events(&conn, &run_id, after_id).map_err(|err| err.to_string())
}

#[tauri::command]
pub fn get_repo_git_diff_stat_cmd(
    state: tauri::State<'_, DbState>,
    space_id: String,
) -> Result<RepoGitStatus, String> {
    let repo_root: Option<String> = {
        let conn = lock_conn(&state)?;
        conn.query_row(
            "SELECT repo_root FROM spaces WHERE id = ?1",
            [&space_id],
            |r| r.get(0),
        )
        .map_err(|err| err.to_string())?
    };
    let Some(root) = repo_root.filter(|s| !s.trim().is_empty()) else {
        return Ok(RepoGitStatus::not_a_repo());
    };
    Ok(get_repo_git_status(Path::new(&root)))
}

#[tauri::command]
pub fn list_agent_secrets_cmd(
    data_dir: tauri::State<'_, AppDataDirState>,
) -> Result<Vec<AgentSecretStatus>, String> {
    Ok(list_agent_secrets(&data_dir.0))
}

#[tauri::command]
pub fn set_agent_secret_cmd(
    state: tauri::State<'_, DbState>,
    data_dir: tauri::State<'_, AppDataDirState>,
    key: String,
    value: String,
) -> Result<Vec<AgentSecretStatus>, String> {
    set_agent_secret(&data_dir.0, &key, &value)?;
    if let Ok(conn) = lock_conn(&state) {
        record_local_audit(
            &conn,
            "agent_secret.set",
            "ok",
            None,
            None,
            serde_json::json!({ "key": key.trim() }),
        );
    }
    Ok(list_agent_secrets(&data_dir.0))
}

#[tauri::command]
pub fn delete_agent_secret_cmd(
    state: tauri::State<'_, DbState>,
    data_dir: tauri::State<'_, AppDataDirState>,
    key: String,
) -> Result<Vec<AgentSecretStatus>, String> {
    delete_agent_secret(&data_dir.0, &key)?;
    if let Ok(conn) = lock_conn(&state) {
        record_local_audit(
            &conn,
            "agent_secret.delete",
            "ok",
            None,
            None,
            serde_json::json!({ "key": key.trim() }),
        );
    }
    Ok(list_agent_secrets(&data_dir.0))
}
