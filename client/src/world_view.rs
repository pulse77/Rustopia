//! World selector and initial map presentation. Protocol provenance is recorded in docs.
use crate::{
    assets::{self, TextureData},
    items::{ItemDatabase, ItemInfo},
    render::{Action, Canvas, Hit, Rect, Resources, View, WHITE},
    world::World,
};
use std::{collections::HashMap, path::Path};

#[path = "vending_render.rs"]
mod vending_render;

#[path = "tile_prompt.rs"]
mod tile_prompt;
pub(crate) use tile_prompt::Hidden as HiddenCaptions;

#[cfg(test)]
#[path = "wrench_marker_tests.rs"]
mod wrench_marker_tests;

/// One `game/lock_outline.rttex` cell: tile, side column (0 right, 1 below, 2 left,
/// 3 above) and native packed tint.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct LockEdge {
    pub index: usize,
    pub side: u8,
    pub color: u32,
}

/// WorldRenderer::DrawLockAreas: Android 4.13 `0114e2d8`, Windows 2.994 `1402ad584`,
/// 5.63 inlined in `14046d1c0`. Every drawn tile belongs to a non-world lock: the lock
/// itself, or a tile whose parent is that lock. Each side whose neighbour is in the
/// world, is not the lock and does not have the lock as parent gets one outline cell.
/// The tint is red without a key, green with one (owner or access list, the native
/// HasKeyToLock with no tile), and yellow for a public lock (tile flag 0x80).
pub(crate) fn lock_area_edges(
    world: &World,
    db: &ItemDatabase,
    user_id: Option<i32>,
    columns: std::ops::Range<usize>,
    rows: std::ops::Range<usize>,
) -> Vec<LockEdge> {
    let width = world.width as usize;
    let is_lock = |index: usize| {
        let fg = world.tiles[index].foreground;
        db.records.get(fg as usize).is_some_and(|item| item.action == 3)
    };
    let mut edges = Vec::new();
    for row in rows {
        for column in columns.clone() {
            let index = row * width + column;
            let tile = &world.tiles[index];
            let owner = if is_lock(index) {
                index
            } else if tile.parent != 0 {
                tile.parent as usize
            } else {
                continue;
            };
            if tile.parent == 0
                && (crate::world::is_world_lock(tile.foreground) || world.world_lock == Some(index))
            {
                continue;
            }
            let Some(lock) = world.tiles.get(owner) else {
                continue;
            };
            let key = matches!(&lock.extra, Some(crate::world::TileExtra::Lock(l))
                if user_id.is_some_and(|id| l.owner == id || l.access.contains(&id)));
            let color = if lock.flags & 0x80 != 0 {
                0x00ff_ffff
            } else if key {
                0x00ff_00ff
            } else {
                0x0000_ffff
            };
            for (side, [dx, dy]) in [[1i32, 0], [0, 1], [-1, 0], [0, -1]].into_iter().enumerate() {
                let (x, y) = (column as i32 + dx, row as i32 + dy);
                if x < 0 || y < 0 || x >= width as i32 || y >= world.height as i32 {
                    continue;
                }
                let neighbour = y as usize * width + x as usize;
                if neighbour != owner && world.tiles[neighbour].parent as usize != owner {
                    edges.push(LockEdge { index, side: side as u8, color });
                }
            }
        }
    }
    edges
}

fn wrench_marker_indices<'a>(
    world: &'a World,
    db: &'a ItemDatabase,
    player: &crate::avatar::Player,
    selected: u16,
) -> impl Iterator<Item = usize> + 'a {
    // Windows1402478d4/1402761e4: selected category1 and foreground flags bit1.
    let enabled = db
        .records
        .get(selected as usize)
        .is_some_and(|item| item.action == 1);
    // Windows1402a020c quantizes the expanded collider, including right/bottom -1.
    let x0 = ((player.position[0] - 64.) / 32.) as i32;
    let y0 = ((player.position[1] - 64.) / 32.) as i32;
    let x1 = ((player.position[0] + player.size[0] + 64. - 1.) / 32.) as i32 + 1;
    let y1 = ((player.position[1] + player.size[1] + 64. - 1.) / 32.) as i32 + 1;
    let columns = x0.clamp(0, world.width as i32)..x1.clamp(0, world.width as i32);
    let rows = y0.clamp(0, world.height as i32)..y1.clamp(0, world.height as i32);
    rows.flat_map(move |y| {
        columns
            .clone()
            .map(move |x| y as usize * world.width as usize + x as usize)
    })
    .filter(move |index| {
        enabled
            && world
                .tiles
                .get(*index)
                .and_then(|tile| db.records.get(tile.foreground as usize))
                .is_some_and(|item| item.flags & 2 != 0)
    })
}

/// SinPulseByMS (5.63 `140d0fa30`, Android `00e27a50`): sin(2π·(tick mod ms)/ms).
pub(crate) fn sin_pulse_by_ms(now: std::time::Duration, ms: f32) -> f32 {
    let phase = (now.as_millis() % ms as u128) as f32 / ms * 3.141592;
    (phase + phase).sin()
}

fn wrench_marker_alpha(now: std::time::Duration) -> u8 {
    let phase = (now.as_millis() % 1000) as f32 / 1000. * (2. * 3.141592);
    (190. + phase.sin() * 60.) as u8
}

