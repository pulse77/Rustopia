// SPDX-License-Identifier: MIT
use super::*;
use crate::weapon_punch;

/// A player with its feet at (1000, 500), about to punch 64 px ahead at the height of its
/// shoulder.
fn punching(kind: u8, left: bool, worn: &[(usize, u16)]) -> Player {
    let mut p = crate::avatar::tests::scene().2;
    (p.size, p.position, p.facing_left) = ([20., 30.], [990., 470.], left);
    p.clothing = [0; 9];
    p.extra.punch_type = kind;
    for &(slot, id) in worn {
        p.clothing[slot] = id;
    }
    p.pose.angles = [0.; 2];
    p.pose.interact([if left { 936. } else { 1064. }, 486.], false);
    p
}
fn items() -> &'static ItemDatabase {
    static ITEMS: std::sync::LazyLock<ItemDatabase> =
        std::sync::LazyLock::new(|| crate::hazards::tests::database(12500));
    &ITEMS
}
/// Starts a punch as the session does, and takes what it sent.
fn start(p: &mut Player) -> Vec<Emit> {
    weapon_punch::begin(p, items(), &mut Rand::seeded(1), 1000);
    std::mem::take(&mut p.v2.once)
}
fn frame(p: &mut Player, dt: f32) -> Vec<(u32, Emit)> {
    weapon_punch::update(p, &mut Rand::seeded(1), dt);
    std::mem::take(&mut p.v2.held)
}
fn kinds(emits: &[Emit]) -> Vec<u32> {
    emits.iter().map(|e| e.kind).collect()
}
fn close(a: [f32; 2], b: [f32; 2]) -> bool {
    (a[0] - b[0]).abs() < 0.05 && (a[1] - b[1]).abs() < 0.05
}

#[test]
fn guns_fire_from_the_muzzle_on_both_sides() {
    for (left, muzzle, angle) in [(false, [1009., 482.], 0.), (true, [991., 482.], 1.)] {
        let mut p = punching(94, left, &[]);
        let sent = start(&mut p);
        assert_eq!(kinds(&sent), [0x7d]);
        assert!(close(sent[0].at, muzzle), "{:?}", sent[0].at);
        assert!(sent[0].single && sent[0].angle == angle && sent[0].facing_left == left);
        let goal = p.pose.interaction.as_ref().unwrap().target;
        assert!(sent[0].target.iter().zip(goal).all(|(a, b)| (a - b).abs() <= 6.01));
    }
}

#[test]
fn every_family_sends_its_own_emitters() {
    for (kind, worn, sent) in [
        // Guns.
        (78, (HAT, 0), vec![0xb]),
        (97, (HAND, 0x1cee), vec![0x8f, 0x8e]),
        (97, (HAND, 0x24ea), vec![0x155, 0x157]),
        (3, (BACK, 0x1a62), vec![0x4e]),
        (3, (HAND, 0x22f6), vec![0x9d, 0x9e, 0x9f]),
        (106, (HAND, 0x1dde), vec![0xb5]),
        (116, (HAND, 0x1f56), vec![0xde]),
        (90, (HAND, 0x252c), vec![0x186, 0x187]),
        // Bows.
        (4, (HAND, 0x1530), vec![0x2b]),
        (4, (HAND, 0x2512), vec![0x182, 0x181]),
        (4, (HAND, 0x2744), vec![0x1c9, 0x1ca]),
        // Staffs.
        (6, (HAND, 0x29e2), vec![0x2c7]),
        // Swung and thrown.
        (103, (HAT, 0), vec![0x9b, 0x9d, 0x9e, 0x9f]),
        (153, (HAT, 0), vec![0x172]),
        (141, (HAT, 0), vec![0x12a]),
        // Vehicles, pets and masks.
        (88, (HAT, 0), vec![0x66]),
        (26, (SHOES, 0x23e8), vec![0x8f, 0x8e]),
        (139, (HAT, 0), vec![0x126, 0x125]),
        (187, (HAT, 0), vec![0x270, 0x26f, 0x271, 0x270]),
        (201, (HAT, 0), vec![0x2f3, 0x2f3, 0x2f3, 0x2f5]),
        (221, (HAT, 0), vec![0x360, 0x35c, 0x361]),
        (227, (HAT, 0), vec![0x387, 0x385]),
        (237, (HAND, crate::clothing::hand_emitters::MEKLETH), vec![0x4dc]),
        (237, (HAT, 0), vec![]),
        // These have none.
        (0, (HAT, 0), vec![]),
        (3, (HAT, 0), vec![]),
        (4, (HAT, 0), vec![]),
        (6, (HAT, 0), vec![]),
        (249, (HAT, 0), vec![]),
        (255, (HAT, 0), vec![]),
    ] {
        for left in [false, true] {
            assert_eq!(kinds(&start(&mut punching(kind, left, &[worn]))), sent, "{kind} {worn:?}");
        }
        let mut p = punching(kind, false, &[worn]);
        p.invisible = true;
        assert!(start(&mut p).is_empty(), "{kind} without particles");
    }
}

