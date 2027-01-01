use super::adapters::{ADAPTER_AGY, ADAPTER_CLAUDE, ADAPTER_CODEX, ADAPTER_OPENCODE};
use serde_json::{json, Value};

#[derive(Debug, Clone)]
pub(crate) struct NormalizedRunEvent {
    pub kind: &'static str,
    pub payload_json: String,
    pub external_session_id: Option<String>,
    pub touched_karsabase_cli: bool,
}

fn contains_karsabase_cli(s: &str) -> bool {
    s.to_ascii_lowercase().contains("karsabase-cli")
}

fn extract_session_id(val: &Value) -> Option<String> {
    for key in [
        "conversation_id",
        "session_id",
        "sessionID",
        "conversationId",
        "thread_id",
    ] {
        if let Some(s) = val.get(key).and_then(|v| v.as_str()).map(str::trim) {
            if !s.is_empty() {
                return Some(s.to_string());
            }
        }
    }
    if let Some(part) = val.get("part") {
        for key in ["sessionID", "session_id"] {
            if let Some(s) = part.get(key).and_then(|v| v.as_str()).map(str::trim) {
                if !s.is_empty() {
                    return Some(s.to_string());
                }
            }
        }
    }
    None
}

fn truncate_str(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_string()
    } else {
        let mut out: String = s.chars().take(max).collect();
        out.push('…');
        out
    }
}

/// Extracts a structured ```` ```karsabase-questions { "questions": [...] } ``` ````
/// fenced block from assistant output so the UI can render interactive choice cards.
pub(crate) fn extract_question_block(text: &str) -> Option<Value> {
    let fence = "```karsabase-questions";
    let start = text.find(fence)?;
    let after_fence = &text[start + fence.len()..];
    let body_start = after_fence.find('\n').map(|i| i + 1).unwrap_or(0);
    let rest = &after_fence[body_start..];
    let end = rest.find("```")?;
    let raw_json = rest[..end].trim();
    let parsed: Value = serde_json::from_str(raw_json).ok()?;
    let questions = parsed.get("questions")?.as_array()?;
    if questions.is_empty() {
        return None;
    }
    Some(json!({ "questions": questions }))
}

pub(crate) fn normalize_ndjson_line(adapter: &str, line: &str) -> Option<NormalizedRunEvent> {
    let trimmed = line.trim();
    if trimmed.is_empty() {
        return None;
    }

    let Ok(val) = serde_json::from_str::<Value>(trimmed) else {
        return Some(NormalizedRunEvent {
            kind: "stderr",
            payload_json: json!({ "text": trimmed }).to_string(),
            external_session_id: None,
            touched_karsabase_cli: contains_karsabase_cli(trimmed),
        });
    };

    let session_id = extract_session_id(&val);
    let touched = contains_karsabase_cli(trimmed);
    let ev_type = val.get("type").and_then(|v| v.as_str()).unwrap_or("");

    match adapter {
        ADAPTER_AGY => normalize_agy(&val, ev_type, session_id, touched),
        ADAPTER_OPENCODE => normalize_opencode(&val, ev_type, session_id, touched),
        ADAPTER_CLAUDE => normalize_claude(&val, ev_type, session_id, touched),
        ADAPTER_CODEX => normalize_codex(&val, ev_type, session_id, touched),
        _ => Some(NormalizedRunEvent {
            kind: "message",
            payload_json: val.to_string(),
            external_session_id: session_id,
            touched_karsabase_cli: touched,
        }),
    }
}

