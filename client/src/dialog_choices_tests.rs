use super::*;
use crate::protocol::ProtocolVersion;

fn dialog(name: &str, boxes: &[&str]) -> Dialog {
    let mut text = String::new();
    for name in boxes {
        text.push_str(&format!("add_checkbox|{name}|Label|0|\n"));
    }
    text.push_str(&format!("end_dialog|{name}|Cancel|OK|\n"));
    Dialog::parse_for_profile(text.as_bytes(), ProtocolVersion::Modern562).unwrap()
}

fn click(choices: &mut DialogChoices, dialog: &mut Dialog, index: usize) -> Vec<bool> {
    dialog.checkboxes[index].checked ^= true;
    choices.update(dialog, Vec::new);
    checked(dialog)
}

fn checked(dialog: &Dialog) -> Vec<bool> {
    dialog.checkboxes.iter().map(|checkbox| checkbox.checked).collect()
}

const MASK: [&str; 4] = ["checkbox_none0", "checkbox_spring0", "checkbox_none1", "checkbox_spring1"];

#[test]
fn a_new_choice_unchecks_the_others_of_its_group_only() {
    let mut choices = DialogChoices::default();
    let mut mask = dialog("dialog_cernuous_mask", &MASK);
    assert_eq!(click(&mut choices, &mut mask, 0), [true, false, false, false]);
    assert_eq!(click(&mut choices, &mut mask, 3), [true, false, false, true]);
    assert_eq!(click(&mut choices, &mut mask, 1), [false, true, false, true]);
    assert!(!choices.update(&mut mask, Vec::new), "nothing left to do");
}

#[test]
fn a_click_on_the_chosen_box_leaves_none_chosen() {
    let mut choices = DialogChoices::default();
    let mut mask = dialog("dialog_cernuous_mask", &MASK);
    click(&mut choices, &mut mask, 1);
    assert_eq!(click(&mut choices, &mut mask, 1), [false; 4]);
    assert_eq!(click(&mut choices, &mut mask, 1), [false, true, false, false]);
}

#[test]
fn the_last_choice_outlives_the_dialog() {
    let mut choices = DialogChoices::default();
    let mut mask = dialog("dialog_cernuous_mask", &MASK);
    click(&mut choices, &mut mask, 1);
    // Opened again by a server that sends two checked boxes: the one that is new wins.
    let mut again = dialog("dialog_cernuous_mask", &MASK);
    again.checkboxes[0].checked = true;
    again.checkboxes[1].checked = true;
    assert!(choices.update(&mut again, Vec::new));
    assert_eq!(checked(&again), [true, false, false, false]);
}

#[test]
fn other_dialogs_with_the_same_boxes_are_left_alone() {
    let mut choices = DialogChoices::default();
    let mut other = dialog("dialog_other", &MASK);
    click(&mut choices, &mut other, 0);
    assert_eq!(click(&mut choices, &mut other, 1), [true, true, false, false]);
}

#[test]
fn every_group_finds_its_boxes() {
    for group in &GROUPS {
        for ending in group.endings {
            let names: Vec<String> = group.boxes.iter().map(|name| format!("{name}{ending}")).collect();
            let names: Vec<&str> = names.iter().map(String::as_str).collect();
            let mut choices = DialogChoices::default();
            let mut dialog = dialog(group.dialog, &names);
            click(&mut choices, &mut dialog, 0);
            let now = click(&mut choices, &mut dialog, names.len() - 1);
            assert_eq!(now.iter().filter(|on| **on).count(), 1, "{} {}", group.dialog, group.key);
            assert!(now[names.len() - 1]);
        }
    }
}

#[test]
fn online_status_keeps_one_box() {
    let mut choices = DialogChoices::default();
    let mut status = dialog(STATUS_DIALOG, &STATUS);
    // The dialog opens with the player online.
    status.checkboxes[0].checked = true;
    assert!(!choices.update(&mut status, Vec::new));
    assert_eq!(click(&mut choices, &mut status, 1), [false, true, false]);
    assert_eq!(click(&mut choices, &mut status, 2), [false, false, true]);
    assert_eq!(click(&mut choices, &mut status, 0), [true, false, false]);
    assert_eq!(click(&mut choices, &mut status, 0), [false; 3]);
}

#[test]
fn item_variables_group_by_their_file() {
    let xml = r#"<VariableMap><!-- <Set name="Old" RadioGroup="1">true</Set> -->
        <Set name="Cape_Flowing" UIName="a > b" RadioGroup="1">true</Set>
        <Set name="Cape_None" RadioGroup="1">false</Set>
        <Set name="Chest_None" RadioGroup='2'>false</Set>
        <Set name="Electricity" RadioGroup="-1">true</Set>
        <Set name="Scale">1</Set></VariableMap>"#;
    let groups = read_groups(xml);
    let expected = [("Cape_Flowing", 1), ("Cape_None", 1), ("Chest_None", 2), ("Electricity", -1)];
    assert_eq!(groups, expected.map(|(name, group)| (name.to_owned(), group)));
    let groups: Radio = Vec::leak(groups);

    let mut choices = DialogChoices::default();
    let mut item = dialog(ITEM_DIALOG, &expected.map(|(name, _)| name));
    for index in [0, 2, 3, 1] {
        item.checkboxes[index].checked = true;
        choices.update(&mut item, || vec![groups]);
    }
    assert_eq!(checked(&item), [false, true, true, true]);
}

#[test]
fn settings_are_told_as_the_game_does() {
    let mut save = Save::default();
    assert_eq!(chat_filter(&save), "action|setchatFilter\nfiltering|4294967295\n");
    for (key, value) in [("swearFilter", 1u32), ("Client", 40), ("onlyFriendsChat", 1), ("ClientChat", 6)] {
        save.set(key, 5, value.to_le_bytes().to_vec());
    }
    let [filter, friends] = personal_settings(&save);
    assert_eq!(filter, "action|setFilter\nfiltering|1\ncbits|40\n");
    assert_eq!(friends, "action|setOnlyFriendsChat\nshow|1\n");
    assert_eq!(chat_filter(&save), "action|setchatFilter\nfiltering|6\n");
    assert_eq!(personal_data(2), "action|setGDPR\nGDPR|2\n");
}
