//! Fish swimming in Fish Tank Ports and Fishgotchi tanks.
//! FishList and Fish (5.43 `140e73ee0`-`140e75b80`; 5.63 AddFish `140836350`, CanBeHere
//! `140836530`, FullReset `140836950`, Render `140836dc0`, ResetTank `140837870`, Update
//! `140837b20`, list Update `140837ee0`). Constants below are from the 5.63 disassembly.
use crate::{
    assets::TextureData,
    avatar::Camera,
    emotes::Rand,
    items::ItemDatabase,
    render::{Canvas, Rect, WHITE},
    world::{Tile, TileExtra, World},
};
use std::{
    collections::HashMap,
    time::Duration,
};

/// IsFishPort (5.63 `140668a60`).
const TANK: u16 = 3002;
const GOTCHI: u16 = 5530;
const WATER: u16 = 3004;
/// AddFish stops once the list holds this many slots, even if some are free again.
const MAX_FISH: usize = 100;
/// OnTankAdded and OnTankRemoved schedule a reset of every tank this much later.
const RESET_DELAY: f32 = 2.;
/// The original is told about tile changes; this client looks for them this often.
const SCAN_EVERY: f32 = 0.1;
const SINK: u8 = 32;
const ANIM: u8 = 4;
/// Packed colours (alpha in the low byte) of the two additive glows.
const MAX_LEVEL_GLOW: u32 = 0x73ff_4080;
const RECORD_GLOW: u32 = 0x00ff_ff80;

fn word(bytes: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(bytes.get(at..at + 4)?.try_into().ok()?))
}

/// The Fishgotchi record of extra kind 61, in wire order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Gotchi {
    weight: i32,
    sick: bool,
    dead: bool,
    fish: i32,
    starving: u32,
    level: u32,
    max_level: bool,
}

fn gotchi(tile: &Tile) -> Option<Gotchi> {
    let Some(TileExtra::Known { kind: 61, bytes }) = &tile.extra else { return None };
    // Shorter bodies belong to other items, which carry no record.
    if bytes.len() < 35 {
        return None;
    }
    Some(Gotchi {
        weight: word(bytes, 0)? as i32,
        sick: bytes[4] != 0,
        dead: bytes[5] != 0,
        fish: word(bytes, 6)? as i32,
        starving: word(bytes, 18)?,
        level: word(bytes, 22)?,
        max_level: bytes[34] != 0,
    })
}

/// Extra kind 25: flag 0x10 highlights record fish, then (item, weight) pairs. Counts beyond
/// the body and an odd last word are ignored.
fn tank_fish(tile: &Tile) -> Option<(bool, Vec<(i32, i32)>)> {
    let Some(TileExtra::Known { kind: 25, bytes }) = &tile.extra else { return None };
    let highlight = bytes.first()? & 0x10 != 0;
    let count = word(bytes, 1)? as usize;
    let fish = bytes[5..]
        .chunks_exact(8)
        .take(count / 2)
        .map(|pair| (word(pair, 0).unwrap() as i32, word(pair, 4).unwrap() as i32))
        .collect();
    Some((highlight, fish))
}

fn is_port(id: u16) -> bool {
    matches!(id, TANK | GOTCHI)
}

/// WorldTileMap::GetTileSafe.
fn tile_at(world: &World, x: i32, y: i32) -> Option<&Tile> {
    if x < 0 || y < 0 || x >= world.width as i32 || y >= world.height as i32 {
        return None;
    }
    world.tiles.get(y as usize * world.width as usize + x as usize)
}

/// WorldTileMap::FishTankSize (5.63 `1406c18e0`): the largest square of water, 3 then 2 tiles
/// wide, that contains the port, and its centre in world pixels.
fn tank_size(world: &World, x: i32, y: i32) -> Option<(i32, [f32; 2])> {
    let tile = tile_at(world, x, y)?;
    if !matches!(tile.extra, Some(TileExtra::Known { kind: 25 | 61, .. })) {
        return None;
    }
    let water = |x, y| tile_at(world, x, y).is_some_and(|t| t.background == WATER);
    for size in [3, 2] {
        for left in x - size + 1..=x {
            for top in y - size + 1..=y {
                if (left..left + size).all(|x| (top..top + size).all(|y| water(x, y))) {
                    let centre = |corner: i32| (corner * 32 + size * 16) as f32;
                    return Some((size, [centre(left), centre(top)]));
                }
            }
        }
    }
    Some((1, [(x * 32 + 16) as f32, (y * 32 + 16) as f32]))
}

