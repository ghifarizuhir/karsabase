pub mod adapters;
pub mod events;
pub mod git_diff;
pub mod process_guard;
pub mod prompts;
pub mod secrets;

use crate::auth::{create_ephemeral_run_key, revoke_api_key};
use crate::db::{
    append_agent_run_event, finish_agent_run, get_agent_run, insert_agent_run,
    mark_agent_run_running, open_existing, update_agent_run_session, AgentRunEventRecord,
    AgentRunRecord, NewAgentRun, StartAgentRunInput,
};
use adapters::{build_adapter_command, is_valid_adapter, BuildCommandParams};
use events::{extract_question_block, normalize_ndjson_line};
use process_guard::ProcessTreeGuard;
use prompts::compile_stage_prompt;
use secrets::load_secret_env_pairs;
use serde::Serialize;
use serde_json::json;
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use tauri::{AppHandle, Emitter};
use uuid::Uuid;

pub const AGENT_RUN_EVENT_NAME: &str = "agent-run-event";

#[derive(Debug, Clone, Serialize)]
pub struct AgentRunStreamPayload {
    pub run_id: String,
    pub space_id: String,
    pub status: String,
    pub external_session_id: Option<String>,
    pub event: Option<AgentRunEventRecord>,
    pub error_message: Option<String>,
    pub workspace_dirty: bool,
}

struct ActiveRunHandle {
    space_id: String,
    cancelled: Arc<AtomicBool>,
    guard: Arc<Mutex<Option<ProcessTreeGuard>>>,
}

pub struct AgentRunnerState {
    db_path: Mutex<Option<PathBuf>>,
    active_runs: Arc<Mutex<HashMap<String, ActiveRunHandle>>>,
    active_by_space: Arc<Mutex<HashMap<String, String>>>,
}

impl Default for AgentRunnerState {
    fn default() -> Self {
        Self {
            db_path: Mutex::new(None),
            active_runs: Arc::new(Mutex::new(HashMap::new())),
            active_by_space: Arc::new(Mutex::new(HashMap::new())),
        }
    }
}

struct EphemeralKeyGuard {
    db_path: PathBuf,
    key_id: String,
    temp_prompt_file: Option<PathBuf>,
}

impl Drop for EphemeralKeyGuard {
    fn drop(&mut self) {
        if let Ok(conn) = open_existing(&self.db_path) {
            let _ = revoke_api_key(&conn, &self.key_id);
        }
        if let Some(ref path) = self.temp_prompt_file {
            let _ = std::fs::remove_file(path);
        }
    }
}

fn summarize_prompt(prompt: &str) -> String {
    let single = prompt.split_whitespace().collect::<Vec<_>>().join(" ");
    if single.chars().count() <= 120 {
        single
    } else {
        let mut s: String = single.chars().take(120).collect();
        s.push('…');
        s
    }
}

impl AgentRunnerState {
    pub fn set_db_path(&self, path: PathBuf) {
        if let Ok(mut guard) = self.db_path.lock() {
            *guard = Some(path);
        }
    }

    fn get_db_path(&self) -> Result<PathBuf, String> {
        self.db_path
            .lock()
            .map_err(|_| "agent runner lock poisoned".to_string())?
            .clone()
            .ok_or_else(|| "database path is not initialized".to_string())
    }

    fn ensure_space_idle(&self, space_id: &str) -> Result<(), String> {
        let map = self
            .active_by_space
            .lock()
            .map_err(|_| "agent runner lock poisoned".to_string())?;
        if let Some(existing) = map.get(space_id) {
            return Err(format!(
                "An agent run ({}) is already active in this project. Stop it before starting another.",
                &existing[..existing.len().min(8)]
            ));
        }
        Ok(())
    }

