// SPDX-License-Identifier: MIT
//! Small behaviours that belong to no larger feature.
//! Addresses are in the 5.63 runtime dump. "5.43" marks what was read only there.
//!
//! - Items flying to a named part of the screen: `140569590`, `14055a930`, `14042a840`,
//!   `14042abf0`.
//! - Kraken's Block copying the data bedrock's pattern: `14069c794`, `140ed8030`.
//! - The haze of a Flaming Pepper: `1403f8eb0`.
//! - Diamond Dust on a mannequin: `1404627b3`.
//! - The picture of a glued empty tile: `140468593`, `1409d2870`.
//! - Exit World hidden in the tutorial: `14056c930`.
//! - The tutorial's inventory height: `14054d420`, `14076cb10`.
//! - What a tutorial hand points at: `140562300`, `140431e40`, `1406bfd40`, `1406bfef0`,
//!   `1406c0a00`.
//! - XML items that leave a sitting player its fist: 5.43.
use crate::{
    assets::TextureData,
    avatar::{Camera, Player},
    avatar_render::color,
    inventory::Inventory,
    items::{ItemDatabase, ItemInfo},
    network::wire::Variant,
    particles::Add,
    render::{Action, Canvas, Rect, Resources, WHITE},
    server_messages::nod,
    world::{AccessViewer, Tile, TileExtra, World},
    world_hud::Hud,
};
use std::{collections::HashMap, time::Duration};

// ---- Items flying to a part of the screen ----

/// Rewrite resource policy, not a native limit.
const MAX_FLIGHTS: usize = 256;
const GEMS: u16 = 112;
/// Flights are counted on a screen of this width.
const SCREEN: f32 = 1024.;

/// Where a named part of the screen is, in pixels. The names are the original's; only parts this
/// client draws at a known place are listed, and a flight to another name shows nothing.
pub fn element(name: &str, hud: &Hud, view: [f32; 2]) -> Option<Rect> {
    let quick = hud.quick_rects(view);
    let unit = [view[0] / 1536., view[1] / 1152.];
    match name {
        "ToolSelectMenu" => Some(Rect { w: quick[3].x + quick[3].w - quick[0].x, ..quick[0] }),
        // The handle is 51 layout pixels above the quick slots.
        "InventoryGrab" => Some(Rect {
            x: 681. * unit[0],
            y: quick[0].y - 51. * unit[1],
            w: 176. * unit[0],
            h: 38. * unit[1],
        }),
        "ConsoleGrab" => Some(Rect {
            x: 700. * unit[0],
            y: hud.console_bottom() * unit[1],
            w: 140. * unit[0],
            h: 40. * unit[1],
        }),
        _ => None,
    }
}

/// OnItemEffect mode 7: an item on its way to a part of the screen.
#[derive(Clone, Debug)]
pub struct UiFlight {
    pub item: u16,
    pub count: i32,
    name: String,
    /// The item's top left corner on a screen 1024 wide.
    pub position: [f32; 2],
    height: f32,
    velocity: [f32; 2],
    pub alpha: f32,
    acceleration: f32,
    age: f32,
}
impl UiFlight {
    /// Whether it still flies. The original counts time in steps of 20 ms.
    fn tick(&mut self, to: [f32; 2], dt: f32) -> bool {
        self.age += dt;
        if self.age > 2.5 {
            return false;
        }
        let delta = dt * 50.;
        let way = [to[0] - self.position[0], to[1] - self.position[1]];
        let length = way[0].hypot(way[1]);
        self.acceleration = (self.acceleration + 0.06 * delta).min(1.);
        if length > 0. {
            for i in 0..2 {
                self.velocity[i] += way[i] / length * self.acceleration * delta;
            }
        }
        let speed = self.velocity[0].hypot(self.velocity[1]);
        if speed > 10. {
            self.velocity = self.velocity.map(|v| v * 10. / speed);
        }
        for i in 0..2 {
            self.position[i] += self.velocity[i] * delta;
        }
        let left = (to[0] - self.position[0]).hypot(to[1] - self.position[1]);
        self.alpha = self.alpha.min(left / (SCREEN / 5.));
        left >= 5.
    }
}

