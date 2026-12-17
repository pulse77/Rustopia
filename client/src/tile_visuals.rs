//! Windows 2.994 connected tile frames. Provenance: docs/research/tile-connections.md.
use crate::{
    items::{ItemDatabase, ItemInfo},
    world::{Tile, World},
};

/// Native packed color has alpha in the low byte, then red, green, blue.
pub fn item_color(color: u32) -> [u8; 4] {
    [
        (color >> 8) as u8,
        (color >> 16) as u8,
        (color >> 24) as u8,
        color as u8,
    ]
}
/// Windows140234710: seeds use two16px layers, not their block texture.
pub fn draw_icon(
    c: &mut crate::render::Canvas,
    textures: &std::collections::HashMap<String, crate::assets::TextureData>,
    item: &ItemInfo,
    r: crate::render::Rect,
) {
    draw_icon_alpha(c, textures, item, r, 1.);
}

/// The flying seed renderer supplies a fading alpha to the same native item draw helper.
pub fn draw_icon_alpha(
    c: &mut crate::render::Canvas,
    textures: &std::collections::HashMap<String, crate::assets::TextureData>,
    item: &ItemInfo,
    r: crate::render::Rect,
    opacity: f32,
) {
    use crate::render::{Rect, WHITE};
    if item.action == 19 && !matches!(item.id, 0x263 | 0x1167) {
        if let Some(t) = textures.get("game/seed.rttex") {
            let dst = Rect {
                x: r.x + r.w * 0.25,
                y: r.y + r.h * 0.25,
                w: r.w * 0.5,
                h: r.h * 0.5,
            };
            for (column, row, color, alpha) in [
                (item.seed_base, 0, item.seed_color, 1.),
                (item.seed_overlay, 1, item.seed_overlay_color, 0.6),
            ] {
                let mut tint = item_color(color);
                tint[3] = (tint[3] as f32 * alpha * opacity) as u8;
                c.blit(
                    t,
                    Rect {
                        x: column as f32 * 16.,
                        y: row as f32 * 16.,
                        w: 16.,
                        h: 16.,
                    },
                    dst,
                    tint,
                    false,
                );
            }
        }
    } else {
        let frame = icon_frame(item);
        if let Some(t) = textures.get(&format!("game/{}", String::from_utf8_lossy(&item.texture))) {
            c.blit(
                t,
                Rect {
                    x: frame[0] as f32 * 32.,
                    y: frame[1] as f32 * 32.,
                    w: 32.,
                    h: 32.,
                },
                r,
                [WHITE[0], WHITE[1], WHITE[2], (255. * opacity) as u8],
                false,
            );
        }
    }
}

/// Representative inventory/dropped-item frame: Windows 1402367a4.
pub fn icon_frame(item: &ItemInfo) -> [u32; 2] {
    let [x, y] = [item.texture_x as u32, item.texture_y as u32];
    match item.texture_type {
        2 | 5 => [x + 4, y + 1],
        3 | 7 | 8 | 9 => [x + 3, y],
        4 => [x + 4, y],
        _ => [x, y],
    }
}

fn tile_at(world: &World, x: i32, y: i32) -> Option<&Tile> {
    if x < 0 || y < 0 || x >= world.width as i32 || y >= world.height as i32 {
        return None;
    }
    world
        .tiles
        .get(y as usize * world.width as usize + x as usize)
}

