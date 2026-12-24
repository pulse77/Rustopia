use super::*;
use crate::protocol::ProtocolVersion;

const ID: i32 = 5;

fn actors() -> Actors {
    [(7, 400), (8, 500)]
        .map(|(id, x)| {
            let kind = if id == 7 { "local" } else { "remote" };
            let spawn = format!("spawn|avatar\nnetID|{id}\nname|Probe\ntype|{kind}\ninvis|0\nmstate|0\nsmstate|0\nposXY|{x}|290\ncolrect|0|0|20|30\n");
            (id, Player::spawn(spawn.as_bytes()).unwrap())
        })
        .into()
}
fn sides(second: i32) -> Vec<u8> {
    let mut data = Vec::new();
    for (name, net_id, life) in [("One", 7i32, 80i32), ("Other", second, 50)] {
        data.extend((name.len() as u16).to_le_bytes());
        data.extend(name.as_bytes());
        data.extend(net_id.to_le_bytes());
        data.extend([0xaa; 2]);
        data.extend(life.to_le_bytes());
        data.extend(100i32.to_le_bytes());
    }
    data
}
fn started(actors: &Actors) -> CardBattles {
    let mut battles = CardBattles::default();
    let e = Event { battle: ID, ..Event::default() };
    battles.event(e, &sides(8), actors, None).unwrap();
    battles
}
fn send(battles: &mut CardBattles, actors: &Actors, event: u8, [a, b, c, d]: [i32; 4]) -> Reply {
    let e = Event { event, a, b, c, d, battle: ID };
    battles.event(e, &[], actors, Some(7)).unwrap()
}
fn kinds(reply: &Reply) -> Vec<i32> {
    reply.emitters.iter().map(|e| e.kind).collect()
}

#[test]
fn start_reads_both_sides_and_plays_music_only_for_a_fighter() {
    let actors = actors();
    let e = Event { battle: ID, ..Event::default() };
    let mut battles = CardBattles::default();
    let reply = battles.event(e, &sides(8), &actors, Some(7)).unwrap();
    assert_eq!(reply.sounds, [(GONG, actors[&7].center_point())]);
    assert_eq!(reply.music, Some(Some(MUSIC)));
    let [one, two] = &battles.list[0].sides;
    assert_eq!((one.net_id, one.life, one.max, one.on), (7, 80, 100, true));
    assert_eq!((two.net_id, two.life, two.max, two.on), (8, 50, 100, true));
    assert!(battles.contains(7) && battles.contains(8) && !battles.contains(9));

    let reply = CardBattles::default().event(e, &sides(8), &actors, Some(9)).unwrap();
    assert!(reply.sounds.is_empty() && reply.music.is_none());
}

#[test]
fn start_needs_data_and_both_avatars() {
    let actors = actors();
    let e = Event { battle: ID, ..Event::default() };
    let mut battles = CardBattles::default();
    assert_eq!(battles.event(e, &[], &actors, Some(7)).unwrap(), Reply::default());
    battles.event(e, &sides(99), &actors, Some(7)).unwrap();
    assert!(battles.list.is_empty());
    let data = sides(8);
    for end in 1..data.len() {
        assert!(battles.event(e, &data[..end], &actors, Some(7)).is_err(), "{end}");
    }
    assert!(battles.list.is_empty());
    // Starting the same battle again does not add a second one.
    battles.event(e, &data, &actors, None).unwrap();
    battles.event(e, &data, &actors, None).unwrap();
    assert_eq!(battles.list.len(), 1);
}

#[test]
fn actions_wait_half_a_second_and_come_in_pairs() {
    let actors = actors();
    let mut battles = started(&actors);
    send(&mut battles, &actors, 1, [0, 1, 60, 20]);
    send(&mut battles, &actors, 2, [0, 0, 2292, 1]);
    send(&mut battles, &actors, 2, [1, 0, 2294, 0]);
    // Exactly half a second is not enough.
    assert_eq!(battles.update(0.5, &actors, None), Reply::default());
    assert_eq!(battles.list[0].sides[0].life, 80);
    let reply = battles.update(0.01, &actors, None);
    assert_eq!(kinds(&reply), [0x16a, 0x169, 0x170, 0x168]);
    let [x, y] = actors[&8].center_point();
    assert_eq!(reply.emitters[1], Emitter { kind: 0x169, at: [x, y - 80.], item: Some(2294) });
    assert_eq!(battles.list[0].sides[0].life, 60);
    // The third action of side 0 waits again.
    assert!(battles.update(0.3, &actors, None).emitters.is_empty());
    assert_eq!(kinds(&battles.update(0.3, &actors, None)), [0x169, 0x161]);
}

