use super::*;
use crate::inventory::Stack;
use crate::protocol::ProtocolVersion;
use std::sync::Arc;

const TILE: [i32; 2] = [2, 2];
const WINDOW: &str = "add_text_input|door_name|Label|Shop|100|\nadd_text_input|door_target|Destination|OTHER:X|24|\n\
    add_text_input|door_id|ID|{id}|11|\nembed_data|tilex|2\nembed_data|tiley|2\nend_dialog|door_edit|Cancel|OK|\n";

/// A player beside `TILE` in an empty world, with a wrench and these items.
fn session(owned: &[u16]) -> Session {
    let (mut world, mut items, mut player) = crate::avatar::tests::scene();
    world.name = b"HOME".to_vec();
    for tile in &mut world.tiles {
        tile.foreground = 0;
    }
    let blank = items.records[0].clone();
    for id in items.records.len()..=858 {
        items.records.push(crate::items::ItemInfo { id: id as u32, ..blank.clone() });
    }
    for door in DOORS {
        // Flag 2: it can be wrenched, as in the game's own catalog.
        (items.records[usize::from(door)].action, items.records[usize::from(door)].flags) = (DOOR_TYPE, 2);
    }
    items.records[1].action = 17;
    items.records[usize::from(WRENCH)].action = 1;
    player.position = [3. * 32., 2. * 32.];
    let mut session = Session::new("Probe").unwrap();
    session.profile = ProtocolVersion::Modern562;
    session.state = State::WorldLoaded;
    session.items = Some(Arc::new(items));
    session.world = Some(world);
    session.avatars.local_id = Some(1);
    session.avatars.actors.insert(1, player);
    session.inventory.ready = true;
    session.inventory.capacity = 16;
    for id in owned.iter().chain(&[WRENCH]) {
        session.inventory.stacks.insert(*id, Stack { amount: 1, flags: 0 });
    }
    session.inventory.selected = 1;
    session
}

fn set_tile(session: &mut Session, foreground: u16, at: u64) {
    let world = session.world.as_mut().unwrap();
    let index = interaction::index(world, TILE).unwrap();
    (world.tiles[index].foreground, world.tiles[index].received_at) = (foreground, Duration::from_millis(at));
}

fn open_window(session: &mut Session, text: &str) {
    session.dialog = Some(Dialog::parse_with_items(text.as_bytes(), session.profile, &|_| None).unwrap());
}

fn run(stage: Stage) -> Run {
    Run { world: b"HOME".to_vec(), tile: TILE, stage, until: ANSWER, tries: 0 }
}

fn step(run: &mut Run, session: &mut Session, ms: u64) -> Option<End> {
    session.clock = Duration::from_millis(ms);
    run.step(session, session.clock)
}

/// Item used, for each click sent since the last look, and the texts.
fn sent(session: &mut Session) -> (Vec<u8>, Vec<String>) {
    let (mut clicks, mut texts) = (Vec::new(), Vec::new());
    while let Some(packet) = session.take_outgoing_packet() {
        match packet.bytes[0] {
            4 if packet.bytes[4] == 3 => clicks.push(packet.bytes[24]),
            2 | 3 => texts.push(String::from_utf8_lossy(&packet.bytes[4..]).trim_end_matches('\0').to_string()),
            _ => {}
        }
    }
    (clicks, texts)
}

#[test]
fn the_outlook_names_the_door_to_place() {
    let look = |owned: &[u16], tile| outlook(&session(owned), tile, false);
    assert_eq!(look(&[12, 858], TILE), Some(Outlook::Place(12)));
    assert_eq!(look(&[858], TILE), Some(Outlook::Place(858)));
    assert!(matches!(look(&[], TILE), Some(Outlook::Refused(_))));
    assert_eq!(look(&[12], [-1, 2]), None);

    let mut s = session(&[12]);
    set_tile(&mut s, 1, 0);
    assert!(matches!(outlook(&s, TILE, false), Some(Outlook::Refused(_))), "a block is no door");
    set_tile(&mut s, 858, 0);
    assert_eq!(outlook(&s, TILE, false), Some(Outlook::Hop));
    s.avatars.local_mut().unwrap().position = [2000., 2000.];
    assert!(matches!(outlook(&s, TILE, false), Some(Outlook::Refused(_))));
    assert_eq!(outlook(&s, TILE, true), Some(Outlook::Hop), "a known ID needs no reach");
}

