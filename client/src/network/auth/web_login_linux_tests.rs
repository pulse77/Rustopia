use super::*;

#[test]
fn the_helper_reply_keeps_the_result() {
    let line = |outcome: Outcome| {
        let reply = serde_json::to_string(&Reply::from(outcome)).unwrap();
        format!("library noise\n{REPLY}{reply}\n")
    };
    let success = Ok((
        SessionToken::new("synthetic+a/b="),
        AccountInfo::new("", "google", 2),
    ));
    assert_eq!(parse_reply(&line(success.clone())), Some(success));
    for error in [
        AuthError::Cancelled,
        AuthError::Unavailable("later".into()),
        AuthError::Failed("no".into()),
    ] {
        assert_eq!(parse_reply(&line(Err(error.clone()))), Some(Err(error)));
    }
    assert_eq!(parse_reply("library noise\n"), None);
}

fn request(name: &str) -> Request {
    Request {
        login_url: LOGIN_HOST.into(),
        meta: String::new(),
        profile: std::env::temp_dir().join(format!("growtopia-rs-{name}-{}", std::process::id())),
    }
}

/// Serves the reply observed for a Google account, with a synthetic token, on
/// the same path of the login host inside the window.
/// Offline: `cargo test window_reads -- --ignored --nocapture`
#[test]
#[ignore = "needs a desktop session and WebKitGTK"]
fn window_reads_a_success_page() {
    gtk::init().unwrap();
    let request = request("success");
    let flow = build(&request, |_, _| {}).unwrap();
    connect(&flow);
    flow.webview.load_html(
        r#"{"status":"success","message":"Account Validated.","token":"synthetic+a/b=","url":"","accountType":"google","accountAge":2}"#,
        Some("https://login.growtopiagame.com/player/growid/logon-name/synthetic"),
    );
    let (token, account) = run(&flow).unwrap();
    assert_eq!(token.as_str(), "synthetic+a/b=");
    assert_eq!(account, AccountInfo::new("", "google", 2));
    let _ = std::fs::remove_dir_all(request.profile);
}

/// Reaches Google's real page through the window, then cancels. It never signs
/// in: `cargo test live_google -- --ignored --nocapture`
#[test]
#[ignore = "opens a window and contacts the live login page"]
fn live_google_page_then_cancel() {
    thread_local!(static GOOGLE: Cell<bool> = const { Cell::new(false) });
    gtk::init().unwrap();
    let cancel = AtomicBool::new(false);
    let route = official_login::route(&cancel)
        .map_err(|failure| failure.message())
        .unwrap();
    let request = Request {
        meta: route.meta,
        login_url: route.login_url,
        ..request("google")
    };
    let outcome = session(&request, |webview, url| {
        println!("{}", page_label(url));
        let host = reqwest::Url::parse(url)
            .ok()
            .and_then(|url| url.host_str().map(str::to_owned));
        let script = match host.as_deref() {
            // Follows the link a user clicks, including its onclick handler.
            Some(LOGIN_HOST) => {
                "document.querySelector('a[href*=\"/google/redirect\"]').click(); 'clicked'"
            }
            // Wait for the page's own scripts before reading what it says.
            Some("accounts.google.com") => {
                "setTimeout(() => { document.title = 'seen' }, 3000); ''"
            }
            _ => return,
        };
        let google = host.as_deref() == Some("accounts.google.com");
        if google {
            webview.connect_title_notify(|webview| {
                if webview.title().as_deref() != Some("seen") {
                    return;
                }
                let page = webview.clone();
                webview.evaluate_javascript(
                    "location.pathname + ' | ' + document.body.innerText.slice(0, 300)",
                    None,
                    None,
                    None::<&gtk::gio::Cancellable>,
                    move |text| {
                        let text = text.map(|value| value.to_string()).unwrap_or_default();
                        println!("{text}");
                        GOOGLE.set(!text.contains("rejected") && text.contains("Sign in"));
                        page.load_uri("https://login.growtopiagame.com/player/validate/close");
                    },
                );
            });
        }
        webview.evaluate_javascript(
            script,
            None,
            None,
            None::<&gtk::gio::Cancellable>,
            |result| println!("{:?}", result.map(|value| value.to_string())),
        );
    });
    let _ = std::fs::remove_dir_all(request.profile);
    assert!(GOOGLE.get(), "{outcome:?}");
    assert_eq!(outcome, Err(AuthError::Cancelled));
}
