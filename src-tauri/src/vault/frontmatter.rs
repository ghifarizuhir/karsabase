/// Splits leading YAML frontmatter (`---\n...\n---\n`) verbatim so roundtrips stay lossless.
pub fn split_frontmatter_verbatim(raw: &str) -> (String, String) {
    let starts_lf = raw.starts_with("---\n");
    let starts_crlf = raw.starts_with("---\r\n");
    if !starts_lf && !starts_crlf {
        return (String::new(), raw.to_string());
    }

    let first_line_end = if starts_crlf { 5 } else { 4 };
    let rest = &raw[first_line_end..];
    let mut offset = 0;

    for chunk in rest.split_inclusive('\n') {
        let line_no_nl = chunk.trim_end_matches(['\r', '\n']);
        offset += chunk.len();
        if line_no_nl == "---" {
            let split_at = first_line_end + offset;
            return (raw[..split_at].to_string(), raw[split_at..].to_string());
        }
    }

    // No closing `---` fence found; treat entire file as body.
    (String::new(), raw.to_string())
}

pub fn join_frontmatter_and_body(frontmatter_raw: &str, body: &str) -> String {
    if frontmatter_raw.is_empty() {
        return body.to_string();
    }
    if frontmatter_raw.ends_with('\n') {
        format!("{}{}", frontmatter_raw, body)
    } else {
        format!("{}\n{}", frontmatter_raw, body)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum FrontmatterValue {
    String(String),
    Number(f64),
    Bool(bool),
    Array(Vec<String>),
}

impl FrontmatterValue {
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Self::String(s) => Some(s.as_str()),
            _ => None,
        }
    }

    pub fn to_json_value(&self) -> serde_json::Value {
        match self {
            Self::String(s) => serde_json::Value::String(s.clone()),
            Self::Number(n) => serde_json::Number::from_f64(*n)
                .map(serde_json::Value::Number)
                .unwrap_or_else(|| serde_json::Value::String(n.to_string())),
            Self::Bool(b) => serde_json::Value::Bool(*b),
            Self::Array(items) => serde_json::Value::Array(
                items
                    .iter()
                    .map(|s| serde_json::Value::String(s.clone()))
                    .collect(),
            ),
        }
    }

    pub fn from_json_value(val: &serde_json::Value) -> Option<Self> {
        match val {
            serde_json::Value::Null => None,
            serde_json::Value::Bool(b) => Some(Self::Bool(*b)),
            serde_json::Value::Number(n) => n.as_f64().map(Self::Number),
            serde_json::Value::String(s) => {
                if s.trim().is_empty() {
                    None
                } else {
                    Some(Self::String(s.clone()))
                }
            }
            serde_json::Value::Array(items) => {
                let strs: Vec<String> = items
                    .iter()
                    .filter_map(|v| v.as_str().map(str::trim).filter(|s| !s.is_empty()))
                    .map(String::from)
                    .collect();
                if strs.is_empty() {
                    None
                } else {
                    Some(Self::Array(strs))
                }
            }
            serde_json::Value::Object(_) => None,
        }
    }
}

fn unquote_yaml_scalar(raw: &str) -> String {
    let s = raw.trim();
    if s.len() >= 2 && s.starts_with('"') && s.ends_with('"') {
        let inner = &s[1..s.len() - 1];
        let mut out = String::with_capacity(inner.len());
        let mut chars = inner.chars();
        while let Some(c) = chars.next() {
            if c == '\\' {
                match chars.next() {
                    Some('"') => out.push('"'),
                    Some('\\') => out.push('\\'),
                    Some('n') => out.push('\n'),
                    Some('t') => out.push('\t'),
                    Some('r') => out.push('\r'),
                    Some(other) => {
                        out.push('\\');
                        out.push(other);
                    }
                    None => out.push('\\'),
                }
            } else {
                out.push(c);
            }
        }
        return out;
    }
    if s.len() >= 2 && s.starts_with('\'') && s.ends_with('\'') {
        return s[1..s.len() - 1].replace("''", "'");
    }
    s.to_string()
}

fn format_yaml_string(raw: &str) -> String {
    let escaped = raw.replace('\\', "\\\\").replace('"', "\\\"");
    format!("\"{}\"", escaped)
}

fn format_yaml_line(key: &str, value: &FrontmatterValue) -> String {
    match value {
        FrontmatterValue::String(s) => format!("{}: {}", key, format_yaml_string(s)),
        FrontmatterValue::Number(n) => {
            if n.fract() == 0.0 && n.abs() < 1e15 {
                format!("{}: {}", key, *n as i64)
            } else {
                format!("{}: {}", key, n)
            }
        }
        FrontmatterValue::Bool(b) => format!("{}: {}", key, b),
        FrontmatterValue::Array(items) => {
            let rendered: Vec<String> = items.iter().map(|s| format_yaml_string(s)).collect();
            format!("{}: [{}]", key, rendered.join(", "))
        }
    }
}