fn normalize_agy(
    val: &Value,
    ev_type: &str,
    session_id: Option<String>,
    touched: bool,
) -> Option<NormalizedRunEvent> {
    match ev_type {
        "init" => Some(NormalizedRunEvent {
            kind: "session",
            payload_json: json!({
                "session_id": session_id,
                "label": "Connected to Antigravity CLI"
            })
            .to_string(),
            external_session_id: session_id,
            touched_karsabase_cli: false,
        }),
        "tool_use" | "step_update" => {
            let name = val
                .get("tool_name")
                .or_else(|| val.get("name"))
                .or_else(|| val.get("step_type"))
                .and_then(|v| v.as_str())
                .unwrap_or("step");
            let summary = val
                .get("summary")
                .or_else(|| val.get("command"))
                .and_then(|v| v.as_str())
                .or_else(|| {
                    val.get("parameters")
                        .or_else(|| val.get("args"))
                        .and_then(|p| p.get("command").or_else(|| p.get("CommandLine")))
                        .and_then(|v| v.as_str())
                })
                .unwrap_or("");
            Some(NormalizedRunEvent {
                kind: "tool",
                payload_json: json!({
                    "name": name,
                    "summary": truncate_str(summary, 220),
                    "state": "running"
                })
                .to_string(),
                external_session_id: session_id,
                touched_karsabase_cli: touched,
            })
        }
        "tool_result" => {
            let name = val
                .get("tool_name")
                .or_else(|| val.get("name"))
                .and_then(|v| v.as_str())
                .unwrap_or("tool");
            let ok = val
                .get("status")
                .and_then(|v| v.as_str())
                .map(|s| s != "error")
                .unwrap_or(true);
            Some(NormalizedRunEvent {
                kind: "tool",
                payload_json: json!({
                    "name": name,
                    "state": if ok { "done" } else { "error" }
                })
                .to_string(),
                external_session_id: session_id,
                touched_karsabase_cli: touched,
            })
        }
        "message" | "assistant" | "text" => {
            let role = val
                .get("role")
                .and_then(|v| v.as_str())
                .unwrap_or("assistant");
            if role == "user" {
                return None;
            }
            let text = val
                .get("content")
                .or_else(|| val.get("text"))
                .or_else(|| val.get("delta"))
                .and_then(|v| v.as_str())
                .unwrap_or("");
            if text.trim().is_empty() {
                return None;
            }
            Some(NormalizedRunEvent {
                kind: "message",
                payload_json: json!({ "text": text }).to_string(),
                external_session_id: session_id,
                touched_karsabase_cli: touched,
            })
        }
        "error" => {
            let msg = val
                .get("error")
                .or_else(|| val.get("message"))
                .and_then(|v| v.as_str())
                .unwrap_or("Agent reported an error");
            Some(NormalizedRunEvent {
                kind: "stderr",
                payload_json: json!({ "text": msg }).to_string(),
                external_session_id: session_id,
                touched_karsabase_cli: false,
            })
        }
        "result" => {
            let text = val
                .get("result")
                .or_else(|| val.get("response"))
                .and_then(|v| v.as_str())
                .unwrap_or("");
            Some(NormalizedRunEvent {
                kind: "status",
                payload_json: json!({
                    "status": val.get("status").and_then(|v| v.as_str()).unwrap_or("completed"),
                    "text": truncate_str(text, 4000)
                })
                .to_string(),
                external_session_id: session_id,
                touched_karsabase_cli: touched,
            })
        }
        _ => Some(NormalizedRunEvent {
            kind: "step",
            payload_json: json!({ "type": ev_type, "raw": val }).to_string(),
            external_session_id: session_id,
            touched_karsabase_cli: touched,
        }),
    }
}