/// Native IsThis (1402a2a98); direction 0=ordinary, 1=below, 2=above.
fn connects(
    world: &World,
    db: &ItemDatabase,
    x: i32,
    y: i32,
    id: u16,
    background: bool,
    direction: u8,
    flip: Option<bool>,
) -> bool {
    let Some(tile) = tile_at(world, x, y) else {
        return true;
    };
    let other = if background {
        tile.background
    } else {
        tile.foreground
    };
    // Native boundary/flag behavior; a nonempty flagged block joins any neighbor.
    if other != 0 && (background || other & 1 == 0) && tile.flags & 0x800 != 0 {
        return true;
    }
    if let Some(flip) = flip {
        return other == id && (tile.flags & 0x20 != 0) == flip;
    }
    if background {
        return other == id;
    }
    let special = match id {
        0xdec => {
            (match direction {
                0 => other == 0xdf4 || other == 0xe02,
                1 => other == 0xdee || other == 0xdf2,
                _ => other == 0xdee || other == 0xdf0,
            }) || (0xdfc..=0xe00).contains(&other)
        }
        0xdee if direction == 2 => other == 0xdf4,
        0xe08 => {
            db.records
                .get(other as usize)
                .is_some_and(|i| matches!(i.action, 0x45..=0x47))
                || matches!(other, 0xcd6 | 0xdaa | 0xe08 | 0xe8c | 0xebc | 0xeba)
        }
        0x1062 => other == 0x1064 || (other == 0x106e && direction != 2),
        0x106a => other == 0x106e && direction == 0,
        8 | 0x1ccc => other == 0xeb0,
        0xeb0 => matches!(other, 8 | 0x1ccc),
        0x125e => other == 0x126e,
        2 => other == 0x13a8,
        0x16c6 | 0x16c8 if direction != 0 => (0x16ca..=0x172c).contains(&other),
        0x1ea6 => other == 0x1eac,
        _ => false,
    };
    special || other == id
}

/// E, SE, S, SW, W, NW, N, NE; Windows 1402a2228.
pub const WATER: u16 = 0x400;
/// Burning tiles hurt on contact, whatever their foreground.
pub const FIRE: u16 = 0x1000;

pub fn water_frame(world: &World, x: i32, y: i32) -> u16 {
    // DrawWater uses the flag atlas even on tiles with no foreground.
    let neighbors = [(1, 0), (1, 1), (0, 1), (-1, 1), (-1, 0), (-1, -1), (0, -1), (1, -1)];
    smart_edge(neighbors.map(|(dx, dy)| {
        tile_at(world, x + dx, y + dy).is_none_or(|tile| tile.flags & WATER != 0)
    }))
}

fn smart_edge(n: [bool; 8]) -> u16 {
    let [e, se, s, sw, w, nw, north, ne] = n;
    let card = e as u8 | (s as u8) << 1 | (w as u8) << 2 | (north as u8) << 3;
    match card {
        15 => [
            27, 26, 25, 17, 23, 22, 20, 14, 24, 19, 21, 13, 18, 15, 16, 0,
        ][se as usize | (sw as usize) << 1 | (nw as usize) << 2 | (ne as usize) << 3],
        7 => [37, 38, 39, 1][se as usize | (sw as usize) << 1],
        13 => [42, 41, 40, 2][nw as usize | (ne as usize) << 1],
        11 => [33, 31, 32, 3][se as usize | (ne as usize) << 1],
        14 => [36, 34, 35, 4][sw as usize | (nw as usize) << 1],
        3 => {
            if se {
                5
            } else {
                45
            }
        }
        6 => {
            if sw {
                6
            } else {
                46
            }
        }
        9 => {
            if ne {
                7
            } else {
                43
            }
        }
        12 => {
            if nw {
                8
            } else {
                44
            }
        }
        10 => 9,
        2 => 10,
        8 => 11,
        0 => 12,
        5 => 28,
        1 => 29,
        4 => 30,
        _ => unreachable!(),
    }
}
fn strip(first: bool, second: bool) -> u16 {
    match (first, second) {
        (true, false) => 0,
        (true, true) => 1,
        (false, true) => 2,
        (false, false) => 3,
    }
}

/// Windows DrawTile 1402aed48 checks ItemInfo+0x72 before applying orientation.
pub fn mirrored(item: &ItemInfo, tile: &Tile) -> bool {
    tile.flags & 0x20 != 0 && (item.flags & 1 != 0 || matches!(item.id, 0xe02 | 0x125c))
}

