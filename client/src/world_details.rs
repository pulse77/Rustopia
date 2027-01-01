// SPDX-License-Identifier: MIT
//! Small things in the world that are easy to miss: the hands of the wall clocks, the line and the
//! bobber of somebody who fishes, the overlay of a selected tile, avatars on furniture behind the
//! others, the larger wrench of a supporter, and the tile a button-charged Rayman's Fist aims at.
//!
//! 5.63: clocks 1404745d0 and 140473f60 (called from 140465320), time of day 14056dc10 set by
//! `OnSetBux` 14055eaa0, rods 140668a80, line and bobber 140414384 (`RenderFrontArm`), selected tile
//! 140474e10, render layer 14050a330, aim 140527a70, end of a charge 140531d50. The order of the
//! layers and the supporter's wrench were only read in the 5.43 client. Nothing here was compared
//! with the running game.
use crate::{
    assets::TextureData,
    avatar::{Camera, Player},
    emotes::Emote,
    render::{Canvas, Rect},
    tile_visuals::WATER,
    world::World,
    world_view::sin_pulse_by_ms,
};
use std::{
    collections::{BTreeMap, HashMap},
    ops::Range,
    time::Duration,
};

const PARTICLES: &str = "game/particles.rttex";
const TILE_OVERLAY: &str = "game/tile_blocks_overlay.rttex";
pub const ASSETS: [&str; 2] = [PARTICLES, TILE_OVERLAY];

const WHITE: [u8; 4] = [255; 4];
const SHADOW: [u8; 4] = [0, 0, 0, 128];
const HAND: usize = 5;
const SHOES: usize = 3;
const FISHING_DINGHY: u16 = 6996;
const DAY: i64 = 86_400;

fn tile_at(world: &World, at: [f32; 2]) -> Option<usize> {
    let [x, y] = at.map(|v| (v / 32.).floor());
    let inside = x >= 0. && y >= 0. && x < world.width as f32 && y < world.height as f32;
    let index = inside.then(|| y as usize * world.width as usize + x as usize)?;
    (index < world.tiles.len()).then_some(index)
}
fn centre_of(tile: [i32; 2]) -> [f32; 2] {
    tile.map(|v| v as f32 * 32. + 16.)
}

/// The time of day the server sent. It is shown as it is, without a time zone of the player.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ServerClock {
    seconds: i32,
    set_at: Duration,
}
impl ServerClock {
    /// `seconds` is the x of the fourth argument of `OnSetBux`.
    pub fn set(&mut self, seconds: f32, now: Duration) {
        *self = Self { seconds: seconds as i32, set_at: now };
    }
    /// Seconds since midnight.
    pub fn seconds(&self, now: Duration) -> u32 {
        let passed = now.saturating_sub(self.set_at).as_secs() as i64;
        (i64::from(self.seconds) + passed).rem_euclid(DAY) as u32
    }
    /// The angles of the long and the short hand, clockwise from the top.
    pub fn angles(&self, now: Duration) -> [f32; 2] {
        let seconds = self.seconds(now);
        [(seconds % 3600) as f32 / 3600. * 360., (seconds % 43_200) as f32 / 43_200. * 360.]
    }
}

/// Where the hands of a clock turn, inside its tile, and the sizes of the long and the short one.
fn clock_face(item: u16) -> Option<([f32; 2], [f32; 2])> {
    match item {
        1482 | 2252 => Some(([16., 16.], [1., 1.])),
        7864 => Some(([16., 32. * 3. / 7.], [0.6, 0.4])),
        _ => None,
    }
}

/// The hands of the wall clocks among the tiles on screen.
pub fn draw_clocks(
    c: &mut Canvas,
    textures: &HashMap<String, TextureData>,
    camera: &Camera,
    world: &World,
    (columns, rows): (Range<usize>, Range<usize>),
    clock: &ServerClock,
    now: Duration,
) {
    let Some(texture) = textures.get(PARTICLES) else { return };
    let angles = clock.angles(now);
    for row in rows {
        for column in columns.clone() {
            let Some(tile) = world.tiles.get(row * world.width as usize + column) else { continue };
            let Some((middle, sizes)) = clock_face(tile.foreground) else { continue };
            let at = [column as f32 * 32. + middle[0], row as f32 * 32. + middle[1]];
            for hand in 0..2 {
                let cell = [2 + hand as u32, 4];
                let size = [sizes[hand]; 2];
                crate::particles::sprite(c, texture, camera, cell, at, size, WHITE, angles[hand], false);
            }
        }
    }
}

