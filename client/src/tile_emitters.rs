// SPDX-License-Identifier: MIT
//! Blocks that give off effects of the newer particle system while they are drawn.
//!
//! Most sit in WorldRenderer::DrawTile (5.63 `14045da90`), so they only run for tiles on screen;
//! each rule names its call. The original rolls its chances once per frame, which is taken as
//! 60 times a second here. Containment fields are drawn for the whole world (`140458140`), and
//! Stage Fog is the one block of AddTileParticles (`140458c50`). Names from 5.43.
use crate::{
    avatar::Player,
    emotes::Rand,
    particle_v2::{
        settings::{Curve, Field},
        Emit, Recipe, System,
    },
    tile_machines::{visible, Input},
    world::{Tile, TileExtra, World},
};
use std::{
    collections::{hash_map::Entry, BTreeMap, HashMap, HashSet},
    sync::Arc,
    time::Duration,
};

const LOVE_CURTAIN: u16 = 5660;
const FIELD_NODE: u16 = 6084;
const POWER_CUBE: u16 = 6976;
const CRACKED_SLAB: u16 = 7394;
const MANSION_DOOR: u16 = 10202;
const GAVLE_GOAT: u16 = 10444;
pub const FOUNTAIN: u16 = 10682;
const CRADLE: u16 = 11252;
const SUPERSTAR: u16 = 12840;
const SHINY_MANNEQUIN: u16 = 13000;
const LASER_LIGHT: u16 = 13404;
const STAGE_FOG: u16 = 14424;

/// Tile flags: switched on, and facing left.
const ON: u16 = 0x40;
const FLIPPED: u16 = 0x20;
/// The bit of `m_charFlags2` that both avatars behind a Love Curtain need for the other effect.
const HEARTS: u32 = 0x20;
/// Between two rolls of the original's dice, and the most made up for after a slow frame.
const FRAME: f32 = 1. / 60.;
const MOST_ROLLS: u32 = 4;
/// Milliseconds between two shots of a containment field's corner.
const FIELD_MS: f32 = 750.;
/// How far a field node reaches.
const REACH: f32 = 960.;
/// Nodes looked at in one world, so that a strange world cannot stall the client.
const MOST_NODES: usize = 256;
/// Tiles that Stage Fog reaches past its own.
const FOG_TILES: usize = 5;
/// `ALIGNMENT_DOWN_CENTER`.
const DOWN_CENTER: i32 = 2;
/// Sheets that only the recipes here use.
pub const ASSETS: [&str; 2] = [FOG_SHEET, LASER_SHEET];
const FOG_SHEET: &str = "game/particles11.rttex";
const LASER_SHEET: &str = "game/particles_large9.rttex";

/// A Stage Fog machine whose fog is seen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fog {
    pub index: u32,
    pub centre: [f32; 2],
    pub flipped: bool,
    /// The paint of the machine.
    pub tint: Option<[u8; 4]>,
}

/// What one frame starts.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Started {
    pub once: Vec<Emit>,
    /// The centres of Laser Lights that send out three new beams.
    pub lasers: Vec<[f32; 2]>,
    /// Fog that runs for this frame.
    pub fogs: Vec<Fog>,
}
impl Started {
    /// One roll for every frame the original would have drawn.
    fn roll(&mut self, rolls: u32, rand: &mut Rand, mut dice: impl FnMut(&mut Rand) -> Option<Emit>) {
        for _ in 0..rolls {
            self.once.extend(dice(rand));
        }
    }
}

#[derive(Default)]
pub struct Emitters {
    rand: Rand,
    /// Time not yet used by the per-frame dice.
    rest: f32,
    /// `Tile::m_animationCounterMS`: only runs while the tile is drawn.
    counters: HashMap<usize, f32>,
    /// `Tile::m_effectTimer`: runs all the time.
    timers: HashMap<usize, f32>,
    /// The switch-on time that each fountain has already shown.
    fountains: HashMap<usize, Duration>,
    fields: Fields,
    /// Where cracked slabs are drawn this frame, as an offset.
    shaken: HashMap<usize, [f32; 2]>,
    /// Mansion doors with somebody near.
    haunted: HashSet<usize>,
    /// The fog of each machine, made again when its machine changes.
    fog: HashMap<u32, (Fog, Arc<Recipe>)>,
}

/// One tile on screen.
struct Spot<'a> {
    tile: &'a Tile,
    index: usize,
    centre: [f32; 2],
    rolls: u32,
    ms: f32,
}

