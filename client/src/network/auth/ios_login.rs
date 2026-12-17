// SPDX-License-Identifier: MIT
//! Google and Apple sign-in on iPhone through the system browser sheet.
//!
//! The login site ends the provider flow with a `grow://` address carrying
//! `info` and `token`. Windows recovers the matching `google/native/callback`
//! POST, whose reply has the same form as every other sign-in result.
//! See docs/research/login-flow/ios-return.md.
//!
//! The address, its values and the reply never reach a log or the UI.
#![cfg_attr(not(target_os = "ios"), allow(dead_code))]
use super::web_result::{PageResult, page_result};
use super::{AccountInfo, AuthError, AuthSession, diagnostics};
use crate::network::official_login::{self, ProviderLogin, Route};
use std::sync::atomic::AtomicBool;
use std::time::Duration;

/// Field names for the first value: the one the iPhone receives, then the one
/// the Windows client sends.
const FIRST_FIELD: [&str; 2] = ["info", "code"];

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
    let Some(callback) = Callback::parse(&returned) else {
        // Field names and lengths only.
        diagnostics::update(&official_login::callback_shape(&returned).replace('\n', "; "));
        return Err(AuthError::Failed("The login site returned an unexpected address.".into()));
    };
    diagnostics::record("browser callback received");
    let (token, account) = exchange(&callback, |url| {
        login.post(url).map_err(|failure| {
            failure.record();
            failure.message()
        })
    })?;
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

#[derive(PartialEq, Eq)]
struct Callback {
    provider: &'static str,
    info: String,
    token: String,
}

impl Callback {
    fn parse(url: &str) -> Option<Self> {
        let url = reqwest::Url::parse(url).ok()?;
        if url.scheme() != "grow" {
            return None;
        }
        let mut path = url.path_segments()?;
        let provider = match path.next()? {
            "google" => "google",
            "apple" => "apple",
            _ => return None,
        };
        if path.next_back()? != "callback" {
            return None;
        }
        // The values are base64, where an unescaped plus is not a space.
        let field = |name: &str| {
            let mut found = url.query_pairs().filter(|(key, _)| key == name);
            let value = found.next()?.1.replace(' ', "+");
            (found.next().is_none() && !value.is_empty() && value.len() <= 8192).then_some(value)
        };
        Some(Self { provider, info: field("info")?, token: field("token")? })
    }

    /// Only the official login host ever receives these values.
    fn exchange_url(&self, first_field: &str) -> String {
        let mut url = reqwest::Url::parse("https://login.growtopiagame.com/").unwrap();
        url.set_path(&format!("{}/native/callback", self.provider));
        url.query_pairs_mut()
            .append_pair(first_field, &self.info)
            .append_pair("token", &self.token);
        url.into()
    }
}

fn exchange(
    callback: &Callback,
    mut post: impl FnMut(&str) -> Result<String, String>,
) -> Result<(super::SessionToken, AccountInfo), AuthError> {
    let mut problems = Vec::new();
    for field in FIRST_FIELD {
        let problem = match post(&callback.exchange_url(field)) {
            Ok(body) => match page_result(&body) {
                Some(PageResult::Success { token, kind, age }) => {
                    diagnostics::update(&format!("token exchange succeeded with {field}"));
                    // The reply names no account; the game server confirms it.
                    return Ok((token, AccountInfo::new("", kind, age)));
                }
                Some(PageResult::Closed) => return Err(AuthError::Cancelled),
                Some(PageResult::Unlinked) => {
                    diagnostics::record("token exchange result unlinked");
                    return Err(AuthError::Failed(
                        "This account has no Growtopia account yet. Link it in the original game first.".into(),
                    ));
                }
                Some(PageResult::Failed) => "refused".to_owned(),
                None => "unexpected reply".to_owned(),
            },
            Err(message) => message,
        };
        diagnostics::update(&format!("token exchange with {field}: {problem}"));
        problems.push(format!("{field}: {problem}"));
    }
    Err(AuthError::Failed(format!(
        "Signed in, but the game token exchange failed. {}",
        problems.join(" / ")
    )))
}

#[cfg(test)]
mod tests {
    use super::*;

    const RETURNED: &str = "grow://growtopia/google/native/callback?info=SECRET%2BA%3D&token=SECRET+B%3D";
    const SUCCESS: &str = r#"{"status":"success","token":"GAME","accountType":"google","accountAge":3}"#;

    #[test]
    fn callback_goes_only_to_the_login_host() {
        let callback = Callback::parse(RETURNED).unwrap();
        assert_eq!(callback.info, "SECRET+A=");
        assert_eq!(callback.token, "SECRET+B=");
        assert_eq!(
            callback.exchange_url("info"),
            "https://login.growtopiagame.com/google/native/callback?info=SECRET%2BA%3D&token=SECRET%2BB%3D"
        );
        assert!(official_login::trusted_host(&callback.exchange_url("code")).is_ok());
        for url in [
            "https://growtopia/google/native/callback?info=a&token=b",
            "grow://growtopia/other/native/callback?info=a&token=b",
            "grow://growtopia/google/native/close?info=a&token=b",
            "grow://growtopia/google/native/callback?info=a",
            "grow://growtopia/google/native/callback?info=&token=b",
            "grow://growtopia/google/native/callback?info=a&info=c&token=b",
            "grow://",
            "",
        ] {
            assert!(Callback::parse(url).is_none(), "{url}");
        }
    }

    #[test]
    fn exchange_tries_the_received_name_then_the_windows_name() {
        let callback = Callback::parse(RETURNED).unwrap();
        let mut calls = 0;
        let (token, account) = exchange(&callback, |_| { calls += 1; Ok(SUCCESS.into()) }).unwrap();
        assert_eq!((token.as_str(), account.account_type.as_str(), calls), ("GAME", "google", 1));

        let mut urls = Vec::new();
        let result = exchange(&callback, |url| {
            urls.push(url.to_owned());
            Ok(if url.contains("?code=") { SUCCESS } else { r#"{"status":"failed"}"# }.into())
        });
        assert!(result.is_ok());
        assert_eq!(urls.len(), 2);
    }

    #[test]
    fn exchange_failures_never_show_values() {
        let callback = Callback::parse(RETURNED).unwrap();
        let replies = [r#"{"status":"failed","message":"SECRET"}"#, "<html>SECRET</html>"];
        let mut next = replies.iter();
        let error = exchange(&callback, |_| Ok((*next.next().unwrap()).into())).err().unwrap();
        let message = error.message();
        assert!(message.contains("info: refused / code: unexpected reply"), "{message}");
        assert!(!message.contains("SECRET"));
        // An account without a Growtopia link must not be submitted twice.
        let mut calls = 0;
        assert!(exchange(&callback, |_| { calls += 1; Ok(r#"{"status":"unlinked"}"#.into()) }).is_err());
        assert_eq!(calls, 1);
    }

    #[test]
    #[ignore = "contacts the official login route with synthetic values"]
    fn live_route_refuses_synthetic_values() {
        let cancel = AtomicBool::new(false);
        let result = sign_in(&cancel, |google, apple, _| {
            assert!(google.is_some() && apple.is_some());
            Browser::Returned("grow://growtopia/google/native/callback?info=synthetic&token=synthetic".into())
        });
        let message = result.err().unwrap().message();
        assert!(message.contains("info: refused / code: refused"), "{message}");
    }
}