pub fn is_fishing_rod(item: u16) -> bool {
    matches!(
        item,
        2912 | 3008 | 3010 | 3040 | 3100 | 5740 | 6254 | 6256 | 6258 | 6932 | 10262
    )
}

/// A line in the water, in world pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FishingLine {
    pub hand: [f32; 2],
    pub bobber: [f32; 2],
    pub cell: [u32; 2],
    pub angle: f32,
    pub flipped: bool,
}

/// The line of a player who fishes with a rod. The bobber floats beside the avatar, not at the tile
/// the bait went to, and flies there from the hand in the first half second.
pub fn fishing_line(player: &Player, world: &World, now: Duration) -> Option<FishingLine> {
    let worn = player.looks();
    if !is_fishing_rod(worn[HAND]) || player.pose.emote() != Some(Emote::Fishing) {
        return None;
    }
    let left = crate::furniture::facing_left(player);
    let side = if left { -1. } else { 1. };
    let feet = [player.position[0] + player.size[0] * 0.5, player.position[1] + player.size[1]];
    let hand = rod_tip(feet, side, player.pose.angles[1]);

    let middle = [feet[0], player.position[1] + player.size[1] * 0.5];
    let over = tile_at(world, middle)?;
    let afloat = worn[SHOES] == FISHING_DINGHY && world.tiles[over].flags & WATER != 0;
    let tile = centre_of(middle.map(|v| (v / 32.).floor() as i32));
    let mut bobber = [
        tile[0] + 32. * side + sin_pulse_by_ms(now, 5000.) * 7.,
        tile[1] + if afloat { -7. } else { 25. } + sin_pulse_by_ms(now, 3500.) * 3.,
    ];
    let share = player.pose.timer * 2.;
    if share < 1. {
        bobber = [0, 1].map(|i| hand[i] + (bobber[i] - hand[i]) * share);
    }
    Some(FishingLine {
        hand,
        bobber,
        cell: [3 + u32::from(sin_pulse_by_ms(now, 600.) > 0.), 8],
        angle: sin_pulse_by_ms(now, 2000.) * 10.,
        flipped: left,
    })
}

/// `GetHandSpot` with 12: 6 px down the front arm, then 16 px to its front.
fn rod_tip(feet: [f32; 2], side: f32, arm: f32) -> [f32; 2] {
    let down = side * arm + 90.;
    let step = |at: [f32; 2], degrees: f32, by: f32| {
        let (sin, cos) = degrees.to_radians().sin_cos();
        [at[0] + cos * by, at[1] + sin * by]
    };
    step(step([feet[0] - 7. * side, feet[1] - 12.], down, 6.), down - 90. * side, 16.)
}

pub fn draw_fishing(
    c: &mut Canvas,
    textures: &HashMap<String, TextureData>,
    camera: &Camera,
    player: &Player,
    world: &World,
    shadow: bool,
    now: Duration,
) {
    let Some(mut line) = fishing_line(player, world, now) else { return };
    let (mut tint, mut colour) = (WHITE, [0xdf, 0xdd, 0xcd, 0xff]);
    if shadow {
        (tint, colour) = (SHADOW, SHADOW);
        for at in [&mut line.hand, &mut line.bobber] {
            *at = [at[0] - 4., at[1] + 4.];
        }
    }
    if let Some(texture) = textures.get(PARTICLES) {
        crate::particles::sprite(c, texture, camera, line.cell, line.bobber, [1.; 2], tint, line.angle, line.flipped);
    }
    draw_line(c, camera.project(line.hand), camera.project(line.bobber), colour);
}

/// A line two screen pixels wide. No pixel is painted twice, so that a shadow has one tone.
fn draw_line(c: &mut Canvas, a: [f32; 2], b: [f32; 2], colour: [u8; 4]) {
    let run = [b[0] - a[0], b[1] - a[1]];
    let long = usize::from(run[1].abs() > run[0].abs());
    let length = run[long].abs();
    if !length.is_finite() || length > 4096. {
        return;
    }
    let steps = length.round().max(1.) as u32;
    for i in 0..steps {
        let share = (i as f32 + 0.5) / steps as f32;
        let mut at = [0, 1].map(|axis| (a[axis] + run[axis] * share).floor());
        at[1 - long] = (a[1 - long] + run[1 - long] * share).round() - 1.;
        let (w, h) = if long == 0 { (1., 2.) } else { (2., 1.) };
        c.rect(Rect { x: at[0], y: at[1], w, h }, colour);
    }
}

