// SPDX-License-Identifier: MIT
use super::*;

/// The step of the runs of the original these numbers are from.
const DT: f32 = 0.025;

fn still() -> Motion {
    Motion { on_ground: true, ..Motion::default() }
}
fn walking() -> Motion {
    Motion { velocity: [250., 0.], ..still() }
}
fn flying(speed: f32) -> Motion {
    Motion { velocity: [0., speed], ..Motion::default() }
}
fn punching() -> Motion {
    Motion { punching: true, ..still() }
}
fn run(state: &mut State, m: Motion, steps: usize) {
    // Once: those runs drew no shadow.
    (0..steps).for_each(|_| (state.step(m, DT), state.step_drawn(m, DT)).1);
}
fn drawn(id: u16, list: &str, state: &State, m: Motion, ms: u64) -> Vec<Sprite<'static>> {
    let mut player = crate::avatar::tests::scene().2;
    player.clothing = [0; 9];
    player.clothing_punches.animated = state.clone();
    let fig = Figure { center: 0., bottom: 0., tint: [255; 4], shadow: false, ms };
    let mut out = Vec::new();
    draw(id, list, &player, m, fig, &mut out);
    out
}
fn cells(id: u16, list: &str, state: &State, m: Motion, ms: u64) -> Vec<[u32; 2]> {
    drawn(id, list, state, m, ms).iter().map(|one| one.cell).collect()
}
fn near(a: [f32; 2], b: [f32; 2], by: f32) -> bool {
    (a[0] - b[0]).abs() <= by && (a[1] - b[1]).abs() <= by
}

#[test]
fn petals_close_for_a_punch_and_turn_in_the_air() {
    let mut s = State::default();
    run(&mut s, punching(), 20);
    let all = drawn(PETALS, "RenderAura", &s, punching(), 0);
    assert_eq!(all.len(), 10);
    assert_eq!((all[0].cell, all[1].cell, all[6].cell), ([15, 1], [16, 1], [15, 3]));
    assert!(near(all[0].anchor, [0., -41.], 0.1) && near(all[2].anchor, [-19., -30.], 0.1));
    assert!(near(all[6].anchor, [-16., -4.], 0.1) && all[6].angle == 225.);
    assert_eq!(all[1].tint[3], 255);
    // After it they open for a second and a half while the glow fades.
    run(&mut s, still(), 40);
    let all = drawn(PETALS, "RenderAura", &s, still(), 0);
    assert!(all[0].anchor[1] < -46. && all[1].tint[3] < 10, "{all:?}");
    // 320 degrees in a second, around a point of their own.
    run(&mut s, flying(-200.), 5);
    let all = drawn(PETALS_2, "RenderAura", &s, flying(-200.), 0);
    assert!(near(all[0].anchor, [24.4, -47.1], 0.1) && (all[0].angle - 40.).abs() < 0.1, "{all:?}");
    assert_eq!(all[0].cell, [15, 2]);
    run(&mut s, still(), 1);
    assert_eq!(s.petals.bloom, Bloom::Closes);
}

#[test]
fn wings_of_glory_stay_lit_for_five_seconds() {
    let mut s = State::default();
    let wing = |s: &State, m: Motion| cells(GLORY, "RenderBackpack", s, m, 0)[0];
    assert_eq!(wing(&s, still()), [0, 0]);
    assert_eq!(wing(&s, flying(1.)), [8, 0]);
    run(&mut s, punching(), 5);
    assert_eq!(wing(&s, punching()), [9, 1]);
    run(&mut s, still(), 30);
    assert_eq!(wing(&s, still()), [0, 1]);
    assert_eq!(wing(&s, flying(1.)), [12, 0]);
    run(&mut s, still(), 199);
    assert!(matches!(s.glory, Glory::Fades(_)), "{:?}", s.glory);
    assert_eq!(wing(&s, still()), [15, 1]);
    run(&mut s, still(), 33);
    assert_eq!(wing(&s, still()), [0, 0]);
    let pair = drawn(GLORY_2, "RenderBackpack", &s, still(), 100);
    assert_eq!((pair[0].cell, pair[0].flipped, pair[1].flipped), ([1, 2], false, true));
}

#[test]
fn lit_wings_of_glory_make_their_wearer_white_for_a_moment() {
    let mut p = crate::avatar::tests::scene().2;
    p.clothing = [0; 9];
    p.clothing[6] = GLORY;
    assert!(!blinks(&p));
    p.clothing_punches.animated.glory = Glory::Lit(250.);
    assert!(blinks(&p) && crate::thrown_items::own_tone(&p).is_some());
    p.clothing_punches.animated.glory = Glory::Lit(301.);
    assert!(!blinks(&p));
}

