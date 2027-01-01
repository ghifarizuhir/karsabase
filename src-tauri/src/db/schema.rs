use super::*;
use rusqlite::{Connection, Result};
use std::path::{Path, PathBuf};

/// Resolves the SQLite database path, honoring `KARSABASE_DATA_DIR` for isolated testing.
pub fn resolve_db_path(app_data_dir: Option<&Path>) -> PathBuf {
    if let Ok(override_dir) = std::env::var("KARSABASE_DATA_DIR") {
        let trimmed = override_dir.trim();
        if !trimmed.is_empty() {
            return PathBuf::from(trimmed).join("karsabase.db");
        }
    }
    if let Some(dir) = app_data_dir {
        return dir.join("karsabase.db");
    }
    std::env::temp_dir().join("karsabase").join("karsabase.db")
}

/// Opens the SQLite database, enables WAL + foreign keys, runs migrations, and seeds defaults if empty.
pub fn open_and_init(path: &Path) -> Result<Connection> {
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let conn = Connection::open(path)?;
    configure_connection(&conn)?;
    run_migrations(&conn)?;
    seed_defaults_if_empty(&conn)?;
    Ok(conn)
}

/// Opens an already-initialized SQLite database with connection pragmas only (no migrations/seeding).
/// Intended for hot-path request handlers such as the Local HTTP API.
pub fn open_existing(path: &Path) -> Result<Connection> {
    let conn = Connection::open(path)?;
    configure_connection(&conn)?;
    Ok(conn)
}

/// Returns SQLite's `PRAGMA data_version` counter, which increments whenever another connection
/// commits a write to the database.
pub fn get_db_data_version(conn: &Connection) -> Result<i64> {
    conn.query_row("PRAGMA data_version", [], |r| r.get(0))
}

pub fn configure_connection(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        "
        PRAGMA journal_mode = WAL;
        PRAGMA foreign_keys = ON;
        PRAGMA synchronous = NORMAL;
        PRAGMA busy_timeout = 5000;
        ",
    )
}