#[test]
fn an_element_without_damage_keeps_the_life() {
    let actors = actors();
    for (element, kind) in [(0, 0x16d), (1, 0x16a), (2, 0x16c), (3, 0x16e), (4, 0x16b)] {
        let mut battles = started(&actors);
        send(&mut battles, &actors, 1, [1, element, 10, 0]);
        assert_eq!(kinds(&battles.update(1., &actors, None)), [kind]);
        assert_eq!(battles.list[0].sides[1].life, 50);
    }
    let mut battles = started(&actors);
    send(&mut battles, &actors, 1, [1, 5, 10, 0]);
    assert!(battles.update(1., &actors, None).emitters.is_empty());
}

#[test]
fn healing_stops_at_full_life() {
    let actors = actors();
    let mut battles = started(&actors);
    send(&mut battles, &actors, 3, [0, 0, 500, 0]);
    assert_eq!(kinds(&battles.update(1., &actors, None)), [0x163, 0x162]);
    assert_eq!(battles.list[0].sides[0].life, 100);
}

#[test]
fn buffs_need_a_type_and_a_duration() {
    let actors = actors();
    let mut battles = started(&actors);
    let records = [[3, 1, 2], [0, 1, 2], [4, 0, 2], [5, 1, 0], [6, 1, 1]];
    let data: Vec<u8> = records.iter().flatten().flat_map(|v: &i32| v.to_le_bytes()).collect();
    // The count leaves out the last record.
    let e = Event { event: 4, a: 0, c: 4, battle: ID, ..Event::default() };
    battles.event(e, &data, &actors, None).unwrap();
    assert_eq!(battles.list[0].sides[0].queue.len(), 3);
    assert_eq!(kinds(&battles.update(1., &actors, None)), [0x164, 0x165]);
    assert!(battles.update(1., &actors, None).emitters.is_empty());
    // A count without records queues nothing.
    battles.event(e, &[], &actors, None).unwrap();
    battles.event(Event { c: -1, ..e }, &data, &actors, None).unwrap();
    assert!(battles.list[0].sides[0].queue.is_empty());
}

#[test]
fn actions_of_a_missing_avatar_are_dropped() {
    let mut actors = actors();
    let mut battles = started(&actors);
    send(&mut battles, &actors, 1, [1, 0, 10, 40]);
    actors.remove(&8);
    assert_eq!(battles.update(1., &actors, None), Reply::default());
    let side = &battles.list[0].sides[1];
    assert_eq!((side.life, side.queue.len()), (50, 0));
}

#[test]
fn a_finished_battle_ends_after_its_last_action() {
    let actors = actors();
    let mut battles = started(&actors);
    send(&mut battles, &actors, 1, [1, 0, 0, 50]);
    send(&mut battles, &actors, 5, [0; 4]);
    assert!(battles.update(0.1, &actors, Some(7)).music.is_none());
    assert_eq!(kinds(&battles.update(0.5, &actors, Some(7))), [0x16d, 0x168]);
    assert!(battles.contains(7));
    assert_eq!(battles.update(0.01, &actors, Some(7)).music, Some(None));
    assert!(!battles.contains(7));

    let mut battles = started(&actors);
    send(&mut battles, &actors, 5, [0; 4]);
    assert!(battles.update(0.01, &actors, Some(9)).music.is_none());
    assert!(battles.list.is_empty());
}

#[test]
fn unknown_sides_battles_and_events_are_ignored() {
    let actors = actors();
    let mut battles = started(&actors);
    for (event, side) in [(1, 2), (2, -1), (3, i32::MAX), (6, 2), (7, 0), (98, 0)] {
        assert_eq!(send(&mut battles, &actors, event, [side, 0, 1, 1]), Reply::default());
    }
    let e = Event { event: 5, battle: ID + 1, ..Event::default() };
    battles.event(e, &[], &actors, None).unwrap();
    assert!(!battles.list[0].finishing);
    assert!(battles.list[0].sides.iter().all(|side| side.on && side.queue.is_empty()));
}

#[test]
fn a_changed_battle_pet_is_shown_over_its_owner() {
    let actors = actors();
    let mut battles = CardBattles::default();
    let reply = send(&mut battles, &actors, 99, [8, 0, 16460, 1]);
    let [x, y] = actors[&8].center_point();
    assert_eq!(reply.battle_pet, Some((8, 16460)));
    assert_eq!(kinds(&reply), [0x169, 0x161]);
    assert!(reply.emitters.iter().all(|e| e.at == [x, y - 48.]));
    assert_eq!(kinds(&send(&mut battles, &actors, 99, [8, 0, 16460, 0])), [0x169, 0x170]);
    assert_eq!(send(&mut battles, &actors, 99, [9, 0, 16460, 1]), Reply::default());
}

