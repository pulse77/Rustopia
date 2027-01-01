// SPDX-License-Identifier: MIT
//! The grids that the local `NetAvatar::OnRender` (5.63 `140510e60`) lays over the tiles:
//! `RenderArchitectGrid` `14051d4b0` (numbers on every tile while a World Architect is on),
//! `RenderBuildGrid` `14051d960` (the tiles in reach of the held item) and `RenderMusicArchitect`
//! `14051e140` (the notes of a Composer's Cookie, `CHAR_FLAG2_SHOW_COMPOSER_GRID` in 5.43).
use crate::{
    assets::{BitmapFont, TextureData},
    avatar::{Camera, Player, Players},
    items::{ItemDatabase, ItemInfo},
    render::{Canvas, Rect, WHITE},
    world::World,
    world_view::sin_pulse_by_ms,
};
use std::{collections::HashMap, ops::Range, time::Duration};

type Textures = HashMap<String, TextureData>;

const GRID: &str = "game/tile_grid_overlay.rttex";
const PARTICLES: &str = "game/particles.rttex";
const TILES: &str = "game/tiles_page1.rttex";

const FIST: u8 = 0;
const WRENCH: u8 = 1;
const CONSUMABLE: u8 = 8;
const SEED: u8 = 19;
const CLOTHES: u8 = 20;
const ARTIFACT: u8 = 107;
const WORLD_ARCHITECT: u8 = 119;
const PLANTER: u8 = 112;
const ANCIENT_ALTAR: u16 = 0x13de;
const SHOWS_NOTES: u32 = 0x10000;
const ON: u16 = 0x40;
const STAFF: u32 = 14;
/// The colour 0x00ffffff has no red.
const CYAN: [u8; 4] = [0, 255, 255, 255];
const SHADE: [u8; 4] = [0, 0, 0, 160];

/// The held item, what a planter in the hand holds, and everything the grids are drawn with.
pub struct Grids<'a> {
    pub textures: &'a Textures,
    pub shared: &'a Textures,
    pub font: &'a BitmapFont,
    pub world: &'a World,
    pub db: &'a ItemDatabase,
    pub camera: Camera,
    pub held: u16,
    pub planter: u32,
    pub now: Duration,
}

/// `AddTilesInWorldRect` (5.63 `1406bbd00`): the tiles under the body, widened by `reach`.
pub fn tiles_around(world: &World, player: &Player, reach: f32) -> [Range<u32>; 2] {
    let size = [world.width as i32, world.height as i32];
    [0, 1].map(|i| {
        let from = ((player.position[i] - reach) / 32.) as i32;
        let to = ((player.position[i] + player.size[i] + reach - 1.) / 32.) as i32 + 1;
        from.clamp(0, size[i]) as u32..to.clamp(0, size[i]) as u32
    })
}

/// `GetBuildRange` (5.63 `14054dca0`): two blocks and what the server adds.
pub fn build_range(player: &Player) -> f32 {
    (player.extra.build_bonus + 2.) * 32.
}

/// The cell of the grid sheet on each tile in reach: 1 for a block, 3 for a background.
fn cells(world: &World, db: &ItemDatabase, player: &Player, held: u16, planter: u32) -> Vec<([u32; 2], u32)> {
    let Some(item) = db.records.get(held as usize) else { return vec![] };
    if matches!(item.action, FIST | WRENCH | CONSUMABLE | CLOTHES | ARTIFACT) {
        return vec![];
    }
    let stored = (item.action == PLANTER).then(|| db.records.get(planter as usize)).flatten();
    let either = |test: fn(&ItemInfo) -> bool| test(item) || stored.is_some_and(test);
    let background = either(|i| crate::interaction::background(i.action));
    let seed = either(|i| i.action == SEED);
    let body = tiles_around(world, player, 0.);
    let [columns, rows] = tiles_around(world, player, build_range(player));
    let mut out = vec![];
    for (x, y) in rows.flat_map(|y| columns.clone().map(move |x| (x, y))) {
        if seed && !crate::interaction::can_tree_grow_here(world, Some(db), [x as i32, y as i32]) {
            continue;
        }
        let inside = body[0].contains(&x) && body[1].contains(&y);
        if background {
            out.push(([x, y], 3));
        } else if world.tiles[(y * world.width + x) as usize].foreground == 0 && (!inside || seed) {
            out.push(([x, y], 1));
        }
    }
    out
}

/// `CalculateMusicKeyString` (5.63 `140ed5e60`): the note of a row.
fn note(row: u32) -> String {
    char::from(b'G' - (row as i32 - 2).rem_euclid(7) as u8).to_string()
}

/// How far the camera is zoomed out, from 0 at 8.8 to 1 at half the usual zoom of the screen.
fn zoomed_out(zoom: f32, screen_width: f32) -> f32 {
    let least = if screen_width > 1600. { 2. } else { 1. };
    ((8.8 - zoom) / (8.8 - least)).clamp(0., 1.)
}

/// Every how many tiles the World Architect writes a number.
fn step(out: f32) -> u32 {
    1 + u32::from(out > 0.85) + 2 * u32::from(out > 0.95)
}

