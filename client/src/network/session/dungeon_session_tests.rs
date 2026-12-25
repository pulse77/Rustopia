use super::*;
use crate::dungeon::NPCS;
use crate::npc_renderers::{Npc, tests::rat};

fn session(terraform: u8, proto: u32) -> Session {
    let (mut world, db, mut player) = crate::avatar::tests::scene();
    let mut suffix = [0; 36];
    suffix[22] = terraform;
    world.serialization = Some(crate::world::ModernWorldSerialization {
        pre_tiles: [0; 5],
        base_weather: 0,
        current_weather: 0,
        suffix,
        v28_tail: None,
        modifiers: Vec::new(),
        npcs: Default::default(),
        steam: Default::default(),
        object_counter_verified: false,
    });
    player.local = true;
    let options = ConnectionOptions { profile: ProtocolVersion::Modern562, ..Default::default() };
    let mut s = Session::with_options("Probe", None, options).unwrap();
    s.options.server_proto = proto;
    s.state = State::WorldLoaded;
    s.items = Some(Arc::new(db));
    s.world = Some(world);
    s.avatars.local_id = Some(1);
    s.avatars.actors.insert(1, player);
    let other = b"spawn|avatar\nnetID|2\nname|`2Ann``\ntype|remote\ninvis|0\nmstate|0\nsmstate|0\nposXY|64|98\ncolrect|0|0|20|30\n";
    s.avatars.actors.insert(2, Player::spawn(other).unwrap());
    s
}
fn call(name: &str, args: &[Variant]) -> [Option<Variant>; 7] {
    let mut slots: [Option<Variant>; 7] = std::array::from_fn(|_| None);
    slots[0] = Some(Variant::String(name.as_bytes().to_vec()));
    for (slot, arg) in slots[1..].iter_mut().zip(args) {
        *slot = Some(arg.clone());
    }
    slots
}
/// Message 9 without its number: the local avatar and one other player.
fn snapshot(time: u32, x: u16) -> Vec<u8> {
    let mut b = time.to_le_bytes().to_vec();
    b.extend([0, 2]);
    for (id, x) in [(1, 42), (2, x)] {
        b.extend([id, 255, 3, 0, 0, 0, 0, 0]);
        b.extend(0x30u32.to_le_bytes());
        b.extend([0, 0]);
        b.extend(x.to_le_bytes());
        b.extend(113u16.to_le_bytes());
        b.extend([0; 6]);
    }
    b
}
fn drain(s: &mut Session) -> Vec<Vec<u8>> {
    std::iter::from_fn(|| s.take_outgoing()).collect()
}

#[test]
fn only_a_dungeon_of_a_new_enough_server_is_simulated() {
    for (terraform, proto, live) in [(25, 227, true), (25, 0xd8, false), (24, 227, false)] {
        let mut s = session(terraform, proto);
        s.dungeon_packet(9, &snapshot(1000, 100));
        assert_eq!(s.avatars.dungeon.members.len(), if live { 2 } else { 0 }, "{terraform} {proto}");
        assert_eq!(s.step_dungeon(Input::default(), Duration::ZERO).is_some(), live);
    }
}

#[test]
fn malformed_packets_are_dropped() {
    let mut s = session(25, 227);
    for kind in [9u32, 10] {
        for body in [&[][..], &[1, 2, 3], &[0, 0, 0, 0, 255], &[0, 0, 0, 0, 1, 1]] {
            let mut b = kind.to_le_bytes().to_vec();
            b.extend(body);
            s.receive(&b, Duration::ZERO).unwrap();
        }
    }
    assert!(s.avatars.dungeon.members.is_empty() && s.avatars.dungeon.npcs.is_empty());
    assert_eq!(s.state, State::WorldLoaded);
}

#[test]
fn a_dungeon_moves_everyone_and_sends_inputs() {
    let mut s = session(25, 227);
    s.dungeon_packet(9, &snapshot(1000, 100));
    assert_eq!(s.avatars.dungeon.members[1].name, "Ann");
    s.avatars.dungeon.npcs.insert(5, Npc::new(rat(None), [200., 113.], false));
    s.step_dungeon(Input::default(), Duration::ZERO).unwrap();
    s.clock = Duration::from_millis(100);
    s.dungeon_packet(9, &snapshot(1100, 110));
    drain(&mut s);
    // The server's 1050: half way.
    let input = Input { right: true, ..Input::default() };
    let moves = s.step_dungeon(input, Duration::from_millis(300)).unwrap();
    assert_eq!((moves[&2].position, moves[&2].left, moves[&2].grounded), ([95., 98.], true, true));
    assert!(moves[&1].position[0] >= 32. && !moves[&1].left);
    let sent = drain(&mut s);
    assert_eq!(sent.len(), 4);
    for (i, packet) in sent.iter().enumerate() {
        assert_eq!(packet[..], [11, 0, 0, 0, i as u8, 0, 0, 0, 2, 0, 0, 0]);
    }
    assert_eq!(s.avatars.messages.extra_text(), "1 Monster Remaining");
}

