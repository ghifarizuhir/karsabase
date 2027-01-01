use rusqlite::{params, Connection, Result};
use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};
use uuid::Uuid;

pub const API_KEY_PREFIX: &str = "krt_";
pub const ACCESS_READ: &str = "read";
pub const ACCESS_READ_WRITE: &str = "read_write";

type ApiKeyAuthRow = (String, String, String, String, Option<i64>, Option<i64>);

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiKeyRecord {
    pub id: String,
    pub name: String,
    pub key_prefix: String,
    pub allowed_space_ids: Vec<String>,
    pub access: String,
    pub expires_at: Option<i64>,
    pub last_used_at: Option<i64>,
    pub revoked_at: Option<i64>,
    pub created_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreatedApiKey {
    pub key: ApiKeyRecord,
    pub plaintext_key: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateApiKeyInput {
    pub name: String,
    pub allowed_space_ids: Vec<String>,
    pub access: String,
    pub expires_in_days: Option<i64>,
}

#[derive(Debug, Clone)]
pub struct AccessContext {
    pub key_id: String,
    pub name: String,
    pub allowed_space_ids: Vec<String>,
    pub access: String,
}

impl AccessContext {
    pub fn allows_all_spaces(&self) -> bool {
        self.allowed_space_ids.iter().any(|s| s == "*")
    }

    pub fn can_access_space(&self, space_id: &str) -> bool {
        self.allows_all_spaces() || self.allowed_space_ids.iter().any(|s| s == space_id)
    }

    pub fn can_write(&self) -> bool {
        self.access == ACCESS_READ_WRITE
    }

    pub fn require_space_read(&self, space_id: &str) -> std::result::Result<(), String> {
        if !self.can_access_space(space_id) {
            return Err(format!(
                "access denied: key '{}' does not have access to space '{}'",
                self.name, space_id
            ));
        }
        Ok(())
    }

    pub fn require_space_write(&self, space_id: &str) -> std::result::Result<(), String> {
        self.require_space_read(space_id)?;
        if !self.can_write() {
            return Err(format!("access denied: key '{}' is read-only", self.name));
        }
        Ok(())
    }
}

fn now_epoch_secs() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

fn invalid_input(msg: impl Into<String>) -> rusqlite::Error {
    rusqlite::Error::InvalidParameterName(msg.into())
}

/// Pure-Rust FIPS 180-4 SHA-256 returning lowercase hex digest.
/// Used to hash `krt_...` API keys at rest with zero external crate dependencies.
pub fn sha256_hex(input: &[u8]) -> String {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];

    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];

    let bit_len = (input.len() as u64) * 8;
    let mut padded = input.to_vec();
    padded.push(0x80);
    while (padded.len() % 64) != 56 {
        padded.push(0);
    }
    padded.extend_from_slice(&bit_len.to_be_bytes());

    for chunk in padded.as_chunks::<64>().0 {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                chunk[i * 4],
                chunk[i * 4 + 1],
                chunk[i * 4 + 2],
                chunk[i * 4 + 3],
            ]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }

        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let temp1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = s0.wrapping_add(maj);

            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(temp1);
            d = c;
            c = b;
            b = a;
            a = temp1.wrapping_add(temp2);
        }

        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
        h[5] = h[5].wrapping_add(f);
        h[6] = h[6].wrapping_add(g);
        h[7] = h[7].wrapping_add(hh);
    }

    format!(
        "{:08x}{:08x}{:08x}{:08x}{:08x}{:08x}{:08x}{:08x}",
        h[0], h[1], h[2], h[3], h[4], h[5], h[6], h[7]
    )
}

pub fn generate_plaintext_key() -> String {
    let a = Uuid::new_v4().simple().to_string();
    let b = Uuid::new_v4().simple().to_string();
    format!("{}{}{}", API_KEY_PREFIX, a, &b[..16])
}

pub fn format_key_prefix(plaintext: &str) -> String {
    if plaintext.len() <= 12 {
        return plaintext.to_string();
    }
    let head = &plaintext[..7];
    let tail = &plaintext[plaintext.len() - 4..];
    format!("{}...{}", head, tail)
}

