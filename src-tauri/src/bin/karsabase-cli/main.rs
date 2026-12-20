mod args;
mod commands;
mod context;

use args::{default_app_data_dir, parse_global_opts, print_usage};
use commands::{cmd_board, cmd_doc, cmd_key, cmd_mcp, cmd_space, cmd_status};
use context::resolve_access;
use karsabase_lib::db::{open_and_init, resolve_db_path};

pub(crate) const APP_IDENTIFIER: &str = "com.kurobar.karsabase";

fn run() -> Result<(), String> {
    let raw: Vec<String> = std::env::args().skip(1).collect();
    let opts = parse_global_opts(raw)?;
    if opts.args.is_empty() || matches!(opts.args[0].as_str(), "help" | "--help" | "-h") {
        print_usage();
        return Ok(());
    }

    let db_path = match opts.db_path {
        Some(p) => p,
        None => {
            let dir = default_app_data_dir();
            resolve_db_path(dir.as_deref())
        }
    };
    let mut conn = open_and_init(&db_path).map_err(|e| format!("failed to open DB: {}", e))?;
    let access = resolve_access(&conn, opts.api_key.as_deref())?;

    let cmd = opts.args[0].as_str();
    let sub = opts.args.get(1).map(String::as_str).unwrap_or("");
    let rest = if opts.args.len() > 2 {
        &opts.args[2..]
    } else {
        &[]
    };

    match cmd {
        "status" => cmd_status(&conn, &db_path, &access, opts.json),
        "space" => cmd_space(&conn, sub, &access, opts.space.as_deref(), opts.json),
        "doc" => cmd_doc(
            &mut conn,
            sub,
            rest,
            &access,
            opts.space.as_deref(),
            opts.json,
        ),
        "board" => cmd_board(
            &mut conn,
            sub,
            rest,
            &access,
            opts.space.as_deref(),
            opts.json,
        ),
        "key" => cmd_key(&conn, sub, rest, &access, opts.space.as_deref(), opts.json),
        "mcp" => cmd_mcp(&mut conn, &access),
        _ => Err(format!("unknown command: {} {}", cmd, sub)),
    }
}

fn main() {
    if let Err(err) = run() {
        eprintln!("error: {}", err);
        std::process::exit(1);
    }
}
