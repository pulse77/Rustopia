// SPDX-License-Identifier: MIT
//! The arrow to an item the server looks for (game packet 37, Magic Compass and the like), and
//! the ping of a Geiger Counter, which marks the target once it is on the screen.
//! 5.63: `HandleFindStatsItemEvent` 1405502b0, `WorldRenderer::DrawArrowToItem` 140458e70,
//! `ArrowToItemHelper` 1406e9fb0; the nearest object `1406b89e0`. The ping is particle 0x72:
//! start 1408424af, update 1408596fa, drawing read in 5.43 `Particle::Render`.
use crate::{
    assets::TextureData,
    avatar::Camera,
    emotes::Rand,
    items::ItemDatabase,
    particles::{Add, Particle},
    render::{Canvas, Rect, WHITE},
    world::{Tile, TileExtra, World},
};
use std::{collections::HashMap, time::Duration};

pub const PING: i32 = 0x72;
const SHEET: &str = "game/particles2.rttex";
/// What the local player says when the target is gone.
pub const GONE: &str = "The target you were scanning no longer exists.";
const LASTS: Duration = Duration::from_secs(30);
const MANNEQUIN: u16 = 1420;
const CRYSTAL: u8 = 56;
/// In front of these a background is not found: bedrock and the other walls of a world.
const WALLS: [u16; 6] = [8, 3760, 14908, 14910, 6550, 6546];

#[derive(Clone, Copy, Debug, PartialEq)]
enum Target {
    Tile(usize),
    Object(u32),
}

/// `ArrowToItemHelper` without the tutorial's own fields.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Arrow {
    /// What is looked for (0 a tile, 1 a dropped item), the item, and until when.
    search: Option<(u8, u32, Duration)>,
    target: Option<Target>,
    /// The last ping is still there until then.
    ping: Option<Duration>,
}

/// What one update shows.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Shown {
    /// Middle and angle of the arrow, in the world.
    pub arrow: Option<([f32; 2], f32)>,
    pub ping: Option<[f32; 2]>,
    pub gone: bool,
}

fn soil(id: u32) -> bool {
    id == 0x2244
        || matches!(id, 0x21b0..=0x21ca | 0x21ce..=0x220c if {
            let from = if id < 0x21ce { 0x21b0 } else { 0x21ce };
            matches!((id - from) % 6, 0 | 2)
        })
        || matches!(id, 0x25ca | 0x25cc | 0x25ce)
}

/// A crystal block holds the crystals its name lists as digits.
fn crystal(tile: &Tile, items: &ItemDatabase, wanted: u32) -> bool {
    let is = items.records.get(tile.foreground as usize).is_some_and(|i| i.action == CRYSTAL);
    let Some(TileExtra::Known { bytes, .. }) = tile.extra.as_ref().filter(|_| is) else { return false };
    let Some(size) = bytes.first_chunk::<2>() else { return false };
    let name = bytes[2..].iter().take(u16::from_le_bytes(*size).into());
    name.filter(|b| (b'1'..=b'5').contains(b)).any(|b| 0x8c2 + 2 * u32::from(b - b'1') == wanted)
}

fn wears(tile: &Tile, wanted: u32) -> bool {
    let (MANNEQUIN, Some(TileExtra::Known { kind: 14, bytes })) = (tile.foreground, &tile.extra) else {
        return false;
    };
    let Some(size) = bytes.first_chunk::<2>() else { return false };
    // The text, one byte and the dye come before the nine items.
    let from = 2 + usize::from(u16::from_le_bytes(*size)) + 5;
    let clothes = bytes.get(from..).unwrap_or_default().chunks_exact(2).take(9);
    clothes.map(|b| u32::from(u16::from_le_bytes([b[0], b[1]]))).any(|id| id == wanted)
}

