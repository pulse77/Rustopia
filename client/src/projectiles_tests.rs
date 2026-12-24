use super::*;
use crate::npcs::{Fields, NpcList};

fn event(event: u8, kind: u8, pos: [f32; 2], dest: [f32; 2], [a, b]: [i32; 2], speed: f32) -> Event {
    Event { event, npc: Fields { kind, id: 1, pos, dest, a, b, speed } }
}
fn list(first: Event) -> (NpcList, Particles) {
    let (mut l, mut p) = (NpcList::default(), Particles::default());
    l.receive(first, &mut p, |_| false);
    (l, p)
}
fn near(a: [f32; 2], b: [f32; 2]) -> bool {
    distance(a, b) < 0.01
}
fn avatar_at(center: [f32; 2]) -> Victim {
    Victim { center, position: [center[0] - 10., center[1] - 15.], size: [20., 30.], vulnerable: true }
}

#[test]
fn a_feather_flies_curves_and_ends_by_itself() {
    // The target's x is the lifetime: 0.35 seconds at 100 px/s, heading right.
    let (mut l, mut p) = list(event(2, FEATHER, [0., 50.], [0.35, 0.], [0, 100], 0.));
    for _ in 0..3 {
        assert!(l.tick(0.1, None, &mut p).is_empty());
    }
    assert!(near(l.0[0].pos, [30., 50.]));
    // One trail emitter for each update, at the feather.
    assert_eq!(l.1.iter().map(|e| e.kind).collect::<Vec<_>>(), [TRAIL; 3]);
    assert!(near(l.1[2].at, [30., 50.]));
    l.tick(0.1, None, &mut p);
    assert!(l.0.is_empty());
    assert_eq!(l.1.len(), 3, "nothing is left behind");
    // The first integer turns it 45 degrees a second either way.
    for (turn, angle) in [(1, 94.5), (-1, 85.5)] {
        let (mut l, mut p) = list(event(2, FEATHER, [0.; 2], [9., 0.], [turn, 100], 90.));
        l.tick(0.1, None, &mut p);
        assert!(near(l.0[0].pos, [0., 10.]));
        assert!((l.0[0].speed - angle).abs() < 0.01);
    }
}

#[test]
fn a_feather_touches_nobody_and_takes_no_punch() {
    let at = [100., 100.];
    let (mut l, mut p) = list(event(2, FEATHER, at, [9., 0.], [0, 0], 0.));
    assert!(l.tick(0.1, Some(avatar_at(at)), &mut p).is_empty());
    assert!(l.punch(at, [at, at], [6086, 3714], 0).is_none());
    // Only event 2 sets a feather's fields.
    let before = l.0.clone();
    for kind in [3, 6, 9, 10, 11] {
        l.receive(event(kind, 0, [1.; 2], [2.; 2], [3, 4], 5.), &mut p, |_| false);
    }
    assert_eq!(l.0, before);
}

#[test]
fn hostile_numbers_stay_finite_and_bounded() {
    for (a, b) in [(i32::MAX, i32::MAX), (i32::MIN, i32::MIN)] {
        let (mut l, mut p) = list(event(2, FEATHER, [9e6; 2], [9e6, 0.], [a, b], 9e6));
        for _ in 0..1000 {
            l.tick(1., None, &mut p);
        }
        let n = &l.0[0];
        assert!(n.pos.iter().all(|v| v.is_finite()) && n.speed.abs() < 360.);
        // The session was not there to take them.
        assert_eq!(l.1.len(), WAITING);
    }
    let (mut l, mut p) = list(event(2, FEATHER, [0.; 2], [-5., 0.], [0, 0], 0.));
    l.tick(0.01, None, &mut p);
    assert!(l.0.is_empty());
}

#[test]
fn the_boss_walks_faces_its_target_and_flinches() {
    let (mut l, mut p) = list(event(2, TURKEY_BOSS, [100., 0.], [0., 0.], [0, 2], 50.));
    l.tick(0.5, None, &mut p);
    assert!(near(l.0[0].pos, [75., 0.]) && l.0[0].facing_left);
    // A hit close by eases it a quarter of the way and keeps its pose.
    l.receive(event(9, 0, [95., 0.], [95., 0.], [7, 7], 0.), &mut p, |_| false);
    assert!(near(l.0[0].pos, [80., 0.]));
    assert_eq!((l.0[0].a, l.0[0].b, l.0[0].hurt), (0, 2, 0.5));
    assert_eq!(l.1, [Emit::new(FEATHERS, [75., 0.])]);
    assert_eq!(boss_look(&l.0[0], 100).unwrap().1, [235, 52, 52, 255]);
    assert_eq!(boss_look(&l.0[0], 200).unwrap().1, [235, 255, 255, 255]);
    l.tick(0.6, None, &mut p);
    assert_eq!(boss_look(&l.0[0], 100), Some(([5, 0], [255; 4])));
    // One further away moves it there at once.
    l.receive(event(9, 0, [500., 0.], [500., 0.], [0, 0], 0.), &mut p, |_| false);
    assert_eq!(l.0[0].pos, [500., 0.]);
    // Event 3 and the attack, event 10, set everything.
    for (kind, pose) in [(3, 1), (10, 3)] {
        l.receive(event(kind, 0, [9., 9.], [8., 8.], [4, pose], 6.), &mut p, |_| false);
        let n = &l.0[0];
        assert_eq!((n.pos, n.dest, n.a, n.b, n.speed), ([9., 9.], [8., 8.], 4, pose, 6.));
    }
}

