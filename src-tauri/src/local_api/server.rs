use super::docs;
use super::http::{
    error_payload, parse_bearer_token, read_http_request, validate_local_request,
    write_json_response, write_json_response_maybe_body, write_text_response_maybe_body,
    AuthHeaderError, ReadRequestError,
};
use super::pairing::{
    handle_pairing_exchange, handle_pairing_request, prune_pairings, sanitize_app_name,
    ApprovePairingInput, PendingPairing, PendingPairingView,
};
use super::routes::{check_route, route_authenticated, RouteError, RouteResponse};
use super::{
    AUTH_FAILURE_WINDOW_SECS, AUTH_LOCKOUT_SECS, DEFAULT_LOCAL_API_PORT, MAX_AUTH_FAILURES,
    MAX_BODY_BYTES, MAX_CONCURRENT_CONNECTIONS,
};
use crate::auth::{create_api_key, sha256_hex, verify_api_key, ApiKeyRecord, CreateApiKeyInput};
use crate::db::{open_existing, record_audit, NewAuditLog};
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::collections::{HashMap, VecDeque};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;
use tauri::{AppHandle, Emitter};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LocalApiStatus {
    pub enabled: bool,
    pub port: u16,
    pub address: String,
    pub pending_pairings: Vec<PendingPairingView>,
}

struct RunningServer {
    port: u16,
    stop_flag: Arc<AtomicBool>,
    join_handle: Option<JoinHandle<()>>,
}

/// Sliding-window limiter for failed Bearer authentication attempts, scoped per token
/// (keyed by SHA-256 of the presented token) so one bad client cannot lock out valid keys.
#[derive(Default)]
pub(super) struct AuthFailureLimiter {
    buckets: HashMap<String, FailureBucket>,
}

#[derive(Default)]
struct FailureBucket {
    failures: VecDeque<i64>,
    blocked_until: i64,
}

impl AuthFailureLimiter {
    /// Returns seconds to wait if this token is currently locked out; clears an expired lockout.
    pub(super) fn retry_after(&mut self, key: &str, now: i64) -> Option<i64> {
        let bucket = self.buckets.get_mut(key)?;
        if bucket.blocked_until > now {
            return Some((bucket.blocked_until - now).max(1));
        }
        bucket.blocked_until = 0;
        None
    }

    pub(super) fn record_failure(&mut self, key: &str, now: i64) {
        if self.buckets.len() > 1024 {
            self.buckets.retain(|_, bucket| {
                bucket.blocked_until > now
                    || bucket
                        .failures
                        .back()
                        .is_some_and(|&ts| now - ts < AUTH_FAILURE_WINDOW_SECS)
            });
        }
        let bucket = self.buckets.entry(key.to_string()).or_default();
        while let Some(&ts) = bucket.failures.front() {
            if now - ts >= AUTH_FAILURE_WINDOW_SECS {
                bucket.failures.pop_front();
            } else {
                break;
            }
        }
        bucket.failures.push_back(now);
        if bucket.failures.len() >= MAX_AUTH_FAILURES {
            bucket.blocked_until = now + AUTH_LOCKOUT_SECS;
            bucket.failures.clear();
        }
    }

    pub(super) fn record_success(&mut self, key: &str) {
        self.buckets.remove(key);
    }
}

fn token_bucket_key(token: &str) -> String {
    sha256_hex(token.as_bytes())
}

pub struct LocalApiState {
    db_path: Mutex<Option<PathBuf>>,
    configured_port: Mutex<u16>,
    running: Mutex<Option<RunningServer>>,
    pub(super) pairings: Arc<Mutex<Vec<PendingPairing>>>,
    pub(super) auth_failures: Arc<Mutex<AuthFailureLimiter>>,
}

impl Default for LocalApiState {
    fn default() -> Self {
        Self {
            db_path: Mutex::new(None),
            configured_port: Mutex::new(DEFAULT_LOCAL_API_PORT),
            running: Mutex::new(None),
            pairings: Arc::new(Mutex::new(Vec::new())),
            auth_failures: Arc::new(Mutex::new(AuthFailureLimiter::default())),
        }
    }
}