impl Emitters {
    pub fn advance(&mut self, input: &Input, players: &BTreeMap<i32, Player>) -> Started {
        let mut out = Started::default();
        if !input.dt.is_finite() || input.dt <= 0. {
            return out;
        }
        self.shaken.clear();
        self.haunted.clear();
        let ms = input.dt * 1000.;
        self.timers.retain(|_, left| {
            *left -= ms;
            *left > 0.
        });
        self.rest += input.dt;
        let rolls = ((self.rest / FRAME) as u32).min(MOST_ROLLS);
        self.rest = (self.rest - rolls as f32 * FRAME).min(FRAME);
        let width = input.world.width as usize;
        let [columns, rows] = visible(input);
        for row in rows {
            for column in columns.clone() {
                let index = row * width + column;
                let Some(tile) = input.world.tiles.get(index) else { continue };
                if tile.foreground == 0 && tile.background == 0 || input.darkness.hides(index) {
                    continue;
                }
                let centre = [column as f32 * 32. + 16., row as f32 * 32. + 16.];
                // `14045e8b7`.
                if tile.background == SUPERSTAR && self.counted(index, ms, 500.) {
                    out.once.push(Emit::new(0x5ac, centre));
                }
                self.foreground(input, players, &Spot { tile, index, centre, rolls, ms }, &mut out);
            }
        }
        fogs(input, &mut out);
        self.fields.advance(input, &mut self.timers, &mut self.rand, &mut out.once);
        out
    }

    fn foreground(&mut self, input: &Input, players: &BTreeMap<i32, Player>, spot: &Spot, out: &mut Started) {
        let &Spot { tile, index, centre, rolls, ms } = spot;
        let on = tile.flags & ON != 0;
        let emit = move |kind: u32| Emit::new(kind, centre);
        match tile.foreground {
            // `14045e71d`, `14045e78c`.
            GAVLE_GOAT if on => {
                out.roll(rolls, &mut self.rand, |rand| (rand.int(0, 3) != 0).then(|| emit(0x252)));
            }
            CRADLE if on => {
                out.roll(rolls, &mut self.rand, |rand| (rand.int(0, 5) == 0).then(|| emit(0x38a)));
            }
            FOUNTAIN if on => {
                // Its big splash when somebody switches it on, `140471397` and `1404713bf`.
                let switched = tile.effect_timer;
                if !switched.is_zero() && self.fountains.insert(index, switched) != Some(switched) {
                    out.once.extend([0x2a0, 0x2a1].map(emit));
                }
                // `14045e856`.
                out.roll(rolls, &mut self.rand, |rand| (rand.int(0, 100) == 0).then(|| emit(0x2a2)));
            }
            // `14045e97e` and `14045e9bc`: two avatars behind the curtain.
            LOVE_CURTAIN => {
                let mut behind = players.values().filter(|p| touches(p, centre));
                let (Some(a), Some(b)) = (behind.next(), behind.next()) else {
                    self.timers.remove(&index);
                    return;
                };
                if self.timed(index, 250.) {
                    let hearts = a.state[1] & b.state[1] & HEARTS != 0;
                    out.once.push(emit(if hearts { 0x3a } else { 0x39 }));
                }
            }
            // `14046277b`. Only drawn as a mannequin when it has its clothes.
            SHINY_MANNEQUIN if tile.extra.is_some() => out.roll(rolls, &mut self.rand, |rand| {
                let x = centre[0] + rand.float(-12., 12.);
                let y = centre[1] + rand.float(-16., 16.);
                (rand.int(0, 20) < 1).then(|| Emit::new(0x5e8, [x, y]))
            }),
            // `140463f96`: about to break, so it shakes and crumbles.
            CRACKED_SLAB if breaking(tile) => {
                let shake = [self.rand.int(-3, 3) as f32, self.rand.int(-1, 1) as f32];
                self.shaken.insert(index, shake);
                out.roll(rolls, &mut self.rand, |rand| (rand.int(0, 10) < 3).then(|| emit(0x98)));
            }
            // `1404649be`: somebody is within five tiles.
            MANSION_DOOR => {
                let near = |p: &Player| {
                    let at = p.center_point();
                    (at[0] - centre[0]).hypot(at[1] - centre[1]) <= 5.5 * 32.
                };
                if players.values().any(near) {
                    self.haunted.insert(index);
                    out.roll(rolls, &mut self.rand, |rand| {
                        (rand.int(0, 40) < 1).then(|| Emit { offset: [0., 16.], ..emit(0x20b) })
                    });
                }
            }
            // `1404755a9`, in the seed colour of item 109.
            POWER_CUBE => {
                if self.timed(index, 400.) {
                    let colour = input.db.records.get(109).map_or(u32::MAX, |item| item.seed_color);
                    out.once.push(Emit { tint: crate::tile_hit_effects::tint(colour), ..emit(0x6c) });
                }
            }
            // RenderSearchLight `1404741d0`.
            LASER_LIGHT => {
                if self.counted(index, ms, 2000.) {
                    out.lasers.push(centre);
                }
            }
            _ => {}
        }
    }

