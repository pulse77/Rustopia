// SPDX-License-Identifier: MIT
//! Google, Apple and Grow ID sign-in through the official login page, hosted in
//! a WebView2 window like the native client (WebKitGTK on Linux). Growtopia's
//! server performs the provider's code exchange; this module only reads the JSON
//! it answers with. See docs/research/login-flow/google-login.md.
//!
//! Page text, URLs with their parameters and the token never reach a log.
use super::{AccountInfo, AuthError, AuthSession, SessionToken, diagnostics};
use crate::network::official_login::{self, Route};
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

#[cfg(target_os = "linux")]
#[path = "web_login_linux.rs"]
pub(crate) mod platform;
#[cfg(windows)]
#[path = "web_login_windows.rs"]
mod platform;
use platform::open;

const LOGIN_HOST: &str = "login.growtopiagame.com";
/// The first page either appears or the attempt is retried by the caller.
const LOAD_LIMIT: Duration = Duration::from_secs(40);
/// Time for the user to finish on the provider's pages.
const USER_LIMIT: Duration = Duration::from_secs(600);

type Outcome = Result<(SessionToken, AccountInfo), AuthError>;
/// Session from the official page together with its discovered game server.
pub(super) fn sign_in(cancel: &AtomicBool) -> Result<(Route, AuthSession), AuthError> {
    let route = official_login::route(cancel).map_err(|failure| {
        failure.record();
        if failure.retryable() {
            AuthError::Unavailable(failure.message())
        } else {
            AuthError::Failed(failure.message())
        }
    })?;
    let (token, account) = open(&route, &profile_dir(), cancel)?;
    Ok((
        route,
        AuthSession {
            token,
            account,
            // Same local session budget as the Grow ID path, not an issuer TTL.
            expires_in: Duration::from_secs(3600),
        },
    ))
}

fn profile_dir() -> PathBuf {
    // Without LOCALAPPDATA the storage root is the temporary directory, which is
    // no place for the provider's cookies.
    #[cfg(target_os = "linux")]
    if std::env::var_os("LOCALAPPDATA").is_none()
        && let Some(data) = linux_data_dir()
    {
        return data.join("sign-in-browser");
    }
    crate::storage::root().join("sign-in-browser")
}

/// `$XDG_DATA_HOME/GrowtopiaRewrite`, by default under `~/.local/share`.
#[cfg(target_os = "linux")]
pub(crate) fn linux_data_dir() -> Option<PathBuf> {
    std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .or_else(|| std::env::home_dir().map(|home| home.join(".local/share")))
        .map(|data| data.join("GrowtopiaRewrite"))
}

/// Remove the window's browser profile, which holds the provider's cookies.
/// Returns false if the system still has it open.
pub(crate) fn forget_profile() -> bool {
    let dir = profile_dir();
    // The browser process releases its files shortly after the window closes.
    for _ in 0..10 {
        match std::fs::remove_dir_all(&dir) {
            Ok(()) => return true,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return true,
            Err(_) => std::thread::sleep(Duration::from_millis(100)),
        }
    }
    false
}

#[derive(Debug, PartialEq, Eq)]
enum PageResult {
    Success {
        token: SessionToken,
        kind: &'static str,
        age: i32,
    },
    Closed,
    Unlinked,
    Failed,
}

/// Port of the native validate-page parser (5.59 `0x141094470`). A page
/// without a `status` is an ordinary page.
fn page_result(text: &str) -> Option<PageResult> {
    let json: serde_json::Value = serde_json::from_str(text.trim()).ok()?;
    let status = json.get("status")?.as_str()?;
    let token = json.get("token").and_then(|value| value.as_str());
    let kind = match json.get("accountType").and_then(|value| value.as_str()) {
        Some("google") => "google",
        Some("apple") => "apple",
        Some("ubiconnect") => "ubiconnect",
        _ => "growtopia",
    };
    Some(match status {
        "success" => match token {
            Some(token)
                if !token.is_empty()
                    && token.len() <= 4096
                    && !token.contains(['|', '\n', '\r', '\0']) =>
            {
                PageResult::Success {
                    token: SessionToken::new(token),
                    kind,
                    age: json
                        .get("accountAge")
                        .and_then(|value| value.as_i64())
                        .and_then(|age| i32::try_from(age).ok())
                        .unwrap_or(2),
                }
            }
            _ => PageResult::Failed,
        },
        "close" => PageResult::Closed,
        "unlinked" => PageResult::Unlinked,
        _ => PageResult::Failed,
    })
}

/// Only Growtopia's own HTTPS pages may supply a result. The native client
/// looks for "validate" anywhere in the URL, but a Google sign-in answers on
/// `/player/growid/logon-name/...`, so the path is no guide. `page_result`
/// accepts a page only if its whole text is the result JSON.
fn may_hold_result(url: &str) -> bool {
    official_login::trusted_host(url).is_ok_and(|host| host == LOGIN_HOST)
}

/// Host plus fixed route words. Encrypted path segments, queries and every
/// path on another site are dropped.
fn page_label(url: &str) -> String {
    let Ok(url) = reqwest::Url::parse(url) else {
        return "page ?".into();
    };
    let host = url.host_str().unwrap_or("?");
    if host != LOGIN_HOST {
        return format!("page {host}");
    }
    let path: Vec<_> = url
        .path_segments()
        .into_iter()
        .flatten()
        .map(|part| {
            let word =
                part.len() <= 16 && part.bytes().all(|b| b.is_ascii_lowercase() || b == b'-');
            if word { part } else { "*" }
        })
        .collect();
    format!("page {host}/{}", path.join("/"))
}

#[cfg(test)]
#[path = "web_login_tests.rs"]
mod tests;