#[test]
fn calls_fill_the_panels() {
    let mut s = session(25, 227);
    let text = |t: &str| Variant::String(t.as_bytes().to_vec());
    let mut run = |name: &str, args: &[Variant]| {
        s.callback_for(-1, call(name, args)).unwrap();
        (s.avatars.dungeon.souls, s.avatars.dungeon.bosses)
    };
    assert_eq!(run("OnSetDungeonSouls", &[Variant::Int(10)]), (10, 0));
    assert_eq!(run("OnModDungeonSouls", &[Variant::Int(-3)]), (7, 0));
    assert_eq!(run("OnSetDungeonWorldInfo", &[Variant::Int(2)]), (7, 2));
    assert_eq!(run("OnSetDungeonSouls", &[Variant::Int(i32::MAX)]), (i32::MAX, 2));
    assert_eq!(run("OnModDungeonSouls", &[Variant::Int(9)]), (i32::MAX, 2));
    // A wrong type counts as nothing.
    assert_eq!(run("OnSetDungeonSouls", &[text("x")]), (0, 2));
    run("OnSetDungeonXMLIndexes", &[text("Rat|Bat"), text("Fx"), text("Bolt")]);
    run("OnSetNpcXMLIndexes", &[text("Cat")]);
    run("OnSetDungeonXMLIndexes", &[Variant::Int(1)]);
    let names = &s.avatars.dungeon.names;
    assert_eq!((names.name(NPCS, 1), names.name(NPCS, 2), names.name(2, 1)), (Some("Cat"), Some("Bat"), Some("Bolt")));
    // They came before the map: entering the world keeps them.
    s.reset_for_world_entry();
    assert_eq!((s.avatars.dungeon.bosses, s.avatars.dungeon.names.name(NPCS, 1)), (2, Some("Cat")));
}

#[test]
fn an_empty_hand_punches_monsters_and_not_tiles() {
    let mut s = session(25, 227);
    assert!(!s.dungeon_punch(None), "nothing to kill");
    s.avatars.dungeon.npcs.insert(5, Npc::new(rat(None), [200., 113.], false));
    assert!(s.dungeon_punch(Some([0., 113.])));
    assert!(s.avatars.local().unwrap().facing_left);
    assert!(s.punch_button().unwrap());
    assert!(drain(&mut s).is_empty());
    s.avatars.local_mut().unwrap().clothing[5] = 1;
    assert!(!s.dungeon_punch(None), "the hand item is used as anywhere");
    let mut s = session(0, 227);
    s.avatars.dungeon.npcs.insert(5, Npc::new(rat(None), [200., 113.], false));
    assert!(!s.dungeon_punch(None));
}

#[test]
fn pressed_panels_answer() {
    use crate::dungeon_view::Click;
    let mut s = session(25, 227);
    s.dungeon_click(Click::Players);
    assert!(!s.avatars.dungeon.expanded, "nobody else is there");
    s.dungeon_packet(9, &snapshot(1000, 100));
    s.dungeon_click(Click::Players);
    assert!(s.avatars.dungeon.expanded);
    s.dungeon_click(Click::Players);
    assert!(!s.avatars.dungeon.expanded);
    drain(&mut s);
    s.dungeon_click(Click::Backpack);
    s.party_click(7);
    assert_eq!(drain(&mut s), [
        wire::text_packet(2, "action|dungeonBackpackClicked\n"),
        wire::text_packet(2, "action|pveprofile\n|growid|7\n"),
    ]);
    // Neither works behind a dialog or outside a dungeon.
    let text = Variant::String(b"Ada\nTEST\nhello".to_vec());
    s.callback_for(-1, call("OnSDBroadcast", &[text, Variant::UInt(5)])).unwrap();
    assert!(s.dialog.is_some());
    // An opening dialog reports itself with the player's icon, and nothing else.
    let opened = drain(&mut s);
    assert_eq!(opened, [super::chat::icon_state_packet(1, 2)]);
    s.party_click(7);
    s.options.server_proto = 1;
    s.dungeon_click(Click::Backpack);
    assert!(drain(&mut s).is_empty());
}

#[test]
fn the_start_window_opens_from_its_route_and_answers() {
    let mut s = session(25, 227);
    drain(&mut s);
    let route = Variant::String(b"show_dungeon_start_ui".to_vec());
    let json = br#"{"Challenges":[{"Id":4,"IsChallenge":true}]}"#;
    let open = call("OnDialogRequestRML", &[route, Variant::String(json.to_vec())]);
    s.callback_for(-1, open.clone()).unwrap();
    assert!(s.avatars.dungeon.start.is_open() && s.dialog_open());
    assert!(drain(&mut s).is_empty(), "opening sends nothing");
    s.callback_for(-1, call("OnDungeonChallengeActivate", &[Variant::Int(4)])).unwrap();
    use crate::dungeon_start::Click;
    s.dungeon_start_event(|window| window.click(Click::Challenge(0)));
    let text = b"action|giveupdungeonchallenge\n|chalid|4\n";
    assert!(drain(&mut s)[0].windows(text.len()).any(|part| part == text));
    s.dungeon_start_event(|window| window.click(Click::Start));
    let text = b"action|startdungeonbtn\n";
    assert!(drain(&mut s)[0].windows(text.len()).any(|part| part == text));
    assert!(!s.dialog_open());

    // Malformed data still opens it, but not over another window.
    s.callback_for(-1, call("OnDialogRequestRML", &[open[1].clone().unwrap(), Variant::Int(1)])).unwrap();
    assert!(s.avatars.dungeon.start.is_open());
    s.dungeon_start_event(|window| window.click(Click::Close));
    s.storage.open(b"show_world_lock_storage");
    s.callback_for(-1, open).unwrap();
    assert!(!s.avatars.dungeon.start.is_open());
}