#[test]
fn the_boss_takes_any_punch_in_reach_and_dies_with_feathers() {
    let at = [100., 100.];
    let (mut l, mut p) = list(event(2, TURKEY_BOSS, at, at, [0, 0], 0.));
    let packet = l.punch([150., 100.], [at, [90., 105.]], [0, 0], 0).unwrap();
    assert_eq!(packet[4..8], [34, 0, 1, 8]);
    let float = |o: usize| f32::from_le_bytes(packet[o..o + 4].try_into().unwrap());
    assert_eq!([28, 32, 36, 40].map(float), [150., 100., 90., 105.]);
    assert!(l.punch([170., 100.], [at, at], [0, 0], 0).is_none());
    // Standing in the boss does nothing by itself.
    assert!(l.tick(0.1, Some(avatar_at(at)), &mut p).is_empty());
    l.receive(event(7, 0, [5., 6.], at, [0, 0], 0.), &mut p, |_| false);
    assert!(l.0.is_empty());
    assert_eq!(l.1, [Emit { angle: 5., ..Emit::new(FEATHERS, [5., 6.]) }]);
    assert!(p.sounds.contains(&("audio/cumbia_horns.wav", [5., 6.])));
}

#[test]
fn the_beach_enemy_swarms_and_bumps_only_while_armed() {
    let at = [100., 100.];
    let (mut l, mut p) = list(event(2, BEACH_ENEMY, at, [200., 100.], [0, 0], 100.));
    assert_eq!(l.0[0].puffs.len(), 10);
    for puff in &l.0[0].puffs {
        assert!(puff.offset.iter().all(|v| v.abs() <= 10.) && (1. ..=1.2).contains(&puff.scale));
        assert!(puff.velocity.iter().all(|v| v.abs() <= 50.));
    }
    assert!(l.tick(0.1, Some(avatar_at(at)), &mut p).is_empty());
    assert!(near(l.0[0].pos, [110., 100.]));
    // Event 3 arms it and puts it in place.
    l.receive(event(3, 0, at, at, [1, 0], 0.), &mut p, |_| false);
    assert_eq!(l.tick(0.1, Some(avatar_at([107., 100.])), &mut p), [Touch::Bump(at)]);
    assert!(l.tick(0.1, Some(avatar_at([108., 100.])), &mut p).is_empty());
    assert!(l.punch(at, [at, at], [6086, 3714], 0).is_none());
    // The timer holds still at a second while the sprites keep moving.
    let before = l.0[0].puffs.clone();
    for _ in 0..30 {
        l.tick(0.1, None, &mut p);
    }
    assert!(l.0[0].timer == 1. && l.0[0].puffs != before);
}

#[test]
fn the_full_list_brings_them_too() {
    let mut data = vec![1u8, BEACH_ENEMY, 7];
    for v in [10f32, 20., 10., 20.] {
        data.extend(v.to_le_bytes());
    }
    data.extend([0; 12]);
    let (mut l, mut p) = (NpcList::default(), Particles::default());
    l.load(&data).unwrap();
    assert!(l.load(&data[..data.len() - 1]).is_err());
    l.tick(0.01, None, &mut p);
    assert_eq!((l.0.len(), l.0[0].puffs.len()), (1, 10));
}

#[test]
fn only_the_pictures_of_the_original_are_drawn() {
    let npc = |kind, a, b| Npc { kind, a, b, ..Npc::default() };
    let boss = |pose, ms| boss_look(&npc(TURKEY_BOSS, 0, pose), ms).map(|l| l.0);
    assert_eq!([0, 1, 2, 3].map(|pose| boss(pose, 350)), [Some([3, 0]), Some([7, 1]), Some([7, 0]), Some([3, 1])]);
    assert_eq!((boss(4, 0), boss(-1, 0)), (None, None));
    let feather = |a, ms| feather_cell(&npc(FEATHER, a, 0), ms);
    assert_eq!((feather(0, 100), feather(0, 200)), (Some([19, 6]), Some([18, 6])));
    assert_eq!((feather(1, 300), feather(-1, 400)), (Some([10, 8]), Some([7, 8])));
    assert_eq!(feather(2, 0), None);
    // Every other type stays with npcs.rs.
    let mine: Vec<u8> = (0..=u8::MAX).filter(|&k| owns(k)).collect();
    assert_eq!(mine, [TURKEY_BOSS, FEATHER, BEACH_ENEMY]);
}
