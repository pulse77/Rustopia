// SPDX-License-Identifier: MIT
use super::*;

fn wearing(slot: usize, item: u16) -> Player {
    let mut p = crate::avatar::tests::scene().2;
    (p.size, p.position, p.facing_left) = ([20., 30.], [990., 470.], false);
    (p.velocity, p.grounded) = ([0.; 2], true);
    p.clothing = [0; 9];
    p.clothing[slot] = item;
    p
}
/// What a player holds on the last of so many frames, and everything sent before.
fn run(p: &mut Player, frames: usize) -> (Vec<Emit>, Vec<Emit>) {
    let (mut sent, mut held) = (Vec::new(), Vec::new());
    for _ in 0..frames {
        let mut now = Held::new();
        let seen = Seen::of(p);
        sent.extend(update(p, &seen, 1. / 60., &mut now));
        held = now.into_iter().map(|(_, emit, _)| emit).collect();
    }
    (held, sent)
}
fn kinds(emits: &[Emit]) -> Vec<u32> {
    emits.iter().map(|e| e.kind).collect()
}
fn figure() -> Figure {
    Figure { center: 1000., bottom: 500., tint: [255; 4], shadow: false, ms: 0 }
}

#[test]
fn the_lanterns_light_flies_to_the_target_and_back() {
    let mut p = wearing(HAND, LANTERN);
    assert_eq!(kinds(&run(&mut p, 2).0), [0x554, 0x553]);
    p.pose.interact([1064., 485.], false);
    let (held, sent) = run(&mut p, 30);
    assert_eq!((kinds(&held), kinds(&sent)), (vec![0x553], vec![0x555]));
    assert!((held[0].at[0] - 1064.).abs() < 0.1 && (held[0].at[1] - 485.).abs() < 0.1, "{:?}", held[0].at);
    let mut drawn = Vec::new();
    light(&p, &mut drawn, figure());
    assert!(drawn.len() == 1 && (drawn[0].anchor[0] - 1064.).abs() < 0.1 && drawn[0].additive);
    p.pose.interaction = None;
    let (held, sent) = run(&mut p, 30);
    assert_eq!((kinds(&held), kinds(&sent)), (vec![0x554, 0x553], vec![0x555]));
}

#[test]
fn whirlwinds_rise_while_the_cape_of_dunes_punches() {
    let mut p = wearing(SHIRT, ROYAL_DUNES);
    assert!(run(&mut p, 5).0.is_empty());
    p.pose.interact([1064., 485.], false);
    assert_eq!(run(&mut p, 30).0.iter().map(|e| (e.kind, e.variant)).collect::<Vec<_>>(), [(0x597, 1); 2]);
    let (mut behind, mut ahead) = (Vec::new(), Vec::new());
    draw(ROYAL_DUNES, true, &p, figure(), &mut behind);
    draw(ROYAL_DUNES, false, &p, figure(), &mut ahead);
    assert_eq!((behind.len(), ahead.len()), (1, 1));
    assert!((behind[0].anchor[0] + ahead[0].anchor[0] - 2000.).abs() < 0.01);
    assert!(behind[0].tint[3] == 255 && behind[0].cell[0] >= 8 && behind[0].cell[1] == 10);
    p.pose.interaction = None;
    assert!(run(&mut p, 30).0.is_empty());
}

#[test]
fn the_guardian_shoots_from_its_gem() {
    let mut p = wearing(SHIRT, ROYAL_GUARDIAN);
    (p.velocity[0], p.extra.punch_type) = (50., 242);
    assert_eq!(kinds(&run(&mut p, 1).0), [0x43a]);
    p.velocity[0] = 0.;
    p.pose.interact([1064., 485.], false);
    let (held, _) = run(&mut p, 1);
    assert_eq!(kinds(&held), [0x435, 0x436, 0x437, 0x439, 0x43c]);
    assert!(held[1].frames == Some([3, 10]) && held[1].target == [1072., 496.]);
}

#[test]
fn hands_and_hearts_give_off_their_own() {
    assert_eq!(kinds(&run(&mut wearing(HAND, FREEZING_FISTS), 1).0), [0x5cc, 0x5cd, 0x5cc, 0x5cd]);
    assert_eq!(kinds(&run(&mut wearing(HAND, SOUL_SCYTHE), 1).0), [0x310]);
    assert_eq!(kinds(&run(&mut wearing(SHIRT, PLASMA_HEART), 1).0), [0x2e3]);
    let mut p = wearing(SHIRT, PLASMA_HEART);
    p.velocity[0] = 50.;
    p.pose.interact([1064., 485.], false);
    assert_eq!(kinds(&run(&mut p, 1).0), [0x2ea, 0x2e9, 0x2e8]);
}

#[test]
fn the_guitar_booms_with_every_punch() {
    let mut p = wearing(HAND, GUITAR);
    assert!(run(&mut p, 3).1.is_empty());
    p.pose.interact([1064., 485.], false);
    p.clothing_punches.trails.punches = -1;
    assert_eq!(kinds(&run(&mut p, 5).1), [0x5e2, 0x5e3, 0x5e4]);
}

#[test]
fn mounts_leave_their_trails() {
    let mut p = wearing(SHOES, DESTROYER);
    assert_eq!(kinds(&run(&mut p, 1).0), [0x372; 2]);
    (p.velocity, p.grounded) = ([0., -50.], false);
    assert_eq!(kinds(&run(&mut p, 1).0), [0x370; 2]);
    for (item, kind) in [(GOLD_BOARD, 0x638), (SLOPE_BIKE, 0x616)] {
        let mut p = wearing(SHOES, item);
        assert!(run(&mut p, 1).0.is_empty());
        p.velocity[0] = 50.;
        assert_eq!(kinds(&run(&mut p, 1).0), [kind]);
    }
}

#[test]
fn the_avocado_curses_to_either_side() {
    let mut p = wearing(HAND, AVOCADO);
    p.pet.item = AVOCADO;
    assert!(run(&mut p, 1).0.is_empty());
    p.pose.interact([1064., 485.], false);
    let first = run(&mut p, 1).0;
    let second = run(&mut p, 61).0;
    assert!(first.len() == 1 && second.len() == 1 && first[0].offset[0] == -second[0].offset[0]);
}

#[test]
fn the_crowns_leaves_whirl_at_the_target() {
    let mut p = wearing(HAT, AZTEC_CROWN);
    p.extra.punch_type = 241;
    assert!(run(&mut p, 60).0.is_empty());
    let glow = p.clothing_punches.trails.leaves.glow();
    assert!(glow < 0.01, "{glow}");
    p.pose.interact([1064., 485.], false);
    let (held, _) = run(&mut p, 3);
    assert!(held.len() == 3 && held[0].variant == 0 && held[0].at[0] < 1064.);
    let (held, _) = run(&mut p, 20);
    assert!(held[0].variant == 1 && held[0].at == [1064., 485.]);
    assert!((held[1].angle - held[0].angle).rem_euclid(360.) - 120. < 0.1);
    assert_eq!(p.clothing_punches.trails.leaves.glow(), 1.);
    p.pose.interaction = None;
    assert!(run(&mut p, 20).0.is_empty());
}
