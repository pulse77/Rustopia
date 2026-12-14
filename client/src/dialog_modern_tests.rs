use super::*;
use crate::protocol::ProtocolVersion::{Legacy2994, Modern562};

const FIXTURES: &[(u32, &str)] = &[
    (96, include_str!("dialog_fixtures/modern-96.txt")),
    (294, include_str!("dialog_fixtures/modern-294.txt")),
    (302, include_str!("dialog_fixtures/modern-302.txt")),
    (310, include_str!("dialog_fixtures/modern-310.txt")),
    (319, include_str!("dialog_fixtures/modern-319.txt")),
    (351, include_str!("dialog_fixtures/modern-351.txt")),
    (376, include_str!("dialog_fixtures/modern-376.txt")),
];
fn fixture(sequence: u32) -> Dialog {
    Dialog::parse_for_profile(
        FIXTURES
            .iter()
            .find(|(seq, _)| *seq == sequence)
            .unwrap()
            .1
            .as_bytes(),
        Modern562,
    )
    .unwrap()
}
#[test]
fn all_seven_capture_dialogs_parse_without_losing_action_controls() {
    for (sequence, script) in FIXTURES {
        let dialog = Dialog::parse_for_profile(script.as_bytes(), Modern562)
            .unwrap_or_else(|e| panic!("#{sequence}: {e}"));
        assert!(!dialog.name.is_empty());
        assert!(!dialog.store);
        assert!(!dialog.records.is_empty());
    }
    let popup = fixture(310);
    assert_eq!(popup.popup_name.as_deref(), Some("WrenchMenu"));
    assert_eq!(
        popup
            .records
            .iter()
            .filter(|r| matches!(r, Record::Button { .. }))
            .count(),
        17
    );
    assert_eq!(
        popup.response(),
        "action|dialog_return\ndialog_name|popup\nnetID|3|\nnetID|3|\n"
    );
    assert_eq!(popup.cancel_response(), Some(popup.response()));
    assert!(
        popup
            .records
            .iter()
            .any(|r| matches!(r, Record::Button { name, .. } if name == "open_personlize_profile"))
    );
}
#[test]
fn sign_and_lock_submissions_match_captured_meaningful_bytes() {
    let mut sign = fixture(319);
    assert_eq!(sign.inputs[0].max_length, 128);
    sign.inputs[0].value = "hello world this is a sign!!!".into();
    assert_eq!(
        sign.response(),
        "action|dialog_return\ndialog_name|sign_edit\ntilex|58|\ntiley|22|\nsign_text|hello world this is a sign!!!\n"
    );
    assert_eq!(sign.cancel_response(), None);
    let mut lock = fixture(351);
    assert_eq!(lock.popup_name.as_deref(), Some("LockEdit"));
    assert!(lock.is_player_picker(0));
    assert!(!lock.checkboxes[0].checked);
    lock.checkboxes[0].checked = true;
    assert_eq!(
        lock.response(),
        "action|dialog_return\ndialog_name|lock_edit\ntilex|45|\ntiley|22|\ncheckbox_public|1\ncheckbox_disable_music|0\ntempo|100\ncheckbox_disable_music_render|0\nminimum_entry_level|1\n"
    );
    let mut reopened = fixture(376);
    assert!(reopened.checkboxes[0].checked);
    reopened.checkboxes[0].checked = false;
    assert_eq!(
        reopened.response(),
        lock.response()
            .replace("checkbox_public|1", "checkbox_public|0")
    );
    assert_eq!(lock.cancel_response(), None);
}
#[test]
fn quantity_inputs_and_gazette_dismissal_match_capture() {
    let mut trash = fixture(294);
    trash.inputs[0].value = "01".into();
    assert_eq!(
        trash.response(),
        "action|dialog_return\ndialog_name|trash_item\nitemID|5028|\ncount|01\n"
    );
    assert_eq!(
        fixture(302).response(),
        "action|dialog_return\ndialog_name|drop_item\nitemID|223|\ncount|1\n"
    );
    let gazette = fixture(96);
    assert_eq!(
        gazette.response(),
        "action|dialog_return\ndialog_name|gazette\n"
    );
    assert_eq!(gazette.cancel_response(), Some(gazette.response()));
    for (index, record) in gazette.records.iter().enumerate() {
        if let Record::Link { action, .. } = record {
            assert_eq!(gazette.link_target(index), Some(action));
            assert_eq!(gazette.button_response(index), None);
        }
    }
    assert!(gazette.records.iter().any(|record| matches!(record, Record::Link { action, .. } if action.command == "OPENSTORE" && action.target == "main/super_stingers")));
    assert!(gazette.records.iter().any(|record| matches!(record, Record::Link { action, .. } if action.command == "OPENWORLD" && action.target == "MARYCASTLE")));
}
#[test]
fn modern_support_does_not_loosen_legacy_or_silently_ignore_actions() {
    assert!(Dialog::parse_for_profile(FIXTURES[0].1.as_bytes(), Legacy2994).is_err());
    assert!(Dialog::parse_for_profile(b"unknown_action|go\nend_dialog|x||OK", Modern562).is_err());
    assert!(
        Dialog::parse_for_profile(b"add_url_button|missing\nend_dialog|x||OK", Modern562).is_err()
    );
    assert!(
        Dialog::parse_for_profile(b"add_custom_button|missing\nend_dialog|x||OK", Modern562)
            .is_err()
    );
    assert!(
        Dialog::parse_for_profile(
            b"add_text_input|x||hello|99999\nend_dialog|x||OK",
            Modern562
        )
        .is_err()
    );
    let legacy = Dialog::parse(b"end_dialog|popup||Continue").unwrap();
    assert_eq!(legacy.cancel_response(), None);
}
#[test]
fn store_routes_are_explicit_and_never_generic_button_returns() {
    let source = b"set_description_text|Store\nenable_tabs|1\nadd_tab_button|locks_menu|Locks And Stuff|shop.rttex|\nadd_banner|banner.rttex|0|1|\nadd_image_button|banner_link|banner.rttex|bannerlayout|OPENDIALOG|battlepasspopup||\nadd_button|upgrade_backpack|Upgrade Backpack|shop.rttex|More slots|0|0|100|\nadd_button|external|Purchase|shop.rttex|https://example.invalid/store|0|0|0|\n";
    let store = Dialog::parse_store_for_profile(source, Modern562).unwrap();
    assert!(store.store);
    assert!(store.ok.is_empty());
    let routes: Vec<_> = store
        .records
        .iter()
        .enumerate()
        .filter_map(|(index, _)| store.link_target(index))
        .map(|a| (a.command.as_str(), a.target.as_str()))
        .collect();
    assert_eq!(
        routes,
        [
            ("STORE_TAB", "locks_menu"),
            ("OPENDIALOG", "battlepasspopup"),
            ("STORE_ITEM", "upgrade_backpack"),
            ("URL", "https://example.invalid/store")
        ]
    );
    for (i, _) in store.records.iter().enumerate() {
        assert_eq!(store.button_response(i), None);
    }
    assert!(Dialog::parse_store_for_profile(source, Legacy2994).is_err());
    assert!(Dialog::parse_store_for_profile(b"unknown_product|x", Modern562).is_err());
}