#[test]
fn an_emitter_takes_the_place_of_the_stand_in() {
    let shots = |kind, hand| {
        let mut p = punching(kind, false, &[(HAND, hand)]);
        let shots = weapon_punch::begin(&mut p, items(), &mut Rand::seeded(1), 1000);
        shots.iter().map(|s| s.kind).collect::<Vec<_>>()
    };
    assert_eq!(shots(3, 0), [0xf, 0x10]);
    assert_eq!(shots(97, 0), [0xf, 0x10]);
    assert!(shots(97, 0x1cee).is_empty());
    assert_eq!(shots(4, 0), [0x15]);
    assert!(shots(4, 0x1530).is_empty());
    assert!(shots(103, 0).is_empty());
}

#[test]
fn staffs_for_the_newer_servers_ask_for_one() {
    let mut p = punching(6, false, &[(HAND, 0x2548)]);
    assert!(start(&mut p).is_empty());
    p.styles.pve = true;
    let first = start(&mut p);
    assert_eq!((first[0].kind, first[0].frames), (0x174, Some([10, 3])));
    assert_eq!(start(&mut p)[0].frames, Some([11, 3]), "the picture changes with every punch");
    assert_eq!(start(&mut p)[0].frames, Some([10, 3]));
}

#[test]
fn shoes_with_two_guns_fire_them_in_turn() {
    for left in [false, true] {
        let mut p = punching(139, left, &[]);
        let [one, two] = [start(&mut p)[0].at, start(&mut p)[0].at];
        assert_eq!((one[0] - two[0]).abs(), 14.);
        assert_eq!(one[0] < 1000., left);
        assert_eq!(start(&mut p)[0].at, one);
    }
}

#[test]
fn the_companions_of_shoes_and_pets_take_turns() {
    let mut p = punching(0, false, &[(SHOES, GOLEM_STONES)]);
    let spots: Vec<_> = (0..6).map(|_| start(&mut p)[0].at).collect();
    assert_eq!(spots[0], spots[5]);
    assert!((1..5).all(|i| spots[i] != spots[0]));
    p.state[1] = 1 << 7;
    assert_eq!(start(&mut p)[0].frames, Some([13, 11]));
}

#[test]
fn punching_hair_reaches_out_until_the_punch_ends() {
    let mut p = punching(PUNCHING_HAIR, false, &[(HAIR, 0x24f6)]);
    assert_eq!(kinds(&start(&mut p)), [0x153]);
    let held = frame(&mut p, 0.01);
    assert_eq!((held[0].0, held[0].1.kind), (SLOT, 0x152));
    p.pose.interaction = None;
    assert!(frame(&mut p, 0.01).is_empty());
    // Another hair of the same type has no strands.
    let mut p = punching(PUNCHING_HAIR, false, &[]);
    assert!(start(&mut p).is_empty() && frame(&mut p, 0.01).is_empty());
}

#[test]
fn the_daggers_strike_eight_times_a_second() {
    let mut p = punching(111, false, &[(HAND, EMERALD_DAGGERS)]);
    start(&mut p);
    let mut count = 0;
    for _ in 0..25 {
        weapon_punch::update(&mut p, &mut Rand::seeded(1), 0.01);
        // Only while the punch lasts.
        assert!(p.pose.interaction.is_some() || p.v2.once.is_empty());
        count += std::mem::take(&mut p.v2.once).iter().filter(|e| e.kind == 0x17d).count();
    }
    assert!((2..=3).contains(&count), "{count}");
}