#[test]
fn health_bars_follow_the_fighters() {
    let b = bar(1024., 2., [300., 400.]);
    assert_eq!((b.x, b.w, b.h), (249., 102., 10.));
    assert!((b.y - (400. - 71. * 2. * 0.9)).abs() < 0.001);

    let actors = actors();
    let mut battles = started(&actors);
    let camera = Camera { origin: [0.; 2], zoom: 1. };
    let draw = |battles: &CardBattles| {
        let mut c = Canvas::new(1024, 768);
        battles.draw_health_bars(&mut c, &camera, &actors);
        c
    };
    let pixel = |c: &Canvas, side: i32, part: f32| {
        let b = bar(1024., 1., camera.project(actors[&side].center_point()));
        let [x, y] = [b.x + b.w * part, b.y + b.h * 0.5].map(|v| v as usize);
        let i = (y * c.width as usize + x) * 4;
        [c.pixels[i], c.pixels[i + 1], c.pixels[i + 2]]
    };
    let empty = pixel(&Canvas::new(1024, 768), 8, 0.4);
    let c = draw(&battles);
    assert_eq!(pixel(&c, 8, 0.4), [0, 255, 0]);
    assert_eq!(pixel(&c, 8, 0.6), [0, 0, 0]);
    // Event 6 hides one bar.
    send(&mut battles, &actors, 6, [1, 0, 0, 0]);
    let c = draw(&battles);
    assert_eq!(pixel(&c, 8, 0.4), empty);
    assert_eq!(pixel(&c, 7, 0.4), [0, 255, 0]);
}

const DIALOG: &str = "add_smalltext|Your turn|left|\nadd_clock|Wait|small|left|\nadd_button|card_1|Card|noflags|0|0|\nadd_button|passturn_5|Do nothing|noflags|0|0|\nembed_data|action|0\nembed_data|battle|5\nend_dialog|card_battle|||\n";

fn parse(bytes: &[u8]) -> Result<Dialog, String> {
    Dialog::parse_for_profile(bytes, ProtocolVersion::Modern562)
}
fn open(payload: &str) -> (Dialog, Option<Countdown>) {
    Countdown::open(payload.as_bytes(), Duration::from_secs(100), parse).unwrap()
}
fn clock(dialog: &Dialog, countdown: &Countdown) -> String {
    match &dialog.records[countdown.clock] {
        Record::SmallText { text, .. } => text.clone(),
        other => panic!("{other:?}"),
    }
}

#[test]
fn the_clock_counts_down_and_passes_the_turn_once() {
    let (mut dialog, countdown) = open(DIALOG);
    let mut countdown = countdown.unwrap();
    assert_eq!(clock(&dialog, &countdown), "20");
    let mut at = |ms: u64, dialog: &mut Dialog| {
        let tick = countdown.update(Duration::from_millis(100_000 + ms), dialog);
        (clock(dialog, &countdown), tick)
    };
    assert_eq!(at(999, &mut dialog), ("20".into(), Tick::default()));
    assert_eq!(at(1000, &mut dialog), ("19".into(), Tick { redraw: true, press: None }));
    assert_eq!(at(19_999, &mut dialog), ("1".into(), Tick { redraw: true, press: None }));
    let (text, tick) = at(20_000, &mut dialog);
    assert_eq!((text.as_str(), tick.redraw), ("0", true));
    let reply = dialog.button_response(tick.press.unwrap()).unwrap();
    assert!(reply.contains("dialog_name|card_battle\naction|0|\nbattle|5|\n"), "{reply}");
    assert!(reply.contains("buttonClicked|passturn_5\n"), "{reply}");
    assert_eq!(at(30_000, &mut dialog).1, Tick::default());
}

#[test]
fn only_a_turn_dialog_gets_a_clock() {
    for (from, to) in [
        ("action|0", "action|1"),
        ("embed_data|action|0\n", ""),
        ("embed_data|action|0\nembed_data|battle|5", "embed_data|battle|5\nembed_data|action|0"),
        ("passturn_5", "other"),
        ("add_clock|Wait|small|left|\n", ""),
    ] {
        let payload = DIALOG.replace(from, to);
        assert_ne!(payload, DIALOG);
        let (dialog, countdown) = open(&payload);
        assert!(countdown.is_none(), "{to}");
        // The dialog is the ordinary one, clock text included.
        assert_eq!(dialog.records, parse(payload.as_bytes()).unwrap().records);
    }
    assert!(open(&DIALOG.replace("action|0", "action|x")).1.is_some());
}

#[test]
fn a_card_shows_its_own_cell() {
    let (_, mut items, _) = crate::avatar::tests::scene();
    (items.records[1].texture_x, items.records[1].texture_y) = (3, 7);
    let card = |item| Emitter { kind: 0x169, at: [0.; 2], item };
    assert_eq!(card(Some(1)).cell(&items), Some([3, 7]));
    for item in [None, Some(-1), Some(99_999)] {
        assert_eq!(card(item).cell(&items), None);
    }
}