#[derive(Clone, Debug, Default)]
pub struct UiFlights(Vec<UiFlight>);
impl UiFlights {
    /// `from` is a world position and `view` the camera's world rectangle; the start is taken
    /// to the screen once.
    pub fn add(&mut self, item: u16, count: i32, from: [f32; 2], name: &[u8], view: [f32; 4]) {
        let zoom = SCREEN / (view[2] - view[0]);
        if !zoom.is_finite() || zoom <= 0. || name.is_empty() || self.0.len() >= MAX_FLIGHTS {
            return;
        }
        self.0.push(UiFlight {
            item,
            count,
            name: String::from_utf8_lossy(name).into_owned(),
            position: [(from[0] - view[0]) * zoom, (from[1] - view[1]) * zoom],
            height: (view[3] - view[1]) * zoom,
            velocity: [0.; 2],
            alpha: 1.,
            acceleration: 1.,
            age: 0.,
        });
    }

    /// Moves every flight. True when gems ran out of time, which wakes the gem counter.
    pub fn update(&mut self, hud: &Hud, dt: f32) -> bool {
        if !dt.is_finite() || dt <= 0. {
            return false;
        }
        let mut wake = false;
        self.0.retain_mut(|flight| {
            let Some(part) = element(&flight.name, hud, [SCREEN, flight.height]) else {
                return false;
            };
            let flies = flight.tick([part.x, part.y], dt);
            wake |= !flies && flight.age > 2.5 && flight.item == GEMS;
            flies
        });
        wake
    }

    pub fn iter(&self) -> impl Iterator<Item = &UiFlight> {
        self.0.iter()
    }

    pub fn draw(&self, c: &mut Canvas, textures: &HashMap<String, TextureData>, db: &ItemDatabase) {
        let pixel = c.width as f32 / SCREEN;
        for flight in &self.0 {
            let Some(item) = db.records.get(usize::from(flight.item)) else { continue };
            let [x, y] = flight.position.map(|v| v * pixel);
            let r = Rect { x, y, w: 32. * pixel, h: 32. * pixel };
            let gem;
            let item = if item.action == 4 {
                gem = crate::tile_visuals::gem_icon(item, flight.count);
                &gem
            } else {
                item
            };
            crate::tile_visuals::draw_icon_alpha(c, textures, item, r, flight.alpha);
        }
    }
}

// ---- Kraken's Block ----

const KRAKENS_BLOCK: u8 = 141;
const KRAKENS_KIND: u8 = 80;
const DATA_KIND: u8 = 42;
/// Item of pattern 0; each pattern is two IDs further, up to the last.
const PATTERNS: std::ops::RangeInclusive<u32> = 0x2ad2..=0x2aea;

fn is_data_bedrock(id: u16) -> bool {
    matches!(id, 3760 | 6546 | 14910 | 16208)
}

/// Pattern and colour kept in the world's data bedrock.
fn data_pattern(world: &World) -> Option<[u32; 2]> {
    // The world remembers the last one added; a map adds them in tile order.
    let tile = world.tiles.iter().rfind(|t| is_data_bedrock(t.foreground))?;
    let Some(TileExtra::Known { kind: DATA_KIND, bytes }) = &tile.extra else { return None };
    // A flag byte, three guild values, then these two.
    let word = |at: usize| Some(u32::from_le_bytes(bytes.get(at..at + 4)?.try_into().ok()?));
    Some([word(13)?, word(17)?])
}

