use super::http::HttpRequest;
use super::{
    now_secs, MAX_PAIRING_ATTEMPTS, MAX_PAIRING_REQUESTS_PER_WINDOW, MAX_PENDING_PAIRINGS,
    PAIRING_RATE_WINDOW_SECS, PAIRING_TTL_SECS,
};
use crate::auth::ApiKeyRecord;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::sync::{Arc, Mutex};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PendingPairingView {
    pub id: String,
    pub app_name: String,
    pub code: String,
    pub created_at: i64,
    pub expires_at: i64,
    pub status: String, // "pending" | "approved" | "rejected"
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApprovePairingInput {
    pub request_id: String,
    pub allowed_space_ids: Vec<String>,
    pub access: String,
    pub expires_in_days: Option<i64>,
}

#[derive(Debug, Clone)]
pub(super) struct PendingPairing {
    pub(super) id: String,
    pub(super) app_name: String,
    pub(super) code: String,
    pub(super) created_at: i64,
    pub(super) expires_at: i64,
    pub(super) approved_key: Option<String>,
    pub(super) approved_record: Option<ApiKeyRecord>,
    pub(super) rejected: bool,
    pub(super) exchanged: bool,
    pub(super) failed_attempts: u32,
}

impl PendingPairing {
    pub(super) fn to_view(&self) -> PendingPairingView {
        let status = if self.rejected {
            "rejected"
        } else if self.approved_record.is_some() {
            "approved"
        } else {
            "pending"
        };
        PendingPairingView {
            id: self.id.clone(),
            app_name: self.app_name.clone(),
            code: self.code.clone(),
            created_at: self.created_at,
            expires_at: self.expires_at,
            status: status.to_string(),
        }
    }
}

/// Limits 6-digit pairing code spoofing / UI clutter from untrusted request bodies.
pub(super) fn sanitize_app_name(raw: &str) -> String {
    let cleaned: String = raw
        .chars()
        .map(|ch| if ch.is_control() { ' ' } else { ch })
        .collect();
    let collapsed = cleaned.split_whitespace().collect::<Vec<_>>().join(" ");
    let trimmed = collapsed.trim();
    if trimmed.is_empty() {
        "AI Agent".to_string()
    } else {
        trimmed.chars().take(64).collect()
    }
}

fn generate_pairing_code() -> String {
    let bytes = *Uuid::new_v4().as_bytes();
    let num = u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]) % 900_000 + 100_000;
    format!("{:06}", num)
}

fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff: u8 = 0;
    for (&x, &y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

pub(super) fn prune_pairings(list: &mut Vec<PendingPairing>) {
    let now = now_secs();
    list.retain(|p| p.expires_at > now && !p.exchanged);
}

pub(super) fn handle_pairing_request(
    req: &HttpRequest,
    pairings: &Arc<Mutex<Vec<PendingPairing>>>,
    on_requested: impl FnOnce(PendingPairingView),
) -> (u16, &'static str, Value) {
    let body_val: Value = serde_json::from_str(&req.body).unwrap_or_else(|_| json!({}));
    let app_name = sanitize_app_name(
        body_val
            .get("app_name")
            .and_then(|v| v.as_str())
            .unwrap_or(""),
    );

    let now = now_secs();
    let entry = PendingPairing {
        id: Uuid::new_v4().to_string(),
        app_name,
        code: generate_pairing_code(),
        created_at: now,
        expires_at: now + PAIRING_TTL_SECS,
        approved_key: None,
        approved_record: None,
        rejected: false,
        exchanged: false,
        failed_attempts: 0,
    };
    let view = entry.to_view();
    let Ok(mut list) = pairings.lock() else {
        return (
            500,
            "Internal Server Error",
            json!({"error": "pairing lock poisoned"}),
        );
    };
    prune_pairings(&mut list);
    let recent_requests = list
        .iter()
        .filter(|p| now - p.created_at < PAIRING_RATE_WINDOW_SECS)
        .count();
    if recent_requests >= MAX_PAIRING_REQUESTS_PER_WINDOW {
        return (
            429,
            "Too Many Requests",
            json!({"error": "too many pairing requests; please wait before trying again"}),
        );
    }
    let active_pending = list
        .iter()
        .filter(|p| !p.rejected && p.approved_record.is_none())
        .count();
    if active_pending >= MAX_PENDING_PAIRINGS {
        return (
            429,
            "Too Many Requests",
            json!({"error": "too many pending pairing requests; please approve or reject existing ones first"}),
        );
    }
    list.push(entry);
    drop(list);
    on_requested(view.clone());
    (
        201,
        "Created",
        json!({
            "request_id": view.id,
            "expires_at": view.expires_at,
            "message": "Ask the user to approve this agent in karsabase Settings -> Local API and enter the 6-digit pairing code shown there.",
        }),
    )
}

pub(super) fn handle_pairing_exchange(
    req: &HttpRequest,
    pairings: &Arc<Mutex<Vec<PendingPairing>>>,
) -> (u16, &'static str, Value) {
    let body_val: Value = serde_json::from_str(&req.body).unwrap_or_else(|_| json!({}));
    let request_id = body_val
        .get("request_id")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    let code = body_val
        .get("code")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .unwrap_or("");

    let Ok(mut list) = pairings.lock() else {
        return (
            500,
            "Internal Server Error",
            json!({"error": "pairing lock poisoned"}),
        );
    };
    prune_pairings(&mut list);
    let Some(entry) = list.iter_mut().find(|p| p.id == request_id) else {
        return (
            404,
            "Not Found",
            json!({"error": "pairing request not found or expired"}),
        );
    };
    if entry.rejected {
        return (
            403,
            "Forbidden",
            json!({"error": "pairing request rejected"}),
        );
    }
    if entry.approved_record.is_none() {
        return (202, "Accepted", json!({"status": "pending"}));
    }
    if !constant_time_eq(entry.code.as_bytes(), code.as_bytes()) {
        entry.failed_attempts += 1;
        if entry.failed_attempts >= MAX_PAIRING_ATTEMPTS {
            entry.rejected = true;
            entry.approved_key = None;
            return (
                403,
                "Forbidden",
                json!({"error": "pairing request invalidated after too many invalid attempts"}),
            );
        }
        return (403, "Forbidden", json!({"error": "invalid pairing code"}));
    }
    let Some(plaintext_key) = entry.approved_key.take() else {
        return (
            410,
            "Gone",
            json!({"error": "pairing key already exchanged"}),
        );
    };
    let key_record = entry.approved_record.clone();
    entry.exchanged = true;
    (
        200,
        "OK",
        json!({
            "api_key": plaintext_key,
            "key": key_record,
        }),
    )
}