fn normalize_opencode(
    val: &Value,
    ev_type: &str,
    session_id: Option<String>,
    touched: bool,
) -> Option<NormalizedRunEvent> {
    match ev_type {
        "step_start" => Some(NormalizedRunEvent {
            kind: "step",
            payload_json: json!({ "label": "Thinking…" }).to_string(),
            external_session_id: session_id,
            touched_karsabase_cli: false,
        }),
        "step_finish" => {
            let reason = val
                .get("part")
                .and_then(|p| p.get("reason"))
                .and_then(|v| v.as_str())
                .unwrap_or("done");
            Some(NormalizedRunEvent {
                kind: "step",
                payload_json: json!({ "label": format!("Step finished ({})", reason) }).to_string(),
                external_session_id: session_id,
                touched_karsabase_cli: touched,
            })
        }
        "text" => {
            let text = val
                .get("part")
                .and_then(|p| p.get("text"))
                .or_else(|| val.get("text"))
                .and_then(|v| v.as_str())
                .unwrap_or("");
            if text.trim().is_empty() {
                return None;
            }
            Some(NormalizedRunEvent {
                kind: "message",
                payload_json: json!({ "text": text }).to_string(),
                external_session_id: session_id,
                touched_karsabase_cli: touched,
            })
        }
        "tool_use" => {
            let part = val.get("part").unwrap_or(val);
            let name = part
                .get("tool")
                .or_else(|| part.get("name"))
                .and_then(|v| v.as_str())
                .unwrap_or("tool");
            let state = part
                .get("state")
                .and_then(|s| s.get("status").or_else(|| s.as_str().map(|_| s)))
                .and_then(|v| v.as_str())
                .unwrap_or("running");
            let summary = part
                .get("state")
                .and_then(|s| s.get("input"))
                .and_then(|i| {
                    i.get("command")
                        .or_else(|| i.get("filePath"))
                        .or_else(|| i.get("pattern"))
                })
                .and_then(|v| v.as_str())
                .unwrap_or("");
            Some(NormalizedRunEvent {
                kind: "tool",
                payload_json: json!({
                    "name": name,
                    "summary": truncate_str(summary, 220),
                    "state": state
                })
                .to_string(),
                external_session_id: session_id,
                touched_karsabase_cli: touched,
            })
        }
        "error" => {
            let msg = val
                .get("error")
                .and_then(|e| {
                    e.as_str()
                        .or_else(|| {
                            e.get("data")
                                .and_then(|d| d.get("message"))
                                .and_then(|v| v.as_str())
                        })
                        .or_else(|| e.get("message").and_then(|v| v.as_str()))
                })
                .unwrap_or("OpenCode reported an error");
            Some(NormalizedRunEvent {
                kind: "stderr",
                payload_json: json!({ "text": msg }).to_string(),
                external_session_id: session_id,
                touched_karsabase_cli: false,
            })
        }
        _ => {
            if session_id.is_some() {
                Some(NormalizedRunEvent {
                    kind: "session",
                    payload_json: json!({ "session_id": session_id }).to_string(),
                    external_session_id: session_id,
                    touched_karsabase_cli: touched,
                })
            } else {
                Some(NormalizedRunEvent {
                    kind: "step",
                    payload_json: json!({ "type": ev_type, "raw": val }).to_string(),
                    external_session_id: None,
                    touched_karsabase_cli: touched,
                })
            }
        }
    }
}