#[test]
fn a_hover_cloak_is_left_behind_and_flares_when_its_wearer_stops() {
    let mut s = State::default();
    run(&mut s, walking(), 5);
    let all = drawn(HOVER_CLOAK, "RenderBackpack", &s, walking(), 0);
    assert_eq!(all.iter().map(|one| one.anchor).collect::<Vec<_>>(), [[-36., 0.]]);
    assert!(drawn(HOVER_CLOAK, "RenderFrontpack", &s, walking(), 0).is_empty());
    let all = drawn(HOVER_CLOAK, "RenderBackpack", &s, flying(200.), 0);
    assert_eq!(all[0].anchor, [0., -36.]);
    run(&mut s, still(), 40);
    let all = drawn(HOVER_CLOAK, "RenderFrontpack", &s, still(), 0);
    assert_eq!((all.len(), all[0].tint, all[0].additive), (17, [127, 127, 127, 127], true));
    assert!(!all[8].additive && near(all[1].anchor, [0., std::f32::consts::SQRT_2], 0.01));
    run(&mut s, still(), 40);
    assert_eq!(drawn(HOVER_CLOAK, "RenderFrontpack", &s, still(), 0).len(), 1);
}

#[test]
fn jellyfish_come_together_for_a_punch() {
    let mut s = State::default();
    let all = drawn(JELLYFISH, "RenderInFront", &s, still(), 0);
    assert_eq!(all.iter().map(|one| one.anchor).collect::<Vec<_>>(), JELLY_REST);
    run(&mut s, punching(), 24);
    let all = drawn(JELLYFISH, "RenderInFront", &s, punching(), 100);
    assert!(all.iter().all(|one| near(one.anchor, [24., -16.], 0.3) && one.cell == [11, 17]));
    assert_eq!(all.iter().map(|one| one.angle.round()).collect::<Vec<_>>(), [315., 225., 270.]);
    run(&mut s, walking(), 60);
    let all = drawn(JELLYFISH, "RenderInFront", &s, walking(), 200);
    assert!(near(all[0].anchor, [-6., -32.], 0.1) && all[0].angle == 15. && all[0].cell == [11, 17]);
}

#[test]
fn what_hangs_on_the_wearer_follows_their_walk() {
    let mut player = crate::avatar::tests::scene().2;
    let fig = Figure { center: 0., bottom: 0., tint: [255; 4], shadow: false, ms: 0 };
    let mut moved = |id: u16, list: &str, s: &State, m: Motion| {
        player.clothing_punches.animated = s.clone();
        let mut one = vec![Sprite::new("", [0, 4], [fig.center, fig.bottom], 2, fig.tint)];
        adjust(id, list, &player, m, 250, &mut one);
        one[0]
    };
    let mut s = State::default();
    run(&mut s, walking(), 20);
    let head = moved(PUMPKIN, "RenderHat", &s, walking());
    assert_eq!((head.anchor[0], head.angle, head.alignment), (-16., -30., 1));
    assert_eq!(moved(WIND_SURFER, "RenderBehind", &s, walking()).angle, 350.);
    // It swings to the other side first, and hangs still after 0.8 seconds.
    run(&mut s, still(), 5);
    let head = moved(PUMPKIN, "RenderHat", &s, still());
    assert!((head.anchor[0] - 13.4).abs() < 0.3 && head.angle > 24., "{head:?}");
    run(&mut s, still(), 30);
    assert_eq!(moved(PUMPKIN, "RenderHat", &s, still()).angle, 0.);
    assert_eq!(moved(WIND_SURFER, "RenderBehind", &s, still()).angle, 0.);
    // The horse shakes its head after two seconds.
    assert_eq!(moved(ZOMBIE_HORSE, "RenderShoes", &s, still()).cell, [0, 4]);
    run(&mut s, still(), 50);
    assert_eq!(moved(ZOMBIE_HORSE, "RenderShoes", &s, still()).cell, [3, 4]);
}

#[test]
fn a_scarf_unrolls_in_a_long_walk() {
    let mut s = State::default();
    assert_eq!(cells(SCARF, "RenderChestItem", &s, still(), 300), [[3, 0], [1, 5]]);
    run(&mut s, walking(), 10);
    assert_eq!(cells(SCARF, "RenderChestItem", &s, walking(), 0)[0], [8, 1]);
    run(&mut s, walking(), 160);
    let long = drawn(SCARF, "RenderChestItem", &s, walking(), 0);
    assert_eq!((long[0].scale, long[0].anchor), ([3., 1.], [-55., 0.]));
    run(&mut s, flying(-1.), 1);
    assert_eq!(cells(SCARF, "RenderChestItem", &s, flying(-1.), 0)[0], [10, 1]);
    run(&mut s, still(), 1);
    assert_eq!(s.scarf.flow, Flow::Hangs);
}

#[test]
fn signs_gather_for_a_punch_and_go_on_circling_after_it() {
    let mut signs = Signs::default();
    for _ in 0..4 {
        signs.step(SIGNS, true, DT);
    }
    assert!(signs.at.unwrap().iter().take(3).all(|&at| near(at, [0., -16.], 0.1)), "{signs:?}");
    for _ in 0..6 {
        signs.step(SIGNS, true, DT);
    }
    let (_, _, spread, _) = places(SIGNS);
    assert!(signs.at.unwrap().iter().zip(spread).take(3).all(|(&a, b)| near(a, b, 0.1)), "{signs:?}");
    for _ in 0..5 {
        signs.step(SIGNS, false, DT);
    }
    assert_eq!(signs.sign, Sign::Circle);
    let at = signs.at.unwrap();
    signs.step(SIGNS, false, DT);
    assert_ne!(signs.at.unwrap(), at);
}