/// Compute from current map each draw; no stale adjacency cache after tile updates.
pub fn timed_world_frame(
    world: &World,
    db: &ItemDatabase,
    index: usize,
    background: bool,
    now: std::time::Duration,
) -> [u32; 2] {
    let mut frame = world_frame(world, db, index, background);
    let tile = &world.tiles[index];
    if background {
        return frame;
    }
    let item = &db.records[tile.foreground as usize];
    if item.id == u32::from(crate::hazards::LASER_GRID) {
        // Timer-driven hazard family (Windows FUN_1402aed48, Android DrawTile):
        // the heat cell comes from the tile's own effect deadline, never from
        // tile flags, and replaces the catalog cell.
        return crate::hazards::laser_grid_frame(tile, now);
    }
    let active = tile.flags & 0x40 != 0;
    let ms = now.as_millis() as u32;
    // Windows 2.994 1402bd8e4. ItemInfo+0x10c doubles as a frame interval.
    let phase = || ms.checked_div(item.audio_volume).unwrap_or(0) & 1;
    match item.action {
        12 if active && item.id == 4380 => {
            frame[0] += match ms % 800 {
                75..=174 => 3,
                250.. => 1,
                _ => 2,
            };
        }
        12 | 27 if active && item.audio_volume != 0 => frame[0] += 2 - phase(),
        21 => frame[0] += phase(),
        31 | 32 if active && !matches!(item.id, 0x1262 | 0x1266 | 0x1288) => {
            frame[usize::from(matches!(item.texture_type, 3 | 7))] += 1;
            if item.visual_effect == 4 {
                frame[0] += phase();
            }
        }
        // 1402bf30a: bumpers and springs show their hit frame until the effect timer ends.
        7 | 24 | 108 if crate::hazards::remaining_ms(tile, now) > 0 => {
            frame[0] += if item.visual_effect == 20 { 2 } else { 1 };
        }
        33 | 47 | 48 | 70 | 75 if active => frame[0] += 1,
        36 => {
            if let Some(crate::world::TileExtra::Known { kind: 8, bytes }) = &tile.extra {
                if let Some(&face) = bytes.first().filter(|&&v| v < 6) {
                    frame[0] += u32::from(face);
                }
            }
        }
        39 if active => frame[0] += 1,
        45 if active && !matches!(item.id, 0xebc | 0x1268) => frame[0] += 1,
        46 => frame[0] += 2 * u32::from(active) + ((ms / 500) & 1),
        62 => return frame,
        92 => frame[0] += (ms / 200) & 3,
        94 => frame[0] += if active { 2 } else { phase() },
        95 if active => frame[0] += 1 + ((ms / 200) & 1),
        _ => {}
    }
    // Common effect pass follows action and neighbour selection.
    match item.visual_effect {
        42 if active => frame[0] += 1,
        4 | 10 if !matches!(item.action, 11 | 39) => match item.texture_type {
            3 | 4 | 7..=9 => frame[1] += phase(),
            5 => frame[1] += 2 * phase(),
            _ => frame[0] += phase(),
        },
        _ => {}
    }
    frame
}

// Windows 1402bd8e4 / Android PickVisualOnTheFly, separate from ChooseVisual.
// Probe the current map on every draw, including after support removal.
fn attachment(world: &World, db: &ItemDatabase, x: i32, y: i32, background: bool, kind: u8) -> u16 {
    let mut backing = None;
    for (dx, dy, frame) in [(0, 1, 3), (0, -1, 1), (-1, 0, 0), (1, 0, 2)] {
        let Some(tile) = tile_at(world, x + dx, y + dy) else {
            continue;
        };
        if background && tile.background != 0 {
            backing.get_or_insert(frame);
        }
        let Some(item) = db.records.get(tile.foreground as usize) else {
            continue;
        };
        if tile.foreground == 0 || item.action == 6 {
            continue;
        }
        // IsCollidable uses user zero and ignores platforms on all but the bottom probe.
        let solid = match item.collision_type {
            5 => false,
            2 | 7 => dy == 1,
            kind => {
                let index = (y + dy) as usize * world.width as usize + (x + dx) as usize;
                world.solid_for(index, kind, Some(0)).unwrap_or(true)
            }
        };
        if solid {
            return frame;
        }
    }
    backing.unwrap_or(if background || kind == 4 { 4 } else { 3 })
}

