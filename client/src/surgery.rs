// SPDX-License-Identifier: MIT
//! What the 5.63 client itself does for surgery. The operation is an ordinary server dialog;
//! the client only gives the Operating Table (14662) its two shapes and dresses the Auto
//! Surgeon Station (14666). Names from 5.43.
//!
//! Both are drawn by `GameData/TileRenderers` files. The variables those files ask for come from
//! the tile's component in 5.63 `CheckCondition` 140a952c0 (flags) and 140a959b0 (illness).
//! `Tile::IsSurgEItem` 14069a5f0, `OperatingTableIsSurgEItem` 14069b1a0 and
//! `ItemInfo::GetSurgeryItems` 140667310 have no direct caller and are not ported.
use crate::{
    assets::TextureData,
    render::{Canvas, Rect},
    world::{Tile, World},
};
use std::collections::HashMap;

pub const OPERATING_TABLE: u16 = 14662;
pub const AUTO_SURGEON: u16 = 14666;
/// Sheet and cell of the table's blanket, drawn over a sleeper.
pub const BLANKET: (&str, [u32; 2]) = ("game/tiles_page16.rttex", [17, 31]);
/// `RenderBedOverlay` starts 15 px below the tile's top and the file moves it up by 21.
pub const BLANKET_Y: f32 = -6.;

const STATION_SHEETS: &[&str] = &[
    "game/tiles_page2.rttex",
    "game/tiles_page4.rttex",
    "game/tiles_page10.rttex",
    "game/tiles_page14.rttex",
    "game/tiles_page16.rttex",
];

/// Sheets the world's stations need besides their own item sheet.
pub fn sheets(world: &World) -> &'static [&'static str] {
    if world.tiles.iter().any(|t| t.foreground == AUTO_SURGEON) { STATION_SHEETS } else { &[] }
}

/// Integer keys of the tile's component; a missing one counts as 0.
fn value(tile: &Tile, key: &str) -> i64 {
    tile.component_value().and_then(Result::ok).and_then(|c| c.get(key)?.as_i64()).unwrap_or(0)
}

/// `Tile::IsEditable` 14069a130: a table that turned into a Surg-E takes the wrench. It needs
/// its component (`Tile::IsOperatingTable` 14069a420).
pub fn table_is_surge(tile: &Tile) -> bool {
    tile.foreground == OPERATING_TABLE && value(tile, "currentState") == 1
}

/// Cells to add to the item's own frame: the bed, the waiting robot or the working robot.
pub fn cells(tile: &Tile) -> u32 {
    if tile.foreground != OPERATING_TABLE || value(tile, "currentState") == 0 {
        0
    } else if value(tile, "isInSurgery") != 0 {
        3
    } else {
        2
    }
}

/// The picture of the illness the station cures. Any other number leaves the file's state
/// machine in its first state.
fn illness(id: i64) -> (&'static str, [u32; 2]) {
    const P2: &str = STATION_SHEETS[0];
    const P10: &str = STATION_SHEETS[2];
    const P14: &str = STATION_SHEETS[3];
    const P16: &str = STATION_SHEETS[4];
    match id {
        21 => (P16, [22, 26]),
        22 => (P2, [20, 0]),
        23 => (P14, [30, 27]),
        24 => (P10, [12, 10]),
        25 => (P14, [26, 0]),
        26 => (P14, [27, 0]),
        27 => (P14, [29, 0]),
        28 => (P14, [30, 0]),
        29 => (P14, [28, 0]),
        30 => (P14, [31, 0]),
        _ => (P16, [8, 22]),
    }
}

/// One sprite of the station.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Part {
    sheet: &'static str,
    cell: [u32; 2],
    /// From the tile's middle, in world pixels.
    at: [f32; 2],
    scale: f32,
    alpha: f32,
}

fn station(tile: &Tile, ms: u32) -> Vec<Part> {
    let page = STATION_SHEETS[4];
    let whole = |cell| Part { sheet: page, cell, at: [0.; 2], scale: 1., alpha: 1. };
    let (sheet, cell) = illness(value(tile, "selectedIllness"));
    let mut parts = vec![whole([17, 28]), Part { sheet, cell, at: [1., -6.], scale: 0.275, alpha: 1. }];
    if value(tile, "wlCount") > 0 {
        parts.push(whole([18, 28]));
    }
    if value(tile, "outOfOrder") != 0 {
        // The sign fades in and out every 1.5 seconds.
        let phase = (ms % 1500) as f32 / 1500.;
        let alpha = 1. - (phase * 2. - 1.).abs();
        parts.push(Part { sheet: STATION_SHEETS[1], cell: [12, 9], at: [3., -4.], scale: 0.65, alpha });
    }
    parts
}

/// Draws a station in place of its plain sprite. Returns false for any other tile and while its
/// main sheet is missing.
pub fn draw_tile(
    c: &mut Canvas,
    textures: &HashMap<String, TextureData>,
    tile: &Tile,
    r: Rect,
    tint: [u8; 4],
    flipped: bool,
    ms: u32,
) -> bool {
    if tile.foreground != AUTO_SURGEON || !textures.contains_key(STATION_SHEETS[4]) {
        return false;
    }
    let zoom = r.w / 32.;
    for part in station(tile, ms) {
        let Some(sheet) = textures.get(part.sheet) else { continue };
        let edge = r.w * part.scale;
        let src = Rect { x: part.cell[0] as f32 * 32., y: part.cell[1] as f32 * 32., w: 32., h: 32. };
        let dst = Rect {
            x: r.x + r.w * 0.5 + part.at[0] * zoom - edge * 0.5,
            y: r.y + r.h * 0.5 + part.at[1] * zoom - edge * 0.5,
            w: edge,
            h: edge,
        };
        let mut tint = tint;
        tint[3] = (f32::from(tint[3]) * part.alpha) as u8;
        c.blit_oriented(sheet, src, dst, tint, false, flipped);
    }
    true
}

#[cfg(test)]
#[path = "surgery_tests.rs"]
mod tests;