    /// Whether a drawn tile's counter ran out, starting with the first time it is drawn.
    fn counted(&mut self, index: usize, ms: f32, period: f32) -> bool {
        let left = self.counters.entry(index).or_insert(0.);
        let fires = *left < 1.;
        if fires {
            // A frame longer than the period does not queue up more.
            *left = left.max(-period * 0.5) + period;
        }
        *left -= ms;
        fires
    }

    /// Whether a tile's effect timer has run out; if so it starts again.
    fn timed(&mut self, index: usize, period: f32) -> bool {
        match self.timers.entry(index) {
            Entry::Occupied(_) => false,
            Entry::Vacant(timer) => {
                timer.insert(period);
                true
            }
        }
    }

    /// Hands a frame's effects to the particle system.
    pub fn show(&mut self, system: &mut System, started: Started, ms: u32) {
        for emit in started.once {
            system.add(emit);
        }
        for centre in started.lasers {
            system.add_recipe(&laser(ms), Emit::new(0x655, centre));
        }
        self.fog.retain(|index, _| started.fogs.iter().any(|fog| fog.index == *index));
        for fog in started.fogs {
            let kept = self.fog.entry(fog.index).or_insert_with(|| (fog, fog_recipe(fog)));
            if kept.0 != fog {
                *kept = (fog, fog_recipe(fog));
            }
            let side = if fog.flipped { -1. } else { 1. };
            let emit = Emit {
                facing_left: fog.flipped,
                tint: fog.colour(),
                ..Emit::new(0x718, [fog.centre[0] + side, fog.centre[1] + 9.6])
            };
            system.hold_recipe((crate::tile_hit_effects::TILE, fog.index), &kept.1, emit);
        }
    }

    /// Whether the door at `index` fades its other picture in and out (5.63 `140464acf`).
    pub fn haunted(&self, index: usize) -> bool {
        self.haunted.contains(&index)
    }

    /// Moves a slab that is about to break, in world pixels.
    pub fn shake(&self, index: usize) -> [f32; 2] {
        self.shaken.get(&index).copied().unwrap_or_default()
    }
}

impl Fog {
    fn colour(&self) -> [f32; 3] {
        self.tint.map_or([1.; 3], |[r, g, b, _]| [r, g, b].map(|c| f32::from(c) / 255.))
    }
}

/// Stage Fog: AddTileParticles' callbacks `1404789d0` (emitter) and `1404784d0` (particle).
fn fog_recipe(fog: Fog) -> Arc<Recipe> {
    let sheet: Arc<str> = FOG_SHEET.into();
    let side = if fog.flipped { -32. } else { 32. };
    let colour = fog.colour();
    Arc::new(Recipe {
        emitter: Box::new(|v, _| {
            v.particles_per_emission = 5;
            v.particles_to_emit = 1;
            v.inf_particles = true;
            v.inf_life_time = true;
            v.randomize_interval = true;
            (v.interval_min, v.interval_max) = (0.4, 1.);
        }),
        particle: Box::new(move |s, birth, rand| {
            let up = rand.float(0., 10.);
            s.world_pos = [birth.emitter[0] + side * (1 + birth.index) as f32, birth.emitter[1] + up];
            (s.initial_scale, s.final_scale, s.interpolate_scale) = ([1.5, 1.], [0.95; 2], true);
            (s.pulse_rate, s.life_time) = (4000, 4.);
            let y = rand.float(-1., 1.);
            let x = rand.float(-10., 10.);
            (s.initial_velocity, s.final_velocity, s.interpolate_velocity) = ([x, y], [-x, -y], true);
            (s.initial_alpha, s.pulse_alpha, s.min_alpha_for_pulse) = (1., true, 0.);
            s.initial_angle = 0.;
            s.flip_x = rand.int(0, 2) == 0;
            s.flip_y = rand.int(0, 2) == 0;
            s.initial_rgb = colour;
            s.anim_frames = vec![[3 + rand.int(0, 2), 19]];
            s.texture = Some(sheet.clone());
            s.cell = [32.; 2];
        }),
        ..Recipe::new(0x718)
    })
}

