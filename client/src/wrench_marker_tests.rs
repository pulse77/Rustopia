use super::*;
use crate::{
    avatar::Players,
    inventory::Inventory,
    world::{LockData, Tile, TileExtra},
};
use std::time::Duration;

fn scene() -> (World, ItemDatabase, Players, Inventory, std::path::PathBuf) {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .join("gameFiles/Growtopia v2-994");
    let db = ItemDatabase::parse_network(&std::fs::read(root.join("items.dat")).unwrap()).unwrap();
    let mut world = World {
        respawn_timeout: false,
        adventure: Default::default(),
        battle_weather: None,
        version: 3,
        flags: 0,
        name: b"TEST".to_vec(),
        width: 100,
        height: 60,
        tiles: vec![
            Tile {
                component: None,
                foreground: 0,
                background: 0,
                parent: 0,
                flags: 0,
                extra: None,
                damage: Default::default(),
                received_at: std::time::Duration::ZERO,
                effect_timer: std::time::Duration::ZERO,
                popped_until: std::time::Duration::ZERO,
            };
            6000
        ],
        world_lock: Some(2349),
        objects: vec![],
        last_object_uid: 0,
        serialization: None,
        environment: None,
    };
    for y in 25..60 {
        for x in 0..100 {
            world.tiles[y * 100 + x].foreground = if y == 59 { 8 } else { 2 };
            world.tiles[y * 100 + x].background = 14;
        }
    }
    for (index, id) in [
        (2349, 242),
        (2450, 6),
        (2454, 2810),
        (2456, 2810),
        (2458, 224),
    ] {
        world.tiles[index].foreground = id;
    }
    world.tiles[2349].extra = Some(TileExtra::Lock(LockData {
        flags: 0,
        owner: 701,
        access: vec![],
        guild: None,
        modern_tail: None,
    }));
    let mut players = Players::default();
    players.spawn(b"spawn|avatar\nnetID|1\nuserID|701\nname|Probe\ntype|local\ninvis|0\nmstate|0\nsmstate|0\nposXY|1639|770\ncolrect|0|0|20|30\n").unwrap();
    players.zoom = 3.;
    let mut inventory = Inventory::default();
    inventory.add(32, 1, &db).unwrap();
    inventory.select(32);
    (world, db, players, inventory, root)
}

#[test]
fn nearby_markers_match_native_item_flags_not_collision_or_lock_access() {
    let (mut world, db, mut players, _, _) = scene();
    assert_eq!(db.records[32].action, 1);
    for id in [242, 2810, 224] {
        assert_ne!(db.records[id].flags & 2, 0);
    }
    for id in [0, 2, 6, 8] {
        assert_eq!(db.records[id].flags & 2, 0);
    }
    let actor = players.local().unwrap();
    assert_eq!(
        wrench_marker_indices(&world, &db, actor, 32).collect::<Vec<_>>(),
        vec![2349]
    );
    assert!(
        wrench_marker_indices(&world, &db, actor, 18)
            .next()
            .is_none()
    );
    assert!(
        wrench_marker_indices(&world, &db, actor, 2)
            .next()
            .is_none()
    );
    players.actors.get_mut(&1).unwrap().position[0] = 1759.;
    let actor = players.local().unwrap();
    assert_eq!(
        wrench_marker_indices(&world, &db, actor, 32).collect::<Vec<_>>(),
        vec![2454, 2456]
    );
    world.tiles[2454].flags = 0x80;
    world.tiles[2456].flags = 0;
    assert_eq!(
        wrench_marker_indices(&world, &db, actor, 32).collect::<Vec<_>>(),
        vec![2454, 2456]
    );
    // Native right-1 quantization excludes a tile touched by only half a pixel.
    players.actors.get_mut(&1).unwrap().position[0] = 1644.5;
    assert_eq!(
        wrench_marker_indices(&world, &db, players.local().unwrap(), 32).collect::<Vec<_>>(),
        vec![2349]
    );
    players.actors.get_mut(&1).unwrap().position[0] = 1645.;
    assert_eq!(
        wrench_marker_indices(&world, &db, players.local().unwrap(), 32).collect::<Vec<_>>(),
        vec![2349, 2454]
    );
}

