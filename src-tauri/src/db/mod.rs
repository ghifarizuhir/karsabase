mod agent_runs;
mod attachments;
mod audit;
mod blocks;
mod boards;
mod folders;
mod linked;
mod markdown;
mod models;
mod objects;
mod schema;
mod search;
mod seed;
mod spaces;
mod views;

pub use agent_runs::*;
pub use attachments::*;
pub use audit::*;
pub use blocks::*;
pub use boards::*;
pub use folders::*;
pub use linked::*;
pub use markdown::*;
pub use models::*;
pub use objects::*;
pub use schema::*;
pub use search::*;
pub use seed::*;
pub use spaces::*;
pub use views::*;

use rusqlite::{params, Connection, Result};
use uuid::Uuid;

pub(super) fn now_epoch_secs() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

pub(super) fn invalid_input(msg: impl Into<String>) -> rusqlite::Error {
    rusqlite::Error::ToSqlConversionFailure(Box::new(std::io::Error::new(
        std::io::ErrorKind::InvalidInput,
        msg.into(),
    )))
}

pub(super) fn slugify_key(raw: &str) -> String {
    let mut out = String::new();
    let mut prev_underscore = false;
    for ch in raw.trim().chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
            prev_underscore = false;
        } else if !prev_underscore && !out.is_empty() {
            out.push('_');
            prev_underscore = true;
        }
    }
    let trimmed = out.trim_matches('_').to_string();
    if trimmed.is_empty() {
        format!("custom_{}", &Uuid::new_v4().simple().to_string()[..6])
    } else {
        trimmed
    }
}

pub(super) fn unique_key(
    conn: &Connection,
    table: &str,
    space_id: &str,
    base: &str,
) -> Result<String> {
    let sql = match table {
        "object_types" => "SELECT COUNT(*) FROM object_types WHERE space_id = ?1 AND key = ?2",
        "property_defs" => "SELECT COUNT(*) FROM property_defs WHERE space_id = ?1 AND key = ?2",
        _ => return Err(invalid_input("unsupported table for unique_key")),
    };
    let mut candidate = base.to_string();
    let mut suffix = 2usize;
    loop {
        let count: i64 = conn.query_row(sql, params![space_id, candidate], |row| row.get(0))?;
        if count == 0 {
            return Ok(candidate);
        }
        candidate = format!("{}_{}", base, suffix);
        suffix += 1;
    }
}

#[cfg(test)]
mod tests;
