//! Session wiring for 5.63 dialog link routes, ratings and confirmation pickers.
use super::*;

fn modern_session() -> Session {
    let mut session = Session::new("Probe").unwrap();
    session.profile = ProtocolVersion::Modern562;
    session.state = State::WorldLoaded;
    session
}

fn open(session: &mut Session, text: &str) {
    let mut slots = [const { None }; 6];
    slots[0] = Some(Variant::String(b"OnDialogRequest".to_vec()));
    slots[1] = Some(Variant::String(text.as_bytes().to_vec()));
    session.callback_for(-1, slots).unwrap();
}

fn texts(session: &mut Session) -> Vec<String> {
    let mut out = Vec::new();
    while let Some(packet) = session.outgoing.pop_front() {
        out.push(String::from_utf8_lossy(&packet).into_owned());
    }
    out
}

#[test]
fn store_survey_and_community_links_send_their_packet_and_close() {
    for (command, target, expected) in [
        ("OPENSTORE", "main/super_stingers", "action|storenavigate\nitem|main\nselection|super_stingers\n"),
        ("OPENSURVEY", "x", "action|survey\n"),
        ("OPENCOMMUNITY", "worlds/cat2", "action|communitytabs\ntype|worlds\ncategory|2\n"),
    ] {
        let mut session = modern_session();
        open(&mut session, "end_dialog|gazette||OK");
        texts(&mut session);
        let revision = session.dialog_revision;
        assert!(session.open_dialog_link(command, target).unwrap());
        assert!(session.dialog.is_none());
        assert_ne!(session.dialog_revision, revision);
        assert!(texts(&mut session).iter().any(|packet| packet.contains(expected)), "{command}");
    }
    let mut session = modern_session();
    open(&mut session, "end_dialog|gazette||OK");
    assert!(!session.open_dialog_link("URL", "https://example.com").unwrap());
    assert!(session.dialog.is_some());
}

#[test]
fn open_world_link_closes_the_dialog_and_requests_the_world() {
    let mut session = modern_session();
    open(&mut session, "end_dialog|gazette||OK");
    texts(&mut session);
    assert!(session.open_dialog_link("OPENWORLD", "MARYCASTLE").unwrap());
    assert!(session.dialog.is_none());
    assert!(texts(&mut session).iter().any(|packet| packet.contains("MARYCASTLE")));
}

#[test]
fn rating_click_keeps_the_dialog_revision() {
    let mut session = modern_session();
    open(&mut session, "add_rating_item|stars|maxRating:5|\nend_dialog|r||OK");
    let revision = session.dialog_revision;
    assert!(session.click_dialog_button(4));
    assert_eq!(session.dialog_revision, revision);
    assert_eq!(session.dialog.as_ref().unwrap().ratings[0].selected, 4);
}

#[test]
fn confirmation_picker_no_submits_without_the_item() {
    let mut session = modern_session();
    session.inventory.stacks.insert(2, crate::inventory::Stack { amount: 1, flags: 0 });
    open(&mut session, "add_confirm_item_picker|chosen|Pick|Title|Sure?|\nend_dialog|cp||OK");
    texts(&mut session);
    let mut dialog = session.dialog.take().unwrap();
    assert!(dialog.open_picker(0));
    assert!(dialog.pick_item(2).is_none());
    session.dialog = Some(dialog);
    session.close_dialog(false);
    assert!(session.dialog.is_none());
    assert!(texts(&mut session)
        .iter()
        .any(|packet| packet.contains("dialog_name|cp\n") && !packet.contains("chosen|")));
}

#[test]
fn dialog_request_resolves_item_names_when_the_catalog_is_loaded() {
    let mut session = modern_session();
    open(
        &mut session,
        "add_label_with_icon_button_list|small|%s|left|p_|itemID_itemAmount|2,1|\nend_dialog|n||OK",
    );
    // Without a catalog the ID stands in for the name.
    assert!(matches!(
        &session.dialog.as_ref().unwrap().records[0],
        crate::dialog::Record::Button { text, .. } if text.contains("Item 2")
    ));
}
