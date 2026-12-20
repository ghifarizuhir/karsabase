use super::{invalid_input, now_epoch_secs};
use rusqlite::{params, params_from_iter, Connection, Result};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use uuid::Uuid;

/// Maximum rows retained in `audit_log`; oldest rows beyond this are pruned on insert.
pub const AUDIT_MAX_ROWS: i64 = 5000;
/// Retention window for audit rows (30 days).
pub const AUDIT_RETENTION_SECS: i64 = 30 * 24 * 60 * 60;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditLogEntry {
    pub id: String,
    pub ts: i64,
    pub actor_kind: String,
    pub actor_id: Option<String>,
    pub actor_name: Option<String>,
    pub action: String,
    pub space_id: Option<String>,
    pub object_id: Option<String>,
    pub result: String,
    pub detail: Value,
}

#[derive(Debug, Clone)]
pub struct NewAuditLog {
    pub actor_kind: String,
    pub actor_id: Option<String>,
    pub actor_name: Option<String>,
    pub action: String,
    pub space_id: Option<String>,
    pub object_id: Option<String>,
    pub result: String,
    pub detail: Value,
}

impl NewAuditLog {
    pub fn new(actor_kind: &str, action: &str, result: &str) -> Self {
        Self {
            actor_kind: actor_kind.to_string(),
            actor_id: None,
            actor_name: None,
            action: action.to_string(),
            space_id: None,
            object_id: None,
            result: result.to_string(),
            detail: json!({}),
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct AuditLogFilter {
    pub limit: Option<i64>,
    /// Cursor: return entries older than this timestamp, or at the same timestamp
    /// with a lower rowid than `before_id`.
    pub before_ts: Option<i64>,
    pub before_id: Option<String>,
    /// Prefix match on `action` (e.g. `auth.`, `doc.`).
    pub action_prefix: Option<String>,
    /// Exact match on `result` (`ok`, `denied`, `error`).
    pub result: Option<String>,
}

impl AuditLogFilter {
    fn limit_clamped(&self) -> i64 {
        self.limit.unwrap_or(100).clamp(1, AUDIT_MAX_ROWS)
    }

    fn validated_result(&self) -> Result<Option<&str>> {
        match self
            .result
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            None => Ok(None),
            Some(value @ ("ok" | "denied" | "error")) => Ok(Some(value)),
            Some(other) => Err(invalid_input(format!(
                "invalid audit result filter: {}",
                other
            ))),
        }
    }

    fn action_prefix(&self) -> Option<&str> {
        self.action_prefix
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
    }
}

/// Inserts an audit entry and prunes rows past the retention window / row cap.
pub fn record_audit(conn: &Connection, entry: &NewAuditLog) -> Result<()> {
    let id = Uuid::new_v4().to_string();
    let ts = now_epoch_secs();
    let detail_json = if entry.detail.is_null() {
        "{}".to_string()
    } else {
        entry.detail.to_string()
    };
    conn.execute(
        "INSERT INTO audit_log (id, ts, actor_kind, actor_id, actor_name, action, space_id, object_id, result, detail_json)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
        params![
            id,
            ts,
            entry.actor_kind,
            entry.actor_id,
            entry.actor_name,
            entry.action,
            entry.space_id,
            entry.object_id,
            entry.result,
            detail_json
        ],
    )?;
    let cutoff = ts - AUDIT_RETENTION_SECS;
    let _ = conn.execute("DELETE FROM audit_log WHERE ts < ?1", params![cutoff]);
    let _ = conn.execute(
        "DELETE FROM audit_log
         WHERE rowid IN (
             SELECT rowid FROM audit_log
             ORDER BY ts DESC, rowid DESC
             LIMIT -1 OFFSET ?1
         )",
        params![AUDIT_MAX_ROWS],
    );
    Ok(())
}

/// Convenience helper for local UI-initiated actions (key management, agent connect, settings).
pub fn record_local_event(
    conn: &Connection,
    action: &str,
    result: &str,
    actor_id: Option<&str>,
    actor_name: Option<&str>,
    detail: Value,
) -> Result<()> {
    let mut entry = NewAuditLog::new("local", action, result);
    entry.actor_id = actor_id.map(String::from);
    entry.actor_name = actor_name.map(String::from);
    entry.detail = detail;
    record_audit(conn, &entry)
}

fn like_prefix(prefix: &str) -> String {
    let mut escaped = String::with_capacity(prefix.len() + 1);
    for ch in prefix.chars() {
        if matches!(ch, '\\' | '%' | '_') {
            escaped.push('\\');
        }
        escaped.push(ch);
    }
    escaped.push('%');
    escaped
}

fn map_audit_row(r: &rusqlite::Row<'_>) -> Result<AuditLogEntry> {
    let detail_raw: String = r.get(9)?;
    let detail = serde_json::from_str(&detail_raw).unwrap_or_else(|_| json!({}));
    Ok(AuditLogEntry {
        id: r.get(0)?,
        ts: r.get(1)?,
        actor_kind: r.get(2)?,
        actor_id: r.get(3)?,
        actor_name: r.get(4)?,
        action: r.get(5)?,
        space_id: r.get(6)?,
        object_id: r.get(7)?,
        result: r.get(8)?,
        detail,
    })
}

/// Lists audit entries newest first with cursor pagination and optional filters.
pub fn list_audit_log_filtered(
    conn: &Connection,
    filter: &AuditLogFilter,
) -> Result<Vec<AuditLogEntry>> {
    let result_filter = filter.validated_result()?;
    let mut sql = String::from(
        "SELECT id, ts, actor_kind, actor_id, actor_name, action, space_id, object_id, result, detail_json
         FROM audit_log",
    );
    let mut clauses: Vec<String> = Vec::new();
    let mut values: Vec<rusqlite::types::Value> = Vec::new();

    if let Some(before_ts) = filter.before_ts {
        if let Some(before_id) = filter
            .before_id
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            clauses.push(
                "(ts < ? OR (ts = ? AND rowid < COALESCE((SELECT rowid FROM audit_log WHERE id = ?), 0)))"
                    .to_string(),
            );
            values.push(before_ts.into());
            values.push(before_ts.into());
            values.push(before_id.to_string().into());
        } else {
            clauses.push("ts < ?".to_string());
            values.push(before_ts.into());
        }
    }
    if let Some(prefix) = filter.action_prefix() {
        clauses.push("action LIKE ? ESCAPE '\\'".to_string());
        values.push(like_prefix(prefix).into());
    }
    if let Some(result) = result_filter {
        clauses.push("result = ?".to_string());
        values.push(result.to_string().into());
    }
    if !clauses.is_empty() {
        sql.push_str(" WHERE ");
        sql.push_str(&clauses.join(" AND "));
    }
    sql.push_str(" ORDER BY ts DESC, rowid DESC LIMIT ?");
    values.push(filter.limit_clamped().into());

    let mut stmt = conn.prepare(&sql)?;
    let rows = stmt.query_map(params_from_iter(values.iter()), map_audit_row)?;
    let mut entries = Vec::new();
    for row in rows {
        entries.push(row?);
    }
    Ok(entries)
}

/// Lists audit entries newest first. `limit` is clamped to 1..=1000 (default 100).
pub fn list_audit_log(
    conn: &Connection,
    limit: Option<i64>,
    before_ts: Option<i64>,
) -> Result<Vec<AuditLogEntry>> {
    list_audit_log_filtered(
        conn,
        &AuditLogFilter {
            limit,
            before_ts,
            ..AuditLogFilter::default()
        },
    )
}

pub fn clear_audit_log(conn: &Connection) -> Result<usize> {
    conn.execute("DELETE FROM audit_log", [])
}

fn csv_escape(field: &str) -> String {
    if field.contains(',') || field.contains('"') || field.contains('\n') || field.contains('\r') {
        format!("\"{}\"", field.replace('"', "\"\""))
    } else {
        field.to_string()
    }
}

/// Exports filtered audit entries (up to the retention cap) as pretty JSON or RFC 4180 CSV.
pub fn export_audit_log(
    conn: &Connection,
    format: &str,
    action_prefix: Option<&str>,
    result_filter: Option<&str>,
) -> Result<String> {
    let format_norm = format.trim().to_ascii_lowercase();
    if format_norm != "json" && format_norm != "csv" {
        return Err(invalid_input(format!(
            "unsupported audit export format: {}",
            format
        )));
    }
    let entries = list_audit_log_filtered(
        conn,
        &AuditLogFilter {
            limit: Some(AUDIT_MAX_ROWS),
            action_prefix: action_prefix.map(String::from),
            result: result_filter.map(String::from),
            ..AuditLogFilter::default()
        },
    )?;

    if format_norm == "json" {
        return serde_json::to_string_pretty(&entries)
            .map_err(|err| invalid_input(format!("failed to serialize audit export: {}", err)));
    }

    let mut out = String::from(
        "id,ts,actor_kind,actor_id,actor_name,action,space_id,object_id,result,detail_json\n",
    );
    for entry in entries {
        let detail_json = entry.detail.to_string();
        let fields = [
            entry.id.as_str(),
            &entry.ts.to_string(),
            entry.actor_kind.as_str(),
            entry.actor_id.as_deref().unwrap_or(""),
            entry.actor_name.as_deref().unwrap_or(""),
            entry.action.as_str(),
            entry.space_id.as_deref().unwrap_or(""),
            entry.object_id.as_deref().unwrap_or(""),
            entry.result.as_str(),
            detail_json.as_str(),
        ];
        let line: Vec<String> = fields.iter().map(|field| csv_escape(field)).collect();
        out.push_str(&line.join(","));
        out.push('\n');
    }
    Ok(out)
}