#[test]
fn a_charged_fist_glows_and_then_flies() {
    let mut p = punching(80, true, &[]);
    p.pose.interaction = None;
    (p.punch_power.charging, p.punch_power.level, p.punch_power.target) = (true, 2, [29, 15]);
    let held = frame(&mut p, 0.01);
    assert_eq!((held[0].1.kind, held[0].1.angle), (0x34, 270.));
    assert!(p.v2.once.is_empty());
    p.punch_power.charging = false;
    assert!(frame(&mut p, 0.01).is_empty());
    let fist = p.v2.once[0];
    assert_eq!((fist.kind, fist.angle, fist.target), (0x37, 180., [944., 496.]));
    assert!(close(fist.at, [1016., 484.]));
    p.v2.once.clear();
    frame(&mut p, 0.01);
    assert!(p.v2.once.is_empty(), "once");
}

#[test]
fn a_flash_goes_with_its_avatar_until_the_punch_ends() {
    for (kind, flash) in [(205, 0x302), (225, 0x375), (227, 0x386), (231, 0x399), (232, 0x3b4)] {
        let mut p = punching(kind, false, &[]);
        assert!(!kinds(&start(&mut p)).contains(&flash), "{kind} only holds it");
        let first = frame(&mut p, 0.01)[0].1;
        p.position[0] += 5.;
        let (slot, second) = frame(&mut p, 0.01)[0];
        assert_eq!((slot, first.kind, second.kind), (SLOT + 3, flash, flash));
        assert!(close(second.at, [first.at[0] + 5., first.at[1]]), "{kind}");
        p.pose.interaction = None;
        assert!(frame(&mut p, 0.01).is_empty());
    }
    let mut p = punching(229, false, &[]);
    (p.pet.item, p.pet.pos) = (2, [980., 500.]);
    start(&mut p);
    let first = frame(&mut p, 0.01)[0].1;
    p.pet.pos[1] -= 3.;
    let second = frame(&mut p, 0.01)[0].1;
    assert_eq!((first.kind, first.at[1] - second.at[1]), (0x392, 3.));
}

#[test]
fn the_machine_gun_has_three_angles() {
    for (y, arm) in [(486., 340.), (300., 320.), (700., 0.)] {
        for left in [false, true] {
            let mut p = punching(227, left, &[]);
            p.pose.interaction.as_mut().unwrap().target[1] = y;
            start(&mut p);
            assert_eq!(p.pose.angles[1], arm, "{y} {left}");
        }
    }
}

#[test]
fn the_calendar_knows_the_signs() {
    assert_eq!(month_and_day(0), (1, 1));
    assert_eq!(month_and_day(19_782), (2, 29));
    assert_eq!(month_and_day(19_783), (3, 1));
    assert_eq!(zodiac(3, 21), 0);
    assert_eq!(zodiac(3, 20), 11);
    assert_eq!(zodiac(1, 1), 9);
    assert_eq!(zodiac(12, 31), 9);
    assert_eq!(zodiac(12, 21), 8);
}

#[test]
fn every_type_sends_finite_emitters_the_engine_knows() {
    for kind in 0..=255 {
        for left in [false, true] {
            for hand in [0, 0x2348, 0x29b4, 0x20f6, 0x20f2] {
                let mut p = punching(kind, left, &[(HAND, hand)]);
                p.styles.pve = true;
                let mut all = start(&mut p);
                for _ in 0..20 {
                    all.extend(frame(&mut p, 0.016).into_iter().map(|(_, emit)| emit));
                    all.append(&mut p.v2.once);
                }
                for e in all {
                    assert!((1..=0x71a).contains(&e.kind), "{kind}");
                    let numbers = [e.at, e.offset, e.target, [e.angle, e.scale], [e.delay, 0.]];
                    assert!(numbers.iter().flatten().all(|v| v.is_finite()), "{kind} {e:?}");
                }
            }
        }
    }
}