/// A Kraken's Block was just placed on tile `i`: it takes the pattern and colour of the data
/// bedrock. A block read from the map keeps its own.
pub fn placed(world: &mut World, i: usize, item: &ItemInfo) {
    if item.action != KRAKENS_BLOCK {
        return;
    }
    let Some([pattern, tint]) = data_pattern(world) else { return };
    let Some(tile) = world.tiles.get_mut(i) else { return };
    let bytes = [pattern.to_le_bytes(), tint.to_le_bytes()].concat();
    tile.extra = Some(TileExtra::Known { kind: KRAKENS_KIND, bytes });
    let id = pattern.wrapping_mul(2).wrapping_add(*PATTERNS.start());
    if PATTERNS.contains(&id) {
        tile.foreground = id as u16;
    }
}

/// The tint of a Kraken's Block with its colour added; other tiles keep theirs. ColorCombine:
/// every channel is a + b - 255.
pub fn tinted(tile: &Tile, item: &ItemInfo, tint: [u8; 4]) -> [u8; 4] {
    let Some(TileExtra::Known { kind: KRAKENS_KIND, bytes }) = &tile.extra else { return tint };
    match bytes.get(4..8) {
        Some(own) if item.action == KRAKENS_BLOCK => {
            let own = color(u32::from_le_bytes(own.try_into().unwrap()));
            std::array::from_fn(|i| (u16::from(tint[i]) + u16::from(own[i])).saturating_sub(255) as u8)
        }
        _ => tint,
    }
}

// ---- Flaming Pepper, Diamond Dust ----

/// The particles of one frame. `pulses` are sine waves of 1800 and 1000 ms.
fn haze_at(feet: [f32; 2], pulses: [f32; 2], jitter: [f32; 2]) -> [[f32; 2]; 4] {
    let front = feet[0] + 2. * pulses[0] + jitter[0] - 9.;
    let back = feet[0] - (2. * pulses[0] + jitter[1] + 4.) * 0.5;
    let y = feet[1].floor() + 2. * pulses[1] - 34.;
    [[front, y], [front + 16., y], [back, y - 2.], [back + 8., y - 2.]]
}

/// AddClothingParticles_CheckFlamingPepperGrossBean `1403f8eb0`: the avatar's head burns while
/// bit 0 of its 2019 flags is set. Calls `put` for every particle 0xe7, 60 times a second.
pub fn haze(player: &Player, dt: f32, mut put: impl FnMut(i32, [f32; 2], Add)) {
    if player.body.may_2019 & 1 == 0 || player.invisible || player.dead || !(dt > 0. && dt < 1.) {
        return;
    }
    let end = player.pose.clock as f64 / 1000.;
    let count = (end * 60.) as i64 - ((end - f64::from(dt)).max(0.) * 60.) as i64;
    let feet = [player.position[0] + player.size[0] * 0.5, player.position[1] + player.size[1]];
    let now = Duration::from_millis(player.pose.clock);
    let pulses = [1800., 1000.].map(|ms| crate::world_view::sin_pulse_by_ms(now, ms));
    let seed = (player.pose.clock as u32).wrapping_mul(0x9e37_79b9) | 1;
    let mut rand = crate::emotes::Rand::seeded(seed);
    for _ in 0..count.min(4) {
        let jitter = [rand.float(-2., 2.), rand.float(-2., 2.)];
        for at in haze_at(feet, pulses, jitter) {
            put(0xe7, at, Add { value: 1., ..Add::default() });
        }
    }
}

/// A mannequin wearing Diamond Dust is only the diamond figure; without it the bit is cleared.
pub fn dress_mannequin(player: &mut Player) {
    const DIAMOND_DUST: u16 = 10412;
    const DIAMOND: u32 = 1 << 10;
    player.body.may_2019 &= !DIAMOND;
    if player.clothing[8] == DIAMOND_DUST {
        player.body.may_2019 |= DIAMOND;
    }
}

// ---- Glued tile ----

/// The original tests this only when both layers are empty.
pub fn is_glued(tile: &Tile) -> bool {
    tile.foreground == 0 && tile.background == 0 && tile.flags & 0x800 != 0
}