impl LocalApiState {
    pub fn set_db_path(&self, path: PathBuf) {
        if let Ok(mut guard) = self.db_path.lock() {
            *guard = Some(path);
        }
    }

    pub fn get_db_path(&self) -> Option<PathBuf> {
        self.db_path.lock().ok().and_then(|g| g.clone())
    }

    pub fn set_configured_port(&self, port: u16) {
        if let Ok(mut guard) = self.configured_port.lock() {
            *guard = port;
        }
    }

    pub fn configured_port(&self) -> u16 {
        self.configured_port
            .lock()
            .map(|g| *g)
            .unwrap_or(DEFAULT_LOCAL_API_PORT)
    }

    pub fn status(&self) -> LocalApiStatus {
        let configured = self.configured_port();
        let (enabled, port) = match self.running.lock() {
            Ok(guard) => match guard.as_ref() {
                Some(srv) => (true, srv.port),
                None => (false, configured),
            },
            Err(_) => (false, configured),
        };
        let pending_pairings = self.list_pending_pairings();
        LocalApiStatus {
            enabled,
            port,
            address: format!("127.0.0.1:{}", port),
            pending_pairings,
        }
    }

    pub fn list_pending_pairings(&self) -> Vec<PendingPairingView> {
        let Ok(mut list) = self.pairings.lock() else {
            return Vec::new();
        };
        prune_pairings(&mut list);
        list.iter()
            .filter(|p| !p.rejected && p.approved_record.is_none())
            .map(PendingPairing::to_view)
            .collect()
    }

    pub fn start(&self, app_handle: AppHandle, port: u16) -> Result<LocalApiStatus, String> {
        let db_path = self
            .db_path
            .lock()
            .ok()
            .and_then(|g| g.clone())
            .ok_or_else(|| "database path not initialized".to_string())?;

        self.set_configured_port(port);

        // Reuse running server if already bound on the same port.
        if let Ok(guard) = self.running.lock() {
            if let Some(srv) = guard.as_ref() {
                if srv.port == port {
                    drop(guard);
                    return Ok(self.status());
                }
            }
        }
        self.stop();

        let addr = format!("127.0.0.1:{}", port);
        let listener =
            TcpListener::bind(&addr).map_err(|err| format!("failed to bind {}: {}", addr, err))?;
        listener
            .set_nonblocking(true)
            .map_err(|err| format!("failed to configure listener: {}", err))?;

        let stop_flag = Arc::new(AtomicBool::new(false));
        let stop_clone = Arc::clone(&stop_flag);
        let pairings_clone = Arc::clone(&self.pairings);
        let auth_failures_clone = Arc::clone(&self.auth_failures);
        let active_conns = Arc::new(AtomicUsize::new(0));

        let join_handle = thread::spawn(move || {
            while !stop_clone.load(Ordering::Relaxed) {
                match listener.accept() {
                    Ok((mut stream, _)) => {
                        let current = active_conns.fetch_add(1, Ordering::AcqRel);
                        if current >= MAX_CONCURRENT_CONNECTIONS {
                            active_conns.fetch_sub(1, Ordering::AcqRel);
                            write_json_response(
                                &mut stream,
                                503,
                                "Service Unavailable",
                                json!({ "error": "too many concurrent connections" }),
                            );
                            continue;
                        }
                        let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
                        let _ = stream.set_write_timeout(Some(Duration::from_secs(5)));
                        let db = db_path.clone();
                        let pairings = Arc::clone(&pairings_clone);
                        let auth_failures = Arc::clone(&auth_failures_clone);
                        let app = app_handle.clone();
                        let counter = Arc::clone(&active_conns);
                        thread::spawn(move || {
                            let _guard = ConnectionCounterGuard(counter);
                            handle_connection(stream, port, &db, &pairings, &auth_failures, &app);
                        });
                    }
                    Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                        thread::sleep(Duration::from_millis(20));
                    }
                    Err(_) => {
                        thread::sleep(Duration::from_millis(50));
                    }
                }
            }
        });

