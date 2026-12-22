use super::*;
use crate::{
    avatar::tests::scene,
    world::{TreeGrowth, WorldObject},
};

/// The player stands in tile 3, 3 of an 8x8 world whose fifth row is ground.
fn standing() -> (World, ItemDatabase, Player) {
    let (world, db, mut player) = scene();
    player.size = [20., 30.];
    player.position = [102., 98.];
    (world, db, player)
}
fn look(world: &World, db: &ItemDatabase, player: &Player, hud: &Hud, bag: &Inventory, target: Target) -> Option<Spot> {
    let view = [1536., 1152.];
    find(&target, &Scene { world, db, player, hud, inventory: bag, view }, &[(player.net_id, icon(10.)), (99, icon(50.))])
}
fn icon(x: f32) -> Rect {
    Rect { x, y: 20., w: 10., h: 10. }
}
fn tile_of(spot: Option<Spot>) -> Option<[i32; 2]> {
    spot.map(|s| s.at.map(|v| (v / 32.).floor() as i32))
}

#[test]
fn an_item_flies_to_a_named_part_and_ends_there() {
    let hud = Hud::default();
    let mut flights = UiFlights::default();
    // The camera shows 512x384 world pixels: twice as large on the screen.
    flights.add(2, 3, [110., 60.], b"ConsoleGrab", [100., 50., 612., 434.]);
    assert_eq!(flights.iter().next().unwrap().position, [20., 20.]);
    let mut steps = 0;
    while flights.iter().next().is_some() {
        assert!(!flights.update(&hud, 0.02));
        steps += 1;
        assert!(steps < 126, "2.5 seconds at most");
    }
    assert!(steps > 40, "ten pixels a step at most");
}

#[test]
fn unknown_parts_show_nothing_and_late_gems_wake_the_counter() {
    let hud = Hud::default();
    let view = [0., 0., 1024., 768.];
    let mut flights = UiFlights::default();
    flights.add(GEMS, 1, [0.; 2], b"NoSuchPart", view);
    flights.add(GEMS, 1, [0.; 2], b"", view);
    flights.add(GEMS, 1, [0.; 2], b"ConsoleGrab", [0.; 4]);
    assert_eq!(flights.iter().count(), 1);
    assert!(!flights.update(&hud, 0.02));
    assert_eq!(flights.iter().count(), 0);
    for (item, wakes) in [(GEMS, true), (2, false)] {
        flights.add(item, 1, [0.; 2], b"ToolSelectMenu", view);
        assert_eq!(flights.update(&hud, 2.6), wakes);
        assert_eq!(flights.iter().count(), 0);
    }
}

#[test]
fn a_krakens_block_takes_the_data_bedrocks_pattern() {
    let (mut world, ..) = scene();
    let mut db = crate::auction::tests::database();
    db.records[500].action = KRAKENS_BLOCK;
    let item = db.records[500].clone();
    world.tiles[9].foreground = 500;
    placed(&mut world, 9, &item);
    assert!(world.tiles[9].foreground == 500 && world.tiles[9].extra.is_none(), "no data bedrock");

    let data = |pattern: u32, tint: u32| {
        let mut bytes = vec![0; 13];
        bytes.extend(pattern.to_le_bytes());
        bytes.extend(tint.to_le_bytes());
        Some(TileExtra::Known { kind: DATA_KIND, bytes })
    };
    world.tiles[0].foreground = 3760;
    for (pattern, id) in [(0, 0x2ad2), (12, 0x2aea), (13, 500), (u32::MAX, 500)] {
        world.tiles[0].extra = data(pattern, 0x80ff_ffff);
        world.tiles[9].foreground = 500;
        placed(&mut world, 9, &item);
        assert_eq!(world.tiles[9].foreground, id);
    }
    // Blue is the top byte, alpha the lowest.
    assert_eq!(tinted(&world.tiles[9], &item, [255, 255, 200, 255]), [255, 255, 73, 255]);
    assert_eq!(tinted(&world.tiles[9], &db.records[2], WHITE), WHITE);
    assert_eq!(tinted(&world.tiles[0], &item, WHITE), WHITE);
}

#[test]
fn the_flaming_pepper_burns_over_the_head() {
    let at = haze_at([100., 200.7], [0., 0.], [0., 0.]);
    assert_eq!(at, [[91., 166.], [107., 166.], [98., 164.], [106., 164.]]);
    let (_, _, mut player) = scene();
    player.pose.clock = 1000;
    let count = |player: &Player, dt: f32| {
        let mut n = 0;
        haze(player, dt, |kind, _, add| {
            assert!(kind == 0xe7 && add.value == 1. && add.hit == 0);
            n += 1;
        });
        n
    };
    assert_eq!(count(&player, 0.02), 0);
    player.body.may_2019 |= 1;
    assert!(count(&player, 0.02) > 0);
    assert_eq!(count(&player, 0.), 0);
    player.invisible = true;
    assert_eq!(count(&player, 0.02), 0);
}

#[test]
fn only_diamond_dust_turns_a_mannequin_into_the_figure() {
    let (_, _, mut player) = scene();
    player.clothing[8] = 10412;
    dress_mannequin(&mut player);
    assert_eq!(player.body.may_2019, 1 << 10);
    player.clothing[8] = 0;
    dress_mannequin(&mut player);
    assert_eq!(player.body.may_2019, 0);
}

#[test]
fn glue_shows_on_empty_tiles_only() {
    let (mut world, ..) = scene();
    let tile = &mut world.tiles[0];
    assert!(!is_glued(tile));
    tile.flags = 0x800;
    assert!(is_glued(tile));
    tile.background = 14;
    assert!(!is_glued(tile));
}

