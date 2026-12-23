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
