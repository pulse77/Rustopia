// SPDX-License-Identifier: MIT
use super::*;
use crate::world::WorldObject;

const VIEW: [f32; 4] = [0., 0., 1024., 768.];
const ME: [f32; 2] = [48., 48.];
fn at(ms: u64) -> Duration {
    Duration::from_millis(ms)
}
fn blank() -> Tile {
    let tile = crate::avatar::tests::scene().0.tiles[0].clone();
    Tile { foreground: 0, ..tile }
}
/// A hundred tiles wide and two high, empty but for what a test sets.
fn field() -> (World, ItemDatabase) {
    let (mut world, db, _) = crate::avatar::tests::scene();
    (world.width, world.height) = (100, 2);
    world.tiles = vec![blank(); 200];
    world.objects.clear();
    (world, db)
}
fn near(a: [f32; 2], b: [f32; 2]) -> bool {
    distance(a, b) < 0.01
}

#[test]
fn a_far_tile_gets_the_arrow_and_a_visible_one_a_ping_every_two_seconds() {
    let (mut world, db) = field();
    world.tiles[60].foreground = 500;
    world.tiles[80].background = 500;
    let mut arrow = Arrow::default();
    arrow.find(0, 500, at(0));
    // 57.6 pixels around the player, and 16 back towards it: the point is right of it.
    let shown = arrow.update(&world, &db, ME, VIEW, at(0));
    let (spot, angle) = shown.arrow.unwrap();
    assert!((spot[0] - (48. + 57.6 - 16.)).abs() < 0.1 && (spot[1] - 48.).abs() < 1., "{spot:?}");
    assert!((angle.abs() - 180.).abs() < 1.);
    assert_eq!((shown.ping, shown.gone), (None, false));
    // Once the camera shows it, it pings.
    let view = [1000., 0., 2024., 768.];
    assert_eq!(arrow.update(&world, &db, ME, view, at(10)).ping, Some([1936., 16.]));
    assert_eq!(arrow.update(&world, &db, ME, view, at(1000)), Shown::default());
    assert_eq!(arrow.update(&world, &db, ME, view, at(2011)).ping, Some([1936., 16.]));
    // Within 96 pixels the search is over.
    assert_eq!(arrow.update(&world, &db, [1900., 16.], view, at(2020)), Shown::default());
    assert_eq!(arrow, Arrow::default());
}

#[test]
fn the_search_ends_after_half_a_minute_or_when_the_target_goes() {
    let (mut world, db) = field();
    world.tiles[60].foreground = 500;
    let mut arrow = Arrow::default();
    arrow.find(0, 500, at(0));
    assert!(arrow.update(&world, &db, ME, VIEW, at(30_000)).arrow.is_some());
    assert_eq!(arrow.update(&world, &db, ME, VIEW, at(30_001)), Shown::default());
    arrow.find(0, 500, at(0));
    arrow.update(&world, &db, ME, VIEW, at(0));
    world.tiles[60].foreground = 0;
    assert!(arrow.update(&world, &db, ME, VIEW, at(1)).gone);
    assert_eq!(arrow.update(&world, &db, ME, VIEW, at(2)), Shown::default());
    // Nothing to find at all.
    arrow.find(0, 501, at(0));
    assert!(arrow.update(&world, &db, ME, VIEW, at(0)).gone);
    // No item ends it without a word.
    arrow.find(0, 500, at(0));
    arrow.find(0, 0, at(0));
    assert_eq!(arrow.update(&world, &db, ME, VIEW, at(0)), Shown::default());
}

#[test]
fn a_dropped_item_is_followed_by_its_number() {
    let (mut world, db) = field();
    let drop = |uid, x| WorldObject { item: 20, x, y: 8., amount: 1, flags: 0, uid, spawned_at: None, picked_at: None };
    world.objects = vec![drop(1, 3000.), drop(2, 2000.)];
    let mut arrow = Arrow::default();
    arrow.find(1, 20, at(0));
    arrow.update(&world, &db, ME, VIEW, at(0));
    assert_eq!(arrow.target, Some(Target::Object(2)));
    // The other one is not taken instead.
    world.objects.pop();
    assert!(arrow.update(&world, &db, ME, VIEW, at(1)).gone);
}

#[test]
fn walls_hide_backgrounds_and_soil_finds_roots() {
    let (mut world, mut db) = field();
    world.tiles[60] = Tile { foreground: 8, background: 14, ..blank() };
    world.tiles[90].background = 14;
    world.tiles[70].foreground = 0x21b2;
    let first = |world: &World, db: &ItemDatabase, item| {
        let mut arrow = Arrow::default();
        arrow.find(0, item, at(0));
        arrow.update(world, db, ME, VIEW, at(0));
        arrow.target
    };
    assert_eq!(first(&world, &db, 14), Some(Target::Tile(90)));
    assert_eq!(first(&world, &db, 0x2244), Some(Target::Tile(70)));
    // A mannequin counts as what it wears, and a crystal block as its crystals.
    let mut bytes = vec![2, 0, b'h', b'i', 0, 0, 0, 0, 0];
    bytes.extend([0u16, 0, 0, 48, 0, 0, 0, 0, 0].iter().flat_map(|id| id.to_le_bytes()));
    world.tiles[50] = Tile { foreground: MANNEQUIN, extra: Some(TileExtra::Known { kind: 14, bytes }), ..blank() };
    assert_eq!(first(&world, &db, 48), Some(Target::Tile(50)));
    db.records[1].action = CRYSTAL;
    let bytes = vec![2, 0, b'1', b'3'];
    world.tiles[40] = Tile { foreground: 1, extra: Some(TileExtra::Known { kind: 20, bytes }), ..blank() };
    assert_eq!(first(&world, &db, 0x8c6), Some(Target::Tile(40)));
    assert_eq!(first(&world, &db, 0x8c4), None);
}

#[test]
fn the_box_around_the_player_is_crossed_where_the_line_goes() {
    assert!(near(on_box([100., 50.], [0., 0.], 10.), [10., 5.]));
    assert!(near(on_box([-40., -80.], [0., 0.], 10.), [-5., -10.]));
    assert!(near(on_box([3., 4.], [0., 0.], 10.), [3., 4.]));
}

#[test]
fn a_ping_grows_and_fades_in_the_colour_of_its_strength() {
    for (value, frame, sounds) in [(0.5, RED, 0), (1., YELLOW, 0), (2., GREEN, 0), (3., 0, 1)] {
        let mut particles = crate::particles::Particles::default();
        assert!(particles.add(PING, [10., 10.], Add { value, ..Add::default() }));
        let p = particles.iter().next().unwrap();
        assert_eq!((p.frame, p.value, p.value2, p.life, p.vel), (frame, 0.1, 1., 2., [0.; 2]));
        assert_eq!(particles.sounds.len(), sounds);
        let mut p = p.clone();
        assert_eq!(update(&mut p, 0.5, particles.rand()), Some(true));
        assert_eq!((p.value, p.value2), (1.1, 0.75));
    }
}