fn parse_inline_array(raw: &str) -> Option<Vec<String>> {
    let s = raw.trim();
    if !s.starts_with('[') || !s.ends_with(']') {
        return None;
    }
    let inner = s[1..s.len() - 1].trim();
    if inner.is_empty() {
        return Some(Vec::new());
    }
    let mut items = Vec::new();
    let mut cur = String::new();
    let mut in_double = false;
    let mut in_single = false;
    let mut escaped = false;
    for ch in inner.chars() {
        if escaped {
            cur.push(ch);
            escaped = false;
            continue;
        }
        if in_double && ch == '\\' {
            cur.push(ch);
            escaped = true;
            continue;
        }
        if ch == '"' && !in_single {
            in_double = !in_double;
            cur.push(ch);
            continue;
        }
        if ch == '\'' && !in_double {
            in_single = !in_single;
            cur.push(ch);
            continue;
        }
        if ch == ',' && !in_double && !in_single {
            let val = unquote_yaml_scalar(&cur);
            if !val.trim().is_empty() {
                items.push(val);
            }
            cur.clear();
            continue;
        }
        cur.push(ch);
    }
    let tail = unquote_yaml_scalar(&cur);
    if !tail.trim().is_empty() {
        items.push(tail);
    }
    Some(items)
}

fn parse_yaml_scalar_value(raw: &str) -> FrontmatterValue {
    let s = raw.trim();
    if s.eq_ignore_ascii_case("true") {
        return FrontmatterValue::Bool(true);
    }
    if s.eq_ignore_ascii_case("false") {
        return FrontmatterValue::Bool(false);
    }
    if let Some(arr) = parse_inline_array(s) {
        return FrontmatterValue::Array(arr);
    }
    let is_quoted = (s.starts_with('"') && s.ends_with('"') && s.len() >= 2)
        || (s.starts_with('\'') && s.ends_with('\'') && s.len() >= 2);
    if !is_quoted {
        if let Ok(n) = s.parse::<f64>() {
            if n.is_finite() {
                return FrontmatterValue::Number(n);
            }
        }
    }
    FrontmatterValue::String(unquote_yaml_scalar(s))
}

fn split_yaml_key_line(line: &str) -> Option<(&str, &str)> {
    // Only top-level keys (no leading whitespace, not a comment or list item).
    if line.starts_with(char::is_whitespace) || line.starts_with('#') || line.starts_with('-') {
        return None;
    }
    let colon = line.find(':')?;
    let key = line[..colon].trim();
    if key.is_empty() {
        return None;
    }
    let rest = line[colon + 1..].trim();
    Some((key, rest))
}

fn extract_frontmatter_body_lines(frontmatter_raw: &str) -> (&str, Vec<&str>) {
    let eol = if frontmatter_raw.contains("\r\n") {
        "\r\n"
    } else {
        "\n"
    };
    let lines: Vec<&str> = frontmatter_raw.lines().collect();
    if lines.len() >= 2 && lines.first() == Some(&"---") && lines.last() == Some(&"---") {
        (eol, lines[1..lines.len() - 1].to_vec())
    } else {
        (eol, Vec::new())
    }
}

/// Parses top-level YAML frontmatter entries into `(key, FrontmatterValue)` pairs.
/// Supports strings (quoted/unquoted), numbers, booleans, inline arrays, and block lists.
pub fn parse_frontmatter_entries(frontmatter_raw: &str) -> Vec<(String, FrontmatterValue)> {
    let (_, lines) = extract_frontmatter_body_lines(frontmatter_raw);
    let mut entries = Vec::new();
    let mut i = 0;

    while i < lines.len() {
        let line = lines[i];
        let Some((key, rest)) = split_yaml_key_line(line) else {
            i += 1;
            continue;
        };

        if rest.is_empty() {
            // Check for indented or unindented YAML block list items (`- value`).
            let mut items = Vec::new();
            let mut j = i + 1;
            while j < lines.len() {
                let next = lines[j];
                let trimmed = next.trim_start();
                if let Some(after_dash) = trimmed.strip_prefix("- ") {
                    let val = unquote_yaml_scalar(after_dash);
                    if !val.trim().is_empty() {
                        items.push(val);
                    }
                    j += 1;
                } else if next.trim().is_empty() || next.starts_with(char::is_whitespace) {
                    j += 1;
                } else {
                    break;
                }
            }
            if !items.is_empty() {
                entries.push((key.to_string(), FrontmatterValue::Array(items)));
                i = j;
                continue;
            }
            i += 1;
            continue;
        }

        entries.push((key.to_string(), parse_yaml_scalar_value(rest)));
        i += 1;
    }

    entries
}

