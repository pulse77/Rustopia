// SPDX-License-Identifier: MIT
//! Dark caves: how dark every tile with a darkened background is, what lights it up, and the
//! black (or night vision) squares drawn over the world.
//!
//! WorldRenderer::HandleLighting (5.63 `14046c350`) fades each tile towards its neighbours ten
//! times a second, the light blocks brighten what they can see (DrawTiles, `1404686be`), and
//! DrawWater (`14046a8c6`) draws the result.
use crate::avatar::{Camera, Player};
use crate::inventory::Inventory;
use crate::items::ItemDatabase;
use crate::render::{Canvas, Rect};
use crate::world::{World, is_darkened};
use std::ops::Range;

const TILE: f32 = 32.;
/// Seconds between two lighting steps (WorldRenderer::OnUpdate `14046f39f`).
const STEP: f32 = 0.1;
/// Tiles at least this dark that no longer change are not drawn at all (`14045dbb4`).
const PITCH_BLACK: f32 = 0.99999;
/// Squares fainter than this are skipped (`14046a968`).
const MIN_ALPHA: i32 = 11;
/// The night vision tint of items without a `NightVisionColour` (`0x32963200`).
const NIGHT_VISION: [u8; 3] = [50, 150, 50];
const BRAZIER: u16 = 4704;
const KOI_LANTERN_KITE: u16 = 13834;
/// Pets that light the world from where they are: Pet Alebrije, Aurora and Igniculus, The
/// Enfield, Bullfrog, Discoball Companion and Lantern's ChronoReaper (`IsPetWithLight`).
const GLOWING_PETS: [u16; 6] = [11874, 13220, 14266, 14292, 15278, 15518];
/// (clothing slot, item, extra tiles) of PlayerSightRange (`140472e40`).
const SIGHT: [(usize, u16, i32); 17] = [
    (5, 3792, 3),
    (0, 3574, 3),
    (5, 214, 2),
    (5, 3680, 2),
    (3, 3696, 3),
    (3, 6376, 3),
    (0, 4820, 3),
    (0, 6782, 3),
    (3, 8812, 3),
    (5, 9356, 3),
    (0, 9364, 3),
    (0, 10206, 3),
    (8, 10246, 5),
    (5, 10278, 3),
    (5, 11874, 3),
    (0, 14266, 3),
    (8, 13220, 3),
];

/// What one frame of lighting reads.
pub struct Input<'a> {
    pub dt: f32,
    /// The graphics detail setting; light blocks need more than 0.3.
    pub detail: f32,
    pub ms: u64,
    pub world: &'a World,
    pub db: &'a ItemDatabase,
    pub player: Option<&'a Player>,
    pub inventory: &'a Inventory,
    pub camera: Camera,
    pub size: [f32; 2],
}

#[derive(Default)]
pub struct Darkness {
    world: Option<(Vec<u8>, [u32; 2])>,
    /// Drawn darkness and the one that replaces it after this frame, 0 to 1 (tile +0xa4, +0xa8).
    now: Vec<f32>,
    next: Vec<f32>,
    /// Tile +0xac: too dark to draw anything but the black square.
    hidden: Vec<bool>,
    /// The foreground and background each value belongs to.
    seen: Vec<[u16; 2]>,
    dark: Vec<usize>,
    timer: f32,
    blended: bool,
    night_vision: Option<[u8; 3]>,
    /// The lights the worn items carry, reread when the clothes change.
    worn: ([u16; 9], i32),
}

fn distance(a: [f32; 2], b: [f32; 2]) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}
fn corner(world: &World, index: usize) -> [f32; 2] {
    let w = world.width as usize;
    [(index % w) as f32 * TILE, (index / w) as f32 * TILE]
}
fn tile_at(world: &World, p: [f32; 2]) -> Option<usize> {
    let [x, y] = p.map(|v| (v / TILE).floor());
    (x >= 0. && y >= 0. && x < world.width as f32 && y < world.height as f32)
        .then(|| y as usize * world.width as usize + x as usize)
}

/// Tile::IsCollidable (5.63 `140699970`) as LOSRay asks it: for nobody in particular, with
/// platforms open.
pub(crate) fn blocks_light(world: &World, db: &ItemDatabase, index: usize) -> bool {
    let kind = db.records.get(world.tiles[index].foreground as usize).map_or(0, |i| i.collision_type);
    !matches!(kind, 0 | 2 | 5 | 7) && world.solid_for(index, kind, Some(0)).unwrap_or(true)
}

