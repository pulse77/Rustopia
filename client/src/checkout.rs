// SPDX-License-Identifier: MIT
//! Outlined areas of the Vending Hub checkout counter and the Extractor Dynamo, and the
//! counter's extra tile cell. Names from 5.43 (`UpdateShowRegionInfo_*`); every rule here was
//! read again in 5.63 `140476680`, `140475e20`, `140476dc0`, `14045d2b0` and `14045d6a0`.
//! Everybody in the world sees the areas: only tile flags decide.

use crate::{
    assets::TextureData,
    avatar::Camera,
    items::{ItemDatabase, ItemInfo},
    render::{Canvas, Rect},
    world::{Tile, World},
};
use std::{collections::HashMap, ops::Range, time::Duration};

pub const COUNTER: u16 = 9270;
pub const EXTRACTOR: u16 = 6142;
/// The counters' animated outline. Extractors use the lock's.
pub const VEND_OUTLINE: &str = "game/vend_outline.rttex";

/// Extractor: its area is on the left.
const FACES_LEFT: u16 = 0x20;
/// Counter: its area is a row, otherwise a column.
const ROW: u16 = 0x40;
/// Counter: its area is shown.
const SHOWN: u16 = 0x80;
const OVERLAY: u16 = 0x200;

/// One outline cell. `side` is the sheet column: 0 right, 1 below, 2 left, 3 above.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Edge {
    pub index: usize,
    pub side: u8,
    pub counter: bool,
}

/// Which ends of its area a tile is, as (first, last).
type Ends = (bool, bool);

/// Every outline cell of the world in drawing order: extractors, counter rows, counter columns.
/// `range` is the extractor's reach in tiles (items.dat v10).
///
/// A side facing out of the world is never drawn, so the ends of a counter's row or column,
/// which spans the world, stay open. Areas that touch keep the line between them.
pub fn edges(world: &World, range: u32) -> Vec<Edge> {
    let (width, height) = (world.width as i32, world.height as i32);
    let mut dynamos = Vec::new();
    let mut rows = vec![];
    let mut columns = vec![];
    for (index, tile) in world.tiles.iter().enumerate() {
        let (x, y) = (index as i32 % width, index as i32 / width);
        match tile.foreground {
            EXTRACTOR => {
                let reach = range.min(world.width) as i32;
                let span = if tile.flags & FACES_LEFT != 0 { (x - reach, x - 1) } else { (x + 1, x + reach) };
                dynamos.push((y, span));
            }
            COUNTER if tile.flags & SHOWN != 0 => {
                let (list, at) = if tile.flags & ROW != 0 { (&mut rows, y) } else { (&mut columns, x) };
                if !list.contains(&at) {
                    list.push(at);
                }
            }
            _ => {}
        }
    }

    let mut out = Vec::new();
    let mut add = |x: i32, y: i32, sides: [bool; 4], counter: bool| {
        for (side, [dx, dy]) in [[1, 0], [0, 1], [-1, 0], [0, -1]].into_iter().enumerate() {
            let (nx, ny) = (x + dx, y + dy);
            if sides[side] && (0..width).contains(&nx) && (0..height).contains(&ny) {
                out.push(Edge { index: (y * width + x) as usize, side: side as u8, counter });
            }
        }
    };
    // Overlapping extractor areas give a tile once, with the ends of all of them.
    let mut reached: Vec<((i32, i32), Ends)> = Vec::new();
    for &(y, (from, to)) in &dynamos {
        for x in from.max(0)..=to.min(width - 1) {
            // An area of one tile only counts as its first (`140476c00`).
            let (first, last) = (x == from, x == to && x != from);
            match reached.iter_mut().find(|(at, _)| *at == (x, y)) {
                Some((_, ends)) => *ends = (ends.0 | first, ends.1 | last),
                None => reached.push(((x, y), (first, last))),
            }
        }
    }
    for ((x, y), (first, last)) in reached {
        add(x, y, [last, true, first, true], false);
    }
    for y in rows {
        for x in 0..width {
            add(x, y, [x == width - 1, true, x == 0, true], true);
        }
    }
    for x in columns {
        for y in 0..height {
            add(x, y, [true, y == height - 1, true, y == 0], true);
        }
    }
    out
}

/// Draws the areas over the given tiles: after the lock outlines, before the selected tile
/// (5.63 OnRender `14046ec8a`). Four rows of cells alternate every 200 ms.
pub fn draw(
    c: &mut Canvas,
    textures: &HashMap<String, TextureData>,
    lock: &TextureData,
    camera: &Camera,
    world: &World,
    db: &ItemDatabase,
    (columns, rows): (Range<usize>, Range<usize>),
    now: Duration,
) {
    let range = db.records.get(EXTRACTOR as usize).and_then(|item| item.extension_v10).map_or(0, |v| v[0]);
    let phase = (now.as_millis() / 200 % 4) as f32;
    let width = world.width as usize;
    let size = 32. * camera.zoom;
    for edge in edges(world, range) {
        let (column, row) = (edge.index % width, edge.index / width);
        if !columns.contains(&column) || !rows.contains(&row) {
            continue;
        }
        let (sheet, color) = if edge.counter {
            (textures.get(VEND_OUTLINE).unwrap_or(lock), 0xffff_ffff)
        } else {
            (lock, 0x00ff_ffff)
        };
        let [x, y] = camera.project([column as f32 * 32., row as f32 * 32.]);
        c.blit(
            sheet,
            Rect { x: f32::from(edge.side) * 32., y: phase * 32., w: 32., h: 32. },
            Rect { x, y, w: size, h: size },
            crate::tile_visuals::item_color(color),
            false,
        );
    }
}

/// The atlas cell drawn over a counter with tile flag 0x200 (5.63 DrawTile `14046523a`): two
/// after its catalog cell, whatever its own look is. `sheet_columns` is the atlas width in cells.
pub fn overlay_cell(tile: &Tile, item: &ItemInfo, sheet_columns: u32) -> Option<[u32; 2]> {
    (tile.foreground == COUNTER && tile.flags & OVERLAY != 0)
        .then(|| [(u32::from(item.texture_x) + 2) % sheet_columns.max(1), u32::from(item.texture_y)])
}

#[cfg(test)]
#[path = "checkout_tests.rs"]
mod tests;
