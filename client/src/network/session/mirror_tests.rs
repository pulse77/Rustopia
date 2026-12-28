use super::*;
use crate::avatar::Input;

/// A 20x10 world of air over a solid floor in row 8, with us (1) and another player (2).
fn session(ours: f32, theirs: f32) -> Session {
    let (mut world, items, _) = crate::avatar::tests::scene();
    let empty = crate::world::Tile { foreground: 0, ..world.tiles[0].clone() };
    (world.width, world.height) = (20, 10);
    world.tiles = vec![empty; 200];
    for x in 0..20 {
        world.tiles[8 * 20 + x].foreground = 1;
    }
    let mut s = Session::new("Probe").unwrap();
    s.profile = ProtocolVersion::Modern562;
    s.state = State::WorldLoaded;
    s.deadline = None;
    s.world = Some(world);
    s.items = Some(Arc::new(items));
    for (id, kind, x) in [(1, "local", ours), (2, "remote", theirs)] {
        super::super::player_tests::rpc(&mut s, -1, -1, "OnSpawn", Variant::String(format!(
            "spawn|avatar\nnetID|{id}\nname|Player{id}\ntype|{kind}\ninvis|0\nmstate|0\nsmstate|0\nposXY|{x}|{FLOOR}\ncolrect|0|0|20|30\n"
        ).into_bytes()));
    }
    s
}

/// Where the feet touch the floor.
const FLOOR: f32 = 8. * 32. - 30.;

fn receive(s: &mut Session, position: [f32; 2], velocity: [f32; 2], flags: u32) {
    super::super::player_tests::movement(s, 2, position, velocity, flags);
}

fn frame(s: &mut Session, ms: u64) {
    s.clock = Duration::from_millis(ms);
    s.step_players(Input::default(), 0.016, s.clock).unwrap();
}

fn sent(s: &mut Session) -> Vec<Movement> {
    std::iter::from_fn(|| s.take_outgoing())
        .filter(|b| b.len() == 61 && b[..5] == [4, 0, 0, 0, 0])
        .map(|b| Movement::read(&b[4..]).unwrap())
        .collect()
}

fn following(head: bool) -> Session {
    let mut s = session(64., 96.);
    s.mirror = Some(Mirror::new(2, head));
    frame(&mut s, 1000);
    assert!(s.mirror.as_ref().unwrap().locked);
    s
}

#[test]
fn every_packet_is_repeated_at_once() {
    let mut s = following(false);
    assert_eq!(sent(&mut s).last().unwrap().position, [96., FLOOR]);
    // Two packets in one poll, sooner than the ordinary gap, and no frame in between.
    receive(&mut s, [110., FLOOR - 20.], [250., -300.], 0x80);
    receive(&mut s, [120., FLOOR - 31.], [251.5, -12.25], 0x10);
    let copies = sent(&mut s);
    assert_eq!(copies.len(), 2);
    assert_eq!((copies[0].position, copies[0].velocity, copies[0].flags), ([110., FLOOR - 20.], [250., -300.], 0x80));
    assert_eq!((copies[1].position, copies[1].velocity, copies[1].flags), ([120., FLOOR - 31.], [251.5, -12.25], 0x10));
    // Our own sender stays quiet, and we are drawn where the other player is drawn.
    for i in 1..200 {
        frame(&mut s, 1000 + i * 16);
    }
    assert!(sent(&mut s).is_empty());
    assert_eq!(s.avatars.local().unwrap().position, s.avatars.actors[&2].position);
}

#[test]
fn only_movement_is_copied() {
    let mut s = following(false);
    sent(&mut s);
    // Punch, build, pickup, spring, hurt and the reset mark.
    receive(&mut s, [100., FLOOR], [0.; 2], 0x20 | 0x4 | 0x40 | 0x200 | 0x400 | 0x800 | 0x4000 | 0x8000 | 0x1_0000);
    let copy = sent(&mut s)[0];
    assert_eq!((copy.flags, copy.item, copy.tile), (0x820, 0, [-1; 2]));
    receive(&mut s, [100., FLOOR], [0.; 2], 0x100);
    assert!(sent(&mut s).is_empty(), "a death is not ours");
}

#[test]
fn head_walk_goes_down_under_a_block() {
    let mut s = following(true);
    assert_eq!(sent(&mut s).last().unwrap().position, [96., FLOOR - 32.]);
    // A block over column 5, in the row above the other player's head.
    s.world.as_mut().unwrap().tiles[6 * 20 + 5].foreground = 1;
    for (x, y) in [(110., FLOOR - 32.), (150., FLOOR), (170., FLOOR), (200., FLOOR - 32.)] {
        receive(&mut s, [x, FLOOR], [250., 0.], 0x20);
        assert_eq!(sent(&mut s)[0].position, [x, y]);
    }
    // A block placed over a player who stands still.
    s.world.as_mut().unwrap().tiles[6 * 20 + 6].foreground = 1;
    frame(&mut s, 1300);
    assert_eq!(sent(&mut s)[0].position, [200., FLOOR]);
}

#[test]
fn a_far_or_walled_off_player_is_not_joined() {
    let mut s = session(32., 500.);
    s.mirror = Some(Mirror::new(2, false));
    frame(&mut s, 1000);
    assert!(!s.mirror.as_ref().unwrap().locked);
    let mut s = session(32., 160.);
    for y in 0..8 {
        s.world.as_mut().unwrap().tiles[y * 20 + 3].foreground = 1;
    }
    s.mirror = Some(Mirror::new(2, false));
    frame(&mut s, 1000);
    assert!(!s.mirror.as_ref().unwrap().locked);
    // Someone who goes through a door is left until a route has led there.
    let mut s = following(false);
    sent(&mut s);
    receive(&mut s, [560., FLOOR], [0.; 2], 0x24);
    assert!(sent(&mut s).is_empty());
    assert!(!s.mirror.as_ref().unwrap().locked);
}

#[test]
fn a_server_that_moves_us_back_ends_it() {
    let mut s = following(false);
    for i in 0..3 {
        assert_eq!(s.mirror.as_ref().unwrap().ended, None);
        sent(&mut s);
        super::super::player_tests::rpc(&mut s, 1, -1, "OnSetPos", Variant::Vec2([64., FLOOR]));
        frame(&mut s, 2000 + i * 1300);
        let answer = sent(&mut s);
        assert!(answer.iter().any(|m| m.flags & 4 != 0), "the correction is answered");
        assert!(answer.iter().all(|m| m.position[0] == 64.), "and nothing else is tried yet");
        frame(&mut s, 2000 + i * 1300 + 1100);
    }
    assert!(s.mirror.as_ref().unwrap().ended.is_some());
}

#[test]
fn a_player_who_leaves_ends_it() {
    let mut s = following(false);
    super::super::player_tests::rpc(&mut s, -1, -1, "OnRemove", Variant::String(b"netID|2\n".to_vec()));
    frame(&mut s, 1100);
    assert!(s.mirror.as_ref().unwrap().ended.is_some());
}
