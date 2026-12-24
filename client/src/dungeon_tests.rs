use super::*;
use crate::npc_renderers::tests::rat;

fn ms(value: u64) -> Duration {
    Duration::from_millis(value)
}
fn object(net_id: u8, x: u16) -> ObjectState {
    ObjectState { net_id, left: false, at: [x, 100], state: 1, health: 255 }
}
fn snapshot(time: u32, x: u16) -> Snapshot {
    Snapshot { time, objects: vec![object(5, x)], players: vec![] }
}
/// A dungeon whose server shows 750 at the start.
fn started() -> Dungeon {
    let mut dungeon = Dungeon::default();
    dungeon.receive_snapshot(Snapshot { time: 1000, ..Snapshot::default() }, ms(0), None, |_| None);
    dungeon
}
fn scene<'a>(world: &'a World, items: &'a crate::items::ItemDatabase) -> Scene<'a> {
    Scene {
        world,
        items,
        user_id: None,
        size: [20., 30.],
        pace: [250., 1000.],
        clothes: [0; 9],
        ghost: false,
        slow_fall: false,
    }
}
fn local(scene: Scene) -> Local {
    Local { net_id: 1, position: [32., 98.], keys: Keys::default(), frozen: false, facing_left: false, scene }
}

#[test]
fn a_snapshot_is_read_and_a_cut_one_refused() {
    let mut b = 77u32.to_le_bytes().to_vec();
    b.extend([1, 5, 1, 0x2c, 1, 100, 0, 3, 128]);
    b.extend([1, 2, 255, 3, 51]);
    b.extend(9u32.to_le_bytes());
    b.extend(0x30u32.to_le_bytes());
    b.extend([7, 0, 10, 0, 20, 0]);
    b.extend((-5i16).to_le_bytes());
    b.extend([6, 0, 255, 2]);
    let read = Snapshot::read(&b).unwrap();
    assert_eq!(read.time, 77);
    assert_eq!(read.objects, [ObjectState { net_id: 5, left: true, at: [300, 100], state: 3, health: 128 }]);
    assert_eq!(read.players, [PlayerState {
        net_id: 2,
        health: 255,
        lives: 3,
        cooldown: 51,
        input: 9,
        flags: 0x30,
        map_index: 7,
        at: [10, 20],
        velocity: [-5, 6],
        jump: 255,
        jumps: 2,
    }]);
    for cut in 0..b.len() {
        assert!(Snapshot::read(&b[..cut]).is_err(), "{cut}");
    }
    let mut many = vec![0; 4000];
    many[4] = 101;
    assert!(Snapshot::read(&many).is_err());
}

#[test]
fn events_are_read_and_cut_ones_refused() {
    let mut b = 5u32.to_le_bytes().to_vec();
    b.extend([1, 8, 2, 1, 0, 2, 0, 3, 0, 4, 0, 1, 9]);
    b.extend([1, 6, 255, 3, 1, 10, 0, 20, 0]);
    b.extend([2, 6, 7]);
    b.extend([1, 1, 2, 3]);
    // Six bytes: 140abb0b0 reads the place from the third on; the second is padding.
    b.extend([1, 1, 0xcc, 30, 0, 40, 0]);
    b.extend([1, 6, 0, 1, 0, 2, 0, 4, 5]);
    let read = Events::read(&b).unwrap();
    assert_eq!(read, Events {
        time: 5,
        shots: vec![Shot { seed: 8, kind: 2, from: [1, 2], to: [3, 4], left: true, parent: 9 }],
        added: vec![NewObject { net_id: 6, parent: 255, kind: 3, left: true, at: [10, 20] }],
        deleted: vec![6, 7],
        abilities: vec![NewAbility { net_id: 1, kind: 2, level: 3 }],
        moved: vec![(1, [30, 40])],
        fixed: vec![ObjectState { net_id: 6, left: false, at: [1, 2], state: 4, health: 5 }],
    });
    for cut in 0..b.len() {
        assert!(Events::read(&b[..cut]).is_err(), "{cut}");
    }
}

#[test]
fn the_client_writes_inputs_and_shots() {
    let keys = Keys { right: true, jump: true, ..Keys::default() };
    assert_eq!(input_packet(3, keys), [11, 0, 0, 0, 3, 0, 0, 0, 6, 0, 0, 0]);
    let shot = Shot { seed: 8, kind: 2, from: [1, 2], to: [3, 300], left: false, parent: 9 };
    assert_eq!(shots_packet(5, &[shot]), [10, 0, 0, 0, 5, 0, 0, 0, 1, 8, 2, 1, 0, 2, 0, 3, 0, 0x2c, 1, 0, 9]);
    assert_eq!(shots_packet(5, &[shot; 300])[8], 100);
}

