//! Recovered Windows callback grammar with synthetic server forms, not a
//! recording of the guest-only supplied listener successfully creating an ID.
use super::*;

fn account(
    s: &mut Session,
    callback: &str,
    enabled: i32,
    id: Option<&str>,
    password: Option<&str>,
) -> Result<(), String> {
    s.callback_for(
        -1,
        [
            Some(Variant::String(callback.as_bytes().to_vec())),
            Some(Variant::Int(enabled)),
            id.map(|v| Variant::String(v.as_bytes().to_vec())),
            password.map(|v| Variant::String(v.as_bytes().to_vec())),
        ],
    )
}

fn form(s: &mut Session) {
    let text = "add_text_input|logon|GrowID:||18\nadd_text_input_password|password|Password:||18\nadd_text_input_password|verify|Again:||18\nend_dialog|synthetic_registration|Cancel|Create";
    s.callback_for(
        -1,
        [
            Some(Variant::String(b"OnDialogRequest".to_vec())),
            Some(Variant::String(text.as_bytes().to_vec())),
        ],
    )
    .unwrap();
}

#[test]
fn registration_submits_fields_but_only_server_confirmation_changes_account() {
    let mut s = Session::new("Guest").unwrap();
    s.state = State::WorldLoaded;
    s.hud_request("growid").unwrap();
    assert_eq!(
        s.take_outgoing().unwrap(),
        wire::text_packet(2, "action|growid\n")
    );
    form(&mut s);
    let d = s.dialog.as_mut().unwrap();
    d.inputs[0].append("NewID");
    d.inputs[1].append("test-secret");
    d.inputs[2].append("test-secret");
    assert_eq!(d.inputs[1].display_value(), "***********");
    assert!(!format!("{d:?}").contains("test-secret"));
    s.close_dialog(true);
    assert_eq!(
        s.take_outgoing().unwrap(),
        wire::text_packet(
            2,
            "action|dialog_return\ndialog_name|synthetic_registration\nlogon|NewID\npassword|test-secret\nverify|test-secret\n"
        )
    );
    assert!(!s.has_grow_id && s.account_update.is_none());
    // Validation failures/retries stay entirely server controlled.
    form(&mut s);
    assert!(!s.has_grow_id && s.account_update.is_none());
    s.close_dialog(false);
    assert!(s.take_outgoing().is_none());
    account(
        &mut s,
        "SetHasGrowID",
        1,
        Some("NewID"),
        Some("test-secret"),
    )
    .unwrap();
    assert!(s.has_grow_id);
    assert_eq!(
        s.account_update,
        Some(("NewID".into(), Some("test-secret".into())))
    );
    assert!(s.hud_request("growid").is_err());
}

#[test]
fn callback_rename_and_false_preserve_password_and_checkbox_semantics() {
    let mut s = Session::new("Guest").unwrap();
    account(&mut s, "SetHasGrowID", 1, Some("First"), Some("secret")).unwrap();
    account(&mut s, "GrowIDChanged", 1, Some("Second"), None).unwrap();
    assert_eq!(
        s.account_update.take(),
        Some(("Second".into(), Some("secret".into())))
    );
    account(&mut s, "GrowIDChanged", 1, Some("Third"), None).unwrap();
    assert_eq!(s.account_update.take(), Some(("Third".into(), None)));
    account(&mut s, "SetHasGrowID", 0, None, None).unwrap();
    assert!(!s.has_grow_id && s.account_update.is_none());
    assert!(account(&mut s, "SetHasGrowID", 1, Some("Bad"), None).is_err());
    assert!(!s.has_grow_id && s.account_update.is_none());
}