#[test]
fn a_covered_cape_closes_after_two_seconds_of_rest() {
    let mut player = crate::avatar::tests::scene().2;
    player.clothing = [0; 9];
    player.clothing[6] = COVERED_CAPES[0];
    (player.grounded, player.velocity) = (true, [0.; 2]);
    (0..79).for_each(|_| update(&mut player, DT));
    assert!(player.pending_sounds.is_empty());
    (0..2).for_each(|_| update(&mut player, DT));
    assert_eq!(player.pending_sounds.len(), 1);
    let mut all = vec![Sprite::new("", [2, 0], [0.; 2], 2, [255; 4])];
    adjust(COVERED_CAPES[0], "RenderFrontpack", &player, still(), 0, &mut all);
    assert_eq!(all.iter().map(|one| one.cell[0]).collect::<Vec<_>>(), [2, 4]);
    // Without such an item nothing is remembered.
    player.clothing[6] = 0;
    update(&mut player, DT);
    assert_eq!(player.clothing_punches.animated, State::default());
}

#[test]
fn lights_come_with_a_punch_and_fade_after_it() {
    let mut s = State::default();
    for (id, list) in [(GLOWING_HAT, "RenderHat"), (TORNADO, "RenderBehind"), (MIRROR, "RenderInFront")] {
        assert!(drawn(id, list, &s, still(), 250).is_empty(), "{id}");
    }
    run(&mut s, punching(), 40);
    for (id, list) in [(GLOWING_HAT, "RenderHat"), (TORNADO, "RenderBehind"), (MIRROR, "RenderInFront")] {
        assert_eq!(drawn(id, list, &s, punching(), 250).len(), 1, "{id}");
    }
    assert_eq!(s.drone(), Some(4));
    run(&mut s, still(), 60);
    assert_eq!((s.hat, s.storm, s.mirror, s.drone()), (0., 0., 0., None));
}

#[test]
fn a_chained_blade_flies_to_the_target_and_back() {
    let mut s = State { target: [0.; 2], ..State::default() };
    assert!(drawn(CHAIN_SCARF, "RenderInFront", &s, still(), 0).is_empty());
    run(&mut s, punching(), 8);
    assert_eq!(s.blade, 1.);
    assert_eq!(cells(CHAIN_SCARF_2, "RenderInFront", &s, punching(), 0), [[15, 10]]);
    run(&mut s, still(), 8);
    assert_eq!(s.blade, 0.);
}

#[test]
fn halos_have_three_rings_that_trail_behind() {
    let s = State::default();
    let calm = drawn(HALO, "RenderAura", &s, still(), 0);
    assert_eq!(calm.iter().map(|one| one.cell).collect::<Vec<_>>(), [[0, 3], [0, 2], [0, 1]]);
    let moves = drawn(HALO, "RenderAura", &s, walking(), 0);
    assert_eq!(moves.iter().map(|one| one.anchor[0]).collect::<Vec<_>>(), [-5., -2.5, 0.]);
}

#[test]
fn a_harvest_hood_falls_back_in_three_steps() {
    let mut s = State::default();
    let hat = |s: &State| cells(HARVEST_HOOD, "RenderHat", s, still(), 0);
    run(&mut s, still(), 20);
    assert_eq!(hat(&s), [[15, 7]]);
    run(&mut s, walking(), 1);
    assert_eq!(hat(&s), [[15, 7]]);
    run(&mut s, walking(), 5);
    assert_eq!(hat(&s), [[16, 7]]);
    run(&mut s, walking(), 20);
    assert_eq!(hat(&s), [[17, 7]]);
    run(&mut s, still(), 1);
    assert_eq!(hat(&s), [[17, 7]]);
    run(&mut s, still(), 12);
    assert_eq!(hat(&s), [[15, 7]]);
}

#[test]
fn a_snowboard_lies_on_its_snow() {
    let snow = drawn(SNOWBOARD, "RenderInFront", &State::default(), still(), 0);
    let mut player = crate::avatar::tests::scene().2;
    player.clothing = [0; 9];
    let lift = crate::avatar_render::body_lift_at(&player, 0);
    assert!(snow.len() == 2 && snow.iter().all(|one| one.anchor[1] == -lift));
}

#[test]
fn other_wings_of_glory_start_unlit() {
    let mut p = crate::avatar::tests::scene().2;
    p.clothing[6] = GLORY;
    update(&mut p, DT);
    p.clothing_punches.animated.glory = Glory::Lit(1000.);
    update(&mut p, DT);
    assert!(matches!(p.clothing_punches.animated.glory, Glory::Lit(_)));
    p.clothing[6] = GLORY_2;
    update(&mut p, DT);
    assert!(matches!(p.clothing_punches.animated.glory, Glory::Plain));
}
