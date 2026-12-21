/// Legacy 64-bit FNV-1a hex digest kept only to verify pre-SHA-256 stored hashes.
pub fn fnv1a_hex(bytes: &[u8]) -> String {
    let mut hash: u64 = 0xcbf29ce484222325;
    for &b in bytes {
        hash ^= b as u64;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    format!("{:016x}", hash)
}

/// Current content hash for linked-folder files (SHA-256 hex).
pub fn content_hash_hex(bytes: &[u8]) -> String {
    crate::auth::sha256_hex(bytes)
}

/// Checks a stored `file_hash` against file bytes, accepting both the current SHA-256
/// format (64 hex chars) and legacy FNV-1a hashes (16 hex chars) for smooth migration.
pub fn stored_hash_matches(stored: &str, bytes: &[u8]) -> bool {
    let trimmed = stored.trim();
    if trimmed.len() == 16 {
        fnv1a_hex(bytes) == trimmed
    } else {
        content_hash_hex(bytes) == trimmed
    }
}
