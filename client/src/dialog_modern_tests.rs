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
    // Named buttons of the special dialogs, 5.63 140742f30.
    let special = |name: &str| {
        let text = format!("embed_data|k|v\nend_dialog|{name}|No|Yes|\n");
        Dialog::parse_for_profile(text.as_bytes(), Modern562).unwrap()
    };
    let reply = |name: &str, button: &str| {
        format!("action|dialog_return\ndialog_name|{name}\nk|v|\nbuttonClicked|{button}\n\n")
    };
    for name in ["give_ring", "check_ring", "crime_edit", "prezgob", "surgery", "mpsuperhero"] {
        assert_eq!(special(name).response(), reply(name, "button_ok"));
        assert_eq!(special(name).cancel_response(), Some(reply(name, "button_cancel")));
    }
    let growpedia = special("dialog_growpedia");
    assert_eq!(growpedia.response(), reply("dialog_growpedia", "button_ok"));
    assert_eq!(growpedia.cancel_response(), None);
    assert_eq!(special("sign_edit").cancel_response(), None);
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
fn modern_support_does_not_loosen_legacy_or_drop_known_controls() {
    assert!(Dialog::parse_for_profile(FIXTURES[0].1.as_bytes(), Legacy2994).is_err());
    // Legacy keeps the strict 2.994-era rewrite policy.
    assert!(Dialog::parse_for_profile(b"unknown_action|go\nend_dialog|x||OK", Legacy2994).is_err());
    // The 5.63-only builders stay unknown (and fatal) under the strict legacy policy.
    for text in [
        "add_text_box_input|note|Note|hi|50|3\nend_dialog|x||OK",
        "add_checkicon|a|b|c|d|e|f\nend_dialog|x||OK",
        "dud_checkbox|a|b|0\nend_dialog|x||OK",
        "add_label_with_icon_button|big|x|left|2|b\nend_dialog|x||OK",
    ] {
        assert!(Dialog::parse_for_profile(text.as_bytes(), Legacy2994).is_err(), "{text}");
        assert!(Dialog::parse_for_profile(text.as_bytes(), Modern562).is_ok(), "{text}");
    }
    // Only the player's own click accepts them (login_prompts.rs).
    let rules = b"end_dialog|login_page_rules_ui||OK";
    assert!(Dialog::parse_for_profile(rules, Modern562).is_ok());
    // 5.63 reads the length with StringToInt; the rewrite caps it instead of failing.
    let long = Dialog::parse_for_profile(
        b"add_text_input|x||hello|99999\nend_dialog|x||OK",
        Modern562,
    )
    .unwrap();
    assert_eq!(long.inputs[0].max_length, 4096);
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
    // 5.63 skips records it does not know.
    let odd = Dialog::parse_store_for_profile(b"unknown_product|x", Modern562).unwrap();
    assert_eq!(odd.ignored, ["unknown_product|x"]);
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
#[test]
fn modern_563_skips_unknown_and_short_records_like_the_native_parser() {
    // 14073a2b0 matches no branch for an unknown command and logs "Error with ... parms"
    // for a short record; both are skipped and the rest of the dialog is built.
    let dialog = Dialog::parse_for_profile(
        b"unknown_action|go\nadd_url_button|missing\nadd_label|big|short\nadd_image_button|a|b|c|d\nadd_smalltext|no alignment\nadd_achieve|1\nadd_label|big|Title|left\nend_dialog|x||OK",
        Modern562,
    )
    .unwrap();
    assert_eq!(dialog.records.len(), 1);
    assert_eq!(dialog.ignored.len(), 6);
    assert_eq!(dialog.ignored[0], "unknown_action|go");
    assert_eq!(dialog.name, "x");
    // add_custom_button needs only the name field in 5.63 (14074157d: count < 2).
    let custom =
        Dialog::parse_for_profile(b"add_custom_button|wardrobe_customization\nend_dialog|x||OK", Modern562)
            .unwrap();
    assert!(matches!(&custom.records[0], Record::Button { name, .. } if name == "wardrobe_customization"));
}
#[test]
fn modern_563_layout_only_commands_are_presentation_not_errors() {
    let source = "add_image|a.rttex|0|0|\nadd_progress_bar|x|big|Progress|5|10|\nadd_layout_spacer|small\ndisable_resize|\nset_border_color|255,255,255,255\nset_bg_color|0,0,0,255\nset_labelXMult|1\ntext_scaling_string|abc\nstart_custom_tabs|\nend_custom_tabs|\nreset_placement_x|\nmax_checks|2\nmin_checks|1\nadd_custom_spacer|x:1\nadd_textbox|Body|left|\nend_dialog|x||OK";
    let dialog = Dialog::parse_for_profile(source.as_bytes(), Modern562).unwrap();
    assert_eq!(dialog.presentation.len(), 14);
    assert!(dialog.ignored.is_empty());
    assert_eq!(dialog.records.len(), 1);
}
#[test]
fn modern_563_small_text_and_inline_labels_use_their_alignment_fields() {
    let dialog = Dialog::parse_for_profile(
        b"set_default_color|`o\nadd_smalltext|A|center|\nadd_smalltext_forced|B|left|\nadd_smalltext_forced_alpha|C|0.5|center|\nadd_inline_label|big|D|center|0|\nend_dialog|x||OK",
        Modern562,
    )
    .unwrap();
    assert_eq!(dialog.records[0], Record::SmallText { text: "`oA``".into(), center: true });
    // 14071e850: ConvertTextToEmoticon(colored) + " " + colored (no emoticon table here).
    assert_eq!(dialog.records[1], Record::Textbox { text: "`oB`` `oB``".into(), center: false });
    assert_eq!(dialog.records[2], Record::Textbox { text: "`oC``".into(), center: true });
    assert_eq!(
        dialog.records[3],
        Record::Label { big: true, text: "`oD``".into(), center: true, icon: None }
    );
}
#[test]
fn modern_563_bare_embed_data_appends_an_empty_row() {
    // 140740c2b: fields after the command are appended with pipes, then "\n" always.
    let dialog =
        Dialog::parse_for_profile(b"embed_data\nembed_data|k|v\nend_dialog|x||OK", Modern562).unwrap();
    assert_eq!(dialog.response(), "action|dialog_return\ndialog_name|x\n\nk|v|\n");
    assert!(Dialog::parse(b"embed_data\nend_dialog|x||OK").is_err());
}
#[test]
fn modern_563_focuses_the_first_text_input_but_not_player_pickers() {
    let dialog = Dialog::parse_for_profile(
        b"add_player_picker|target|Pick|\nadd_text_input|a|A||5\nadd_text_input|b|B||5\nend_dialog|x||OK",
        Modern562,
    )
    .unwrap();
    assert_eq!(dialog.initial_focus(), Some(1));
    let none = Dialog::parse_for_profile(b"add_label|big|x|left\nend_dialog|x||OK", Modern562).unwrap();
    assert_eq!(none.initial_focus(), None);
    let legacy = Dialog::parse(b"add_text_input|a|A||5\nend_dialog|x||OK").unwrap();
    assert_eq!(legacy.initial_focus(), None);
}

#[test]
fn enter_confirms_closes_or_leaves_the_choice() {
    let enter = |script: &str| Dialog::parse_for_profile(script.as_bytes(), Modern562).unwrap().enter_submits();
    let door = "add_label|big|Password|left|\nadd_text_input|password|Password:||24|\nend_dialog|password_reply|Cancel|OK|";
    assert_eq!(enter(door), Some(true));
    let notice = "add_label|big|Hello|left|\nadd_spacer|small|\nend_dialog|notice|Close||";
    assert_eq!(enter(notice), Some(false));
    let menu = "add_label|big|Menu|left|\nadd_button|one|One|noflags|0|0|\nend_dialog|menu|Close||";
    assert_eq!(enter(menu), None);
}

#[test]
fn a_listed_word_typed_into_a_dialog_is_covered_and_marked() {
    let text = b"add_text_input|label||big turnip|20\nadd_text_input_password|key||turnip|20\nend_dialog|sign|Cancel|OK";
    let mut dialog = Dialog::parse(text).unwrap();
    dialog.swear = Some(crate::swear_filter::SwearFilter::with(false, &["turnip"], &[]));
    let sent = dialog.response_with_button(None);
    let (head, rest) = sent.split_once("|[FT##]|1label|big ").unwrap();
    assert_eq!(head, "action|dialog_return\ndialog_name|sign\n\n");
    let (covered, rest) = rest.split_once('\n').unwrap();
    assert!(covered.len() == 6 && covered.bytes().all(|b| b"#*?@!".contains(&b)), "{covered}");
    assert_eq!(rest, "key|turnip\n");
}