fn holds(tile: &Tile, items: &ItemDatabase, wanted: u32) -> bool {
    crystal(tile, items, wanted)
        || wears(tile, wanted)
        || wanted == u32::from(tile.foreground)
        || wanted == u32::from(tile.background)
}

fn distance(a: [f32; 2], b: [f32; 2]) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

/// `PointOnRect` (5.43 140b82d00): where the line from `p` to the middle of the box crosses it.
fn on_box(p: [f32; 2], middle: [f32; 2], half: f32) -> [f32; 2] {
    let (dx, dy) = (p[0] - middle[0], p[1] - middle[1]);
    let far = dx.abs().max(dy.abs());
    if far < half {
        return p;
    }
    [middle[0] + dx * half / far, middle[1] + dy * half / far]
}

impl Arrow {
    /// Packet 37. Without an item the arrow goes.
    pub fn find(&mut self, kind: u8, item: u32, now: Duration) {
        *self = Self { search: (item != 0).then_some((kind, item, now + LASTS)), ..Self::default() };
    }
    pub fn stop(&mut self) {
        *self = Self::default();
    }

    /// One frame. `me` is the middle of the local player, `view` what the camera shows.
    pub fn update(
        &mut self,
        world: &World,
        items: &ItemDatabase,
        me: [f32; 2],
        view: [f32; 4],
        now: Duration,
    ) -> Shown {
        let mut shown = Shown::default();
        let Some((kind, item, until)) = self.search else { return shown };
        if now > until || kind > 1 {
            self.stop();
            return shown;
        }
        let at = if kind == 0 { self.tile(world, items, item, me) } else { self.object(world, item, me) };
        let Some(at) = at else {
            shown.gone = true;
            self.stop();
            return shown;
        };
        // The original measures on a screen 1024 wide; here all of it is in world pixels.
        let size = [view[2] - view[0], view[3] - view[1]];
        let zoom = 1024. / size[0].max(1.);
        let inside = (0..2).all(|i| at[i] + 1. > view[i] && at[i] < view[i + 2]);
        let middle = at.map(|v| v + 0.5);
        if inside {
            if self.ping.is_none_or(|end| now > end) {
                // The next ping waits for the end of this one, which lasts two seconds.
                self.ping = Some(now + Duration::from_secs(2));
                shown.ping = Some(at);
            }
        } else {
            let edge = on_box(middle, me, size[1] * 0.5 * 0.15 * zoom);
            let angle = (me[1] - middle[1]).atan2(me[0] - middle[0]);
            let back = 16. / zoom;
            shown.arrow = Some(([edge[0] + angle.cos() * back, edge[1] + angle.sin() * back], angle.to_degrees()));
        }
        if distance(middle, me) * zoom < 96. {
            self.stop();
        }
        shown
    }

    fn tile(&mut self, world: &World, items: &ItemDatabase, item: u32, me: [f32; 2]) -> Option<[f32; 2]> {
        let width = (world.width as usize).max(1);
        let middle = |i: usize| [(i % width) as f32 * 32. + 16., (i / width) as f32 * 32. + 16.];
        if let Some(Target::Tile(i)) = self.target {
            // Soil and roots stay the target whatever becomes of the tile.
            let tile = world.tiles.get(i)?;
            return (soil(item) || holds(tile, items, item)).then(|| middle(i));
        }
        let found = world.tiles.iter().enumerate().filter(|(_, t)| {
            let wall = WALLS.contains(&t.foreground) && item == u32::from(t.background);
            !wall && (holds(t, items, item) || soil(item) && soil(t.foreground.into()))
        });
        let (i, _) = found.min_by(|a, b| distance(middle(a.0), me).total_cmp(&distance(middle(b.0), me)))?;
        self.target = Some(Target::Tile(i));
        Some(middle(i))
    }