#[test]
fn the_tutorial_hides_exit_until_worlds_open() {
    assert!(hides_exit(false, 0x8000));
    assert!(!hides_exit(true, 0x8000));
    assert!(!hides_exit(false, 0x7fff));
}

#[test]
fn the_tutorial_sets_the_inventory_height() {
    let mut hud = Hud::default();
    set_inventory_height(&mut hud, 1.);
    assert_eq!((hud.inventory_y, hud.inventory_open), (966., true));
    set_inventory_height(&mut hud, 0.);
    assert!(!hud.inventory_open);
    set_inventory_height(&mut hud, 100.);
    assert_eq!((hud.inventory_y, hud.inventory_open), (452., true));
    set_inventory_height(&mut hud, f32::NAN);
    assert_eq!(hud.inventory_y, 452.);
}

#[test]
fn hand_targets_are_read_by_kind() {
    let int = |v| Some(Variant::Int(v));
    let read = |kind, value: Option<Variant>| Target::from_code(kind, value.as_ref());
    assert_eq!(read(0, int(7)), Some(Target::Tile(7)));
    assert_eq!(read(1, Some(Variant::String(b"ConsoleGrab".to_vec()))), Some(Target::Element("ConsoleGrab".into())));
    assert_eq!(read(3, int(5)), Some(Target::TileItem { item: 5, editable: false }));
    assert_eq!(read(9, int(5)), Some(Target::TileItem { item: 5, editable: true }));
    assert_eq!(read(5, None), Some(Target::EmptyTile));
    assert_eq!(read(7, int(1)), Some(Target::Wrench { own: true }));
    for (kind, value) in [(0, int(-1)), (1, int(1)), (2, int(70_000)), (8, int(1)), (10, int(1))] {
        assert_eq!(read(kind, value), None);
    }
}

#[test]
fn the_empty_tile_is_beside_the_player_on_the_ground() {
    let (mut world, db, player) = standing();
    let (hud, bag) = (Hud::default(), Inventory::default());
    // Columns are tried from the left, and the player's own tile never counts.
    let at = |world: &World| tile_of(look(world, &db, &player, &hud, &bag, Target::EmptyTile));
    assert_eq!(at(&world), Some([2, 3]));
    world.tiles[3 * 8 + 2].foreground = 1;
    // The block itself is ground for the tile above it: both are one step away.
    assert_eq!(at(&world), Some([2, 2]));
}

#[test]
fn walking_goes_along_and_down_but_never_up() {
    let (mut world, db, _) = standing();
    let seen = walkable(&world, &db, [3, 3]);
    assert!((0..8).all(|x| seen[3 * 8 + x]));
    assert_eq!(seen.iter().filter(|&&s| s).count(), 8);
    // A wall ends the way.
    world.tiles[3 * 8 + 5].foreground = 1;
    let seen = walkable(&world, &db, [3, 3]);
    assert!(seen[3 * 8 + 4] && !seen[3 * 8 + 6] && !seen[2 * 8 + 5]);
}

#[test]
fn a_tile_item_in_reach_wins_over_a_nearer_one() {
    let (mut world, db, player) = standing();
    let (hud, bag) = (Hud::default(), Inventory::default());
    let at = |world: &World| {
        let target = Target::TileItem { item: 14, editable: false };
        tile_of(look(world, &db, &player, &hud, &bag, target))
    };
    assert_eq!(at(&world), None);
    // Out of reach: over the head. It is still shown when there is no other.
    world.tiles[3].background = 14;
    assert_eq!(at(&world), Some([3, 0]));
    world.tiles[3 * 8 + 7].background = 14;
    assert_eq!(at(&world), Some([7, 3]));
}

#[test]
fn trees_drops_wrenches_and_slots_are_found() {
    let (mut world, mut db, player) = standing();
    let (mut hud, bag) = (Hud::default(), Inventory::default());
    db.records[1].grow_time = 100;
    db.records[1].collision_type = 0;
    for tile in &mut world.tiles {
        tile.foreground = 0;
    }
    for (x, age) in [(2, 100), (6, 10)] {
        world.tiles[3 * 8 + x].foreground = 1;
        world.tiles[3 * 8 + x].extra = Some(TileExtra::Tree(TreeGrowth::new(age, 0, Duration::ZERO)));
    }
    let found = look(&world, &db, &player, &hud, &bag, Target::Tree(1));
    assert_eq!(tile_of(found), Some([6, 3]), "the grown tree is passed over");

    for (uid, x) in [(1, 200.), (2, 120.)] {
        world.objects.push(WorldObject {
            item: 5, x, y: 96., amount: 1, flags: 0, uid, spawned_at: None, picked_at: None,
        });
    }
    let found = look(&world, &db, &player, &hud, &bag, Target::Floating(5)).unwrap();
    assert_eq!((found.at, found.screen), ([128., 104.], false));

    let wrench = |own| look(&world, &db, &player, &hud, &bag, Target::Wrench { own }).unwrap();
    assert_eq!((wrench(true).at, wrench(false).at), ([15., 25.], [55., 25.]));

    assert!(look(&world, &db, &player, &hud, &bag, Target::Item(77)).is_none());
    hud.quick[1] = Some(77);
    let slot = hud.quick_rects([1536., 1152.])[1];
    let found = look(&world, &db, &player, &hud, &bag, Target::Item(77)).unwrap();
    assert_eq!((found.at, found.push), ([slot.x + 60., slot.y + 60.], 60.));
}

#[test]
fn a_sitting_player_without_such_an_item_keeps_its_punch() {
    let (_, _, mut player) = scene();
    player.extra.seat.sitting = true;
    assert_eq!(punch_type(&player, 40), 40);
}