#[derive(Default)]
pub struct Selector {
    pub name: String,
    pub buttons: Vec<MenuButton>,
    pub page: usize,
    pub headings: Vec<(usize, String)>,
    pub hint: String,
    pub log: Vec<String>,
    pub waiting: bool,
    pub create: bool,
}
pub struct MenuButton {
    pub category: bool,
    pub label: String,
    pub target: String,
    pub color: [u8; 4],
}
impl Selector {
    pub fn apply(&mut self, payload: &[u8]) {
        self.buttons.clear();
        self.page = 0;
        self.headings.clear();
        for line in String::from_utf8_lossy(payload).lines().take(256) {
            let f = line.split('|').collect::<Vec<_>>();
            match f.as_slice() {
                ["default", name, ..] if crate::network::session_world_name(name).is_ok() => {
                    self.name = (*name).into()
                }
                // December PID1240 RX239, TX244, RX245. The filter opens the
                // server category menu. Floater names and menu targets are distinct.
                ["add_filter", ..] => self.buttons.push(MenuButton {
                    label: "Filter World Categories".into(),
                    category: true,
                    target: "_catselect_".into(),
                    color: [42, 153, 179, 255],
                }),
                ["add_heading", label, ..] => {
                    self.headings.push((
                        self.buttons.len(),
                        label.replace("<CR>", "").replace("<ROW2>", ""),
                    ));
                }
                ["add_floater", name, rest @ ..]
                    if rest.len() >= 3 && crate::network::session_world_name(name).is_ok() =>
                {
                    let color = rest
                        .iter()
                        .rev()
                        .find(|part| !part.is_empty())
                        .copied()
                        .unwrap_or("");
                    let label = match rest[0].parse::<u32>() {
                        Ok(n) if n > 0 => format!("{name} ({n})"),
                        _ => name.to_string(),
                    };
                    self.buttons.push(MenuButton {
                        label,
                        category: false,
                        target: (*name).into(),
                        color: menu_color(color),
                    });
                }
                ["add_button", label, target, _, color, ..] => self.buttons.push(MenuButton {
                    label: label.replace("<CR>", " "),
                    category: target.contains('_'),
                    target: (*target).into(),
                    color: menu_color(color),
                }),
                _ => {}
            }
        }
        if self.name.is_empty() {
            self.name = "START".into();
        }
        self.waiting = false;
        self.create = false;
        self.hint = if self.name.eq_ignore_ascii_case("START") {
            "Enter a world name to join friends or create your own!".into()
        } else {
            "Checking.....".into()
        };
    }
}
fn menu_color(s: &str) -> [u8; 4] {
    let color = if let Some(hex) = s.strip_prefix("0x") {
        u32::from_str_radix(hex, 16)
    } else {
        s.parse::<u32>()
    };
    color.unwrap_or(0xb24dc5ff).to_be_bytes()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn modern_selector_keeps_world_targets_distinct_from_filter_and_categories() {
        let mut view = Selector::default();
        view.apply(b"default|TEST\nadd_filter|\nadd_heading|Top Worlds<ROW2>|\nadd_floater|START|START|0|0.5|3529161471\nadd_floater|BUY_WINGS|21|0.5|3417414143\n");
        assert_eq!(view.headings, vec![(1, "Top Worlds".to_owned())]);
        assert_eq!(view.buttons[0].target, "_catselect_");
        assert!(view.buttons[0].category);
        assert_eq!(view.buttons[1].color, 3529161471u32.to_be_bytes());
        assert_eq!(view.buttons[2].label, "BUY_WINGS (21)");
        assert!(!view.buttons[2].category);
        view.page = 1;
        view.apply(b"add_button|Random|_-5000|0.7|3529161471|\n");
        assert!(view.headings.is_empty());
        assert_eq!(view.page, 0);
        assert_eq!(view.buttons.len(), 1);
        assert!(view.buttons[0].category);
        assert_eq!(view.buttons[0].target, "_-5000");
    }
    #[test]
    fn seed_icons_grid_and_walkover_info_use_original_assets() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../gameFiles/Growtopia v2-994");
        if !root.join("items.dat").is_file() {
            return;
        }
        let db =
            ItemDatabase::parse_network(&std::fs::read(root.join("items.dat")).unwrap()).unwrap();
        let res = Resources::load(&root).unwrap();
        let (mut world, _, mut player) = crate::avatar::tests::scene();
        for tile in &mut world.tiles {
            if tile.foreground != 0 {
                tile.foreground = 2;
            }
        }
        world.tiles[26].foreground = 5;
        world.tiles[26].flags = 0x11;
        world.tiles[26].extra = Some(crate::world::TileExtra::Tree(
            crate::world::TreeGrowth::new(
                db.records[5].grow_time.saturating_sub(12),
                3,
                std::time::Duration::ZERO,
            ),
        ));
        player.position = [64., 96.];
        let mut players = crate::avatar::Players::default();
        players.local_id = Some(1);
        players.zoom = 3.;
        players.actors.insert(1, player);
        let mut inventory = crate::inventory::Inventory::default();
        inventory.ready = true;
        inventory.capacity = 16;
        inventory.selected = 2;
        for (id, amount) in [(18, 1), (32, 1), (2, 6), (3, 2), (5, 52)] {
            inventory
                .stacks
                .insert(id, crate::inventory::Stack { amount, flags: 0 });
        }
        let mut hud = crate::world_hud::Hud::default();
        hud.console_open = false;
        hud.inventory_y = 950.;
        hud.quick = [Some(18), Some(2), Some(3), Some(5)];
        let mut renderer = WorldRenderer::default();
        renderer
            .load(
                &world,
                &db,
                &root,
                Path::new("target/missing-seed-ui-cache"),
            )
            .unwrap();
        renderer
            .load_inventory(
                &inventory,
                &db,
                &root,
                Path::new("target/missing-seed-ui-cache"),
            )
            .unwrap();
        let draw = |world: &World, inventory: &crate::inventory::Inventory| {
            let mut c = Canvas::new(1024, 768);
            renderer.draw_with_hud(&mut c, &res, world, &db, &players, inventory, &hud, &[]);
            c
        };
        let full = draw(&world, &inventory);
        full.write_png(Path::new("target/seed-ui-preview.png"))
            .unwrap();
        let mut no_grid = inventory.clone();
        no_grid.selected = 18;
        let no_grid_image = draw(&world, &no_grid);
        // Compare the world area, excluding the changed inventory selection border.
        assert_ne!(
            &full.pixels[..1024 * 600 * 4],
            &no_grid_image.pixels[..1024 * 600 * 4]
        );
        let mut no_tree = world.clone();
        no_tree.tiles[26].extra = None;
        assert_ne!(full.pixels, draw(&no_tree, &inventory).pixels);
        let mut icons = Canvas::new(256, 64);
        icons.fill([20, 40, 50, 255]);
        for (n, id) in [2, 3, 4, 5].into_iter().enumerate() {
            renderer.draw_item(
                &mut icons,
                &db,
                id,
                Rect {
                    x: n as f32 * 64.,
                    y: 0.,
                    w: 64.,
                    h: 64.,
                },
            );
        }
        assert_ne!(&icons.pixels[..64 * 4], &icons.pixels[64 * 4..128 * 4]);
        icons
            .write_png(Path::new("target/seed-icons-preview.png"))
            .unwrap();
        assert_eq!(
            crate::tile_visuals::item_color(db.records[3].seed_color),
            [96, 57, 19, 255]
        );
    }
    /// 5.63 LoadTileSheetByIDIcon `14044df30` against the installed client (read only).
    #[test]
    fn load_item_also_loads_an_existing_icon_sheet() {
        let Some(root) = std::env::var_os("LOCALAPPDATA")
            .map(|v| std::path::PathBuf::from(v).join("Growtopia"))
            .filter(|r| r.join("cache/items.dat").is_file())
        else {
            return;
        };
        if !root.join("game/player_handitem_icon.rttex").is_file() {
            return;
        }
        let db = ItemDatabase::parse_offline(&std::fs::read(root.join("cache/items.dat")).unwrap())
            .unwrap();
        let cache = root.join("cache");
        let mut renderer = WorldRenderer::default();
        renderer.load_item(98, &db, &root, &cache).unwrap();
        assert!(renderer.textures.contains_key("game/player_handitem.rttex"));
        assert!(renderer.textures.contains_key("game/player_handitem_icon.rttex"));
        // Dirt's sheet has no `_icon` sibling: remembered as missing, icons use the main sheet.
        renderer.load_item(2, &db, &root, &cache).unwrap();
        let dirt = format!("game/{}", String::from_utf8_lossy(&db.records[2].texture));
        let icon = crate::tile_visuals::icon_texture_path(&dirt[5..]).unwrap();
        if !root.join(&icon).is_file() && !cache.join(&icon).is_file() {
            assert!(renderer.missing_icons.contains(&icon));
            let (t, _) = crate::tile_visuals::icon_source(&renderer.textures, &db.records[2]).unwrap();
            assert!(std::ptr::eq(t, &renderer.textures[&dirt]));
        }
    }
    #[test]
    fn shelf_draws_only_the_assigned_quadrants() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../gameFiles/Growtopia v2-994");
        if !root.join("items.dat").is_file() {
            return;
        }
        let db =
            ItemDatabase::parse_network(&std::fs::read(root.join("items.dat")).unwrap()).unwrap();
        let mut renderer = WorldRenderer::default();
        renderer
            .load_item(2, &db, &root, Path::new("target/missing-tree-cache"))
            .unwrap();
        let mut canvas = Canvas::new(64, 64);
        canvas.fill([0; 4]);
        let extra = crate::world::TileExtra::Known {
            kind: 43,
            bytes: [2u32, 0, 0, 2]
                .into_iter()
                .flat_map(u32::to_le_bytes)
                .collect(),
        };
        renderer.draw_contents(
            &mut canvas,
            &db,
            &extra,
            Rect {
                x: 0.,
                y: 0.,
                w: 64.,
                h: 64.,
            },
        );
        for (x, y, visible) in [
            (16, 16, true),
            (48, 16, false),
            (16, 48, false),
            (48, 48, true),
        ] {
            assert_eq!(canvas.pixels[(y * 64 + x) * 4 + 3] != 0, visible);
        }
    }

    #[test]
    fn original_tree_layers_change_with_growth_and_preserve_bottom_anchor() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../gameFiles/Growtopia v2-994");
        if !root.join("items.dat").is_file() {
            return;
        }
        let db =
            ItemDatabase::parse_network(&std::fs::read(root.join("items.dat")).unwrap()).unwrap();
        let item = &db.records[3];
        let mut renderer = WorldRenderer::default();
        renderer
            .load_item(2, &db, &root, Path::new("target/missing-tree-cache"))
            .unwrap();
        renderer.textures.insert(
            "game/tiles_page1.rttex".into(),
            assets::load_texture(root.join("game/tiles_page1.rttex")).unwrap(),
        );
        let (world, _, _) = crate::avatar::tests::scene();
        let mut tile = world.tiles[26].clone();
        tile.flags = 0x10;
        let mut stages = Vec::new();
        let mut sheet = Canvas::new(240, 100);
        sheet.fill([96, 215, 242, 255]);
        for (i, age) in [0, item.grow_time / 2, item.grow_time]
            .into_iter()
            .enumerate()
        {
            let tree = crate::world::TreeGrowth::new(age, 3, std::time::Duration::ZERO);
            let mut canvas = Canvas::new(100, 100);
            canvas.fill([96, 215, 242, 255]);
            renderer.draw_tree(&mut canvas, &db, item, &tile, &tree, 34., 34., 1., false);
            stages.push(canvas.pixels);
            renderer.draw_tree(
                &mut sheet,
                &db,
                item,
                &tile,
                &tree,
                20. + i as f32 * 70.,
                30.,
                1., false,
            );
        }
        assert_ne!(stages[0], stages[1]);
        assert_ne!(stages[1], stages[2]);
        let mut without_fruit = Canvas::new(100, 100);
        without_fruit.fill([96, 215, 242, 255]);
        let mature = crate::world::TreeGrowth::new(item.grow_time, 0, std::time::Duration::ZERO);
        renderer.draw_tree(&mut without_fruit, &db, item, &tile, &mature, 34., 34., 1., false);
        assert_ne!(without_fruit.pixels, stages[2]);
        sheet
            .write_png(Path::new("target/tree-growth-stages.png"))
            .unwrap();
    }
    #[test]
    fn painted_tiles_follow_563() {
        use super::{TilePass, tile_tint};
        assert_eq!(tile_tint(TilePass::Foreground, 0), [255; 4]);
        assert_eq!(tile_tint(TilePass::Foreground, 0x2000), [255, 0x3c, 0x3c, 255]);
        assert_eq!(tile_tint(TilePass::Foreground, 0x6000), [255, 255, 0x3c, 255]);
        assert_eq!(tile_tint(TilePass::Foreground, 0xa000), [255, 0x3c, 255, 255]);
        assert_eq!(tile_tint(TilePass::Foreground, 0xc000), [0x3c, 255, 255, 255]);
        assert_eq!(tile_tint(TilePass::Foreground, 0xe000), [0x3c, 0x3c, 0x3c, 255]);
        // Paint also reaches the background layer, which 5.43 does not dim.
        assert_eq!(tile_tint(TilePass::Background, 0x8000), [0x3c, 0x3c, 255, 255]);
        // The shadow keeps its own color.
        assert_eq!(tile_tint(TilePass::Shadow, 0xe000), [0, 0, 0, 128]);
    }
    #[test]
    fn backgrounds_are_white_except_flickering_1606_like_543() {
        use super::{ScreenColor, TilePass, background_flicker, tile_tint};
        assert_eq!(tile_tint(TilePass::Background, 0), [255; 4]);
        let mut screen = ScreenColor::default();
        assert_eq!(screen.value, 200);
        assert_eq!(background_flicker([255; 4], &screen), [200, 200, 200, 255]);
        // The random walk stays in 3..=255; below 200 it gains 3 a step, so it hovers near 200.
        let mut seen = std::collections::BTreeSet::new();
        let mut sum = 0i64;
        for _ in 0..10_000 {
            screen.step();
            assert!((3..=255).contains(&screen.value), "{}", screen.value);
            seen.insert(screen.value);
            sum += i64::from(screen.value);
        }
        assert!(seen.len() > 20);
        assert!((190..=230).contains(&(sum / 10_000)), "{}", sum / 10_000);
        screen.value = 255;
        assert_eq!(background_flicker([255, 0x3c, 0x3c, 255], &screen), [255, 0x3c, 0x3c, 255]);
    }
    /// 5.63 OnRender `14046d1c0` / DrawTiles `140467fb0`: which DrawTile calls each pass
    /// makes for item flag 0x2000 (FOREGROUND) and effect 26 (BACKFORE).
    #[test]
    fn tile_passes_follow_563_foreground_flag() {
        use super::{TileJob, TilePass, tile_jobs};
        let (_, db, _) = crate::avatar::tests::scene();
        let plain = db.records[1].clone();
        let front = crate::items::ItemInfo { flags: 0x2000, ..plain.clone() };
        let backfore = crate::items::ItemInfo { visual_effect: 26, ..plain.clone() };
        let jobs = |pass, bg: Option<&crate::items::ItemInfo>, fg: Option<&crate::items::ItemInfo>| {
            tile_jobs(pass, bg, fg).into_iter().flatten().map(|j: TileJob| (j.background, j.front)).collect::<Vec<_>>()
        };
        // Ordinary tiles: background, shadow, foreground; nothing in front of players.
        assert_eq!(jobs(TilePass::Background, Some(&plain), Some(&plain)), [(true, false)]);
        assert_eq!(jobs(TilePass::Shadow, Some(&plain), Some(&plain)), [(false, false)]);
        assert_eq!(jobs(TilePass::Foreground, Some(&plain), Some(&plain)), [(false, false)]);
        assert!(jobs(TilePass::Front, Some(&plain), Some(&plain)).is_empty());
        // A flagged background leaves DrawBackgroundTiles and precedes the foreground.
        assert!(jobs(TilePass::Background, Some(&front), None).is_empty());
        assert_eq!(jobs(TilePass::Shadow, Some(&front), Some(&plain)), [(true, false), (false, false)]);
        assert_eq!(jobs(TilePass::Foreground, Some(&front), Some(&plain)), [(true, false), (false, false)]);
        // A flagged foreground moves in front of the players but still casts its shadow.
        assert!(jobs(TilePass::Foreground, None, Some(&front)).is_empty());
        assert_eq!(jobs(TilePass::Shadow, None, Some(&front)), [(false, false)]);
        assert_eq!(jobs(TilePass::Front, None, Some(&front)), [(false, true)]);
        // BACKFORE draws behind and again in front, with two shadows.
        assert_eq!(jobs(TilePass::Foreground, None, Some(&backfore)), [(false, false)]);
        assert_eq!(jobs(TilePass::Front, None, Some(&backfore)), [(false, true)]);
        assert_eq!(jobs(TilePass::Shadow, None, Some(&backfore)), [(false, true), (false, false)]);
    }
    /// 5.63 DrawTile effects: wobble `140462eb5`, scroll `1404613a6`, glow `14045dfa9`,
    /// wavy offset (OnRender m_sinPulse), achievement `14045f570`, effect 37 `1404631e9`.
    #[test]
    fn tile_effects_follow_563_drawtile() {
        use std::time::Duration;
        assert_eq!(super::wobble_scale(0, 0, 0), [0.9, 0.9]);
        // 250 ms into the 1000 ms period: sin = 1.
        let [sx, _] = super::wobble_scale(0, 0, 250);
        assert!((sx - 1.1).abs() < 1e-5);
        // Tile bytes shift the phase by 0x241·x + 0x173·y, wrapping at 256 tiles.
        assert_eq!(super::wobble_scale(256, 0, 0), super::wobble_scale(0, 0, 0));
        assert_ne!(super::wobble_scale(1, 0, 0), super::wobble_scale(0, 0, 0));
        assert_eq!(super::scroll_offset(1000, 500), 16.);
        assert_eq!(super::scroll_offset(-1000, 250), 24.);
        assert_eq!(super::scroll_offset(0, 250), 0.);
        // At tick 0 the glow pulse is 0.5: offsets (8, 8)·0.5·zoom rotated by 90° steps.
        let copies = super::glow_copies(Duration::ZERO, 2.);
        assert_eq!(copies[0], ([8., 8.], 2.5));
        assert!((copies[1].0[0] + 8.).abs() < 1e-4 && (copies[1].0[1] - 8.).abs() < 1e-4);
        assert_eq!(super::wavy_offset(Duration::ZERO, 2.), [0., 0.]);
        let (world, db, _) = crate::avatar::tests::scene();
        let mut tile = world.tiles[0].clone();
        assert_eq!(super::achievement_cell(&tile), ("game/amorkolg.rttex", [15, 7]));
        tile.extra = Some(crate::world::TileExtra::Known { kind: 10, bytes: vec![1, 0, 0, 0, 0x80 + 20] });
        assert_eq!(super::achievement_cell(&tile), ("game/amorkasd.rttex", [4, 1]));
        assert_eq!(super::flag_name(&tile), "us");
        tile.foreground = 3394;
        tile.extra = Some(crate::world::TileExtra::Known { kind: 33, bytes: vec![2, 0, b'f', b'i'] });
        assert_eq!(super::flag_name(&tile), "fi");
        // Effect 37 spins only while the effect timer runs, reversed by tile flag 0x20.
        let item = crate::items::ItemInfo { visual_effect: 37, audio_volume: 1000, ..db.records[1].clone() };
        tile.effect_timer = Duration::ZERO;
        assert_eq!(super::tile_spin(&item, &tile, 0, Duration::from_millis(250), false), None);
        tile.effect_timer = Duration::from_millis(900);
        assert_eq!(super::tile_spin(&item, &tile, 0, Duration::from_millis(250), false), Some((90., 1.)));
        tile.flags |= 0x20;
        assert_eq!(super::tile_spin(&item, &tile, 0, Duration::from_millis(250), false), Some((270., 1.)));
    }
    /// 5.43 OnRender WR.c:10755: tinted water for enabled 5602 and 4658.
    #[test]
    fn water_texture_follows_543() {
        let (world, _, _) = crate::avatar::tests::scene();
        let mut tile = world.tiles[0].clone();
        assert_eq!(super::water_texture(&tile), None);
        tile.foreground = 5602;
        assert_eq!(super::water_texture(&tile), None);
        tile.flags = 0x40;
        assert_eq!(super::water_texture(&tile), Some("game/darkbluewater.rttex"));
        tile.foreground = 4658;
        assert_eq!(super::water_texture(&tile), Some("game/greenwater.rttex"));
    }
    #[test]
    fn fire_overlay_follows_543_drawwater() {
        use crate::tile_visuals::{FIRE, WATER};
        let (mut world, _, _) = crate::avatar::tests::scene();
        world.width = 3;
        world.height = 3;
        let blank = crate::world::Tile { foreground: 0, background: 0, flags: 0, ..world.tiles[0].clone() };
        world.tiles = vec![blank; 9];
        let at = std::time::Duration::ZERO;
        assert!(super::fire_overlay(&world, 1, 1, at).is_none());
        world.tiles[4].flags = FIRE;
        // A lone fire: ChooseVisual_Flag cell 12; the map edge does not count as fire.
        let (centre, frame) = super::fire_overlay(&world, 1, 1, at).unwrap();
        assert_eq!(frame, 12);
        // At tick 0 every SinPulseByMS is 0: tile centre, 5 px up.
        assert_eq!(centre, [48., 43.]);
        world.tiles[0].flags = FIRE;
        assert_eq!(super::fire_overlay(&world, 0, 0, at).unwrap().1, 12);
        // Water, by contrast, treats the map edge as water: W, N and NW set gives cell 8.
        assert_eq!(crate::tile_visuals::water_frame(&world, 0, 0), 8);
        // Right and below burn too.
        world.tiles[5].flags = FIRE;
        world.tiles[7].flags = FIRE;
        assert_eq!(super::fire_overlay(&world, 1, 1, at).unwrap().1, 45);
        world.tiles[8].flags = FIRE;
        assert_eq!(super::fire_overlay(&world, 1, 1, at).unwrap().1, 5);
        // Water puts the fire out.
        world.tiles[4].flags = FIRE | WATER;
        assert!(super::fire_overlay(&world, 1, 1, at).is_none());
        // The jitter is a sum of four pulses: |dx| <= 3 and |dy| <= 4.
        world.tiles[4].flags = FIRE;
        for ms in (0..5000).step_by(37) {
            let (c, _) = super::fire_overlay(&world, 1, 1, std::time::Duration::from_millis(ms)).unwrap();
            assert!((c[0] - 48.).abs() <= 3.01 && (c[1] - 43.).abs() <= 4.01, "{c:?}");
        }
    }
    #[test]
    fn egg_scale_follows_563() {
        assert_eq!(egg_scale(0), 0.3);
        assert!((egg_scale(1000) - 1.15).abs() < 1e-6);
        assert!((egg_scale(2000) - 2.0).abs() < 1e-6);
        assert!(egg_scale(3000) > 2.0); // not capped
    }

    #[test]
    fn tree_shadow_scale_follows_563() {
        // 5.63 DrawTree 140469d50 and the OnRender shadow pass at 14046d73e.
        assert_eq!(super::tree_scale(0, 0.1, false), 1.);
        assert_eq!(super::tree_scale(0, 0.1, true), 1.);
        assert_eq!(super::tree_scale(0x10, 0.1, false), 0.1 + 0.2);
        assert_eq!(super::tree_scale(0x10, 0.1, true), 0.3);
        assert_eq!(super::tree_scale(0x10, 0.6, true), 0.6);
        assert_eq!(super::tree_scale(0x10, 1., false), 1.2);
        assert_eq!(super::tree_scale(0x10, 1., true), 1.);
    }
    #[test]
    fn test_world_reference_view() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../gameFiles/Growtopia v2-994");
        if !root.join("items.dat").is_file() {
            return;
        }
        let db =
            ItemDatabase::parse_network(&std::fs::read(root.join("items.dat")).unwrap()).unwrap();
        let res = Resources::load(&root).unwrap();
        let (mut world, _, mut player) = crate::avatar::tests::scene();
        world.width = 100;
        world.height = 60;
        world.tiles = vec![world.tiles[0].clone(); 6000];
        for tile in &mut world.tiles[2500..] {
            tile.foreground = 2;
            tile.background = 14;
        }
        let mut renderer = WorldRenderer::default();
        renderer
            .load(&world, &db, &root, Path::new("target/no-cache"))
            .unwrap();
        let mut inventory = crate::inventory::Inventory::default();
        inventory.ready = true;
        inventory.stacks.insert(
            18,
            crate::inventory::Stack {
                amount: 1,
                flags: 0,
            },
        );
        renderer
            .load_inventory(&inventory, &db, &root, Path::new("target/no-cache"))
            .unwrap();
        let mut players = crate::avatar::Players::default();
        players.zoom = 1.6105101;
        player.position = [2094., 770.];
        player.country = Some("gb".into());
        player.grounded = true;
        player.facing_left = true;
        players.local_id = Some(player.net_id);
        players.actors.insert(player.net_id, player);
        let mut hud = crate::world_hud::Hud::default();
        hud.inventory_y = 1015.5;
        hud.console_y = 281.4;
        let camera = WorldRenderer::camera_with_hud(&world, &db, &players, [1024., 768.], &hud);
        assert!((camera.origin[0] - 1786.0884).abs() < 0.01);
        assert!((camera.origin[1] - 497.9481).abs() < 0.01);
        let mut canvas = Canvas::new(1024, 768);
        renderer.draw_with_hud(
            &mut canvas,
            &res,
            &world,
            &db,
            &players,
            &inventory,
            &hud,
            &[],
        );
        canvas
            .write_png(Path::new("target/reference-view.png"))
            .unwrap();
        hud.inventory_y = 966.;
        hud.console_y = 230.4;
        let actor = players.actors.get_mut(&players.local_id.unwrap()).unwrap();
        actor.position[0] = 1600.;
        actor.facing_left = false;
        for (zoom, x, y, path) in [
            (2., 1354., 570.6, "target/hud-normal.png"),
            (2.42, 1398.4298, 607.80994, "target/hud-zoom.png"),
        ] {
            players.zoom = zoom;
            let camera = WorldRenderer::camera_with_hud(&world, &db, &players, [1024., 768.], &hud);
            assert!((camera.origin[0] - x).abs() < 0.01);
            assert!((camera.origin[1] - y).abs() < 0.01);
            let mut canvas = Canvas::new(1024, 768);
            renderer.draw_with_hud(
                &mut canvas,
                &res,
                &world,
                &db,
                &players,
                &inventory,
                &hud,
                &[],
            );
            // Left console edge in the captured 1024x768 OpenGL frame.
            // Allow one color level for the difference in blend rounding.
            for (x, expected) in [(1, [135, 184, 203]), (4, [85, 115, 127]), (5, [1, 1, 1])] {
                let start = (64 * 1024 + x) * 4;
                for (actual, target) in canvas.pixels[start..start + 3].iter().zip(expected) {
                    assert!(actual.abs_diff(target) <= 1);
                }
            }
            canvas.write_png(Path::new(path)).unwrap();
        }
    }

    #[test]
    fn original_crack_atlas_changes_partial_damage_and_restores_clean_pixels() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../gameFiles/Growtopia v2-994");
        if !root.join("items.dat").is_file() {
            return;
        }
        let db =
            ItemDatabase::parse_network(&std::fs::read(root.join("items.dat")).unwrap()).unwrap();
        let res = Resources::load(&root).unwrap();
        let (mut world, _, _) = crate::avatar::tests::scene();
        for tile in &mut world.tiles {
            tile.foreground = 0;
        }
        world.tiles[26].foreground = 2;
        let mut renderer = WorldRenderer::default();
        renderer
            .load(
                &world,
                &db,
                &root,
                Path::new("target/missing-crack-test-cache"),
            )
            .unwrap();
        let players = crate::avatar::Players::default();
        let inventory = crate::inventory::Inventory::default();
        let mut hud = crate::world_hud::Hud::default();
        hud.inventory_open = false;
        hud.console_open = false;
        let draw = |world: &World| {
            let mut canvas = Canvas::new(1024, 768);
            renderer.draw_with_hud(
                &mut canvas,
                &res,
                world,
                &db,
                &players,
                &inventory,
                &hud,
                &[],
            );
            canvas
        };
        let clean = draw(&world);
        world.tiles[26].damage.amount = 6;
        let first = draw(&world);
        world.tiles[26].damage.amount = 12;
        let second = draw(&world);
        assert_ne!(clean.pixels, first.pixels);
        assert_ne!(first.pixels, second.pixels);
        world.tiles[26]
            .damage
            .expire(std::time::Duration::from_millis(1));
        assert_eq!(clean.pixels, draw(&world).pixels);
        first
            .write_png(Path::new("target/dirt-crack-first.png"))
            .unwrap();
        second
            .write_png(Path::new("target/dirt-crack-second.png"))
            .unwrap();
    }
    #[test]
    fn menu_records_preserve_case_label_target_and_replace_previous_buttons() {
        let mut menu = Selector::default();
        menu.apply(b"default|TESTs\nadd_floater|TESTs|0|0.5|3529161471\nadd_button|Top Worlds|MENU_TOP|0.5|0xff00ffff\n");
        assert_eq!(menu.name, "TESTs");
        assert_eq!(menu.buttons.len(), 2);
        assert_eq!(menu.buttons[1].label, "Top Worlds");
        assert_eq!(menu.buttons[1].target, "MENU_TOP");
        assert_eq!(menu.buttons[0].color, [210, 90, 186, 255]);
        menu.apply(b"default|OTHER\n");
        assert!(menu.buttons.is_empty());
        assert_eq!(menu.name, "OTHER");
    }
    #[test]
    fn mouse_target_uses_draw_camera_and_excludes_inventory_and_header() {
        let world = World {
            respawn_timeout: false,
            adventure: Default::default(),
            battle_weather: None,
            version: 1,
            flags: 0,
            name: b"TEST".to_vec(),
            width: 100,
            height: 60,
            tiles: vec![],
            world_lock: None,
            objects: vec![],
            last_object_uid: 0,
            serialization: None,
            environment: None,
        };
        let db = ItemDatabase {
            version: 1,
            records: vec![],
        };
        let mut players = crate::avatar::Players::default();
        for zoom in [1., 2., 3.] {
            players.zoom = zoom;
            let viewport = [1024., 768.];
            let point =
                camera(&world, &db, &players, viewport).project([50. * 32. + 16., 29. * 32. + 16.]);
            assert_eq!(
                target(&world, &db, &players, viewport, point),
                Some([50, 29])
            );
            for excluded in [
                [512., 55.],
                [512., 700.],
                [-1., 300.],
                [1024., 300.],
                [f32::NAN, 300.],
            ] {
                assert_eq!(target(&world, &db, &players, viewport, excluded), None);
            }
        }
    }
}