/// Cell 5, 5 of the particle sheet over a glued empty tile, in the background pass.
pub fn draw_glue(c: &mut Canvas, textures: &HashMap<String, TextureData>, tile: &Tile, at: [f32; 2], size: f32) {
    if let Some(sheet) = textures.get("game/particles.rttex").filter(|_| is_glued(tile)) {
        let cell = Rect { x: 160., y: 160., w: 32., h: 32. };
        c.blit(sheet, cell, Rect { x: at[0], y: at[1], w: size, h: size }, WHITE, false);
    }
}

// ---- Tutorial: menu and inventory ----

/// ShouldHideWorldQuit: `switched` is OnFTUEWorldSwitchSetActive and `flags` the local avatar's
/// second state word.
pub fn hides_exit(switched: bool, flags: u32) -> bool {
    !switched && flags & 0x8000 != 0
}

/// FTUESetInventoryUIHeightPercent: 1 shows only the quick slots, 0 hides the panel, and more
/// opens it further.
pub fn set_inventory_height(hud: &mut Hud, percent: f32) {
    if !percent.is_finite() {
        return;
    }
    // The quick slots end 186 layout pixels under the top of the panel.
    hud.inventory_y = (1152. - 186. * percent).clamp(452., 1120.);
    hud.inventory_open = hud.inventory_y <= 1082.;
}

// ---- Punch type ----

/// ItemConfigRenderObject::changePunchType (5.43 `1408c40a0`): an XML item with
/// AllowChangePunchType gives a sitting player its fist back.
pub fn punch_type(player: &Player, kind: u8) -> u8 {
    if player.extra.seat.sitting && player.wardrobe.any("AllowChangePunchType") { 0 } else { kind }
}

// ---- Tutorial hands ----

/// What a hand points at, by eIndicatorTargetCode.
#[derive(Clone, Debug, PartialEq)]
pub enum Target {
    Tile(usize),
    Element(String),
    Item(u16),
    TileItem { item: u16, editable: bool },
    Floating(u16),
    EmptyTile,
    Tree(u16),
    Wrench { own: bool },
}
impl Target {
    /// `None` for the surgery buttons (8) and unknown kinds.
    pub fn from_code(kind: i32, value: Option<&Variant>) -> Option<Self> {
        let number = match value {
            Some(Variant::Int(v)) => i64::from(*v),
            Some(Variant::UInt(v)) => i64::from(*v),
            Some(Variant::Float(v)) => *v as i64,
            _ => 0,
        };
        let item = u16::try_from(number);
        Some(match kind {
            0 => Self::Tile(usize::try_from(number).ok()?),
            1 => match value {
                Some(Variant::String(name)) => Self::Element(String::from_utf8_lossy(name).into_owned()),
                _ => return None,
            },
            2 => Self::Item(item.ok()?),
            3 | 9 => Self::TileItem { item: item.ok()?, editable: kind == 9 },
            4 => Self::Floating(item.ok()?),
            5 => Self::EmptyTile,
            6 => Self::Tree(item.ok()?),
            7 => Self::Wrench { own: number != 0 },
            _ => return None,
        })
    }
}

/// Where a hand points, before its own offset.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spot {
    /// World pixels, or screen pixels when `screen` is set.
    pub at: [f32; 2],
    pub screen: bool,
    pub scale: f32,
    /// How much further the hand stays away, in the same unit.
    pub push: f32,
}

/// What the targets are looked up in.
pub struct Scene<'a> {
    pub world: &'a World,
    pub db: &'a ItemDatabase,
    pub player: &'a Player,
    pub hud: &'a Hud,
    pub inventory: &'a Inventory,
    pub view: [f32; 2],
}

