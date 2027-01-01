//! 5.63 builders for the 29 commands the dispatcher (`14073a2b0`) accepts that the rewrite
//! used to refuse. Provenance: docs/research/5.43-audit/5.63-check-dialog-title.md.
use super::*;
use crate::protocol::ProtocolVersion::Modern562;

fn modern(source: &str) -> Dialog {
    Dialog::parse_for_profile(source.as_bytes(), Modern562).unwrap_or_else(|e| panic!("{e}: {source}"))
}

/// One minimal record per command, at the 5.63 field minimum or with its usual fields.
const COMMANDS: [&str; 29] = [
    "add_label_with_counter|small|Characters|left|note|",
    "add_label_with_ele_icon|big|Fire|left|2|3|",
    "add_label_with_icon_button|big|Dirt|left|2|pick_dirt|",
    "add_label_with_icon_button_list|small|%s : %s|left|find_|itemID_itemAmount|2,5,4,1|",
    "add_searchable_item_list|2,1,4,3|listType:iconWithCustomLabel;resultLimit:8|search|",
    "add_rating_item|stars|maxRating:5;defaultRating:3|",
    "add_seed_color_icons|3|",
    "add_achieve_button|Ach|Do things|left|5|",
    "add_achieve_custom|Ach|Do things|left|5|tex.rttex|0|0|",
    "add_achieve_custom_btn|Ach|Do things|left|5|tex.rttex|0|0|",
    "add_player_info_small|Player|3|10|100|",
    "add_fish_info|Fish|2|5|50|",
    "add_custom_textbox|Body|size:small|",
    "add_clock|10:00|small|left|",
    "add_confirm_item_picker|item|Choose|Choose an item|Sure?|",
    "add_community_button|community|Community|noflags|",
    "add_iap_button|gems|Buy Gems|noflags|0|",
    "add_adwatch_button|ad|Watch ad|",
    "add_inner_image_label_button|inner|Inner|img.rttex|",
    "add_friend_image_label_button|friend|Friend|img.rttex|0|0|0|a|b|c|",
    "add_small_font_button|small|Small|noflags|",
    "add_cmmnty_toptoday_bttn|today|Today|noflags|0|0|",
    "add_cmmnty_toptotal_bttn|total|Total|noflags|0|0|",
    "add_cmmnty_toprated_bttn|rated|Rated|noflags|0|0|",
    "add_embedded_url_button|web|Web|noflags|https://example.invalid/|Open?|",
    "add_checkicon|tool|Tool|staticBlueFrame|2||1|",
    "dud_checkbox|dud|Dud|1|",
    "add_text_box_input|note|Note|hi|50|3|",
    "add_button_with_icon|tool|Tool|staticBlueFrame|2||",
];

#[test]
fn every_formerly_refused_563_command_parses_and_builds() {
    for line in COMMANDS {
        let command = line.split('|').next().unwrap();
        assert!(modern_min_fields(command).is_some(), "{command} is not a 5.63 command");
        let dialog = modern(&format!("{line}\nend_dialog|x||OK"));
        assert!(dialog.ignored.is_empty(), "{command} was skipped");
        assert!(!dialog.records.is_empty(), "{command} built nothing");
    }
}

#[test]
fn dialog_mixing_the_new_controls_builds_and_submits_their_values() {
    let mut source = String::from("set_default_color|`o\nembed_data|tilex|5\n");
    for line in COMMANDS {
        source.push_str(line);
        source.push('\n');
    }
    source.push_str("end_dialog|mixed|Cancel|OK\n");
    let mut dialog = modern(&source);
    assert!(dialog.ignored.is_empty(), "{:?}", dialog.ignored);
    assert_eq!(dialog.name, "mixed");
    // Multi-line text keeps its default and serializes newlines as <CR>, "|" as "[".
    let note = dialog.inputs.iter().position(|i| i.name == "note").unwrap();
    assert_eq!(dialog.input_lines(note), Some(3));
    assert_eq!(dialog.initial_focus(), Some(note));
    dialog.inputs[note].value = "a|b\nc".into();
    let reply = dialog.response();
    assert!(reply.starts_with("action|dialog_return\ndialog_name|mixed\ntilex|5|\n"), "{reply}");
    assert!(reply.contains("note|a[b<CR>c\n"), "{reply}");
    // Rating, check-icon and dud checkbox values, in record order.
    let rating = reply.find("rating_item|stars|3\n").unwrap();
    let checkicon = reply.find("tool|1\n").unwrap();
    let dud = reply.find("dud|1\n").unwrap();
    let text = reply.find("note|").unwrap();
    assert!(rating < checkicon && checkicon < dud && dud < text, "{reply}");
    // Icons are known for preloading.
    for id in [2, 3, 4] {
        assert!(dialog.icon_ids().contains(&id), "{id}");
    }
}

