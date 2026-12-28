// SPDX-License-Identifier: MIT
use super::*;

const FIG: Figure = Figure { center: 100., bottom: 200., tint: [255; 4], shadow: false, ms: 0 };
const SHADOW: Figure = Figure { shadow: true, ..FIG };
const WHITE: u32 = u32::MAX;

fn wearing(items: &[(usize, u16)]) -> Player {
    let mut p = crate::avatar::tests::scene().2;
    p.clothing = [0; 9];
    for &(slot, id) in items {
        p.clothing[slot] = id;
    }
    p.state = [0; 2];
    (p.grounded, p.facing_left, p.velocity) = (true, false, [0.; 2]);
    p
}
fn items() -> ItemDatabase {
    let mut db = crate::avatar::tests::scene().1;
    let blank = db.records[0].clone();
    db.records = (0..=14500)
        .map(|id| ItemInfo { id, texture: b"game/own.rttex".to_vec(), texture_x: 2, texture_y: 5, ..blank.clone() })
        .collect();
    db
}
fn item(id: u32, visual_effect: u8, time: u32) -> ItemInfo {
    let blank = crate::avatar::tests::scene().1.records[0].clone();
    ItemInfo { id, visual_effect, audio_volume: time, ..blank }
}

#[test]
fn the_rainbow_runs_at_the_items_own_speed() {
    let cape = item(5738, RAINBOW, 400);
    assert_eq!(color(rainbow(&cape, WHITE, 0)), [255, 0, 0, 255]);
    // 400 ms is twice the 20 degrees a second of a tile: green after 3 s, red again after 9.
    let green = color(rainbow(&cape, WHITE, 3000));
    assert!(green[0] < 2 && green[1] > 253 && green[2] < 2, "{green:?}");
    let red = color(rainbow(&cape, WHITE, 9000));
    assert!(red[0] > 253 && red[1] < 2 && red[2] < 2, "{red:?}");
    // Not for faded colours, nor for other effects.
    assert_eq!(rainbow(&cape, 0xffff_ffe0, 3000), 0xffff_ffe0);
    assert_eq!(rainbow(&item(5738, 4, 400), 0x8080_80ff, 3000), 0x8080_80ff);
}

#[test]
fn expressions_hide_face_items() {
    let hidden = |id, mood, frame| {
        let mut p = wearing(&[(FACE, id)]);
        (p.pose.mood.kind, p.pose.body_frame) = (mood, frame);
        face_hidden(&p)
    };
    for id in [8458, 7090, 9312, 9314, 8040, 100] {
        assert!(!hidden(id, 0, 0), "{id}");
    }
    assert_eq!([hidden(8458, 15, 0), hidden(8458, 1, 4)], [true, false]);
    assert_eq!([hidden(7090, 1, 0), hidden(7090, 0, 12), hidden(7090, 0, 5)], [true, true, false]);
    assert_eq!([hidden(9314, 2, 0), hidden(9312, 0, 27), hidden(9312, 0, 6)], [true, true, false]);
    assert_eq!([hidden(8040, 1, 0), hidden(8040, 3, 0), hidden(8040, 0, 22)], [false, true, true]);
    let mut swimmer = wearing(&[(FACE, 9312)]);
    swimmer.pose.state = AnimationState::Swim;
    assert!(face_hidden(&swimmer));
}

#[test]
fn motorcycle_riders_have_a_leg_on_each_side() {
    let mut db = items();
    db.records[11].seed_color = 0x3020_10ff;
    let legs = |p: &Player, fig| rider_legs(p, &db, fig, WHITE, 0x5060_70ff);
    let mut p = wearing(&[(SHOES, 2230), (PANTS, 10)]);
    let ride = legs(&p, FIG).unwrap();
    assert_eq!((ride.far.cell, ride.far.anchor, ride.far.size), ([2, 1], [99., 209.], [32; 2]));
    assert_eq!((ride.near.cell, ride.near.anchor, ride.near.size), ([1, 0], [99., 201.], [16; 2]));
    assert_eq!((ride.near.tint, ride.always_between), ([0x10, 0x20, 0x30, 255], false));
    assert_eq!(legs(&p, SHADOW).unwrap().far.tint, [0, 0, 0, 255]);
    p.facing_left = true;
    assert_eq!(legs(&p, FIG).unwrap().near.anchor, [101., 201.]);
    // The riders of these are not moved; without trousers the legs are bare.
    p.clothing = [0, 0, 0, 1950, 0, 0, 0, 0, 0];
    let bare = legs(&p, FIG).unwrap();
    assert_eq!((bare.far.anchor, bare.far.tint), ([100., 207.], [0x70, 0x60, 0x50, 255]));
    p.clothing[PANTS] = RAPTOR_LEGS;
    assert!(legs(&p, FIG).unwrap().always_between);
    p.state[0] = 1 << 16;
    assert_eq!(legs(&p, FIG), None);
    assert_eq!(legs(&wearing(&[(SHOES, 3649)]), FIG), None);
    assert!((3650..=3666).all(is_motorcycle));
}