#[test]
fn numbers_count_from_one_and_later_lists_write_over_earlier_ones() {
    let mut names = Names::default();
    names.set(NPCS, b"Rat|Bat|Cat");
    assert_eq!((names.name(NPCS, 0), names.name(NPCS, 1), names.name(NPCS, 3)), (None, Some("Rat"), Some("Cat")));
    names.set(NPCS, b"Dog");
    assert_eq!((names.name(NPCS, 1), names.name(NPCS, 2)), (Some("Dog"), Some("Bat")));
    assert_eq!((names.number(NPCS, "Cat"), names.number(NPCS, "no such file")), (Some(3), None));
    names.set(EFFECTS, "|".repeat(100_000).as_bytes());
    assert_eq!(names.0[EFFECTS].len(), MAX_NAMES);
}

#[test]
fn places_slide_between_two_snapshots() {
    let mut line = Timeline::default();
    assert!(line.add(snapshot(1000, 100)) && line.add(snapshot(1100, 200)));
    assert!(!line.add(snapshot(1050, 0)), "older than the newest");
    // The second part of the same moment.
    assert!(line.add(Snapshot { time: 1100, objects: vec![object(6, 9)], players: vec![] }));
    let (shown, passed) = line.at(1050).unwrap();
    assert_eq!((shown.objects[0].at, shown.objects.len(), passed), ([150, 100], 1, true));
    let (shown, passed) = line.at(1060).unwrap();
    assert_eq!((shown.objects[0].at, passed), ([160, 100], false));
    for i in 0..50 {
        line.add(snapshot(2000 + i, 0));
    }
    assert_eq!(line.waiting.len(), MAX_SNAPSHOTS);
}

#[test]
fn deaths_and_states_reach_the_npcs() {
    let mut dungeon = started();
    dungeon.npcs.insert(5, Npc::new(rat(None), [0.; 2], false));
    dungeon.npcs.insert(6, Npc::new(rat(None), [7., 8.], false));
    assert_eq!(dungeon.text(), "2 Monsters Remaining");
    let state = ObjectState { net_id: 5, left: true, at: [50, 60], state: 0, health: 51 };
    let unknown = ObjectState { net_id: 99, ..state };
    let events = Events { time: 800, deleted: vec![6, 42], fixed: vec![state, unknown], ..Events::default() };
    dungeon.receive_events(events);
    // Not before the server's time.
    assert!(dungeon.update(ms(10), None).deaths.is_empty());
    let frame = dungeon.update(ms(50), None);
    assert_eq!(frame.deaths, [([7., 8.], 4)]);
    let npc = &dungeon.npcs[&5];
    assert_eq!((npc.at, npc.left, npc.state), ([50., 60.], true, 0));
    assert!((npc.health - 0.2).abs() < 1e-6);
    assert_eq!((dungeon.npcs.len(), dungeon.text().as_str()), (1, "1 Monster Remaining"));
}

#[test]
fn a_boss_shows_its_health() {
    let mut dungeon = Dungeon { bosses: 2, ..Dungeon::default() };
    let mut boss = Npc::new(rat(Some("Big Rat")), [0.; 2], false);
    boss.health = 0.5;
    dungeon.npcs.insert(1, boss);
    assert_eq!(dungeon.text(), "Big Rat: `825%``");
    dungeon.bosses = -3;
    assert_eq!(dungeon.text(), "Big Rat: `250%``");
}

#[test]
fn every_step_sends_one_input() {
    let (world, items, _) = crate::avatar::tests::scene();
    let mut dungeon = started();
    let mut own = local(scene(&world, &items));
    assert!(dungeon.update(ms(0), Some(own)).packets.is_empty());
    assert!(!dungeon.update(ms(20), Some(own)).stepped);
    let frame = dungeon.update(ms(40), Some(own));
    assert_eq!(frame.packets, [(input_packet(0, Keys::default()), false)]);
    // A long frame catches up on four steps only.
    assert_eq!(dungeon.update(ms(5000), Some(own)).packets.len(), 4);
    own.frozen = true;
    assert!(dungeon.update(ms(5100), Some(own)).packets.is_empty());
    // Turned by a punch: the key that turns the body is sent.
    (own.frozen, own.facing_left) = (false, true);
    let frame = dungeon.update(ms(5133), Some(own));
    assert_eq!(frame.packets[0].0[8], 1);
}

