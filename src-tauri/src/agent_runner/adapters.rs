use super::process_guard::configure_command_no_window;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use uuid::Uuid;

pub const ADAPTER_AGY: &str = "agy";
pub const ADAPTER_OPENCODE: &str = "opencode";
pub const ADAPTER_CLAUDE: &str = "claude";
pub const ADAPTER_CODEX: &str = "codex";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentAdapterInfo {
    pub id: String,
    pub label: String,
    pub available: bool,
    pub version: Option<String>,
    pub binary_path: Option<String>,
    pub install_hint: String,
}

pub(crate) fn is_valid_adapter(id: &str) -> bool {
    matches!(
        id,
        ADAPTER_AGY | ADAPTER_OPENCODE | ADAPTER_CLAUDE | ADAPTER_CODEX
    )
}

pub(crate) fn resolve_cli_binary(name: &str) -> Option<PathBuf> {
    let path_var = std::env::var_os("PATH")?;
    #[cfg(windows)]
    let candidates = [
        format!("{}.exe", name),
        format!("{}.cmd", name),
        format!("{}.bat", name),
        name.to_string(),
    ];
    #[cfg(unix)]
    let candidates = [name.to_string()];

    for dir in std::env::split_paths(&path_var) {
        for cand in &candidates {
            let full = dir.join(cand);
            if full.is_file() {
                return Some(full);
            }
        }
    }
    None
}

fn is_windows_cmd_shim(path: &Path) -> bool {
    #[cfg(windows)]
    {
        path.extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case("cmd") || e.eq_ignore_ascii_case("bat"))
    }
    #[cfg(not(windows))]
    {
        let _ = path;
        false
    }
}

fn probe_version(bin: &Path) -> Option<String> {
    let mut cmd = if is_windows_cmd_shim(bin) {
        let mut c = Command::new("cmd.exe");
        c.args(["/C", &bin.to_string_lossy(), "--version"]);
        c
    } else {
        let mut c = Command::new(bin);
        c.arg("--version");
        c
    };
    configure_command_no_window(&mut cmd);
    cmd.stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    let output = cmd.output().ok()?;
    if !output.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&output.stdout);
    let first = text.lines().next()?.trim();
    if first.is_empty() {
        None
    } else {
        Some(first.chars().take(64).collect())
    }
}

pub fn detect_adapters() -> Vec<AgentAdapterInfo> {
    let agy_bin = resolve_cli_binary(ADAPTER_AGY);
    let agy_ver = agy_bin.as_deref().and_then(probe_version);
    let opencode_bin = resolve_cli_binary(ADAPTER_OPENCODE);
    let opencode_ver = opencode_bin.as_deref().and_then(probe_version);
    let claude_bin = resolve_cli_binary(ADAPTER_CLAUDE);
    let claude_ver = claude_bin.as_deref().and_then(probe_version);
    let codex_bin = resolve_cli_binary(ADAPTER_CODEX);
    let codex_ver = codex_bin.as_deref().and_then(probe_version);

    vec![
        AgentAdapterInfo {
            id: ADAPTER_AGY.to_string(),
            label: "Antigravity CLI".to_string(),
            available: agy_bin.is_some(),
            version: agy_ver,
            binary_path: agy_bin.map(|p| p.to_string_lossy().to_string()),
            install_hint: "Install the Antigravity CLI (`agy`) and ensure it is on your PATH."
                .to_string(),
        },
        AgentAdapterInfo {
            id: ADAPTER_OPENCODE.to_string(),
            label: "OpenCode".to_string(),
            available: opencode_bin.is_some(),
            version: opencode_ver,
            binary_path: opencode_bin.map(|p| p.to_string_lossy().to_string()),
            install_hint:
                "Install OpenCode (`npm i -g opencode-ai`) and ensure `opencode` is on your PATH."
                    .to_string(),
        },
        AgentAdapterInfo {
            id: ADAPTER_CLAUDE.to_string(),
            label: "Claude Code".to_string(),
            available: claude_bin.is_some(),
            version: claude_ver,
            binary_path: claude_bin.map(|p| p.to_string_lossy().to_string()),
            install_hint: "Install Claude Code (`npm i -g @anthropic-ai/claude-code`) and ensure `claude` is on your PATH.".to_string(),
        },
        AgentAdapterInfo {
            id: ADAPTER_CODEX.to_string(),
            label: "Codex CLI".to_string(),
            available: codex_bin.is_some(),
            version: codex_ver,
            binary_path: codex_bin.map(|p| p.to_string_lossy().to_string()),
            install_hint: "Install OpenAI Codex CLI (`npm i -g @openai/codex`) and ensure `codex` is on your PATH.".to_string(),
        },
    ]
}