        if let Ok(mut guard) = self.running.lock() {
            *guard = Some(RunningServer {
                port,
                stop_flag,
                join_handle: Some(join_handle),
            });
        }
        Ok(self.status())
    }

    pub fn stop(&self) -> LocalApiStatus {
        let taken = self.running.lock().ok().and_then(|mut g| g.take());
        if let Some(mut srv) = taken {
            srv.stop_flag.store(true, Ordering::Relaxed);
            if let Some(handle) = srv.join_handle.take() {
                let _ = handle.join();
            }
        }
        self.status()
    }

    pub fn approve_pairing(
        &self,
        conn: &Connection,
        input: ApprovePairingInput,
    ) -> Result<ApiKeyRecord, String> {
        let mut list = self
            .pairings
            .lock()
            .map_err(|_| "pairing lock poisoned".to_string())?;
        prune_pairings(&mut list);

        let entry = list
            .iter_mut()
            .find(|p| p.id == input.request_id)
            .ok_or_else(|| "pairing request not found or expired".to_string())?;
        if entry.rejected {
            return Err("pairing request was already rejected".to_string());
        }
        if let Some(ref rec) = entry.approved_record {
            return Ok(rec.clone());
        }

        let created = create_api_key(
            conn,
            CreateApiKeyInput {
                name: entry.app_name.clone(),
                allowed_space_ids: input.allowed_space_ids,
                access: input.access,
                expires_in_days: input.expires_in_days,
            },
        )
        .map_err(|e| e.to_string())?;

        entry.approved_key = Some(created.plaintext_key);
        entry.approved_record = Some(created.key.clone());
        Ok(created.key)
    }

    pub fn reject_pairing(&self, request_id: &str) -> Result<(), String> {
        let mut list = self
            .pairings
            .lock()
            .map_err(|_| "pairing lock poisoned".to_string())?;
        prune_pairings(&mut list);
        if let Some(entry) = list.iter_mut().find(|p| p.id == request_id) {
            entry.rejected = true;
            entry.approved_key = None;
        }
        Ok(())
    }
}

struct ConnectionCounterGuard(Arc<AtomicUsize>);

impl Drop for ConnectionCounterGuard {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::AcqRel);
    }
}

fn log_audit_best_effort(db_path: &Path, entry: &NewAuditLog) {
    if let Ok(conn) = open_existing(db_path) {
        let _ = record_audit(&conn, entry);
    }
}

fn write_route_error(stream: &mut TcpStream, err: &RouteError, include_body: bool) {
    let payload = err.payload();
    let headers: Vec<(&str, &str)> = err
        .headers
        .iter()
        .map(|(name, value)| (*name, value.as_str()))
        .collect();
    write_json_response_maybe_body(
        stream,
        err.status,
        err.reason,
        payload,
        &headers,
        include_body,
    );
}