/// Updates, deletes, or inserts managed top-level YAML frontmatter keys while preserving
/// unknown keys, comments, ordering, and line endings verbatim.
pub fn upsert_frontmatter_fields(
    frontmatter_raw: &str,
    updates: &[(String, Option<FrontmatterValue>)],
) -> String {
    let has_any_some = updates.iter().any(|(_, v)| v.is_some());
    if frontmatter_raw.is_empty() && !has_any_some {
        return String::new();
    }

    let (eol, lines) = extract_frontmatter_body_lines(frontmatter_raw);
    let mut update_map: std::collections::HashMap<String, Option<FrontmatterValue>> =
        std::collections::HashMap::new();
    for (k, v) in updates {
        update_map.insert(k.trim().to_ascii_lowercase(), v.clone());
    }

    let mut out_lines: Vec<String> = Vec::with_capacity(lines.len() + updates.len());
    let mut seen_keys: std::collections::HashSet<String> = std::collections::HashSet::new();

    let mut i = 0;
    while i < lines.len() {
        let line = lines[i];
        if let Some((key, rest)) = split_yaml_key_line(line) {
            let key_lower = key.to_ascii_lowercase();
            if let Some(new_val_opt) = update_map.get(&key_lower) {
                seen_keys.insert(key_lower);
                // Consume any continuation/block-list lines belonging to this key.
                let mut j = i + 1;
                if rest.is_empty() {
                    while j < lines.len() {
                        let next = lines[j];
                        let trimmed = next.trim_start();
                        if trimmed.starts_with("- ") || next.starts_with(char::is_whitespace) {
                            j += 1;
                        } else {
                            break;
                        }
                    }
                }
                if let Some(new_val) = new_val_opt {
                    out_lines.push(format_yaml_line(key, new_val));
                }
                i = j;
                continue;
            }
        }
        out_lines.push(line.to_string());
        i += 1;
    }

    // Append new keys in deterministic caller order.
    for (key, val_opt) in updates {
        let key_lower = key.trim().to_ascii_lowercase();
        if !seen_keys.contains(&key_lower) {
            if let Some(val) = val_opt {
                out_lines.push(format_yaml_line(key, val));
                seen_keys.insert(key_lower);
            }
        }
    }

    if out_lines.is_empty() {
        return String::new();
    }

    let mut out = String::new();
    out.push_str("---");
    out.push_str(eol);
    for l in out_lines {
        out.push_str(&l);
        out.push_str(eol);
    }
    out.push_str("---");
    out.push_str(eol);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_and_upsert_preserves_unknown_keys_and_comments() {
        let raw = "---\n# header comment\ntitle: \"Old Title\"\ntype: task\nstatus: Backlog\ncustom_note: keep me\ntags:\n  - alpha\n  - beta\n---\n";
        let entries = parse_frontmatter_entries(raw);
        assert_eq!(entries.len(), 5);
        assert_eq!(
            entries[4],
            (
                "tags".to_string(),
                FrontmatterValue::Array(vec!["alpha".to_string(), "beta".to_string()])
            )
        );

        let updated = upsert_frontmatter_fields(
            raw,
            &[
                (
                    "status".to_string(),
                    Some(FrontmatterValue::String("Ready".to_string())),
                ),
                (
                    "phase".to_string(),
                    Some(FrontmatterValue::String("Phase 1 · Foundation".to_string())),
                ),
                ("tags".to_string(), None),
            ],
        );

        assert!(updated.contains("# header comment\n"));
        assert!(updated.contains("custom_note: keep me\n"));
        assert!(updated.contains("status: \"Ready\"\n"));
        assert!(updated.contains("phase: \"Phase 1 · Foundation\"\n"));
        assert!(!updated.contains("tags:"));
        assert!(!updated.contains("- alpha"));
    }

    #[test]
    fn upsert_empty_frontmatter_returns_empty_when_no_values() {
        assert_eq!(
            upsert_frontmatter_fields("", &[("status".to_string(), None)]),
            ""
        );
    }

    #[test]
    fn upsert_empty_frontmatter_creates_block_when_needed() {
        let out = upsert_frontmatter_fields(
            "",
            &[(
                "type".to_string(),
                Some(FrontmatterValue::String("spec".to_string())),
            )],
        );
        assert_eq!(out, "---\ntype: \"spec\"\n---\n");
    }
}
