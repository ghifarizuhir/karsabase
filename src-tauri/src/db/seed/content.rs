use rusqlite::params;
use rusqlite::Connection;
use rusqlite::Result;
use uuid::Uuid;

pub struct SeedBlock {
    pub block_type: &'static str,
    pub text: &'static str,
    pub props_json: &'static str,
}

#[allow(clippy::too_many_arguments)]
pub fn seed_onboarding_doc(
    conn: &Connection,
    space_id: &str,
    type_id: &str,
    title: &str,
    icon: &str,
    folder_path: &str,
    now: i64,
    blocks: &[SeedBlock],
) -> Result<String> {
    let object_id = Uuid::new_v4().to_string();
    conn.execute(
        "INSERT INTO objects (id, space_id, type_id, title, icon, folder_path, is_archived, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, 0, ?7, ?8)",
        params![object_id, space_id, type_id, title, icon, folder_path, now, now],
    )?;

    let mut fts_parts: Vec<&str> = Vec::new();
    for (position, blk) in blocks.iter().enumerate() {
        let content_json = if blk.block_type == "divider" || blk.block_type == "table" {
            "[]".to_string()
        } else {
            serde_json::json!([{ "text": blk.text }]).to_string()
        };
        conn.execute(
            "INSERT INTO blocks (id, object_id, parent_block_id, position, block_type, content_json, props_json)
             VALUES (?1, ?2, NULL, ?3, ?4, ?5, ?6)",
            params![
                Uuid::new_v4().to_string(),
                object_id,
                position as i64,
                blk.block_type,
                content_json,
                blk.props_json,
            ],
        )?;
        if !blk.text.is_empty() {
            fts_parts.push(blk.text);
        }
    }

    conn.execute(
        "INSERT INTO objects_fts (object_id, title, body) VALUES (?1, ?2, ?3)",
        params![object_id, title, fts_parts.join("\n")],
    )?;

    Ok(object_id)
}