#[test]
fn icon_and_label_buttons_send_button_clicked_with_their_names() {
    let dialog = modern(
        "add_label_with_icon_button|big|Dirt|left|2|pick_dirt|\nadd_button_with_icon|tool|Tool|staticBlueFrame|2||\nadd_button_with_icon||END_LIST|noflags|0||\nadd_small_font_button|small|Small|noflags|\nend_dialog|x||OK",
    );
    assert_eq!(dialog.records.len(), 3);
    assert_eq!(dialog.record_icon(0), Some(2));
    assert_eq!(
        dialog.button_response(0).unwrap(),
        "action|dialog_return\ndialog_name|x\nbuttonClicked|pick_dirt\n\n"
    );
    assert!(dialog.button_response(1).unwrap().contains("buttonClicked|tool\n"));
    assert!(dialog.button_response(2).unwrap().contains("buttonClicked|small\n"));
    assert_eq!(dialog.presentation.iter().filter(|l| l.contains("END_LIST")).count(), 1);
}

#[test]
fn label_button_list_and_searchable_list_expand_into_named_buttons() {
    let dialog = modern(
        "add_label_with_icon_button_list|small|%s : %s|left|find_|itemID_itemAmount|2,5,4,1,0,9|\nadd_searchable_item_list|2,1,4,3,6,1|resultLimit:2|search|\nend_dialog|x||OK",
    );
    let names: Vec<_> = dialog
        .records
        .iter()
        .enumerate()
        .filter(|(i, _)| dialog.record_visible(*i))
        .filter_map(|(_, r)| match r {
            Record::Button { name, .. } => Some(name.as_str()),
            _ => None,
        })
        .collect();
    // Item 0 fails GetItemByIDSafe and is skipped; resultLimit caps the shown search
    // matches (5.43 UpdateFilteredList 140bf19f0), the third entry stays hidden.
    assert_eq!(
        names,
        [
            "find_2",
            "find_4",
            "searchableItemListButton_2_1_0",
            "searchableItemListButton_4_3_1"
        ]
    );
    assert_eq!(dialog.records[0], Record::Button { name: "find_2".into(), text: "`$Item 2 : 5``".into() });
    assert_eq!(dialog.record_icon(1), Some(4));
}

#[test]
fn rating_icons_select_locally_and_submit_rating_item() {
    let mut dialog = modern("add_rating_item|stars|maxRating:4|\nend_dialog|rate||Send");
    assert_eq!(dialog.records.len(), 5);
    assert_eq!(dialog.response(), "action|dialog_return\ndialog_name|rate\nrating_item|stars|-1\n");
    assert!(dialog.button_response(3).is_none());
    assert!(dialog.open_picker(3));
    assert!(!dialog.picking_item());
    assert_eq!(dialog.ratings[0].selected, 3);
    assert_eq!(dialog.response(), "action|dialog_return\ndialog_name|rate\nrating_item|stars|3\n");
}

#[test]
fn check_icons_toggle_through_the_checkbox_list() {
    let mut dialog = modern("add_checkicon|a|A|staticBlueFrame|2||0|\nadd_checkicon|b|B|staticBlueFrame|3||1|\nend_dialog|x||OK");
    assert_eq!(dialog.checkbox_icon(0), Some(2));
    assert!(!dialog.checkboxes[0].checked && dialog.checkboxes[1].checked);
    dialog.checkboxes[0].checked = true;
    assert_eq!(dialog.response(), "action|dialog_return\ndialog_name|x\na|1\nb|1\n");
}