/// Three beams of a Laser Light that swing to one side and back, `140478990` (emitter) and
/// `1404556c0` (particle). The side changes with the second it starts in.
fn laser(ms: u32) -> Arc<Recipe> {
    let sheet: Arc<str> = LASER_SHEET.into();
    let side = if ms / 1000 % 2 == 0 { 50. } else { -50. };
    Arc::new(Recipe {
        emitter: Box::new(|v, _| v.particles_per_emission = 3),
        particle: Box::new(move |s, birth, _| {
            s.life_time = 1.02;
            s.world_pos[1] -= 3.;
            // The original really takes the height in the world for the size.
            let height = s.world_pos[1] / 64.;
            s.initial_scale = [height * 0.1 + 1., height + 0.5];
            let swing = match birth.index {
                0 => vec![(0., 0.), (0.5, side), (1., 0.)],
                1 => vec![(0., 0.), (0.25, 50.), (0.75, -50.), (1., 0.)],
                2 => vec![(0., 0.), (0.5, -side), (1., 0.)],
                _ => Vec::new(),
            };
            if !swing.is_empty() {
                let keys = swing.into_iter().map(|(at, angle)| (at, [angle, 0., 0., 0.])).collect();
                s.curves.push(Curve { field: Field::Angle, keys });
            }
            s.render_alignment = DOWN_CENTER;
            s.anim_frames = vec![[8, 12]];
            s.texture = Some(sheet.clone());
            s.cell = [64.; 2];
        }),
        ..Recipe::new(0x655)
    })
}

/// `140477630`: a machine reaches five tiles to the side it faces, so it runs a little longer
/// than the tile itself is seen.
fn fogs(input: &Input, out: &mut Started) {
    let world = input.world;
    let width = world.width as usize;
    let [columns, rows] = visible(input);
    let wide = columns.start.saturating_sub(FOG_TILES)..(columns.end + FOG_TILES).min(width);
    for row in rows {
        for column in wide.clone() {
            let index = row * width + column;
            let Some(tile) = world.tiles.get(index) else { continue };
            if tile.foreground != STAGE_FOG || tile.flags & ON == 0 {
                continue;
            }
            let flipped = tile.flags & FLIPPED != 0;
            let seen = if flipped { column >= columns.start } else { column < columns.end };
            if seen {
                out.fogs.push(Fog {
                    index: index as u32,
                    centre: [column as f32 * 32. + 16., row as f32 * 32. + 16.],
                    flipped,
                    tint: crate::tile_visuals::paint_color(tile.flags),
                });
            }
        }
    }
}

/// `Tile::DoesWorldRectCollide` with an avatar's rectangle.
fn touches(player: &Player, centre: [f32; 2]) -> bool {
    (0..2).all(|i| {
        let start = player.position[i];
        start < centre[i] + 16. && start + player.size[i] > centre[i] - 16.
    })
}

/// `m_otherData` of a slab is 2.
fn breaking(tile: &Tile) -> bool {
    matches!(&tile.extra, Some(TileExtra::Known { kind: 73, bytes }) if bytes.starts_with(&[2, 0, 0, 0]))
}

/// The tiles a field node was linked to, as map indices.
fn links(tile: &Tile) -> Vec<usize> {
    match &tile.extra {
        Some(TileExtra::Known { kind: 67, bytes }) => bytes
            .get(8..)
            .unwrap_or_default()
            .chunks_exact(4)
            .map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize)
            .collect(),
        _ => Vec::new(),
    }
}

/// Containment fields: four nodes that are each other's nearest make a square of beams, and
/// any other node shoots at the ones it is linked to.
#[derive(Default)]
struct Fields {
    /// The switched-on nodes that the groups were made from.
    nodes: Vec<usize>,
    /// Corners in the order the beams follow.
    groups: Vec<[usize; 4]>,
    /// Seconds until the world is searched again.
    wait: f32,
}