#[test]
fn native_wrench_opacity_pulse_is_one_second_without_resizing() {
    assert_eq!(wrench_marker_alpha(Duration::ZERO), 190);
    assert_eq!(wrench_marker_alpha(Duration::from_millis(250)), 250);
    assert_eq!(wrench_marker_alpha(Duration::from_millis(500)), 190);
    assert_eq!(wrench_marker_alpha(Duration::from_millis(750)), 130);
    assert_eq!(wrench_marker_alpha(Duration::from_millis(1000)), 190);
}

#[test]
fn original_wrench_bitmap_renders_on_targets_only_and_menu_hides_it() {
    let (world, db, mut players, mut inventory, root) = scene();
    let res = Resources::load(&root).unwrap();
    let cache = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target/wrench-marker-media");
    let mut renderer = WorldRenderer::default();
    renderer.load(&world, &db, &root, &cache).unwrap();
    renderer
        .load_inventory(&inventory, &db, &root, &cache)
        .unwrap();
    let output = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("validation/wrench-markers");
    std::fs::create_dir_all(&output).unwrap();
    for (w, h) in [(1536, 1152), (1024, 768), (400, 800), (800, 400)] {
        for x in [1639., 1759.] {
            players.actors.get_mut(&1).unwrap().position[0] = x;
            let hud = crate::world_hud::Hud {
                inventory_open: false,
                console_open: false,
                ..Default::default()
            };
            let mut off = Canvas::new(w, h);
            inventory.selected = 18;
            renderer.draw_with_hud(&mut off, &res, &world, &db, &players, &inventory, &hud, &[]);
            let mut on = Canvas::new(w, h);
            inventory.selected = 32;
            renderer.draw_with_hud(&mut on, &res, &world, &db, &players, &inventory, &hud, &[]);
            let camera =
                WorldRenderer::camera_with_hud(&world, &db, &players, [w as f32, h as f32], &hud);
            let expected = if x == 1639. {
                vec![2349]
            } else {
                vec![2454, 2456]
            };
            for index in expected {
                let [px, py] =
                    camera.project([(index % 100) as f32 * 32., (index / 100) as f32 * 32.]);
                let changed = (py.max(0.) as usize
                    ..((py + 32. * camera.zoom).min(h as f32) as usize))
                    .any(|y| {
                        (px.max(0.) as usize..((px + 32. * camera.zoom).min(w as f32) as usize))
                            .any(|x| {
                                let p = (y * w as usize + x) * 4;
                                off.pixels[p..p + 4] != on.pixels[p..p + 4]
                            })
                    });
                if px + 32. * camera.zoom > 0.
                    && px < w as f32
                    && py + 32. * camera.zoom > 0.
                    && py < h as f32
                {
                    assert!(changed, "no wrench pixels at {index} in {w}x{h}");
                }
            }
            on.write_png(&output.join(format!("wrench-{w}x{h}-x{x:.0}.png")))
                .unwrap();
        }
    }
    let actor = players.local().unwrap();
    assert!(
        wrench_marker_indices(&world, &db, actor, 32)
            .next()
            .is_some()
    );
    let mut hud = crate::world_hud::Hud::default();
    hud.menu_open = true;
    let mut off = Canvas::new(1024, 768);
    inventory.selected = 18;
    renderer.draw_with_hud(&mut off, &res, &world, &db, &players, &inventory, &hud, &[]);
    let mut on = Canvas::new(1024, 768);
    inventory.selected = 32;
    renderer.draw_with_hud(&mut on, &res, &world, &db, &players, &inventory, &hud, &[]);
    // World pixels above the HUD remain identical with the menu open.
    assert_eq!(&off.pixels[..1024 * 500 * 4], &on.pixels[..1024 * 500 * 4]);
}