    fn object(&mut self, world: &World, item: u32, me: [f32; 2]) -> Option<[f32; 2]> {
        let middle = |o: &crate::world::WorldObject| [o.x + 8., o.y + 8.];
        let mut same = world.objects.iter().filter(|o| u32::from(o.item) == item && o.picked_at.is_none());
        if let Some(Target::Object(uid)) = self.target {
            return same.find(|o| o.uid == uid).map(middle);
        }
        let near = same.min_by(|a, b| distance(middle(a), me).total_cmp(&distance(middle(b), me)))?;
        self.target = Some(Target::Object(near.uid));
        Some(middle(near))
    }
}

pub fn draw_arrow(
    c: &mut Canvas,
    textures: &HashMap<String, TextureData>,
    camera: &Camera,
    (at, angle): ([f32; 2], f32),
) {
    let Some(texture) = textures.get(SHEET) else { return };
    let (at, size) = (camera.project(at), 16. * camera.zoom);
    let to = Rect { x: at[0] - size * 0.5, y: at[1] - size * 0.5, w: size, h: size };
    c.blit_rotated(texture, Rect { x: 80., y: 0., w: 16., h: 16. }, to, WHITE, false, angle, at);
}

// ---- The ping ----

/// Red, yellow and green for a target that gets closer; then every colour.
const RED: i32 = 0xff00;
const YELLOW: i32 = 0xff_ff00;
const GREEN: i32 = 0xff_0000;

pub fn known(kind: i32) -> bool {
    kind == PING
}
pub fn init(p: &mut Particle, arg: Add, rand: &mut Rand, sounds: &mut Vec<(&'static str, [f32; 2])>) -> bool {
    if !known(p.kind) {
        return false;
    }
    p.frame = match arg.value {
        v if v < 1. => RED,
        v if v < 2. => YELLOW,
        v if v < 3. => GREEN,
        _ => 0,
    };
    if p.frame == 0 && sounds.len() < 64 {
        sounds.push(("audio/magic.wav", p.pos));
    }
    if arg.angle.abs() > 0.1 {
        let (sin, cos) = arg.angle.to_radians().sin_cos();
        p.vel = [cos * 10., sin * 10.];
    }
    (p.value, p.value2, p.life) = (0.1, 1., 2.);
    flicker(p, rand);
    true
}
pub fn update(p: &mut Particle, dt: f32, rand: &mut Rand) -> Option<bool> {
    if !known(p.kind) {
        return None;
    }
    p.value += dt * 2.;
    p.value2 -= dt * 0.5;
    flicker(p, rand);
    Some(p.life > 0.)
}
/// The last kind has a new size and colour in every picture. `start` holds the size and `hit`
/// the colour, which the original draws anew while it renders.
fn flicker(p: &mut Particle, rand: &mut Rand) {
    if p.frame != 0 {
        return;
    }
    p.start = [0, 1].map(|_| rand.float(p.value * 0.25, p.value * 2.));
    let full = rand.int(0, 3);
    let mut part = |i| if i == full { 0xff } else { rand.int(0, 255) };
    let (r, g, b) = (part(0), part(1), part(2));
    p.hit = (r << 8 | g << 16 | b << 24) as i32;
}
pub fn draw(p: &Particle, c: &mut Canvas, textures: &HashMap<String, TextureData>, camera: &Camera) -> bool {
    if !known(p.kind) {
        return false;
    }
    let Some(texture) = textures.get("game/particles.rttex") else { return true };
    let (colour, size) = if p.frame == 0 { (p.hit, p.start) } else { (p.frame, [p.value; 2]) };
    let [_, r, g, b] = (colour as u32).to_le_bytes();
    let tint = [r, g, b, (p.value2.clamp(0., 1.) * 255.) as u8];
    let mut ring = |size| crate::particles::sprite(c, texture, camera, [4, 6], p.pos, size, tint, 0., false);
    // Green has a second ring inside.
    if p.frame == GREEN {
        ring([p.value * 0.5; 2]);
    }
    ring(size);
    true
}

#[cfg(test)]
#[path = "find_arrow_tests.rs"]
mod tests;