fn normalize_claude(
    val: &Value,
    ev_type: &str,
    session_id: Option<String>,
    touched: bool,
) -> Option<NormalizedRunEvent> {
    match ev_type {
        "system" => Some(NormalizedRunEvent {
            kind: "session",
            payload_json: json!({
                "session_id": session_id,
                "label": "Connected to Claude Code"
            })
            .to_string(),
            external_session_id: session_id,
            touched_karsabase_cli: false,
        }),
        "assistant" => {
            let content = val
                .get("message")
                .and_then(|m| m.get("content"))
                .and_then(|c| c.as_array());
            if let Some(items) = content {
                let mut texts = Vec::new();
                for item in items {
                    let kind = item.get("type").and_then(|v| v.as_str()).unwrap_or("");
                    if kind == "text" {
                        if let Some(t) = item.get("text").and_then(|v| v.as_str()) {
                            if !t.trim().is_empty() {
                                texts.push(t);
                            }
                        }
                    } else if kind == "tool_use" {
                        let name = item.get("name").and_then(|v| v.as_str()).unwrap_or("tool");
                        let summary = item
                            .get("input")
                            .and_then(|i| i.get("command").or_else(|| i.get("file_path")))
                            .and_then(|v| v.as_str())
                            .unwrap_or("");
                        return Some(NormalizedRunEvent {
                            kind: "tool",
                            payload_json: json!({
                                "name": name,
                                "summary": truncate_str(summary, 220),
                                "state": "running"
                            })
                            .to_string(),
                            external_session_id: session_id,
                            touched_karsabase_cli: touched,
                        });
                    }
                }
                if !texts.is_empty() {
                    return Some(NormalizedRunEvent {
                        kind: "message",
                        payload_json: json!({ "text": texts.join("\n") }).to_string(),
                        external_session_id: session_id,
                        touched_karsabase_cli: touched,
                    });
                }
            }
            None
        }
        "result" => Some(NormalizedRunEvent {
            kind: "status",
            payload_json: json!({
                "status": if val.get("is_error").and_then(|v| v.as_bool()).unwrap_or(false) { "error" } else { "completed" },
                "text": truncate_str(val.get("result").and_then(|v| v.as_str()).unwrap_or(""), 4000)
            })
            .to_string(),
            external_session_id: session_id,
            touched_karsabase_cli: touched,
        }),
        "error" => Some(NormalizedRunEvent {
            kind: "stderr",
            payload_json: json!({
                "text": val.get("error").or_else(|| val.get("message")).and_then(|v| v.as_str()).unwrap_or("Claude Code error")
            })
            .to_string(),
            external_session_id: session_id,
            touched_karsabase_cli: false,
        }),
        _ => None,
    }
}