/// IsCollidable without a player.
fn solid(world: &World, db: &ItemDatabase, i: usize) -> bool {
    let tile = &world.tiles[i];
    match collision(db, tile) {
        0 | 2 => false,
        4 => tile.flags & 0x40 == 0,
        9 => tile.flags & 0x40 != 0,
        _ => true,
    }
}
/// IsCollidableNPC `140699da0`: only plain and switched blocks count.
fn solid_npc(world: &World, db: &ItemDatabase, i: usize) -> bool {
    matches!(collision(db, &world.tiles[i]), 1 | 4 | 9) && solid(world, db, i)
}
fn collision(db: &ItemDatabase, tile: &Tile) -> u8 {
    db.records.get(usize::from(tile.foreground)).map_or(0, |item| item.collision_type)
}

fn index(world: &World, [x, y]: [i32; 2]) -> Option<usize> {
    let (w, h) = (world.width as i32, world.height as i32);
    (x >= 0 && y >= 0 && x < w && y < h).then(|| (y * w + x) as usize).filter(|&i| i < world.tiles.len())
}
/// CL_Vec2<int>::distance: rounded.
fn distance(a: [i32; 2], b: [i32; 2]) -> i32 {
    (((a[0] - b[0]) as f32).hypot((a[1] - b[1]) as f32) + 0.5).floor() as i32
}
/// The nearest tile that `wanted` accepts, columns first; of equals the first. `reach` ends are
/// not included on the far side.
fn nearest(world: &World, from: [i32; 2], reach: [i32; 2], least: i32, wanted: impl Fn(usize) -> bool) -> Option<usize> {
    let mut best: Option<(i32, usize)> = None;
    for x in -reach[0]..reach[0] {
        for y in -reach[1]..reach[1] {
            let at = [from[0] + x, from[1] + y];
            let Some(i) = index(world, at) else { continue };
            let far = distance(at, from);
            if far >= least && best.is_none_or(|b| far < b.0) && wanted(i) {
                best = Some((far, i));
            }
        }
    }
    best.map(|b| b.1)
}

/// FindClosestEmptyTileOnGround `1406bfd40`.
fn empty_tile(world: &World, db: &ItemDatabase, from: [i32; 2]) -> Option<usize> {
    let width = world.width as usize;
    nearest(world, from, [20; 2], 1, |i| {
        let tile = &world.tiles[i];
        tile.foreground == 0
            && !solid(world, db, i)
            && !matches!(tile.extra, Some(TileExtra::Door { .. }))
            && (i + width >= world.tiles.len() || solid(world, db, i + width))
    })
}

/// Every tile that FindPathAStar `1406c0a00` can reach on foot from `from`: along and down over
/// solid ground, never up.
fn walkable(world: &World, db: &ItemDatabase, from: [i32; 2]) -> Vec<bool> {
    let mut seen = vec![false; world.tiles.len()];
    let Some(start) = index(world, from) else { return seen };
    seen[start] = true;
    let free = |at| index(world, at).is_some_and(|i| !solid_npc(world, db, i));
    let mut open = vec![from];
    while let Some([x, y]) = open.pop() {
        for (dx, dy) in [(-1, 0), (1, 0), (-1, 1), (0, 1), (1, 1)] {
            let to = [x + dx, y + dy];
            let Some(i) = index(world, to).filter(|&i| !seen[i]) else { continue };
            let corner = dx == 0 || dy == 0 || free([x + dx, y]) && free([x, y + dy]);
            let ground = index(world, [to[0], to[1] + 1]).is_some_and(|i| solid_npc(world, db, i));
            if free(to) && corner && ground {
                seen[i] = true;
                open.push(to);
            }
        }
    }
    seen
}

/// Items a hand never picks: bedrock and its relative.
fn is_bedrock(tile: &Tile) -> bool {
    matches!(tile.foreground, 8 | 0x3a3c)
}