pub fn run_migrations(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS spaces (
            id TEXT PRIMARY KEY,
            name TEXT NOT NULL,
            icon TEXT NOT NULL DEFAULT 'layers',
            source_kind TEXT NOT NULL DEFAULT 'db',
            root_path TEXT,
            repo_root TEXT,
            created_at INTEGER NOT NULL,
            updated_at INTEGER NOT NULL
        );

        CREATE TABLE IF NOT EXISTS object_types (
            id TEXT PRIMARY KEY,
            space_id TEXT NOT NULL REFERENCES spaces(id) ON DELETE CASCADE,
            key TEXT NOT NULL,
            name TEXT NOT NULL,
            icon TEXT NOT NULL DEFAULT 'file',
            default_properties_json TEXT NOT NULL DEFAULT '[]',
            layout TEXT NOT NULL DEFAULT 'document',
            UNIQUE(space_id, key)
        );

        CREATE TABLE IF NOT EXISTS property_defs (
            id TEXT PRIMARY KEY,
            space_id TEXT NOT NULL REFERENCES spaces(id) ON DELETE CASCADE,
            key TEXT NOT NULL,
            name TEXT NOT NULL,
            data_type TEXT NOT NULL,
            options_json TEXT NOT NULL DEFAULT '[]',
            UNIQUE(space_id, key)
        );

        CREATE TABLE IF NOT EXISTS objects (
            id TEXT PRIMARY KEY,
            space_id TEXT NOT NULL REFERENCES spaces(id) ON DELETE CASCADE,
            type_id TEXT NOT NULL REFERENCES object_types(id) ON DELETE RESTRICT,
            title TEXT NOT NULL DEFAULT '',
            icon TEXT NOT NULL DEFAULT '',
            folder_path TEXT NOT NULL DEFAULT '',
            file_rel_path TEXT,
            file_mtime_ms INTEGER,
            file_hash TEXT,
            frontmatter_raw TEXT NOT NULL DEFAULT '',
            is_archived INTEGER NOT NULL DEFAULT 0,
            created_at INTEGER NOT NULL,
            updated_at INTEGER NOT NULL
        );

        CREATE TABLE IF NOT EXISTS folders (
            id TEXT PRIMARY KEY,
            space_id TEXT NOT NULL REFERENCES spaces(id) ON DELETE CASCADE,
            path TEXT NOT NULL,
            created_at INTEGER NOT NULL,
            UNIQUE(space_id, path)
        );

        CREATE TABLE IF NOT EXISTS property_values (
            object_id TEXT NOT NULL REFERENCES objects(id) ON DELETE CASCADE,
            property_id TEXT NOT NULL REFERENCES property_defs(id) ON DELETE CASCADE,
            value_json TEXT NOT NULL,
            PRIMARY KEY (object_id, property_id)
        );

        CREATE TABLE IF NOT EXISTS blocks (
            id TEXT PRIMARY KEY,
            object_id TEXT NOT NULL REFERENCES objects(id) ON DELETE CASCADE,
            parent_block_id TEXT,
            position INTEGER NOT NULL,
            block_type TEXT NOT NULL,
            content_json TEXT NOT NULL DEFAULT '[]',
            props_json TEXT NOT NULL DEFAULT '{}'
        );

        CREATE INDEX IF NOT EXISTS idx_blocks_object_pos
            ON blocks(object_id, position);

        CREATE TABLE IF NOT EXISTS object_links (
            source_object_id TEXT NOT NULL REFERENCES objects(id) ON DELETE CASCADE,
            target_object_id TEXT NOT NULL REFERENCES objects(id) ON DELETE CASCADE,
            source_block_id TEXT NOT NULL REFERENCES blocks(id) ON DELETE CASCADE,
            PRIMARY KEY (source_object_id, target_object_id, source_block_id)
        );

        CREATE TABLE IF NOT EXISTS views (
            id TEXT PRIMARY KEY,
            space_id TEXT NOT NULL REFERENCES spaces(id) ON DELETE CASCADE,
            source_type_id TEXT REFERENCES object_types(id) ON DELETE SET NULL,
            name TEXT NOT NULL,
            view_type TEXT NOT NULL,
            filters_json TEXT NOT NULL DEFAULT '[]',
            sorts_json TEXT NOT NULL DEFAULT '[]',
            group_by_property_id TEXT,
            visible_properties_json TEXT NOT NULL DEFAULT '[]'
        );

        CREATE TABLE IF NOT EXISTS settings (
            key TEXT PRIMARY KEY,
            value_json TEXT NOT NULL,
            updated_at INTEGER NOT NULL
        );

        CREATE VIRTUAL TABLE IF NOT EXISTS objects_fts USING fts5(
            object_id UNINDEXED,
            title,
            body
        );

        CREATE TABLE IF NOT EXISTS boards (
            object_id TEXT PRIMARY KEY REFERENCES objects(id) ON DELETE CASCADE,
            doc_json TEXT NOT NULL DEFAULT '',
            schema_version INTEGER NOT NULL DEFAULT 1,
            updated_at INTEGER NOT NULL
        );

        CREATE TABLE IF NOT EXISTS api_keys (
            id                TEXT PRIMARY KEY,
            name              TEXT NOT NULL,
            key_prefix        TEXT NOT NULL,
            key_hash          TEXT NOT NULL UNIQUE,
            allowed_space_ids TEXT NOT NULL,
            access            TEXT NOT NULL DEFAULT 'read',
            expires_at        INTEGER,
            last_used_at      INTEGER,
            revoked_at        INTEGER,
            created_at        INTEGER NOT NULL,
            is_ephemeral      INTEGER NOT NULL DEFAULT 0
        );

        CREATE TABLE IF NOT EXISTS agent_runs (
            id                  TEXT PRIMARY KEY,
            space_id            TEXT NOT NULL REFERENCES spaces(id) ON DELETE CASCADE,
            mode                TEXT NOT NULL,
            target_object_id    TEXT REFERENCES objects(id) ON DELETE SET NULL,
            adapter             TEXT NOT NULL,
            model               TEXT,
            external_session_id TEXT,
            status              TEXT NOT NULL,
            prompt_summary      TEXT NOT NULL DEFAULT '',
            error_message       TEXT,
            started_at          INTEGER NOT NULL,
            finished_at         INTEGER
        );

        CREATE INDEX IF NOT EXISTS idx_agent_runs_space_started
            ON agent_runs(space_id, started_at DESC);

        CREATE TABLE IF NOT EXISTS agent_run_events (
            id           INTEGER PRIMARY KEY AUTOINCREMENT,
            run_id       TEXT NOT NULL REFERENCES agent_runs(id) ON DELETE CASCADE,
            ts           INTEGER NOT NULL,
            kind         TEXT NOT NULL,
            payload_json TEXT NOT NULL
        );

        CREATE INDEX IF NOT EXISTS idx_agent_run_events_run
            ON agent_run_events(run_id, id ASC);

        CREATE TABLE IF NOT EXISTS audit_log (
            id          TEXT PRIMARY KEY,
            ts          INTEGER NOT NULL,
            actor_kind  TEXT NOT NULL,
            actor_id    TEXT,
            actor_name  TEXT,
            action      TEXT NOT NULL,
            space_id    TEXT,
            object_id   TEXT,
            result      TEXT NOT NULL,
            detail_json TEXT NOT NULL DEFAULT '{}'
        );

        CREATE INDEX IF NOT EXISTS idx_audit_log_ts
            ON audit_log(ts DESC);

        CREATE TABLE IF NOT EXISTS attachments (
            id          TEXT PRIMARY KEY,
            space_id    TEXT NOT NULL REFERENCES spaces(id) ON DELETE CASCADE,
            object_id   TEXT NOT NULL REFERENCES objects(id) ON DELETE CASCADE,
            file_name   TEXT NOT NULL,
            stored_name TEXT NOT NULL,
            mime_type   TEXT NOT NULL,
            size_bytes  INTEGER NOT NULL,
            sha256      TEXT NOT NULL,
            created_at  INTEGER NOT NULL
        );

        CREATE INDEX IF NOT EXISTS idx_attachments_object
            ON attachments(object_id);
        ",
    )?;

    // Idempotent column migrations for existing databases.
    ensure_column_exists(
        conn,
        "spaces",
        "source_kind",
        "ALTER TABLE spaces ADD COLUMN source_kind TEXT NOT NULL DEFAULT 'db'",
    )?;
    ensure_column_exists(
        conn,
        "spaces",
        "root_path",
        "ALTER TABLE spaces ADD COLUMN root_path TEXT",
    )?;
    ensure_column_exists(
        conn,
        "spaces",
        "repo_root",
        "ALTER TABLE spaces ADD COLUMN repo_root TEXT",
    )?;
    ensure_column_exists(
        conn,
        "objects",
        "folder_path",
        "ALTER TABLE objects ADD COLUMN folder_path TEXT NOT NULL DEFAULT ''",
    )?;
    ensure_column_exists(
        conn,
        "objects",
        "file_rel_path",
        "ALTER TABLE objects ADD COLUMN file_rel_path TEXT",
    )?;
    ensure_column_exists(
        conn,
        "objects",
        "file_mtime_ms",
        "ALTER TABLE objects ADD COLUMN file_mtime_ms INTEGER",
    )?;
    ensure_column_exists(
        conn,
        "objects",
        "file_hash",
        "ALTER TABLE objects ADD COLUMN file_hash TEXT",
    )?;
    ensure_column_exists(
        conn,
        "objects",
        "frontmatter_raw",
        "ALTER TABLE objects ADD COLUMN frontmatter_raw TEXT NOT NULL DEFAULT ''",
    )?;
    ensure_column_exists(
        conn,
        "boards",
        "viewport_json",
        "ALTER TABLE boards ADD COLUMN viewport_json TEXT NOT NULL DEFAULT ''",
    )?;
    ensure_column_exists(
        conn,
        "api_keys",
        "is_ephemeral",
        "ALTER TABLE api_keys ADD COLUMN is_ephemeral INTEGER NOT NULL DEFAULT 0",
    )?;
    drop_column_if_exists(conn, "objects", "cover")?;

    conn.execute_batch(
        "
        CREATE INDEX IF NOT EXISTS idx_objects_space_folder
            ON objects(space_id, folder_path);
        CREATE UNIQUE INDEX IF NOT EXISTS idx_objects_space_file_rel
            ON objects(space_id, file_rel_path)
            WHERE file_rel_path IS NOT NULL;
        CREATE INDEX IF NOT EXISTS idx_folders_space_path
            ON folders(space_id, path);
        ",
    )?;

    // Existing database-backed spaces predate the Board type; add it idempotently.
    // Runs last so `spaces.source_kind` is guaranteed to exist on legacy databases.
    let space_ids = {
        let mut stmt = conn.prepare("SELECT id FROM spaces WHERE source_kind = 'db'")?;
        let rows = stmt.query_map([], |row| row.get::<_, String>(0))?;
        rows.collect::<Result<Vec<_>>>()?
    };
    for space_id in space_ids {
        ensure_board_type(conn, &space_id)?;
    }
    Ok(())
}

fn ensure_column_exists(
    conn: &Connection,
    table: &str,
    column: &str,
    alter_sql: &str,
) -> Result<()> {
    let mut stmt = conn.prepare(&format!("PRAGMA table_info({})", table))?;
    let cols = stmt
        .query_map([], |row| row.get::<_, String>(1))?
        .collect::<Result<Vec<_>>>()?;
    if !cols.iter().any(|c| c == column) {
        conn.execute(alter_sql, [])?;
    }
    Ok(())
}

fn drop_column_if_exists(conn: &Connection, table: &str, column: &str) -> Result<()> {
    let mut stmt = conn.prepare(&format!("PRAGMA table_info({})", table))?;
    let cols = stmt
        .query_map([], |row| row.get::<_, String>(1))?
        .collect::<Result<Vec<_>>>()?;
    if cols.iter().any(|c| c == column) {
        conn.execute(&format!("ALTER TABLE {} DROP COLUMN {}", table, column), [])?;
    }
    Ok(())
}
