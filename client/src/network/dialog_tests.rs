use super::*;
fn open(session: &mut Session, text: &str) {
    let mut slots = [const { None }; 6];
    slots[0] = Some(Variant::String(b"OnDialogRequest".to_vec()));
    slots[1] = Some(Variant::String(text.as_bytes().to_vec()));
    session.callback_for(-1, slots).unwrap();
}
#[test]
fn dialog_submit_and_cancel_are_distinct_and_do_not_predict_inventory() {
    let mut session = Session::new("Probe").unwrap();
    session.state = State::WorldLoaded;
    let quantity = session.inventory.quantity(2);
    let source = "embed_data|itemID|2\nadd_text_input|count|How many?|1|3\nend_dialog|probe_drop|Cancel|Submit";
    open(&mut session, source);
    session.close_dialog(false);
    assert!(session.dialog.is_none() && session.outgoing.is_empty());
    open(&mut session, source);
    session.dialog.as_mut().unwrap().inputs[0].value = "3".into();
    session.close_dialog(true);
    assert_eq!(
        session.outgoing.pop_front().unwrap(),
        wire::text_packet(
            2,
            "action|dialog_return\ndialog_name|probe_drop\nitemID|2|\ncount|3\n"
        )
    );
    assert_eq!(session.inventory.quantity(2), quantity);
    assert!(session.outgoing.is_empty());
}
#[test]
fn replacement_disconnect_and_unsupported_records_clear_dialog_state() {
    let mut session = Session::new("Probe").unwrap();
    open(&mut session, "end_dialog|one||OK");
    open(&mut session, "end_dialog|two||OK");
    assert_eq!(session.dialog.as_ref().unwrap().name, "two");
    assert_eq!(session.dialog_revision, 2);
    open(&mut session, "add_checkbox|x|x\nend_dialog|unsafe||OK");
    assert!(session.dialog.is_none());
    assert!(session.interaction_hint.contains("add_checkbox"));
    assert!(!matches!(session.state, State::Failed(_)));
    open(&mut session, "end_dialog|three||OK");
    session.disconnected();
    assert!(session.dialog.is_none());
}

#[test]
fn custom_confirmation_queues_once_without_changing_inventory() {
    let mut session = Session::new("Probe").unwrap();
    session.state = State::WorldLoaded;
    session.inventory.stacks.insert(
        2,
        crate::inventory::Stack {
            amount: 7,
            flags: 0,
        },
    );
    open(
        &mut session,
        "embed_data|itemID|2\nadd_button|confirm|Confirm removal|noflags\nend_dialog|probe_trash_confirm|Cancel|",
    );
    assert!(!session.click_dialog_button(1));
    assert!(session.dialog.is_some() && session.outgoing.is_empty());
    assert!(session.click_dialog_button(0));
    assert!(session.dialog.is_none());
    assert_eq!(
        session.outgoing.pop_front().unwrap(),
        wire::text_packet(
            2,
            "action|dialog_return\ndialog_name|probe_trash_confirm\nitemID|2|\nbuttonClicked|confirm\n\n"
        )
    );
    assert!(!session.click_dialog_button(0));
    assert!(session.outgoing.is_empty());
    assert_eq!(session.inventory.quantity(2), 7);
}
