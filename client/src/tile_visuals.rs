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
    if !background && tile.flags & 0x40 != 0 {
        let item = &db.records[tile.foreground as usize];
        // Windows 1402bd8e4 action 27 uses ItemInfo+0x10c as milliseconds.
        // The same serialized field has other meanings for other actions.
        if item.action == 27 && item.audio_volume != 0 {
            let phase = now.as_millis() / u128::from(item.audio_volume);
            frame[0] += if phase & 1 == 0 { 2 } else { 1 };
        }
    }
    frame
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
        3 | 7 | 8 => [base[0] + variant, base[1]],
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
                        damage: Default::default()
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