/// Before FullReset's limit of 2.
fn weight_scale(weight: i32) -> f32 {
    if weight < 50 { weight as f32 / 50. + 0.1 } else { (weight - 50) as f32 / 150. + 1.1 }
}

/// FishMaxSize (5.63 `140836650`, inlined again in Render): the weight of a perfect catch.
pub(crate) fn max_size(item: i32) -> i32 {
    match item {
        3000 => 15,
        0xbd2 => 30,
        0xbd6 | 0xd82 | 0x154a => 50,
        0x15a6 | 0x15ac => 60,
        0xbde => 70,
        0xbd8 => 90,
        0xd7c | 0xd80 => 100,
        0xbda | 0xc96 | 0x15b0 => 120,
        0xc98 | 0xd6a | 0xd6c | 0xd6e | 0xd70 | 0xd7a | 0xdd8 | 0xdde | 0xe24 | 0xea2 | 0xeec | 0x13ec
        | 0x2818 => 150,
        0xbdc | 0xee6 | 0x15a2 => 160,
        0xc9a => 180,
        0x15c6 | 0x15cc => 190,
        _ => 200,
    }
}

/// TurnAngleToward_Degrees (5.63 `140d01b90`; 5.43 `1412872e0`).
fn turn_toward(angle: &mut f32, target: f32, step: f32) {
    let gap = (target - *angle).abs();
    let step = step.min(gap);
    if gap < 180. {
        *angle += if *angle < target { step } else { -step };
    } else if *angle <= target {
        *angle -= step;
        if *angle < 0. {
            *angle += 360.;
        }
    } else {
        *angle += step;
        while *angle >= 360. {
            *angle -= 360.;
        }
    }
}

#[derive(Clone, Debug, Default)]
struct Fish {
    pos: [f32; 2],
    speed: [f32; 2],
    home: [f32; 2],
    scale: f32,
    angle: f32,
    think: f32,
    active: bool,
    highlight: bool,
    sinker: bool,
    weight: i32,
    item: i32,
    /// The port this fish belongs to.
    tile: [i32; 2],
}

impl Fish {
    /// Heavier fish are slower.
    fn agility(&self) -> f32 {
        (250 - self.weight) as f32
    }

    /// Fish::Reset, which FullReset inlines in 5.63.
    fn reset(&mut self, world: &World, rand: &mut Rand) {
        if !self.active {
            return;
        }
        self.pos = self.home;
        self.angle = 0.;
        if tile_at(world, self.tile[0], self.tile[1]).is_none() {
            return;
        }
        self.scale = weight_scale(self.weight).min(2.);
        self.speed[0] = rand.float(-30., 30.) * self.agility() / 50.;
        self.speed[1] = rand.float(-10., 10.) * self.agility() / 50.;
        if self.sinker {
            self.speed[1] = 0.;
        }
        self.think = rand.float(0., 4.) * (self.weight as f32 / 20.);
        for _ in 0..100 {
            self.update(0.1, world, rand);
        }
    }

    /// Every tile the fish would cover must be water or a port.
    fn can_be_here(&self, world: &World, dx: f32, dy: f32) -> bool {
        let s = self.scale;
        let left = self.pos[0] + dx - s * 16.;
        let (top, height) = if self.sinker {
            (self.pos[1] + dy - s * 8., s * 24. + 2.)
        } else {
            (self.pos[1] + dy - s * 16., s * 32.)
        };
        let cell = |v: f32| (v / 32.) as i32;
        (cell(left)..=cell(left + s * 32.)).all(|x| {
            (cell(top)..=cell(top + height))
                .all(|y| tile_at(world, x, y).is_some_and(|t| t.background == WATER || is_port(t.foreground)))
        })
    }