/// The avatars in the order they are drawn: those who sit or sleep in a bed come first, so that
/// everybody else is in front of them. Within a layer the last one to enter it comes last.
pub fn draw_order(actors: &BTreeMap<i32, Player>) -> Vec<&Player> {
    let mut order: Vec<&Player> = actors.values().collect();
    order.sort_by_key(|p| (!in_back(p), p.layer.map_or(0, |layer| layer.1)));
    order
}
fn in_back(player: &Player) -> bool {
    player.extra.seat.sitting || crate::furniture::sleeping_on_bed(player)
}
/// Whoever sits down, stands up or is new goes to the end of its layer.
pub fn settle_layers(players: &mut crate::avatar::Players) {
    for player in players.actors.values_mut() {
        let back = in_back(player);
        if player.layer.is_none_or(|layer| layer.0 != back) {
            players.layers = players.layers.wrapping_add(1);
            player.layer = Some((back, players.layers));
        }
    }
}

/// The tile that a Rayman's Fist charged with the punch button aims at. It follows the avatar: of
/// the two tiles ahead the search ends at the first with a foreground or a background. Somebody on
/// a tile that was looked at before goes first, then that filled tile, then the farther one.
pub fn charge_target(world: &World, actors: &BTreeMap<i32, Player>, local: i32) -> Option<[i32; 2]> {
    let player = actors.get(&local)?;
    let middle = [0, 1].map(|i| player.position[i] + player.size[i] * 0.5);
    tile_at(world, middle)?;
    let (mut last, mut occupied) = (None, None);
    for offset in [32., 64.] {
        let x = player.position[0] + if player.facing_left { -offset } else { offset };
        let at = [x, player.position[1]];
        let Some(index) = tile_at(world, at) else { continue };
        let tile = at.map(|v| (v / 32.).floor() as i32);
        last = Some(tile);
        if world.tiles[index].foreground != 0 || world.tiles[index].background != 0 {
            break;
        }
        let somebody = || {
            actors.iter().any(|(id, p)| *id != local && crate::hazards::overlaps_tile(p.position, p.size, tile))
        };
        if occupied.is_none() && somebody() {
            occupied = last;
        }
    }
    occupied.or(last)
}

/// Game packet 38: a tile picked for a swap, and those it cannot be swapped with.
#[derive(Clone, Debug, PartialEq)]
pub struct SelectedTile {
    pub index: i32,
    pub until: Duration,
    pub forbidden: Vec<i32>,
}
impl SelectedTile {
    /// `extension` is a count and that many tile indices, all 32 bits wide. It may be empty.
    pub fn new(index: i32, extension: &[u8], now: Duration) -> Self {
        let mut words = extension.chunks_exact(4).map(|b| i32::from_le_bytes([b[0], b[1], b[2], b[3]]));
        let count = words.next().unwrap_or(0).max(0) as usize;
        Self { index, until: now + Duration::from_secs(30), forbidden: words.take(count).collect() }
    }
    pub fn draw(
        &self,
        c: &mut Canvas,
        textures: &HashMap<String, TextureData>,
        camera: &Camera,
        world: &World,
        now: Duration,
    ) {
        let exists = |index: i32| usize::try_from(index).ok().filter(|&i| i < world.tiles.len());
        if now >= self.until || exists(self.index).is_none() {
            return;
        }
        let Some(texture) = textures.get(TILE_OVERLAY) else { return };
        let edge = 32. * camera.zoom;
        let marks = std::iter::once((self.index, 0.)).chain(self.forbidden.iter().map(|&i| (i, 32.)));
        for (index, x) in marks {
            let Some(index) = exists(index) else { continue };
            let width = world.width as usize;
            let at = camera.project([index % width, index / width].map(|v| v as f32 * 32.));
            let src = Rect { x, y: 0., w: 32., h: 32. };
            c.blit(texture, src, Rect { x: at[0], y: at[1], w: edge, h: edge }, WHITE, false);
        }
    }
}

/// The wrench beside the name of a super supporter (state bit 24): half as large again,
/// green and swinging. `icon` is the ordinary place. Everybody else gets `None`.
pub fn supporter_wrench(player: &Player, icon: Rect, unit: f32, alpha: u8, now: Duration) -> Option<(Rect, [u8; 4], f32)> {
    if player.state[0] & 1 << 24 == 0 {
        return None;
    }
    let rect = Rect { x: icon.x - 2. * unit, y: icon.y - 3. * unit, w: icon.w * 1.5, h: icon.h * 1.5 };
    Some((rect, [128, 255, 128, alpha], sin_pulse_by_ms(now, 3000.) * 20.))
}

#[cfg(test)]
#[path = "world_details_tests.rs"]
mod tests;
