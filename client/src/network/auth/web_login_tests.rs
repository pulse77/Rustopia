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
    for url in [
        "https://login.growtopiagame.com/player/validate/close",
        // Observed for a Google account; the last segment is encrypted.
        "https://login.growtopiagame.com/player/growid/logon-name/eyJpdiI6",
    ] {
        assert!(may_hold_result(url), "{url}");
    }
    for url in [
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
        if url.is_empty() {
            return false;
        }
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
        true
    });
    assert!(GOOGLE.get(), "{outcome:?}");
    assert_eq!(outcome, Err(AuthError::Cancelled));
}

/// Serves the reply observed for a Google account, with a synthetic token, on
/// the same path of the login host inside the window.
fn serve_result(webview: &ICoreWebView2, file: &str) -> bool {
    let dir = temp("page");
    let folder = dir.join("player/growid/logon-name");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(
        folder.join(file),
        r#"{"status":"success","message":"Account Validated.","token":"synthetic+a/b=","url":"","accountType":"google","accountAge":2}"#,
    )
    .unwrap();
    let url = format!("https://login.growtopiagame.com/player/growid/logon-name/{file}");
    unsafe {
        webview
            .cast::<ICoreWebView2_3>()
            .unwrap()
            .SetVirtualHostNameToFolderMapping(
                w!("login.growtopiagame.com"),
                &HSTRING::from(dir.as_path()),
                COREWEBVIEW2_HOST_RESOURCE_ACCESS_KIND_ALLOW,
            )
            .unwrap();
        webview.Navigate(&HSTRING::from(url)).unwrap();
    }
    true
}

/// As a web page and as a JSON document, which the browser displays itself.
/// Offline: `cargo test window_reads -- --ignored --nocapture`
#[test]
#[ignore = "needs a desktop session and the WebView2 runtime"]
fn window_reads_a_success_page() {
    let route = Route {
        endpoint: "192.0.2.1:17091".parse().unwrap(),
        login_url: LOGIN_HOST.into(),
        meta: String::new(),
        maintenance: None,
    };
    let cancel = AtomicBool::new(false);
    let hooks: [PageHook; 2] = [
        |webview, _| serve_result(webview, "result.html"),
        |webview, _| serve_result(webview, "result.json"),
    ];
    for hook in hooks {
        let (token, account) = open(&route, &temp("success"), hook, &cancel).unwrap();
        assert_eq!(token.as_str(), "synthetic+a/b=");
        assert_eq!(account, AccountInfo::new("", "google", 2));
    }
}