fn parse_space_ids(json: &str) -> Vec<String> {
    serde_json::from_str::<Vec<String>>(json).unwrap_or_default()
}

pub fn create_api_key(conn: &Connection, input: CreateApiKeyInput) -> Result<CreatedApiKey> {
    let name = input.name.trim().to_string();
    if name.is_empty() {
        return Err(invalid_input("API key name cannot be empty"));
    }

    let access = match input.access.trim() {
        ACCESS_READ => ACCESS_READ.to_string(),
        ACCESS_READ_WRITE => ACCESS_READ_WRITE.to_string(),
        other => return Err(invalid_input(format!("invalid access mode: {}", other))),
    };

    let mut allowed: Vec<String> = input
        .allowed_space_ids
        .into_iter()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();
    if allowed.is_empty() {
        return Err(invalid_input(
            "select at least one space or allow all spaces",
        ));
    }
    if allowed.iter().any(|s| s == "*") {
        allowed = vec!["*".to_string()];
    }

    let now = now_epoch_secs();
    let expires_at = match input.expires_in_days {
        Some(days) if days > 0 => Some(now + days * 86_400),
        Some(_) => return Err(invalid_input("expires_in_days must be positive")),
        None => None,
    };

    let id = Uuid::new_v4().to_string();
    let plaintext_key = generate_plaintext_key();
    let key_prefix = format_key_prefix(&plaintext_key);
    let key_hash = sha256_hex(plaintext_key.as_bytes());
    let allowed_json = serde_json::to_string(&allowed).unwrap_or_else(|_| "[]".to_string());

    conn.execute(
        "INSERT INTO api_keys (id, name, key_prefix, key_hash, allowed_space_ids, access, expires_at, last_used_at, revoked_at, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, NULL, NULL, ?8)",
        params![id, name, key_prefix, key_hash, allowed_json, access, expires_at, now],
    )?;

    Ok(CreatedApiKey {
        key: ApiKeyRecord {
            id,
            name,
            key_prefix,
            allowed_space_ids: allowed,
            access,
            expires_at,
            last_used_at: None,
            revoked_at: None,
            created_at: now,
        },
        plaintext_key,
    })
}

pub fn list_api_keys(conn: &Connection) -> Result<Vec<ApiKeyRecord>> {
    let mut stmt = conn.prepare(
        "SELECT id, name, key_prefix, allowed_space_ids, access, expires_at, last_used_at, revoked_at, created_at
         FROM api_keys
         WHERE is_ephemeral = 0
         ORDER BY created_at DESC",
    )?;
    let rows = stmt.query_map([], |row| {
        let allowed_raw: String = row.get(3)?;
        Ok(ApiKeyRecord {
            id: row.get(0)?,
            name: row.get(1)?,
            key_prefix: row.get(2)?,
            allowed_space_ids: parse_space_ids(&allowed_raw),
            access: row.get(4)?,
            expires_at: row.get(5)?,
            last_used_at: row.get(6)?,
            revoked_at: row.get(7)?,
            created_at: row.get(8)?,
        })
    })?;
    rows.collect()
}

pub fn revoke_api_key(conn: &Connection, id: &str) -> Result<ApiKeyRecord> {
    let now = now_epoch_secs();
    let changed = conn.execute(
        "UPDATE api_keys SET revoked_at = COALESCE(revoked_at, ?1) WHERE id = ?2",
        params![now, id],
    )?;
    if changed == 0 {
        return Err(rusqlite::Error::QueryReturnedNoRows);
    }
    conn.query_row(
        "SELECT id, name, key_prefix, allowed_space_ids, access, expires_at, last_used_at, revoked_at, created_at
         FROM api_keys WHERE id = ?1",
        params![id],
        |row| {
            let allowed_raw: String = row.get(3)?;
            Ok(ApiKeyRecord {
                id: row.get(0)?,
                name: row.get(1)?,
                key_prefix: row.get(2)?,
                allowed_space_ids: parse_space_ids(&allowed_raw),
                access: row.get(4)?,
                expires_at: row.get(5)?,
                last_used_at: row.get(6)?,
                revoked_at: row.get(7)?,
                created_at: row.get(8)?,
            })
        },
    )
}

