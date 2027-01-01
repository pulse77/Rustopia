// SPDX-License-Identifier: MIT
use super::*;

const DT: f32 = 1. / 60.;

fn wearing(slot: usize, id: u16) -> (World, Player) {
    let (world, _, mut player) = crate::avatar::tests::scene();
    player.clothing = [0; 9];
    player.clothing[slot] = id;
    player.grounded = true;
    player.velocity = [0.; 2];
    (world, player)
}
fn figure(ms: u64) -> Figure {
    Figure { center: 0., bottom: 0., tint: [255; 4], shadow: false, ms }
}
fn seen(player: &Player, slot: usize, list: &str, ms: u64) -> Vec<([u32; 2], [f32; 2], u8)> {
    let mut out = Vec::new();
    draw(player.clothing[slot], list, player, Motion::of(player), figure(ms), &mut out);
    out.iter().filter(|one| !one.additive).map(|one| (one.cell, one.anchor, one.tint[3])).collect()
}
fn run(world: &World, player: &mut Player, seconds: f32) {
    for n in 0..(seconds / DT).round() as u64 {
        update(player, world, DT, n * 17);
    }
}

#[test]
fn a_crown_shines_up_after_half_a_second() {
    let (world, mut p) = wearing(0, 11822);
    run(&world, &mut p, 0.3);
    assert_eq!(seen(&p, 0, "RenderHat", 0), [([14, 13], [0., -16.], 255)]);
    run(&world, &mut p, 1.2);
    assert_eq!(seen(&p, 0, "RenderHat", 0), [([14, 13], [0., -16.], 255), ([15, 13], [0., -16.], 255)]);
    run(&world, &mut p, 1.1);
    assert_eq!(seen(&p, 0, "RenderHat", 0).len(), 1, "it starts again after two and a half seconds");
    assert!(seen(&p, 0, "RenderBehind", 0).is_empty());
}

#[test]
fn a_light_on_a_shoulder_follows_its_curve() {
    assert_eq!([0., 0.5, 0.75, 1.5, 2.25, 3.].map(|t| curve(SHINE, t)), [0., 0., 0.5, 1., 0.5, 0.]);
    assert_eq!([0.1, 0.3, 0.5, 0.9].map(|t| (curve(EMBERS, t) * 10.).round()), [0., 5., 10., 5.]);
}

#[test]
fn a_hood_falls_back_in_two_steps_and_waits_two_seconds() {
    let mut hood = Hood::default();
    hood.step(true, 16.);
    assert_eq!(hood.cell, 1);
    hood.step(true, 101.);
    assert_eq!(hood.cell, 2);
    hood.step(false, 16.);
    hood.step(false, 1900.);
    assert_eq!(hood.cell, 2, "it stays down for a while");
    hood.step(true, 16.);
    assert_eq!(hood.cell, 2);
    hood.step(false, 16.);
    hood.step(false, 2001.);
    assert_eq!(hood.cell, 0);
}

#[test]
fn aurora_wings_open_with_the_second_jump() {
    let (_, mut p) = wearing(6, AURORA_WINGS);
    assert_eq!(wing_cell(AURORA_WINGS, &p, 200), [1, 1]);
    p.pose.state = AnimationState::Walk;
    assert_eq!([0, 160, 320, 480].map(|ms| wing_cell(AURORA_WINGS, &p, ms)), [[1, 1], [0, 1], [1, 0], [1, 1]]);
    p.pose.state = AnimationState::Air;
    p.grounded = false;
    p.set_jumps(1);
    assert_eq!(wing_cell(AURORA_WINGS, &p, 160), [0, 1]);
    p.set_jumps(2);
    assert_eq!(wing_cell(AURORA_WINGS, &p, 160), [0, 0]);
    let cells: Vec<_> = seen(&p, 6, "RenderBackpack", 0).into_iter().map(|one| (one.0, one.1)).collect();
    let (left, right) = ([-40., -15.], [40., -15.]);
    assert_eq!(cells, [([0, 0], left), ([2, 0], left), ([0, 0], right), ([2, 0], right)]);
}

#[test]
fn wings_send_out_more_the_wider_they_are() {
    let (world, mut p) = wearing(6, ROBOTIC_WINGS);
    update(&mut p, &world, DT, 0);
    let held = |p: &Player| match p.v2.orders() {
        [crate::particle_v2::Order::Hold(_, recipe, emit)] => (recipe.kind, emit.angle),
        other => panic!("{} orders", other.len()),
    };
    assert_eq!(held(&p), (162, 0.));
    let (world, mut p) = wearing(6, DARK_WINGS);
    p.pose.state = AnimationState::Air;
    p.set_jumps(2);
    update(&mut p, &world, DT, 0);
    assert_eq!(held(&p), (116, 3.));
}