fn run_cli_list_models(bin: &Path, args: &[&str]) -> Vec<String> {
    let mut cmd = if is_windows_cmd_shim(bin) {
        let mut c = Command::new("cmd.exe");
        c.arg("/C").arg(bin);
        c.args(args);
        c
    } else {
        let mut c = Command::new(bin);
        c.args(args);
        c
    };
    configure_command_no_window(&mut cmd);
    cmd.stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());

    let Ok(output) = cmd.output() else {
        return Vec::new();
    };
    if !output.status.success() {
        return Vec::new();
    }

    let text = String::from_utf8_lossy(&output.stdout);
    let mut models = Vec::new();
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty()
            || trimmed.contains(' ')
            || trimmed.starts_with('[')
            || trimmed.starts_with("Usage")
        {
            continue;
        }
        if !models.iter().any(|m: &String| m == trimmed) {
            models.push(trimmed.to_string());
        }
    }
    models
}

pub fn list_adapter_models(adapter: &str) -> Vec<String> {
    match adapter {
        ADAPTER_OPENCODE => resolve_cli_binary(ADAPTER_OPENCODE)
            .map(|bin| run_cli_list_models(&bin, &["models"]))
            .unwrap_or_default(),
        ADAPTER_CLAUDE => vec![
            "sonnet".to_string(),
            "opus".to_string(),
            "haiku".to_string(),
        ],
        ADAPTER_CODEX => vec![
            "o3".to_string(),
            "o4-mini".to_string(),
            "gpt-5".to_string(),
        ],
        ADAPTER_AGY => Vec::new(),
        _ => Vec::new(),
    }
}

fn find_karsabase_cli_dir() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let parent = exe.parent()?;
    #[cfg(windows)]
    let cli_name = "karsabase-cli.exe";
    #[cfg(unix)]
    let cli_name = "karsabase-cli";
    if parent.join(cli_name).is_file() {
        return Some(parent.to_path_buf());
    }
    None
}

pub(crate) struct PreparedCommand {
    pub command: Command,
    pub stdin_payload: Option<String>,
    pub temp_prompt_file: Option<PathBuf>,
}

pub(crate) struct BuildCommandParams<'a> {
    pub adapter: &'a str,
    pub prompt: &'a str,
    pub cwd: &'a Path,
    pub session_id: Option<&'a str>,
    pub model: Option<&'a str>,
    pub api_key: &'a str,
    pub space_id: &'a str,
    pub db_path: &'a Path,
    pub extra_env: &'a [(String, String)],
}

fn build_temp_prompt_file(prompt: &str) -> Result<PathBuf, String> {
    let path = std::env::temp_dir().join(format!("karsabase_prompt_{}.md", Uuid::new_v4()));
    std::fs::write(&path, prompt)
        .map_err(|err| format!("failed to write temporary prompt file: {}", err))?;
    Ok(path)
}