    fn update(&mut self, dt: f32, world: &World, rand: &mut Rand) {
        if !self.active {
            return;
        }
        let Some(tile) = tile_at(world, self.tile[0], self.tile[1]) else { return };
        self.think -= dt;
        if gotchi(tile).is_some_and(|g| g.dead) {
            // A dead fish drifts to the surface without turning.
            self.sinker = false;
            let target = rand.float(-10., 0.) * self.agility() / 50.;
            if self.can_be_here(world, 0., self.speed[1] * dt) {
                self.speed[1] += (target - self.speed[1]) * 0.05;
                self.pos[1] += self.speed[1] * dt;
            } else {
                // The original draws a number here and drops it.
                rand.float(0., 10.);
            }
            return;
        }
        if self.think <= 0. {
            self.think += rand.float(0., 3.) * ((self.weight + 50) as f32 / 50.);
            self.speed[0] = rand.float(-30., 30.) * self.agility() / 50.;
            if !self.sinker {
                self.speed[1] = rand.float(-10., 10.) * self.agility() / 50.;
            } else if rand.int(0, 100) < 50 {
                self.speed[1] = rand.float(-10., 0.) * self.weight as f32 / 50.;
            }
        }
        if self.can_be_here(world, self.speed[0] * dt, 0.) {
            self.pos[0] += self.speed[0] * dt;
        } else {
            let away = rand.float(0., 30.) * self.agility() / 50.;
            self.speed[0] = if self.speed[0] > 0. { -away } else { away };
        }
        if self.sinker {
            self.speed[1] += dt * 8.;
            if self.can_be_here(world, 0., self.speed[1] * dt) {
                self.pos[1] += self.speed[1] * dt;
            } else if self.speed[1] > 0. {
                self.speed[1] = 0.;
            }
        } else if self.can_be_here(world, 0., self.speed[1] * dt) {
            self.pos[1] += self.speed[1] * dt;
        } else {
            let away = rand.float(0., 10.) * self.agility() / 50.;
            self.speed[1] = if self.speed[1] > 0. { -away } else { away };
        }
        let target = match self.speed[1] {
            _ if self.sinker => 0.,
            up if up < 0. => up + 360.,
            down => down,
        };
        turn_toward(&mut self.angle, target, self.speed[0].hypot(self.speed[1]) * dt);
    }
}

/// What was last seen of a port, to notice the updates the original is told about.
#[derive(Clone, Debug, PartialEq)]
struct Port {
    received_at: Duration,
    /// Body of a kind 25 extra.
    tank: Option<Vec<u8>>,
    has_fish: bool,
    level: Option<u32>,
}

impl Port {
    fn of(tile: &Tile) -> Self {
        let gotchi = gotchi(tile);
        Self {
            received_at: tile.received_at,
            tank: match &tile.extra {
                Some(TileExtra::Known { kind: 25, bytes }) => Some(bytes.clone()),
                _ => None,
            },
            has_fish: gotchi.is_some_and(|g| g.fish > 0),
            level: gotchi.map(|g| g.level),
        }
    }
}

/// FishList, with the change detection its hooks replace in the original.
#[derive(Clone, Debug, Default)]
pub struct FishTanks {
    fish: Vec<Fish>,
    rand: Rand,
    /// m_resetAllFishAtThisTime, as the seconds left.
    reset_in: Option<f32>,
    scan_in: f32,
    /// World name and size, then its water and ports as last seen.
    world: Option<(Vec<u8>, [u32; 2])>,
    seen: Vec<(bool, u16)>,
    ports: HashMap<usize, Port>,
    level_ups: Vec<[f32; 2]>,
}

fn look(tile: &Tile) -> (bool, u16) {
    (tile.background == WATER, if is_port(tile.foreground) { tile.foreground } else { 0 })
}

impl FishTanks {
    /// OnWorldExit. The next `advance` then loads whatever world it is given.
    pub fn clear(&mut self) {
        *self = Self { rand: self.rand.clone(), ..Self::default() };
    }

    /// FishList::Update, after looking for tank changes.
    pub fn advance(&mut self, dt: f32, world: &World, db: &ItemDatabase) {
        let same = self.world.as_ref().is_some_and(|(name, size)| {
            *name == world.name && *size == [world.width, world.height]
        });
        self.scan_in -= dt;
        if !same || self.seen.len() != world.tiles.len() {
            self.load(world, db);
        } else if self.scan_in <= 0. {
            self.scan_in = SCAN_EVERY;
            self.scan(world, db);
        }
        if let Some(left) = &mut self.reset_in {
            *left -= dt;
            if *left <= 0. {
                self.reset_in = None;
                self.reset_all(world, db);
            }
        }
        for fish in &mut self.fish {
            fish.update(dt, world, &mut self.rand);
        }
    }

    /// Where a Fishgotchi just gained a level: the original shows particle effect 0x2e there.
    pub fn take_level_ups(&mut self) -> Vec<[f32; 2]> {
        std::mem::take(&mut self.level_ups)
    }