#[test]
fn player_wrench_uses_visible_nameplate_center_and_strict_screen_radius() {
    let (world, db, mut players, mut inventory, root) = scene();
    let res = Resources::load(&root).unwrap();
    players.spawn(b"spawn|avatar\nnetID|2\nuserID|702\nname|Peer\ntype|remote\ninvis|0\nmstate|0\nsmstate|0\nposXY|1690|770\ncolrect|0|0|20|30\n").unwrap();
    let mut renderer = WorldRenderer::default();
    renderer
        .load(&world, &db, &root, std::path::Path::new("target/no-cache"))
        .unwrap();
    let hud = crate::world_hud::Hud {
        inventory_open: false,
        console_open: false,
        ..Default::default()
    };
    for (selected, hide, ids) in [
        // The last hit wins, so the first avatar comes last.
        (32, false, vec![2, 1]),
        (32, true, vec![1]),
        (18, false, vec![]),
    ] {
        inventory.selected = selected;
        players.actors.get_mut(&2).unwrap().invisible = hide;
        let mut canvas = Canvas::new(1024, 768);
        let camera = renderer.draw_with_hud(
            &mut canvas,
            &res,
            &world,
            &db,
            &players,
            &inventory,
            &hud,
            &[],
        );
        let mut actual = Vec::new();
        for hit in &canvas.hits {
            if let Action::WrenchPlayer(id) = hit.action {
                actual.push(id);
                let r = hit.rect;
                let (x, y) = (r.x + r.w * 0.5, r.y + r.h * 0.5);
                assert!(hit.contains(x + 19., y));
                assert!(!hit.contains(x + 20., y));
                assert!(!hit.contains(x + 15., y + 15.));
                let [px, py] = camera.project(players.actors[&id].position);
                assert!(y < py && x > px);
                assert!(!hit.contains(px, py));
            }
        }
        assert_eq!(actual, ids);
    }
}

/// DrawLockAreas outlines the outer sides of a small-lock area, colours them by key and
/// public flag, and leaves the world lock and unlocked tiles alone.
#[test]
fn lock_area_edges_follow_native_draw_lock_areas() {
    let (mut world, db, _, _, _) = scene();
    assert_eq!(db.records[202].action, 3, "Small Lock is a lock item");
    // Small Lock at (10,10) covering (11,10) and (11,11).
    let lock = 10 * 100 + 10;
    world.tiles[lock].foreground = 202;
    world.tiles[lock].extra = Some(TileExtra::Lock(LockData {
        flags: 0,
        owner: 701,
        access: vec![702],
        guild: None,
        modern_tail: None,
    }));
    for index in [10 * 100 + 11, 11 * 100 + 11] {
        world.tiles[index].parent = lock as u16;
        world.tiles[index].flags |= 2;
    }
    let edges = |world: &World, user| lock_area_edges(world, &db, user, 0..100, 0..60);
    let sides = |edges: &[LockEdge], index| {
        edges.iter().filter(|e| e.index == index).map(|e| e.side).collect::<Vec<_>>()
    };
    let all = edges(&world, Some(701));
    // Lock: right is in the area; below, left and above are outside.
    assert_eq!(sides(&all, lock), vec![1, 2, 3]);
    // (11,10): its left neighbour is the lock itself and (11,11) below shares the lock.
    assert_eq!(sides(&all, 10 * 100 + 11), vec![0, 3]);
    assert_eq!(sides(&all, 11 * 100 + 11), vec![0, 1, 2]);
    assert_eq!(all.len(), 8, "the world lock at 2349 draws nothing");
    assert!(all.iter().all(|e| e.color == 0x00ff_00ff), "owner has the key");
    assert!(edges(&world, Some(702)).iter().all(|e| e.color == 0x00ff_00ff), "access list");
    assert!(edges(&world, Some(5)).iter().all(|e| e.color == 0x0000_ffff), "no key");
    assert!(edges(&world, None).iter().all(|e| e.color == 0x0000_ffff));
    world.tiles[lock].flags |= 0x80;
    assert!(edges(&world, Some(701)).iter().all(|e| e.color == 0x00ff_ffff), "public");
    // Red, green and yellow in the native packed tint order.
    assert_eq!(crate::tile_visuals::item_color(0x0000_ffff), [255, 0, 0, 255]);
    assert_eq!(crate::tile_visuals::item_color(0x00ff_00ff), [0, 255, 0, 255]);
    assert_eq!(crate::tile_visuals::item_color(0x00ff_ffff), [255, 255, 0, 255]);
}
