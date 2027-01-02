// SPDX-License-Identifier: MIT
use super::*;
use crate::avatar_animation::HandAction;

fn wearing(worn: &[(usize, u16)]) -> Player {
    let mut p = crate::avatar::tests::scene().2;
    p.clothing = [0; 9];
    for &(slot, item) in worn {
        p.clothing[slot] = item;
    }
    p.pose.interaction = None;
    (p.velocity, p.grounded, p.facing_left) = ([0.; 2], true, false);
    p.pose.state = AnimationState::Idle;
    p
}
fn punch(p: &mut Player, ahead: f32, kind: u8) {
    let [x, y] = Body::of(p).at(0., 0.);
    p.extra.punch_type = kind;
    let weapon = crate::weapon_punch::Weapon { kind, fired: kind, ..Default::default() };
    p.pose.interaction = Some(HandAction {
        build: false,
        target: [x + ahead, y - 16.],
        elapsed: 0.,
        retracting: false,
        scale: [1.; 2],
        emit_clock: 0.,
        begun: true,
        announced: true,
        aimed: false,
        weapon,
    });
}
/// What runs in one update, by kind.
fn run(p: &mut Player) -> Vec<Emit> {
    let (seen, mut held) = (Seen::of(p), Vec::new());
    let mut all = update(p, &seen, 0.02, &mut held);
    let mut slots: Vec<u32> = held.iter().map(|h| h.0).collect();
    slots.sort();
    slots.dedup();
    assert_eq!(slots.len(), held.len(), "two emitters share a slot");
    all.extend(held.into_iter().map(|h| h.1));
    all
}
fn kinds(p: &mut Player) -> Vec<u32> {
    let mut kinds: Vec<u32> = run(p).iter().map(|e| e.kind).collect();
    kinds.sort();
    kinds
}

#[test]
fn trails_depend_on_the_movement() {
    for (slot, item, still, moving) in [
        (BACK, 6758, &[][..], &[0x4b][..]),
        (HAND, 11298, &[0x3a5], &[0x3a6]),
        (HAND, 11326, &[0x3ca], &[0x3ca, 0x3cb]),
        (HAND, 11358, &[], &[0x3e1]),
        (HAND, 11440, &[], &[0x3f5, 0x3f6]),
        (HAND, 11442, &[0x3f7], &[0x3f5, 0x3f6, 0x3f7]),
        (HAND, 11710, &[], &[0x46f]),
        (HAND, 14144, &[], &[0]),
        (CHEST, 5200, &[0x1b], &[0x1b]),
        (CHEST, 11158, &[], &[]),
        (HAND, 10498, &[0x259], &[0x259]),
    ] {
        let mut p = wearing(&[(slot, item)]);
        assert_eq!(kinds(&mut p), still, "{item} still");
        p.velocity = [80., 0.];
        p.pose.state = AnimationState::Walk;
        assert_eq!(kinds(&mut p), moving, "{item} moving");
    }
}

#[test]
fn the_second_jump_lasts_until_the_fall() {
    for (slot, item, kind) in [(BACK, 9320, 0x13a), (BACK, 9322, 0x13d), (CHEST, 10632, 0x281)] {
        let mut p = wearing(&[(slot, item)]);
        (p.grounded, p.velocity) = (false, [0., -100.]);
        assert!(kinds(&mut p).is_empty());
        p.clothing_punches.items.leaps = [true; 3];
        assert_eq!(kinds(&mut p), [kind]);
        assert_eq!(kinds(&mut p), [kind]);
        p.velocity[1] = 10.;
        assert!(kinds(&mut p).is_empty());
    }
}

#[test]
fn weapons_burn_for_their_own_punch() {
    for (item, kind, others) in [
        (11248, SMORES, &[0x381, 0x383][..]),
        (11380, FROM_HAND, &[0x3e5]),
        (11440, FROM_HAND, &[0x3fa, 0x3fb]),
        (11710, OWN, &[0x470]),
        (11358, FROM_HAND, &[0x3e0]),
    ] {
        let mut p = wearing(&[(HAND, item)]);
        punch(&mut p, 50., kind);
        assert_eq!(kinds(&mut p), others, "{item}");
        punch(&mut p, 50., 0);
        assert!(kinds(&mut p).is_empty(), "{item} with an ordinary punch");
    }
}

#[test]
fn a_cane_sparkles_after_its_swing() {
    let mut p = wearing(&[(HAND, 13484)]);
    punch(&mut p, 50., OWN);
    assert!(kinds(&mut p).is_empty());
    p.pose.interaction = None;
    let runs = (0..20).filter(|_| !kinds(&mut p).is_empty()).count();
    assert!((9..=10).contains(&runs), "{runs} updates of 20 ms");
}

#[test]
fn an_astral_aura_appears_once_and_again_after_a_respawn() {
    let mut p = wearing(&[(CHEST, 12388)]);
    assert_eq!(kinds(&mut p), [0x537, 0x538, 0x539]);
    for _ in 0..60 {
        kinds(&mut p);
    }
    assert!(kinds(&mut p).is_empty());
    p.velocity = [50., 0.];
    assert_eq!(kinds(&mut p), [0x55a, 0x55b]);
    p.clothing_punches.items.respawned();
    assert_eq!(kinds(&mut p), [0x537, 0x538, 0x539, 0x55a, 0x55b]);
}