    /// OnWorldLoaded.
    fn load(&mut self, world: &World, db: &ItemDatabase) {
        self.clear();
        self.world = Some((world.name.clone(), [world.width, world.height]));
        self.scan_in = SCAN_EVERY;
        self.seen = world.tiles.iter().map(look).collect();
        self.ports = world
            .tiles
            .iter()
            .enumerate()
            .filter(|(_, tile)| is_port(tile.foreground))
            .map(|(i, tile)| (i, Port::of(tile)))
            .collect();
        self.reset_all(world, db);
    }

    /// Fish tanks first, then Fishgotchi tanks.
    fn reset_all(&mut self, world: &World, db: &ItemDatabase) {
        for port in [TANK, GOTCHI] {
            for (i, tile) in world.tiles.iter().enumerate().filter(|(_, tile)| tile.foreground == port) {
                let filled = match &tile.extra {
                    Some(TileExtra::Known { kind, .. }) => *kind == if port == TANK { 25 } else { 61 },
                    _ => false,
                };
                if filled {
                    self.reset_tank(world, db, i);
                }
            }
        }
    }

    /// OnTankAdded and OnTankRemoved (from placing and breaking tiles), and the resets that
    /// HandlePacketTileUpdate does after a tile's extra data changes.
    fn scan(&mut self, world: &World, db: &ItemDatabase) {
        for (i, tile) in world.tiles.iter().enumerate() {
            let (was, now) = (self.seen[i], look(tile));
            if was != now {
                self.seen[i] = now;
                let removed = was.0 && !now.0 || was.1 != 0 && was.1 != now.1;
                let added = now.0 && !was.0 || now.1 != 0 && was.1 != now.1;
                if removed {
                    self.reset_tank(world, db, i);
                    self.reset_in = Some(RESET_DELAY);
                }
                if added {
                    if matches!(tile.extra, Some(TileExtra::Known { kind: 25, .. })) {
                        self.reset_tank(world, db, i);
                    } else if now.0 {
                        self.reset_in = Some(RESET_DELAY);
                    }
                }
            }
            if now.1 == 0 {
                if was.1 != 0 {
                    self.ports.remove(&i);
                }
                continue;
            }
            let port = Port::of(tile);
            let old = self.ports.get(&i);
            if old == Some(&port) {
                continue;
            }
            let known = old.is_some();
            let (has_fish, level) = old.map_or((false, None), |old| (old.has_fish, old.level));
            if now.1 == TANK || port.has_fish != has_fish {
                self.reset_tank(world, db, i);
            }
            // The first body of a new Fishgotchi tank is not a level gained.
            if known && port.level != level && port.level != Some(0) {
                let home = [i as i32 % world.width as i32, i as i32 / world.width as i32];
                if let Some(fish) = self.fish.iter_mut().find(|f| f.active && f.tile == home) {
                    fish.reset(world, &mut self.rand);
                    self.level_ups.push(fish.pos);
                }
            }
            self.ports.insert(i, port);
        }
    }

    /// ResetTank: retires this tile's fish and adds the ones its extra lists.
    fn reset_tank(&mut self, world: &World, db: &ItemDatabase, index: usize) {
        let home = [index as i32 % world.width as i32, index as i32 / world.width as i32];
        for fish in self.fish.iter_mut().filter(|f| f.tile == home) {
            fish.active = false;
        }
        let tile = &world.tiles[index];
        let Some((size, centre)) = tank_size(world, home[0], home[1]) else { return };
        if tile.foreground == TANK {
            let Some((highlight, list)) = tank_fish(tile) else { return };
            for (item, weight) in list {
                // Fish too large for the tank stay hidden.
                if weight_scale(weight) < size as f32 {
                    self.add_fish(world, db, Fish { item, weight, highlight, home: centre, tile: home, ..Fish::default() });
                }
            }
        } else if tile.foreground == GOTCHI
            && let Some(g) = gotchi(tile).filter(|g| g.fish != 0)
        {
            let fish = Fish { item: g.fish, weight: g.weight, home: centre, tile: home, ..Fish::default() };
            self.add_fish(world, db, fish);
        }
    }

    fn add_fish(&mut self, world: &World, db: &ItemDatabase, mut fish: Fish) {
        if self.fish.len() >= MAX_FISH {
            return;
        }
        fish.active = true;
        // Keeps a malformed weight from overflowing the speed sums; real ones stop at 200.
        fish.weight = fish.weight.clamp(-10_000, 10_000);
        fish.sinker = record(db, fish.item).is_some_and(|item| item.visual_effect == SINK);
        fish.reset(world, &mut self.rand);
        match self.fish.iter_mut().find(|f| !f.active) {
            Some(slot) => *slot = fish,
            None => self.fish.push(fish),
        }
    }