#[test]
fn both_complete_captured_stores_preserve_tabs_products_and_external_routes() {
    for (sequence, source, products) in [
        (
            465,
            include_str!("dialog_fixtures/modern-store-465.txt"),
            17,
        ),
        (
            468,
            include_str!("dialog_fixtures/modern-store-468.txt"),
            27,
        ),
    ] {
        let store = Dialog::parse_store_for_profile(source.as_bytes(), Modern562).unwrap();
        assert!(store.store);
        assert_eq!(store.records.iter().filter(|record| matches!(record, Record::Link { action, .. } if action.command == "STORE_TAB")).count(), 7);
        assert_eq!(store.records.iter().filter(|record| matches!(record, Record::Link { action, .. } if action.command == "STORE_ITEM" || action.command == "URL")).count(), products, "store {sequence}");
        assert!(store.records.iter().any(|record| matches!(record, Record::Link { name, action, .. } if name == "locks_menu" && action.target == "locks_menu")));
        assert!(store.ok.is_empty());
        assert_eq!(store.cancel_response(), None);
        assert!(
            store
                .records
                .iter()
                .enumerate()
                .all(|(i, _)| store.button_response(i).is_none())
        );
        if sequence == 465 {
            assert!(store.records.iter().any(|record| matches!(record, Record::Link { action, .. } if action.command == "OPENDIALOG" && action.target == "battlepasspopup")));
        } else {
            assert!(store.records.iter().any(
                |record| matches!(record, Record::Link { name, .. } if name == "upgrade_backpack")
            ));
        }
    }
}
