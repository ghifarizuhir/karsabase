use super::{MAX_BODY_BYTES, MAX_HEADER_BYTES, MAX_HEADER_COUNT, MAX_REQUEST_LINE_BYTES};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;

pub(super) struct HttpRequest {
    pub(super) method: String,
    pub(super) path: String,
    pub(super) query: HashMap<String, String>,
    pub(super) headers: HashMap<String, String>,
    pub(super) body: String,
}

pub(super) enum ReadRequestError {
    Empty,
    BadRequest(&'static str),
    HeadersTooLarge,
    PayloadTooLarge,
    NotImplemented(&'static str),
}

pub(super) fn percent_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'+' {
            out.push(b' ');
            i += 1;
        } else if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(hex) = std::str::from_utf8(&bytes[i + 1..i + 3]) {
                if let Ok(val) = u8::from_str_radix(hex, 16) {
                    out.push(val);
                    i += 3;
                    continue;
                }
            }
            out.push(bytes[i]);
            i += 1;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8_lossy(&out).to_string()
}

fn parse_query_string(qs: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();
    for pair in qs.split('&') {
        if pair.is_empty() {
            continue;
        }
        let mut parts = pair.splitn(2, '=');
        let k = percent_decode(parts.next().unwrap_or(""));
        let v = percent_decode(parts.next().unwrap_or(""));
        map.insert(k, v);
    }
    map
}

pub(super) fn is_allowed_host(host: &str, expected_port: u16) -> bool {
    let lower = host.trim().to_ascii_lowercase();
    lower == format!("127.0.0.1:{}", expected_port)
        || lower == format!("localhost:{}", expected_port)
        || lower == "127.0.0.1"
        || lower == "localhost"
        || lower == format!("[::1]:{}", expected_port)
}

pub(super) fn read_http_request(stream: &mut TcpStream) -> Result<HttpRequest, ReadRequestError> {
    let mut reader = BufReader::new(stream.try_clone().map_err(|_| ReadRequestError::Empty)?);
    let mut request_line = String::new();
    let req_line_len = reader
        .read_line(&mut request_line)
        .map_err(|_| ReadRequestError::Empty)?;
    if req_line_len == 0 {
        return Err(ReadRequestError::Empty);
    }
    if req_line_len > MAX_REQUEST_LINE_BYTES {
        return Err(ReadRequestError::HeadersTooLarge);
    }
    let mut parts = request_line.split_whitespace();
    let method = parts.next().ok_or(ReadRequestError::Empty)?.to_string();
    let target = parts.next().ok_or(ReadRequestError::Empty)?.to_string();

    let mut headers = HashMap::new();
    let mut content_length: Option<usize> = None;
    let mut header_count: usize = 0;
    let mut header_bytes: usize = 0;
    loop {
        let mut line = String::new();
        let line_len = reader
            .read_line(&mut line)
            .map_err(|_| ReadRequestError::Empty)?;
        if line_len == 0 {
            break;
        }
        let trimmed = line.trim_end_matches(['\r', '\n']);
        if trimmed.is_empty() {
            break;
        }
        header_count += 1;
        header_bytes += line_len;
        if header_count > MAX_HEADER_COUNT || header_bytes > MAX_HEADER_BYTES {
            return Err(ReadRequestError::HeadersTooLarge);
        }
        if let Some((name, val)) = trimmed.split_once(':') {
            let lower = name.trim().to_ascii_lowercase();
            let v = val.trim().to_string();
            if lower == "transfer-encoding" {
                return Err(ReadRequestError::NotImplemented(
                    "Transfer-Encoding is not supported",
                ));
            }
            if lower == "content-length" {
                if content_length.is_some() {
                    return Err(ReadRequestError::BadRequest(
                        "duplicate Content-Length header",
                    ));
                }
                let parsed = v
                    .parse::<usize>()
                    .map_err(|_| ReadRequestError::BadRequest("invalid Content-Length header"))?;
                content_length = Some(parsed);
            }
            headers.insert(lower, v);
        } else {
            return Err(ReadRequestError::BadRequest("malformed HTTP header"));
        }
    }

    let content_length = content_length.unwrap_or(0);
    if content_length > MAX_BODY_BYTES {
        return Err(ReadRequestError::PayloadTooLarge);
    }

    if headers
        .get("expect")
        .is_some_and(|v| v.eq_ignore_ascii_case("100-continue"))
    {
        let _ = stream.write_all(b"HTTP/1.1 100 Continue\r\n\r\n");
        let _ = stream.flush();
    }

    let body = if content_length > 0 {
        let mut buf = vec![0u8; content_length];
        reader
            .read_exact(&mut buf)
            .map_err(|_| ReadRequestError::Empty)?;
        String::from_utf8_lossy(&buf).to_string()
    } else {
        String::new()
    };

    let (path, query) = match target.split_once('?') {
        Some((p, qs)) => (p.to_string(), parse_query_string(qs)),
        None => (target, HashMap::new()),
    };

    Ok(HttpRequest {
        method,
        path,
        query,
        headers,
        body,
    })
}

pub(super) fn error_payload(code: &str, message: impl Into<String>, hint: Option<&str>) -> Value {
    let mut payload = json!({
        "error": message.into(),
        "code": code,
    });
    if let Some(hint) = hint {
        payload["hint"] = json!(hint);
    }
    payload
}

pub(super) fn write_json_response(
    stream: &mut TcpStream,
    status: u16,
    reason: &str,
    payload: Value,
) {
    write_json_response_with_headers(stream, status, reason, payload, &[]);
}

pub(super) fn write_json_response_with_headers(
    stream: &mut TcpStream,
    status: u16,
    reason: &str,
    payload: Value,
    extra_headers: &[(&str, &str)],
) {
    write_json_response_inner(stream, status, reason, payload, extra_headers, true);
}

pub(super) fn write_json_response_maybe_body(
    stream: &mut TcpStream,
    status: u16,
    reason: &str,
    payload: Value,
    extra_headers: &[(&str, &str)],
    include_body: bool,
) {
    write_json_response_inner(stream, status, reason, payload, extra_headers, include_body);
}

fn write_json_response_inner(
    stream: &mut TcpStream,
    status: u16,
    reason: &str,
    payload: Value,
    extra_headers: &[(&str, &str)],
    include_body: bool,
) {
    let body = serde_json::to_string(&payload).unwrap_or_else(|_| "{}".to_string());
    let mut head = format!(
        "HTTP/1.1 {} {}\r\nContent-Type: application/json; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\nX-Content-Type-Options: nosniff\r\nCache-Control: no-store\r\n",
        status,
        reason,
        body.len(),
    );
    for (name, value) in extra_headers {
        head.push_str(name);
        head.push_str(": ");
        head.push_str(value);
        head.push_str("\r\n");
    }
    head.push_str("\r\n");
    let _ = stream.write_all(head.as_bytes());
    if include_body {
        let _ = stream.write_all(body.as_bytes());
    }
    let _ = stream.flush();
}

pub(super) fn write_text_response_maybe_body(
    stream: &mut TcpStream,
    status: u16,
    reason: &str,
    content_type: &str,
    body: &str,
    extra_headers: &[(&str, &str)],
    include_body: bool,
) {
    let mut head = format!(
        "HTTP/1.1 {} {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\nX-Content-Type-Options: nosniff\r\nCache-Control: no-store\r\n",
        status,
        reason,
        content_type,
        body.len(),
    );
    for (name, value) in extra_headers {
        head.push_str(name);
        head.push_str(": ");
        head.push_str(value);
        head.push_str("\r\n");
    }
    head.push_str("\r\n");
    let _ = stream.write_all(head.as_bytes());
    if include_body {
        let _ = stream.write_all(body.as_bytes());
    }
    let _ = stream.flush();
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum AuthHeaderError {
    Missing,
    UnsupportedScheme,
    EmptyToken,
}

pub(super) fn parse_bearer_token(req: &HttpRequest) -> Result<&str, AuthHeaderError> {
    let Some(auth) = req.headers.get("authorization") else {
        return Err(AuthHeaderError::Missing);
    };
    let mut parts = auth.splitn(2, ' ');
    let scheme = parts.next().unwrap_or("");
    if !scheme.eq_ignore_ascii_case("bearer") {
        return Err(AuthHeaderError::UnsupportedScheme);
    }
    let token = parts.next().unwrap_or("").trim();
    if token.is_empty() {
        return Err(AuthHeaderError::EmptyToken);
    }
    Ok(token)
}

pub(super) fn validate_local_request(
    req: &HttpRequest,
    bound_port: u16,
) -> Option<(u16, &'static str, Value)> {
    // Reject cross-origin browser requests to prevent CSRF / drive-by pairing spam.
    if req.headers.contains_key("origin") {
        return Some((
            403,
            "Forbidden",
            error_payload(
                "origin_not_allowed",
                "browser cross-origin requests are not allowed",
                Some(
                    "Call the Local API from a non-browser agent/terminal without an Origin header.",
                ),
            ),
        ));
    }
    // Require and validate Host header to prevent DNS rebinding attacks.
    let Some(host) = req.headers.get("host") else {
        return Some((
            400,
            "Bad Request",
            error_payload("missing_host", "missing Host header", None),
        ));
    };
    if !is_allowed_host(host, bound_port) {
        return Some((
            403,
            "Forbidden",
            error_payload(
                "invalid_host",
                "invalid Host header",
                Some("Use 127.0.0.1:<port> or localhost:<port>."),
            ),
        ));
    }
    None
}
