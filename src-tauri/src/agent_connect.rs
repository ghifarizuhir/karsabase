use crate::auth::{create_api_key, revoke_active_keys_by_name, ApiKeyRecord, CreateApiKeyInput};
use crate::vault::{atomic_write_secret_text, restrict_file_permissions};
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentIntegrationStatus {
    pub id: String,
    pub name: String,
    pub config_path: String,
    pub config_exists: bool,
    pub installed: bool,
    pub connected: bool,
    pub supports_auto_connect: bool,
    pub download_url: String,
    pub cli_command: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConnectAgentInput {
    pub agent_id: String,
    pub allowed_space_ids: Vec<String>,
    pub access: String,
    pub expires_in_days: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConnectAgentResult {
    pub agent: AgentIntegrationStatus,
    pub key: ApiKeyRecord,
}

struct AgentDef {
    id: &'static str,
    name: &'static str,
    supports_auto_connect: bool,
    download_url: &'static str,
}

const SUPPORTED_AGENTS: &[AgentDef] = &[
    AgentDef {
        id: "antigravity",
        name: "Antigravity",
        supports_auto_connect: true,
        download_url: "https://antigravity.google",
    },
    AgentDef {
        id: "opencode",
        name: "OpenCode",
        supports_auto_connect: true,
        download_url: "https://opencode.ai",
    },
    AgentDef {
        id: "claude_desktop",
        name: "Claude Desktop",
        supports_auto_connect: true,
        download_url: "https://claude.ai/download",
    },
    AgentDef {
        id: "claude_code",
        name: "Claude Code",
        supports_auto_connect: true,
        download_url: "https://docs.anthropic.com/en/docs/claude-code",
    },
    AgentDef {
        id: "chatgpt",
        name: "ChatGPT",
        supports_auto_connect: false,
        download_url: "https://chatgpt.com/download",
    },
    AgentDef {
        id: "codex",
        name: "Codex",
        supports_auto_connect: false,
        download_url: "https://openai.com/codex",
    },
    AgentDef {
        id: "cursor",
        name: "Cursor",
        supports_auto_connect: true,
        download_url: "https://cursor.com",
    },
];

fn home_dir() -> Option<PathBuf> {
    if cfg!(windows) {
        std::env::var_os("USERPROFILE")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(PathBuf::from))
    } else {
        std::env::var_os("HOME").map(PathBuf::from)
    }
}

fn agent_config_path(agent_id: &str) -> Result<PathBuf, String> {
    match agent_id {
        "claude_desktop" => {
            if cfg!(windows) {
                let appdata = std::env::var_os("APPDATA")
                    .ok_or_else(|| "APPDATA environment variable not found".to_string())?;
                Ok(PathBuf::from(appdata)
                    .join("Claude")
                    .join("claude_desktop_config.json"))
            } else if cfg!(target_os = "macos") {
                let home = home_dir().ok_or_else(|| "HOME directory not found".to_string())?;
                Ok(home
                    .join("Library")
                    .join("Application Support")
                    .join("Claude")
                    .join("claude_desktop_config.json"))
            } else {
                let base = std::env::var_os("XDG_CONFIG_HOME")
                    .map(PathBuf::from)
                    .or_else(|| home_dir().map(|h| h.join(".config")))
                    .ok_or_else(|| "config directory not found".to_string())?;
                Ok(base.join("Claude").join("claude_desktop_config.json"))
            }
        }
        "claude_code" => {
            let home = home_dir().ok_or_else(|| "home directory not found".to_string())?;
            Ok(home.join(".claude.json"))
        }
        "cursor" => {
            let home = home_dir().ok_or_else(|| "home directory not found".to_string())?;
            Ok(home.join(".cursor").join("mcp.json"))
        }
        "antigravity" => {
            let home = home_dir().ok_or_else(|| "home directory not found".to_string())?;
            Ok(home
                .join(".gemini")
                .join("antigravity")
                .join("mcp_config.json"))
        }
        "opencode" => {
            let home = home_dir().ok_or_else(|| "home directory not found".to_string())?;
            Ok(home.join(".config").join("opencode").join("opencode.json"))
        }
        "codex" => {
            let home = home_dir().ok_or_else(|| "home directory not found".to_string())?;
            Ok(home.join(".codex").join("config.toml"))
        }
        "chatgpt" => {
            let home = home_dir().ok_or_else(|| "home directory not found".to_string())?;
            if cfg!(target_os = "macos") {
                Ok(home
                    .join("Library")
                    .join("Application Support")
                    .join("com.openai.chat"))
            } else {
                Ok(home.join(".config").join("chatgpt"))
            }
        }
        other => Err(format!("unsupported agent '{}'", other)),
    }
}

fn is_agent_installed(agent_id: &str, config_path: &Path) -> bool {
    if config_path.exists() {
        return true;
    }
    match agent_id {
        "claude_desktop" | "cursor" | "antigravity" | "opencode" | "codex" => {
            config_path.parent().is_some_and(|p| p.exists())
        }
        "claude_code" => home_dir().is_some_and(|h| h.join(".claude").exists()),
        "chatgpt" => false,
        _ => false,
    }
}

fn find_agent_def(agent_id: &str) -> Result<&'static AgentDef, String> {
    SUPPORTED_AGENTS
        .iter()
        .find(|a| a.id == agent_id)
        .ok_or_else(|| format!("unsupported agent '{}'", agent_id))
}