pub(crate) fn build_adapter_command(p: BuildCommandParams<'_>) -> Result<PreparedCommand, String> {
    let bin = resolve_cli_binary(p.adapter)
        .ok_or_else(|| format!("adapter CLI '{}' was not found on PATH", p.adapter))?;

    let mut cmd = if is_windows_cmd_shim(&bin) {
        let mut c = Command::new("cmd.exe");
        c.arg("/C").arg(&bin);
        c
    } else {
        Command::new(&bin)
    };
    configure_command_no_window(&mut cmd);
    cmd.current_dir(p.cwd);
    cmd.stdout(Stdio::piped()).stderr(Stdio::piped());

    // Inject optional BYOK provider keys strictly into the spawned child process.
    for (k, v) in p.extra_env {
        cmd.env(k, v);
    }

    // Inject scoped workspace environment for karsabase-cli.
    cmd.env("KARSABASE_API_KEY", p.api_key);
    cmd.env("KARSABASE_SPACE", p.space_id);
    cmd.env("KARSABASE_DB_PATH", p.db_path);
    if let Some(cli_dir) = find_karsabase_cli_dir() {
        let mut paths = vec![cli_dir];
        if let Some(existing) = std::env::var_os("PATH") {
            paths.extend(std::env::split_paths(&existing));
        }
        if let Ok(joined) = std::env::join_paths(paths) {
            cmd.env("PATH", joined);
        }
    }

    let mut stdin_payload: Option<String> = None;
    let mut temp_prompt_file: Option<PathBuf> = None;

    match p.adapter {
        ADAPTER_AGY => {
            cmd.args([
                "--output-format",
                "stream-json",
                "--dangerously-skip-permissions",
            ]);
            if let Some(sid) = p.session_id.filter(|s| !s.trim().is_empty()) {
                cmd.args(["--conversation", sid]);
            }
            if let Some(model) = p.model.filter(|m| !m.trim().is_empty()) {
                cmd.args(["--model", model]);
            }
            if p.prompt.len() > 4000 || p.prompt.contains('\n') {
                cmd.stdin(Stdio::piped());
                stdin_payload = Some(p.prompt.to_string());
            } else {
                cmd.stdin(Stdio::null());
                cmd.args(["-p", p.prompt]);
            }
        }
        ADAPTER_OPENCODE => {
            cmd.args(["run", "--format", "json", "--auto", "--standalone"]);
            if let Some(sid) = p.session_id.filter(|s| !s.trim().is_empty()) {
                cmd.args(["--session", sid]);
            }
            if let Some(model) = p.model.filter(|m| !m.trim().is_empty()) {
                cmd.args(["--model", model]);
            }
            // Using `--file` avoids Windows cmd.exe 8KB / newline quoting issues on opencode.cmd.
            if is_windows_cmd_shim(&bin) || p.prompt.len() > 4000 || p.prompt.contains('\n') {
                let file = build_temp_prompt_file(p.prompt)?;
                cmd.arg("--file").arg(&file);
                cmd.arg("Follow the instructions in the attached prompt file.");
                cmd.stdin(Stdio::null());
                temp_prompt_file = Some(file);
            } else {
                cmd.arg(p.prompt);
                cmd.stdin(Stdio::null());
            }
        }
        ADAPTER_CLAUDE => {
            cmd.args([
                "--output-format",
                "stream-json",
                "--verbose",
                "--dangerously-skip-permissions",
            ]);
            if let Some(sid) = p.session_id.filter(|s| !s.trim().is_empty()) {
                cmd.args(["--resume", sid]);
            }
            if let Some(model) = p.model.filter(|m| !m.trim().is_empty()) {
                cmd.args(["--model", model]);
            }
            if p.prompt.len() > 4000 || p.prompt.contains('\n') || is_windows_cmd_shim(&bin) {
                cmd.stdin(Stdio::piped());
                stdin_payload = Some(p.prompt.to_string());
            } else {
                cmd.stdin(Stdio::null());
                cmd.args(["-p", p.prompt]);
            }
        }
        ADAPTER_CODEX => {
            cmd.arg("exec");
            if let Some(sid) = p.session_id.filter(|s| !s.trim().is_empty()) {
                cmd.args(["resume", sid]);
            }
            cmd.arg("--json");
            if let Some(model) = p.model.filter(|m| !m.trim().is_empty()) {
                cmd.args(["--model", model]);
            }
            if p.prompt.len() > 4000 || p.prompt.contains('\n') || is_windows_cmd_shim(&bin) {
                cmd.arg("-");
                cmd.stdin(Stdio::piped());
                stdin_payload = Some(p.prompt.to_string());
            } else {
                cmd.arg(p.prompt);
                cmd.stdin(Stdio::null());
            }
        }
        other => return Err(format!("unsupported adapter: {}", other)),
    }

    Ok(PreparedCommand {
        command: cmd,
        stdin_payload,
        temp_prompt_file,
    })
}