#[test]
fn jacks_hat_knows_its_set() {
    let mut p = wearing(&[(HAT, 7256)]);
    assert_eq!(kinds(&mut p), [0x82]);
    let mut p = wearing(&JACK);
    assert_eq!(kinds(&mut p), [0x83]);
}

#[test]
fn the_cloak_trails_at_most_a_tile_and_an_eighth() {
    let mut p = wearing(&[(BACK, 6758)]);
    p.velocity = [300., -40.];
    let emit = run(&mut p)[0];
    assert_eq!((emit.offset, emit.angle), ([-36., 19.], 180.));
}

#[test]
fn hidden_by_the_espionage_device() {
    for item in [11232_u16, 12380] {
        let mut p = wearing(&[(CHEST, item), (SHIRT, STEALTH_DEVICE)]);
        assert!(kinds(&mut p).is_empty(), "{item}");
    }
}

#[test]
fn the_healing_beam_lasts_as_long_as_the_punch() {
    let mut p = wearing(&[(HAND, 13410)]);
    assert!(kinds(&mut p).is_empty());
    punch(&mut p, 64., 237);
    let beams = run(&mut p);
    assert_eq!(beams.iter().map(|e| e.kind).collect::<Vec<_>>(), [0x659]);
    assert!(beams[0].target[0] > beams[0].at[0]);
    p.pose.interaction = None;
    assert!(kinds(&mut p).is_empty());
}

#[test]
fn a_dragon_mask_smoulders_between_punches() {
    let mut p = wearing(&[(FACE, 11508)]);
    let at = |p: &mut Player| run(p).iter().find(|e| e.kind == 0x41e).map(|e| (e.offset[0], e.variant));
    assert_eq!(at(&mut p), Some((3., 11508)));
    p.velocity[0] = 250.;
    assert!(at(&mut p).is_some());
    p.body.may_2019 = 1 << 19;
    assert_eq!(at(&mut p), None, "the dragon runs without");
    p.velocity[0] = 0.;
    assert_eq!(at(&mut p), Some((23.5, 11508)));
    punch(&mut p, 60., 245);
    assert_eq!(at(&mut p), None);
}

#[test]
fn notes_shreds_and_magic() {
    let mut p = wearing(&[(HAND, 13188)]);
    assert!(kinds(&mut p).is_empty());
    punch(&mut p, 60., 237);
    assert_eq!(kinds(&mut p), [0x62e]);
    let mut p = wearing(&[]);
    p.custom.other = 12434;
    assert_eq!(kinds(&mut p), [0x544, 0x545]);
    p.dead = true;
    assert!(kinds(&mut p).is_empty());
}

#[test]
fn hair_spirits_sledges_and_the_trident_have_their_emitters() {
    for (slot, item, still, moving) in [
        (CHEST, 9008, &[0x10f][..], &[0x10f][..]),
        (CHEST, 9014, &[0x112], &[0x112]),
        (SHOES, 11456, &[], &[0x417, 0x418]),
        (HAND, 13638, &[0x68a], &[]),
        (HAND, 10052, &[0x1cb], &[0x1cb]),
        (SHOES, 6376, &[], &[0x48]),
        (HAIR, 5482, &[], &[]),
    ] {
        let mut p = wearing(&[(slot, item)]);
        assert_eq!(kinds(&mut p), still, "{item} still");
        p.velocity = [80., 0.];
        assert_eq!(kinds(&mut p), moving, "{item} moving");
    }
    // The hair flies with an open parachute, and only downwards.
    let mut p = wearing(&[(HAIR, 5482)]);
    (p.grounded, p.velocity) = (false, [0., 50.]);
    assert!(kinds(&mut p).is_empty());
    p.effects.set_active(u32::MAX);
    assert_eq!(kinds(&mut p), [56]);
    p.velocity = [0., -50.];
    assert!(kinds(&mut p).is_empty());
}

#[test]
fn a_laser_runs_from_the_mouth_of_the_pet() {
    for (slot, item) in [(FACE, 7748), (HAND, 9654)] {
        let mut p = wearing(&[(slot, item)]);
        assert!(!kinds(&mut p).contains(&0xcb));
        punch(&mut p, 90., PET_LASER);
        let ray = run(&mut p).into_iter().find(|e| e.kind == 0xcb).expect("a ray");
        assert_eq!(ray.target, p.pose.interaction.as_ref().unwrap().target);
    }
}

#[test]
fn greg_spits_every_quarter_of_a_second_of_punching() {
    let mut p = wearing(&[(BACK, 9732)]);
    let count = |p: &mut Player| (0..50).filter(|_| kinds(p).contains(&0x18f)).count();
    assert_eq!(count(&mut p), 0);
    punch(&mut p, 50., 0);
    // Both passes of a frame count: once every seven of these updates.
    assert_eq!(count(&mut p), 7);
}
