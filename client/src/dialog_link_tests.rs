//! 5.63 dialog link routes, button names, item names, searchable filtering, ratings,
//! confirmation pickers, add_clock, add_smalltext_forced and the achievement commands.
use super::*;
use crate::protocol::ProtocolVersion::Modern562;

fn modern(text: &str) -> Dialog {
    Dialog::parse_for_profile(text.as_bytes(), Modern562).unwrap()
}

fn names(id: u16) -> Option<String> {
    match id {
        2 => Some("Dirt".into()),
        4 => Some("Lava".into()),
        10 => Some("Rock".into()),
        12 => Some("Door".into()),
        _ => None,
    }
}

#[test]
fn link_packets_follow_the_recovered_tokenisation() {
    assert_eq!(
        link_packet("OPENSTORE", "main").unwrap(),
        "action|storenavigate\nitem|main\n"
    );
    assert_eq!(
        link_packet("OPENSTORE", "main/super_stingers").unwrap(),
        "action|storenavigate\nitem|main\nselection|super_stingers\n"
    );
    assert_eq!(
        link_packet("OPENCOMMUNITY", "worlds").unwrap(),
        "action|communitytabs\ntype|worlds\n"
    );
    assert_eq!(
        link_packet("OPENCOMMUNITY", "worlds/cat12").unwrap(),
        "action|communitytabs\ntype|worlds\ncategory|12\n"
    );
    assert_eq!(
        link_packet("OPENCOMMUNITY", "worlds/top").unwrap(),
        "action|communitytabs\ntype|worlds\nselection|top\n"
    );
    assert_eq!(
        link_packet("OPENCOMMUNITY", "worlds/cat3/top").unwrap(),
        "action|communitytabs\ntype|worlds\ncategory|3\nselection|top\n"
    );
    assert!(link_packet("OPENCOMMUNITY", "a/b/c/d").is_none());
    assert_eq!(link_packet("OPENSURVEY", "").unwrap(), "action|survey\n");
    assert!(link_packet("OPENSTORE", "a\nb").is_none());
}

#[test]
fn modern_button_names_lose_every_button_marker() {
    let dialog = modern(
        "add_button|x_button_y|Special|noflags\nadd_button|go_url_now|Url|noflags\nend_dialog|d||OK",
    );
    assert_eq!(
        dialog.button_response(0).unwrap(),
        "action|dialog_return\ndialog_name|d\nbuttonClicked|xy\n\n"
    );
    assert_eq!(
        dialog.button_response(1).unwrap(),
        "action|dialog_return\ndialog_name|d\nbuttonClicked|go_url_now\n\n"
    );
}

#[test]
fn list_entries_use_item_names_from_the_catalog() {
    let source = "add_label_with_icon_button_list|small|%s : %s|left|find_|itemID_itemAmount|2,5,99,1|\nadd_searchable_item_list|4,3|resultLimit:5|search|\nend_dialog|x||OK";
    let dialog = Dialog::parse_with_items(source.as_bytes(), Modern562, &names).unwrap();
    assert!(matches!(&dialog.records[0], Record::Button { text, .. } if text.contains("Dirt : 5")));
    // Unknown names fall back to the ID.
    assert!(matches!(&dialog.records[1], Record::Button { text, .. } if text.contains("Item 99 : 1")));
    assert!(matches!(&dialog.records[2], Record::Button { text, .. } if text.contains("Lava x3")));
}

