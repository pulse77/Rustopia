// SPDX-License-Identifier: MIT
//! Blocks that keep running while they are on screen: bubble machines, smoke machines, incense
//! urns, laser lights, storm clouds, beehives, hot ovens and haunted blocks.
//!
//! WorldRenderer::DrawTiles collects the machines it draws while they are on, and looping timers
//! set up by the renderer's constructor (5.63 `14045383b`) let each of them puff: bubbles
//! (`140477fe0`) and smoke (`140478220`) every 300 ms, incense (`140478710`) every 500 ms.
//! Laser lights (RenderSearchLight `1404741d0`) and storm clouds (DrawTile `1404611b9`) only
//! pick another frame here. Beehives (`140468424`) send a bee every other second and ovens that
//! cook (`1404684d9`) sizzle every 0.9 s on average. One haunted block seen last lets a ghost out
//! every 10 to 240 s (OnUpdate, 5.43). Names from 5.43.
use crate::{
    assets::TextureData,
    avatar::Camera,
    darkness::Darkness,
    emotes::Rand,
    items::ItemDatabase,
    particles::Add,
    render::Canvas,
    world::{Tile, TileExtra, World},
};
use std::collections::HashMap;

const SMOKE_MACHINE: u16 = 11170;
const INCENSE_URN: u16 = 7694;
const LASER_LIGHT: u16 = 13404;
const STORM_CLOUD: u16 = 7202;
/// `TILE_VISUAL_EFFECT_BUBBLE_MACHINE`; item 6306 is the only one in the v27 catalog.
const BUBBLE_EFFECT: u8 = 46;
/// Tile flag: switched on.
const ON: u16 = 0x40;
/// Tile flag: facing left.
const FLIPPED: u16 = 0x20;
/// Seconds between two puffs.
const PUFF: f32 = 0.3;
const INCENSE: f32 = 0.5;
const BEES: f32 = 1.;
const SIZZLE: f32 = 0.3;
const BEEHIVE: u16 = 3834;
/// `ITEM_TYPE_OVEN`, and the extra whose first word is the heat.
const OVEN: u8 = 98;
const OVEN_EXTRA: u8 = 55;
/// `TILE_VISUAL_EFFECT_GHOST`.
const GHOST_EFFECT: u8 = 18;
/// `PE_BEE`, `PE_STINK3` and `PE_GHOST`.
const BEE_PARTICLE: i32 = 0xc5;
const SIZZLE_PARTICLE: i32 = 0xdc;
const GHOST_PARTICLE: i32 = 0x6a;
/// The serialized extra of a storm cloud: offStateTime, isCloudCollidable, fadingTime.
const CLOUD_EXTRA: u8 = 72;
/// A cloud that is off darkens this long before it strikes again.
const WARNING_MS: u32 = 600;
const LIMIT: usize = 512;

/// `PE_STINK2`, the particle an incense urn gives off, for the native particle system.
const INCENSE_PARTICLE: i32 = 0x11;

/// `PE_DIRECTION_BUBBLE` (0xf5) and `PE_DIRECTION_SMOKE` (0x18a).
#[derive(Clone, Debug, PartialEq)]
struct Puff {
    /// The smoke picture, or a bubble.
    smoke: Option<u32>,
    pos: [f32; 2],
    vel: [f32; 2],
    /// Aimed upwards, so it rises when it slows down.
    rises: bool,
    scale: f32,
    life: f32,
}

#[derive(Clone, Copy, Debug)]
struct Cloud {
    on: bool,
    /// Tile `stateChangedTime` and `fadingStartTime`, in milliseconds.
    changed: u32,
    fading: Option<u32>,
}

/// What one frame reads.
pub struct Input<'a> {
    pub dt: f32,
    pub ms: u32,
    pub world: &'a World,
    pub db: &'a ItemDatabase,
    /// Tiles too dark to be drawn do not run either.
    pub darkness: &'a Darkness,
    pub camera: Camera,
    pub size: [f32; 2],
}

#[derive(Default)]
pub struct Machines {
    puffs: Vec<Puff>,
    clouds: HashMap<usize, Cloud>,
    rand: Rand,
    /// Which of the three smoke pictures comes next; shared by all machines.
    picture: u32,
    puff_timer: f32,
    incense_timer: f32,
    bee_timer: f32,
    sizzle_timer: f32,
    /// Seconds to the next ghost, and the haunted block it comes from.
    ghost_timer: Option<f32>,
    ghost_tile: Option<usize>,
}
/// A particle of the native system to add.
pub type Spawn = (i32, [f32; 2], Add);