pub fn selector(c: &mut Canvas, res: &Resources, v: &View) {
    let w = c.width as f32;
    let h = c.height as f32;
    let sx = w / 1024.;
    let sy = h / 768.;
    // The original generic menu artwork is also the world selector background.
    c.rect(Rect { x: 0., y: 0., w, h }, [0, 35, 48, 150]);
    let panel = Rect {
        x: 46. * sx,
        y: 0.,
        w: 880. * sx,
        h: 128. * sy,
    };
    c.nine_slice(
        res.tex("game/gui_box_upwhite.rttex"),
        panel,
        [126, 175, 191, 255],
        6. * sx,
    );
    c.rect(
        Rect {
            x: panel.x + 4. * sx,
            y: panel.y + 4. * sy,
            w: panel.w - 8. * sx,
            h: panel.h - 8. * sy,
        },
        [30, 98, 124, 255],
    );
    let (font, scale) = res.font(22. * sy);
    let lines: Vec<String> = v.selector.log[v.selector.log.len().saturating_sub(4)..]
        .iter()
        .flat_map(|line| crate::text_wrap::rows(font, line, scale, panel.w - 20. * sx))
        .collect();
    let lines = &lines[lines.len().saturating_sub(4)..];
    c.clip = Some(panel);
    for (i, line) in lines.iter().enumerate() {
        c.label(
            res,
            line,
            panel.x + 10. * sx,
            (9. + 25. * i as f32) * sy,
            22. * sy,
            WHITE,
            false,
        );
    }
    c.clip = None;
    let hint = if v.selector.hint.is_empty() {
        "Enter a world name to check it."
    } else {
        &v.selector.hint
    };
    c.label(res, hint, 264. * sx, 141. * sy, 25. * sy, WHITE, false);
    c.label(
        res,
        "World Name:",
        45. * sx,
        186. * sy,
        38. * sy,
        WHITE,
        false,
    );
    let field = Rect {
        x: 254. * sx,
        y: 172. * sy,
        w: 630. * sx,
        h: 60. * sy,
    };
    c.nine_slice(
        res.tex("game/gui_box_upwhite.rttex"),
        field,
        [88, 118, 132, 255],
        6. * sx,
    );
    c.clip = Some(Rect {
        x: field.x + 10. * sx,
        y: field.y + 4. * sy,
        w: field.w - 20. * sx,
        h: field.h - 8. * sy,
    });
    if v.focused == Some(5) && v.selected {
        c.rect(
            Rect {
                x: field.x + 10. * sx,
                y: field.y + 10. * sy,
                w: field.w - 20. * sx,
                h: 36. * sy,
            },
            [45, 123, 175, 200],
        );
    }
    c.label(
        res,
        &v.selector.name,
        field.x + 10. * sx,
        field.y + 10. * sy,
        38. * sy,
        WHITE,
        false,
    );
    c.clip = None;
    if !v.selector.waiting {
        c.hits.push(Hit {
            rect: field,
            action: Action::Field(5),
        });
    }
    if !v.selector.waiting {
        // Flow in 1024x768 logical units. Preserve server indices even for
        // duplicate names in the recent and random world sections.
        let buttons = &v.selector.buttons;
        let filter = buttons.iter().position(|b| b.target == "_catselect_");
        let mut cells = Vec::new();
        let mut titles = Vec::new();
        let mut page = 0;
        let top = if filter.is_some() { 288. } else { 251. };
        let (mut x, mut y, mut row_height) = (20., top, 0_f32);
        for (i, button) in buttons.iter().enumerate() {
            if Some(i) == filter {
                continue;
            }
            let (height, size, gap) = if button.category {
                (52., 43., 34.)
            } else {
                (40., 32., 29.)
            };
            let (font, scale) = res.font(size);
            let width = (font.text_width(&button.label, scale) + 12.).min(982.);
            let heading = v.selector.headings.iter().find(|(at, _)| *at == i);
            if x > 20. && (heading.is_some() || x + width > 1004.) {
                x = 20.;
                y += row_height;
                row_height = 0.;
            }
            if heading.is_some() && y > top {
                y += 28.;
            }
            if y + height > 569. {
                page += 1;
                x = 20.;
                y = top;
                row_height = 0.;
            }
            if let Some((_, title)) = heading {
                if y == top && filter.is_none() {
                    y += 32.;
                }
                titles.push((page, y - 29., title));
            }
            cells.push((page, i, x, y, width, height, size));
            row_height = row_height.max(height + if button.category { 18. } else { 13. });
            x += width + gap;
        }
        let active = v.selector.page.min(page);
        let s = sx.min(sy);
        for (p, y, title) in titles {
            if p == active {
                c.clip = Some(Rect {
                    x: 25. * sx,
                    y: y * sy,
                    w: 740. * sx,
                    h: 28. * sy,
                });
                c.label(res, title, 25. * sx, y * sy, 24. * s, WHITE, false);
                c.clip = None;
            }
        }
        if let Some(i) = filter {
            cells.push((active, i, 780., 251., 214., 30., 21.));
        }
        for (p, i, x, y, width, height, size) in cells {
            if p != active {
                continue;
            }
            let button = &buttons[i];
            let rect = Rect {
                x: x * sx,
                y: y * sy,
                w: width * sx,
                h: height * sy,
            };
            c.nine_slice(
                res.tex("game/gui_box_upwhite.rttex"),
                rect,
                button.color,
                6. * s,
            );
            c.clip = Some(rect);
            let (font, scale) = res.font(size * s);
            let text_width = font.text_width(&button.label, scale);
            let fit = ((rect.w - 10. * s) / text_width.max(1.)).min(1.);
            c.label(
                res,
                &button.label,
                rect.x + (rect.w - text_width * fit) * 0.5,
                rect.y + (rect.h - size * s * fit) * 0.5,
                size * s * fit,
                WHITE,
                false,
            );
            c.clip = None;
            c.hits.push(Hit {
                rect,
                action: Action::RecentWorld(i),
            });
        }
        if page > 0 {
            for (index, label, x) in [
                ((active + page) % (page + 1), "Prev", 390.),
                ((active + 1) % (page + 1), "Next", 630.),
            ] {
                c.button(
                    res,
                    label,
                    x * sx,
                    580. * sy,
                    22. * s,
                    6. * s,
                    true,
                    [88, 118, 132, 255],
                    Action::WorldPage(index),
                );
            }
            c.label(
                res,
                &format!("{} / {}", active + 1, page + 1),
                470. * sx,
                580. * sy,
                22. * s,
                WHITE,
                true,
            );
        }
    }
    c.button(
        res,
        "Back",
        42. * sx,
        630. * sy,
        h / 9.,
        22. * sx,
        false,
        [88, 118, 132, 255],
        Action::Page(crate::render::Page::Online),
    );
    if !v.selector.waiting {
        c.button(
            res,
            if v.selector.create {
                "Create World"
            } else {
                "Enter World"
            },
            (if v.selector.create { 531. } else { 600. }) * sx,
            630. * sy,
            h / 9.,
            22. * sx,
            false,
            [88, 118, 132, 255],
            Action::EnterWorld,
        );
    } else {
        c.label(
            res,
            "Entering world...",
            580. * sx,
            660. * sy,
            40. * sy,
            WHITE,
            true,
        );
    }
}

#[derive(Default)]
pub struct WorldRenderer {
    pub(crate) sky: crate::render::WorldSky,
    pub(crate) weather: crate::weather::Sim,
    pub(crate) textures: HashMap<String, TextureData>,
    /// Which 32x32 cells of each item atlas have no transparent pixel.
    opaque: HashMap<String, Vec<bool>>,
    /// `_icon` sheets already looked for and absent, so the lookup happens once per sheet.
    missing_icons: std::collections::HashSet<String>,
    /// What the icons of the interface depend on.
    pub(crate) icons: crate::small_details::IconState,
    /// Effect sheets that could not be loaded, so each is tried once.
    missing_effects: std::collections::HashSet<std::sync::Arc<str>>,
    pub(crate) screen_color: ScreenColor,
    pub(crate) fish: crate::fish_tank::FishTanks,
    pub(crate) music: crate::world_music::WorldMusic,
    pub(crate) darkness: crate::darkness::Darkness,
    pub(crate) machines: crate::tile_machines::Machines,
    pub(crate) emitters: crate::tile_emitters::Emitters,
    /// Blocks whose effects come from the installed game's XML files.
    pub(crate) tile_files: crate::tile_files::TileFiles,
    pub(crate) extras: crate::tile_extras_view::Extras,
    /// Captions of the tile underfoot and of those just left.
    captions: crate::tile_info::Fading<tile_prompt::Prompt>,
}

fn opaque_cells(t: &TextureData) -> Vec<bool> {
    let (columns, rows) = (t.original_width / 32, t.original_height / 32);
    (0..columns * rows)
        .map(|cell| {
            let (x, y) = ((cell % columns * 32) as usize, (cell / columns * 32) as usize);
            (y..y + 32).all(|y| {
                let row = (y * t.width as usize + x) * 4;
                t.rgba[row..row + 128].chunks_exact(4).all(|p| p[3] == 255)
            })
        })
        .collect()
}

