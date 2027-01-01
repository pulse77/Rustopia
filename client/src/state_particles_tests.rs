// SPDX-License-Identifier: MIT
use super::*;
use crate::particles::Particles;

fn scene() -> (World, Player) {
    let (world, _, mut player) = crate::avatar::tests::scene();
    player.net_id = 7;
    player.user_id = Some(9);
    (world, player)
}
/// Everything given off in this many seconds.
fn run(player: &Player, world: &World, seconds: f32) -> Vec<Put> {
    let mut state = StateParticles::default();
    (0..(seconds * 60.) as u32)
        .flat_map(|i| state.update(player, world, Duration::from_millis(i as u64 * 16), 1. / 60.))
        .collect()
}
fn kinds(all: &[Put]) -> Vec<i32> {
    let mut kinds: Vec<_> = all.iter().map(|p| p.0).collect();
    kinds.dedup();
    kinds
}

#[test]
fn an_ordinary_avatar_gives_off_nothing() {
    let (world, mut player) = scene();
    assert!(run(&player, &world, 5.).is_empty());
    player.state[0] = u32::MAX;
    player.invisible = true;
    assert!(run(&player, &world, 5.).is_empty());
}

#[test]
fn bubbles_rise_every_two_seconds_under_water() {
    let (world, mut player) = scene();
    player.pose.medium.wet = true;
    player.facing_left = true;
    let all = run(&player, &world, 4.5);
    assert_eq!(all.len(), 2);
    let feet = player.position[0] + player.size[0] * 0.5;
    assert_eq!((all[0].0, all[0].1), (0x21, [feet - 8., player.position[1].floor() + 12.]));
    player.clothing[FACE] = 288;
    assert!(run(&player, &world, 4.5).is_empty());
}

#[test]
fn each_state_has_its_particles() {
    let (world, mut player) = scene();
    for (flag, kind, count) in
        [(STINKS, 0xe, 3), (SPARKLES, 0x12, 3), (ZOMBIE, 0x1a, 3), (SHADOWS, SHADOW_COPY, 3), (BURNS, 2, 9)]
    {
        player.state[0] = flag;
        let all = run(&player, &world, 1.);
        assert_eq!(kinds(&all), [kind]);
        assert!((count..=count + 1).contains(&all.len()), "{kind:#x} {}", all.len());
        let [x, y] = player.position;
        let inside = |at: [f32; 2]| {
            (x..=x + player.size[0]).contains(&at[0]) && (y..=y + player.size[1]).contains(&at[1])
        };
        assert!(all.iter().all(|p| inside(p.1)));
    }
    player.state[0] = 0;
    player.body.may_2019 = DARK_SPARKLES;
    assert_eq!(kinds(&run(&player, &world, 1.)), [0x14c]);
}

#[test]
fn only_the_owner_of_a_rainbow_lock_leaves_rainbow_copies() {
    let (mut world, mut player) = scene();
    let lock = |flags| {
        let owner = 9;
        TileExtra::Lock(crate::world::LockData { modern_tail: None, flags, owner, access: vec![], guild: None })
    };
    world.world_lock = Some(0);
    world.tiles[0].foreground = RAINBOW_LOCK;
    world.tiles[0].extra = Some(lock(0x80));
    let all = run(&player, &world, 1.);
    assert_eq!(kinds(&all), [RAINBOW_COPY]);
    assert_ne!(all[0].2.value2, all[5].2.value2);
    player.user_id = Some(8);
    assert!(run(&player, &world, 1.).is_empty());
    player.user_id = Some(9);
    world.tiles[0].extra = Some(lock(0));
    assert!(run(&player, &world, 1.).is_empty());
    player.clothing[CHEST] = RAINBOW_ITEM;
    assert_eq!(kinds(&run(&player, &world, 1.)), [RAINBOW_COPY]);
}

#[test]
fn copies_keep_their_colour_and_fade() {
    let mut all = Particles::default();
    let value2 = packed([20, 180, 255, 255]);
    all.add(RAINBOW_COPY, [100., 200.], Add { value2, hit: 7, ..Add::default() });
    all.add(SPIRIT_COPY, [100., 200.], Add { value: 0.42, value2, hit: 7, ..Add::default() });
    let found: Vec<_> = all.iter().map(|p| (p.pos, tint(p))).collect();
    assert_eq!(found, [([106., 234.], [20, 180, 255, 255]), ([106., 234.], [20, 180, 255, 158])]);
    for _ in 0..30 {
        all.tick(1. / 60., &crate::particles::QUIET);
    }
    assert_eq!(all.iter().map(|p| p.kind).collect::<Vec<_>>(), [RAINBOW_COPY]);
    for _ in 0..40 {
        all.tick(1. / 60., &crate::particles::QUIET);
    }
    assert_eq!(all.iter().count(), 0);
}

#[test]
fn wings_shirt_shoes_and_hat_add_theirs() {
    let (world, mut player) = scene();
    player.clothing[BACK] = 13458;
    player.velocity = [50., 0.];
    assert_eq!(kinds(&run(&player, &world, 1.)), [SPIRIT_COPY]);
    player.velocity = [0.; 2];
    assert!(run(&player, &world, 1.).is_empty());
    player.clothing[BACK] = 0;
    player.clothing[SHIRT] = CHAOS_CORRUPTION;
    assert_eq!(kinds(&run(&player, &world, 1.)), [CHAOS_COPY]);
    player.clothing[SHIRT] = 0;
    player.clothing[SHOES] = 8356;
    player.pose.clock = 10_000;
    player.pose.state = AnimationState::Idle;
    player.grounded = true;
    assert_eq!(run(&player, &world, 1.).len(), 1);
    player.clothing[0] = 9444;
    assert_eq!(hat_steam(&player, [10., 50.], 180.), None);
    player.pose.act(b"/furious");
    let (kind, at, add) = hat_steam(&player, [10., 50.], 180.).unwrap();
    assert_eq!((kind, at, add.angle, add.value), (0x16f, [10., 34.], 180., 10.));
}
