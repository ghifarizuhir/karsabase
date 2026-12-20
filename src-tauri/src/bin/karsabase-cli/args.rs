use crate::APP_IDENTIFIER;
use serde_json::Value;
use std::io::Read;
use std::path::PathBuf;

pub(crate) struct GlobalOpts {
    pub(crate) json: bool,
    pub(crate) db_path: Option<PathBuf>,
    pub(crate) api_key: Option<String>,
    pub(crate) space: Option<String>,
    pub(crate) args: Vec<String>,
}

pub(crate) fn default_app_data_dir() -> Option<PathBuf> {
    if cfg!(windows) {
        std::env::var_os("APPDATA").map(|p| PathBuf::from(p).join(APP_IDENTIFIER))
    } else if cfg!(target_os = "macos") {
        std::env::var_os("HOME").map(|p| {
            PathBuf::from(p)
                .join("Library")
                .join("Application Support")
                .join(APP_IDENTIFIER)
        })
    } else {
        std::env::var_os("XDG_DATA_HOME")
            .map(|p| PathBuf::from(p).join(APP_IDENTIFIER))
            .or_else(|| {
                std::env::var_os("HOME").map(|p| {
                    PathBuf::from(p)
                        .join(".local")
                        .join("share")
                        .join(APP_IDENTIFIER)
                })
            })
    }
}

pub(crate) fn parse_global_opts(raw: Vec<String>) -> Result<GlobalOpts, String> {
    let mut json = false;
    let mut db_path: Option<PathBuf> = std::env::var("KARSABASE_DB_PATH")
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .map(PathBuf::from);
    let mut api_key: Option<String> = std::env::var("KARSABASE_API_KEY")
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());
    let mut space: Option<String> = None;
    let mut args = Vec::new();

    let mut i = 0;
    while i < raw.len() {
        match raw[i].as_str() {
            "--json" => {
                json = true;
                i += 1;
            }
            "--db" => {
                let v = raw
                    .get(i + 1)
                    .ok_or_else(|| "missing value for --db".to_string())?;
                db_path = Some(PathBuf::from(v));
                i += 2;
            }
            "--api-key" => {
                let v = raw
                    .get(i + 1)
                    .ok_or_else(|| "missing value for --api-key".to_string())?;
                api_key = Some(v.clone());
                i += 2;
            }
            "--space" => {
                let v = raw
                    .get(i + 1)
                    .ok_or_else(|| "missing value for --space".to_string())?;
                space = Some(v.clone());
                i += 2;
            }
            other => {
                args.push(other.to_string());
                i += 1;
            }
        }
    }

    Ok(GlobalOpts {
        json,
        db_path,
        api_key,
        space,
        args,
    })
}

pub(crate) fn flag_value(args: &[String], name: &str) -> Result<Option<String>, String> {
    let mut i = 0;
    while i < args.len() {
        if args[i] == name {
            let v = args
                .get(i + 1)
                .ok_or_else(|| format!("missing value for {}", name))?;
            return Ok(Some(v.clone()));
        }
        i += 1;
    }
    Ok(None)
}

pub(crate) fn flag_values(args: &[String], name: &str) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < args.len() {
        if args[i] == name {
            let v = args
                .get(i + 1)
                .ok_or_else(|| format!("missing value for {}", name))?;
            out.push(v.clone());
            i += 2;
        } else {
            i += 1;
        }
    }
    Ok(out)
}

pub(crate) fn has_flag(args: &[String], name: &str) -> bool {
    args.iter().any(|a| a == name)
}

pub(crate) fn flag_f64(args: &[String], name: &str) -> Result<Option<f64>, String> {
    match flag_value(args, name)? {
        Some(s) => s
            .parse::<f64>()
            .map(Some)
            .map_err(|_| format!("invalid number for {}: {}", name, s)),
        None => Ok(None),
    }
}

pub(crate) fn flag_i64(args: &[String], name: &str) -> Result<Option<i64>, String> {
    match flag_value(args, name)? {
        Some(s) => s
            .parse::<i64>()
            .map(Some)
            .map_err(|_| format!("invalid integer for {}: {}", name, s)),
        None => Ok(None),
    }
}

pub(crate) fn read_body_arg(args: &[String]) -> Result<Option<String>, String> {
    if let Some(inline) = flag_value(args, "--body")? {
        return Ok(Some(inline));
    }
    if let Some(path) = flag_value(args, "--body-file")? {
        if path == "-" {
            let mut buf = String::new();
            std::io::stdin()
                .read_to_string(&mut buf)
                .map_err(|e| format!("failed to read stdin: {}", e))?;
            return Ok(Some(buf));
        }
        let text = std::fs::read_to_string(&path)
            .map_err(|e| format!("failed to read body file '{}': {}", path, e))?;
        return Ok(Some(text));
    }
    Ok(None)
}

pub(crate) fn print_output(json_mode: bool, value: Value, human: impl FnOnce(&Value) -> String) {
    if json_mode {
        println!(
            "{}",
            serde_json::to_string_pretty(&value).unwrap_or_else(|_| "{}".to_string())
        );
    } else {
        println!("{}", human(&value));
    }
}

pub(crate) fn print_usage() {
    println!(
        "\
karsabase-cli - Local-first CLI for karsabase (Markdown & Boards)

GLOBAL OPTIONS:
  --json                 Emit machine-readable JSON
  --db <path>            Override SQLite DB path (or KARSABASE_DB_PATH)
  --api-key <krt_...>    Scoped API key (or KARSABASE_API_KEY)
  --space <id|name>      Target space

COMMANDS:
  status
  space list
  space schema

  doc list [--folder <p>] [--type <key>]
  doc search <query>
  doc get <id|path|title>
  doc create --title <t> [--folder <p>] [--type <key>] [--props-json <json>] [--body <s> | --body-file <f|->]
  doc update <id|path|title> [--title <t>] [--folder <p>] [--type <key>] [--props-json <json>] [--expected-hash <h>] [--body <s> | --body-file <f|->]
  doc delete <id|path|title>

  board list
  board create --title <t> [--folder <p>]
  board inspect <id|path|title>
  board add-card <id|path|title> --text <s> [--x N --y N --w N --h N --variant V --color C --label L]
  board add-group <id|path|title> --label <s> --x N --y N --w N --h N [--color C]
  board add-ref <id|path|title> --object-id <oid> [--x N --y N --w N --h N --color C]
  board connect <id|path|title> --from <el_id> --to <el_id> [--from-side S --to-side S --label L --color C]
  board update-el <id|path|title> <el_id> [--text S --label L --x N --y N --w N --h N --color C --variant V]
  board remove-el <id|path|title> <el_id>

  key list
  key create --name <n> [--space-id <id>]... [--all-spaces] [--access read|read_write] [--expires-days N]
  key revoke <id>
  key delete <id>

  mcp                    Start stdio MCP server (requires --api-key or KARSABASE_API_KEY)"
    );
}
