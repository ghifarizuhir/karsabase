use std::time::Duration;

use rusqlite::Connection;
use semver::Version;
use serde::{Deserialize, Serialize};

use crate::db::{get_setting, set_setting};

pub const UPDATE_CHECK_SETTING_KEY: &str = "update_check";
/// A new GitHub release lookup is made at most once per 24 hours.
pub const UPDATE_CHECK_TTL_SECS: i64 = 24 * 60 * 60;
pub const LATEST_RELEASE_API_URL: &str =
    "https://api.github.com/repos/ghifarizuhir/karsabase/releases/latest";
pub const RELEASES_LATEST_URL: &str = "https://github.com/ghifarizuhir/karsabase/releases/latest";
pub const RELEASES_URL_PREFIX: &str = "https://github.com/ghifarizuhir/karsabase/releases/";

const REQUEST_CONNECT_TIMEOUT: Duration = Duration::from_secs(4);
const REQUEST_TIMEOUT: Duration = Duration::from_secs(8);

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateCheckCache {
    pub last_checked_at: i64,
    pub latest_version: String,
    pub release_url: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateCheckResult {
    pub available: bool,
    pub current_version: String,
    pub latest_version: Option<String>,
    pub release_url: Option<String>,
    pub last_checked_at: Option<i64>,
    pub from_cache: bool,
}

#[derive(Debug, Deserialize)]
struct GitHubLatestRelease {
    tag_name: String,
    #[serde(default)]
    html_url: Option<String>,
}

pub fn unix_now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_secs() as i64)
        .unwrap_or(0)
}

pub fn load_cache(conn: &Connection) -> Option<UpdateCheckCache> {
    let raw = get_setting(conn, UPDATE_CHECK_SETTING_KEY).ok().flatten()?;
    serde_json::from_str(&raw).ok()
}

pub fn save_cache(conn: &Connection, cache: &UpdateCheckCache) -> Result<(), String> {
    let raw = serde_json::to_string(cache).map_err(|err| err.to_string())?;
    set_setting(conn, UPDATE_CHECK_SETTING_KEY, &raw).map_err(|err| err.to_string())
}

/// Fresh only when the last successful check happened within the last 24 hours.
pub fn is_cache_fresh(last_checked_at: i64, now: i64) -> bool {
    let age = now.saturating_sub(last_checked_at);
    (0..UPDATE_CHECK_TTL_SECS).contains(&age)
}

fn parse_version(raw: &str) -> Option<Version> {
    let trimmed = raw.trim().trim_start_matches(['v', 'V']);
    if trimmed.is_empty() {
        return None;
    }
    Version::parse(trimmed).ok()
}

pub fn is_newer_version(current: &str, latest: &str) -> bool {
    match (parse_version(current), parse_version(latest)) {
        (Some(current), Some(latest)) => latest > current,
        _ => false,
    }
}

pub fn is_allowed_release_url(url: &str) -> bool {
    url.starts_with(RELEASES_URL_PREFIX)
        && url.len() > RELEASES_URL_PREFIX.len()
        && url.chars().all(|ch| ch.is_ascii_graphic())
}

fn sanitize_release_url(candidate: Option<&str>) -> String {
    candidate
        .map(str::trim)
        .filter(|url| is_allowed_release_url(url))
        .map(str::to_string)
        .unwrap_or_else(|| RELEASES_LATEST_URL.to_string())
}

pub fn parse_latest_release(body: &str, now: i64) -> Result<UpdateCheckCache, String> {
    let release: GitHubLatestRelease =
        serde_json::from_str(body).map_err(|err| format!("invalid release payload: {}", err))?;
    let version =
        parse_version(&release.tag_name).ok_or_else(|| "invalid release tag".to_string())?;
    Ok(UpdateCheckCache {
        last_checked_at: now,
        latest_version: version.to_string(),
        release_url: sanitize_release_url(release.html_url.as_deref()),
    })
}

pub fn result_from_cache(
    cache: &UpdateCheckCache,
    current_version: &str,
    from_cache: bool,
) -> UpdateCheckResult {
    UpdateCheckResult {
        available: is_newer_version(current_version, &cache.latest_version),
        current_version: current_version.to_string(),
        latest_version: Some(cache.latest_version.clone()),
        release_url: Some(cache.release_url.clone()),
        last_checked_at: Some(cache.last_checked_at),
        from_cache,
    }
}

pub async fn fetch_latest_release(current_version: &str) -> Result<UpdateCheckCache, String> {
    let client = reqwest::Client::builder()
        .user_agent(format!("karsabase/{}", current_version))
        .connect_timeout(REQUEST_CONNECT_TIMEOUT)
        .timeout(REQUEST_TIMEOUT)
        .build()
        .map_err(|err| format!("update check client error: {}", err))?;
    let response = client
        .get(LATEST_RELEASE_API_URL)
        .header(reqwest::header::ACCEPT, "application/vnd.github+json")
        .header("X-GitHub-Api-Version", "2022-11-28")
        .send()
        .await
        .map_err(|err| format!("update check request failed: {}", err))?;
    let status = response.status();
    if !status.is_success() {
        return Err(format!("update check failed with HTTP {}", status.as_u16()));
    }
    let body = response
        .text()
        .await
        .map_err(|err| format!("update check response read failed: {}", err))?;
    parse_latest_release(&body, unix_now())
}