pub fn camera(
    world: &World,
    db: &ItemDatabase,
    players: &crate::avatar::Players,
    viewport: [f32; 2],
) -> crate::avatar::Camera {
    let center = players
        .local()
        .map(|p| {
            [
                p.position[0] + p.size[0] * 0.5,
                p.position[1] + p.size[1] * 0.5,
            ]
        })
        .unwrap_or_else(|| {
            let door = world.tiles.iter().position(|t| {
                db.records
                    .get(t.foreground as usize)
                    .is_some_and(|i| i.action == 2)
            });
            door.map(|i| {
                [
                    (i as u32 % world.width) as f32 * 32.,
                    (i as u32 / world.width) as f32 * 32.,
                ]
            })
            .unwrap_or([world.width as f32 * 16., world.height as f32 * 16.])
        });
    crate::avatar::Camera::follow(
        world,
        center,
        viewport,
        players.zoom,
        crate::world_hud::edges(viewport, &Default::default()),
    )
}
pub fn target(
    world: &World,
    db: &ItemDatabase,
    players: &crate::avatar::Players,
    viewport: [f32; 2],
    screen: [f32; 2],
) -> Option<[i32; 2]> {
    if crate::world_hud::blocks_point(viewport, &Default::default(), screen) {
        return None;
    }
    let cam = camera(world, db, players, viewport);
    let tile = [
        ((screen[0] / cam.zoom + cam.origin[0]) / 32.).floor() as i32,
        ((screen[1] / cam.zoom + cam.origin[1]) / 32.).floor() as i32,
    ];
    (tile[0] >= 0 && tile[1] >= 0 && tile[0] < world.width as i32 && tile[1] < world.height as i32)
        .then_some(tile)
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum TilePass {
    Background,
    Shadow,
    Foreground,
    /// 5.63 DrawTiles(1) after the avatars: flag-0x2000 and effect 26 foregrounds.
    Front,
}

/// One DrawTile call of a pass for one cell: the layer, and DrawTile's `front` argument.
#[derive(Clone, Copy, PartialEq, Debug)]
struct TileJob {
    background: bool,
    front: bool,
}

/// The DrawTile calls a pass makes for one cell, in order. 5.63 OnRender `14046d1c0`:
/// DrawBackgroundTiles (`140459980`) skips a background with item flag 0x2000 and fills it
/// like an empty cell; the inlined shadow loop (`14046d8c5`/`912`/`95e`) shadows such a
/// background, then an effect 26 foreground at its front frame, then every foreground;
/// DrawTiles(0) (`140467fb0`, `140468600`) draws such a background before the foreground and
/// skips flag-0x2000 foregrounds; DrawTiles(1) after the avatars draws them and effect 26.
fn tile_jobs(pass: TilePass, background: Option<&ItemInfo>, foreground: Option<&ItemInfo>) -> [Option<TileJob>; 3] {
    let bg_front = background.is_some_and(crate::tile_visuals::in_front);
    let layer = |background, front| TileJob { background, front };
    let mut jobs = Jobs::default();
    match pass {
        TilePass::Background => {
            if background.is_some() && !bg_front {
                jobs.push(layer(true, false));
            }
        }
        TilePass::Shadow => {
            if bg_front {
                jobs.push(layer(true, false));
            }
            if let Some(item) = foreground {
                if item.visual_effect == 26 {
                    jobs.push(layer(false, true));
                }
                jobs.push(layer(false, false));
            }
        }
        TilePass::Foreground => {
            if bg_front {
                jobs.push(layer(true, false));
            }
            if foreground.is_some_and(|item| !crate::tile_visuals::in_front(item)) {
                jobs.push(layer(false, false));
            }
        }
        TilePass::Front => {
            if foreground.is_some_and(|item| crate::tile_visuals::in_front(item) || item.visual_effect == 26) {
                jobs.push(layer(false, true));
            }
        }
    }
    jobs.0
}

#[derive(Default)]
struct Jobs([Option<TileJob>; 3], usize);
impl Jobs {
    fn push(&mut self, job: TileJob) {
        self.0[self.1] = Some(job);
        self.1 += 1;
    }
}

/// WorldRenderer::m_sinPulse (5.63 OnRender end, `14046d1c0`): 2·SinPulseByMS(2700) and
/// 2·SinPulseByMS(1700) times the camera scale. DrawTile adds it to effect 9/10 tiles
/// (`14045f52d`).
fn wavy_offset(now: std::time::Duration, zoom: f32) -> [f32; 2] {
    [2. * sin_pulse_by_ms(now, 2700.) * zoom, 2. * sin_pulse_by_ms(now, 1700.) * zoom]
}

/// SinPulseByCustomTimerMS (5.63 `140d0fa00`): sin(2π · (t mod period) / period).
fn sin_pulse_custom(period: u32, t: u32) -> f32 {
    ((t % period) as f32 / period as f32 * std::f32::consts::TAU).sin()
}

/// Effect 43 wobble (5.63 DrawTile `140462eb5`): per-axis scale factors, before the camera
/// scale, from the tile's x/y bytes.
fn wobble_scale(column: usize, row: usize, ms: u32) -> [f32; 2] {
    let t = ms
        .wrapping_add((column as u32 & 0xff).wrapping_mul(0x241))
        .wrapping_add((row as u32 & 0xff).wrapping_mul(0x173));
    [sin_pulse_custom(1000, t) * 0.2 + 0.9, sin_pulse_custom(800, t) * 0.2 + 0.9]
}

/// Effect 44 scroll (5.63 DrawTile `1404613a6`): source-rectangle y offset in texels. A
/// positive frame interval scrolls down the sheet, a negative one the other way.
fn scroll_offset(interval: i32, ms: u32) -> f32 {
    if interval > 0 {
        (ms % interval as u32) as f32 * 32. / interval as f32
    } else if interval < 0 {
        let period = interval.unsigned_abs();
        32. - (ms % period) as f32 * 32. / period as f32
    } else {
        0.
    }
}

/// RENDER_FX_GLOW (0x1000, ItemInfo +0x33c, items.dat v7 word): 5.63 DrawTile
/// `14045dfa9`-`14045e142` draws four additive copies of the tile frame before it, colour
/// 0x80808080, at g = SinGamePulseByMS(1000)·0.5 + 0.5. Copy i at angle i·90° moves by
/// ((cos − sin)·8g, (cos + sin)·8g)·camera scale; its scale is g + camera scale.
/// Returns (screen offset, size factor) per copy, before the camera position.
fn glow_copies(now: std::time::Duration, zoom: f32) -> [([f32; 2], f32); 4] {
    let g = sin_pulse_by_ms(now, 1000.) * 0.5 + 0.5;
    std::array::from_fn(|i| {
        let (sin, cos) = (i as f32 * std::f32::consts::FRAC_PI_2).sin_cos();
        ([(cos - sin) * 8. * g * zoom, (cos + sin) * 8. * g * zoom], g + zoom)
    })
}

fn glows(item: &ItemInfo) -> bool {
    item.extension_v7.as_ref().is_some_and(|(fx, _)| fx & 0x1000 != 0)
}

/// Achievement block (action 0x28): 5.63 DrawTile `14045f570` reads the extra byte (0x7f
/// without one); 0x80 and up use `game/amorkasd.rttex`, otherwise `game/amorkolg.rttex`, cell
/// GetFramesFromAchievementID (`140438090`): (v % 16, v / 16) of v = id & 0x7f.
fn achievement_cell(tile: &crate::world::Tile) -> (&'static str, [u32; 2]) {
    let id = match &tile.extra {
        Some(crate::world::TileExtra::Known { kind: 10, bytes }) => bytes.get(4).copied().unwrap_or(0x7f),
        _ => 0x7f,
    };
    let sheet = if id >= 0x80 { "game/amorkasd.rttex" } else { "game/amorkolg.rttex" };
    let v = u32::from(if id >= 0x80 { id - 0x80 } else { id });
    (sheet, [v % 16, v / 16])
}

/// Flag block (action 74) texture: the extra's name for item 3394 (the only one that
/// serializes one), otherwise the native default "us". 5.43 DrawTile WR.c:21143.
fn flag_name(tile: &crate::world::Tile) -> String {
    if tile.foreground == 3394
        && let Some(crate::world::TileExtra::Known { kind: 33, bytes }) = &tile.extra
        && let Some(len) = bytes.get(..2).map(|b| u16::from_le_bytes([b[0], b[1]]) as usize)
        && let Some(name) = bytes.get(2..2 + len)
    {
        return String::from_utf8_lossy(name).into_owned();
    }
    "us".into()
}
const SHADOW: [u8; 4] = [0, 0, 0, 128];

/// Vertex tint for a tile sprite. The shadow is black at alpha 0x80 (5.63 OnRender
/// `14046d7c2`, offset -4,+4). Paint (5.63 `140696d10`) replaces white on either layer.
/// How the note blocks look: their owner can hide them from visitors.
#[derive(Clone, Copy, PartialEq)]
enum Notes {
    Plain,
    Faint,
    Hidden,
}
/// The background dimming to 180 is the 2.994 value; no such constant was found in the
/// 5.63 DrawTile, so it stays as before and the paint is multiplied into it.
/// Rotated tile draws in 5.63 DrawTile (`14045da90`), centred on the tile.
/// Effect 29 spins once per item frame interval (`+0x164`), reversed when mirrored; effects
/// 40/41 tilt by a per-tile pseudo-random -5..4 degrees and draw 1.07x larger.
/// Returns (degrees, scale).
/// Effect 37 spins the same way while the tile's effect timer runs (Tile::GetEffectTimeLeft,
/// 5.63 `140694e60`; DrawTile `1404631e9`), reversed also by tile flag 0x20.
fn tile_spin(
    item: &crate::items::ItemInfo,
    tile: &crate::world::Tile,
    index: usize,
    now: std::time::Duration,
    mirrored: bool,
) -> Option<(f32, f32)> {
    let ms = now.as_millis() as u32;
    let spins = item.visual_effect == 29
        || item.visual_effect == 37 && crate::hazards::remaining_ms(tile, now) > 0;
    match item.visual_effect {
        _ if spins => {
            let interval = u32::from(item.audio_volume).max(1);
            let degrees = (ms % interval) as f32 * 360. / interval as f32;
            let reverse = mirrored || item.visual_effect == 37 && tile.flags & 0x20 != 0;
            Some((if reverse { 360. - degrees } else { degrees }, 1.))
        }
        40 | 41 => Some((crate::tile_visuals::random_tilt(index), 1.07)),
        _ => None,
    }
}

/// Effects 19/45 (5.63 DrawTile `14045da90`): a second frame drawn over the tile, upper-left
/// aligned, white with a pulsing alpha. The frame is one atlas row down for texture types 3, 7
/// and 8, otherwise the next frame. The pulse is SinPulseByMS over the item frame interval,
/// phase-shifted by x*(interval/10) and y*(interval/13). Returns (linear frame, alpha).
fn pulse_layer(
    item: &crate::items::ItemInfo,
    frame: [u32; 2],
    columns: u32,
    x: usize,
    y: usize,
    ms: u32,
) -> Option<(u32, u8)> {
    if !matches!(item.visual_effect, 19 | 45) {
        return None;
    }
    let base = frame[1] * columns + frame[0];
    let next = matches!(item.texture_type, 3 | 7 | 8);
    let layer = if next { base + columns } else { base + 1 };
    Some((layer, pulse_alpha(item, x, y, ms)))
}

/// `SinPulseByCustomTimerMS` with the phase of a tile, as an opacity.
fn pulse_alpha(item: &crate::items::ItemInfo, x: usize, y: usize, ms: u32) -> u8 {
    let interval = u32::from(item.audio_volume).max(1);
    let phase = (interval / 10)
        .wrapping_mul(x as u32)
        .wrapping_add(ms)
        .wrapping_add((interval / 13).wrapping_mul(y as u32));
    let pulse = ((phase % interval) as f32 / interval as f32 * std::f32::consts::TAU).sin();
    ((pulse + 1.) * 0.5 * 255.) as u8
}

fn tile_tint(pass: TilePass, flags: u16) -> [u8; 4] {
    // 5.43 DrawBackgroundTiles 140ac2c40 (WR.c:5199) passes tile tint 0, so DrawTile
    // 140ac7080 (WR.c:17920) keeps the default 0xffffffff for backgrounds too: no dimming.
    let base = match pass {
        TilePass::Shadow => return SHADOW,
        TilePass::Background | TilePass::Foreground | TilePass::Front => WHITE,
    };
    let Some(paint) = crate::tile_visuals::paint_color(flags) else {
        return base;
    };
    std::array::from_fn(|i| (u16::from(base[i]) * u16::from(paint[i]) / 255) as u8)
}

/// Background 1606 (0x646) is drawn in `m_screenColor * 0x1010100 + 0xff`, an opaque grey
/// (5.43 DrawTile WR.c:17926-17928; same constant in 5.63 DrawTile `14045da90`).
const FLICKER_BACKGROUND: u16 = 0x646;

/// WorldRenderer::m_screenColor: starts at 200 (constructor 140abab80, WR.c:291) and
/// random-walks once per OnUpdate (5.43 140ad7cb0, WR.c:11120-11135).
pub(crate) struct ScreenColor {
    pub(crate) value: i32,
    seed: u64,
}

impl Default for ScreenColor {
    fn default() -> Self {
        Self { value: 200, seed: 0x646 }
    }
}

impl ScreenColor {
    /// Stand-in for the CRT `rand()` behind Random/RandomRange (MiscUtils 14128e780): 0..=0x7fff.
    fn rand(&mut self) -> i32 {
        self.seed = self.seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((self.seed >> 33) & 0x7fff) as i32
    }
    /// RandomRange(-5, 5) is -5..=4; below 200 (or clamped from below 0) it gains 3; capped
    /// at 255; one update in 30 (Random(0x1e) == 0) jumps to RandomRange(200, 255).
    pub(crate) fn step(&mut self) {
        let mut value = self.value + (self.rand() % 10 - 5);
        if value < 200 {
            value = value.max(0) + 3;
        }
        value = value.min(255);
        if self.rand() % 30 == 0 {
            value = 200 + self.rand() % 55;
        }
        self.value = value;
    }
    pub(crate) fn tint(&self) -> [u8; 4] {
        let grey = self.value.clamp(0, 255) as u8;
        [grey, grey, grey, 255]
    }
}

/// Multiply a background tint (white, or paint) by the 1606 grey.
fn background_flicker(tint: [u8; 4], screen: &ScreenColor) -> [u8; 4] {
    let grey = screen.tint();
    std::array::from_fn(|i| (u16::from(tint[i]) * u16::from(grey[i]) / 255) as u8)
}

/// 5.43 DrawWater 140ad35e0 (WR.c:8540-8555) and the same block inlined in OnRender
/// (WR.c:10755-10780); 5.63 DrawWater `14046a2e0` (texture set up in ctor `140452a20`) and
/// Android 4.13 `00a6ed04` give the arguments the 5.43 decompile drops. A burning tile
/// without water gets `game/fire.rttex` (8x8 cells of 32, additive) at cell
/// ChooseVisual_Flag(x, y, 0x1000), centred (alignment 1) on the jittered tile centre, at 1.1x
/// camera scale, colour 0xffffffb4. Returns (world centre, atlas cell).
fn fire_overlay(world: &World, column: usize, row: usize, now: std::time::Duration) -> Option<([f32; 2], u16)> {
    let tile = &world.tiles[row * world.width as usize + column];
    if tile.flags & crate::tile_visuals::WATER != 0 || tile.flags & crate::tile_visuals::FIRE == 0 {
        return None;
    }
    // Tile::m_mapIndex is a u16.
    let index = (row * world.width as usize + column) as u32 & 0xffff;
    let pulse = |ms: u32| sin_pulse_by_ms(now, ms as f32);
    let x = 2. * pulse(700) + column as f32 * 32. + pulse(400 + 23 * (index % 37)) + 16.;
    let y = row as f32 * 32. + 3. * pulse(810) - 5. + pulse(0x54b - 25 * (index % 41)) + 16.;
    let frame = crate::tile_visuals::flag_frame(world, column as i32, row as i32, crate::tile_visuals::FIRE);
    Some(([x, y], frame))
}

/// 5.43 OnRender WR.c:10755 (5.63 OnRender water loop, surfaces at WorldRenderer +0x48 and
/// +0x50 from the ctor): an enabled (tile flag 0x40) foreground 5602 tints its water dark
/// blue and 4658 green. None keeps `game/water.rttex`.
fn water_texture(tile: &crate::world::Tile) -> Option<&'static str> {
    match tile.foreground {
        0x15e2 if tile.flags & 0x40 != 0 => Some("game/darkbluewater.rttex"),
        0x1232 if tile.flags & 0x40 != 0 => Some("game/greenwater.rttex"),
        _ => None,
    }
}

/// Active weather ID: the current override, else the world's base.
pub(crate) fn active_weather(world: &World) -> u16 {
    if let Some(weather) = world.battle_weather {
        return weather;
    }
    match (&world.serialization, &world.environment) {
        (Some(map), _) => map.active_weather(),
        (None, Some(env)) if env.fields[2] != 0 => env.fields[2],
        (None, Some(env)) => env.fields[0],
        _ => 0,
    }
}

/// Size of a tree sprite relative to a tile. A growing tree (tile flag 0x10) is drawn at
/// its progress plus 0.2 (5.63 DrawTree `140469d50`), but the shadow pass in
/// WorldRenderer::OnRender (5.63 `14046d73e`) uses `max(progress, 0.3)` instead. A grown or
/// static tree is full size in both.
fn tree_scale(flags: u16, progress: f32, shadow: bool) -> f32 {
    match (flags & 0x10 != 0, shadow) {
        (false, _) => 1.,
        (true, false) => progress + 0.2,
        (true, true) => progress.max(0.3),
    }
}