#[test]
fn searchable_list_filters_by_search_text_and_result_limit() {
    let source = "add_text_input|search|Search||20|\nadd_searchable_item_list|2,1,4,1,10,1,12,1|resultLimit:2|search|\nend_dialog|x||OK";
    let mut dialog = Dialog::parse_with_items(source.as_bytes(), Modern562, &names).unwrap();
    let entries = [1, 2, 3, 4];
    let empty = 5;
    // Empty text: the first resultLimit entries, no "no match" line.
    let visible: Vec<_> = entries.iter().map(|r| dialog.record_visible(*r)).collect();
    assert_eq!(visible, [true, true, false, false]);
    assert!(!dialog.record_visible(empty));
    // Case-insensitive substring of the item name.
    dialog.inputs[0].value = "RO".into();
    let visible: Vec<_> = entries.iter().map(|r| dialog.record_visible(*r)).collect();
    assert_eq!(visible, [false, false, true, false]);
    assert!(dialog.button_response(1).is_none());
    assert!(dialog.button_response(3).unwrap().contains("buttonClicked|searchableItemListButton_10_1_2\n"));
    dialog.inputs[0].value = "zzz".into();
    assert!(entries.iter().all(|r| !dialog.record_visible(*r)));
    assert!(dialog.record_visible(empty));
}

#[test]
fn rating_selection_is_local_and_reports_only_rating_icons() {
    let mut dialog = modern("add_rating_item|stars|maxRating:3|\nadd_button|ok|OK|noflags\nend_dialog|r||OK");
    assert!(dialog.select_rating(3));
    assert_eq!(dialog.ratings[0].selected, 3);
    assert!(!dialog.select_rating(4));
    assert!(dialog.response().contains("rating_item|stars|3\n"));
}

#[test]
fn confirmation_picker_waits_for_yes_or_no() {
    let source = "embed_data|tile|7\nadd_confirm_item_picker|chosen|Pick|Title|Really use it?|\nadd_text_input|note||n|5|\nend_dialog|cp|Cancel|OK";
    let mut dialog = modern(source);
    assert!(dialog.open_picker(0));
    assert!(dialog.pick_item(12).is_none());
    assert!(!dialog.picking_item());
    assert_eq!(dialog.confirmation(), Some("Really use it?"));
    let mut no = dialog.clone();
    assert_eq!(
        dialog.confirm_response(true).unwrap(),
        "action|dialog_return\ndialog_name|cp\ntile|7|\nchosen|12\nnote|n\n"
    );
    assert_eq!(
        no.confirm_response(false).unwrap(),
        "action|dialog_return\ndialog_name|cp\ntile|7|\nnote|n\n"
    );
    assert!(dialog.confirmation().is_none());
    // A plain picker still replies immediately.
    let mut plain = modern("add_item_picker|chosen|Pick|\nend_dialog|p||OK");
    assert!(plain.open_picker(0));
    assert_eq!(
        plain.pick_item(2).unwrap(),
        "action|dialog_return\ndialog_name|p\nchosen|2\n"
    );
}

#[test]
fn clock_and_forced_smalltext_follow_their_5_63_builders() {
    let dialog = modern(
        "add_clock|Ends in<CR>5m|small|center|\nadd_smalltext_forced|Hi|left|\nend_dialog|c||OK",
    );
    assert_eq!(
        dialog.records[0],
        Record::SmallText { text: "`$Ends in\n5m``".into(), center: true }
    );
    assert_eq!(
        dialog.records[1],
        Record::Textbox { text: "`$Hi`` `$Hi``".into(), center: false }
    );
}

#[test]
fn achievement_commands_show_text_and_name_buttons_by_id() {
    let dialog = modern(
        "add_achieve|Title|Desc|left|12|\nadd_achieve_button|T2|D2|left|34|extra|\nadd_achieve_button|T3|D3|left|5|\nadd_achieve_custom_btn|T4|D4|left|56|tex.rttex|1|2|\nend_dialog|a||OK",
    );
    assert!(matches!(&dialog.records[0], Record::Label { text, .. } if text == "`$Title``"));
    assert!(matches!(&dialog.records[1], Record::Textbox { text, .. } if text == "`$Desc``"));
    assert!(dialog.button_response(2).unwrap().contains("buttonClicked|34|params_extra\n"));
    assert!(dialog.button_response(4).unwrap().contains("buttonClicked|5\n"));
    assert!(dialog.button_response(6).unwrap().contains("buttonClicked|56\n"));
}
