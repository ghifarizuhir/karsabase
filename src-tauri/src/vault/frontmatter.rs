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