#[test]
fn server_flags_put_items_on() {
    let mut db = items();
    let gum = &mut db.records[NEON_GUM];
    gum.extension_v8 = Some((b"game/player_faceitem6.rttex".to_vec(), Vec::new(), 0));
    gum.on_frames = (0..8).map(|x| [x, 4]).collect();
    gum.audio_volume = 400;
    db.records[5412].extension_v7 = Some((0x100d, Vec::new()));
    let fx = Effects::default();
    let looks = |state, fig| {
        let mut p = wearing(&[]);
        p.state = state;
        let drawn = flag_looks(&p, &db, fig, &fx, [0.; 2], [255; 4]);
        drawn.iter().map(|s| (s.asset.to_owned(), s.cell, s.anchor, s.tint)).collect::<Vec<_>>()
    };
    assert!(looks([0; 2], FIG).is_empty());
    let late = Figure { ms: 900, ..FIG };
    let one = looks([1 << 28, 0], late);
    assert_eq!(one, [("game/player_faceitem6.rttex".to_owned(), [2, 4], [100., 184.], [255, 64, 255, 255])]);
    // The highest bit wins.
    assert_eq!(looks([0b1001 << 28, 0], FIG)[0].3, [64, 255, 127, 255]);
    let crown = looks([0, 1], FIG);
    assert_eq!((crown.len(), crown[0].1, crown[0].2), (1, [2, 5], [100., 168.]));
    // The gold crown glows.
    assert_eq!(looks([0, 8], FIG).len(), 5);
    for (bit, cell) in [(27, [9, 7]), (28, [10, 7]), (30, [11, 7]), (31, [12, 7])] {
        let drawn = looks([0, 1 << bit], FIG);
        assert_eq!((drawn.len(), drawn[0].0.as_str(), drawn[0].1), (1, "game/player_cosmetics1.rttex", cell));
    }
    assert!(looks([1 << 28, 1], SHADOW).is_empty());
    assert!(looks([1 << 28 | 1 << 16, 1], FIG).is_empty());
}

#[test]
fn wings_flash_after_a_second_jump() {
    let run = |id| {
        let mut p = wearing(&[(BACK, id)]);
        p.grounded = false;
        p.pose.state = AnimationState::Air;
        let mut s = State::default();
        let mut seen = vec![flash(&p, &s)];
        for second_jump in [true, true, false, false, false, false] {
            s.update(&p, second_jump, 0.11);
            seen.push(flash(&p, &s));
        }
        seen
    };
    let (light, dark) = (Some(Pure::Light), Some(Pure::Shadow));
    assert_eq!(run(LIGHTNING_WINGS), [None, light, light, dark, light, None, None]);
    assert_eq!(run(14004), [None, dark, dark, dark, dark, None, None]);
    assert_eq!(run(5738), [None; 7]);
}

#[test]
fn a_flash_step_lasts_a_tenth_of_a_second() {
    let mut p = wearing(&[(BACK, LIGHTNING_WINGS)]);
    p.grounded = false;
    p.pose.state = AnimationState::Air;
    let mut s = State::default();
    s.update(&p, true, 0.01);
    s.update(&p, false, 0.05);
    assert_eq!((s.step, shock(&p, &s, FIG)), (1, None));
    s.update(&p, false, 0.06);
    assert_eq!(s.step, 2);
    assert_eq!(shock(&p, &s, FIG).unwrap().cell, [9, 3]);
    assert_eq!(shock(&p, &s, SHADOW), None);
    p.grounded = true;
    assert_eq!(shock(&p, &s, FIG), None);
    // Taking the wings off ends it.
    p.clothing[BACK] = 0;
    s.update(&p, false, 0.01);
    assert_eq!(s, State::default());
}