#[test]
fn the_dragon_beside_the_wearer_breathes() {
    let mut p = punching(175, false, &[(CHEST, crate::clothing::custom::DRAGON_CHARM)]);
    for (dragon, frames) in [(-1, [0, 0]), (0, [0, 2]), (2, [2, 2]), (9, [0, 0])] {
        p.custom.dragon.current = dragon;
        let sent = start(&mut p);
        assert_eq!((kinds(&sent), sent[0].frames), (vec![0x215], Some(frames)));
        assert!(close(sent[0].at, [1006., 460.]));
    }
    assert!(start(&mut punching(175, false, &[])).is_empty());
}

#[test]
fn the_water_gun_hat_squirts_until_the_punch_ends() {
    let mut p = punching(179, true, &[]);
    assert!(start(&mut p).is_empty());
    let held = frame(&mut p, 0.01);
    assert_eq!((held[0].0, held[0].1.kind, held[0].1.angle), (SLOT, 0x235, 1.));
    p.pose.interaction = None;
    assert!(frame(&mut p, 0.01).is_empty());
}

#[test]
fn shots_leave_the_shoulder_of_riders_and_giants() {
    let mut player = crate::avatar::tests::scene().2;
    (player.position, player.facing_left) = ([100., 100.], false);
    let plain = Body::of(&player);
    let [x, y] = plain.shoulder();
    assert_eq!([x - plain.middle, y - plain.bottom], [-7., -14.]);
    player.clothing[SHOES] = 14068;
    assert_eq!(Body::of(&player).shoulder()[1], y - 17.);
    player.clothing[SHOES] = 0;
    let big = Body { scale: [2.; 2], ..Body::of(&player) };
    assert_eq!(big.shoulder(), [x - 7., y - 14.]);
    assert_eq!(big.hand(0., 6., 0.)[1], big.bottom - 24. + 12.);
}

#[test]
fn a_seated_staff_casts_from_the_chair() {
    let mut player = crate::avatar::tests::scene().2;
    let standing = Body::of(&player);
    assert_eq!(standing.on_seat(&player).shoulder(), standing.shoulder());
    player.extra.seat.sitting = true;
    player.extra.seat.tile = [3, 4];
    let [x, y] = crate::furniture::chair_position(&player).unwrap();
    let seated = Body::of(&player).on_seat(&player);
    assert_eq!((seated.middle, seated.bottom), (x, y));
    assert!(sits(159, 0) && sits(116, 0x1f56) && !sits(116, 0) && !sits(0, 0));
}

#[test]
fn the_bat_the_sucker_and_the_owl_fire_from_where_they_are() {
    // Balls leave the bat every 0.04 s for a fifth of a second.
    let mut p = punching(173, false, &[(HAND, 10250)]);
    start(&mut p);
    crate::clothing::aimed::update(&mut p, true, 0.01, |_| None);
    let bat = p.clothing_punches.aimed.bat().expect("a bat");
    frame(&mut p, 0.02);
    let sent = std::mem::take(&mut p.v2.once);
    assert_eq!(kinds(&sent), [0x21f, 0x211, 0x212]);
    assert!(close(sent[0].at, [bat[0] + 6., bat[1]]) && close(sent[2].at, bat));

    // The sucker pulls from no further than four tiles.
    let mut p = punching(177, false, &[(HAND, 10292)]);
    start(&mut p);
    p.pose.interaction.as_mut().unwrap().target = [1300., 486.];
    frame(&mut p, 0.02);
    let sent = std::mem::take(&mut p.v2.once);
    assert_eq!(kinds(&sent), [0x220, 0x221]);
    assert!(close(sent[0].target, [1000., 486.]) && close(sent[0].at, [1128., 486.]), "{:?}", sent[0]);

    let mut p = punching(223, false, &[(FACE, 11142)]);
    p.pet.pos = [960., 440.];
    let sent = start(&mut p);
    let ray = sent.iter().find(|e| e.kind == 0x36b).expect("a ray");
    assert!((ray.at[0] - 960.).abs() == 15. && (ray.at[1] - 442.).abs() <= 4.);
}