/// Resolves the best command path for `karsabase-cli`: prefers a sibling binary next to the
/// running desktop executable, falling back to `karsabase-cli` on `PATH`.
pub fn resolve_karsabase_cli_command() -> String {
    let bin_name = if cfg!(windows) {
        "karsabase-cli.exe"
    } else {
        "karsabase-cli"
    };
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let sibling = dir.join(bin_name);
            if sibling.exists() {
                return sibling.to_string_lossy().to_string();
            }
        }
    }
    "karsabase-cli".to_string()
}

fn read_config_object(path: &Path) -> Result<Map<String, Value>, String> {
    if !path.exists() {
        return Ok(Map::new());
    }
    let raw = std::fs::read_to_string(path)
        .map_err(|err| format!("failed to read '{}': {}", path.display(), err))?;
    if raw.trim().is_empty() {
        return Ok(Map::new());
    }
    let val: Value = serde_json::from_str(&raw)
        .map_err(|err| format!("invalid JSON in '{}': {}", path.display(), err))?;
    val.as_object().cloned().ok_or_else(|| {
        format!(
            "config file '{}' must contain a JSON object",
            path.display()
        )
    })
}

fn is_karsabase_configured(agent_id: &str, path: &Path) -> bool {
    if !path.is_file() {
        return false;
    }
    if agent_id == "codex" {
        return std::fs::read_to_string(path)
            .map(|raw| raw.contains("[mcp_servers.karsabase]"))
            .unwrap_or(false);
    }
    let Ok(obj) = read_config_object(path) else {
        return false;
    };
    if agent_id == "opencode" {
        return obj
            .get("mcp")
            .and_then(|v| v.as_object())
            .map(|servers| servers.contains_key("karsabase"))
            .unwrap_or(false);
    }
    obj.get("mcpServers")
        .and_then(|v| v.as_object())
        .map(|servers| servers.contains_key("karsabase"))
        .unwrap_or(false)
}

pub fn list_agent_integrations() -> Vec<AgentIntegrationStatus> {
    let cli_command = resolve_karsabase_cli_command();
    SUPPORTED_AGENTS
        .iter()
        .filter_map(|def| {
            let path = agent_config_path(def.id).ok()?;
            let config_exists = path.is_file();
            let installed = is_agent_installed(def.id, &path);
            let connected = config_exists && is_karsabase_configured(def.id, &path);
            Some(AgentIntegrationStatus {
                id: def.id.to_string(),
                name: def.name.to_string(),
                config_path: path.to_string_lossy().to_string(),
                config_exists,
                installed,
                connected,
                supports_auto_connect: def.supports_auto_connect,
                download_url: def.download_url.to_string(),
                cli_command: cli_command.clone(),
            })
        })
        .collect()
}