impl Machines {
    /// Moves the puffs and starts new ones. Returns the particles to add.
    pub fn advance(&mut self, input: &Input) -> Vec<Spawn> {
        self.track_clouds(input.world, input.ms);
        if !input.dt.is_finite() || input.dt <= 0. {
            return Vec::new();
        }
        self.puffs.retain_mut(|p| p.update(input.dt, input.ms));
        let puff = elapsed(&mut self.puff_timer, input.dt, PUFF);
        let incense = elapsed(&mut self.incense_timer, input.dt, INCENSE);
        let bees = elapsed(&mut self.bee_timer, input.dt, BEES);
        let sizzles = elapsed(&mut self.sizzle_timer, input.dt, SIZZLE);
        let mut spawns = Vec::new();
        let width = input.world.width as usize;
        let [columns, rows] = visible(input);
        for row in rows {
            for column in columns.clone() {
                let index = row * width + column;
                let Some(tile) = input.world.tiles.get(index) else { continue };
                if tile.foreground == 0 || input.darkness.hides(index) {
                    continue;
                }
                let centre = [column as f32 * 32. + 16., row as f32 * 32. + 16.];
                let Some(item) = input.db.records.get(tile.foreground as usize) else { continue };
                if item.visual_effect == GHOST_EFFECT && self.rand.int(0, 10) == 0 {
                    self.ghost_tile = Some(index);
                }
                if bees && tile.foreground == BEEHIVE && self.rand.int(0, 2) != 0 {
                    let angle = self.rand.float(0., 360.);
                    spawns.push((BEE_PARTICLE, centre, Add { angle, value2: -1., ..Add::default() }));
                }
                if sizzles && item.action == OVEN && cooks(tile) && self.rand.int(0, 3) == 0 {
                    let at = centre.map(|v| v + self.rand.float(-10., 10.));
                    spawns.push((SIZZLE_PARTICLE, at, Add::default()));
                }
                if tile.flags & ON == 0 {
                    continue;
                }
                let bubbles = item.visual_effect == BUBBLE_EFFECT;
                if puff && bubbles {
                    self.puff(tile, centre, None);
                } else if puff && tile.foreground == SMOKE_MACHINE {
                    self.puff(tile, [centre[0], centre[1] + 3.2], Some(self.picture));
                    self.picture = (self.picture + 1) % 3;
                } else if incense && tile.foreground == INCENSE_URN && self.rand.int(0, 10) == 0 {
                    let side = self.rand.int(-1, 2) as f32;
                    spawns.push((INCENSE_PARTICLE, [centre[0] + side * 6., centre[1] - 9.], Add::default()));
                }
            }
        }
        self.haunt(input, &mut spawns);
        spawns
    }

    fn haunt(&mut self, input: &Input, spawns: &mut Vec<Spawn>) {
        let left = self.ghost_timer.unwrap_or_else(|| self.rand.float(10., 240.)) - input.dt;
        self.ghost_timer = Some(left);
        if left > 0. {
            return;
        }
        let Some(index) = self.ghost_tile else {
            self.ghost_timer = Some(0.);
            return;
        };
        let item = input.world.tiles.get(index).and_then(|t| input.db.records.get(t.foreground as usize));
        if item.is_some_and(|i| i.visual_effect == GHOST_EFFECT) {
            self.ghost_timer = Some(left + self.rand.float(10., 240.));
            let width = input.world.width as usize;
            let at = [index % width, index / width].map(|v| v as f32 * 32. + 16.);
            spawns.push((GHOST_PARTICLE, at, Add { value: 1., ..Add::default() }));
        }
    }

    fn puff(&mut self, tile: &Tile, at: [f32; 2], smoke: Option<u32>) {
        let mut angle = self.rand.float(-10., 10.);
        let mut side = 16.;
        if tile.flags & FLIPPED != 0 {
            angle += 180.;
            side = -16.;
        }
        // Particle::Init `140845d03`.
        let life = self.rand.float(2.5, 3.5);
        if self.puffs.len() < LIMIT {
            let (sin, cos) = angle.to_radians().sin_cos();
            self.puffs.push(Puff {
                smoke,
                pos: [at[0] + side, at[1]],
                vel: [cos * 80., sin * 80.],
                rises: !(0. ..=180.).contains(&angle),
                scale: if smoke.is_some() { 1. } else { 0.25 },
                life,
            });
        }
    }

    /// Remembers when each storm cloud last switched and began to fade, on screen or not.
    fn track_clouds(&mut self, world: &World, ms: u32) {
        let is_cloud = |index: &usize| world.tiles.get(*index).is_some_and(|t| t.foreground == STORM_CLOUD);
        self.clouds.retain(|index, _| is_cloud(index));
        for (index, tile) in world.tiles.iter().enumerate().filter(|(_, t)| t.foreground == STORM_CLOUD) {
            let on = tile.flags & ON != 0;
            let cloud = self.clouds.entry(index).or_insert(Cloud { on, changed: ms, fading: None });
            if cloud.on != on {
                (cloud.on, cloud.changed) = (on, ms);
            }
            cloud.fading = match cloud_times(tile) {
                Some([_, fade]) if fade > 0 => cloud.fading.or(Some(ms)),
                _ => None,
            };
        }
    }