    pub fn start_run(
        &self,
        app: AppHandle,
        input: StartAgentRunInput,
    ) -> Result<AgentRunRecord, String> {
        let adapter = input.adapter.trim().to_ascii_lowercase();
        if !is_valid_adapter(&adapter) {
            return Err(format!("unsupported adapter: {}", input.adapter));
        }
        let prompt = input.prompt.trim().to_string();
        if prompt.is_empty() {
            return Err("Prompt cannot be empty.".to_string());
        }
        self.ensure_space_idle(&input.space_id)?;

        let db_path = self.get_db_path()?;
        let conn = open_existing(&db_path).map_err(|e| e.to_string())?;
        let cwd = resolve_run_cwd(&conn, &input.space_id, &db_path)?;
        let compiled_prompt = compile_stage_prompt(
            &conn,
            &input.space_id,
            input.mode.trim(),
            input.target_object_id.as_deref(),
            &cwd,
            &prompt,
        );

        let run_id = Uuid::new_v4().to_string();
        let summary = summarize_prompt(&prompt);
        let run = insert_agent_run(
            &conn,
            &NewAgentRun {
                id: &run_id,
                space_id: &input.space_id,
                mode: input.mode.trim(),
                target_object_id: input.target_object_id.as_deref(),
                adapter: &adapter,
                model: input.model.as_deref(),
                prompt_summary: &summary,
            },
        )
        .map_err(|e| e.to_string())?;

        if let Err(err) = self.spawn_worker(
            app,
            db_path,
            run.clone(),
            prompt,
            compiled_prompt,
            cwd,
            None,
        ) {
            let _ = finish_agent_run(&conn, &run.id, "failed", Some(&err));
            return Err(err);
        }
        Ok(run)
    }

    pub fn reply_run(
        &self,
        app: AppHandle,
        run_id: &str,
        message: &str,
    ) -> Result<AgentRunRecord, String> {
        let prompt = message.trim().to_string();
        if prompt.is_empty() {
            return Err("Reply message cannot be empty.".to_string());
        }
        let db_path = self.get_db_path()?;
        let conn = open_existing(&db_path).map_err(|e| e.to_string())?;
        let existing = get_agent_run(&conn, run_id).map_err(|e| e.to_string())?;
        let Some(ext_session) = existing.external_session_id.clone() else {
            return Err(
                "This run has no resumable session ID. Start a new run instead.".to_string(),
            );
        };
        self.ensure_space_idle(&existing.space_id)?;
        let cwd = resolve_run_cwd(&conn, &existing.space_id, &db_path)?;

        let updated = mark_agent_run_running(&conn, run_id).map_err(|e| e.to_string())?;
        if let Err(err) = self.spawn_worker(
            app,
            db_path,
            updated.clone(),
            prompt.clone(),
            prompt,
            cwd,
            Some(ext_session),
        ) {
            let _ = finish_agent_run(&conn, &updated.id, "failed", Some(&err));
            return Err(err);
        }
        Ok(updated)
    }

    pub fn cancel_run(&self, run_id: &str) -> Result<AgentRunRecord, String> {
        let (cancelled, guard_opt) = {
            let map = self
                .active_runs
                .lock()
                .map_err(|_| "agent runner lock poisoned".to_string())?;
            let Some(handle) = map.get(run_id) else {
                let db_path = self.get_db_path()?;
                let conn = open_existing(&db_path).map_err(|e| e.to_string())?;
                return get_agent_run(&conn, run_id).map_err(|e| e.to_string());
            };
            (handle.cancelled.clone(), handle.guard.clone())
        };
        cancelled.store(true, Ordering::SeqCst);
        if let Ok(guard) = guard_opt.lock() {
            if let Some(ref pg) = *guard {
                pg.terminate();
            }
        }
        let db_path = self.get_db_path()?;
        let conn = open_existing(&db_path).map_err(|e| e.to_string())?;
        finish_agent_run(&conn, run_id, "cancelled", None).map_err(|e| e.to_string())
    }

