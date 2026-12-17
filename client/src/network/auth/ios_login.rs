// SPDX-License-Identifier: MIT
//! Google and Apple sign-in on iPhone through the system browser sheet.
//!
//! The login site ends the provider flow with a `grow://` address carrying
//! `info` and `token`. The official mobile client opens the same path and query
//! on the login host, whose reply has the form of every other sign-in result
//! (Android 5.59 `ConnectionScreenController`, `OnGetDeeplinkData`).
//! See docs/research/login-flow/ios-return.md.
//!
//! The address, its values and the reply never reach a log or the UI.
#![cfg_attr(not(target_os = "ios"), allow(dead_code))]
use super::web_result::{PageResult, page_result};
use super::{AccountInfo, AuthError, AuthSession, diagnostics};
use crate::network::official_login::{self, ProviderLogin, Route};
use std::sync::atomic::AtomicBool;
use std::time::Duration;

pub(crate) enum Browser {
    Returned(String),
    Cancelled,
    Failed,
}

/// `browse` shows the chooser and sheet for the Google and Apple links.
pub(super) fn sign_in(
    cancel: &AtomicBool,
    browse: impl FnOnce(Option<&str>, Option<&str>, &AtomicBool) -> Browser,
) -> Result<(Route, AuthSession), AuthError> {
    let mut login = ProviderLogin::start(cancel).map_err(|failure| {
        failure.record();
        if failure.retryable() {
            AuthError::Unavailable(failure.message())
        } else {
            AuthError::Failed(failure.message())
        }
    })?;
    let returned = match browse(login.google.as_deref(), login.apple.as_deref(), cancel) {
        Browser::Returned(url) => url,
        Browser::Cancelled => return Err(AuthError::Cancelled),
        Browser::Failed => {
            diagnostics::record("browser sheet failed");
            return Err(AuthError::Failed("iOS could not open the sign-in page.".into()));
        }
    };
    let Some(url) = login_url(&returned) else {
        // Field names and lengths only.
        diagnostics::update(&official_login::callback_shape(&returned).replace('\n', "; "));
        return Err(AuthError::Failed("The login site returned an unexpected address.".into()));
    };
    diagnostics::record("browser callback received");
    let (token, account) = finish(login.get(&url).map_err(|failure| {
        failure.record();
        failure.message()
    }))?;
    Ok((
        login.route,
        AuthSession {
            token,
            account,
            // Same local session budget as the Windows window, not an issuer TTL.
            expires_in: Duration::from_secs(3600),
        },
    ))
}

/// The returned address moved to the login host, with its path and query
/// unchanged. No other host or page can receive these values.
fn login_url(returned: &str) -> Option<String> {
    let returned = reqwest::Url::parse(returned).ok()?;
    let path: Vec<_> = returned.path_segments()?.collect();
    let [provider, route, "callback"] = path[..] else {
        return None;
    };
    let word = !route.is_empty() && route.len() <= 16 && route.bytes().all(|b| b.is_ascii_lowercase());
    let query = returned.query().filter(|query| !query.is_empty() && query.len() <= 16384)?;
    if returned.scheme() != "grow" || !matches!(provider, "google" | "apple") || !word {
        return None;
    }
    let url = format!("https://login.growtopiagame.com/{provider}/{route}/callback?{query}");
    official_login::trusted_host(&url).ok()?;
    Some(url)
}

fn finish(reply: Result<String, String>) -> Result<(super::SessionToken, AccountInfo), AuthError> {
    let problem = match reply {
        Ok(body) => match page_result(&body) {
            Some(PageResult::Success { token, kind, age }) => {
                diagnostics::record("sign-in result success");
                // The reply names no account; the game server confirms it.
                return Ok((token, AccountInfo::new("", kind, age)));
            }
            Some(PageResult::Closed) => return Err(AuthError::Cancelled),
            Some(PageResult::Unlinked) => {
                diagnostics::record("sign-in result unlinked");
                return Err(AuthError::Failed(
                    "This account has no Growtopia account yet. Link it in the original game first.".into(),
                ));
            }
            Some(PageResult::Failed) => "The login service refused the result.".to_owned(),
            None => "The login service sent an unexpected page.".to_owned(),
        },
        Err(message) => message,
    };
    diagnostics::update(&format!("sign-in result: {problem}"));
    Err(AuthError::Failed(format!("Signed in, but the game login did not finish. {problem}")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn address_moves_to_the_login_host_unchanged() {
        assert_eq!(
            login_url("grow://growtopia/google/mobile/callback?info=A%2BB%3D&token=C+D=").as_deref(),
            Some("https://login.growtopiagame.com/google/mobile/callback?info=A%2BB%3D&token=C+D=")
        );
        assert!(login_url("grow://growtopia/apple/mobile/callback?info=a&token=b").is_some());
        for url in [
            "https://growtopia/google/mobile/callback?info=a&token=b",
            "grow://growtopia/other/mobile/callback?info=a&token=b",
            "grow://growtopia/google/mobile/close?info=a&token=b",
            "grow://growtopia/google/callback?info=a&token=b",
            "grow://growtopia/google/a/b/callback?info=a&token=b",
            "grow://growtopia/google/%2e%2e/callback?info=a&token=b",
            "grow://growtopia/google/mobile/callback",
            "grow://growtopia/google/mobile/callback?",
            "grow://",
            "",
        ] {
            assert!(login_url(url).is_none(), "{url}");
        }
    }

    #[test]
    fn result_gives_the_token_or_a_fixed_reason() {
        let (token, account) =
            finish(Ok(r#"{"status":"success","token":"GAME","accountType":"google","accountAge":3}"#.into()))
                .unwrap();
        assert_eq!((token.as_str(), account.account_type.as_str(), account.age), ("GAME", "google", 3));
        for body in [
            r#"{"status":"failed","message":"SECRET"}"#,
            r#"{"status":"unlinked","token":"SECRET"}"#,
            "<html>SECRET</html>",
        ] {
            let message = finish(Ok(body.into())).err().unwrap().message();
            assert!(!message.contains("SECRET"), "{message}");
        }
        assert!(finish(Ok(r#"{"status":"close"}"#.into())).err().unwrap() == AuthError::Cancelled);
    }

    #[test]
    #[ignore = "contacts the official login route with synthetic values"]
    fn live_route_refuses_synthetic_values() {
        let cancel = AtomicBool::new(false);
        let result = sign_in(&cancel, |google, apple, _| {
            assert!(google.is_some() && apple.is_some());
            Browser::Returned("grow://growtopia/google/mobile/callback?info=synthetic&token=synthetic".into())
        });
        let message = result.err().unwrap().message();
        assert!(message.starts_with("Signed in, but"), "{message}");
        println!("{message}");
    }
}
