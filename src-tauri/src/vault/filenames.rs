use std::path::Path;
use uuid::Uuid;

pub const MAX_FILE_BYTES: u64 = 2 * 1024 * 1024;

pub const MAX_SCAN_FILES: usize = 5000;

pub const BOARD_FILE_EXTENSION: &str = ".kboard.json";

pub fn is_ignored_dir(segment: &str) -> bool {
    if segment.starts_with('.') {
        return true;
    }
    matches!(
        segment.to_ascii_lowercase().as_str(),
        "node_modules" | "target" | "dist" | "build" | "__pycache__" | "vendor"
    )
}

pub fn is_secret_filename(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    lower.starts_with(".env")
        || lower.ends_with(".pem")
        || lower.ends_with(".key")
        || lower.ends_with(".pfx")
        || lower.ends_with(".p12")
        || matches!(
            lower.as_str(),
            "id_rsa"
                | "id_ed25519"
                | "id_ecdsa"
                | "id_dsa"
                | "credentials"
                | "secrets.json"
                | "secrets.yaml"
                | "secrets.yml"
        )
}

pub fn is_supported_markdown_filename(name: &str) -> bool {
    if name.starts_with(".karsabase-") || is_secret_filename(name) {
        return false;
    }
    let lower = name.to_ascii_lowercase();
    lower.ends_with(".md") || lower.ends_with(".markdown") || lower.ends_with(".txt")
}

pub fn is_supported_board_filename(name: &str) -> bool {
    if name.starts_with(".karsabase-") || is_secret_filename(name) {
        return false;
    }
    name.to_ascii_lowercase().ends_with(BOARD_FILE_EXTENSION)
}

pub fn is_supported_vault_filename(name: &str) -> bool {
    is_supported_markdown_filename(name) || is_supported_board_filename(name)
}

pub fn strip_board_extension(filename: &str) -> String {
    let lower = filename.to_ascii_lowercase();
    let stem = if lower.ends_with(BOARD_FILE_EXTENSION) {
        &filename[..filename.len() - BOARD_FILE_EXTENSION.len()]
    } else {
        filename
    };
    let clean = stem.trim();
    if clean.is_empty() {
        "Untitled".to_string()
    } else {
        clean.to_string()
    }
}

pub fn strip_markdown_extension(filename: &str) -> String {
    let lower = filename.to_ascii_lowercase();
    let stem = if lower.ends_with(".markdown") {
        &filename[..filename.len() - 9]
    } else if lower.ends_with(".txt") {
        &filename[..filename.len() - 4]
    } else if lower.ends_with(".md") {
        &filename[..filename.len() - 3]
    } else {
        filename
    };
    let clean = stem.trim();
    if clean.is_empty() {
        "Untitled".to_string()
    } else {
        clean.to_string()
    }
}

pub fn sanitize_filename_stem(raw: &str) -> String {
    let cleaned: String = raw
        .chars()
        .map(|ch| {
            if ch.is_control() || matches!(ch, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*')
            {
                ' '
            } else {
                ch
            }
        })
        .collect();
    let collapsed = cleaned.split_whitespace().collect::<Vec<_>>().join(" ");
    let trimmed = collapsed.trim().trim_matches('.');
    if trimmed.is_empty() {
        "Untitled".to_string()
    } else {
        trimmed.chars().take(120).collect()
    }
}

pub fn pick_unique_markdown_filename(dir: &Path, title: &str) -> String {
    let stem = sanitize_filename_stem(title);
    let candidate = format!("{}.md", stem);
    if !dir.join(&candidate).exists() {
        return candidate;
    }
    for n in 2..=9999 {
        let next = format!("{} {}.md", stem, n);
        if !dir.join(&next).exists() {
            return next;
        }
    }
    format!("{}-{}.md", stem, Uuid::new_v4().simple())
}

pub fn pick_unique_board_filename(dir: &Path, title: &str) -> String {
    let stem = sanitize_filename_stem(title);
    let candidate = format!("{}{}", stem, BOARD_FILE_EXTENSION);
    if !dir.join(&candidate).exists() {
        return candidate;
    }
    for n in 2..=9999 {
        let next = format!("{} {}{}", stem, n, BOARD_FILE_EXTENSION);
        if !dir.join(&next).exists() {
            return next;
        }
    }
    format!(
        "{}-{}{}",
        stem,
        Uuid::new_v4().simple(),
        BOARD_FILE_EXTENSION
    )
}