pub fn world_frame(world: &World, db: &ItemDatabase, index: usize, background: bool) -> [u32; 2] {
    let tile = &world.tiles[index];
    let id = if background {
        tile.background
    } else {
        tile.foreground
    };
    let item = &db.records[id as usize];
    let x = (index % world.width as usize) as i32;
    let y = (index / world.width as usize) as i32;
    let flippable = matches!(item.texture_type, 3 | 7)
        && item.flags & 1 != 0
        && (!background || item.texture_type == 3);
    let flip = flippable.then_some(tile.flags & 0x20 != 0);
    let c =
        |dx, dy, direction| connects(world, db, x + dx, y + dy, id, background, direction, flip);
    let variant = match item.texture_type {
        4 | 9 => attachment(world, db, x, y, background, item.texture_type),
        2 => smart_edge([
            c(1, 0, 0),
            c(1, 1, 0),
            c(0, 1, 0),
            c(-1, 1, 0),
            c(-1, 0, 0),
            c(-1, -1, 0),
            c(0, -1, 0),
            c(1, -1, 0),
        ]),
        5 => {
            let mask = c(1, 0, 0) as usize
                | (c(0, 1, 1) as usize) << 1
                | (c(-1, 0, 0) as usize) << 2
                | (c(0, -1, 2) as usize) << 3;
            [12, 14, 10, 5, 15, 13, 6, 1, 11, 7, 9, 3, 8, 2, 4, 0][mask]
        }
        3 => {
            let first = c(1, 0, 0);
            let second = c(-1, 0, 0);
            if flip == Some(true) {
                strip(second, first)
            } else {
                strip(first, second)
            }
        }
        7 => strip(c(0, -1, 2), c(0, 1, 1)),
        8 => {
            let right = tile_at(world, x + 1, y).is_some_and(|t| t.foreground == 0xdec);
            let left = tile_at(world, x - 1, y).is_some_and(|t| t.foreground == 0xdec);
            if connects(world, db, x, y + 1, 0xdee, false, 0, None) {
                9
            } else {
                match (left, right) {
                    (true, true) => 6,
                    (true, false) => {
                        if c(1, 0, 0) {
                            4
                        } else {
                            7
                        }
                    }
                    (false, true) => {
                        if c(-1, 0, 0) {
                            5
                        } else {
                            8
                        }
                    }
                    _ => strip(c(1, 0, 0), c(-1, 0, 0)),
                }
            }
        }
        _ => 0,
    } as u32;
    let base = [item.texture_x as u32, item.texture_y as u32];
    match item.texture_type {
        2 | 5 => [base[0] + variant % 8, base[1] + variant / 8],
        3 | 4 | 7 | 8 | 9 => [base[0] + variant, base[1]],
        _ => base,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn native_smart_edge_surface_and_corners() {
        assert_eq!(smart_edge([true; 8]), 0);
        assert_eq!(
            smart_edge([true, true, true, true, true, false, false, false]),
            1
        );
        assert_eq!(smart_edge([false; 8]), 12);
        assert_eq!(
            smart_edge([false, false, false, false, false, false, true, false]),
            11
        );
        assert_eq!(
            smart_edge([true, false, true, false, false, false, false, false]),
            45
        );
        assert_eq!(
            smart_edge([true, true, true, false, false, false, false, false]),
            5
        );
        let mut variants = std::collections::BTreeSet::new();
        for mask in 0..256 {
            variants.insert(smart_edge(std::array::from_fn(|i| mask & (1 << i) != 0)));
        }
        assert_eq!(
            variants.into_iter().collect::<Vec<_>>(),
            (0..47).collect::<Vec<_>>()
        );
    }
}

#[cfg(test)]
mod map_tests {
    use super::*;
    fn item(id: u32, texture_type: u8) -> ItemInfo {
        ItemInfo {
            id,
            flags: 0,
            action: 1,
            material: 0,
            encoded_name: vec![],
            name: vec![],
            texture: vec![],
            texture_hash: 0,
            visual_effect: 0,
            cooking_time: 0,
            texture_x: 8,
            texture_y: 20,
            texture_type,
            stripey_wallpaper: 0,
            collision_type: 1,
            break_hits: 1,
            reset_time: 0,
            clothing_type: 0,
            rarity: 0,
            max_amount: 200,
            extra_file: vec![],
            extra_file_hash: 0,
            audio_volume: 0,
            auxiliary_strings: vec![],
            seed_base: 0,
            seed_overlay: 0,
            tree_base: 0,
            tree_leaves: 0,
            seed_color: 0,
            seed_overlay_color: 0,
            ingredients: [0, 0],
            grow_time: 0,
            extension_v7: None,
            extension_v8: None,
            extension_v9: None,
            extension_v10: None,
            extension_v11: None,
            modern_extensions: vec![],
        }
    }
    fn fixture() -> (World, ItemDatabase) {
        (
            World {
                version: 11,
                flags: 0,
                name: vec![],
                width: 5,
                height: 5,
                tiles: vec![
                    Tile {
                        foreground: 2,
                        background: 0,
                        parent: 0,
                        flags: 0,
                        extra: None,
                        damage: Default::default(),
                        received_at: std::time::Duration::ZERO,
                        effect_timer: std::time::Duration::ZERO
                    };
                    25
                ],
                objects: vec![],
                last_object_uid: 0,
                serialization: None,
                world_lock: None,
                environment: None,
            },
            ItemDatabase {
                version: 11,
                records: vec![item(0, 1), item(1, 1), item(2, 2)],
            },
        )
    }
    /// Frames returned by the running Windows 2.994 client for one random layout.
    #[test]
    fn attachments_match_native_picks() {
        let v: serde_json::Value = serde_json::from_str(include_str!(
            "../../docs/evidence/parity-2994/native-attachments.json"
        ))
        .unwrap();
        let n = |v: &serde_json::Value, i: usize| v[i].as_i64().unwrap();
        let (mut w, mut db) = fixture();
        db.records = (0..17000).map(|i| item(i, 1)).collect();
        for (id, it) in v["items"].as_object().unwrap() {
            let r = &mut db.records[id.parse::<usize>().unwrap()];
            (r.action, r.collision_type, r.texture_type) =
                (n(it, 0) as u8, n(it, 1) as u8, n(it, 2) as u8);
        }
        let empty = Tile { foreground: 0, background: 0, flags: 0, ..w.tiles[0].clone() };
        (w.width, w.height) = (100, 60);
        w.tiles = vec![empty; 6000];
        for t in v["tiles"].as_array().unwrap() {
            let tile = &mut w.tiles[(n(t, 1) * 100 + n(t, 0)) as usize];
            (tile.foreground, tile.background, tile.flags) =
                (n(t, 2) as u16, n(t, 3) as u16, n(t, 4) as u16);
        }
        let mut misses = vec![];
        let frames = v["frames"].as_array().unwrap();
        for f in frames {
            let background = n(f, 2) != 0;
            let id = if background { n(f, 4) } else { n(f, 3) } as usize;
            let kind = db.records[id].texture_type;
            let got = attachment(&w, &db, n(f, 0) as i32, n(f, 1) as i32, background, kind);
            if got as i64 != n(f, 6) {
                let near: Vec<_> = [(0, 1), (0, -1), (-1, 0), (1, 0)]
                    .map(|(dx, dy)| {
                        let t = tile_at(&w, (n(f, 0) + dx) as i32, (n(f, 1) + dy) as i32).unwrap();
                        (t.foreground, t.background, t.flags)
                    })
                    .into();
                misses.push(format!("{f} rust {got} below/above/left/right {near:?}"));
            }
        }
        assert!(misses.is_empty(), "{} of {}:\n{}", misses.len(), frames.len(), misses.join("\n"));
    }

    #[test]
    fn attachment_tracks_support_priority_and_changes() {
        let (mut w, mut db) = fixture();
        db.records[1].texture_type = 4;
        db.records[1].action = 6;
        w.tiles[12].foreground = 1;
        for mask in 0..16 {
            for (bit, i) in [17, 7, 11, 13].into_iter().enumerate() {
                w.tiles[i].foreground = if mask & (1 << bit) != 0 { 2 } else { 1 };
            }
            let frame = [3, 1, 0, 2, 4][(mask | 16u32).trailing_zeros() as usize];
            assert_eq!(world_frame(&w, &db, 12, false), [8 + frame, 20]);
        }
        for kind in [2, 7] {
            db.records[2].collision_type = kind;
            assert_eq!(world_frame(&w, &db, 12, false), [11, 20]);
            w.tiles[17].foreground = 0;
            assert_eq!(world_frame(&w, &db, 12, false), [12, 20]);
            w.tiles[17].foreground = 2;
        }
        db.records[2].collision_type = 5;
        db.records[1].texture_type = 9;
        assert_eq!(world_frame(&w, &db, 12, false), [11, 20]);
        w.tiles[12].background = 1;
        w.tiles[13].background = 1;
        assert_eq!(world_frame(&w, &db, 12, true), [10, 20]);
        db.records[2].collision_type = 4;
        w.tiles[17].flags = 64;
        assert_eq!(world_frame(&w, &db, 12, true), [9, 20]);
    }

    #[test]
    #[ignore = "uses installed modern assets"]
    fn spike_support_preview() {
        use crate::render::{Canvas, Resources};
        let root =
            std::path::PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap()).join("Growtopia");
        let db = ItemDatabase::parse_offline(&std::fs::read(root.join("cache/items.dat")).unwrap())
            .unwrap();
        let res = Resources::load(&root).unwrap();
        let (mut w, _) = fixture();
        w.width = 20;
        w.height = 12;
        w.tiles.resize(240, w.tiles[0].clone());
        for t in &mut w.tiles {
            t.foreground = 0;
        }
        // Isolated cluster, diagonal contacts, wall, ceiling and floor.
        for (x, y) in [
            (3, 5),
            (4, 5),
            (3, 6),
            (4, 6),
            (6, 4),
            (7, 5),
            (8, 6),
            (10, 5),
            (16, 5),
            (12, 6),
            (13, 6),
            (14, 6),
            (5, 7),
            (6, 7),
            (15, 7),
            (16, 7),
            (17, 7),
        ] {
            w.tiles[y * 20 + x].foreground = 162;
        }
        for i in 0..20 {
            w.tiles[160 + i].foreground = 2;
        }
        for i in 11..16 {
            w.tiles[100 + i].foreground = 2;
        }
        let mut renderer = crate::world_view::WorldRenderer::default();
        renderer.load(&w, &db, &root, &root.join("cache")).unwrap();
        let mut players = crate::avatar::Players::default();
        players.zoom = 1.5;
        let mut hud = crate::world_hud::Hud::default();
        hud.inventory_y = 900.;
        hud.console_open = false;
        let mut c = Canvas::new(960, 576);
        renderer.draw_with_hud(
            &mut c,
            &res,
            &w,
            &db,
            &players,
            &Default::default(),
            &hud,
            &[],
        );
        c.write_png(std::path::Path::new("target/spike-support.png"))
            .unwrap();
    }

    #[test]
    fn tile_orientation_requires_mirror_support() {
        let (mut w, mut db) = fixture();
        let item = &mut db.records[2];
        item.flags = 1;
        assert!(!mirrored(item, &w.tiles[12]));
        w.tiles[12].flags = 0x20;
        assert!(mirrored(item, &w.tiles[12]));
        item.flags = 0;
        assert!(!mirrored(item, &w.tiles[12]));
        item.id = 0xe02;
        assert!(mirrored(item, &w.tiles[12]));
    }

    #[test]
    fn dynamic_frames_compose_with_connections() {
        let (mut w, mut db) = fixture();
        w.tiles[12].flags = 64;
        let sample = |db: &ItemDatabase, ms| {
            timed_world_frame(&w, db, 12, false, std::time::Duration::from_millis(ms))
        };
        for (action, interval, expected) in [
            (12, 100, [2, 1]),
            (27, 150, [2, 1]),
            (21, 200, [0, 1]),
            (46, 500, [2, 3]),
            (92, 200, [0, 1]),
            (31, 400, [1, 1]),
            (33, 400, [1, 1]),
            (94, 150, [2, 2]),
            (95, 200, [1, 2]),
        ] {
            db.records[2].action = action;
            db.records[2].audio_volume = interval;
            let [x, y] = world_frame(&w, &db, 12, false);
            for (ms, offset) in [(interval - 1, expected[0]), (interval, expected[1])] {
                assert_eq!(sample(&db, ms.into()), [x + offset, y]);
            }
        }
        db.records[2].action = 0;
        db.records[2].visual_effect = 4;
        db.records[2].audio_volume = 400;
        for (kind, dx, dy) in [(1, 1, 0), (3, 0, 1), (5, 0, 2), (7, 0, 1), (9, 0, 1)] {
            db.records[2].texture_type = kind;
            let [x, y] = world_frame(&w, &db, 12, false);
            assert_eq!(sample(&db, 400), [x + dx, y + dy]);
            db.records[2].audio_volume = 0;
            assert_eq!(sample(&db, 400), [x, y]);
            db.records[2].audio_volume = 400;
        }
    }

    #[test]
    fn bounced_tiles_show_their_hit_frame_until_the_timer_ends() {
        let (mut w, mut db) = fixture();
        w.tiles[12].foreground = 2;
        let [x, y] = world_frame(&w, &db, 12, false);
        w.tiles[12].effect_timer = std::time::Duration::from_millis(1200);
        let mut sample = |action, effect, flags, ms| {
            (db.records[2].action, db.records[2].visual_effect) = (action, effect);
            w.tiles[12].flags = flags;
            let frame = timed_world_frame(&w, &db, 12, false, std::time::Duration::from_millis(ms));
            assert_eq!(frame[1], y);
            frame[0] - x
        };
        for action in [7, 24, 108] {
            assert_eq!([sample(action, 0, 0, 1000), sample(action, 0, 0, 1200)], [1, 0]);
            assert_eq!(sample(action, 20, 0, 1000), 2);
        }
        assert_eq!([sample(70, 0, 0x40, 1000), sample(70, 0, 0, 1000)], [1, 0]);
    }

    #[test]
    fn laser_grid_heat_frames_come_from_the_tile_effect_timer() {
        let (mut w, mut db) = fixture();
        db.records[2].id = u32::from(crate::hazards::LASER_GRID);
        db.records[2].action = 17;
        w.tiles[12].foreground = 2;
        let sample = |w: &World, ms: u64| {
            timed_world_frame(
                w,
                &db,
                12,
                false,
                std::time::Duration::from_millis(ms),
            )
        };
        // Unarmed tile: the restarted cycle sits at the coolest cell.
        assert_eq!(sample(&w, 4_000), [7, 3]);
        for (deadline, expected) in [
            (7_000, 7),
            (6_812, 6),
            (6_500, 5),
            (5_500, 0),
            (5_000, 2),
            (4_000, 7),
        ] {
            w.tiles[12].effect_timer = std::time::Duration::from_millis(deadline);
            assert_eq!(sample(&w, 4_000), [expected, 3], "deadline {deadline}");
        }
        // Flags never drive the laser grid: 0x40 (IS_ON) is not part of it.
        w.tiles[12].flags = 0x40;
        assert_eq!(sample(&w, 4_000), [7, 3]);
    }

    #[test]
    #[ignore = "requires installed Growtopia cache"]
    fn installed_dynamic_frames() {
        use crate::render::{Canvas, Rect};
        let root =
            std::path::PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap()).join("Growtopia");
        let db = ItemDatabase::parse_offline(&std::fs::read(root.join("cache/items.dat")).unwrap())
            .unwrap();
        let (mut w, _) = fixture();
        let mut c = Canvas::new(256, 768);
        for (row, (id, step)) in [
            (696, 100),
            (1276, 150),
            (1240, 500),
            (598, 400),
            (248, 200),
            (4380, 100),
            (4368, 150),
            (4430, 200),
            (1362, 500),
            (1372, 300),
            (1598, 400),
            (454, 300),
        ]
        .into_iter()
        .enumerate()
        {
            let item = &db.records[id];
            let path = format!("game/{}", String::from_utf8_lossy(&item.texture));
            let t = crate::assets::load_texture(root.join("cache").join(&path))
                .or_else(|_| crate::assets::load_texture(root.join(&path)))
                .unwrap();
            w.tiles[12].foreground = id as u16;
            for col in 0..4 {
                w.tiles[12].flags = if col >= 2 { 64 } else { 0 };
                let f = timed_world_frame(
                    &w,
                    &db,
                    12,
                    false,
                    std::time::Duration::from_millis((col % 2) * step),
                );
                assert!(
                    (f[0] + 1) * 32 <= t.original_width && (f[1] + 1) * 32 <= t.original_height
                );
                c.blit(
                    &t,
                    Rect {
                        x: f[0] as f32 * 32.,
                        y: f[1] as f32 * 32.,
                        w: 32.,
                        h: 32.,
                    },
                    Rect {
                        x: col as f32 * 64.,
                        y: row as f32 * 64.,
                        w: 64.,
                        h: 64.,
                    },
                    [255; 4],
                    false,
                );
            }
        }
        c.write_png(std::path::Path::new("target/dynamic-frames.png"))
            .unwrap();
    }

    #[test]
    fn grass_reappears_after_break_and_disappears_after_placement() {
        let (mut w, db) = fixture();
        assert_eq!(world_frame(&w, &db, 12, false), [8, 20]);
        for i in 0..10 {
            w.tiles[i].foreground = 0;
        }
        assert_eq!(world_frame(&w, &db, 12, false), [9, 20]); // exposed continuous surface
        assert_eq!(world_frame(&w, &db, 17, false), [8, 20]); // underground remains plain
        w.tiles[7].foreground = 2;
        assert_eq!(world_frame(&w, &db, 12, false), [9, 22]); // covered; two missing diagonal corners
        w.tiles[7].foreground = 0;
        assert_eq!(world_frame(&w, &db, 12, false), [9, 20]);
        for t in &mut w.tiles {
            t.foreground = 0;
        }
        w.tiles[12].foreground = 2;
        assert_eq!(world_frame(&w, &db, 12, false), [12, 21]);
        assert_eq!(icon_frame(&db.records[2]), [12, 21]);
    }
    #[test]
    fn background_edges_boundaries_and_other_connection_modes() {
        let (mut w, mut db) = fixture();
        // World edges connect rather than introducing a seam at the map boundary.
        assert_eq!(world_frame(&w, &db, 0, false), [8, 20]);
        for t in &mut w.tiles {
            t.foreground = 0;
            t.background = 2;
        }
        assert_eq!(world_frame(&w, &db, 12, true), [8, 20]);
        for i in 0..10 {
            w.tiles[i].background = 0;
        }
        assert_eq!(world_frame(&w, &db, 12, true), [9, 20]);
        db.records[2].texture_type = 3;
        assert_eq!(world_frame(&w, &db, 12, true), [9, 20]); // both horizontal neighbors
        w.tiles[11].background = 0;
        assert_eq!(world_frame(&w, &db, 12, true), [8, 20]);
        w.tiles[13].background = 0;
        assert_eq!(world_frame(&w, &db, 12, true), [11, 20]);
        db.records[2].texture_type = 7;
        assert_eq!(world_frame(&w, &db, 12, true), [10, 20]); // below only
        db.records[2].texture_type = 5;
        assert_eq!(world_frame(&w, &db, 12, true), [10, 21]);
    }
    #[test]
    fn connection_exceptions_and_flip_matching() {
        let (mut w, db) = fixture();
        w.tiles[12].foreground = 0x13a8;
        assert!(connects(&w, &db, 2, 2, 2, false, 0, None));
        w.tiles[12].foreground = 2;
        w.tiles[12].flags = 0x20;
        assert!(!connects(&w, &db, 2, 2, 2, false, 0, Some(false)));
        assert!(connects(&w, &db, 2, 2, 2, false, 0, Some(true)));
        w.tiles[12].foreground = 18;
        w.tiles[12].flags = 0x800;
        assert!(connects(&w, &db, 2, 2, 2, false, 0, None));
        w.tiles[12].foreground = 19;
        assert!(!connects(&w, &db, 2, 2, 2, false, 0, None));
    }
}
