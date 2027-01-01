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
/// What a player sends out and holds over so many frames.
fn run(p: &mut Player, frames: usize) -> (Vec<(usize, Emit)>, Vec<(usize, u32)>) {
    let (mut sent, mut held) = (Vec::new(), Vec::new());
    for frame in 0..frames {
        let mut now = Held::new();
        let seen = Seen::of(p);
        sent.extend(update(p, &seen, 1. / 60., &mut now).into_iter().map(|e| (frame, e)));
        held.extend(now.into_iter().filter(|(_, e, _)| !e.paused).map(|(_, e, _)| (frame, e.kind)));
    }
    (sent, held)
}
fn punch(p: &mut Player) {
    p.pose.interact([1064., 485.], false);
}

#[test]
fn a_parked_van_smokes_after_three_seconds() {
    let mut p = wearing(SHOES, RV);
    let (sent, _) = run(&mut p, 5 * 60);
    let frames: Vec<_> = sent.iter().map(|(frame, _)| *frame).collect();
    assert!((178..182).contains(&frames[0]) && frames.len() > 15 && *frames.last().unwrap() < 200, "{frames:?}");
    p.velocity = [50., 0.];
    assert_eq!(run(&mut p, 300).0.len(), 300);
}

#[test]
fn the_heart_aura_keeps_four_clocks() {
    let (sent, _) = run(&mut wearing(BACK, HEART_AURA), 600);
    let count = |kind: u32| sent.iter().filter(|(_, e)| e.kind == kind).count();
    assert!((40..85).contains(&count(0x27b)) && (45..110).contains(&count(0x27a)), "{} {}", count(0x27b), count(0x27a));
    assert!(sent.iter().all(|(_, e)| e.target[1] == e.at[1] - 24.));
}

#[test]
fn leaves_and_lights_take_their_own_season() {
    let mut p = wearing(0, SEASONS);
    (p.custom.seasons.aura, p.custom.seasons.particle) = (1, 4);
    let kinds: Vec<_> = run(&mut p, 1).1.into_iter().map(|h| h.1).collect();
    assert_eq!(kinds, [0x2b1, 0x28f, 0x290]);
    punch(&mut p);
    let kinds: Vec<_> = run(&mut p, 1).1.into_iter().map(|h| h.1).collect();
    assert_eq!(kinds, [0x2b1, 0x28f, 0x290, 0x28d, 0x28e]);
}

#[test]
fn the_tree_sword_lets_go_of_a_light_after_two_seconds() {
    let mut p = wearing(HAND, TREE_SWORD);
    assert!(run(&mut p, 200).0.is_empty());
    punch(&mut p);
    let (sent, _) = run(&mut p, 360);
    let frames: Vec<_> = sent.iter().map(|(frame, _)| *frame).collect();
    assert_eq!(frames.len(), 2, "{frames:?}");
    assert!((107..112).contains(&frames[0]), "{frames:?}");
}

#[test]
fn a_ship_puffs_once() {
    let mut p = wearing(SHOES, PIRATE_SHIP);
    assert!(run(&mut p, 10).0.is_empty());
    p.body.may_2019 |= 1 << 12;
    assert_eq!(run(&mut p, 10).0.len(), 1);
}