    /// Fish::Render for the first `detail * 100` fish. WorldRenderer::OnRender calls it after
    /// the weather background and before any tile.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        &self,
        c: &mut Canvas,
        textures: &HashMap<String, TextureData>,
        camera: &Camera,
        db: &ItemDatabase,
        world: &World,
        detail: f32,
        now: Duration,
    ) {
        let ms = now.as_millis() as u32;
        let shown = (detail * 100.).max(0.) as usize;
        for (i, fish) in self.fish.iter().take(shown).enumerate().filter(|(_, f)| f.active) {
            let Some(item) = record(db, fish.item) else { continue };
            let path = format!("game/{}", String::from_utf8_lossy(&item.texture));
            let Some(texture) = textures.get(&path) else { continue };
            let Some(tile) = tile_at(world, fish.tile[0], fish.tile[1]) else { continue };
            let gotchi = gotchi(tile);
            let mut cell = frame(fish, item.visual_effect, gotchi, now);
            cell += u32::from(item.texture_x);
            let src = Rect { x: cell as f32 * 32., y: f32::from(item.texture_y) * 32., w: 32., h: 32. };
            if src.x + 32. > texture.original_width as f32 || src.y + 32. > texture.original_height as f32 {
                continue;
            }
            let scale = wobble(fish, now);
            // The glows are re-rolled up to 10% larger on every frame.
            let mut rand = Rand::seeded(ms.wrapping_mul(0x9e37_79b9) ^ i as u32);
            rand.next();
            let left = fish.speed[0] < 0.;
            let angle = if left { -fish.angle } else { fish.angle };
            let centre: [f32; 2] =
                std::array::from_fn(|k| (fish.pos[k] - camera.origin[k]) * camera.zoom);
            let sprite = |c: &mut Canvas, grow: f32, tint: [u8; 4]| {
                let [w, h] = scale.map(|s| 32. * s * grow * camera.zoom);
                let dst = Rect { x: centre[0] - w * 0.5, y: centre[1] - h * 0.5, w, h };
                c.blit_rotated(texture, src, dst, tint, left, angle, centre);
            };
            let mut glow = |c: &mut Canvas, colour: u32| {
                let additive = std::mem::replace(&mut c.additive, true);
                sprite(c, 1. + rand.float(0., 0.1), crate::tile_visuals::item_color(colour));
                c.additive = additive;
            };
            if gotchi.is_some_and(|g| g.max_level) {
                glow(c, MAX_LEVEL_GLOW);
            }
            if fish.highlight && fish.weight >= max_size(fish.item) {
                glow(c, RECORD_GLOW);
            }
            sprite(c, 1., WHITE);
        }
    }
}

fn record(db: &ItemDatabase, item: i32) -> Option<&crate::items::ItemInfo> {
    db.records.get(usize::try_from(item).ok()?)
}

/// Columns to add to the item's own cell: the Fishgotchi's state, and a second swimming frame
/// for animated fish.
fn frame(fish: &Fish, effect: u8, gotchi: Option<Gotchi>, now: Duration) -> u32 {
    let state = gotchi.map_or(0, |g| match g {
        Gotchi { dead: true, .. } => 3,
        Gotchi { sick: true, .. } => 2,
        g => u32::from(g.starving > 0),
    });
    if !matches!(effect, SINK | ANIM) {
        return state;
    }
    let period = ((160. - fish.speed[0].abs()) as i32 * 3).clamp(20, 400);
    let second = crate::world_view::sin_pulse_by_ms(now, period as f32) > 0.;
    state * 2 + u32::from(second)
}

/// Fish breathe faster the faster they swim.
fn wobble(fish: &Fish, now: Duration) -> [f32; 2] {
    std::array::from_fn(|k| {
        let period = ((30. - fish.speed[k].abs()).max(0.) + [10., 5.][k]) as i32 * 100;
        (crate::world_view::sin_pulse_by_ms(now, period as f32) * 0.03 + 1.) * fish.scale
    })
}