#[test]
fn galaxy_skin_leaves_the_head_items_alone() {
    let p = wearing(&[(SHIRT, 14414)]);
    let black: Vec<_> = (0..9).filter(|&slot| galaxy_blackens(&p, slot)).collect();
    assert_eq!(black, [1, 2, 3, 6, 8]);
    assert!(!galaxy_blackens(&wearing(&[]), 1));
}

#[test]
fn the_orb_circles_the_hand() {
    let orb = ItemInfo { texture_x: 0, texture_y: 1, ..item(7392, 0, 200) };
    let p = wearing(&[(HAND, MAGES_ORB)]);
    let at = |ms| mages_orb(&p, &orb, [93., 186.], 0., [255; 4], ms).unwrap();
    assert_eq!((at(0).cell, at(0).alignment), ([0, 1], 1));
    // The arm hangs down: 8 px along it and 8 px up again.
    assert!((at(0).anchor[0] - 93.).abs() < 0.01 && (at(0).anchor[1] - 188.).abs() < 0.01);
    // A quarter of 3 s later it is 15 px to the side, with the second set of frames.
    assert!((at(750).anchor[0] - 108.).abs() < 0.01);
    assert_eq!(at(750).cell, [3 + 4, 1]);
    assert_eq!(mages_orb(&wearing(&[]), &orb, [0.; 2], 0., [255; 4], 0), None);
}

#[test]
fn pulses_fade_in_the_next_picture() {
    let rune = item(7652, 19, 5000);
    let alpha = |ms| pulse(&rune, 8, [1, 2, 3, 255], ms).unwrap().tint[3];
    let list: Vec<_> = (0..50).map(|i| alpha(i * 100)).collect();
    assert!(*list.iter().max().unwrap() > 250 && *list.iter().min().unwrap() < 5);
    assert_eq!(alpha(0), alpha(5000));
    assert_eq!(pulse(&rune, 8, [1, 2, 3, 255], 0).unwrap().step, 1);
    // Hats, trousers, shoes, back items and hair do not pulse.
    assert!([0, 2, 3, 6, 7].iter().all(|&slot| pulse(&rune, slot, [255; 4], 0).is_none()));
    assert_eq!(pulse(&item(100, 4, 400), 1, [255; 4], 0), None);
    assert!(pulse(&item(6756, 6, 0), 5, [255; 4], 0).is_some());
    let crossbow = item(10052, 19, 1500);
    let mut faint = (0..15).map(|i| pulse(&crossbow, 5, [255; 4], i * 100).unwrap());
    assert!(faint.all(|p| p.step == 0 && p.tint[3] <= 127));
}

#[test]
fn particles_are_hidden_and_moved() {
    let mut p = wearing(&[]);
    assert!(!particles_hidden(&p, false));
    p.state[0] = 1 << 16;
    assert!(particles_hidden(&p, false));
    p.state[0] = 0;
    p.pose.state = AnimationState::Dead;
    assert!(particles_hidden(&p, true));
    let boxed = wearing(&[(SHIRT, 10048)]);
    assert_eq!([particles_hidden(&boxed, false), particles_hidden(&boxed, true)], [true, false]);

    let mut robot = wearing(&[(SHIRT, 1780)]);
    assert_eq!(particle_offset(&robot, [0., -2.]), [11., -28.]);
    robot.facing_left = true;
    assert_eq!(particle_offset(&robot, [0.; 2]), [-11., -26.]);
    let mut former = wearing(&[(SHOES, 7384)]);
    assert_eq!(particle_offset(&former, [0.; 2]), [0.; 2]);
    former.state[1] = 1 << 19;
    assert_eq!(particle_offset(&former, [0.; 2]), [0., -15.]);
}

#[test]
fn a_seat_moves_particles_to_its_tile() {
    let mut p = wearing(&[]);
    p.position = [64. + 16. - p.size[0] * 0.5 - 3., 96. + 16. - p.size[1] * 0.5 - 1.];
    p.extra.seat = furniture::Seat { sitting: true, tile: [2, 3], item: 0xda, ..Default::default() };
    // The seat is 3 px to the right and 1 px down; its height is 1.
    assert_eq!(particle_offset(&p, [0., -50.]), [3., 1. - 2.5]);
    p.extra.seat.flipped = true;
    assert_eq!(particle_offset(&p, [0.; 2])[0], -3.);
    p.extra.seat.item = 0;
    assert_eq!(particle_offset(&p, [0., -50.]), [0., -50.]);
}