#[test]
fn hair_stands_up_near_a_block_that_charges_it() {
    let (mut world, mut p) = wearing(7, STATIC_HAIR);
    for tile in &mut world.tiles {
        (tile.foreground, tile.background) = (0, 0);
    }
    update(&mut p, &world, DT, 0);
    assert_eq!(seen(&p, 7, "RenderHair", 1)[0].0, [0, 1]);
    let at = [p.position[0] + p.size[0] * 0.5, p.position[1] + p.size[1] * 0.5].map(|v| (v / 32.) as i32);
    let near = crate::interaction::index(&world, at).unwrap();
    world.tiles[near].foreground = 5204;
    update(&mut p, &world, DT, 0);
    assert_eq!([0, 1, 2].map(|ms| seen(&p, 7, "RenderHair", ms)[0].0), [[1, 1], [2, 1], [3, 1]]);
}

#[test]
fn chest_pieces_know_which_side_of_the_body_they_are_on() {
    let (world, mut p) = wearing(8, SHOWMAN);
    update(&mut p, &world, DT, 0);
    assert_eq!(seen(&p, 8, "RenderChestBackItem", 100), [([7, 12], [1.5, 0.], 255)]);
    assert_eq!(seen(&p, 8, "RenderChestItem", 100), [([8, 31], [0., 0.], 255)]);
    p.clothing[8] = MANTLE;
    assert_eq!(seen(&p, 8, "RenderChestBackItem", 0).len(), 2);
    assert_eq!(seen(&p, 8, "RenderChestItem", 0).len(), 1);
}

#[test]
fn some_shoes_keep_to_one_cell() {
    let (_, mut p) = wearing(3, HIP_HOPS);
    assert!(one_cell(HIP_HOPS) && one_cell(WIDE_SHOES) && !one_cell(11164));
    p.facing_left = true;
    assert_eq!(shoes_ahead(&p), -2.);
    p.clothing[3] = ROLLERS;
    assert!(rests(&p) && roller_light(&p, figure(0), false).is_none());
    p.pose.state = AnimationState::Emote(crate::emotes::Emote::Dance);
    let light = roller_light(&p, figure(150), false).unwrap();
    assert_eq!((light.cell, light.anchor), ([5, 11], [-4., 10.]));
    p.pose.state = AnimationState::Walk;
    assert!(!rests(&p));
}

/// Each item that replaces its picture draws something in some step, except the one that is only
/// particles.
#[test]
fn nothing_disappears() {
    let slots = [
        (0, 11820), (0, 11826), (0, HOOD), (0, HOOD_2), (0, FEDORA), (0, SMORES), (1, TUNIC), (6, AURORA_WINGS),
        (6, DARK_WINGS), (6, ROBOTIC_WINGS), (6, SQUIRREL), (6, TEA_BASKET), (6, LEOPARD_SHAWL), (7, STATIC_HAIR),
        (8, DIAMOND_PAULDRONS), (8, VOLCANIC), (8, VOLCANIC_BLUE), (8, MANTLE), (8, SHOWMAN),
    ];
    for (slot, id) in slots {
        let (world, mut p) = wearing(slot, id);
        update(&mut p, &world, DT, 0);
        let lists = ["RenderHat", "RenderHair", "RenderShirt", "RenderBackpack", "RenderChestItem"];
        assert!(replaces(id) && lists.iter().any(|list| !seen(&p, slot, list, 0).is_empty()), "{id}");
    }
}

#[test]
fn punching_hair_plays_after_five_still_seconds() {
    let (world, mut p) = wearing(7, 9462);
    run(&world, &mut p, 4.9);
    assert_eq!(seen(&p, 7, "RenderHair", 0), [([0, 0], [0., 0.], 255)]);
    assert!(p.v2.held.iter().all(|(_, emit)| emit.kind == 0x156));
    assert!(p.v2.once.is_empty());
    run(&world, &mut p, 0.2);
    let cell = seen(&p, 7, "RenderHair", 0)[0].0;
    assert!(matches!(cell, [2 | 4 | 6, 0]), "{cell:?}");
    assert_eq!(p.v2.once.iter().map(|emit| emit.kind).collect::<Vec<_>>(), [0x151]);
    p.velocity[0] = 50.;
    run(&world, &mut p, 0.1);
    assert_eq!(seen(&p, 7, "RenderHair", 0)[0].0, [0, 0]);
}

#[test]
fn boosted_boots_burn_in_the_air_and_for_five_seconds_after() {
    let mut p = crate::avatar::tests::scene().2;
    p.clothing[3] = BOOSTED_BOOTS;
    p.grounded = true;
    crate::clothing::late_emitters::update(&mut p, 0.1);
    assert!(thruster(&p, figure(0), false).is_none());
    p.grounded = false;
    crate::clothing::late_emitters::update(&mut p, 0.1);
    p.grounded = true;
    let flame = thruster(&p, figure(50), false).unwrap();
    assert_eq!((flame.cell, flame.asset), ([27, 10], PARTICLES10));
    for _ in 0..51 {
        crate::clothing::late_emitters::update(&mut p, 0.1);
    }
    assert!(thruster(&p, figure(50), true).is_none());
}