pub fn delete_api_key(conn: &Connection, id: &str) -> Result<()> {
    let changed = conn.execute("DELETE FROM api_keys WHERE id = ?1", params![id])?;
    if changed == 0 {
        return Err(rusqlite::Error::QueryReturnedNoRows);
    }
    Ok(())
}

/// Validates a plaintext `krt_...` token against `api_keys`, checks revocation/expiry,
/// updates `last_used_at`, and returns the enforced `AccessContext`.
pub fn verify_api_key(
    conn: &Connection,
    plaintext_key: &str,
) -> std::result::Result<AccessContext, String> {
    let trimmed = plaintext_key.trim();
    if trimmed.is_empty() {
        return Err("missing API key".to_string());
    }
    let key_hash = sha256_hex(trimmed.as_bytes());
    let row: Option<ApiKeyAuthRow> = conn
        .query_row(
            "SELECT id, name, allowed_space_ids, access, expires_at, revoked_at
             FROM api_keys WHERE key_hash = ?1",
            params![key_hash],
            |row| {
                Ok((
                    row.get(0)?,
                    row.get(1)?,
                    row.get(2)?,
                    row.get(3)?,
                    row.get(4)?,
                    row.get(5)?,
                ))
            },
        )
        .ok();

    let Some((id, name, allowed_raw, access, expires_at, revoked_at)) = row else {
        return Err("invalid API key".to_string());
    };
    if revoked_at.is_some() {
        return Err(format!("API key '{}' has been revoked", name));
    }
    let now = now_epoch_secs();
    if let Some(exp) = expires_at {
        if now >= exp {
            return Err(format!("API key '{}' has expired", name));
        }
    }

    let _ = conn.execute(
        "UPDATE api_keys SET last_used_at = ?1 WHERE id = ?2",
        params![now, id],
    );

    Ok(AccessContext {
        key_id: id,
        name,
        allowed_space_ids: parse_space_ids(&allowed_raw),
        access,
    })
}

/// Re-validates an already-authenticated API key by ID against `api_keys`,
/// checking revocation/expiry and updating `last_used_at`.
/// Used by long-lived MCP sessions so revoked/expired keys stop working immediately.
pub fn verify_api_key_by_id(
    conn: &Connection,
    key_id: &str,
) -> std::result::Result<AccessContext, String> {
    let row: Option<ApiKeyAuthRow> = conn
        .query_row(
            "SELECT id, name, allowed_space_ids, access, expires_at, revoked_at
             FROM api_keys WHERE id = ?1",
            params![key_id],
            |row| {
                Ok((
                    row.get(0)?,
                    row.get(1)?,
                    row.get(2)?,
                    row.get(3)?,
                    row.get(4)?,
                    row.get(5)?,
                ))
            },
        )
        .ok();

    let Some((id, name, allowed_raw, access, expires_at, revoked_at)) = row else {
        return Err("API key no longer exists".to_string());
    };
    if revoked_at.is_some() {
        return Err(format!("API key '{}' has been revoked", name));
    }
    let now = now_epoch_secs();
    if let Some(exp) = expires_at {
        if now >= exp {
            return Err(format!("API key '{}' has expired", name));
        }
    }

    let _ = conn.execute(
        "UPDATE api_keys SET last_used_at = ?1 WHERE id = ?2",
        params![now, id],
    );

    Ok(AccessContext {
        key_id: id,
        name,
        allowed_space_ids: parse_space_ids(&allowed_raw),
        access,
    })
}

/// Revokes all active (non-revoked) API keys matching `name` (case-insensitive).
/// Returns the number of keys revoked.
pub fn revoke_active_keys_by_name(conn: &Connection, name: &str) -> Result<usize> {
    let now = now_epoch_secs();
    conn.execute(
        "UPDATE api_keys SET revoked_at = ?1 WHERE lower(name) = lower(?2) AND revoked_at IS NULL",
        params![now, name.trim()],
    )
}