/// Items whose sheets the fish of this world draw from.
pub fn items(world: &World) -> Vec<u16> {
    let mut ids = Vec::new();
    for tile in world.tiles.iter().filter(|tile| is_port(tile.foreground)) {
        let list = tank_fish(tile).map(|(_, list)| list).unwrap_or_default();
        let fish = list.into_iter().map(|(item, _)| item).chain(gotchi(tile).map(|g| g.fish));
        ids.extend(fish.filter_map(|id| u16::try_from(id).ok()).filter(|id| *id != 0));
    }
    ids.sort_unstable();
    ids.dedup();
    ids
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tank_body(flags: u8, fish: &[(u32, u32)]) -> TileExtra {
        let mut bytes = vec![flags];
        bytes.extend((fish.len() as u32 * 2).to_le_bytes());
        for (item, weight) in fish {
            bytes.extend(item.to_le_bytes());
            bytes.extend(weight.to_le_bytes());
        }
        TileExtra::Known { kind: 25, bytes }
    }
    fn gotchi_body(fish: u32, weight: u32, dead: bool, level: u32) -> TileExtra {
        let mut bytes = vec![0; 35];
        bytes[..4].copy_from_slice(&weight.to_le_bytes());
        bytes[5] = u8::from(dead);
        bytes[6..10].copy_from_slice(&fish.to_le_bytes());
        bytes[22..26].copy_from_slice(&level.to_le_bytes());
        TileExtra::Known { kind: 61, bytes }
    }
    /// 8x8 tiles with 3x3 water at (2,2)-(4,4) and an empty port in its middle.
    const PORT: usize = 3 * 8 + 3;
    fn scene() -> (World, ItemDatabase) {
        let (mut world, mut db, _) = crate::avatar::tests::scene();
        for y in 2..5 {
            for x in 2..5 {
                world.tiles[y * 8 + x].background = WATER;
            }
        }
        for tile in &mut world.tiles {
            tile.foreground = 0;
        }
        world.tiles[PORT].foreground = TANK;
        world.tiles[PORT].extra = Some(tank_body(0, &[]));
        db.records[1].visual_effect = 0;
        (world, db)
    }
    fn tanks() -> FishTanks {
        FishTanks { rand: Rand::seeded(7), ..FishTanks::default() }
    }
    fn alive(tanks: &FishTanks) -> usize {
        tanks.fish.iter().filter(|f| f.active).count()
    }

    #[test]
    fn scale_follows_weight() {
        for (weight, scale) in [(0, 0.1), (25, 0.6), (49, 1.08), (50, 1.1), (185, 2.0), (200, 2.1)] {
            assert!((weight_scale(weight) - scale).abs() < 1e-5, "{weight}");
        }
    }

    #[test]
    fn record_sizes_match_563() {
        for (item, size) in [
            (3000, 15), (0xbd2, 30), (0xbd6, 50), (0xbd8, 90), (0xbda, 120), (0xbdc, 160), (0xbde, 70),
            (0xc96, 120), (0xc98, 150), (0xc9a, 180), (0xd6a, 150), (0xd7a, 150), (0xd7c, 100), (0xd7e, 200),
            (0xd80, 100), (0xd82, 50), (0xe24, 150), (0xea2, 150), (0xee6, 160), (0xeec, 150), (0x13ec, 150),
            (0x1548, 200), (0x154a, 50), (0x15a2, 160), (0x15a6, 60), (0x15ac, 60), (0x15b0, 120),
            (0x15c6, 190), (0x15cc, 190), (0x210c, 200), (0x2818, 150), (1, 200),
        ] {
            assert_eq!(max_size(item), size, "{item:#x}");
        }
    }

    #[test]
    fn tank_size_takes_the_largest_water_square_around_the_port() {
        let (mut world, _) = scene();
        assert_eq!(tank_size(&world, 3, 3), Some((3, [112., 112.])));
        world.tiles[4 * 8 + 4].background = 0;
        assert_eq!(tank_size(&world, 3, 3), Some((2, [96., 96.])));
        for tile in &mut world.tiles {
            tile.background = 0;
        }
        assert_eq!(tank_size(&world, 3, 3), Some((1, [112., 112.])));
        world.tiles[PORT].extra = None;
        assert_eq!(tank_size(&world, 3, 3), None);
        assert_eq!(tank_size(&world, -1, 3), None);
    }

    #[test]
    fn swimming_fish_stay_in_the_water() {
        let (mut world, db) = scene();
        world.tiles[PORT].extra = Some(tank_body(0, &[(1, 5), (1, 60), (1, 150)]));
        let mut tanks = tanks();
        tanks.advance(0., &world, &db);
        assert_eq!(alive(&tanks), 3);
        let start: Vec<_> = tanks.fish.iter().map(|f| f.pos).collect();
        for _ in 0..3000 {
            tanks.advance(1. / 60., &world, &db);
            for fish in &tanks.fish {
                assert!(fish.can_be_here(&world, 0., 0.), "{fish:?}");
                assert!((0. ..=360.).contains(&fish.angle), "{fish:?}");
            }
        }
        assert!(tanks.fish.iter().zip(start).any(|(f, start)| f.pos != start));
    }

    #[test]
    fn sinkers_settle_on_the_floor() {
        let (mut world, mut db) = scene();
        db.records[1].visual_effect = SINK;
        world.tiles[PORT].extra = Some(tank_body(0, &[(1, 5)]));
        let mut tanks = tanks();
        tanks.advance(0., &world, &db);
        let mut lowest = 0f32;
        for _ in 0..6000 {
            tanks.advance(1. / 60., &world, &db);
            let fish = &tanks.fish[0];
            assert!(fish.sinker && fish.angle == 0. && fish.can_be_here(&world, 0., 0.));
            lowest = lowest.max(fish.pos[1]);
        }
        // The body reaches 16 * scale + 2 px below its position; the floor is at y 160.
        let floor = 160. - (tanks.fish[0].scale * 16. + 2.);
        assert!((floor - 1. ..=floor).contains(&lowest), "{lowest} {floor}");
    }

    #[test]
    fn oversized_fish_stay_hidden_and_the_list_is_capped() {
        let (mut world, db) = scene();
        for tile in &mut world.tiles {
            tile.background = 0;
        }
        // A lone port holds scales below 1: weight 44 is 0.98, weight 45 is 1.0.
        world.tiles[PORT].extra = Some(tank_body(0, &[(1, 44), (1, 45), (1, 200)]));
        let mut small = tanks();
        small.advance(0., &world, &db);
        assert_eq!(small.fish.iter().map(|f| f.weight).collect::<Vec<_>>(), [44]);
        world.tiles[PORT].extra = Some(tank_body(0, &[(1, 1); 130]));
        let mut full = tanks();
        full.advance(0., &world, &db);
        assert_eq!(full.fish.len(), MAX_FISH);
    }

    #[test]
    fn a_tank_update_replaces_only_its_own_fish() {
        let (mut world, db) = scene();
        world.tiles[PORT].extra = Some(tank_body(0, &[(1, 5), (1, 6)]));
        world.tiles[0].foreground = TANK;
        world.tiles[0].extra = Some(tank_body(0, &[(1, 9)]));
        let mut tanks = tanks();
        tanks.advance(0., &world, &db);
        assert_eq!(alive(&tanks), 3);
        world.tiles[PORT].extra = Some(tank_body(0x10, &[(1, 7)]));
        tanks.advance(0.11, &world, &db);
        let mut left: Vec<_> =
            tanks.fish.iter().filter(|f| f.active).map(|f| (f.weight, f.highlight)).collect();
        left.sort();
        assert_eq!(left, [(7, true), (9, false)]);
        assert_eq!(tanks.reset_in, None);
    }

    #[test]
    fn water_changes_reset_every_tank_after_two_seconds() {
        let (mut world, db) = scene();
        for tile in &mut world.tiles {
            tile.background = 0;
        }
        world.tiles[PORT].extra = Some(tank_body(0, &[(1, 60)]));
        let mut tanks = tanks();
        tanks.advance(0., &world, &db);
        assert_eq!(alive(&tanks), 0);
        for (x, y) in [(3, 2), (4, 2), (4, 3)] {
            world.tiles[y * 8 + x].background = WATER;
        }
        // The port's own water resets it at once; it is still a one-tile tank without this one.
        tanks.advance(0.11, &world, &db);
        world.tiles[PORT].background = WATER;
        for _ in 0..19 {
            tanks.advance(0.11, &world, &db);
        }
        assert_eq!(alive(&tanks), 1);
        // Removing water waits too, and by then the fish no longer fits.
        world.tiles[2 * 8 + 4].background = 0;
        tanks.advance(0.11, &world, &db);
        assert_eq!(alive(&tanks), 1);
        for _ in 0..19 {
            tanks.advance(0.11, &world, &db);
        }
        assert_eq!(alive(&tanks), 0);
    }

    #[test]
    fn removing_a_port_or_changing_world_clears_its_fish() {
        let (mut world, db) = scene();
        world.tiles[PORT].extra = Some(tank_body(0, &[(1, 5)]));
        let mut tanks = tanks();
        tanks.advance(0., &world, &db);
        world.tiles[PORT].foreground = 0;
        world.tiles[PORT].extra = None;
        tanks.advance(0.11, &world, &db);
        assert_eq!(alive(&tanks), 0);
        assert!(tanks.reset_in.is_some() && tanks.ports.is_empty());
        world.name = b"OTHER".to_vec();
        world.tiles[PORT].foreground = TANK;
        world.tiles[PORT].extra = Some(tank_body(0, &[(1, 5)]));
        tanks.advance(0., &world, &db);
        assert_eq!((alive(&tanks), tanks.reset_in), (1, None));
    }

    #[test]
    fn a_fishgotchi_keeps_its_fish_until_it_dies_or_levels() {
        let (mut world, db) = scene();
        world.tiles[PORT].foreground = GOTCHI;
        // Fishgotchi ignore the size limit.
        world.tiles[PORT].extra = Some(gotchi_body(1, 20, false, 1));
        let mut tanks = tanks();
        tanks.advance(0., &world, &db);
        assert_eq!(alive(&tanks), 1);
        world.tiles[PORT].extra = Some(gotchi_body(1, 20, false, 2));
        tanks.advance(0.11, &world, &db);
        assert_eq!(tanks.take_level_ups().len(), 1);
        assert!(tanks.take_level_ups().is_empty());
        world.tiles[PORT].extra = Some(gotchi_body(1, 20, true, 2));
        let angle = tanks.fish[0].angle;
        for _ in 0..3000 {
            tanks.advance(1. / 60., &world, &db);
        }
        // Dead fish rise to the surface (y 64) and never turn again.
        let fish = &tanks.fish[0];
        assert!(fish.pos[1] - fish.scale * 16. < 66., "{fish:?}");
        assert_eq!(fish.angle, angle);
        assert_eq!(frame(fish, 0, gotchi(&world.tiles[PORT]), Duration::ZERO), 3);
        assert_eq!(frame(fish, SINK, gotchi(&world.tiles[PORT]), Duration::ZERO), 6);
        world.tiles[PORT].extra = Some(gotchi_body(0, 20, false, 2));
        tanks.advance(0.11, &world, &db);
        assert_eq!(alive(&tanks), 0);
    }

    #[test]
    fn malformed_extras_add_nothing() {
        let (mut world, db) = scene();
        let known = |kind, bytes: &[u8]| Some(TileExtra::Known { kind, bytes: bytes.to_vec() });
        for extra in [
            None,
            known(25, &[]),
            known(25, &[0, 4, 0, 0]),
            // Count without items, and a huge count with half a pair.
            known(25, &[0, 2, 0, 0, 0]),
            known(25, &[0, 255, 255, 255, 255, 1, 0, 0, 0]),
            known(61, &[1; 34]),
        ] {
            for port in [TANK, GOTCHI] {
                world.tiles[PORT].foreground = port;
                world.tiles[PORT].extra = extra.clone();
                let mut tanks = tanks();
                tanks.advance(0.1, &world, &db);
                assert_eq!(alive(&tanks), 0, "{extra:?}");
                assert!(items(&world).is_empty());
            }
        }
        // Fish the database does not know are kept but not drawn.
        world.tiles[PORT].foreground = TANK;
        world.tiles[PORT].extra = Some(tank_body(0, &[(9999, 5), (u32::MAX, 5)]));
        let mut tanks = tanks();
        tanks.advance(0.1, &world, &db);
        let camera = Camera { origin: [0.; 2], zoom: 1. };
        let mut canvas = Canvas::new(8, 8);
        tanks.draw(&mut canvas, &HashMap::new(), &camera, &db, &world, 1., Duration::ZERO);
        assert_eq!(items(&world), [9999]);
    }

    #[test]
    fn turning_takes_the_short_way() {
        for (angle, target, step, want) in
            [(10., 20., 4., 14.), (10., 350., 4., 6.), (2., 350., 4., 358.), (358., 5., 4., 2.), (10., 12., 9., 12.)]
        {
            let mut turned = angle;
            turn_toward(&mut turned, target, step);
            assert_eq!(turned, want, "{angle} to {target}");
        }
    }
}