fn handle_connection(
    mut stream: TcpStream,
    bound_port: u16,
    db_path: &Path,
    pairings: &Arc<Mutex<Vec<PendingPairing>>>,
    auth_failures: &Arc<Mutex<AuthFailureLimiter>>,
    app_handle: &AppHandle,
) {
    let mut req = match read_http_request(&mut stream) {
        Ok(r) => r,
        Err(ReadRequestError::BadRequest(msg)) => {
            write_json_response(
                &mut stream,
                400,
                "Bad Request",
                error_payload("invalid_http_request", msg, None),
            );
            return;
        }
        Err(ReadRequestError::HeadersTooLarge) => {
            write_json_response(
                &mut stream,
                431,
                "Request Header Fields Too Large",
                error_payload(
                    "headers_too_large",
                    "request headers exceed allowed limits",
                    None,
                ),
            );
            return;
        }
        Err(ReadRequestError::NotImplemented(msg)) => {
            write_json_response(
                &mut stream,
                501,
                "Not Implemented",
                error_payload("not_implemented", msg, None),
            );
            return;
        }
        Err(ReadRequestError::PayloadTooLarge) => {
            write_json_response(
                &mut stream,
                413,
                "Payload Too Large",
                error_payload(
                    "payload_too_large",
                    format!("request body exceeds {} bytes", MAX_BODY_BYTES),
                    None,
                ),
            );
            return;
        }
        Err(ReadRequestError::Empty) => return,
    };

    if let Some((status, reason, payload)) = validate_local_request(&req, bound_port) {
        let include_body = req.method != "HEAD";
        write_json_response_maybe_body(&mut stream, status, reason, payload, &[], include_body);
        return;
    }

    // HEAD is handled like GET with the response body omitted.
    let include_body = req.method != "HEAD";
    if req.method == "HEAD" {
        req.method = "GET".to_string();
    }

    // Public discovery endpoints.
    let public_path = req.path.trim_end_matches('/');
    if req.method == "GET" && public_path == "/v1" {
        let wants_compact = req
            .query
            .get("format")
            .is_some_and(|f| f.trim().eq_ignore_ascii_case("compact"))
            || req
                .headers
                .get("accept")
                .is_some_and(|a| a.to_ascii_lowercase().contains("text/plain"));
        if wants_compact {
            write_text_response_maybe_body(
                &mut stream,
                200,
                "OK",
                "text/plain; charset=utf-8",
                docs::compact_index_text(),
                &[],
                include_body,
            );
            return;
        }
        write_json_response_maybe_body(
            &mut stream,
            200,
            "OK",
            docs::api_index(),
            &[],
            include_body,
        );
        return;
    }
    if req.method == "GET" && public_path == "/v1/health" {
        write_json_response_maybe_body(
            &mut stream,
            200,
            "OK",
            docs::health_payload(),
            &[],
            include_body,
        );
        return;
    }

    // Pairing request: agent asks for access; desktop UI displays a 6-digit code to the user.
    if req.method == "POST" && req.path == "/v1/pair/request" {
        let requested_name = serde_json::from_str::<serde_json::Value>(&req.body)
            .ok()
            .and_then(|v| {
                v.get("app_name")
                    .and_then(|s| s.as_str())
                    .map(sanitize_app_name)
            });
        let (status, reason, payload) = handle_pairing_request(&req, pairings, |view| {
            let _ = app_handle.emit("local-api-pairing-requested", view);
        });
        let mut entry = NewAuditLog::new(
            "anonymous",
            "pairing.request",
            if status < 300 {
                "ok"
            } else if status == 429 {
                "denied"
            } else {
                "error"
            },
        );
        entry.actor_name = requested_name;
        entry.detail = json!({
            "status": status,
            "request_id": payload.get("request_id").and_then(|v| v.as_str()),
        });
        log_audit_best_effort(db_path, &entry);
        write_json_response(&mut stream, status, reason, payload);
        return;
    }

    // Pairing exchange: agent submits request_id + user-entered 6-digit code to receive its scoped krt_... key.
    if req.method == "POST" && req.path == "/v1/pair/exchange" {
        let request_id = serde_json::from_str::<serde_json::Value>(&req.body)
            .ok()
            .and_then(|v| {
                v.get("request_id")
                    .and_then(|s| s.as_str())
                    .map(String::from)
            });
        let (status, reason, payload) = handle_pairing_exchange(&req, pairings);
        let mut entry = NewAuditLog::new(
            "anonymous",
            "pairing.exchange",
            if status < 300 {
                "ok"
            } else if status == 403 {
                "denied"
            } else {
                "error"
            },
        );
        entry.actor_id = request_id;
        entry.detail = json!({
            "status": status,
            "error": payload.get("error").and_then(|v| v.as_str()),
        });
        log_audit_best_effort(db_path, &entry);
        write_json_response(&mut stream, status, reason, payload);
        return;
    }

    // Route-level checks before auth: unknown path -> 404, wrong method -> 405 + Allow.
    if let Err(err) = check_route(&req) {
        write_route_error(&mut stream, &err, include_body);
        return;
    }

    // All other /v1/* endpoints require a valid scoped Bearer API key.
    let token = match parse_bearer_token(&req) {
        Ok(token) => token,
        Err(err) => {
            let (code, message, hint) = match err {
                AuthHeaderError::Missing => (
                    "missing_auth",
                    "missing Authorization: Bearer <krt_...> header",
                    "Send: Authorization: Bearer <krt_...>",
                ),
                AuthHeaderError::UnsupportedScheme => (
                    "unsupported_auth_scheme",
                    "unsupported Authorization scheme",
                    "Use: Authorization: Bearer <krt_...>",
                ),
                AuthHeaderError::EmptyToken => (
                    "empty_auth_token",
                    "empty Bearer token",
                    "Use: Authorization: Bearer <krt_...>",
                ),
            };
            write_json_response_maybe_body(
                &mut stream,
                401,
                "Unauthorized",
                error_payload(code, message, Some(hint)),
                &[("WWW-Authenticate", "Bearer")],
                include_body,
            );
            return;
        }
    };
    let bucket_key = token_bucket_key(token);

    let retry_after = auth_failures
        .lock()
        .ok()
        .and_then(|mut limiter| limiter.retry_after(&bucket_key, super::now_secs()));
    if let Some(retry_after) = retry_after {
        let mut entry = NewAuditLog::new("anonymous", "auth.rate_limited", "denied");
        entry.detail = json!({ "retry_after_secs": retry_after });
        log_audit_best_effort(db_path, &entry);
        let retry = retry_after.to_string();
        write_json_response_maybe_body(
            &mut stream,
            429,
            "Too Many Requests",
            error_payload(
                "rate_limited",
                "too many failed authentication attempts; try again later",
                Some("wait for Retry-After seconds"),
            ),
            &[("Retry-After", retry.as_str())],
            include_body,
        );
        return;
    }

    let mut conn = match open_existing(db_path) {
        Ok(c) => c,
        Err(err) => {
            eprintln!("[local_api] failed to open database: {}", err);
            write_json_response_maybe_body(
                &mut stream,
                500,
                "Internal Server Error",
                error_payload("internal_error", "internal database error", None),
                &[],
                include_body,
            );
            return;
        }
    };

    let access = match verify_api_key(&conn, token) {
        Ok(ctx) => {
            if let Ok(mut limiter) = auth_failures.lock() {
                limiter.record_success(&bucket_key);
            }
            ctx
        }
        Err(msg) => {
            if let Ok(mut limiter) = auth_failures.lock() {
                limiter.record_failure(&bucket_key, super::now_secs());
            }
            let mut entry = NewAuditLog::new("anonymous", "auth.fail", "denied");
            entry.detail = json!({ "reason": msg, "via": "local_api" });
            let _ = record_audit(&conn, &entry);
            write_json_response_maybe_body(
                &mut stream,
                401,
                "Unauthorized",
                error_payload("invalid_api_key", "invalid or expired API key", None),
                &[("WWW-Authenticate", "Bearer")],
                include_body,
            );
            return;
        }
    };

    match route_authenticated(&mut conn, &access, &req, app_handle) {
        Ok(RouteResponse::Json(status, reason, payload)) => {
            write_json_response_maybe_body(&mut stream, status, reason, payload, &[], include_body)
        }
        Ok(RouteResponse::Text(status, reason, content_type, body, headers)) => {
            let borrowed: Vec<(&str, &str)> =
                headers.iter().map(|(k, v)| (*k, v.as_str())).collect();
            write_text_response_maybe_body(
                &mut stream,
                status,
                reason,
                content_type,
                &body,
                &borrowed,
                include_body,
            );
        }
        Err(err) => write_route_error(&mut stream, &err, include_body),
    }
}