    /// How a foreground tile looks now: cells to add to its frame and its opacity. Not for the
    /// shadow pass, which keeps the plain look.
    pub fn look(&self, index: usize, tile: &Tile, ms: u32) -> (u32, f32) {
        match tile.foreground {
            LASER_LIGHT => (ms / 100 & 3, 1.),
            STORM_CLOUD => {
                let cloud = self.clouds.get(&index);
                let times = cloud_times(tile);
                let opacity = match (times, cloud.and_then(|c| c.fading)) {
                    (Some([_, fade]), Some(start)) if fade > 0 => {
                        1. - (ms.wrapping_sub(start) as f32 / fade as f32).clamp(0., 1.)
                    }
                    _ => 1.,
                };
                let cells = if tile.flags & ON != 0 {
                    2 + (ms / 200 & 1)
                } else if let (Some([off, _]), Some(cloud)) = (times, cloud) {
                    // Unsigned, so a pause shorter than the warning never shows it.
                    u32::from(ms.wrapping_sub(cloud.changed) > (off as u32).wrapping_sub(WARNING_MS))
                } else {
                    0
                };
                (cells, opacity)
            }
            _ => (0, 1.),
        }
    }

    /// Particle::Render `140849dba` (bubbles) and `140849cb1` (smoke).
    pub fn draw(&self, c: &mut Canvas, textures: &HashMap<String, TextureData>, camera: &Camera) {
        for p in &self.puffs {
            let (sheet, cell, opacity) = match p.smoke {
                Some(picture) => ("game/particles8.rttex", [6 + picture, 10], (p.life / 1.5).clamp(0., 1.)),
                None => ("game/particles.rttex", [0, 1], if p.life < 0.3 { p.life * 0.33 } else { 1. }),
            };
            let Some(texture) = textures.get(sheet) else { continue };
            let tint = [255, 255, 255, (opacity * 255.) as u8];
            crate::particles::sprite(c, texture, camera, cell, p.pos, [p.scale; 2], tint, 0., false);
        }
    }
}

impl Puff {
    /// Particle::Update `14085dcde`: it shoots out and grows, then drifts and shrinks.
    fn update(&mut self, dt: f32, ms: u32) -> bool {
        for i in 0..2 {
            self.pos[i] += self.vel[i] * dt;
        }
        self.life -= dt;
        if self.life < 1.5 {
            self.scale -= dt * 0.15;
            let phase = (ms % 300) as f32 / 300. * std::f32::consts::TAU;
            self.vel = [phase.sin() * 8., if self.rises { -8. } else { 8. }];
        } else {
            self.scale += dt * 0.15;
        }
        self.life > 0.
    }
}

/// Whether a looping timer fired. A long frame fires it once.
/// An oven whose heat is on.
fn cooks(tile: &Tile) -> bool {
    matches!(&tile.extra, Some(TileExtra::Known { kind: OVEN_EXTRA, bytes }) if bytes.get(..4).is_some_and(|b| b != [0; 4]))
}
fn elapsed(timer: &mut f32, dt: f32, period: f32) -> bool {
    *timer += dt;
    let fired = *timer >= period;
    if fired {
        *timer %= period;
    }
    fired
}

/// offStateTime and fadingTime.
fn cloud_times(tile: &Tile) -> Option<[i32; 2]> {
    match &tile.extra {
        Some(TileExtra::Known { kind: CLOUD_EXTRA, bytes }) if bytes.len() >= 12 => {
            Some([0, 8].map(|at| i32::from_le_bytes(bytes[at..at + 4].try_into().unwrap())))
        }
        _ => None,
    }
}

/// The columns and rows WorldRenderer draws, with one tile of padding.
pub(crate) fn visible(input: &Input) -> [std::ops::Range<usize>; 2] {
    let limits = [input.world.width, input.world.height];
    std::array::from_fn(|i| {
        let clamp = |v: i32| v.clamp(0, limits[i] as i32) as usize;
        let start = input.camera.origin[i] / 32.;
        let end = (input.camera.origin[i] + input.size[i] / input.camera.zoom) / 32.;
        clamp(start.floor() as i32 - 1)..clamp(end.ceil() as i32 + 1)
    })
}

#[cfg(test)]
#[path = "tile_machines_tests.rs"]
mod tests;
