// SPDX-License-Identifier: MIT
use super::*;

const DT: f32 = 1. / 60.;

fn still() -> Motion {
    Motion { on_ground: true, ..Motion::default() }
}
fn walking() -> Motion {
    Motion { velocity: [120., 0.], ..still() }
}
fn rising() -> Motion {
    Motion { velocity: [0., -200.], ..Motion::default() }
}
fn falling() -> Motion {
    Motion { velocity: [0., 200.], ..Motion::default() }
}
fn punching() -> Motion {
    Motion { punching: true, ..still() }
}
const BODY: Body = Body { middle: 100., bottom: 200., dir: 1., scale: [1.; 2], lift: 0. };

fn run(state: &mut State, m: Motion, seconds: f32) {
    for _ in 0..(seconds / DT).round() as usize {
        state.step(m, BODY, DT);
        // Once: the numbers here are from a recorder that draws no shadow.
        state.step_drawn(m, DT);
    }
}
/// Cells, and alpha from 0 to 255, of what one step draws.
fn seen(id: u16, list: &str, state: State, m: Motion, ms: u64) -> Vec<([u32; 2], u8)> {
    let mut player = crate::avatar::tests::scene().2;
    player.clothing_punches.timed = state;
    let fig = Figure { center: 0., bottom: 0., tint: [255; 4], shadow: false, ms };
    let mut out = Vec::new();
    draw(id, list, &player, m, fig, &mut out);
    out.iter().map(|one| (one.cell, one.tint[3])).collect()
}

#[test]
fn a_shawl_folds_once_when_its_wearer_sets_off_and_once_when_they_stop() {
    let mut s = State::default();
    let back = |s, m| seen(HARVEST_SHAWL, "RenderBackpack", s, m, 200);
    // Somebody who has stood for a while shows the moving cape.
    assert_eq!(back(s, still()), [([1, 24], 255)]);
    run(&mut s, walking(), DT);
    assert_eq!(back(s, walking()), [([0, 2], 255)]);
    run(&mut s, walking(), 0.1);
    assert_eq!(back(s, walking()), [([4, 2], 255)]);
    run(&mut s, walking(), 0.1);
    assert!(back(s, walking()).is_empty());
    run(&mut s, still(), DT);
    assert_eq!(back(s, still()), [([6, 2], 255)]);
    run(&mut s, still(), 0.5);
    assert_eq!(back(s, still()), [([0, 24], 255)], "it rests for three seconds");
    run(&mut s, still(), 3.);
    assert_eq!(back(s, still()), [([1, 24], 255)]);
    assert_eq!(back(s, punching()), [([0, 24], 255)]);
}

#[test]
fn a_glow_fades_after_the_punch_and_a_new_punch_waits_for_it() {
    let mut glow = Breath { level: 0., up: false };
    let mut go = |punching, steps| {
        (0..steps).for_each(|_| glow.step(punching, 0.125));
        glow.level * 8.
    };
    assert_eq!(go(true, 1), 0.);
    assert_eq!(go(true, 5), 5.);
    assert_eq!(go(false, 1), 6.);
    assert_eq!(go(false, 2), 4.);
    assert_eq!(go(true, 3), 1.);
    assert_eq!(go(true, 4), 3.);
    assert_eq!(go(false, 20), 0.);
}

#[test]
fn wings_open_while_rising_and_close_while_falling() {
    let mut s = State::default();
    let back = |s, m| seen(FALL_WINGS, "RenderBackpack", s, m, 0);
    assert_eq!(back(s, still()), [([1, 4], 255); 2]);
    run(&mut s, rising(), 1.);
    assert_eq!(back(s, rising()), [([7, 3], 255); 2]);
    run(&mut s, falling(), 0.15);
    assert_eq!(back(s, falling()), [([6, 3], 255); 2]);
    run(&mut s, falling(), 1.);
    assert_eq!(back(s, falling()), [([1, 3], 255); 2]);
    run(&mut s, punching(), 1.);
    assert_eq!(back(s, punching()), [([4, 3], 255); 2]);
    run(&mut s, still(), 7. * DT);
    assert_eq!(back(s, still()), [([3, 3], 255); 2], "the punch runs backwards");
    run(&mut s, still(), 1.);
    assert_eq!(back(s, still()), [([1, 4], 255); 2]);
}

#[test]
fn walking_wings_go_round() {
    let mut s = State::default();
    let mut cells = Vec::new();
    for _ in 0..150 {
        s.step_drawn(walking(), DT);
        cells.push(s.wings.frame);
    }
    cells.dedup();
    assert_eq!(cells[..7], [0, 1, 2, 3, 4, 0, 1]);
}

#[test]
fn the_demon_and_the_wave_rise_for_a_second_and_sink_again() {
    let mut s = State::default();
    assert!(seen(DEMON, "RenderChestItem", s, still(), 0).is_empty());
    run(&mut s, punching(), 0.6);
    assert_eq!(seen(DEMON, "RenderChestItem", s, punching(), 0), [([2, 3], 255)]);
    assert_eq!(seen(NEPTUNES_CROWN, "RenderBehind", s, punching(), 0), [([2, 14], 255)]);
    run(&mut s, punching(), 0.6);
    assert_eq!(seen(DEMON, "RenderChestItem", s, punching(), 100), [([4, 3], 255)]);
    assert_eq!(seen(NEPTUNES_CROWN, "RenderInFront", s, punching(), 100), [([9, 15], 255)]);
    run(&mut s, still(), 0.9);
    assert_eq!(seen(DEMON, "RenderChestItem", s, still(), 0), [([0, 3], 255)]);
    run(&mut s, still(), 0.3);
    assert!(seen(DEMON, "RenderChestItem", s, still(), 0).is_empty());
}