#[test]
fn the_server_corrects_only_real_differences() {
    let (world, items, _) = crate::avatar::tests::scene();
    let own = local(scene(&world, &items));
    for (x, expected) in [(43, 42.), (142, 142.)] {
        let mut dungeon = started();
        dungeon.update(ms(0), Some(own));
        dungeon.update(ms(66), Some(own));
        assert_eq!(dungeon.inputs.len(), 2);
        let state = PlayerState { net_id: 1, at: [x, 113], flags: 0x20, lives: 2, ..PlayerState::default() };
        let other = PlayerState { net_id: 9, ..state };
        let new = Snapshot { time: 1100, objects: vec![], players: vec![state, other] };
        let name = |id| (id == 1).then(|| "Probe".to_owned());
        dungeon.receive_snapshot(new, ms(70), Some((1, own.scene)), name);
        assert_eq!(dungeon.local.as_ref().unwrap().at, [expected, 113.]);
        // Players without an avatar are not listed.
        assert_eq!(dungeon.members.len(), 1);
        assert!(dungeon.members[0].local && dungeon.members[0].lives == 2);
    }
}

#[test]
fn a_punch_fires_what_the_player_learned() {
    let xml = |name: &str| {
        format!(
            "<Buff Name=\"{name}\" Type=\"FireProjectile\"><Set name=\"timeoutMilliseconds\">500</Set>\
             <Set name=\"particleType\">\"Fx|Gx\"</Set><Set name=\"abilitySlot\">\"Weapon\"</Set></Buff>"
        )
    };
    let kinds = crate::dungeon_view::read_abilities(&format!("<Buffs>{}{}</Buffs>", xml("A"), xml("B"))).unwrap();
    let mut dungeon = started();
    dungeon.names.set(EFFECTS, b"Fx|Gx");
    dungeon.learn(&kinds, "A", 2);
    dungeon.learn(&kinds, "unknown", 1);
    let way = [[100., 100.], [50., 100.]];
    dungeon.fire(&kinds, 1, way, 7, ms(1000));
    assert_eq!(dungeon.shots, [Shot { seed: 7, kind: 2, from: [91, 102], to: [50, 100], left: false, parent: 1 }]);
    // The hand rests 200 ms and the ability 500.
    dungeon.fire(&kinds, 1, way, 7, ms(1100));
    dungeon.fire(&kinds, 1, way, 7, ms(1300));
    assert_eq!(dungeon.shots.len(), 1);
    dungeon.fire(&kinds, 1, way, 7, ms(1600));
    assert_eq!(dungeon.shots.len(), 2);
    let frame = dungeon.update(ms(1600), None);
    assert_eq!((frame.packets.len(), frame.packets[0].0[0], frame.packets[0].0[8], frame.packets[0].1), (1, 10, 2, true));
    assert!(dungeon.update(ms(1601), None).packets.is_empty());
    // One slot holds one ability.
    dungeon.learn(&kinds, "B", 1);
    assert_eq!(dungeon.abilities, [("B".to_owned(), 1)]);
}

#[test]
fn a_new_world_keeps_what_the_server_said_before_it() {
    let mut dungeon = started();
    dungeon.names.set(NPCS, b"Rat");
    (dungeon.souls, dungeon.bosses) = (5, 2);
    dungeon.npcs.insert(5, Npc::new(rat(None), [0.; 2], false));
    let next = dungeon.carry();
    assert_eq!((next.souls, next.bosses, next.names.name(NPCS, 1)), (5, 2, Some("Rat")));
    assert!(next.npcs.is_empty() && next.clock.is_none());
}

#[test]
fn shots_from_the_server_are_not_sent_back() {
    let mut dungeon = started();
    dungeon.names.set(EFFECTS, b"no such file");
    let shot = Shot { seed: 0, kind: 1, from: [1, 2], to: [3, 4], left: false, parent: 1 };
    let unknown = Shot { kind: 200, parent: 7, ..shot };
    dungeon.receive_events(Events { time: 700, shots: vec![shot, unknown], ..Events::default() });
    let frame = dungeon.update(ms(20), None);
    assert!(frame.packets.is_empty());
}
