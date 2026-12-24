// SPDX-License-Identifier: MIT
use super::*;

/// The avatar on row 4 of the fixture, and the tile that its middle is in.
fn standing() -> (World, Player, usize) {
    let (world, _, mut player) = crate::avatar::tests::scene();
    player.position = [64., 4. * 32. - player.size[1]];
    player.grounded = true;
    let over = crate::hazards::center_tile(&world, player.position, player.size).unwrap();
    (world, player, over)
}
fn kinds(emits: &[Emit]) -> Vec<u32> {
    emits.iter().map(|e| e.kind).collect()
}

#[test]
fn plants_puff_once_per_visit() {
    for (id, kind, dy) in [(7046, 0x5f, 0.), (7990, 0xda, 0.), (7444, 0xa1, 16.), (13138, 0x5fa, 16.)] {
        let (mut world, mut player, over) = standing();
        world.tiles[over].foreground = id;
        let mut steps = StepEmitters::default();
        let width = world.width as usize;
        let middle = [(over % width) as f32 * 32. + 16., (over / width) as f32 * 32. + 16. + dy];
        assert_eq!(steps.update(&world, &player), [Emit::new(kind, middle)], "tile {id}");
        assert!(steps.update(&world, &player).is_empty());
        // Away and back.
        player.position[0] += 64.;
        assert!(steps.update(&world, &player).is_empty());
        player.position[0] -= 64.;
        assert_eq!(kinds(&steps.update(&world, &player)), [kind]);
        steps.clear();
        assert_eq!(kinds(&steps.update(&world, &player)), [kind]);
    }
}

#[test]
fn a_block_under_the_feet_puffs_when_landed_on() {
    let (mut world, mut player, over) = standing();
    world.tiles[over + world.width as usize].foreground = UNDERFOOT;
    let mut steps = StepEmitters::default();
    player.grounded = false;
    assert!(steps.update(&world, &player).is_empty());
    player.grounded = true;
    assert_eq!(kinds(&steps.update(&world, &player)), [0x31]);
    // A jump on the spot does not count as leaving it.
    for grounded in [true, false, true] {
        player.grounded = grounded;
        assert!(steps.update(&world, &player).is_empty());
    }
}

#[test]
fn a_ridden_burrito_steams_and_a_projector_sparks_now_and_then() {
    let (mut world, mut player, over) = standing();
    let mut steps = StepEmitters::default();
    world.tiles[over].foreground = BURRITO;
    assert!(steps.update(&world, &player).is_empty());
    player.extra.seat.sitting = true;
    for _ in 0..3 {
        assert_eq!(kinds(&steps.update(&world, &player)), [0x15a]);
    }
    world.tiles[over].foreground = PROJECTOR;
    let sparks: usize = (0..1000).map(|_| steps.update(&world, &player).len()).sum();
    assert!((50..200).contains(&sparks), "{sparks}");
}
