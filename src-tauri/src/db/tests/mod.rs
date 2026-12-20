mod boards;
mod markdown_and_linked;
mod objects_and_blocks;
mod security;
mod spaces_and_views;

use super::*;

fn setup_test_db() -> Connection {
    let conn = Connection::open_in_memory().expect("open in-memory db");
    configure_connection(&conn).expect("configure");
    run_migrations(&conn).expect("migrate");
    seed_defaults_if_empty(&conn).expect("seed");
    conn
}

fn fts_search_ids(conn: &Connection, query: &str) -> Vec<String> {
    let mut stmt = conn
        .prepare("SELECT object_id FROM objects_fts WHERE objects_fts MATCH ?1")
        .expect("prepare fts query");
    stmt.query_map([query], |row| row.get::<_, String>(0))
        .expect("run fts query")
        .collect::<Result<Vec<_>>>()
        .expect("collect fts ids")
}