/// WorldRenderer::LOSRay (5.63 `14046cb70`): a sample every 16 pixels. The tile the ray starts
/// in never blocks it.
fn ray(world: &World, db: &ItemDatabase, from: [f32; 2], to: [f32; 2]) -> bool {
    let steps = (distance(from, to) * 0.0625) as i32;
    let mut last = tile_at(world, from);
    let mut at = from;
    for _ in 0..steps {
        let tile = tile_at(world, at);
        let Some(index) = tile else { return false };
        if tile != last && blocks_light(world, db, index) {
            return false;
        }
        last = tile;
        at = [0, 1].map(|i| at[i] + (to[i] - from[i]) / steps as f32);
    }
    true
}

/// Whether any corner of the box sees the same corner of the tile at `to`
/// (InLineOfSight `14046c6b0`, and the light blocks' copy at `14046887a`).
fn sees(world: &World, db: &ItemDatabase, from: [f32; 2], extent: [f32; 2], to: [f32; 2]) -> bool {
    let from = from.map(|v| v + 1.);
    [[0., 0.], [1., 0.], [1., 1.], [0., 1.]].iter().any(|c| {
        let start = [0, 1].map(|i| from[i] + c[i] * extent[i]);
        let end = [0, 1].map(|i| to[i] + c[i] * TILE);
        ray(world, db, start, end)
    })
}

/// A foreground that gives light: effects 34, 45 and, while switched on, 35, two blocks by ID and
/// the lit brazier.
fn is_light(world: &World, db: &ItemDatabase, index: usize) -> bool {
    let tile = &world.tiles[index];
    match tile.foreground {
        2978 | 9268 => true,
        BRAZIER if world.adventure.brazier => true,
        id => db.records.get(id as usize).is_some_and(|item| match item.visual_effect {
            34 | 45 => true,
            35 => tile.flags & 0x40 != 0,
            _ => false,
        }),
    }
}

/// KoiKiteLanternRenderObject::IsPetWithLight (5.63 `1401fa270`). Transformed avatars and
/// closed capes, which also put it out, are not checked.
fn koi_lantern_lit(player: &Player) -> bool {
    !player.invisible && player.state[0] & 0xc == 0 && player.clothing[1] != 10048
}

/// GetPlayerLightPosition (5.63 `1403bb980`).
fn light_position(player: &Player) -> [f32; 2] {
    let pet = player.pet.item;
    if GLOWING_PETS.contains(&pet) || pet == KOI_LANTERN_KITE && koi_lantern_lit(player) {
        player.pet.pos
    } else {
        player.position
    }
}

/// PlayerItems::NightVisionOn (5.63 `140686c00`).
fn night_vision(player: &Player, world: &World, inventory: &Inventory) -> bool {
    let has_key = || inventory.stacks.get(&3306).is_some_and(|s| s.amount > 0);
    let has_lock = || world.world_lock.is_some_and(|i| world.can_edit(i, player.user_id).unwrap_or(false));
    player.wardrobe.any("IsNightVision")
        || player.clothing[8] == 11558
        || player.clothing[4] == 3576 && (has_key() || has_lock())
}

/// PlayerSightRange (5.63 `140472e40`) in pixels. `extra` is ExtraSightRange.
fn sight_range(clothing: &[u16; 9], extra: i32, koi: bool, night_vision: bool) -> f32 {
    let base = if clothing[5] == 3578 { 5 } else { 1 };
    let worn: i32 = SIGHT.iter().filter(|s| clothing[s.0] == s.1).map(|s| s.2).sum();
    let koi = if koi && clothing[5] == KOI_LANTERN_KITE { 3 } else { 0 };
    let tiles = match clothing[5] {
        8962 => 10,
        _ if night_vision => 6,
        _ => (base + worn + koi + extra).min(6),
    };
    tiles as f32 * TILE
}

/// Light takes a fifth off the darkness each step, down to `floor`.
fn brighten(next: &mut f32, floor: f32) {
    if floor < *next {
        *next = (*next - 0.2).max(floor);
    }
}

