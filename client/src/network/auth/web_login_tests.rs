use super::*;

#[test]
fn native_statuses_are_parsed() {
    let text = r#"{"status":"success","message":"Account Validated.","token":"abc=","url":"","accountType":"google","accountAge":3}"#;
    assert_eq!(
        page_result(text),
        Some(PageResult::Success {
            token: SessionToken::new("abc="),
            kind: "google",
            age: 3
        })
    );
    assert_eq!(
        page_result(r#"{"status":"close"}"#),
        Some(PageResult::Closed)
    );
    assert_eq!(
        page_result(r#"{"status":"unlinked","token":"x"}"#),
        Some(PageResult::Unlinked)
    );
    for text in [
        r#"{"status":"failed","token":""}"#,
        r#"{"status":"success","token":""}"#,
        r#"{"status":"success"}"#,
        r#"{"status":"success","token":"a|b"}"#,
        r#"{"status":"new"}"#,
    ] {
        assert_eq!(page_result(text), Some(PageResult::Failed), "{text}");
    }
    for text in ["", "Invalid password", "[]", r#"{"token":"x"}"#] {
        assert_eq!(page_result(text), None);
    }
}

#[test]
fn only_the_login_server_can_supply_a_result() {
    assert!(may_hold_result(
        "https://login.growtopiagame.com/player/validate/close"
    ));
    for url in [
        "https://login.growtopiagame.com/google/callback?next=validate",
        "http://login.growtopiagame.com/player/validate/close",
        "https://accounts.google.com/validate",
        "https://www.growtopia1.com/validate",
        "https://login.growtopiagame.com.evil.invalid/validate",
        "about:blank",
    ] {
        assert!(!may_hold_result(url), "{url}");
    }
}

#[test]
fn page_labels_drop_secrets() {
    assert_eq!(
        page_label(
            "https://login.growtopiagame.com/player/link/dashboard/validate/eyJpdiI6/x1?token=s"
        ),
        "page login.growtopiagame.com/player/link/dashboard/validate/*/*"
    );
    assert_eq!(
        page_label("https://accounts.google.com/v3/signin/identifier?state=secret"),
        "page accounts.google.com"
    );
}

fn temp(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!("growtopia-rs-{name}-{}", std::process::id()))
}

fn live(name: &str, hook: PageHook) -> Outcome {
    let cancel = AtomicBool::new(false);
    let profile = temp(name);
    let mut last = None;
    // The dashboard intermittently asks to try again.
    for _ in 0..4 {
        let route = official_login::route(&cancel)
            .map_err(|failure| failure.message())
            .unwrap();
        match open(&route, &profile, hook, &cancel) {
            Err(AuthError::Unavailable(message)) => {
                println!("retrying: {message}");
                last = Some(AuthError::Unavailable(message));
                std::thread::sleep(Duration::from_secs(20));
            }
            outcome => return outcome,
        }
    }
    Err(last.unwrap())
}

/// Reaches Google's real page through the window, then cancels. It never signs
/// in: `cargo test web_login -- --ignored --nocapture --test-threads=1`
#[test]
#[ignore = "opens a window and contacts the live login page"]
fn live_google_page_then_cancel() {
    thread_local!(static GOOGLE: Cell<bool> = const { Cell::new(false) });
    let outcome = live("cancel", |webview, url| unsafe {
        println!("{}", page_label(url));
        let host = reqwest::Url::parse(url)
            .unwrap()
            .host_str()
            .unwrap()
            .to_owned();
        if host == LOGIN_HOST {
            // Follows the link a user clicks, including its onclick handler.
            webview
                .ExecuteScript(
                    w!("document.querySelector('a[href*=\"/google/redirect\"]').click()"),
                    None,
                )
                .unwrap();
        } else if host == "accounts.google.com" {
            let page = webview.clone();
            webview
                .ExecuteScript(
                    w!("document.visibilityState + ': ' + (document.querySelector('h1') || document.body).innerText"),
                    &ExecuteScriptCompletedHandler::create(Box::new(move |_, text| {
                        println!("{text}");
                        // A hidden page is a blank window.
                        GOOGLE.set(text.starts_with("\"visible"));
                        page.Navigate(w!("https://login.growtopiagame.com/player/validate/close"))
                    })),
                )
                .unwrap();
        }
    });
    assert!(GOOGLE.get(), "{outcome:?}");
    assert_eq!(outcome, Err(AuthError::Cancelled));
}

/// Serves a synthetic result on the login host inside the window, to prove the
/// browser-to-token path without an account.
#[test]
#[ignore = "opens a window and contacts the live login page"]
fn live_window_reads_a_success_page() {
    let outcome = live("success", |webview, _| unsafe {
        let dir = temp("page");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("validate.html"),
            r#"{"status":"success","token":"synthetic+a&amp;b=","accountType":"google","accountAge":4}"#,
        )
        .unwrap();
        webview
            .cast::<ICoreWebView2_3>()
            .unwrap()
            .SetVirtualHostNameToFolderMapping(
                w!("login.growtopiagame.com"),
                &HSTRING::from(dir.as_path()),
                COREWEBVIEW2_HOST_RESOURCE_ACCESS_KIND_ALLOW,
            )
            .unwrap();
        webview
            .Navigate(w!("https://login.growtopiagame.com/validate.html"))
            .unwrap();
    });
    let (token, account) = outcome.unwrap();
    assert_eq!(token.as_str(), "synthetic+a&b=");
    assert_eq!(account, AccountInfo::new("", "google", 4));
}