fn write_backup_if_exists(path: &Path) {
    if !path.exists() {
        return;
    }
    if let Some(name) = path.file_name().and_then(|s| s.to_str()) {
        let backup = path.with_file_name(format!("{}.karsabase.bak", name));
        if std::fs::copy(path, &backup).is_ok() {
            if let Err(err) = restrict_file_permissions(&backup) {
                eprintln!(
                    "[agent_connect] failed to restrict backup permissions: {}",
                    err
                );
            }
        }
    }
}

fn remove_backup_if_exists(path: &Path) {
    if let Some(name) = path.file_name().and_then(|s| s.to_str()) {
        let backup = path.with_file_name(format!("{}.karsabase.bak", name));
        if backup.exists() {
            let _ = std::fs::remove_file(backup);
        }
    }
}

fn connect_agent_at_path(
    conn: &Connection,
    db_path: Option<&Path>,
    def: &AgentDef,
    path: &Path,
    input: ConnectAgentInput,
) -> Result<ConnectAgentResult, String> {
    if !def.supports_auto_connect {
        return Err(format!("{} requires manual setup.", def.name));
    }
    let mut root = read_config_object(path)?;

    // Revoke any previously active keys for this agent so reconnecting/changing
    // permissions doesn't leave stale credentials active.
    let _ = revoke_active_keys_by_name(conn, def.name);

    let created = create_api_key(
        conn,
        CreateApiKeyInput {
            name: def.name.to_string(),
            allowed_space_ids: input.allowed_space_ids,
            access: input.access,
            expires_in_days: input.expires_in_days,
        },
    )
    .map_err(|err| err.to_string())?;

    let cli_command = resolve_karsabase_cli_command();
    let mut env_map = Map::new();
    env_map.insert(
        "KARSABASE_API_KEY".to_string(),
        Value::String(created.plaintext_key),
    );
    if let Some(db) = db_path {
        env_map.insert(
            "KARSABASE_DB_PATH".to_string(),
            Value::String(db.to_string_lossy().to_string()),
        );
    }

    if def.id == "opencode" {
        let server_entry = json!({
            "type": "local",
            "command": [cli_command, "mcp"],
            "environment": Value::Object(env_map),
        });
        if !root.get("mcp").is_some_and(|v| v.is_object()) {
            root.insert("mcp".to_string(), Value::Object(Map::new()));
        }
        if let Some(servers) = root.get_mut("mcp").and_then(|v| v.as_object_mut()) {
            servers.insert("karsabase".to_string(), server_entry);
        }
    } else {
        let server_entry = json!({
            "command": cli_command,
            "args": ["mcp"],
            "env": Value::Object(env_map),
        });
        if !root.get("mcpServers").is_some_and(|v| v.is_object()) {
            root.insert("mcpServers".to_string(), Value::Object(Map::new()));
        }
        if let Some(servers) = root.get_mut("mcpServers").and_then(|v| v.as_object_mut()) {
            servers.insert("karsabase".to_string(), server_entry);
        }
    }

    write_backup_if_exists(path);
    let mut pretty = serde_json::to_string_pretty(&Value::Object(root))
        .map_err(|err| format!("failed to serialize MCP config: {}", err))?;
    pretty.push('\n');
    atomic_write_secret_text(path, &pretty)?;
    remove_backup_if_exists(path);

    Ok(ConnectAgentResult {
        agent: AgentIntegrationStatus {
            id: def.id.to_string(),
            name: def.name.to_string(),
            config_path: path.to_string_lossy().to_string(),
            config_exists: true,
            installed: true,
            connected: true,
            supports_auto_connect: def.supports_auto_connect,
            download_url: def.download_url.to_string(),
            cli_command,
        },
        key: created.key,
    })
}

pub fn connect_agent(
    conn: &Connection,
    db_path: Option<&Path>,
    input: ConnectAgentInput,
) -> Result<ConnectAgentResult, String> {
    let def = find_agent_def(&input.agent_id)?;
    let path = agent_config_path(def.id)?;
    connect_agent_at_path(conn, db_path, def, &path, input)
}