#[test]
fn a_new_door_gets_an_id_before_the_join() {
    let mut s = session(&[858]);
    let mut run = run(Stage::Place(858));
    assert_eq!(step(&mut run, &mut s, 1000), None);
    assert_eq!(sent(&mut s).0, [(858u16 & 0xff) as u8]);
    assert_eq!(s.inventory.selected, 1, "the selection stays");
    // Nothing goes on until the server shows the door.
    assert_eq!(step(&mut run, &mut s, 1100), None);
    assert!(sent(&mut s).0.is_empty());
    set_tile(&mut s, 858, 1200);
    assert_eq!(step(&mut run, &mut s, 1300), None);
    assert_eq!(step(&mut run, &mut s, 3300), None);
    assert!(sent(&mut s).0.is_empty(), "too soon for an ID");
    assert_eq!(step(&mut run, &mut s, 3400), None);
    assert_eq!(sent(&mut s).0, [WRENCH as u8]);

    open_window(&mut s, &WINDOW.replace("{id}", ""));
    assert_eq!(step(&mut run, &mut s, 3500), None);
    assert!(s.dialog.is_none(), "answered before it is drawn");
    let Stage::Saving { id, .. } = run.stage.clone() else { panic!("{:?}", run.stage) };
    assert_eq!(id.len(), ID_LENGTH);
    let texts = sent(&mut s).1;
    let reply = format!(
        "action|dialog_return\ndialog_name|door_edit\ntilex|2|\ntiley|2|\ndoor_name|Shop\ndoor_target|OTHER:X\ndoor_id|{id}\n"
    );
    assert_eq!(texts, [reply], "the label and destination stay");

    assert_eq!(step(&mut run, &mut s, 3600), None);
    assert!(sent(&mut s).1.is_empty(), "waits until the ID is saved");
    set_tile(&mut s, 858, 3650);
    assert_eq!(step(&mut run, &mut s, 3700), None);
    assert_eq!(sent(&mut s).1, [format!("action|join_request\nname|HOME|{id}\ninvitedWorld|0\n")]);
    assert_eq!(run.stage, Stage::Landing(id));
}

#[test]
fn a_door_with_an_id_is_only_read() {
    let mut s = session(&[]);
    set_tile(&mut s, 858, 0);
    let mut run = run(Stage::Wrench);
    assert_eq!(step(&mut run, &mut s, 1000), None);
    open_window(&mut s, &WINDOW.replace("{id}", "456"));
    sent(&mut s);
    assert_eq!(step(&mut run, &mut s, 1100), None);
    let texts = sent(&mut s).1;
    assert!(!texts.iter().any(|text| text.contains("door_id")), "{texts:?}");
    assert_eq!(texts.last().unwrap(), "action|join_request\nname|HOME|456\ninvitedWorld|0\n");

    // The world stays; the server only moves the avatar, to the door or somewhere else.
    assert_eq!(s.state, State::WorldLoaded);
    assert!(s.world.is_some());
    s.avatars.local_mut().unwrap().position = [5. * 32., 2. * 32.];
    assert_eq!(step(&mut run, &mut s, 1300), None);
    let mut lost = Run { world: run.world.clone(), stage: run.stage.clone(), ..run };
    assert_eq!(step(&mut lost, &mut s, 4200), Some(End::Elsewhere));
    s.avatars.local_mut().unwrap().position = [2. * 32., 2. * 32.];
    assert_eq!(step(&mut run, &mut s, 1400), Some(End::At(DoorId { tile: TILE, id: "456".into() })));
}

#[test]
fn a_refusal_ends_the_hop_in_the_world() {
    // A password is not an ID, and is not changed.
    let mut s = session(&[]);
    set_tile(&mut s, 858, 0);
    let mut hop = run(Stage::Window);
    open_window(&mut s, &WINDOW.replace("door_id|ID|{id}", "door_id|Password|"));
    assert!(matches!(step(&mut hop, &mut s, 1000), Some(End::Failed(_))));
    assert!(s.dialog.is_none());
    // No answer.
    for stage in [Stage::Placed(858), Stage::Window] {
        let mut s = session(&[858]);
        if stage != Stage::Placed(858) {
            set_tile(&mut s, 858, 0);
        }
        let mut hop = run(stage);
        assert_eq!(step(&mut hop, &mut s, 2900), None);
        assert!(matches!(step(&mut hop, &mut s, 3000), Some(End::Failed(_))));
        assert_eq!(s.state, State::WorldLoaded);
    }
    // An ID that is not saved is sent again after a rest, a few times.
    let mut s = session(&[]);
    set_tile(&mut s, 858, 0);
    let mut hop = run(Stage::Window);
    let (mut ms, mut ids) = (0, 0);
    let end = loop {
        ms += 100;
        if hop.stage == Stage::Window {
            open_window(&mut s, &WINDOW.replace("{id}", ""));
        }
        let end = step(&mut hop, &mut s, ms);
        ids += sent(&mut s).1.iter().filter(|text| text.contains("door_id")).count();
        if end.is_some() || ms > 20_000 {
            break end;
        }
    };
    assert!(matches!(end, Some(End::Failed(_))), "{end:?} at {ms}");
    assert_eq!(ids, TRIES as usize);
    // Another window belongs to the player.
    let mut s = session(&[]);
    set_tile(&mut s, 858, 0);
    open_window(&mut s, "add_textbox|Hi|left|\nend_dialog|other|Close||\n");
    assert!(matches!(step(&mut run(Stage::Window), &mut s, 1000), Some(End::Failed(_))));
    assert!(s.dialog.is_some());
}