pub fn open_release_page(url: &str) -> Result<(), String> {
    if !is_allowed_release_url(url) {
        return Err("release url is not allowed".to_string());
    }

    #[cfg(target_os = "windows")]
    let spawn_res = std::process::Command::new("explorer.exe").arg(url).spawn();
    #[cfg(target_os = "macos")]
    let spawn_res = std::process::Command::new("open").arg(url).spawn();
    #[cfg(all(unix, not(target_os = "macos")))]
    let spawn_res = std::process::Command::new("xdg-open").arg(url).spawn();

    spawn_res
        .map(|_| ())
        .map_err(|err| format!("failed to open release page: {}", err))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn github_payload(tag: &str, html_url: &str) -> String {
        serde_json::json!({
            "tag_name": tag,
            "html_url": html_url,
            "name": format!("karsabase {}", tag),
        })
        .to_string()
    }

    #[test]
    fn newer_version_detection_handles_v_prefix_and_semver() {
        assert!(is_newer_version("0.1.1", "v0.1.2"));
        assert!(is_newer_version("0.1.1", "0.10.0"));
        assert!(is_newer_version("0.1.1", "v1.0.0"));
        assert!(is_newer_version("0.1.1-beta.1", "0.1.1"));
        assert!(!is_newer_version("0.1.1", "v0.1.1"));
        assert!(!is_newer_version("0.2.0", "v0.1.9"));
        assert!(!is_newer_version("0.1.1", "0.1.1-beta.1"));
        assert!(!is_newer_version("0.1.1", "not-a-version"));
    }

    #[test]
    fn cache_freshness_is_twenty_four_hours() {
        let now = 1_800_000_000;
        assert!(is_cache_fresh(now - 60, now));
        assert!(is_cache_fresh(now - UPDATE_CHECK_TTL_SECS + 1, now));
        assert!(!is_cache_fresh(now - UPDATE_CHECK_TTL_SECS, now));
        assert!(!is_cache_fresh(now - UPDATE_CHECK_TTL_SECS - 1, now));
        assert!(!is_cache_fresh(now + 60, now));
    }

    #[test]
    fn parses_latest_release_payload() {
        let body = github_payload(
            "v0.1.2",
            "https://github.com/ghifarizuhir/karsabase/releases/tag/v0.1.2",
        );
        let cache = parse_latest_release(&body, 1_800_000_000).expect("parse release");
        assert_eq!(cache.last_checked_at, 1_800_000_000);
        assert_eq!(cache.latest_version, "0.1.2");
        assert_eq!(
            cache.release_url,
            "https://github.com/ghifarizuhir/karsabase/releases/tag/v0.1.2"
        );
    }

    #[test]
    fn rejects_invalid_tag_and_untrusted_release_url() {
        let invalid_tag = github_payload(
            "nightly",
            "https://github.com/ghifarizuhir/karsabase/releases/tag/nightly",
        );
        assert!(parse_latest_release(&invalid_tag, 1).is_err());

        let untrusted_url = github_payload("v0.1.2", "https://evil.example/releases/v0.1.2");
        let cache = parse_latest_release(&untrusted_url, 1).expect("parse release");
        assert_eq!(cache.release_url, RELEASES_LATEST_URL);
    }

    #[test]
    fn release_url_allowlist() {
        assert!(is_allowed_release_url(
            "https://github.com/ghifarizuhir/karsabase/releases/tag/v0.1.2"
        ));
        assert!(!is_allowed_release_url(RELEASES_URL_PREFIX));
        assert!(!is_allowed_release_url(
            "http://github.com/ghifarizuhir/karsabase/releases/tag/v0.1.2"
        ));
        assert!(!is_allowed_release_url(
            "https://github.com/ghifarizuhir/karsabase/releases/tag/v0.1.2 extra"
        ));
        assert!(!is_allowed_release_url("javascript:alert(1)"));
    }

    #[test]
    fn open_release_page_rejects_untrusted_urls() {
        assert!(open_release_page("https://evil.example/releases/tag/v0.1.2").is_err());
        assert!(open_release_page("javascript:alert(1)").is_err());
    }

    #[test]
    fn result_marks_update_only_when_latest_is_newer() {
        let cache = UpdateCheckCache {
            last_checked_at: 100,
            latest_version: "0.1.2".to_string(),
            release_url: "https://github.com/ghifarizuhir/karsabase/releases/tag/v0.1.2"
                .to_string(),
        };

        let available = result_from_cache(&cache, "0.1.1", true);
        assert!(available.available);
        assert!(available.from_cache);
        assert_eq!(available.latest_version.as_deref(), Some("0.1.2"));

        let up_to_date = result_from_cache(&cache, "0.1.2", false);
        assert!(!up_to_date.available);
        assert!(!up_to_date.from_cache);
    }

    #[test]
    fn cache_roundtrip_in_settings_table() {
        let conn = Connection::open_in_memory().expect("open in-memory db");
        crate::db::run_migrations(&conn).expect("migrate");
        assert!(load_cache(&conn).is_none());

        let cache = UpdateCheckCache {
            last_checked_at: 1_800_000_000,
            latest_version: "0.1.2".to_string(),
            release_url: "https://github.com/ghifarizuhir/karsabase/releases/tag/v0.1.2"
                .to_string(),
        };
        save_cache(&conn, &cache).expect("save cache");
        assert_eq!(load_cache(&conn), Some(cache));
    }
}