impl Fields {
    /// `140458140`.
    fn advance(&mut self, input: &Input, timers: &mut HashMap<usize, f32>, rand: &mut Rand, out: &mut Vec<Emit>) {
        self.wait -= input.dt;
        if self.wait <= 0. {
            self.wait = 0.1;
            self.search(input.world);
        }
        let world = input.world;
        let shoot =
            |from: usize, to: usize| Emit { target: middle(world, to), ..Emit::new(0x3e, middle(world, from)) };
        for group in &self.groups {
            for (i, &corner) in group.iter().enumerate() {
                if let Entry::Vacant(timer) = timers.entry(corner) {
                    timer.insert(FIELD_MS);
                    out.push(shoot(corner, group[(i + 1) % 4]));
                }
            }
        }
        for &node in &self.nodes {
            if timers.contains_key(&node) || self.groups.iter().any(|group| group.contains(&node)) {
                continue;
            }
            let linked = world.tiles.get(node).map(links).unwrap_or_default();
            if linked.is_empty() {
                continue;
            }
            let other = linked[rand.int(0, linked.len().min(0x7fff) as i32) as usize];
            let lit = world.tiles.get(other).is_some_and(|t| t.flags & ON != 0);
            if lit && distance(world, node, other) <= REACH {
                timers.insert(node, rand.int(500, 3000) as f32);
                out.push(shoot(node, other));
            }
        }
    }

    fn search(&mut self, world: &World) {
        let lit = |t: &Tile| t.foreground == FIELD_NODE && t.flags & ON != 0;
        let nodes: Vec<usize> =
            world.tiles.iter().enumerate().filter(|(_, t)| lit(t)).map(|(i, _)| i).take(MOST_NODES).collect();
        if nodes != self.nodes {
            self.groups = groups(world, &nodes);
            self.nodes = nodes;
        }
    }
}

fn middle(world: &World, index: usize) -> [f32; 2] {
    let width = (world.width as usize).max(1);
    [(index % width) as f32 * 32. + 16., (index / width) as f32 * 32. + 16.]
}
fn distance(world: &World, a: usize, b: usize) -> f32 {
    let (a, b) = (middle(world, a), middle(world, b));
    (b[0] - a[0]).hypot(b[1] - a[1])
}

/// `World::GetContainmentNodeGroups` (5.43 `140d0ab10`, unverified in 5.63): four nodes that
/// each have the other three as their nearest. A group takes its nodes out of the next search.
fn groups(world: &World, nodes: &[usize]) -> Vec<[usize; 4]> {
    let mut free = nodes.to_vec();
    let mut found = Vec::new();
    loop {
        let near: Vec<[usize; 4]> = free.iter().filter_map(|&node| nearest(world, node, &free)).collect();
        let same = |a: &[usize; 4], b: &[usize; 4]| a.iter().all(|node| b.contains(node));
        let before = found.len();
        for (i, group) in near.iter().enumerate() {
            if near[i + 1..].iter().filter(|other| same(group, other)).count() == 3 {
                found.push(corners(world, *group));
            }
        }
        if found.len() == before {
            return found;
        }
        free.retain(|node| !found.iter().any(|group| group.contains(node)));
    }
}

/// A node and the three nearest to it.
fn nearest(world: &World, node: usize, all: &[usize]) -> Option<[usize; 4]> {
    let mut near: Vec<(f32, usize)> = all
        .iter()
        .filter(|&&other| other != node)
        .map(|&other| (distance(world, node, other), other))
        .filter(|(far, _)| *far <= REACH)
        .collect();
    near.sort_by(|a, b| a.0.total_cmp(&b.0));
    (near.len() >= 3).then(|| [node, near[0].1, near[1].1, near[2].1])
}

/// The way round: the node whose direction lies between the other two is opposite the first.
fn corners(world: &World, [first, a, b, c]: [usize; 4]) -> [usize; 4] {
    let from = middle(world, first);
    // The angle to the right, without its side: 0 to 180 degrees.
    let angle = |node: usize| {
        let to = middle(world, node);
        let (x, y) = (to[0] - from[0], to[1] - from[1]);
        (x / x.hypot(y)).clamp(-1., 1.).acos()
    };
    let (x, y, z) = (angle(a), angle(b), angle(c));
    let between = |v: f32, p: f32, q: f32| p <= v && v < q || q <= v && v < p;
    if between(x, y, z) {
        [first, b, a, c]
    } else if between(y, x, z) {
        [first, a, b, c]
    } else {
        // The original has no answer for equal angles and shoots at the world's corner.
        [first, a, c, b]
    }
}

#[cfg(test)]
#[path = "tile_emitters_tests.rs"]
mod tests;