#[test]
fn store_and_ad_buttons_are_inert_links_and_embedded_urls_use_the_url_route() {
    let dialog = modern(
        "add_iap_button|gems|Buy|noflags|0|\nadd_adwatch_button|ad|Watch|\nadd_community_button|c|Community|noflags|\nadd_embedded_url_button|web|Web|noflags|https://example.invalid/|Open?|\nend_dialog|x||OK",
    );
    let commands: Vec<_> = (0..dialog.records.len())
        .map(|i| dialog.link_target(i).unwrap().command.as_str())
        .collect();
    assert_eq!(commands, ["IAP", "ADWATCH", "COMMUNITY", "URL"]);
    assert!((0..4).all(|i| dialog.button_response(i).is_none()));
}

#[test]
fn unknown_short_and_unbuildable_lines_are_skipped_not_fatal() {
    let dialog = modern(
        "not_a_command|x\nadd_checkicon|a|b\nadd_button|x_button_y|Special|noflags\nadd_confirm_item_picker||t|t|t|\nadd_label|small|Kept|left\nend_dialog|x||OK",
    );
    // 5.63 builds `_button_` names (the click strips the marker, 140744a3a).
    assert_eq!(dialog.ignored.len(), 3, "{:?}", dialog.ignored);
    assert_eq!(dialog.records.len(), 2);
}

#[test]
fn confirm_item_picker_reply_puts_the_pick_in_embed_data_before_inputs() {
    let mut dialog = modern(
        "embed_data|tilex|7\nadd_text_input|count|Count|1|3|\nadd_confirm_item_picker|itemID|Pick|Pick one|Sure?|\nend_dialog|vend|Cancel||",
    );
    assert!(dialog.open_picker(1));
    assert_eq!(
        dialog.picker_response(370).unwrap(),
        "action|dialog_return\ndialog_name|vend\ntilex|7|\nitemID|370\ncount|1\n"
    );
}

#[test]
fn item_picker_reply_order_matches_563() {
    // 14077a780 appends field|id to embed_data; 140749720 then writes the inputs.
    let mut dialog = modern(
        "embed_data|tilex|7\nembed_data|tiley|41\nadd_text_input|price|Price|5|5|\nadd_checkbox|public|Public|1\nadd_item_picker|itemID|Select Item|Select an item|\nend_dialog|vending|Cancel||",
    );
    assert!(dialog.open_picker(2));
    assert_eq!(
        dialog.picker_response(370).unwrap(),
        "action|dialog_return\ndialog_name|vending\ntilex|7|\ntiley|41|\nitemID|370\nprice|5\npublic|1\n"
    );
}

#[test]
fn smalltext_is_its_own_record_but_forced_variants_stay_textboxes() {
    let dialog = modern(
        "add_smalltext|A|left|\nadd_smalltext_forced|B|left|\nadd_smalltext_forced_alpha|C|0.5|left|\nend_dialog|x||OK",
    );
    assert!(matches!(dialog.records[0], Record::SmallText { .. }));
    assert!(matches!(dialog.records[1], Record::Textbox { .. }));
    assert!(matches!(dialog.records[2], Record::Textbox { .. }));
}

#[test]
fn native_numeric_helpers_follow_atoi() {
    assert_eq!(native_int(" 12abc"), 12);
    assert_eq!(native_int("-3"), -3);
    assert_eq!(native_int("x"), 0);
    assert_eq!(icon_id("0"), None);
    assert_eq!(icon_id("70000"), None);
    assert_eq!(icon_id("242"), Some(242));
    assert_eq!(native_format("%s : %d%%", &["a".into(), "2".into()]), "a : 2%");
    assert_eq!(named_param("a:1;resultLimit:8", "resultLimit"), Some("8"));
}

/// The mannequin's wrench dialog has its paragraphs in one text box.
#[test]
fn text_records_break_lines_at_cr() {
    for line in [
        "add_textbox|One.<CR><CR>Two|left|",
        "add_smalltext|One.<CR><CR>Two|left|",
        "add_label|small|One.<CR><CR>Two|left|",
        "add_custom_textbox|One.<CR><CR>Two|size:small|",
        "add_achieve|Title|One.<CR><CR>Two|left|5|",
    ] {
        let dialog = modern(&format!("{line}\nend_dialog|x|Cancel|OK|"));
        let broken = dialog.records.iter().any(|record| match record {
            Record::Textbox { text, .. } | Record::SmallText { text, .. } | Record::Label { text, .. } => {
                text.contains("One.\n\nTwo") && !text.contains("<CR>")
            }
            _ => false,
        });
        assert!(broken, "{line}");
    }
}
