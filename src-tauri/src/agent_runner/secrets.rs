use crate::vault::{atomic_write_text, restrict_file_permissions};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

pub const SECRETS_FILENAME: &str = "agent_secrets.json";

pub const ALLOWED_SECRET_KEYS: &[(&str, &str)] = &[
    ("GEMINI_API_KEY", "Gemini API Key"),
    ("GOOGLE_API_KEY", "Google AI / Cloud API Key"),
    ("ANTHROPIC_API_KEY", "Anthropic API Key"),
    ("OPENAI_API_KEY", "OpenAI API Key"),
    ("OPENROUTER_API_KEY", "OpenRouter API Key"),
];

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentSecretStatus {
    pub key: String,
    pub label: String,
    pub is_set: bool,
    pub preview: Option<String>,
}

pub fn is_allowed_secret_key(key: &str) -> bool {
    ALLOWED_SECRET_KEYS
        .iter()
        .any(|(allowed, _)| *allowed == key)
}

fn secrets_path(data_dir: &Path) -> PathBuf {
    data_dir.join(SECRETS_FILENAME)
}

pub fn mask_secret_preview(value: &str) -> String {
    let chars: Vec<char> = value.chars().collect();
    if chars.len() <= 8 {
        return "••••••••".to_string();
    }
    let head: String = chars[..4].iter().collect();
    let tail: String = chars[chars.len() - 4..].iter().collect();
    format!("{}…{}", head, tail)
}

fn read_secrets_map(data_dir: &Path) -> BTreeMap<String, String> {
    let path = secrets_path(data_dir);
    let Ok(raw) = std::fs::read_to_string(&path) else {
        return BTreeMap::new();
    };
    let parsed: BTreeMap<String, String> = serde_json::from_str(&raw).unwrap_or_default();
    parsed
        .into_iter()
        .filter(|(k, v)| is_allowed_secret_key(k) && !v.trim().is_empty())
        .collect()
}

fn write_secrets_map(data_dir: &Path, map: &BTreeMap<String, String>) -> Result<(), String> {
    let _ = std::fs::create_dir_all(data_dir);
    let path = secrets_path(data_dir);
    let json = serde_json::to_string_pretty(map)
        .map_err(|err| format!("failed to serialize agent secrets: {}", err))?;
    atomic_write_text(&path, &format!("{}\n", json))?;
    restrict_file_permissions(&path)?;
    Ok(())
}

pub fn list_agent_secrets(data_dir: &Path) -> Vec<AgentSecretStatus> {
    let map = read_secrets_map(data_dir);
    ALLOWED_SECRET_KEYS
        .iter()
        .map(|(key, label)| {
            let val = map.get(*key).filter(|v| !v.trim().is_empty());
            AgentSecretStatus {
                key: (*key).to_string(),
                label: (*label).to_string(),
                is_set: val.is_some(),
                preview: val.map(|v| mask_secret_preview(v)),
            }
        })
        .collect()
}

pub fn set_agent_secret(data_dir: &Path, key: &str, value: &str) -> Result<(), String> {
    let trimmed_key = key.trim();
    if !is_allowed_secret_key(trimmed_key) {
        return Err(format!(
            "unsupported secret key '{}': only allowlisted provider keys are permitted",
            trimmed_key
        ));
    }
    let trimmed_val = value.trim();
    if trimmed_val.is_empty() {
        return Err("secret value cannot be empty".to_string());
    }
    let mut map = read_secrets_map(data_dir);
    map.insert(trimmed_key.to_string(), trimmed_val.to_string());
    write_secrets_map(data_dir, &map)
}

pub fn delete_agent_secret(data_dir: &Path, key: &str) -> Result<(), String> {
    let trimmed_key = key.trim();
    if !is_allowed_secret_key(trimmed_key) {
        return Err(format!("unsupported secret key '{}'", trimmed_key));
    }
    let mut map = read_secrets_map(data_dir);
    map.remove(trimmed_key);
    write_secrets_map(data_dir, &map)
}

/// Loads allowlisted `(KEY, VALUE)` pairs for injection strictly into spawned CLI env.
pub fn load_secret_env_pairs(data_dir: &Path) -> Vec<(String, String)> {
    read_secrets_map(data_dir).into_iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use uuid::Uuid;

    #[test]
    fn rejects_non_allowlisted_secret_keys() {
        let dir = std::env::temp_dir().join(format!("karsabase_sec_reject_{}", Uuid::new_v4()));
        assert!(set_agent_secret(&dir, "PATH", "/evil").is_err());
        assert!(set_agent_secret(&dir, "LD_PRELOAD", "lib.so").is_err());
        assert!(delete_agent_secret(&dir, "COMSPEC").is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn secret_lifecycle_masks_preview_and_restricts_permissions() {
        let dir = std::env::temp_dir().join(format!("karsabase_sec_ok_{}", Uuid::new_v4()));
        set_agent_secret(&dir, "OPENAI_API_KEY", "sk-test-1234567890abcd").expect("set secret");

        let listed = list_agent_secrets(&dir);
        let openai = listed.iter().find(|s| s.key == "OPENAI_API_KEY").unwrap();
        assert!(openai.is_set);
        let preview = openai.preview.as_deref().unwrap();
        assert!(preview.starts_with("sk-t"));
        assert!(preview.ends_with("abcd"));
        assert!(!preview.contains("1234567890"));

        let pairs = load_secret_env_pairs(&dir);
        assert_eq!(pairs.len(), 1);
        assert_eq!(pairs[0].0, "OPENAI_API_KEY");

        delete_agent_secret(&dir, "OPENAI_API_KEY").expect("delete secret");
        let after = list_agent_secrets(&dir);
        assert!(
            !after
                .iter()
                .find(|s| s.key == "OPENAI_API_KEY")
                .unwrap()
                .is_set
        );

        let _ = std::fs::remove_dir_all(&dir);
    }
}
