// SPDX-License-Identifier: MIT
use super::*;
use crate::{avatar::Input, items::ItemDatabase, tile_visuals::WATER, world::World};
use std::time::Duration;

/// Somebody in the air over, or in, a world full of water.
pub(in crate::clothing) fn pool(wear: &[(usize, u16)], wet: bool) -> (World, ItemDatabase, Player) {
    let (mut world, items, mut p) = crate::avatar::tests::scene();
    for tile in &mut world.tiles {
        (tile.foreground, tile.flags) = (0, if wet { WATER } else { 0 });
    }
    (p.clothing, p.position, p.velocity, p.grounded) = ([0; 9], [100., 100.], [0.; 2], false);
    for &(slot, id) in wear {
        p.clothing[slot] = id;
    }
    (world, items, p)
}
fn run(p: &mut Player, world: &World, items: &ItemDatabase, input: Input, frames: u64) {
    for n in 0..frames {
        p.step(input, world, items, 0.016, Duration::from_millis(16 * n)).unwrap();
    }
}

#[test]
fn a_board_in_the_hand_is_ridden_in_water_and_carried_on_land() {
    let (world, items, mut p) = pool(&[(HAND, 4822)], true);
    assert!(board_in_hand(&p) && !p.surfing());
    run(&mut p, &world, &items, Input::default(), 40);
    assert!(p.surfing() && !board_in_hand(&p) && hides_shoes(&p));
    assert_eq!((lift(&p), mounts::lift(&p)), (-4., -4.));
    // Arms out, feet still, and the calm face instead of the open mouth.
    assert_eq!((p.pose.body_frame, p.pose.angles), (8, [315., 45.]));
    let feet = p.pose.bob;
    run(&mut p, &world, &items, Input { right: true, ..Input::default() }, 20);
    assert!(p.velocity[0] > 0. && p.pose.bob == feet);
    // It sinks after three seconds.
    run(&mut p, &world, &items, Input::default(), 190);
    assert!(!p.surfing());
}

#[test]
fn the_dinghy_and_the_winter_boots_have_poses_of_their_own() {
    for (shoes, stance) in [(DINGHY, Stance::Seated), (WINTER_BOOTS, Stance::Walking), (9648, Stance::Standing)] {
        let (world, items, mut p) = pool(&[(SHOES, shoes)], true);
        assert_eq!(Stance::of(&p), Stance::None);
        run(&mut p, &world, &items, Input { right: true, ..Input::default() }, 40);
        assert_eq!(Stance::of(&p), stance, "{shoes}");
        assert_eq!(p.pose.body_frame == 8, stance == Stance::Standing);
        assert!(!hides_shoes(&p));
        if stance == Stance::Seated {
            assert_eq!(p.pose.angles, [0.; 2]);
        }
    }
}

#[test]
fn other_clothes_end_the_ride() {
    let (world, items, mut p) = pool(&[(HAND, 4822)], true);
    run(&mut p, &world, &items, Input::default(), 2);
    p.clothing[0] = 48;
    p.dressed();
    assert!(p.surfing());
    p.clothing[HAND] = 0;
    p.dressed();
    assert!(!p.surfing());
}

#[test]
fn surfers_sit_higher_than_their_shoes_already_do() {
    for (shoes, up) in [(0, -4.), (48, -4.), (3230, 0.), (1740, 0.), (9648, 0.), (4960, -1.), (10688, -4.), (11670, -4.)] {
        let (world, items, mut p) = pool(&[(SHOES, shoes), (HAND, 4822)], true);
        run(&mut p, &world, &items, Input::default(), 1);
        assert_eq!(lift(&p), up, "{shoes}");
    }
    assert_eq!((cells(4822), cells(9648)), ([[2, 5], [3, 5]], [[2, 6], [2, 7]]));
}

#[test]
fn mounts_swim_with_arms_of_their_own() {
    let arms = |shoes: u16| {
        let (world, items, mut p) = pool(&[(SHOES, shoes)], true);
        run(&mut p, &world, &items, Input { right: true, ..Input::default() }, 60);
        assert!(!p.surfing());
        p.pose.angles
    };
    assert_eq!(arms(766), [330., 300.]);
    assert_eq!(arms(1740), [315., 45.]);
    assert_eq!(arms(760), [0., 0.]);
    // Everybody else crawls, half a turn apart.
    let [a, b] = arms(48);
    assert!(((a - b).abs() - 180.).abs() < 0.01);
}

#[test]
fn boards_on_land_swing_the_arms() {
    let arms = |shoes: u16, speed: [f32; 2], clock: u64| {
        let (.., mut p) = pool(&[(SHOES, shoes)], false);
        (p.velocity, p.pose.clock, p.pose.angles, p.pose.bob) = (speed, clock, [7., 8.], [1.; 2]);
        sway(&mut p);
        (p.pose.angles, p.pose.bob)
    };
    assert_eq!(arms(GO_ANYWHERE, [100., 0.], 75), ([290., 110.], [1.; 2]));
    assert_eq!(arms(SNOWBOARD, [100., 0.], 225).0, [250., 70.]);
    assert_eq!(arms(SNOWBOARD, [0.; 2], 75), ([7., 8.], [0.; 2]));
    assert_eq!(arms(GO_ANYWHERE, [100., 50.], 75).0, [7., 8.]);
    assert_eq!(arms(48, [100., 0.], 75).0, [7., 8.]);
}

/// On land with the board, riding it, and the Go Anywhere Surfboard, with the installed game's
/// art (read only): `target/surfing.png`.
#[test]
#[ignore = "writes a picture from the installed game's art"]
fn picture_of_surfers() {
    use crate::render::{Canvas, Resources};
    let root = std::path::PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap()).join("Growtopia");
    let bytes = std::fs::read(root.join("cache/items.dat")).unwrap();
    let db = ItemDatabase::parse_offline(&bytes).unwrap();
    let res = Resources::load(&root).unwrap();
    let mut players = crate::avatar::Players::default();
    (players.zoom, players.local_id) = (3., Some(1));
    let (world, ..) = pool(&[], false);
    let mut renderer = crate::world_view::WorldRenderer::default();
    renderer.load(&world, &db, &root, &root.join("cache")).unwrap();
    for (n, (slot, id, wet)) in
        [(HAND, 4822, false), (HAND, 4822, true), (SHOES, 9648, true), (SHOES, 9648, false), (SHOES, DINGHY, true), (SHOES, WINTER_BOOTS, true)]
            .into_iter()
            .enumerate()
    {
        let (pond, _, mut p) = pool(&[(slot, id), (1, 48)], wet);
        for sheet in crate::clothing::classes::sheets(id) {
            let art = crate::assets::load_texture(root.join(sheet)).unwrap();
            renderer.textures.insert(sheet.into(), art);
        }
        renderer.load_item(id, &db, &root, &root.join("cache")).unwrap();
        run(&mut p, &pond, &db, Input::default(), if wet { 30 } else { 0 });
        (p.net_id, p.local, p.position, p.velocity) = (n as i32 + 1, n == 0, [15. + 42. * n as f32, 100.], [0.; 2]);
        players.actors.insert(p.net_id, p);
    }
    let mut hud = crate::world_hud::Hud::default();
    (hud.inventory_y, hud.console_open) = (2000., false);
    let mut c = Canvas::new(900, 600);
    renderer.draw_with_hud(&mut c, &res, &world, &db, &players, &Default::default(), &hud, &[]);
    c.write_png(std::path::Path::new("target/surfing.png")).unwrap();
}