impl Darkness {
    /// Steps the lighting once per presented frame, before the world is drawn.
    pub fn advance(&mut self, input: &Input) {
        let world = input.world;
        self.follow(world, input.db);
        // Tiles outside the view keep their value, as nothing draws them.
        let [columns, rows] = visible(world, input);
        self.dark.clear();
        for y in rows.clone() {
            for x in columns.clone() {
                let index = y * world.width as usize + x;
                self.track(world, input.db, index);
                if is_darkened(input.db, world.tiles[index].background) {
                    self.dark.push(index);
                    // DrawWater `14046aad8` ends the previous frame with this.
                    self.now[index] = self.next[index];
                } else {
                    self.next[index] = 0.;
                    self.hidden[index] = false;
                }
            }
        }
        if self.timer < 0. && self.blended {
            self.timer += STEP;
            self.blended = false;
        }
        if !self.blended {
            self.timer -= input.dt;
        }
        self.night_vision = input
            .player
            .filter(|p| !self.dark.is_empty() && night_vision(p, world, input.inventory))
            .map(|p| p.wardrobe.text("NightVisionColour").and_then(colour).unwrap_or(NIGHT_VISION));
        let step = self.timer < 0.;
        if let Some(player) = input.player.filter(|_| step && !self.dark.is_empty()) {
            self.blend(input, player);
        }
        for &index in &self.dark {
            self.hidden[index] = self.now[index] == self.next[index] && self.next[index] >= PITCH_BLACK;
        }
        if step && input.detail > 0.3 && !self.dark.is_empty() {
            let flags = input.player.map_or([0; 2], |p| p.extra.challenge_flags);
            for y in rows {
                for x in columns.clone() {
                    let index = y * world.width as usize + x;
                    // NetAvatar::ThisTileShouldSparkle: the race's start and end flags.
                    if is_light(world, input.db, index) || index > 0 && flags.contains(&(index as i32)) {
                        self.shine(input, index);
                    }
                }
            }
        }
    }

    /// Starts over in another world: 5.63 `1406c4020` loads dark tiles fully dark.
    fn follow(&mut self, world: &World, db: &ItemDatabase) {
        let same = self
            .world
            .as_ref()
            .is_some_and(|(name, size)| *name == world.name && *size == [world.width, world.height]);
        if same && self.seen.len() == world.tiles.len() {
            return;
        }
        self.world = Some((world.name.clone(), [world.width, world.height]));
        self.seen = world.tiles.iter().map(|t| [t.foreground, t.background]).collect();
        self.now = world.tiles.iter().map(|t| if t.darkened(db) { 1. } else { 0. }).collect();
        self.next = self.now.clone();
        self.hidden = vec![false; world.tiles.len()];
    }

    /// Tile::Set (read in 5.43 only): a new block starts the tile dark or lit by itself.
    fn track(&mut self, world: &World, db: &ItemDatabase, index: usize) {
        let tile = &world.tiles[index];
        let ids = [tile.foreground, tile.background];
        let changed = [0, 1].into_iter().find(|&i| ids[i] != self.seen[index][i]);
        if let Some(i) = changed {
            self.seen[index] = ids;
            self.next[index] = if is_darkened(db, ids[i]) { 1. } else { 0. };
            self.now[index] = self.next[index];
        }
    }

    /// HandleLighting (5.63 `14046c350`) for every visible dark tile.
    fn blend(&mut self, input: &Input, player: &Player) {
        let (world, db) = (input.world, input.db);
        if self.worn.0 != player.clothing {
            let light = |&id: &u16| db.records.get(id as usize).map_or(0, |i| i.modern_fields().lightsource_range);
            self.worn = (player.clothing, player.clothing.iter().filter(|&&id| id != 0).map(light).sum());
        }
        let sight = sight_range(&player.clothing, self.worn.1, koi_lantern_lit(player), self.night_vision.is_some());
        let light = light_position(player);
        let extent = player.size.map(|v| v - 2.);
        let moderator = (player.extra.is_mod || player.extra.is_super_mod) && player.state[0] & 1 != 0;
        let (w, h) = (world.width as usize, world.height as usize);
        for &index in &self.dark {
            let (x, y) = (index % w, index / w);
            let around = [
                (x > 0).then(|| index - 1),
                (x + 1 < w).then(|| index + 1),
                (y > 0).then(|| index - w),
                (y + 1 < h).then(|| index + w),
            ];
            let mut sum = 2. * self.now[index];
            let mut count = 2.;
            for near in around.into_iter().flatten() {
                if is_darkened(db, world.tiles[near].background) {
                    sum += self.now[near];
                    count += 1.;
                }
            }
            let mut next = sum / count + 0.1;
            if is_light(world, db, index) {
                next = 0.;
            }
            let to = corner(world, index);
            let away = distance(light, to);
            if away <= sight && sees(world, db, light, extent, to) {
                brighten(&mut next, ((away / sight - 0.75) / 0.75).max(0.));
            }
            if self.night_vision.is_some() {
                next = next.min(0.5);
            }
            if moderator {
                next -= 0.3;
            }
            self.next[index] = next.clamp(0., 1.);
        }
        self.blended = true;
    }

