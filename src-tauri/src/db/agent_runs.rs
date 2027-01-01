use super::now_epoch_secs;
use rusqlite::{params, Connection, Result};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentRunRecord {
    pub id: String,
    pub space_id: String,
    pub mode: String,
    pub target_object_id: Option<String>,
    pub adapter: String,
    pub model: Option<String>,
    pub external_session_id: Option<String>,
    pub status: String,
    pub prompt_summary: String,
    pub error_message: Option<String>,
    pub started_at: i64,
    pub finished_at: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentRunEventRecord {
    pub id: i64,
    pub run_id: String,
    pub ts: i64,
    pub kind: String,
    pub payload_json: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StartAgentRunInput {
    pub space_id: String,
    pub adapter: String,
    pub mode: String,
    pub prompt: String,
    #[serde(default)]
    pub target_object_id: Option<String>,
    #[serde(default)]
    pub model: Option<String>,
}

pub struct NewAgentRun<'a> {
    pub id: &'a str,
    pub space_id: &'a str,
    pub mode: &'a str,
    pub target_object_id: Option<&'a str>,
    pub adapter: &'a str,
    pub model: Option<&'a str>,
    pub prompt_summary: &'a str,
}

pub fn insert_agent_run(conn: &Connection, run: &NewAgentRun<'_>) -> Result<AgentRunRecord> {
    let now = now_epoch_secs();
    conn.execute(
        "INSERT INTO agent_runs (id, space_id, mode, target_object_id, adapter, model, external_session_id, status, prompt_summary, error_message, started_at, finished_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, NULL, 'running', ?7, NULL, ?8, NULL)",
        params![
            run.id,
            run.space_id,
            run.mode,
            run.target_object_id,
            run.adapter,
            run.model,
            run.prompt_summary,
            now
        ],
    )?;
    Ok(AgentRunRecord {
        id: run.id.to_string(),
        space_id: run.space_id.to_string(),
        mode: run.mode.to_string(),
        target_object_id: run.target_object_id.map(String::from),
        adapter: run.adapter.to_string(),
        model: run.model.map(String::from),
        external_session_id: None,
        status: "running".to_string(),
        prompt_summary: run.prompt_summary.to_string(),
        error_message: None,
        started_at: now,
        finished_at: None,
    })
}

pub fn get_agent_run(conn: &Connection, run_id: &str) -> Result<AgentRunRecord> {
    conn.query_row(
        "SELECT id, space_id, mode, target_object_id, adapter, model, external_session_id, status, prompt_summary, error_message, started_at, finished_at
         FROM agent_runs
         WHERE id = ?1",
        [run_id],
        map_agent_run_row,
    )
}

pub fn mark_agent_run_running(conn: &Connection, run_id: &str) -> Result<AgentRunRecord> {
    conn.execute(
        "UPDATE agent_runs SET status = 'running', error_message = NULL, finished_at = NULL WHERE id = ?1",
        [run_id],
    )?;
    get_agent_run(conn, run_id)
}

pub fn update_agent_run_session(
    conn: &Connection,
    run_id: &str,
    external_session_id: &str,
) -> Result<()> {
    conn.execute(
        "UPDATE agent_runs SET external_session_id = ?1 WHERE id = ?2",
        params![external_session_id, run_id],
    )?;
    Ok(())
}

pub fn finish_agent_run(
    conn: &Connection,
    run_id: &str,
    status: &str,
    error_message: Option<&str>,
) -> Result<AgentRunRecord> {
    let now = now_epoch_secs();
    conn.execute(
        "UPDATE agent_runs
         SET status = ?1, error_message = ?2, finished_at = ?3
         WHERE id = ?4",
        params![status, error_message, now, run_id],
    )?;
    get_agent_run(conn, run_id)
}

pub fn append_agent_run_event(
    conn: &Connection,
    run_id: &str,
    kind: &str,
    payload_json: &str,
) -> Result<AgentRunEventRecord> {
    let now = now_epoch_secs();
    conn.execute(
        "INSERT INTO agent_run_events (run_id, ts, kind, payload_json)
         VALUES (?1, ?2, ?3, ?4)",
        params![run_id, now, kind, payload_json],
    )?;
    let id = conn.last_insert_rowid();
    Ok(AgentRunEventRecord {
        id,
        run_id: run_id.to_string(),
        ts: now,
        kind: kind.to_string(),
        payload_json: payload_json.to_string(),
    })
}

pub fn list_agent_runs(
    conn: &Connection,
    space_id: &str,
    limit: Option<i64>,
) -> Result<Vec<AgentRunRecord>> {
    let max = limit.unwrap_or(25).clamp(1, 200);
    let mut stmt = conn.prepare(
        "SELECT id, space_id, mode, target_object_id, adapter, model, external_session_id, status, prompt_summary, error_message, started_at, finished_at
         FROM agent_runs
         WHERE space_id = ?1
         ORDER BY started_at DESC, rowid DESC
         LIMIT ?2",
    )?;
    let rows = stmt
        .query_map(params![space_id, max], map_agent_run_row)?
        .collect::<Result<Vec<_>>>()?;
    Ok(rows)
}

pub fn get_agent_run_events(
    conn: &Connection,
    run_id: &str,
    after_id: Option<i64>,
) -> Result<Vec<AgentRunEventRecord>> {
    let cursor = after_id.unwrap_or(0);
    let mut stmt = conn.prepare(
        "SELECT id, run_id, ts, kind, payload_json
         FROM agent_run_events
         WHERE run_id = ?1 AND id > ?2
         ORDER BY id ASC",
    )?;
    let rows = stmt
        .query_map(params![run_id, cursor], |r| {
            Ok(AgentRunEventRecord {
                id: r.get(0)?,
                run_id: r.get(1)?,
                ts: r.get(2)?,
                kind: r.get(3)?,
                payload_json: r.get(4)?,
            })
        })?
        .collect::<Result<Vec<_>>>()?;
    Ok(rows)
}

/// Marks any runs left in `running` state from a previous crash/exit as `failed`
/// and returns the number of rows recovered.
pub fn recover_interrupted_runs(conn: &Connection) -> Result<usize> {
    let now = now_epoch_secs();
    conn.execute(
        "UPDATE agent_runs
         SET status = 'failed',
             error_message = COALESCE(error_message, 'Interrupted when karsabase closed'),
             finished_at = ?1
         WHERE status = 'running'",
        params![now],
    )
}

fn map_agent_run_row(r: &rusqlite::Row<'_>) -> Result<AgentRunRecord> {
    Ok(AgentRunRecord {
        id: r.get(0)?,
        space_id: r.get(1)?,
        mode: r.get(2)?,
        target_object_id: r.get(3)?,
        adapter: r.get(4)?,
        model: r.get(5)?,
        external_session_id: r.get(6)?,
        status: r.get(7)?,
        prompt_summary: r.get(8)?,
        error_message: r.get(9)?,
        started_at: r.get(10)?,
        finished_at: r.get(11)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::{
        configure_connection, load_workspace_snapshot, run_migrations, seed_defaults_if_empty,
    };
    use rusqlite::Connection;

    #[test]
    fn agent_runs_lifecycle_and_recovery() {
        let conn = Connection::open_in_memory().expect("mem db");
        configure_connection(&conn).expect("cfg");
        run_migrations(&conn).expect("migrate");
        seed_defaults_if_empty(&conn).expect("seed");
        let space_id = load_workspace_snapshot(&conn).unwrap().active_space_id;

        let run = insert_agent_run(
            &conn,
            &NewAgentRun {
                id: "run-1",
                space_id: &space_id,
                mode: "custom",
                target_object_id: None,
                adapter: "opencode",
                model: None,
                prompt_summary: "Hello",
            },
        )
        .expect("insert run");
        assert_eq!(run.status, "running");

        update_agent_run_session(&conn, "run-1", "ses_abc").expect("session");
        let ev = append_agent_run_event(&conn, "run-1", "message", r#"{"text":"hi"}"#).expect("ev");
        assert!(ev.id > 0);

        let recovered = recover_interrupted_runs(&conn).expect("recover");
        assert_eq!(recovered, 1);

        let after = get_agent_run(&conn, "run-1").expect("get");
        assert_eq!(after.status, "failed");
        assert_eq!(after.external_session_id.as_deref(), Some("ses_abc"));
        assert!(after.finished_at.is_some());

        let events = get_agent_run_events(&conn, "run-1", None).expect("events");
        assert_eq!(events.len(), 1);
    }
}