impl Grids<'_> {
    fn texture(&self, name: &str) -> Option<&TextureData> {
        self.textures.get(name).or_else(|| self.shared.get(name))
    }

    fn cell(&self, c: &mut Canvas, tile: [u32; 2], cell: u32, alpha: u8) {
        let Some(texture) = self.texture(GRID) else { return };
        let [x, y] = self.camera.project(tile.map(|v| v as f32 * 32.));
        let size = 32. * self.camera.zoom;
        let from = Rect { x: cell as f32 * 32., y: 0., w: 32., h: 32. };
        c.blit(texture, from, Rect { x, y, w: size, h: size }, [255, 255, 255, alpha], false);
    }

    /// A text in the middle of a tile, with its shade one pixel off.
    fn write(&self, c: &mut Canvas, tile: [u32; 2], text: &str, scale: f32) {
        let [x, y] = self.camera.project(tile.map(|v| v as f32 * 32.));
        let half = 16. * self.camera.zoom;
        let x = x + half - self.font.text_width(text, scale) * 0.5;
        let y = y + half - self.font.text_height(text, scale) * 0.5;
        c.text(self.font, text, x + 1., y + 1., scale, SHADE, false);
        c.text(self.font, text, x, y, scale, CYAN, false);
    }

    /// Everything, in the order of the original.
    pub fn draw(&self, c: &mut Canvas, players: &Players) {
        let Some(player) = players.local() else { return };
        self.architect(c, player);
        for (tile, cell) in cells(self.world, self.db, player, self.held, self.planter) {
            self.cell(c, tile, cell, (50. + sin_pulse_by_ms(self.now, 1400.) * 20.) as u8);
        }
        self.altars(c, player);
        self.notes(c, player);
    }

    /// The numbers of all tiles in view, for who has access to the world.
    fn architect(&self, c: &mut Canvas, player: &Player) {
        let world = self.world;
        let machine = world.tiles.iter().find(|tile| {
            self.db.records.get(tile.foreground as usize).is_some_and(|i| i.action == WORLD_ARCHITECT)
        });
        if machine.is_none_or(|tile| tile.flags & ON == 0) || !crate::world_music::has_key(world, player.user_id) {
            return;
        }
        let out = zoomed_out(self.camera.zoom, c.width as f32);
        // `EnforceMinimumFontLineToScreenRatio` with 24 lines.
        let wished = (out * out * 0.25).clamp(0.1, 0.25);
        let lines = c.height as f32 / (self.font.line_height as f32 * wished);
        let size = if lines < 24. { lines / 24. } else { wished };
        let scale = (size * self.camera.zoom).min(0.25);
        let step = step(out);
        let [x0, y0] = self.camera.origin.map(|v| (v / 32.).max(0.) as u32);
        let far = self.camera.unproject([c.width as f32, c.height as f32]);
        let columns = x0..((far[0] / 32.).max(0.) as u32 + 1).min(world.width);
        for y in y0..((far[1] / 32.).max(0.) as u32 + 1).min(world.height) {
            for x in columns.clone() {
                if (x + if y & 1 != 0 { step / 2 } else { 0 }) % step == 0 {
                    self.write(c, [x, y], &(y * world.width + x).to_string(), scale);
                }
                self.cell(c, [x, y], 4, 100);
            }
        }
    }

    /// The arrow that bounces over an Ancient Altar while a wrench is held.
    fn altars(&self, c: &mut Canvas, player: &Player) {
        if self.db.records.get(self.held as usize).is_none_or(|item| item.action != WRENCH) {
            return;
        }
        let Some(texture) = self.texture(PARTICLES) else { return };
        let [columns, rows] = tiles_around(self.world, player, build_range(player));
        for (x, y) in rows.flat_map(|y| columns.clone().map(move |x| (x, y))) {
            if self.world.tiles[(y * self.world.width + x) as usize].foreground != ANCIENT_ALTAR {
                continue;
            }
            let [left, top] = self.camera.project([x as f32 * 32., y as f32 * 32.]);
            let (zoom, frame) = (self.camera.zoom, (self.now.as_millis() / 200 & 1) as f32 + 2.);
            let up = sin_pulse_by_ms(self.now, 2000.) * 6. + 24.;
            let from = Rect { x: frame * 32., y: 13. * 32., w: 32., h: 32. };
            c.blit(texture, from, Rect { x: left, y: top - up * zoom, w: 32. * zoom, h: 32. * zoom }, WHITE, false);
        }
    }

    /// The notes of the rows, while a Composer's Cookie works and something to place is held.
    fn notes(&self, c: &mut Canvas, player: &Player) {
        let silent = |item: &ItemInfo| matches!(item.action, FIST | WRENCH | CONSUMABLE | CLOTHES | ARTIFACT);
        if player.state[1] & SHOWS_NOTES == 0 || self.db.records.get(self.held as usize).is_none_or(silent) {
            return;
        }
        let zoom = self.camera.zoom;
        let middle = player.center_point().map(|v| (v / 32.).floor() as i32);
        if crate::interaction::index(self.world, middle).is_ok() {
            let top = middle[1] as u32 / STAFF * STAFF;
            let [x, y] = self.camera.project([middle[0] as f32 * 32., top as f32 * 32.]);
            c.rect(Rect { x, y, w: 32. * zoom, h: 32. * STAFF as f32 * zoom }, [255, 255, 255, 0x20]);
        }
        let [columns, rows] = tiles_around(self.world, player, build_range(player));
        for (x, y) in rows.flat_map(|y| columns.clone().map(move |x| (x, y))) {
            if let Some(texture) = self.texture(TILES) {
                let [left, top] = self.camera.project([x as f32 * 32., y as f32 * 32.]);
                let (size, edge) = (28.8 * zoom, 1.6 * zoom);
                let to = Rect { x: left + edge, y: top + edge, w: size, h: size };
                c.blit(texture, Rect { x: 672., y: 96., w: 32., h: 32. }, to, [255, 255, 255, 50], false);
            }
            self.write(c, [x, y], &note(y), zoom * 0.14);
        }
    }
}

#[cfg(test)]
#[path = "build_grids_tests.rs"]
mod tests;