impl WorldRenderer {
    /// Windows 2.994 1402ba2ac, 5.63 DrawTree `140469d50`: base row 19 then leaves row 18,
    /// bottom-center alignment 2 (14008b718) at the tile's (16, 32). Fruits use DrawObject
    /// at scale 0.6 from the five offsets below; all confirmed in 5.63.
    fn draw_tree(
        &self,
        c: &mut Canvas,
        db: &ItemDatabase,
        item: &crate::items::ItemInfo,
        tile: &crate::world::Tile,
        tree: &crate::world::TreeGrowth,
        x: f32,
        y: f32,
        zoom: f32,
        shadow: bool,
    ) {
        let Some(texture) = self.textures.get("game/tiles_page1.rttex") else {
            return;
        };
        let growth_scale = tree_scale(tile.flags, tree.fraction(item.grow_time), shadow);
        let size = 32. * zoom * growth_scale;
        let dst = Rect {
            x: x + 16. * zoom - size * 0.5,
            y: y + 32. * zoom - size,
            w: size,
            h: size,
        };
        for (column, row, color) in [
            (item.tree_base, 19, item.seed_color),
            (item.tree_leaves, 18, item.seed_overlay_color),
        ] {
            c.blit(
                texture,
                Rect {
                    x: column as f32 * 32.,
                    y: row as f32 * 32.,
                    w: 32.,
                    h: 32.,
                },
                dst,
                if shadow { SHADOW } else { crate::tile_visuals::item_color(color) },
                false,
            );
        }
        if !shadow && tree.fraction(item.grow_time) >= 1. {
            if let Some(fruit) = item.id.checked_sub(1).and_then(|id| u16::try_from(id).ok()) {
                let offsets = [[10., 3.], [22., 3.], [4., 14.], [15., 14.], [28., 14.]];
                // DrawObject1402b8488 halves DrawTree's0.6 scale and centers each fruit.
                for index in 0..tree.fruit_count as usize {
                    let [fx, fy] = offsets[index.min(4)];
                    let fruit_size = 32. * 0.3 * zoom;
                    self.draw_item(
                        c,
                        db,
                        fruit,
                        Rect {
                            x: x + fx * zoom - fruit_size * 0.5,
                            y: y + fy * zoom - fruit_size * 0.5,
                            w: fruit_size,
                            h: fruit_size,
                        },
                    );
                }
            }
        }
    }
    fn draw_contents(
        &self,
        c: &mut Canvas,
        db: &ItemDatabase,
        extra: &crate::world::TileExtra,
        r: Rect,
    ) {
        let shelf = matches!(extra, crate::world::TileExtra::Known { kind: 43, .. });
        if shelf {
            // 5.63 DrawTile `14045da90`, action 83: RenderGUIItem at 0.35 scale, upper-left at
            // (5,4), (17,4), (5,19), (17,19); with detail above 0.5 each first gets a shadow
            // one pixel down-right in colour 0x00000064 (black, alpha 100).
            let zoom = r.w / 32.;
            let spots = [[5., 4.], [17., 4.], [5., 19.], [17., 19.]];
            for (slot, id) in extra.displayed_items().into_iter().enumerate().take(4) {
                let Some(item) = db.records.get(id as usize).filter(|_| id != 0) else {
                    continue;
                };
                let [sx, sy] = spots[slot];
                let edge = 32. * 0.35 * zoom;
                let mut passes = vec![([1., 1.], [0, 0, 0, 100])];
                if self.sky.detail <= 0.5 {
                    passes.clear();
                }
                passes.push(([0., 0.], WHITE));
                for ([dx, dy], colour) in passes {
                    crate::tile_visuals::draw_icon_tinted(
                        c,
                        &self.textures,
                        item,
                        Rect {
                            x: r.x + (sx + dx) * zoom,
                            y: r.y + (sy + dy) * zoom,
                            w: edge,
                            h: edge,
                        },
                        colour,
                    );
                }
            }
        }
    }
    #[cfg(feature = "mod-menu")]
    pub(crate) fn draw_faint_item(&self, c: &mut Canvas, db: &ItemDatabase, id: u16, r: Rect) {
        if let Some(item) = db.records.get(id as usize) {
            crate::tile_visuals::draw_icon_alpha(c, &self.textures, item, r, 0.6);
        }
    }
    pub(crate) fn draw_item(&self, c: &mut Canvas, db: &ItemDatabase, id: u16, r: Rect) {
        if let Some(item) = db.records.get(id as usize) {
            let tint = self.icons.tint(item);
            if !crate::small_details::draw_item(c, &self.textures, db, item, r, tint, None, false) {
                crate::tile_visuals::draw_icon_tinted(c, &self.textures, item, r, tint);
            }
            crate::small_details::icon_extras(c, &self.textures, db, item, r);
        }
    }
    pub fn camera(
        world: &World,
        db: &ItemDatabase,
        players: &crate::avatar::Players,
        viewport: [f32; 2],
    ) -> crate::avatar::Camera {
        camera(world, db, players, viewport)
    }
    pub fn target(
        world: &World,
        db: &ItemDatabase,
        players: &crate::avatar::Players,
        viewport: [f32; 2],
        screen: [f32; 2],
    ) -> Option<[i32; 2]> {
        target(world, db, players, viewport, screen)
    }
    /// Loads the sheets that the running effects need; most kinds never appear.
    pub(crate) fn load_effects(&mut self, effects: &crate::particle_v2::System, root: &Path, cache: &Path) {
        for name in effects.missing_sheets(&self.textures) {
            if self.missing_effects.contains(&name) {
                continue;
            }
            let load = |base: &Path| crate::media::safe_cache_path(base, &name).and_then(assets::load_texture);
            match load(cache).or_else(|_| load(root)) {
                Ok(texture) => _ = self.textures.insert(name.to_string(), texture),
                Err(_) => _ = self.missing_effects.insert(name),
            }
        }
    }

    pub(crate) fn load_item(
        &mut self,
        id: u16,
        db: &ItemDatabase,
        root: &Path,
        cache: &Path,
    ) -> Result<(), String> {
        if !self.textures.contains_key("game/seed.rttex") {
            self.textures.insert(
                "game/seed.rttex".into(),
                assets::load_texture(root.join("game/seed.rttex"))?,
            );
        }
        if !self.textures.contains_key(crate::dropped_items::BOX_ASSET) {
            self.textures.insert(
                crate::dropped_items::BOX_ASSET.into(),
                assets::load_texture(root.join(crate::dropped_items::BOX_ASSET))?,
            );
        }
        let item = db
            .records
            .get(id as usize)
            .ok_or_else(|| format!("invalid rendered item {id}"))?;
        // Sheets of a worn pet or of someone sitting on the item only decorate, so a missing one
        // is not an error.
        let mut seat = crate::furniture::item_sheets(db, id);
        seat.extend(crate::clothing::effects::item_sheets(db, id));
        seat.extend(crate::clothing::classes::sheets(id).into_iter().map(str::to_owned));
        seat.extend(crate::clothing::hands::sheets(id).into_iter().map(str::to_owned));
        seat.extend(crate::pet_battle::def(id).and_then(|d| Some(d.cage.as_ref()?.file.clone())));
        seat.extend(crate::clothing::custom::sheets(id).iter().map(|s| s.to_string()));
        seat.extend(crate::clothing::mounts::sheets(db, id));
        seat.extend(crate::clothing::ancestral::sheets(id).iter().map(|s| s.to_string()));
        // The same goes for the sheets of its own render file.
        let own = crate::clothing::render::sheets(db, id);
        for path in crate::pets::textures(item).into_iter().chain(seat.iter().map(String::as_str)).chain(own) {
            if !self.textures.contains_key(path) && crate::media::validate_relative(path).is_ok() {
                let cached = cache.join(path);
                let file = if cached.is_file() { cached } else { root.join(path) };
                if let Ok(texture) = assets::load_texture(file) {
                    self.textures.insert(path.into(), texture);
                }
            }
        }
        if item.texture.is_empty() {
            return Ok(());
        }
        let name =
            std::str::from_utf8(&item.texture).map_err(|_| "item texture path is not UTF-8")?;
        let path = format!("game/{name}");
        crate::media::validate_relative(&path)?;
        if !self.textures.contains_key(&path) {
            let overlay = if cache.exists() {
                Some(crate::media::safe_cache_path(cache, &path)?)
            } else {
                None
            };
            let file = match overlay.filter(|p| p.is_file()) {
                Some(p) => p,
                None => crate::media::safe_cache_path(root, &path)?,
            };
            let texture =
                assets::load_texture(&file).map_err(|e| format!("item texture {name}: {e}"))?;
            self.opaque.insert(path.clone(), opaque_cells(&texture));
            self.textures.insert(path, texture);
        }
        self.load_icon_sheet(name, root, cache)
    }
    /// 5.63 LoadTileSheetByIDIcon (`14044df30`): `game/<stem>_icon.<ext>` when it exists (cache
    /// overlay first, then the game root, like the main sheet); otherwise icons use the main
    /// sheet (`tile_visuals::icon_source`).
    fn load_icon_sheet(&mut self, name: &str, root: &Path, cache: &Path) -> Result<(), String> {
        let Some(path) = crate::tile_visuals::icon_texture_path(name) else {
            return Ok(());
        };
        if self.textures.contains_key(&path) || self.missing_icons.contains(&path) {
            return Ok(());
        }
        crate::media::validate_relative(&path)?;
        let overlay = if cache.exists() {
            Some(crate::media::safe_cache_path(cache, &path)?)
        } else {
            None
        };
        let file = match overlay.filter(|p| p.is_file()) {
            Some(p) => p,
            None => crate::media::safe_cache_path(root, &path)?,
        };
        if !file.is_file() {
            self.missing_icons.insert(path);
            return Ok(());
        }
        let texture =
            assets::load_texture(&file).map_err(|e| format!("item icon texture {path}: {e}"))?;
        self.textures.insert(path, texture);
        Ok(())
    }
    pub fn load_inventory(
        &mut self,
        inventory: &crate::inventory::Inventory,
        db: &ItemDatabase,
        root: &Path,
        cache: &Path,
    ) -> Result<(), String> {
        if !inventory.ready {
            return Ok(());
        }
        for id in inventory
            .stacks
            .keys()
            .copied()
            .chain((db.records.len() > 112).then_some(112))
        {
            self.load_item(id, db, root, cache)?;
        }
        Ok(())
    }
    pub fn load(
        &mut self,
        world: &World,
        db: &ItemDatabase,
        root: &Path,
        cache: &Path,
    ) -> Result<(), String> {
        self.sky
            .ensure_world(&world.name, world.width, world.height);
        if world
            .tiles
            .iter()
            .any(|tile| matches!(tile.extra, Some(crate::world::TileExtra::Tree(_))))
        {
            let name = "game/tiles_page1.rttex";
            if !self.textures.contains_key(name) {
                let overlay = if cache.exists() {
                    Some(crate::media::safe_cache_path(cache, name)?)
                } else {
                    None
                };
                let file = match overlay.filter(|p| p.is_file()) {
                    Some(p) => p,
                    None => crate::media::safe_cache_path(root, name)?,
                };
                self.textures
                    .insert(name.into(), assets::load_texture(file)?);
            }
        }
        // Load independently of foreground IDs so a bucket update can reveal water.
        // 5.63 WorldRenderer ctor: dark blue (+0x48) and green (+0x50) water; DrawTile's
        // achievement sheets.
        for name in [
            "game/water.rttex",
            "game/fire.rttex",
            crate::checkout::VEND_OUTLINE,
            "game/darkbluewater.rttex",
            "game/greenwater.rttex",
            "game/amorkasd.rttex",
            "game/amorkolg.rttex",
        ]
        .into_iter()
            .chain(crate::weather::textures(crate::weather::effective(world, active_weather(world))))
            .chain(crate::avatar_render::OPTIONAL_ASSETS)
            .chain(crate::tile_figures::ASSETS)
            .chain(crate::tile_emitters::ASSETS)
            .chain(crate::tile_files::ASSETS)
            .chain(crate::furniture::ASSETS)
            .chain(crate::clothing::effects::ASSETS)
            .chain(crate::weapon_feedback::ASSETS)
            .chain(crate::body_effects::ASSETS)
            .chain(crate::avatar_styles::ASSETS)
            .chain(crate::clothing::transformations::ASSETS)
            .chain(crate::clothing::guests::ASSETS)
            .chain(crate::thrown_items::ASSETS)
            .chain(crate::small_details::ASSETS)
            .chain(crate::clothing::look_changes::ASSETS)
            .chain(crate::world_details::ASSETS)
            .chain([crate::auction::SHEET])
            .chain(crate::surgery::sheets(world).iter().copied())
            .chain(crate::tile_extras_view::sheets(world))
            .chain(crate::particles::ASSETS)
            .chain(crate::npcs::ASSETS)
            .chain(crate::npc_renderers::sheets())
            .chain(crate::dungeon_shots::sheets())
        {
            if self.textures.contains_key(name) {
                continue;
            }
            let cached = cache.join(name);
            let file = if cached.is_file() { cached } else { root.join(name) };
            if file.is_file() {
                self.textures.insert(name.into(), assets::load_texture(file)?);
            }
        }
        // Original base character layers. Exact native atlas/limb choreography is still partial.
        for (name, minimum) in crate::avatar_render::BASE_ASSETS {
            if self.textures.contains_key(name) {
                continue;
            }
            let overlay = if cache.exists() {
                Some(crate::media::safe_cache_path(cache, name)?)
            } else {
                None
            };
            let file = match overlay.filter(|p| p.is_file()) {
                Some(p) => p,
                None => crate::media::safe_cache_path(root, name)?,
            };
            let texture = assets::load_texture(file)?;
            if texture.width < minimum[0] || texture.height < minimum[1] {
                return Err(format!("unsupported base avatar atlas dimensions: {name}"));
            }
            self.textures.insert(name.into(), texture);
        }
        // Validate paths once per distinct ID, preserving first-use order and
        // the existing errors for invalid IDs. Start fresh on every world load.
        let mut loaded = std::collections::HashSet::new();
        let mut load_once = |id: u16| -> Result<(), String> {
            if loaded.insert(id) {
                self.load_item(id, db, root, cache)?;
            }
            Ok(())
        };
        if db.records.get(250).is_some_and(|i| !i.texture.is_empty()) {
            load_once(250)?;
        }
        for tile in &world.tiles {
            if matches!(tile.extra, Some(crate::world::TileExtra::Tree(_)))
                && matches!(tile.foreground, 0xc80 | 0xc82)
            {
                return Err(
                    "special tree duration field is not recovered for this rendering slice".into(),
                );
            }
            for id in [tile.background, tile.foreground] {
                if id != 0 {
                    load_once(id)?;
                }
            }
            if matches!(tile.extra, Some(crate::world::TileExtra::Tree(_))) && tile.foreground > 0 {
                load_once(tile.foreground - 1)?;
            }
        }
        for object in &world.objects {
            load_once(object.item)?;
        }
        // Steam pipes draw from item 0xcbc's sheet (5.63 DrawTile `140466dd4`).
        if db.records.len() > 0xcbc
            && world.tiles.iter().any(|t| db.records.get(t.foreground as usize).is_some_and(|i| matches!(i.action, 69 | 71)))
        {
            let _ = load_once(0xcbc);
        }
        for id in crate::weather::items(world, active_weather(world)) {
            if (id as usize) < db.records.len() {
                let _ = load_once(id);
            }
        }
        for id in crate::fish_tank::items(world) {
            if (id as usize) < db.records.len() {
                let _ = load_once(id);
            }
        }
        // NPCs and leaf bombs draw from item sheets the world itself may not use.
        for id in crate::npcs::ITEMS.into_iter().chain(crate::particles::ITEMS) {
            if (id as usize) < db.records.len() {
                let _ = load_once(id);
            }
        }
        for id in world.serialization.iter().flat_map(|info| info.npcs.items()) {
            if usize::from(id) < db.records.len() {
                let _ = load_once(id);
            }
        }
        // Missing decorative textures must not prevent the world from opening.
        // Resolve required assets first so a failed optional load cannot mask one.
        for extra in world.tiles.iter().filter_map(|tile| tile.extra.as_ref()) {
            let clothes = extra.outfit().into_iter().flatten();
            for id in extra.displayed_items().into_iter().chain(clothes) {
                if id != 0 && (id as usize) < db.records.len() {
                    let _ = load_once(id);
                }
            }
        }
        if usize::from(crate::jammers::GUARDIAN_PINEAPPLE) < db.records.len() {
            let _ = load_once(crate::jammers::GUARDIAN_PINEAPPLE);
        }
        if (crate::avatar_render::POPCORN_BAG as usize) < db.records.len() {
            let _ = load_once(crate::avatar_render::POPCORN_BAG);
        }
        for (_, item) in world.tiles.iter().filter_map(crate::auction::look) {
            if let Some(id) = item.filter(|&id| usize::from(id) < db.records.len()) {
                let _ = load_once(id);
            }
        }
        for tile in world.tiles.iter().filter(|tile| tile.extra.is_some()) {
            let Some(item) = db.records.get(tile.foreground as usize) else { continue };
            for id in crate::tile_contents::items(tile, item.action) {
                if (id as usize) < db.records.len() {
                    let _ = load_once(id);
                }
            }
        }
        Ok(())
    }
    pub fn camera_with_hud(
        world: &World,
        db: &ItemDatabase,
        players: &crate::avatar::Players,
        viewport: [f32; 2],
        hud: &crate::world_hud::Hud,
    ) -> crate::avatar::Camera {
        let live = crate::world_hud::edges(viewport, hud);
        if let Some(center) = players.camera_focus.or(players.locked_focus) {
            return crate::avatar::Camera::follow(world, center, viewport, players.zoom, live);
        }
        if let Some(p) = players.local() {
            let center = p.visual_position();
            return crate::avatar::Camera::follow(world, center, viewport, players.zoom, live);
        }
        // Before the local spawn, preserve the door fallback and its post-clamp shift.
        let base = camera(world, db, players, viewport);
        let default = crate::world_hud::edges(viewport, &Default::default());
        let mut origin = base.origin;
        origin[1] += (default[0] + default[1] - live[0] - live[1]) * 0.5 / base.zoom;
        crate::avatar::Camera { origin, ..base }
    }
    pub fn target_with_hud(
        world: &World,
        db: &ItemDatabase,
        players: &crate::avatar::Players,
        viewport: [f32; 2],
        screen: [f32; 2],
        hud: &crate::world_hud::Hud,
    ) -> Option<[i32; 2]> {
        if crate::world_hud::blocks_point(viewport, hud, screen) {
            return None;
        }
        let cam = Self::camera_with_hud(world, db, players, viewport, hud);
        let tile = [
            ((screen[0] / cam.zoom + cam.origin[0]) / 32.).floor() as i32,
            ((screen[1] / cam.zoom + cam.origin[1]) / 32.).floor() as i32,
        ];
        (tile[0] >= 0
            && tile[1] >= 0
            && tile[0] < world.width as i32
            && tile[1] < world.height as i32)
            .then_some(tile)
    }
    /// ProcessTileWeAreDirectlyOver: refreshes the caption of the tile the local player is on.
    pub(crate) fn advance_captions(
        &mut self,
        world: &World,
        db: &ItemDatabase,
        players: &crate::avatar::Players,
        (swear, emoticons): (&crate::swear_filter::SwearFilter, &crate::emoticons::Emoticons),
        hidden: tile_prompt::Hidden,
    ) {
        let mut underfoot = tile_prompt::current(world, db, players, swear, hidden, &self.captions);
        // TextManager::AddTextByTile (5.43 140ab15b0) converts them after everything else.
        if let Some((_, prompt)) = &mut underfoot {
            prompt.text = emoticons.convert(&prompt.text);
        }
        self.captions.advance(players.visual_time, underfoot);
    }
    /// Drops what belongs to the world just left.
    pub(crate) fn forget_world(&mut self) {
        self.fish.clear();
        self.music = Default::default();
        crate::sound::force_music(false);
        self.darkness = Default::default();
        self.machines = Default::default();
        self.emitters = Default::default();
        self.tile_files = Default::default();
        self.extras = Default::default();
        self.captions.clear();
    }