/// HudIndicatorTileItemTarget `140431e40`: the first one in growing squares that can be walked
/// to, else the nearest, else the first in the world.
fn tile_item(scene: &Scene, from: [i32; 2], item: u16, editable: bool) -> Option<usize> {
    let (world, db) = (scene.world, scene.db);
    let viewer = world.adventure.access.viewer(scene.player.user_id);
    let has = |i: usize| {
        let tile = &world.tiles[i];
        let own = || {
            db.records.get(usize::from(tile.foreground)).is_some_and(|item| item.flags & 2 != 0)
                && (tile.parent != 0 || world.world_lock.is_some())
                && world.can_edit_viewer(i, &viewer).unwrap_or(false)
        };
        !is_bedrock(tile) && (tile.foreground == item || tile.background == item) && (!editable || own())
    };
    let reached = walkable(world, db, from);
    let near = |at: [i32; 2]| {
        (-1..=1).any(|x| (-1..=1).any(|y| index(world, [at[0] + x, at[1] + y]).is_some_and(|i| reached[i])))
    };
    for r in 1..=7 {
        for x in -r..r {
            for y in -r..r {
                let at = [from[0] + x, from[1] + y];
                if let Some(i) = index(world, at).filter(|&i| has(i) && near(at)) {
                    return Some(i);
                }
            }
        }
    }
    nearest(world, from, [20; 2], 0, has)
        .or_else(|| world.tiles.iter().position(|t| t.background == item))
        .or_else(|| world.tiles.iter().position(|t| t.foreground == item))
}

/// HudIndicatorSpliceTreeTarget `140430870`: the nearest tree still growing, else the first.
fn tree(scene: &Scene, from: [i32; 2], item: u16) -> Option<usize> {
    let world = scene.world;
    let time = scene.db.records.get(usize::from(item))?.grow_time;
    nearest(world, from, [10, 8], 0, |i| {
        let tile = &world.tiles[i];
        tile.foreground == item && matches!(&tile.extra, Some(TileExtra::Tree(t)) if t.fraction(time) < 1.)
    })
    .or_else(|| world.tiles.iter().position(|t| t.foreground == item))
}

/// The middle of an item's button: a quick slot, else its slot in the open inventory.
fn button(scene: &Scene, item: u16) -> Option<Rect> {
    let (hud, view) = (scene.hud, scene.view);
    if let Some(i) = hud.quick.iter().position(|id| *id == Some(item)) {
        return Some(hud.quick_rects(view)[i]);
    }
    if !hud.inventory_open || hud.menu_open {
        return None;
    }
    // The fist and the wrench come first, as `world_hud` lists them.
    let bag = scene.inventory;
    let rest = bag.listed().into_iter().filter(|id| !matches!(id, 18 | 32));
    let place = [18, 32].into_iter().chain(rest).filter(|&id| bag.quantity(id) > 0).position(|id| id == item)?;
    let row = (place / 9) as f32 - hud.bag_row.min(hud.last_bag_row(bag));
    if row < -0.5 {
        return None; // More than half of it is above the panel's edge.
    }
    let unit = [view[0] / 1536., view[1] / 1152.];
    let left = 841. * 1.5 - 756. * 1.5 + 14. + 120. * (place % 9) as f32;
    let top = 662. + hud.inventory_y - 452. + 120. * row;
    (top < 1152.).then(|| Rect { x: left * unit[0], y: top * unit[1], w: 120. * unit[0], h: 120. * unit[1] })
}