fn normalize_codex(
    val: &Value,
    ev_type: &str,
    session_id: Option<String>,
    touched: bool,
) -> Option<NormalizedRunEvent> {
    match ev_type {
        "thread.started" => Some(NormalizedRunEvent {
            kind: "session",
            payload_json: json!({
                "session_id": session_id,
                "label": "Connected to Codex CLI"
            })
            .to_string(),
            external_session_id: session_id,
            touched_karsabase_cli: false,
        }),
        "item.completed" | "item.started" => {
            let item = val.get("item")?;
            let item_type = item.get("type").and_then(|v| v.as_str()).unwrap_or("");
            match item_type {
                "agent_message" => {
                    let text = item.get("text").and_then(|v| v.as_str())?;
                    if text.trim().is_empty() {
                        return None;
                    }
                    Some(NormalizedRunEvent {
                        kind: "message",
                        payload_json: json!({ "text": text }).to_string(),
                        external_session_id: session_id,
                        touched_karsabase_cli: touched,
                    })
                }
                "command_execution" => {
                    let cmd = item.get("command").and_then(|v| v.as_str()).unwrap_or("");
                    let state = if ev_type == "item.started" {
                        "running"
                    } else if item.get("exit_code").and_then(|v| v.as_i64()).unwrap_or(0) == 0 {
                        "done"
                    } else {
                        "error"
                    };
                    Some(NormalizedRunEvent {
                        kind: "tool",
                        payload_json: json!({
                            "name": "shell",
                            "summary": truncate_str(cmd, 220),
                            "state": state
                        })
                        .to_string(),
                        external_session_id: session_id,
                        touched_karsabase_cli: touched,
                    })
                }
                _ => None,
            }
        }
        "error" => Some(NormalizedRunEvent {
            kind: "stderr",
            payload_json: json!({
                "text": val.get("message").or_else(|| val.get("error")).and_then(|v| v.as_str()).unwrap_or("Codex error")
            })
            .to_string(),
            external_session_id: session_id,
            touched_karsabase_cli: false,
        }),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_agy_stream_json_events() {
        let init = normalize_ndjson_line(
            ADAPTER_AGY,
            r#"{"type":"init","conversation_id":"conv-123"}"#,
        )
        .expect("init");
        assert_eq!(init.kind, "session");
        assert_eq!(init.external_session_id.as_deref(), Some("conv-123"));

        let tool = normalize_ndjson_line(
            ADAPTER_AGY,
            r#"{"type":"tool_use","tool_name":"run_command","parameters":{"command":"karsabase-cli board add-card"}}"#,
        )
        .expect("tool");
        assert_eq!(tool.kind, "tool");
        assert!(tool.touched_karsabase_cli);

        let msg = normalize_ndjson_line(
            ADAPTER_AGY,
            r#"{"type":"message","role":"assistant","content":"Done planning."}"#,
        )
        .expect("msg");
        assert_eq!(msg.kind, "message");
        assert!(msg.payload_json.contains("Done planning."));
    }

    #[test]
    fn normalizes_opencode_json_events_and_non_json() {
        let text = normalize_ndjson_line(
            ADAPTER_OPENCODE,
            r#"{"type":"text","sessionID":"ses_999","part":{"text":"Hello from OpenCode"}}"#,
        )
        .expect("text");
        assert_eq!(text.kind, "message");
        assert_eq!(text.external_session_id.as_deref(), Some("ses_999"));

        let tool = normalize_ndjson_line(
            ADAPTER_OPENCODE,
            r#"{"type":"tool_use","sessionID":"ses_999","part":{"tool":"bash","state":{"status":"completed","input":{"command":"karsabase-cli doc list"}}}}"#,
        )
        .expect("tool");
        assert_eq!(tool.kind, "tool");
        assert!(tool.touched_karsabase_cli);

        let raw = normalize_ndjson_line(ADAPTER_OPENCODE, "plain warning line").expect("raw");
        assert_eq!(raw.kind, "stderr");
        assert!(raw.payload_json.contains("plain warning line"));
    }

    #[test]
    fn extracts_karsabase_questions_fenced_block() {
        let sample = "Let me clarify first:\n\n```karsabase-questions\n{\n  \"questions\": [\n    {\"id\":\"q1\",\"question\":\"Platform?\",\"options\":[\"Web\",\"Desktop\"]}\n  ]\n}\n```\n";
        let q = extract_question_block(sample).expect("questions");
        assert_eq!(q["questions"].as_array().unwrap().len(), 1);
        assert_eq!(q["questions"][0]["id"], "q1");
        assert!(extract_question_block("No question block here.").is_none());
    }

    #[test]
    fn normalizes_claude_and_codex_events() {
        let claude_sys = normalize_ndjson_line(
            ADAPTER_CLAUDE,
            r#"{"type":"system","subtype":"init","session_id":"cl-42"}"#,
        )
        .expect("claude init");
        assert_eq!(claude_sys.kind, "session");
        assert_eq!(claude_sys.external_session_id.as_deref(), Some("cl-42"));

        let claude_msg = normalize_ndjson_line(
            ADAPTER_CLAUDE,
            r#"{"type":"assistant","session_id":"cl-42","message":{"content":[{"type":"text","text":"Blueprint ready."}]}}"#,
        )
        .expect("claude msg");
        assert_eq!(claude_msg.kind, "message");
        assert!(claude_msg.payload_json.contains("Blueprint ready."));

        let codex_init = normalize_ndjson_line(
            ADAPTER_CODEX,
            r#"{"type":"thread.started","thread_id":"th-99"}"#,
        )
        .expect("codex init");
        assert_eq!(codex_init.kind, "session");
        assert_eq!(codex_init.external_session_id.as_deref(), Some("th-99"));

        let codex_cmd = normalize_ndjson_line(
            ADAPTER_CODEX,
            r#"{"type":"item.completed","item":{"type":"command_execution","command":"karsabase-cli doc list","exit_code":0}}"#,
        )
        .expect("codex cmd");
        assert_eq!(codex_cmd.kind, "tool");
        assert!(codex_cmd.touched_karsabase_cli);
    }
}
