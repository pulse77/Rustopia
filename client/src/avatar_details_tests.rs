// SPDX-License-Identifier: MIT
use super::*;

const fn ms(v: u64) -> Duration {
    Duration::from_millis(v)
}

#[test]
fn only_moderators_see_invisible_players() {
    let (_, _, mut player) = crate::avatar::tests::scene();
    let mut viewer = player.clone();
    player.local = false;
    assert!(seen_by(&player, None));
    player.invisible = true;
    assert!(!seen_by(&player, None));
    assert!(!seen_by(&player, Some(&viewer)));
    viewer.extra.is_mod = true;
    assert!(seen_by(&player, Some(&viewer)));
    player.extra.is_super_mod = true;
    assert!(!seen_by(&player, Some(&viewer)));
    viewer.extra.is_super_mod = true;
    assert!(seen_by(&player, Some(&viewer)));
    player.local = true;
    assert!(seen_by(&player, None));
}

#[test]
fn names_need_a_place_in_the_world() {
    let (world, _, mut player) = crate::avatar::tests::scene();
    let edge = world.width as f32 * 32.;
    for (x, shown) in [(0., true), (edge, true), (-1., false), (edge + 1., false)] {
        player.position = [x, 0.];
        assert_eq!(label_shown(&player, None, &world), shown, "{x}");
    }
    player.position = [0., -0.5];
    assert!(!label_shown(&player, None, &world));
}

#[test]
fn the_clothes_sound_needs_its_number() {
    assert!(clothes_sound([0., 1., 0.]));
    assert!(!clothes_sound([5., 0., 1.]));
}

#[test]
fn one_door_needs_its_key() {
    assert!(may_use_door(12, 0));
    assert!(may_use_door(9358, 9356));
    assert!(!may_use_door(9358, 0));
}

#[test]
fn a_door_holds_movement_until_the_player_is_free() {
    let mut door = DoorUse::default();
    assert!(!door.holds_movement(1));
    assert!(!door.end(ms(0)));
    door.start(ms(0), false);
    assert!(door.message(ms(100)).is_none());
    assert!(door.holds_movement(1));
    assert!(!door.holds_movement(0));
    assert!(door.end(ms(50)));
    assert!(!door.holds_movement(1));
    assert!(!door.end(ms(60)));
}

#[test]
fn the_message_fades_and_its_dots_run() {
    let mut door = DoorUse::default();
    door.start(ms(1000), true);
    let text = |d: &DoorUse, at| d.message(ms(at)).unwrap().0;
    assert_eq!(text(&door, 1000), "Entering world");
    assert_eq!(text(&door, 1300), "Entering world.");
    assert_eq!(text(&door, 1900), "Entering world...");
    assert_eq!(text(&door, 2200), "Entering world");
    assert_eq!(door.message(ms(1000)).unwrap().1, 0.);
    assert!((door.message(ms(1250)).unwrap().1 - 0.5).abs() < 0.001);
    assert_eq!(door.message(ms(1500)).unwrap().1, 1.);
    door.end(ms(3000));
    door.end(ms(3500));
    assert!((door.message(ms(3300)).unwrap().1 - 0.5).abs() < 0.001);
    assert!(door.message(ms(3600)).is_none());
}

/// The fixture with item 1 turning under foot, and the avatar standing on row 4.
fn standing() -> (World, ItemDatabase, Player, usize) {
    let (world, mut items, mut player) = crate::avatar::tests::scene();
    items.records[1].visual_effect = STEP_SPIN;
    player.position = [64., 4. * 32. - player.size[1]];
    player.velocity = [0.; 2];
    let over = crate::hazards::center_tile(&world, player.position, player.size).unwrap();
    assert_eq!(world.tiles[over + world.width as usize].foreground, 1);
    (world, items, player, over)
}

#[test]
fn a_walked_on_block_turns_the_way_of_the_player() {
    let (mut world, items, mut player, over) = standing();
    let below = over + world.width as usize;
    let mut steps = StepEffects::default();
    let mut particles = Particles::default();
    for (speed, timer, back) in [(62.5, 0, false), (-100., 1720, true), (100., 1720, false)] {
        player.velocity[0] = speed;
        steps.update(&mut world, &items, &player, ms(1000), &mut particles);
        assert_eq!(world.tiles[below].effect_timer, ms(timer), "{speed}");
        assert_eq!(world.tiles[below].flags & SPIN_BACK != 0, back, "{speed}");
    }
}

#[test]
fn leaves_fly_once_per_visit() {
    let (mut world, items, player, over) = standing();
    world.tiles[over].foreground = LEAF_TILE;
    let mut steps = StepEffects::default();
    let mut particles = Particles::default();
    for _ in 0..3 {
        steps.update(&mut world, &items, &player, ms(0), &mut particles);
    }
    assert_eq!(particles.iter().filter(|p| p.kind == LEAF).count(), 1);
    steps.clear();
    steps.update(&mut world, &items, &player, ms(0), &mut particles);
    assert_eq!(particles.iter().filter(|p| p.kind == LEAF).count(), 2);
}

#[test]
fn a_dancefloor_lights_up_again_once_its_light_is_out() {
    let (mut world, _, mut player, over) = standing();
    let mut items = crate::hazards::tests::database(6000);
    items.records[usize::from(crate::tile_contents::DANCEFLOOR)].audio_volume = 250;
    let below = over + world.width as usize;
    world.tiles[below].foreground = 5474;
    let (mut steps, mut particles) = (StepEffects::default(), Particles::default());
    for (grounded, at, timer) in [(false, 1000, 0), (true, 1000, 1250), (true, 1200, 1250), (true, 1250, 1500)] {
        player.grounded = grounded;
        steps.update(&mut world, &items, &player, ms(at), &mut particles);
        assert_eq!(world.tiles[below].effect_timer, ms(timer), "{at}");
    }
}

#[test]
fn a_running_bathtub_showers_whoever_stands_in_it() {
    let (mut world, _, mut player, over) = standing();
    let shower = Some(crate::emotes::Emote::Shower);
    world.tiles[over].foreground = 230;
    bathe(&world, &mut player, ms(500));
    assert_ne!(player.pose.emote(), shower);
    world.tiles[over].effect_timer = ms(1000);
    bathe(&world, &mut player, ms(500));
    assert_eq!(player.pose.emote(), shower);
}