    /// A light block brightens the dark tiles it sees, in a slowly pulsing circle of about
    /// four tiles (DrawTiles, 5.63 `140468799`).
    fn shine(&mut self, input: &Input, source: usize) {
        let world = input.world;
        let from = corner(world, source);
        let phase = (from[0] + from[1]) / TILE * 100.;
        let t = (phase as u64 + input.ms) % 4000;
        let range = ((t as f32 / 4000. * std::f32::consts::TAU).sin() * 0.25 + 1.) * 128.;
        for &index in self.dark.iter().filter(|&&i| i != source) {
            let to = corner(world, index);
            let away = distance(from, to);
            // The rays only matter while the tile is darker than this light would make it.
            if away <= range && away / range < self.next[index] && sees(world, input.db, from, [30.; 2], to) {
                brighten(&mut self.next[index], away / range);
            }
        }
    }

    /// A Phoenix Crown's fire lights the dark tile it is in and the eight around it, for a
    /// moment (`AvatarRenderData::OnUpdate` 1403da160 at 1403dd1b0).
    pub fn flash(&mut self, world: &World, at: [f32; 2]) {
        if self.now.len() != world.tiles.len() {
            return;
        }
        let Some(middle) = tile_at(world, at).filter(|&i| self.now[i] > 0.) else { return };
        for x in [-TILE, 0., TILE] {
            for y in [-TILE, 0., TILE] {
                let Some(index) = tile_at(world, [at[0] + x, at[1] + y]) else { continue };
                if index == middle {
                    (self.now[index], self.next[index]) = (0.4, 0.65);
                } else {
                    let [now, next] = if x == 0. || y == 0. { [0.65, 0.8] } else { [0.8, 0.9] };
                    self.now[index] *= now;
                    self.next[index] *= next;
                }
                self.hidden[index] &= self.now[index] == self.next[index];
            }
        }
    }

    /// The tile is so dark that nothing on it is drawn.
    pub fn hides(&self, index: usize) -> bool {
        self.hidden.get(index).copied().unwrap_or(false)
    }

    /// The squares over the dark tiles, after water and fire (DrawWater `14046a8c6`): the first
    /// cell of the water sheet, tinted black or in the night vision colour.
    pub fn draw(&self, c: &mut Canvas, water: &crate::assets::TextureData, world: &World, camera: Camera) {
        let size = TILE * camera.zoom;
        let [r, g, b] = self.night_vision.unwrap_or([0; 3]);
        for &index in self.dark.iter().filter(|&&i| i < world.tiles.len()) {
            if let Some(alpha) = self.alpha(index) {
                let [x, y] = camera.project(corner(world, index));
                let cell = Rect { x: 0., y: 0., w: TILE, h: TILE };
                c.blit(water, cell, Rect { x, y, w: size, h: size }, [r, g, b, alpha], false);
            }
        }
    }

    fn alpha(&self, index: usize) -> Option<u8> {
        if self.now[index] <= 0. {
            return None;
        }
        if self.hidden[index] {
            return Some(255);
        }
        let alpha = (self.now[index] * 255.) as i32;
        (alpha >= MIN_ALPHA).then_some(alpha as u8)
    }
}

fn colour(text: &str) -> Option<[u8; 3]> {
    let parts: Vec<u8> = text.split(',').filter_map(|v| v.trim().parse().ok()).collect();
    parts.get(..3)?.try_into().ok()
}

/// The columns and rows `WorldRenderer::draw_with_hud` draws.
fn visible(world: &World, input: &Input) -> [Range<usize>; 2] {
    let limit = [world.width as i32, world.height as i32];
    [0, 1].map(|i| {
        let from = input.camera.origin[i];
        let to = from + input.size[i] / input.camera.zoom;
        let first = ((from / TILE).floor() as i32 - 1).clamp(0, limit[i]) as usize;
        first..((to / TILE).ceil() as i32 + 1).clamp(0, limit[i]) as usize
    })
}

#[cfg(test)]
#[path = "darkness_tests.rs"]
mod tests;