/// Where a hand for `target` points now; `None` shows no hand. `wrenches` are the wrench icons
/// on the screen by net ID.
pub fn find(target: &Target, scene: &Scene, wrenches: &[(i32, Rect)]) -> Option<Spot> {
    let world = scene.world;
    let from = scene.player.center_point().map(|v| (v / 32.).floor() as i32);
    let middle = |r: Rect| [r.x + r.w * 0.5, r.y + r.h * 0.5];
    let on_tile = |i: usize| {
        let w = (world.width as usize).max(1);
        (i < world.tiles.len()).then(|| Spot {
            at: [(i % w) as f32 * 32. + 16., (i / w) as f32 * 32. + 16.],
            screen: false,
            scale: 0.3,
            push: 16.,
        })
    };
    let on_screen = |r: Rect, scale, push| Some(Spot { at: middle(r), screen: true, scale, push });
    match target {
        Target::Tile(i) => on_tile(*i),
        Target::EmptyTile => on_tile(empty_tile(world, scene.db, from)?),
        Target::TileItem { item, editable } => on_tile(tile_item(scene, from, *item, *editable)?),
        Target::Tree(item) => on_tile(tree(scene, from, *item)?),
        Target::Floating(item) => {
            let here = from.map(|v| v as f32 * 32.);
            let far = |o: &crate::world::WorldObject| (o.x + 8. - here[0]).hypot(o.y + 8. - here[1]);
            let drops = world.objects.iter().filter(|o| o.item == *item && o.picked_at.is_none());
            let drop = drops.min_by(|a, b| far(a).total_cmp(&far(b)))?;
            Some(Spot { at: [drop.x + 8., drop.y + 8.], screen: false, scale: 0.3, push: 0. })
        }
        Target::Element(name) => on_screen(element(name, scene.hud, scene.view)?, 1., 0.),
        Target::Item(item) => {
            let r = button(scene, *item)?;
            on_screen(r, 1., r.w * 0.5)
        }
        Target::Wrench { own } => {
            let icon = wrenches.iter().find(|(id, _)| (*id == scene.player.net_id) == *own)?;
            on_screen(icon.1, 0.45, 0.)
        }
    }
}

/// Centre of a hand from what it points at: along (0, 1) turned by the angle. `unit` is the
/// size of one pixel of the hand's sheet.
fn away(spot: &Spot, degrees: i32, now: Duration, unit: f32) -> [f32; 2] {
    let (sin, cos) = (degrees as f32).to_radians().sin_cos();
    let by = (16. * nod(now) + 64.) * spot.scale * unit + spot.push;
    [-sin * by, cos * by]
}

/// Draws one hand, and for world targets the frame around the tile.
pub fn draw_hand(
    c: &mut Canvas,
    res: &Resources,
    camera: &Camera,
    spot: &Spot,
    degrees: i32,
    outlined: bool,
    now: Duration,
) {
    // The original's screen is 1024 wide where ours is as wide as the window.
    let zoom = if spot.screen { c.width as f32 / SCREEN } else { camera.zoom };
    let place = |at: [f32; 2]| if spot.screen { at } else { [0, 1].map(|i| (at[i] - camera.origin[i]) * camera.zoom) };
    let mut sprite = |name: &str, cell: Option<f32>, at: [f32; 2], scale: f32| {
        let Some(texture) = res.textures.get(name) else { return };
        let w = cell.unwrap_or(texture.original_width as f32);
        let h = cell.unwrap_or(texture.original_height as f32);
        let (at, size) = (place(at), [w * scale * zoom, h * scale * zoom]);
        let to = Rect { x: at[0] - size[0] * 0.5, y: at[1] - size[1] * 0.5, w: size[0], h: size[1] };
        c.blit_rotated(texture, Rect { x: 0., y: 0., w, h }, to, WHITE, degrees == 270, degrees as f32, at);
    };
    if outlined && !spot.screen {
        let beat = ((now.as_millis() % 300) as f32 / 2000. * std::f32::consts::PI).cos();
        sprite("game/inv_select.rttex", None, [spot.at[0] - 1.6, spot.at[1] - 1.28], spot.scale * 2.5 * beat);
    }
    let off = away(spot, degrees, now, if spot.screen { zoom } else { 1. });
    sprite(crate::server_messages::ARROW, Some(128.), [spot.at[0] + off[0], spot.at[1] + off[1]], spot.scale);
}

/// The wrench icons among the canvas's hits.
pub fn wrenches(c: &Canvas) -> Vec<(i32, Rect)> {
    c.hits
        .iter()
        .filter_map(|hit| match &hit.action {
            Action::WrenchPlayer(id) => Some((*id, hit.rect)),
            _ => None,
        })
        .collect()
}

#[cfg(test)]
#[path = "small_gaps_tests.rs"]
mod tests;