fn disconnect_agent_at_path(
    conn: &Connection,
    def: &AgentDef,
    path: &Path,
) -> Result<AgentIntegrationStatus, String> {
    let cli_command = resolve_karsabase_cli_command();

    if path.is_file() && def.supports_auto_connect {
        let mut root = read_config_object(path)?;
        if def.id == "opencode" {
            if let Some(servers) = root.get_mut("mcp").and_then(|v| v.as_object_mut()) {
                servers.remove("karsabase");
            }
        } else if let Some(servers) = root.get_mut("mcpServers").and_then(|v| v.as_object_mut()) {
            servers.remove("karsabase");
        }
        let mut pretty = serde_json::to_string_pretty(&Value::Object(root))
            .map_err(|err| format!("failed to serialize MCP config: {}", err))?;
        pretty.push('\n');
        atomic_write_secret_text(path, &pretty)?;
        remove_backup_if_exists(path);
    }

    // Revoke active API keys belonging to this agent so credentials cannot be reused.
    let _ = revoke_active_keys_by_name(conn, def.name);

    let config_exists = path.is_file();
    let installed = is_agent_installed(def.id, path);

    Ok(AgentIntegrationStatus {
        id: def.id.to_string(),
        name: def.name.to_string(),
        config_path: path.to_string_lossy().to_string(),
        config_exists,
        installed,
        connected: false,
        supports_auto_connect: def.supports_auto_connect,
        download_url: def.download_url.to_string(),
        cli_command,
    })
}

pub fn disconnect_agent(
    conn: &Connection,
    agent_id: &str,
) -> Result<AgentIntegrationStatus, String> {
    let def = find_agent_def(agent_id)?;
    let path = agent_config_path(def.id)?;
    disconnect_agent_at_path(conn, def, &path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::auth::list_api_keys;
    use crate::db::open_and_init;
    use uuid::Uuid;

    #[test]
    fn supported_agents_list_contains_expected_apps() {
        let list = list_agent_integrations();
        let ids: Vec<&str> = list.iter().map(|a| a.id.as_str()).collect();
        assert!(ids.contains(&"antigravity"));
        assert!(ids.contains(&"opencode"));
        assert!(ids.contains(&"claude_desktop"));
        assert!(ids.contains(&"claude_code"));
        assert!(ids.contains(&"chatgpt"));
        assert!(ids.contains(&"codex"));
        assert!(ids.contains(&"cursor"));
    }

    #[test]
    fn reconnect_and_disconnect_revoke_previous_agent_keys() {
        let dir = std::env::temp_dir().join(format!("karsabase_agent_test_{}", Uuid::new_v4()));
        std::fs::create_dir_all(&dir).expect("create dir");
        let db_path = dir.join("test.db");
        let conn = open_and_init(&db_path).expect("open_and_init");
        let cfg_path = dir.join("mcp_config.json");
        let def = find_agent_def("cursor").expect("cursor def");

        let first = connect_agent_at_path(
            &conn,
            Some(&db_path),
            def,
            &cfg_path,
            ConnectAgentInput {
                agent_id: "cursor".to_string(),
                allowed_space_ids: vec!["*".to_string()],
                access: "read".to_string(),
                expires_in_days: None,
            },
        )
        .expect("first connect");
        assert!(first.agent.connected);

        let second = connect_agent_at_path(
            &conn,
            Some(&db_path),
            def,
            &cfg_path,
            ConnectAgentInput {
                agent_id: "cursor".to_string(),
                allowed_space_ids: vec!["*".to_string()],
                access: "read_write".to_string(),
                expires_in_days: None,
            },
        )
        .expect("second connect");
        assert_ne!(first.key.id, second.key.id);

        let keys_after_reconnect = list_api_keys(&conn).expect("list keys");
        let first_rec = keys_after_reconnect
            .iter()
            .find(|k| k.id == first.key.id)
            .unwrap();
        let second_rec = keys_after_reconnect
            .iter()
            .find(|k| k.id == second.key.id)
            .unwrap();
        assert!(first_rec.revoked_at.is_some());
        assert!(second_rec.revoked_at.is_none());

        let disc = disconnect_agent_at_path(&conn, def, &cfg_path).expect("disconnect");
        assert!(!disc.connected);

        let keys_after_disc = list_api_keys(&conn).expect("list keys after disconnect");
        assert!(keys_after_disc.iter().all(|k| k.revoked_at.is_some()));

        let _ = std::fs::remove_dir_all(&dir);
    }
}