    pub fn shutdown_all(&self) {
        if let Ok(map) = self.active_runs.lock() {
            for handle in map.values() {
                handle.cancelled.store(true, Ordering::SeqCst);
                if let Ok(guard) = handle.guard.lock() {
                    if let Some(ref pg) = *guard {
                        pg.terminate();
                    }
                }
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn spawn_worker(
        &self,
        app: AppHandle,
        db_path: PathBuf,
        run: AgentRunRecord,
        display_prompt: String,
        compiled_prompt: String,
        cwd: PathBuf,
        resume_session: Option<String>,
    ) -> Result<(), String> {
        let conn = open_existing(&db_path).map_err(|e| e.to_string())?;
        let eph_key = create_ephemeral_run_key(&conn, &run.id, &run.space_id)
            .map_err(|e| format!("failed to mint ephemeral run key: {}", e))?;

        let extra_env = db_path
            .parent()
            .map(load_secret_env_pairs)
            .unwrap_or_default();

        let mut prepared = match build_adapter_command(BuildCommandParams {
            adapter: &run.adapter,
            prompt: &compiled_prompt,
            cwd: &cwd,
            session_id: resume_session.as_deref(),
            model: run.model.as_deref(),
            api_key: &eph_key.plaintext_key,
            space_id: &run.space_id,
            db_path: &db_path,
            extra_env: &extra_env,
        }) {
            Ok(p) => p,
            Err(err) => {
                let _ = revoke_api_key(&conn, &eph_key.key.id);
                return Err(err);
            }
        };

        let mut child = match prepared.command.spawn() {
            Ok(c) => c,
            Err(err) => {
                let _ = revoke_api_key(&conn, &eph_key.key.id);
                if let Some(ref p) = prepared.temp_prompt_file {
                    let _ = std::fs::remove_file(p);
                }
                return Err(format!("failed to start '{}': {}", run.adapter, err));
            }
        };

        let process_guard = ProcessTreeGuard::attach(&child);
        let guard_slot = Arc::new(Mutex::new(Some(process_guard)));
        let cancelled = Arc::new(AtomicBool::new(false));

        {
            let mut runs = self
                .active_runs
                .lock()
                .map_err(|_| "agent runner lock poisoned".to_string())?;
            let mut by_space = self
                .active_by_space
                .lock()
                .map_err(|_| "agent runner lock poisoned".to_string())?;
            runs.insert(
                run.id.clone(),
                ActiveRunHandle {
                    space_id: run.space_id.clone(),
                    cancelled: cancelled.clone(),
                    guard: guard_slot.clone(),
                },
            );
            by_space.insert(run.space_id.clone(), run.id.clone());
        }

        if let Some(payload) = prepared.stdin_payload.take() {
            if let Some(mut stdin) = child.stdin.take() {
                let _ = stdin.write_all(payload.as_bytes());
                let _ = stdin.flush();
            }
        }

        let active_runs = self.active_runs.clone();
        let active_by_space = self.active_by_space.clone();
        let temp_prompt_file = prepared.temp_prompt_file.take();
        let key_id = eph_key.key.id.clone();

        std::thread::spawn(move || {
            let _cleanup = EphemeralKeyGuard {
                db_path: db_path.clone(),
                key_id,
                temp_prompt_file,
            };

            let stdout = child.stdout.take();
            let stderr = child.stderr.take();
            let mut current_session = run.external_session_id.clone();

            // Record user prompt event for history continuity.
            if let Ok(c) = open_existing(&db_path) {
                let payload = json!({ "text": display_prompt, "role": "user" }).to_string();
                if let Ok(ev) = append_agent_run_event(&c, &run.id, "user", &payload) {
                    let _ = app.emit(
                        AGENT_RUN_EVENT_NAME,
                        AgentRunStreamPayload {
                            run_id: run.id.clone(),
                            space_id: run.space_id.clone(),
                            status: "running".to_string(),
                            external_session_id: current_session.clone(),
                            event: Some(ev),
                            error_message: None,
                            workspace_dirty: false,
                        },
                    );
                }
            }

            let stderr_app = app.clone();
            let stderr_db = db_path.clone();
            let stderr_run_id = run.id.clone();
            let stderr_space_id = run.space_id.clone();
            let stderr_thread = stderr.map(|err_pipe| {
                std::thread::spawn(move || {
                    let reader = BufReader::new(err_pipe);
                    for line in reader.lines().map_while(Result::ok) {
                        let trimmed = line.trim();
                        if trimmed.is_empty() {
                            continue;
                        }
                        if let Ok(c) = open_existing(&stderr_db) {
                            let pj = json!({ "text": trimmed }).to_string();
                            if let Ok(ev) =
                                append_agent_run_event(&c, &stderr_run_id, "stderr", &pj)
                            {
                                let _ = stderr_app.emit(
                                    AGENT_RUN_EVENT_NAME,
                                    AgentRunStreamPayload {
                                        run_id: stderr_run_id.clone(),
                                        space_id: stderr_space_id.clone(),
                                        status: "running".to_string(),
                                        external_session_id: None,
                                        event: Some(ev),
                                        error_message: None,
                                        workspace_dirty: false,
                                    },
                                );
                            }
                        }
                    }
                })
            });

            let mut workspace_touched_any = false;
            let mut assistant_text_buf = String::new();
            let mut question_emitted = false;
            if let Some(out_pipe) = stdout {
                let reader = BufReader::new(out_pipe);
                for line in reader.lines().map_while(Result::ok) {
                    let Some(norm) = normalize_ndjson_line(&run.adapter, &line) else {
                        continue;
                    };
                    if let Some(ref sid) = norm.external_session_id {
                        if current_session.as_deref() != Some(sid.as_str()) {
                            current_session = Some(sid.clone());
                            if let Ok(c) = open_existing(&db_path) {
                                let _ = update_agent_run_session(&c, &run.id, sid);
                            }
                        }
                    }
                    if norm.touched_karsabase_cli {
                        workspace_touched_any = true;
                    }
                    if norm.kind == "message" || norm.kind == "status" {
                        if let Ok(v) = serde_json::from_str::<serde_json::Value>(&norm.payload_json)
                        {
                            if let Some(t) = v.get("text").and_then(|x| x.as_str()) {
                                assistant_text_buf.push_str(t);
                                assistant_text_buf.push('\n');
                            }
                        }
                    }
                    if let Ok(c) = open_existing(&db_path) {
                        if let Ok(ev) =
                            append_agent_run_event(&c, &run.id, norm.kind, &norm.payload_json)
                        {
                            let _ = app.emit(
                                AGENT_RUN_EVENT_NAME,
                                AgentRunStreamPayload {
                                    run_id: run.id.clone(),
                                    space_id: run.space_id.clone(),
                                    status: "running".to_string(),
                                    external_session_id: current_session.clone(),
                                    event: Some(ev),
                                    error_message: None,
                                    workspace_dirty: norm.touched_karsabase_cli,
                                },
                            );
                        }
                        if !question_emitted {
                            if let Some(q_val) = extract_question_block(&assistant_text_buf) {
                                question_emitted = true;
                                if let Ok(q_ev) = append_agent_run_event(
                                    &c,
                                    &run.id,
                                    "question",
                                    &q_val.to_string(),
                                ) {
                                    let _ = app.emit(
                                        AGENT_RUN_EVENT_NAME,
                                        AgentRunStreamPayload {
                                            run_id: run.id.clone(),
                                            space_id: run.space_id.clone(),
                                            status: "running".to_string(),
                                            external_session_id: current_session.clone(),
                                            event: Some(q_ev),
                                            error_message: None,
                                            workspace_dirty: false,
                                        },
                                    );
                                }
                            }
                        }
                    }
                }
            }

            let exit_status = child.wait();
            if let Some(t) = stderr_thread {
                let _ = t.join();
            }

            // Release process guard before updating state.
            if let Ok(mut g) = guard_slot.lock() {
                g.take();
            }
            if let Ok(mut runs) = active_runs.lock() {
                if let Some(removed) = runs.remove(&run.id) {
                    if let Ok(mut by_space) = active_by_space.lock() {
                        if by_space.get(&removed.space_id) == Some(&run.id) {
                            by_space.remove(&removed.space_id);
                        }
                    }
                }
            }

            let (final_status, error_msg) = if cancelled.load(Ordering::SeqCst) {
                ("cancelled", None)
            } else {
                match exit_status {
                    Ok(st) if st.success() && question_emitted && current_session.is_some() => {
                        ("waiting_input", None)
                    }
                    Ok(st) if st.success() => ("completed", None),
                    Ok(st) => ("failed", Some(format!("Process exited with status {}", st))),
                    Err(err) => (
                        "failed",
                        Some(format!("Failed to wait on process: {}", err)),
                    ),
                }
            };

            if let Ok(c) = open_existing(&db_path) {
                let _ = finish_agent_run(&c, &run.id, final_status, error_msg.as_deref());
            }

            let _ = app.emit(
                AGENT_RUN_EVENT_NAME,
                AgentRunStreamPayload {
                    run_id: run.id,
                    space_id: run.space_id,
                    status: final_status.to_string(),
                    external_session_id: current_session,
                    event: None,
                    error_message: error_msg,
                    workspace_dirty: workspace_touched_any,
                },
            );
        });

        Ok(())
    }
}

fn resolve_run_cwd(
    conn: &rusqlite::Connection,
    space_id: &str,
    db_path: &std::path::Path,
) -> Result<PathBuf, String> {
    let row: (Option<String>, Option<String>) = conn
        .query_row(
            "SELECT repo_root, root_path FROM spaces WHERE id = ?1",
            [space_id],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .map_err(|_| format!("space '{}' not found", space_id))?;
    if let Some(repo) = row.0.filter(|s| !s.trim().is_empty()) {
        let p = PathBuf::from(repo);
        if p.is_dir() {
            return Ok(p);
        }
    }
    if let Some(bp) = row.1.filter(|s| !s.trim().is_empty()) {
        let p = PathBuf::from(bp);
        if p.is_dir() {
            return Ok(p);
        }
    }
    let fallback = db_path
        .parent()
        .map(|d| d.join("agent_scratch"))
        .unwrap_or_else(std::env::temp_dir);
    let _ = std::fs::create_dir_all(&fallback);
    Ok(fallback)
}