#[test]
fn unsupported_server_reports_timeout_without_claiming_success_or_disconnecting() {
    let mut s = Session::new("Guest").unwrap();
    s.state = State::WorldLoaded;
    s.deadline = None;
    s.hud_request("growid").unwrap();
    s.hud_request("growid").unwrap();
    assert!(s.take_outgoing().is_some());
    assert!(s.take_outgoing().is_none());
    s.tick(Duration::from_secs(11)).unwrap();
    assert!(
        s.interaction_hint
            .contains("may not support account creation")
    );
    assert_eq!(s.state, State::WorldLoaded);
    assert!(!s.has_grow_id && s.account_update.is_none());
    let count = s.console.len();
    s.tick(Duration::from_secs(12)).unwrap();
    assert_eq!(s.console.len(), count);
    s.hud_request("growid").unwrap();
    form(&mut s);
    s.tick(Duration::from_secs(30)).unwrap();
    assert_eq!(s.console.len(), count);
}

#[test]
fn legacy_login_includes_explicit_credentials_and_guest_login_omits_them() {
    let mut s = Session::with_options(
        "Guest",
        None,
        ConnectionOptions {
            grow_id: Some(("NewID".into(), "test-secret".into())),
            ..Default::default()
        },
    )
    .unwrap();
    s.connected(Duration::ZERO);
    s.receive(&1u32.to_le_bytes(), Duration::ZERO).unwrap();
    assert_eq!(
        s.take_outgoing().unwrap(),
        wire::text_packet(
            2,
            "tankIDName|NewID\ntankIDPass|test-secret\nrequestedName|Guest\nprotocol|63\ngame_version|2.994\ncountry|us\n"
        )
    );
    assert!(!s.status().contains("test-secret"));
    let guest = Session::new("Guest").unwrap();
    assert!(!guest.login_text().unwrap().contains("tankID"));
    for password in ["", "x\naction|quit", "x|y", "x\0y", "x\ry"] {
        let options = ConnectionOptions {
            grow_id: Some(("NewID".into(), password.into())),
            ..Default::default()
        };
        assert!(Session::with_options("Guest", None, options).is_err());
    }
    // Native input/save limits are 18 bytes for both fields.
    for (name, password) in [
        ("N".repeat(19), "secret".to_string()),
        ("NewID".to_string(), "p".repeat(19)),
    ] {
        let options = ConnectionOptions {
            grow_id: Some((name, password)),
            ..Default::default()
        };
        assert!(options.validate().is_err());
    }
}

#[test]
fn legacy_login_forwards_consent_records_and_discovery_meta() {
    let s = Session::with_options(
        "Pulse",
        None,
        ConnectionOptions {
            grow_id: Some(("PulseID".into(), "secret".into())),
            player_age: Some(23),
            gdpr: Some(1),
            meta: Some("localhost".into()),
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(
        s.login_text().unwrap(),
        "tankIDName|PulseID\ntankIDPass|secret\nrequestedName|Pulse\nprotocol|63\ngame_version|2.994\ncountry|us\nplayer_age|23\nGDPR|1\nmeta|localhost\n"
    );
    // Absent local records keep the previously verified minimal payload.
    let plain = Session::new("Pulse").unwrap();
    assert_eq!(
        plain.login_text().unwrap(),
        "requestedName|Pulse\nprotocol|63\ngame_version|2.994\ncountry|us\n"
    );
    for meta in ["".to_string(), "a|b".into(), "a\\b".into(), "a\nb".into()] {
        let options = ConnectionOptions {
            meta: Some(meta),
            ..Default::default()
        };
        assert!(options.validate().is_err());
    }
}

#[test]
fn modern_identity_confirmation_sets_account_without_a_legacy_password() {
    let mut s = Session::with_options(
        "Probe",
        None,
        ConnectionOptions {
            profile: crate::protocol::ProtocolVersion::Modern562,
            ..Default::default()
        },
    )
    .unwrap();
    s.callback_for(
        -1,
        [
            Some(Variant::String(b"SetHasGrowID".to_vec())),
            Some(Variant::Int(1)),
            Some(Variant::String(b"TestOne".to_vec())),
        ],
    )
    .unwrap();
    assert!(s.has_grow_id);
    assert_eq!(s.confirmed_account.as_deref(), Some("TestOne"));
    assert_eq!(s.account_update, Some(("TestOne".into(), None)));
}