    pub fn draw(
        &self,
        c: &mut Canvas,
        res: &Resources,
        world: &World,
        db: &ItemDatabase,
        players: &crate::avatar::Players,
        inventory: &crate::inventory::Inventory,
        inventory_page: usize,
    ) {
        let hud = crate::world_hud::Hud {
            bag_row: inventory_page as f32,
            ..Default::default()
        };
        self.draw_with_hud(c, res, world, db, players, inventory, &hud, &[]);
    }
    fn weather_view(&self, size: [f32; 2], camera: &crate::avatar::Camera) -> crate::weather::View {
        crate::weather::View { size, origin: camera.origin, zoom: camera.zoom, detail: self.sky.detail }
    }
    /// Step clouds and weather once per presented frame, before drawing it.
    pub(crate) fn advance_sky(
        &mut self,
        dt: f32,
        detail: f32,
        world: &World,
        camera: &crate::avatar::Camera,
        size: [f32; 2],
    ) {
        self.sky.advance(dt, detail);
        self.screen_color.step();
        let view = self.weather_view(size, camera);
        let textures = &self.textures;
        let sizes = |name: &str| textures.get(name).map(|t| [t.original_width as f32, t.original_height as f32]);
        self.weather.advance(dt, world, active_weather(world), view, &sizes);
    }
    /// Return the frame camera so overlays use the identical projection.
    /// The whole world view. Screen bands are drawn in parallel; each runs the same pass.
    pub fn draw_with_hud(
        &self,
        c: &mut Canvas,
        res: &Resources,
        world: &World,
        db: &ItemDatabase,
        players: &crate::avatar::Players,
        inventory: &crate::inventory::Inventory,
        hud: &crate::world_hud::Hud,
        console: &[String],
    ) -> crate::avatar::Camera {
        let dressed = crate::disguise::dress(world, db, players.actors.values());
        let world: &World = &dressed;
        c.banded(|c| self.draw_band(c, res, world, db, players, inventory, hud, console))
    }
    #[allow(clippy::too_many_arguments)]
    fn draw_band(
        &self,
        c: &mut Canvas,
        res: &Resources,
        world: &World,
        db: &ItemDatabase,
        players: &crate::avatar::Players,
        inventory: &crate::inventory::Inventory,
        hud: &crate::world_hud::Hud,
        console: &[String],
    ) -> crate::avatar::Camera {
        let w = c.width as f32;
        let h = c.height as f32;
        let scale = players.zoom;
        let size = 32. * scale;
        let camera = Self::camera_with_hud(world, db, players, [w, h], hud);
        let weather = active_weather(world);
        let scene = crate::weather::Draw {
            sim: &self.weather,
            world,
            db,
            res,
            textures: &self.textures,
            sky: &self.sky,
            view: self.weather_view([w, h], &camera),
        };
        if !scene.render(c, weather, false) {
            crate::render::default_background(
                c,
                res,
                players.visual_time.as_secs_f32(),
                self.sky.detail,
                Some((&self.sky, camera.origin, camera.zoom)),
            );
        }
        scene.fade(c);
        // 5.43 OnRender: FishList::Render runs after the background and before the tiles.
        self.fish.draw(c, &self.textures, &camera, db, world, self.sky.detail, players.visual_time);
        // m_flashAlpha: the sky a pet battle brings starts white and clears in a second.
        if let Some(started) = players.pet_battles.flash {
            let left = 1. - players.visual_time.saturating_sub(started).as_secs_f32();
            if left > 0. {
                c.rect(Rect { x: 0., y: 0., w, h }, [255, 255, 255, (left * 255.) as u8]);
            }
        }
        // Conservative one-tile padding preserves fractional edge coverage. Row
        // order and world indices remain unchanged for atlas neighbor lookups.
        let x0 =
            ((camera.origin[0] / 32.).floor() as i32 - 1).clamp(0, world.width as i32) as usize;
        let y0 =
            ((camera.origin[1] / 32.).floor() as i32 - 1).clamp(0, world.height as i32) as usize;
        let x1 = (((camera.origin[0] + w / camera.zoom) / 32.).ceil() as i32 + 1)
            .clamp(0, world.width as i32) as usize;
        let y1 = (((camera.origin[1] + h / camera.zoom) / 32.).ceil() as i32 + 1)
            .clamp(0, world.height as i32) as usize;
        let notes = match crate::world_music::hidden(world) {
            false => Notes::Plain,
            true if crate::world_music::has_key(world, players.local().and_then(|p| p.user_id)) => Notes::Faint,
            true => Notes::Hidden,
        };
        // Selection and eligibility are constant across all empty cells in this frame.
        let placement = players.local().and_then(|player| {
            let selected = db.records.get(inventory.selected as usize)?;
            (!hud.menu_open
                && crate::interaction::placeable(selected.action, world.serialization.is_some())
                && inventory.quantity(inventory.selected) > 0)
                .then(|| (player, crate::interaction::background(selected.action)))
        });
        let user = players.local().and_then(|player| player.user_id);
        let sprite = |i: usize, background: bool| {
            let mut frame =
                crate::tile_visuals::timed_world_frame(world, db, i, background, players.visual_time);
            let tile = &world.tiles[i];
            if !background {
                frame[0] += u32::from(players.passage_open(i, tile.foreground));
                let seen = players.seen_cells(tile.foreground);
                frame = [frame[0] + seen[0], frame[1] + seen[1]];
                if db.records[tile.foreground as usize].action == 3 {
                    frame[0] += crate::tile_visuals::lock_look(tile, user);
                }
            }
            frame
        };
        // Foreground cells that hide everything beneath them, so shadows and backgrounds
        // under solid ground cost nothing.
        let stride = x1 - x0;
        let mut solid = vec![false; stride * (y1 - y0)];
        let mut sheet: (u16, Option<(&Vec<bool>, u32)>) = (0, None);
        for (cell, solid) in solid.iter_mut().enumerate() {
            let i = (y0 + cell / stride) * world.width as usize + x0 + cell % stride;
            let tile = &world.tiles[i];
            let id = tile.foreground;
            let item = &db.records[id as usize];
            // Moving, scaled or rotated sprites may leave their cell partly uncovered, and
            // mannequins, suckers, auto-action blocks and PvE NPCs don't draw their own cell.
            if id == 0
                || matches!(item.action, 35 | 40 | 49 | 51 | 62 | 111 | 123..=125)
                || crate::pve::hides_tile(item.action)
                || matches!(id, 3496 | 3498 | 3558 | 3772)
                || crate::tile_extras_view::uncovers(id)
                || matches!(item.visual_effect, 9 | 10 | 26 | 29 | 37 | 40 | 41 | 43 | 44)
                || matches!(tile.extra, Some(crate::world::TileExtra::Tree(_)))
            {
                continue;
            }
            if sheet.0 != id {
                let path = format!("game/{}", String::from_utf8_lossy(&item.texture));
                sheet = (id, self.opaque.get(&path).and_then(|cells| {
                    Some((cells, (self.textures.get(&path)?.original_width / 32).max(1)))
                }));
            }
            if let Some((cells, columns)) = sheet.1 {
                let frame = sprite(i, false);
                *solid = cells.get((frame[1] * columns + frame[0]) as usize) == Some(&true);
            }
        }
        // Inclusive cell ranges relative to one tile; off-screen cells count as open.
        let hidden = |column: usize, row: usize, xs: [i32; 2], ys: [i32; 2]| {
            (ys[0]..=ys[1]).all(|dy| {
                (xs[0]..=xs[1]).all(|dx| {
                    let (x, y) = (column as i32 + dx - x0 as i32, row as i32 + dy - y0 as i32);
                    x >= 0
                        && (x as usize) < stride
                        && y >= 0
                        && solid.get(y as usize * stride + x as usize) == Some(&true)
                })
            })
        };
        // Weather 34 (Background_Blocks) item, tiled into empty background cells.
        let blocks = scene.blocks_item(weather).and_then(|item| {
            let path = format!("game/{}", String::from_utf8_lossy(&item.texture));
            Some((item, self.textures.get(&path)?))
        });
        let now = players.visual_time;
        let ms = now.as_millis() as u32;
        let wave = wavy_offset(now, scale);
        let steam_sheet = db
            .records
            .get(0xcbc)
            .and_then(|item| self.textures.get(&format!("game/{}", String::from_utf8_lossy(&item.texture))));
        // One closure per pass so the front pass after the avatars shares DrawTile.
        let draw_tiles = |c: &mut Canvas, pass: TilePass| {
            let shadow = pass == TilePass::Shadow;
            // Adjacent tiles commonly share one atlas. Keep this borrowed lookup local
            // to the draw so world changes and texture reloads never need invalidation.
            let mut last_id = 0;
            let mut atlas = None;
            let mut path = String::new();
            for row in y0..y1 {
                for column in x0..x1 {
                    let i = row * world.width as usize + column;
                    if self.darkness.hides(i) {
                        continue;
                    }
                    let tile = &world.tiles[i];
                    let layer = |id: u16| (id != 0).then(|| &db.records[id as usize]);
                    let (bg_item, fg_item) = (layer(tile.background), layer(tile.foreground));
                    // 5.43 DrawBackgroundTiles 140ac2c60 (5.63 `140459980`): weather 34 fills
                    // cells whose background is empty or has item flag 0x2000, and the
                    // note blocks that visitors may not see.
                    if pass == TilePass::Background
                        && !bg_item.is_some_and(|b| {
                            !crate::tile_visuals::in_front(b)
                                && (b.action != crate::world_music::NOTE || notes != Notes::Hidden)
                        })
                        && let Some((item, texture)) = blocks
                        && !hidden(column, row, [-1, 1], [-1, 1])
                    {
                        let columns = (texture.original_width / 32).max(1);
                        let linear = crate::tile_visuals::blocks_frame(item, columns, i, ms);
                        let [x, y] = camera.project([column as f32 * 32., row as f32 * 32.]);
                        c.blit(
                            texture,
                            Rect {
                                x: (linear % columns) as f32 * 32.,
                                y: (linear / columns) as f32 * 32.,
                                w: 32.,
                                h: 32.,
                            },
                            Rect { x, y, w: size, h: size },
                            tile_tint(TilePass::Background, tile.flags),
                            false,
                        );
                    }
                    if pass == TilePass::Background {
                        let at = camera.project([column as f32 * 32., row as f32 * 32.]);
                        crate::small_gaps::draw_glue(c, &self.textures, tile, at, size);
                    }
                    if pass == TilePass::Foreground && tile.foreground == 0 {
                        if let Some((player, places_background)) = placement {
                            let tx = column as f32 * 32.;
                            let ty = row as f32 * 32.;
                            let within = tx + 32. > player.position[0] - 64.
                                && tx < player.position[0] + player.size[0] + 64.
                                && ty + 32. > player.position[1] - 64.
                                && ty < player.position[1] + player.size[1] + 64.;
                            let overlaps = tx + 32. > player.position[0]
                                && tx < player.position[0] + player.size[0]
                                && ty + 32. > player.position[1]
                                && ty < player.position[1] + player.size[1];
                            if within && !overlaps && (!places_background || tile.background == 0) {
                                let [gx, gy] = camera.project([tx, ty]);
                                c.blit(
                                    res.tex("game/tile_grid_overlay.rttex"),
                                    Rect { x: 32., y: 0., w: 32., h: 32. },
                                    Rect { x: gx, y: gy, w: size, h: size },
                                    [255, 255, 255, 50],
                                    false,
                                );
                            }
                        }
                    }
                    for job in tile_jobs(pass, bg_item, fg_item).into_iter().flatten() {
                        let background = job.background;
                        let id = if background { tile.background } else { tile.foreground };
                        // Fractional zooms let a sprite bleed one pixel into its neighbours.
                        if pass == TilePass::Background && hidden(column, row, [-1, 1], [-1, 1])
                            || shadow && hidden(column, row, [-1, 0], [0, 1])
                        {
                            continue;
                        }
                        // 1402aeac8 redraws each foreground sprite in half-black, down and to the left.
                        let offset = if shadow { 4. } else { 0. };
                        let [x, y] = camera
                            .project([column as f32 * 32. - offset, row as f32 * 32. + offset]);
                        if x + size < 0. || y + size < 0. || x > w || y > h {
                            continue;
                        }
                        let item = &db.records[id as usize];
                        if crate::pve::hides_tile(item.action) {
                            continue;
                        }
                        let note = item.action == crate::world_music::NOTE;
                        if note && notes == Notes::Hidden {
                            continue;
                        }
                        if !background {
                            if let Some(crate::world::TileExtra::Tree(tree)) = &tile.extra {
                                self.draw_tree(c, db, item, tile, tree, x, y, scale, shadow);
                                continue;
                            }
                        }
                        // Trees draw their shadow directly; other tiles go through DrawTile.
                        if shadow && !crate::tile_visuals::casts_shadow(item) {
                            continue;
                        }
                        if last_id != id {
                            path.clear();
                            path.push_str("game/");
                            path.push_str(&String::from_utf8_lossy(&item.texture));
                            atlas = self.textures.get(&path);
                            last_id = id;
                        }
                        // The effect 26 front copy only repeats the sprite.
                        let main = !(job.front && !crate::tile_visuals::in_front(item));
                        let vending = if !background && !shadow && main && item.action == 62 {
                            tile.vending()
                        } else {
                            None
                        };
                        // DrawTile adds m_sinPulse to wavy tiles (5.63 `14045f52d`).
                        let [tx, ty] = if matches!(item.visual_effect, 9 | 10) {
                            [x + wave[0], y + wave[1]]
                        } else if !background && !shadow {
                            let [dx, dy] = self.emitters.shake(i);
                            [x + dx * camera.zoom, y + dy * camera.zoom]
                        } else {
                            [x, y]
                        };
                        let flipped = !background && crate::tile_visuals::mirrored(world, db, i);
                        let mut tint = tile_tint(pass, tile.flags);
                        if !background && !shadow {
                            tint = crate::small_gaps::tinted(tile, item, tint);
                        }
                        if let (Some(texture), Some(state)) = (atlas, vending) {
                            self.draw_vending(c, db, texture, item, state, Rect { x, y, w: size, h: size });
                        } else if let Some(texture) = atlas {
                            let mut frame = sprite(i, background);
                            if note && self.music.lights(world, column, row) {
                                frame[0] += 1;
                            }
                            if !background {
                                frame[0] += crate::surgery::cells(tile);
                                self.extras.frame(i, tile, item, ms, &mut frame);
                            }
                            if !background && !shadow {
                                let (cells, opacity) = self.machines.look(i, tile, now.as_millis() as u32);
                                frame[0] += cells;
                                tint[3] = (f32::from(tint[3]) * opacity) as u8;
                            }
                            // Native frame offsets are linear indices into this atlas.
                            let columns = (texture.original_width / 32).max(1);
                            // 5.63 DrawTile: effect 26 foregrounds draw the row below behind the
                            // players; the base frame is drawn again in the front pass.
                            if !background && item.visual_effect == 26 && !job.front {
                                frame[0] += columns;
                            }
                            frame[1] += frame[0] / columns;
                            frame[0] %= columns;
                            // 5.63 DrawTile 14045da90, action 0x33: scale n / 2000 * 1.7 + 0.3,
                            // bottom-centre pivot at tile + (16, 32); the count is not capped.
                            let edge = if !background && item.action == 51 {
                                size * egg_scale(tile.egg_size().unwrap_or(0))
                            } else {
                                size
                            };
                            let src = Rect {
                                x: frame[0] as f32 * 32.,
                                y: frame[1] as f32 * 32.,
                                w: 32.,
                                h: 32.,
                            };
                            if note && notes == Notes::Faint {
                                tint[3] = (u16::from(tint[3]) * 0x60 / 255) as u8;
                            }
                            if background && id == FLICKER_BACKGROUND {
                                tint = background_flicker(tint, &self.screen_color);
                            }
                            if !shadow
                                && !background
                                && item.action == 52
                                && let Some(team) = crate::battle::tile_tint(tile)
                            {
                                tint = team;
                            }
                            // 5.63 DrawTile default colour: effect 36 takes the overlay colour of
                            // item id + 1 (its seed); paint (0xe000) still wins.
                            if !shadow
                                && item.visual_effect == 36
                                && tile.flags & 0xe000 == 0
                                && let Some(seed) = db.records.get(id as usize + 1)
                            {
                                let colour = crate::tile_visuals::item_color(seed.seed_overlay_color);
                                tint = std::array::from_fn(|k| {
                                    (u16::from(tint[k]) * u16::from(colour[k]) / 255) as u8
                                });
                            }
                            // Crystals take their colour from their name; paint is already in it.
                            if !background && item.action == 56 {
                                let crystal = if shadow {
                                    crate::tile_contents::crystal_shadow_tint(tile)
                                } else {
                                    crate::tile_contents::crystal_tint(tile)
                                };
                                tint = crystal.unwrap_or(tint);
                            }
                            if !shadow && item.visual_effect == 25 {
                                tint = crate::tile_visuals::rainbow_color(column as u32, row as u32, now);
                            }
                            // Glow copies go first, additive (5.63 `14045dfa9`). Assumed absent
                            // from the shadow call, whose colour it would not use.
                            if !shadow && glows(item) {
                                let additive = std::mem::replace(&mut c.additive, true);
                                for ([dx, dy], k) in glow_copies(now, scale) {
                                    c.blit_oriented(
                                        texture,
                                        src,
                                        Rect { x: tx + dx, y: ty + dy, w: 32. * k, h: 32. * k },
                                        [128, 128, 128, 128],
                                        true,
                                        flipped,
                                    );
                                }
                                c.additive = additive;
                            }
                            let centre = [tx + size * 0.5, ty + size * 0.5];
                            let place = (!background && !shadow && main && tile.extra.is_some()).then(|| {
                                crate::tile_contents::Place {
                                    tile,
                                    index: i,
                                    item,
                                    sheet: texture,
                                    frame,
                                    rect: Rect { x: tx, y: ty, w: size, h: size },
                                    tint,
                                    flipped,
                                    detail: self.sky.detail,
                                    now,
                                }
                            });
                            let spot = crate::tile_extras_view::Place {
                                tile,
                                item,
                                index: i,
                                cell: [column, row],
                                rect: Rect { x: tx, y: ty, w: size, h: size },
                                tint,
                                flipped,
                                shadow,
                                now,
                            };
                            let replaced = place.as_ref().is_some_and(|place| {
                                crate::tile_contents::draw_instead(c, &self.textures, db, place)
                                    || crate::tile_contents::draw_behind_glass(c, &self.textures, db, place)
                            }) || !background && !shadow && main && {
                                let at = Rect { x: tx, y: ty, w: size, h: size };
                                crate::auction::draw_tile(c, &self.textures, db, tile, at, tint)
                                    || crate::surgery::draw_tile(c, &self.textures, tile, at, tint, flipped, ms)
                            } || !background
                                && main
                                && self.extras.draw_tile(c, &self.textures, &camera, players, &spot);
                            if replaced {
                                // Suckers and glass blocks draw all of their own frames.
                            } else if place.is_some() && item.action == 49 {
                                // A mannequin's own sprite is only its icon: 5.63 `14046244f` draws
                                // the stand (the next frame), the avatar and any front stand, then
                                // returns.
                                let stand = |c: &mut Canvas| {
                                    let x = src.x + 32.;
                                    if x + 32. <= texture.original_width as f32 {
                                        let dst = Rect { x: tx, y: ty, w: size, h: size };
                                        c.blit_oriented(texture, Rect { x, ..src }, dst, tint, false, flipped);
                                    }
                                };
                                let (back, front) = crate::tile_figures::stands(tile.foreground);
                                if back {
                                    stand(c);
                                }
                                crate::tile_figures::draw(
                                    c, &self.textures, &camera, db, item, tile, column, row, flipped, now,
                                );
                                if front {
                                    stand(c);
                                }
                            } else if !background && item.action == 40 {
                                // Achievement block: its own sheet, then DrawTile returns.
                                let (sheet, cell) = achievement_cell(tile);
                                if let Some(t) = self.textures.get(sheet) {
                                    c.blit_oriented(
                                        t,
                                        Rect { x: cell[0] as f32 * 32., y: cell[1] as f32 * 32., w: 32., h: 32. },
                                        Rect { x: tx, y: ty, w: size, h: size },
                                        tint,
                                        false,
                                        flipped,
                                    );
                                }
                            } else if !background && item.action == 35 {
                                // Pinata (5.63 `14045f83a`): rocks by SinPulseByMS(2000)·10 degrees
                                // and shrinks as it is hit, centred at pos + 16·scale.
                                let health = match item.break_hits {
                                    0 => 1.,
                                    hits => 1. - f32::from(tile.damage.amount.min(hits)) / f32::from(hits),
                                };
                                let k = (1.9 - health) * scale;
                                let pivot = [tx + 16. * k, ty + 16. * k];
                                c.blit_rotated(
                                    texture,
                                    src,
                                    Rect { x: pivot[0] - 16. * k, y: pivot[1] - 16. * k, w: 32. * k, h: 32. * k },
                                    tint,
                                    flipped,
                                    sin_pulse_by_ms(now, 2000.) * 10.,
                                    pivot,
                                );
                            } else if item.visual_effect == 44 {
                                // Scroll: an additive section sliding down the sheet.
                                let additive = std::mem::replace(&mut c.additive, true);
                                let off = scroll_offset(item.audio_volume as i32, ms);
                                c.blit_oriented(
                                    texture,
                                    Rect { y: src.y + off, ..src },
                                    Rect { x: tx, y: ty, w: size, h: size },
                                    tint,
                                    false,
                                    flipped,
                                );
                                c.additive = additive;
                            } else if item.visual_effect == 43 {
                                let [sx, sy] = wobble_scale(column, row, ms).map(|k| k * scale);
                                c.blit(
                                    texture,
                                    src,
                                    Rect {
                                        x: centre[0] - 16. * sx,
                                        y: centre[1] - 16. * sy,
                                        w: 32. * sx,
                                        h: 32. * sy,
                                    },
                                    tint,
                                    false,
                                );
                            } else if !background
                                && let Some(frames) = crate::steam::frames(
                                    tile,
                                    item,
                                    [column, row],
                                    job.front,
                                    flipped,
                                    now,
                                    now.saturating_sub(tile.received_at).as_secs() as u32,
                                )
                            {
                                for [x, y, w, h] in frames.into_iter().map(|r| r.map(|v| v * scale)) {
                                    let dst = Rect { x: tx + x, y: ty + y, w, h };
                                    c.blit_oriented(texture, src, dst, tint, false, flipped);
                                }
                            } else {
                                match tile_spin(item, tile, i, now, flipped) {
                                    Some((degrees, grow)) => c.blit_rotated(
                                        texture,
                                        src,
                                        Rect {
                                            x: centre[0] - size * grow * 0.5,
                                            y: centre[1] - size * grow * 0.5,
                                            w: size * grow,
                                            h: size * grow,
                                        },
                                        tint,
                                        flipped,
                                        degrees,
                                        centre,
                                    ),
                                    None => c.blit_oriented(
                                        texture,
                                        src,
                                        Rect {
                                            x: tx + (size - edge) * 0.5,
                                            y: ty + size - edge,
                                            w: edge,
                                            h: edge,
                                        },
                                        tint,
                                        false,
                                        flipped,
                                    ),
                                }
                                if !background && !shadow && self.emitters.haunted(i) {
                                    let layer = [frame[0] + 1, frame[1]].map(|cell| cell as f32 * 32.);
                                    c.blit_oriented(
                                        texture,
                                        Rect { x: layer[0], y: layer[1], w: 32., h: 32. },
                                        Rect { x: tx, y: ty, w: size, h: size },
                                        [tint[0], tint[1], tint[2], pulse_alpha(item, column, row, ms)],
                                        false,
                                        flipped,
                                    );
                                }
                                if !shadow
                                    && let Some((layer, alpha)) =
                                        pulse_layer(item, sprite(i, background), columns, column, row, ms)
                                {
                                    c.blit_oriented(
                                        texture,
                                        Rect {
                                            x: (layer % columns) as f32 * 32.,
                                            y: (layer / columns) as f32 * 32.,
                                            w: 32.,
                                            h: 32.,
                                        },
                                        Rect { x: tx, y: ty, w: size, h: size },
                                        [255, 255, 255, alpha],
                                        false,
                                        flipped,
                                    );
                                }
                            }
                            if !background && !shadow && main && !replaced {
                                self.extras.draw_over(c, &self.textures, db, &spot);
                            }
                            if let Some(place) = place.as_ref().filter(|_| !replaced) {
                                crate::tile_contents::draw_over(c, &self.textures, db, place);
                                if item.action == 88 {
                                    crate::tile_figures::draw(
                                        c, &self.textures, &camera, db, item, tile, column, row, flipped, now,
                                    );
                                }
                            }
                            if !background
                                && !shadow
                                && main
                                && let Some([cx, cy]) =
                                    crate::checkout::overlay_cell(tile, item, texture.original_width / 32)
                            {
                                c.blit_oriented(
                                    texture,
                                    Rect { x: cx as f32 * 32., y: cy as f32 * 32., w: 32., h: 32. },
                                    Rect { x: tx, y: ty, w: size, h: size },
                                    tint,
                                    false,
                                    flipped,
                                );
                            }
                            if !background
                                && let Some([column, row]) = crate::hazards::spill_frame(tile, now)
                            {
                                c.blit(
                                    texture,
                                    Rect { x: column as f32 * 32., y: row as f32 * 32., w: 32., h: 32. },
                                    Rect { x, y: y + size, w: size, h: size },
                                    if shadow { SHADOW } else { WHITE },
                                    false,
                                );
                            }
                        }
                        // Steam pipes over steampunk blocks and organs (5.63 `140466dd4`).
                        if !background
                            && matches!(item.action, 69 | 71)
                            && let Some(sheet) = steam_sheet
                        {
                            let v = u32::from(crate::tile_visuals::steampunk_visual(
                                world,
                                db,
                                column as i32,
                                row as i32,
                            ));
                            let columns = (sheet.original_width / 32).max(1);
                            c.blit(
                                sheet,
                                Rect {
                                    x: ((v % 8 + 8) % columns) as f32 * 32.,
                                    y: (v / 8) as f32 * 32.,
                                    w: 32.,
                                    h: 32.,
                                },
                                Rect { x: tx, y: ty, w: size, h: size },
                                tint,
                                false,
                            );
                        }
                        if shadow || !main {
                            continue;
                        }
                        // Team icons (5.63 `140462b38`): blocks and graves show theirs still,
                        // the staging platform and goal one that swells and flickers.
                        if !background
                            && matches!(tile.foreground, 1616 | 1618 | 1656 | 1658)
                            && let Some(team) = crate::battle::tile_team(tile)
                            && let Some(icons) = res.textures.get(crate::battle::ICONS)
                        {
                            let live = matches!(tile.foreground, 1616 | 1658);
                            let pulse = |ms| if live { 1. + 0.1 * sin_pulse_by_ms(now, ms) } else { 1. };
                            let (w, h) = (size * 0.5 * pulse(1000.), size * 0.5 * pulse(800.));
                            let noise = (now.as_millis() as u32 / 16).wrapping_mul(0x9e37_79b1) >> 25;
                            let alpha = if live { 64 + noise as u8 } else { 255 };
                            c.blit(
                                icons,
                                crate::battle::icon(team),
                                Rect { x: tx + (size - w) * 0.5, y: ty + (size - h) * 0.5, w, h },
                                [255, 255, 255, alpha],
                                false,
                            );
                        }
                        // Flag block (5.43 DrawTile WR.c:21143): the country flag, offset by
                        // (12, 3), or (4, 3) when flipped, at its own size. 5.43 only,
                        // unverified in 5.63.
                        if !background
                            && item.action == 74
                            && tile.extra.is_some()
                            && let Some(flag) = res.textures.get(&format!("interface/flags/{}.rttex", flag_name(tile)))
                        {
                            let dx = if tile.flags & 0x20 != 0 { 4. } else { 12. };
                            c.blit(
                                flag,
                                Rect {
                                    x: 0.,
                                    y: 0.,
                                    w: flag.original_width as f32,
                                    h: flag.original_height as f32,
                                },
                                Rect {
                                    x: tx + dx * scale,
                                    y: ty + 3. * scale,
                                    w: flag.original_width as f32 * scale,
                                    h: flag.original_height as f32 * scale,
                                },
                                WHITE,
                                false,
                            );
                        }
                        if !background && vending.is_none() && let Some(extra) = &tile.extra {
                            self.draw_contents(c, db, extra, Rect { x, y, w: size, h: size });
                        }
                        // Damage belongs to foreground when present, otherwise background.
                        if (!background || tile.foreground == 0) && item.action != 35 {
                            if let Some(frame) = tile.damage.crack_frame(item.break_hits) {
                                c.blit(
                                    res.tex("game/crack.rttex"),
                                    Rect { x: frame as f32 * 32., y: 0., w: 32., h: 32. },
                                    Rect { x, y, w: size, h: size },
                                    [255, 255, 255, 128],
                                    false,
                                );
                            }
                        }
                    }
                }
            }
        };
        for pass in [TilePass::Background, TilePass::Shadow, TilePass::Foreground] {
            if pass == TilePass::Shadow {
                self.extras.draw_twins(c, &self.textures, &camera, players, db, now);
                crate::state_particles::draw(c, &self.textures, &camera, players, db, now);
                for player in players.actors.values().filter(|p| crate::avatar_details::seen_by(p, players.local())) {
                    for ghost in player.wardrobe.ghosts() {
                        crate::avatar_render::draw_tinted(c, &self.textures, &camera, player, db, ghost.feet, ghost.colour(), now);
                    }
                }
            }
            // Windows 1402a8484 skips every shadow at reduced detail.
            if pass == TilePass::Shadow && self.sky.detail <= 0.5 {
                continue;
            }
            if pass == TilePass::Shadow {
                crate::dropped_items::draw(c, res, &self.textures, world, db, &camera, now, true);
            }
            if pass == TilePass::Foreground && self.sky.detail > 0.5 {
                // Native world pass1402a8484 draws manager shadow slot+8 before foreground tiles.
                for player in players.actors.values().filter(|p| {
                    crate::avatar_details::seen_by(p, players.local()) && p.extra.disguise == 0
                }) {
                    crate::avatar_render::draw_pass(c, &self.textures, &camera, player, db, true, now);
                    crate::world_details::draw_fishing(c, &self.textures, &camera, player, world, true, now);
                }
                crate::small_details::draw_shadows(c, &self.textures, &camera, players, db, now);
                crate::pet_battle::draw(c, &self.textures, &camera, players, db, crate::pet_battle::Pass::Shadow);
            }
            draw_tiles(c, pass);
        }
        crate::world_details::draw_clocks(
            c,
            &self.textures,
            &camera,
            world,
            (x0..x1, y0..y1),
            &players.server_clock,
            players.visual_time,
        );
        if !hud.menu_open {
            if let Some(player) = players.local() {
                for index in wrench_marker_indices(world, db, player, inventory.selected) {
                    let [x, y] = camera.project([
                        (index as u32 % world.width) as f32 * 32.,
                        (index as u32 / world.width) as f32 * 32.,
                    ]);
                    c.blit(
                        res.tex("game/tile_grid_overlay.rttex"),
                        Rect {
                            x: 64.,
                            y: 0.,
                            w: 32.,
                            h: 32.,
                        },
                        Rect {
                            x,
                            y,
                            w: 32. * camera.zoom,
                            h: 32. * camera.zoom,
                        },
                        [255, 255, 255, wrench_marker_alpha(players.visual_time)],
                        false,
                    );
                }
            }
        }
        let pets = |c: &mut Canvas, pass| {
            crate::pet_battle::draw(c, &self.textures, &camera, players, db, pass);
        };
        pets(c, crate::pet_battle::Pass::Back);
        // OnRender draws the NPC list between the tiles and the avatars.
        if let Some(info) = &world.serialization {
            let face = players.local().map_or(0, |p| p.clothing[4]);
            info.npcs.draw(c, &self.textures, &camera, db, face, players.visual_time);
        }
        crate::dungeon_view::draw_npcs(c, &self.textures, &camera, &players.dungeon, false);
        players.v2.draw(c, &self.textures, &camera, crate::particle_v2::Layer::Behind);
        let copies = |c: &mut Canvas, layer| {
            for (id, feet, colour) in players.v2.avatars(layer) {
                if let Some(player) = players.actors.get(&id) {
                    crate::avatar_render::draw_tinted(c, &self.textures, &camera, player, db, feet, colour, now);
                }
            }
        };
        copies(c, crate::particle_v2::Layer::Behind);
        for player in crate::world_details::draw_order(&players.actors) {
            // OnDisguiseChanged sets render-data invisible for every avatar, the local one too.
            if !crate::avatar_details::seen_by(player, players.local())
                || player.extra.disguise != 0
                || crate::body_effects::vanished(player)
            {
                continue;
            }
            crate::avatar_render::draw_pass(
                c,
                &self.textures,
                &camera,
                player,
                db,
                false,
                players.visual_time,
            );
            crate::world_details::draw_fishing(c, &self.textures, &camera, player, world, false, players.visual_time);
            // OnRender ends each avatar with its pet, which has no shadow.
            let face = players.local().map_or(0, |p| p.clothing[4]);
            player.pet.draw(c, &self.textures, &camera, player, db, face, players.visual_time);
        }
        crate::dungeon_view::draw_npcs(c, &self.textures, &camera, &players.dungeon, true);
        pets(c, crate::pet_battle::Pass::Front);
        // 5.63 DrawTiles(1) (`140467fb0`, OnRender `14046df25`) after the avatars: flag-0x2000
        // and effect 26 foregrounds, in front of players.
        draw_tiles(c, TilePass::Front);
        // 5.63 OnRender draws DrawObjects (`140a0cee0`, dropped items) after DrawTiles(1) and
        // the robots, so drops cover players and front tiles.
        crate::dropped_items::draw(c, res, &self.textures, world, db, &camera, now, false);
        // The column of the song that sounds now.
        if notes != Notes::Hidden
            && let Some([column, row]) = self.music.strip(world)
        {
            let [x, y] = camera.project([column as f32 * 32., row as f32 * 32.]);
            c.rect(Rect { x, y, w: size, h: size * 14. }, [255, 255, 255, 0x20]);
        }
        // Then m_pBackground->RenderForeground (`14046e04f`): snow, fog and ferns cover the
        // world, before water, fire and lock outlines; labels and the HUD stay legible.
        scene.render(c, weather, true);
        // Water covers submerged bodies, while player labels and prompts remain legible.
        if let Some(plain) = self.textures.get("game/water.rttex") {
            for row in y0..y1 {
                for column in x0..x1 {
                    let tile = &world.tiles[row * world.width as usize + column];
                    if tile.flags & crate::tile_visuals::WATER == 0 {
                        continue;
                    }
                    let water = water_texture(tile)
                        .and_then(|name| self.textures.get(name))
                        .unwrap_or(plain);
                    let frame = crate::tile_visuals::water_frame(world, column as i32, row as i32);
                    let [x, y] = camera.project([column as f32 * 32., row as f32 * 32.]);
                    c.blit(
                        water,
                        Rect { x: (frame % 8) as f32 * 32., y: (frame / 8) as f32 * 32., w: 32., h: 32. },
                        Rect { x, y, w: size, h: size },
                        [255, 255, 255, 170],
                        false,
                    );
                }
            }
        }
        // Fire shares the DrawWater loop (tiles with water skip it) and its own additive
        // batcher; see `fire_overlay`.
        if let Some(fire) = self.textures.get("game/fire.rttex") {
            let additive = std::mem::replace(&mut c.additive, true);
            for row in y0..y1 {
                for column in x0..x1 {
                    let Some((centre, frame)) = fire_overlay(world, column, row, players.visual_time) else {
                        continue;
                    };
                    let [x, y] = camera.project(centre);
                    let edge = size * 1.1;
                    c.blit(
                        fire,
                        Rect { x: (frame % 8) as f32 * 32., y: (frame / 8) as f32 * 32., w: 32., h: 32. },
                        Rect { x: x - edge * 0.5, y: y - edge * 0.5, w: edge, h: edge },
                        [255, 255, 255, 0xb4],
                        false,
                    );
                }
            }
            c.additive = additive;
        }
        if let Some(water) = self.textures.get("game/water.rttex") {
            self.darkness.draw(c, water, world, camera);
        }
        // Native OnRender draws lock areas after water and before the selected tile.
        // GetTick(0) / 200 picks one of four rows of the animated outline.
        let outline_row = (players.visual_time.as_millis() / 200 % 4) as f32;
        let user_id = players.local().and_then(|player| player.user_id);
        for edge in lock_area_edges(world, db, user_id, x0..x1, y0..y1) {
            let [x, y] = camera.project([
                (edge.index % world.width as usize) as f32 * 32.,
                (edge.index / world.width as usize) as f32 * 32.,
            ]);
            c.blit(
                res.tex("game/lock_outline.rttex"),
                Rect { x: edge.side as f32 * 32., y: outline_row * 32., w: 32., h: 32. },
                Rect { x, y, w: size, h: size },
                crate::tile_visuals::item_color(edge.color),
                false,
            );
        }
        let lock = res.tex("game/lock_outline.rttex");
        crate::checkout::draw(c, &self.textures, lock, &camera, world, db, (x0..x1, y0..y1), players.visual_time);
        if let Some(tile) = &players.selected_tile {
            tile.draw(c, &self.textures, &camera, world, players.visual_time);
        }
        // Of overlapping wrench icons the first avatar's is touched, and later hits win.
        let mut wrenches = Vec::new();
        let arrows = crate::player_marks::sees_everybody(world, players);
        for player in players.actors.values() {
            if !crate::avatar_details::label_shown(player, players.local(), world)
                || crate::body_effects::vanished(player)
            {
                continue;
            }
            if arrows && !player.local {
                crate::player_marks::arrow(c, &self.textures, &camera, player, [w, h]);
            }
            crate::player_marks::spotlight(c, &self.textures, &camera, player, players.visual_time);
            let label = camera.project([
                player.position[0] + player.size[0] * 0.5,
                player.position[1] - 22. - player.wardrobe.name_offset() - crate::clothing::custom::name_offset(player),
            ]);
            // A battle shows the team's icon and colour instead (5.63 1405084ff).
            // A Balloon Warz faction's badge replaces both that and the flag.
            let faction = player.extra.balloon;
            let team = Some(player.extra.battle.team)
                .filter(|&team| team < 5 && players.battle.active && faction.side == 0);
            let flag = player
                .country
                .as_ref()
                .and_then(|code| res.textures.get(&format!("interface/flags/{code}.rttex")));
            let flag = flag.filter(|_| team.is_none() && faction.side == 0);
            let height = 10. * scale;
            let lives = Some(&world.adventure).filter(|_| player.local).and_then(|a| a.lives_label());
            let name = &format!("{}{}", player.name, lives.unwrap_or_default());
            let label_width = res
                .normal
                .text_width(name, height / res.normal.line_height as f32);
            // Held adventure items float a row above the name (5.63 1405079e9).
            if player.local {
                let size = height * 1.2;
                let held: Vec<u16> = world.adventure.held(world).collect();
                let mut x = label[0] - (held.len() as f32 - 1.) * size * 0.6;
                for item in held.iter().filter_map(|&id| db.records.get(id as usize)) {
                    let r = Rect { x: x - size * 0.5, y: label[1] - height - size * 0.5, w: size, h: size };
                    crate::tile_visuals::draw_icon(c, &res.textures, item, r);
                    x += size;
                }
            }
            let lead = if flag.is_some() || team.is_some() { 18. * scale } else { 0. };
            let left = (label[0] - (label_width + lead) * 0.5).round();
            crate::balloon_warz::draw_badge(c, res, &faction, [left, label[1]], height, scale, players.visual_time);
            if let (Some(team), Some(icons)) = (team, res.textures.get(crate::battle::ICONS)) {
                let edge = (9. * scale).round();
                let dst = Rect { x: left, y: label[1], w: edge, h: edge };
                c.blit(icons, crate::battle::icon(team), dst, WHITE, false);
            }
            if let Some(texture) = flag {
                c.texture(
                    texture,
                    Rect {
                        x: left,
                        y: label[1],
                        w: (13. * scale).round(),
                        h: (9. * scale).round(),
                    },
                    WHITE,
                );
            }
            if let Some(role) = player.styles.role_icon {
                let middle = [left + 6.5 * scale, label[1] + 4.5 * scale];
                let gap = 7. * scale;
                let icons =
                    crate::avatar_styles::role_icon(player, role, middle, height, gap, players.visual_time);
                for icon in icons {
                    let texture = icon.sheet.map_or(flag, |sheet| self.textures.get(sheet));
                    if let Some(texture) = texture {
                        let additive = std::mem::replace(&mut c.additive, icon.additive);
                        c.texture(texture, icon.rect, icon.tint);
                        c.additive = additive;
                    }
                }
            }
            let feet = [player.position[0] + player.size[0] * 0.5, player.position[1] + player.size[1]];
            let board = if hud.hide_billboards { Default::default() } else { player.styles.billboard };
            for icon in crate::avatar_styles::billboard(board, db, feet) {
                if let Some(item) = db.records.get(usize::from(icon.item)) {
                    let (at, edge) = (camera.project(icon.centre), 32. * icon.scale * camera.zoom);
                    let r = Rect { x: at[0] - edge * 0.5, y: at[1] - edge * 0.5, w: edge, h: edge };
                    crate::tile_visuals::draw_icon_tinted(c, &self.textures, item, r, icon.tint);
                }
            }
            let art = [&self.textures, &res.textures];
            c.label(
                res,
                name,
                left + lead,
                label[1],
                height,
                team.map(crate::battle::team_color)
                    .or_else(|| players.titles.name_colour(player.net_id, players.visual_time))
                    .unwrap_or(WHITE),
                true,
            );
            let place = crate::title_icons::Name {
                x: left + lead,
                y: label[1],
                width: label_width,
                height,
                scale: height / res.normal.line_height as f32,
            };
            let (id, time) = (player.net_id, players.visual_time);
            let moved = players.titles.draw(c, art, db, &res.normal, id, place, player.badges, time);
            // DrawPlayerNameLabel (5.63 `140506950`, Android `011762a4`): eIconState 1 blits
            // busy_chatting at y + 2*SinPulseByMS(2000), 2 blits busy_brb still. Both use
            // BlitScaledAnim frame (0,0), the camera scale, ALIGNMENT_UPPER_LEFT and rgba
            // 0xffffff64 (white, alpha 100), anchored at the label centre.
            let busy = match player.icon_state {
                1 => Some((
                    "game/busy_chatting.rttex",
                    2. * sin_pulse_by_ms(players.visual_time, 2000.),
                )),
                2 => Some(("game/busy_brb.rttex", 0.)),
                _ => None,
            };
            if let Some((name, bob)) = busy {
                let texture = res.tex(name);
                c.texture(
                    texture,
                    Rect {
                        x: label[0],
                        y: label[1] + height * 0.5 + bob,
                        w: texture.original_width as f32 * scale,
                        h: texture.original_height as f32 * scale,
                    },
                    [255, 255, 255, 100],
                );
            }
            // NetAvatar::DrawPlayerNameLabel. Keep the hit and the displayed
            // sprite on the same frame even when zoom or camera origin changes.
            if !hud.menu_open && !hud.chat_open && !player.dead && inventory.selected == 32
            {
                let edge = height * 1.2;
                let rect = Rect {
                    x: left + lead + moved + label_width + 5.,
                    y: label[1],
                    w: edge,
                    h: edge,
                };
                if rect.x < w && rect.x + edge > 0. && rect.y < h && rect.y + edge > 0. {
                    let alpha = wrench_marker_alpha(time);
                    let mut rect = rect;
                    let own = crate::world_details::supporter_wrench(player, rect, alpha, time);
                    if players.titles.draw_wrench(c, art, db, id, rect, alpha, own) {
                        rect = own.map_or(rect, |own| own.0);
                    } else {
                        let grid = res.tex("game/tile_grid_overlay.rttex");
                        let icon = Rect { x: 64., y: 0., w: 32., h: 32. };
                        if let Some((large, tint, angle)) = own {
                            rect = large;
                            let middle = [rect.x + rect.w * 0.5, rect.y + rect.h * 0.5];
                            c.blit_rotated(grid, icon, rect, tint, false, angle, middle);
                        } else {
                            c.blit(
                                grid,
                                icon,
                                rect,
                                [255, 255, 255, alpha],
                                false,
                            );
                        }
                    }
                    wrenches.push(Hit { rect, action: Action::WrenchPlayer(player.net_id) });
                }
            }
        }
        c.hits.extend(wrenches.into_iter().rev());
        players.effects.draw(c, &self.textures, &camera);
        players.effects.native.draw(c, &self.textures, &camera, db);
        self.machines.draw(c, &self.textures, &camera);
        players.effects.trails.draw(c, &self.textures, &camera);
        players.effects.sparks.draw(c, &self.textures, &camera);
        players.effects.bits.draw(c, &self.textures, &camera);
        players.v2.draw(c, &self.textures, &camera, crate::particle_v2::Layer::Front);
        copies(c, crate::particle_v2::Layer::Front);
        players.card_battles.draw_health_bars(c, &camera, &players.actors);
        crate::pet_battle::draw_numbers(c, res, &camera, players);
        players.effects.draw_seeds(c, &self.textures, &camera, db);
        players.effects.ui.draw(c, &self.textures, db);
        if !hud.menu_open {
            for (index, prompt, alpha) in self.captions.visible(players.visual_time) {
                let [tx, ty] = [index % world.width as usize, index / world.width as usize];
                let anchor = camera.project([tx as f32 * 32. + 16., ty as f32 * 32.]);
                prompt.draw(c, res, anchor, alpha, hud.bubble_opacity);
            }
        }
        if !hud.menu_open {
            let size = [world.width as usize, world.height as usize];
            let now = players.visual_time;
            if let Some((i, text, alpha)) = players.messages.npc_line(now).filter(|n| n.0 < world.tiles.len()) {
                let fg = world.tiles[i].foreground;
                let at = [i % size[0], i / size[0]];
                let at = crate::server_messages::npc_anchor(at, size[1], fg, camera.zoom);
                tile_prompt::Prompt { text: text.into(), colors: crate::server_messages::npc_colors(fg) }
                    .draw(c, res, camera.project(at), alpha, hud.bubble_opacity);
            }
            if let Some(arrow) = players.item_arrow {
                crate::find_arrow::draw_arrow(c, &self.textures, &camera, arrow);
            }
            if let Some(player) = players.local() {
                let icons = crate::small_gaps::wrenches(c);
                let view = [c.width as f32, c.height as f32];
                let scene = crate::small_gaps::Scene { world, db, player, hud, inventory, view };
                players.messages.draw_arrows(c, res, &camera, &scene, &icons, now);
            }
            let panel = hud.inventory_top() * h / 1152.;
            players.messages.draw_hud(c, res, panel, now);
            crate::battle::draw_clock(c, res, players, panel);
            crate::battle::draw_scores(c, res, players, panel);
            crate::pet_battle::draw_hud(c, res, &camera, players, panel);
            if crate::dungeon::is_dungeon(world) {
                crate::dungeon_view::draw_hud(c, res, &self.textures, players, db, now);
            }
            players.party.draw(c, res, now);
        }
        // A pet battle takes over the quick slots.
        let fighting = players.pet_battle().is_some();
        let mut empty = None;
        if fighting {
            empty.insert(hud.clone()).quick = [None; 4];
        }
        crate::world_hud::draw(
            c,
            res,
            inventory,
            db,
            empty.as_ref().unwrap_or(hud),
            &String::from_utf8_lossy(&world.name),
            console,
            &self.textures,
        );
        if fighting && !hud.menu_open {
            crate::pet_battle::draw_slots(c, res, &self.textures, players, db, hud.quick_rects([w, h]));
        }
        camera
    }
}

/// 5.63 DrawTile (`14045da90`) bunny egg scale.
pub(crate) fn egg_scale(eggs: u32) -> f32 {
    eggs as f32 / 2000. * 1.7 + 0.3
}