/// Issues a short-lived `read_write` key scoped strictly to a single space for an
/// internal `agent_runner` execution. Hidden from `list_api_keys` (`is_ephemeral = 1`).
pub fn create_ephemeral_run_key(
    conn: &Connection,
    run_id: &str,
    space_id: &str,
) -> Result<CreatedApiKey> {
    let short_id = if run_id.len() > 8 {
        &run_id[..8]
    } else {
        run_id
    };
    let name = format!("run:{}", short_id);
    let now = now_epoch_secs();
    let expires_at = Some(now + 86_400);
    let id = Uuid::new_v4().to_string();
    let plaintext_key = generate_plaintext_key();
    let key_prefix = format_key_prefix(&plaintext_key);
    let key_hash = sha256_hex(plaintext_key.as_bytes());
    let allowed = vec![space_id.to_string()];
    let allowed_json = serde_json::to_string(&allowed).unwrap_or_else(|_| "[]".to_string());

    conn.execute(
        "INSERT INTO api_keys (id, name, key_prefix, key_hash, allowed_space_ids, access, expires_at, last_used_at, revoked_at, created_at, is_ephemeral)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, NULL, NULL, ?8, 1)",
        params![
            id,
            name,
            key_prefix,
            key_hash,
            allowed_json,
            ACCESS_READ_WRITE,
            expires_at,
            now
        ],
    )?;

    Ok(CreatedApiKey {
        key: ApiKeyRecord {
            id,
            name,
            key_prefix,
            allowed_space_ids: allowed,
            access: ACCESS_READ_WRITE.to_string(),
            expires_at,
            last_used_at: None,
            revoked_at: None,
            created_at: now,
        },
        plaintext_key,
    })
}

/// Revokes any unrevoked ephemeral run keys (used during startup recovery after a crash).
pub fn revoke_all_ephemeral_keys(conn: &Connection) -> Result<usize> {
    let now = now_epoch_secs();
    conn.execute(
        "UPDATE api_keys SET revoked_at = ?1 WHERE is_ephemeral = 1 AND revoked_at IS NULL",
        params![now],
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::open_and_init;

    #[test]
    fn sha256_matches_standard_vectors() {
        assert_eq!(
            sha256_hex(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn api_key_lifecycle_and_scoping() {
        let dir = std::env::temp_dir().join(format!("karsabase_auth_test_{}", Uuid::new_v4()));
        std::fs::create_dir_all(&dir).expect("create dir");
        let conn = open_and_init(&dir.join("test.db")).expect("open_and_init");

        let created = create_api_key(
            &conn,
            CreateApiKeyInput {
                name: "Claude Code".to_string(),
                allowed_space_ids: vec!["space-a".to_string()],
                access: ACCESS_READ.to_string(),
                expires_in_days: Some(7),
            },
        )
        .expect("create key");

        assert!(created.plaintext_key.starts_with(API_KEY_PREFIX));
        assert!(created.key.key_prefix.contains("..."));

        let ctx = verify_api_key(&conn, &created.plaintext_key).expect("verify key");
        assert!(ctx.require_space_read("space-a").is_ok());
        assert!(ctx.require_space_read("space-b").is_err());
        assert!(ctx.require_space_write("space-a").is_err());

        let listed = list_api_keys(&conn).expect("list keys");
        assert_eq!(listed.len(), 1);
        assert!(listed[0].last_used_at.is_some());

        revoke_api_key(&conn, &created.key.id).expect("revoke key");
        assert!(verify_api_key(&conn, &created.plaintext_key).is_err());

        delete_api_key(&conn, &created.key.id).expect("delete key");
        assert!(list_api_keys(&conn).expect("list after delete").is_empty());

        let eph = create_ephemeral_run_key(&conn, "12345678-aaaa-bbbb", "space-a")
            .expect("create ephemeral");
        assert!(list_api_keys(&conn).expect("ephemeral hidden").is_empty());
        let eph_ctx = verify_api_key(&conn, &eph.plaintext_key).expect("verify ephemeral");
        assert!(eph_ctx.require_space_write("space-a").is_ok());
        assert!(eph_ctx.require_space_read("space-b").is_err());
        assert_eq!(revoke_all_ephemeral_keys(&conn).expect("revoke eph"), 1);
        assert!(verify_api_key(&conn, &eph.plaintext_key).is_err());

        let _ = std::fs::remove_dir_all(&dir);
    }
}