#[test]
fn the_crown_of_the_eagle_is_always_above_it() {
    let mut s = State::default();
    run(&mut s, punching(), 0.15);
    assert_eq!(seen(EAGLE_CROWN, "RenderHat", s, punching(), 0), [([7, 3], 255), ([4, 29], 255)]);
    run(&mut s, rising(), 0.25);
    assert_eq!(seen(EAGLE_CROWN, "RenderHat", s, rising(), 0), [([6, 7], 255), ([4, 29], 255)]);
}

#[test]
fn the_clock_shows_one_ring_per_jump() {
    let mut s = State::default();
    // The very first ring grows from nothing, so it takes three times as long.
    run(&mut s, rising(), 1.);
    assert!((s.clock.jump.unwrap() - 1.).abs() < 0.03);
    run(&mut s, rising(), 0.6);
    assert_eq!(s.clock.jump, None);
    run(&mut s, still(), 0.1);
    run(&mut s, rising(), 0.2);
    let grown = s.clock.jump.unwrap();
    assert!((grown - 1.2).abs() < 0.03, "{grown}");
    // Four pictures of the clock and its four glowing lights.
    assert_eq!(seen(STEAMPUNK_CLOCK, "RenderAura", s, rising(), 0).len(), 8);
    run(&mut s, rising(), 1.);
    assert_eq!(s.clock.jump, None);
    run(&mut s, falling(), 0.5);
    assert!((s.clock.fall.unwrap() - 1.25).abs() < 0.03);
    // 3.3 seconds in the air at 150 degrees each, more than a full turn.
    assert!((s.clock.angle - 135.).abs() < 10., "{}", s.clock.angle);
}

#[test]
fn the_hand_follows_hides_in_the_air_and_holds_a_falling_wearer() {
    let mut s = State::default();
    run(&mut s, still(), 1.);
    assert_eq!(s.hand.grip, Grip::Idle);
    assert_eq!(s.hand.at, Some([84., 200.]));
    run(&mut s, walking(), 0.2);
    assert_eq!(s.hand.grip, Grip::Idle, "it learns of it twenty updates later");
    run(&mut s, walking(), 0.3);
    assert_eq!(s.hand.grip, Grip::Walk);
    run(&mut s, rising(), 0.1);
    assert_eq!(s.hand.grip, Grip::Hidden);
    run(&mut s, falling(), 0.1);
    assert_eq!(s.hand.grip, Grip::Enter);
    run(&mut s, falling(), 0.3);
    assert_eq!(s.hand.grip, Grip::Above);
    assert_eq!(seen(HELPING_HAND, "RenderBackpack", s, falling(), 0), [([1, 6], 255)]);
    // A jump in the air.
    run(&mut s, rising(), 0.1);
    assert_eq!(s.hand.grip, Grip::Leave);
    run(&mut s, rising(), 0.6);
    assert_eq!(s.hand.grip, Grip::Hidden);
    run(&mut s, still(), 0.1);
    assert_eq!(s.hand.grip, Grip::Idle);
}

#[test]
fn owls_shine_while_their_wearer_punches_and_dim_afterwards() {
    let mut s = State::default();
    let hat = |s, m| seen(OWL_CROWN, "RenderHat", s, m, 0);
    assert!(hat(s, still()).is_empty());
    run(&mut s, punching(), 0.2);
    assert_eq!(hat(s, punching()), [([8, 16], 255)]);
    run(&mut s, still(), 1.);
    assert!(hat(s, still()).is_empty());
    assert_eq!(seen(OWL_CROWN, "RenderAura", s, still(), 0), [([0, 10], 76); 2]);
    run(&mut s, still(), 1.);
    assert_eq!(hat(s, still()), [([8, 16], 255)]);
}

#[test]
fn every_item_loads_the_sheets_it_draws_from() {
    let moments = [still(), walking(), rising(), falling(), punching()];
    let steps = [
        "RenderAura",
        "RenderBehind",
        "RenderBackpack",
        "RenderChestItem",
        "RenderFrontpack",
        "RenderHat",
        "RenderInFront",
        "RenderShoes",
    ];
    for id in (10_000..14_000).filter(|&id| !sheets(id).is_empty()) {
        let (mut s, mut drawn) = (State::default(), 0);
        for m in moments.into_iter().flat_map(|m| [m; 30]) {
            run(&mut s, m, 0.05);
            s.soul.step(m.punching, 0.05);
            let mut player = crate::avatar::tests::scene().2;
            player.clothing_punches.timed = s;
            let fig = Figure { center: 0., bottom: 0., tint: [255; 4], shadow: false, ms: 1000 };
            let mut out = Vec::new();
            steps.iter().for_each(|list| draw(id, list, &player, m, fig, &mut out));
            drawn += out.len();
            assert!(out.iter().all(|one| sheets(id).contains(&one.asset)), "{id}");
        }
        assert!(drawn > 0, "{id}");
    }
}

#[test]
fn scorched_wings_burn_only_off_the_ground_and_in_a_punch() {
    let mut s = State::default();
    let back = |s, m| seen(SCORCHED_WINGS, "RenderBackpack", s, m, 0)[0].0;
    run(&mut s, walking(), 1.);
    assert_eq!(back(s, walking()), [9, 14]);
    for (m, cells) in [(rising(), 6..16), (falling(), 9..13), (punching(), 6..16)] {
        run(&mut s, m, 1.);
        let [x, y] = back(s, m);
        assert!(y == 15 && cells.contains(&x), "{x}");
    }
    run(&mut s, still(), 2.);
    assert_eq!(back(s, still()), [9, 14]);
}
