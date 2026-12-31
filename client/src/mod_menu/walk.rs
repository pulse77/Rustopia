//! Walking routes: how to get to a tile with the keys a player has.
//!
//! [`find`] searches over what the avatar can really do. Every move is tried out on a
//! [`Rehearsal`], a copy of the avatar run by the game's own controller, so run-ups, short and
//! high jumps, steering in the air, air jumps, water, ice, springs and being hurt work as they
//! do in play. Places are told apart by position, speed and what jumps are left, not just by
//! tile. The search is A*, led by a [`Guide`]. It starts with moves of a few updates and
//! repeats a place with shorter ones if those do not get through, down to single updates.
//!
//! The result is the keys for every update. [`Walk`] plays them back with the same time
//! step, so the avatar does exactly what was tried out.
use super::pathfind::key;
use crate::avatar::controls::HurtResponse;
use crate::avatar::rehearsal::{MoveState, Outcome, Rehearsal};
use crate::avatar::{
    Danger, Input, Player, Script, collides_ignoring_one_way, floor_tile, overlaps_solid, tile_danger,
};
use crate::items::ItemDatabase;
use crate::world::World;
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};
use std::hash::{BuildHasherDefault, Hasher};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

const TILE: f32 = 32.;
/// The item action of portals.
const PORTAL: u8 = 26;
/// Seconds that being hurt is worth avoiding, and that a jump is.
const HURT_COST: f32 = 4.;
const JUMP_COST: f32 = 0.12;
/// How much longer a moment feels where staying kills.
const DEADLINE_COST: f32 = 10.;
/// A known place is worth another look if the avatar gets there this many seconds sooner.
const SOONER: f32 = 0.1;

/// How finely moves are cut and places are told apart.
struct Detail {
    /// Seconds between two choices on the ground and in the air.
    ground: f32,
    air: f32,
    /// Two states are the same place within this many pixels and pixels per second.
    place: f32,
    speed: [f32; 2],
    /// How much more the guide counts than the way already gone. Above 1 the search hurries
    /// towards the target and may settle for a slightly slower route.
    hurry: f32,
    /// Share of the work.
    share: f32,
}

const DETAILS: [Detail; 4] = [
    Detail { ground: 0.066, air: 0.1, place: 16., speed: [130., 130.], hurry: 1.6, share: 0.4 },
    Detail { ground: 0.034, air: 0.066, place: 8., speed: [90., 70.], hurry: 3., share: 0.3 },
    Detail { ground: 0.017, air: 0.034, place: 4., speed: [60., 35.], hurry: 8., share: 0.2 },
    Detail { ground: 0.017, air: 0.017, place: 2., speed: [30., 18.], hurry: 30., share: 0.1 },
];
/// The place in `Search::spent` of roaming, its share of the work and the finest moves it makes.
const ROAM: usize = DETAILS.len();
const ROAM_SHARE: f32 = 0.4;
const ROAM_DETAIL: usize = 1;
/// A hit puts roaming off as much as this many visits: a quarter more work, far fewer hits.
const ROAM_HIT: u32 = 5;
/// Hits that the server lets an avatar take. It forgets them after `HEALS` milliseconds without
/// one. A movement packet reports one hit, and there are `PACKET` milliseconds between two. An
/// avatar that absorbs hits reports one for each `FLASH`.
const MOST_HITS: u8 = 4;
const HEALS: u64 = 3000;
const PACKET: u64 = 200;
const FLASH: u64 = 400;
/// The longest move, in updates.
const LONGEST: u16 = 300;

/// What each tile means to an avatar passing through or standing above it.
struct Ground {
    width: i32,
    height: i32,
    /// The point between the feet can be in this tile.
    open: Vec<bool>,
    /// Moving right, left or up is stopped by a one-way tile.
    stops: Vec<[bool; 3]>,
    /// Rows a jump from here can gain; `None` where nothing carries the avatar.
    lift: Vec<Option<u8>>,
    /// Walking into this tile takes the avatar somewhere else.
    portal: Vec<bool>,
    /// Staying in this tile kills.
    deadline: Vec<bool>,
    /// Something here or just below throws the avatar, higher if the jump key is down.
    throws: Vec<bool>,
    /// Pixels that the water anywhere above here can add to a rise.
    water: Vec<f32>,
    /// Rows that the air jumps of one landing gain.
    air: u8,
    /// Pixels that one jump gains.
    jump: f32,
}

/// No jump gains more rows than this; it also stands for "as many as you like".
const MOST_ROWS: u8 = 60;

/// Rows that a rise by so many pixels gains at most, from the floor of a tile.
fn rows(rise: f32) -> u8 {
    ((rise - 31.) / TILE).ceil().clamp(0., MOST_ROWS as f32) as u8
}

impl Ground {
    fn new(r: &Rehearsal, world: &World, items: &ItemDatabase, dt: f32) -> Self {
        let body = r.body();
        let (width, height) = (world.width as i32, world.height as i32);
        let count = (width * height) as usize;
        let ghost = body.state[0] & 1 != 0 || body.controls.noclip;
        let tuning = body.controls.tuning;
        let jump = r.rise(r.jump_speed(), world, dt);
        let air = r.granted_air_jumps() as f32 * jump.min(1e6);
        let mut ground = Self {
            width,
            height,
            open: vec![false; count],
            stops: vec![[false; 3]; count],
            lift: vec![None; count],
            portal: vec![false; count],
            deadline: vec![false; count],
            throws: vec![false; count],
            water: vec![0.; count],
            air: (air / TILE).ceil().min(MOST_ROWS as f32) as u8,
            jump: jump.min(1e6),
        };
        // How high the avatar gets from standing on a tile, and from touching it.
        let mut carries = vec![f32::NEG_INFINITY; count];
        let mut around = vec![f32::NEG_INFINITY; count];
        let mut throws = vec![false; count];
        for i in 0..count {
            let tile = &world.tiles[i];
            let item = items.records.get(tile.foreground as usize);
            let (kind, action) = item.map_or((0, 0), |item| (item.collision_type, item.action));
            let danger = r.suffers(tile_danger(world, items, i));
            let solid = collides_ignoring_one_way(world, i, kind, body.user_id).unwrap_or(true);
            let mirrored = tile.flags & 0x20 != 0;
            ground.open[i] = ghost || !solid && danger != Danger::Lethal;
            ground.stops[i] =
                if ghost { [false; 3] } else { [kind == 5 && mirrored, kind == 5 && !mirrored, kind == 7] };
            ground.portal[i] = action == PORTAL && body.controls.contact.portals;
            ground.deadline[i] = body.controls.contact.lethal && crate::hazards::kills_in_time(world, i);
            throws[i] = matches!(danger, Danger::Hurt | Danger::Bounce);
            if (solid || kind == 2) && danger != Danger::Lethal {
                carries[i] = jump;
            }
            around[i] = match (danger, action) {
                (Danger::Hurt, _) => jump.max(r.hurt_rise(world, dt)),
                // A jelly throws harder the faster the avatar falls on it.
                (Danger::Bounce, 108) => r.jelly_rise(world, dt),
                (Danger::Bounce, _) => r.rise(tuning.spring_speed.max(tuning.bumper_speed), world, dt),
                _ => around[i],
            };
            if ground.open[i] {
                let above = |dx: i32| ground.index([i as i32 % width + dx, i as i32 / width - 1]);
                let most = (-1..=1).filter_map(above).map(|i| ground.water[i]).fold(0., f32::max);
                ground.water[i] = most;
            }
            if tile.flags & crate::tile_visuals::WATER != 0 && !body.controls.surfaces.ignore_water {
                ground.water[i] += TILE * (1. - tuning.water_scale.clamp(0., 1.));
                let stroke = r.rise(tuning.weak_jump_speed / tuning.water_scale.max(0.05).sqrt(), world, dt);
                around[i] = around[i].max(jump).max(stroke);
            }
            if matches!(tile.foreground, 0x1f10 | 0x1a5c | crate::avatar::SLINGSHOT_BLOCK) {
                around[i] = around[i].max(r.rise(r.jump_speed() * 1.7, world, dt));
            }
            if action == 145 && r.climbs(items) || tile.foreground == 4700 {
                around[i] = around[i].max(jump);
            }
        }
        let free = jump.is_infinite() || r.granted_air_jumps() == u8::MAX;
        for y in 0..height {
            for x in 0..width {
                let near = |down: std::ops::RangeInclusive<i32>| {
                    let tiles = down.flat_map(|dy| (-1..=1).map(move |dx| [x + dx, y + dy]));
                    tiles.filter_map(|t| ground.index(t))
                };
                let i = (y * width + x) as usize;
                let floor = if y + 1 == height { jump } else { f32::NEG_INFINITY };
                let floor = near(1..=1).map(|i| carries[i]).fold(floor, f32::max);
                let lift = near(-1..=1).map(|i| around[i]).fold(floor, f32::max);
                let thrown = near(-1..=2).any(|i| throws[i]);
                ground.throws[i] = thrown;
                ground.lift[i] =
                    if free { Some(MOST_ROWS) } else { (lift > 0.).then(|| rows(lift + air + ground.water[i])) };
            }
        }
        ground
    }
    fn is_portal(world: &World, items: &ItemDatabase, t: [i32; 2]) -> bool {
        action(world, items, (t[1] * world.width as i32 + t[0]) as usize) == PORTAL
    }
    fn index(&self, t: [i32; 2]) -> Option<usize> {
        (t[0] >= 0 && t[1] >= 0 && t[0] < self.width && t[1] < self.height).then(|| (t[1] * self.width + t[0]) as usize)
    }
}

/// Where the avatar can stand unharmed with the middle of its feet in tile `t`.
fn standing_place(world: &World, items: &ItemDatabase, r: &Rehearsal, t: [i32; 2]) -> Option<[f32; 2]> {
    let (size, user) = (r.body().size, r.body().user_id);
    let y = (t[1] + 1) as f32 * TILE - size[1];
    let lingers = r.body().controls.contact.lethal;
    // From the middle of the tile outwards.
    (0..TILE as i32).map(|i| (i + 1) / 2 * if i % 2 == 0 { 1 } else { -1 }).find_map(|off| {
        let at = [t[0] as f32 * TILE + ((TILE - size[0]) * 0.5).floor() + off as f32, y];
        let inside = at[0] >= 0. && at[1] >= 0. && at[0] + size[0] <= world.width as f32 * TILE;
        if !inside || overlaps_solid(world, items, at, size, user).unwrap_or(true) {
            return None;
        }
        floor_tile(world, items, at, size, user).ok().flatten()?;
        let columns = (at[0] / TILE) as i32..=((at[0] + size[0] - 1.) / TILE) as i32;
        let touched = columns.flat_map(|x| [[x, t[1]], [x, t[1] + 1]]);
        let harmless = |[x, y]: [i32; 2]| {
            let i = (y * world.width as i32 + x) as usize;
            i >= world.tiles.len()
                || r.suffers(tile_danger(world, items, i)) == Danger::None
                    && !(lingers && y == t[1] && crate::hazards::kills_in_time(world, i))
        };
        touched.into_iter().all(harmless).then_some(at)
    })
}

/// The tile to walk to for a click on `target`: the floor below it, or the nearest place to
/// stand when the click is on a block. Of two equally near ones the upper is taken.
pub fn goal(world: &World, items: &ItemDatabase, player: &Player, target: [i32; 2]) -> Option<[i32; 2]> {
    let (width, height) = (world.width as i32, world.height as i32);
    let r = Rehearsal::new(player, world);
    let stands = |t: [i32; 2]| standing_place(world, items, &r, t).is_some();
    let solid = |t: [i32; 2]| {
        let i = (t[1] * width + t[0]) as usize;
        let kind = items.records.get(world.tiles[i].foreground as usize).map_or(0, |item| item.collision_type);
        collides_ignoring_one_way(world, i, kind, player.user_id).unwrap_or(true)
    };
    if target[0] < 0 || target[1] < 0 || target[0] >= width || target[1] >= height {
        return None;
    }
    let portals = player.controls.contact.portals;
    if portals && action(world, items, (target[1] * width + target[0]) as usize) == PORTAL {
        return Some(target);
    }
    // On a platform, not on the floor below it.
    let above = [target[0], target[1] - 1];
    let platform = world
        .tiles
        .get((target[1] * width + target[0]) as usize)
        .is_some_and(|tile| items.records.get(tile.foreground as usize).is_some_and(|item| item.collision_type == 2));
    if platform && target[1] > 0 && stands(above) {
        return Some(above);
    }
    let below = (target[1]..height).map(|y| [target[0], y]).take_while(|&t| !solid(t)).find(|&t| stands(t));
    below.or_else(|| {
        let tiles = (0..height).flat_map(|y| (0..width).map(move |x| [x, y]));
        let distance = |t: [i32; 2]| (t[0] - target[0]).pow(2) + (t[1] - target[1]).pow(2);
        let mut near: Vec<_> = tiles.map(|t| (distance(t), t[1], t)).collect();
        near.sort_unstable();
        near.into_iter().map(|(_, _, t)| t).find(|&t| stands(t))
    })
}

fn action(world: &World, items: &ItemDatabase, index: usize) -> u8 {
    let item = world.tiles.get(index).and_then(|tile| items.records.get(tile.foreground as usize));
    item.map_or(0, |item| item.action)
}

/// The least time from anywhere to the target if walls and the height of jumps were all that
/// mattered. It never rules out a place that the avatar can really get to the target from.
struct Guide {
    levels: usize,
    /// By tile, then by how many rows the avatar can still rise.
    cost: Vec<f32>,
}

impl Guide {
    /// The way as the crow flies, for a target that no way leads to.
    fn straight(ground: &Ground, target: [i32; 2], limit: f32) -> Self {
        let tiles = (0..ground.height).flat_map(|y| (0..ground.width).map(move |x| [x, y]));
        let away = |t: [i32; 2]| ((t[0] - target[0]) as f32).hypot((t[1] - target[1]) as f32);
        Self { levels: 1, cost: tiles.map(|t| away(t) * TILE / limit.max(1.)).collect() }
    }
    fn new(ground: &Ground, target: [i32; 2], limit: f32) -> Self {
        let levels = ground.lift.iter().flatten().copied().max().unwrap_or(0).max(ground.air) as usize + 1;
        let mut guide = Self { levels, cost: vec![f32::INFINITY; ground.open.len() * levels] };
        let mut open = BinaryHeap::new();
        let Some(goal) = ground.index(target) else { return guide };
        for up in 0..levels {
            guide.cost[goal * levels + up] = 0.;
            open.push(Reverse((0u32, goal * levels + up)));
        }
        let (across, rise, fall) = (TILE / limit.max(1.), TILE / 450., TILE / 400.);
        let air = ground.air as usize;
        while let Some(Reverse((bits, at))) = open.pop() {
            let cost = f32::from_bits(bits);
            if cost > guide.cost[at] {
                continue;
            }
            let (tile, up) = (at / levels, at % levels);
            let [x, y] = [tile as i32 % ground.width, tile as i32 / ground.width];
            let mut from = |tile: usize, up: usize, step: f32| {
                let i = tile * levels + up;
                let total = cost + step;
                if total < guide.cost[i] {
                    guide.cost[i] = total;
                    open.push(Reverse((total.to_bits(), i)));
                }
            };
            if ground.lift[tile].is_some_and(|rows| rows as usize == up) {
                (0..up).for_each(|less| from(tile, less, 0.));
            }
            for dx in -1..=1 {
                for dy in -1..=1 {
                    // The avatar comes from there, moving by (-dx, -dy).
                    let Some(there) = ground.index([x + dx, y + dy]).filter(|&i| (dx, dy) != (0, 0) && ground.open[i])
                    else {
                        continue;
                    };
                    let stopped = |i: usize| {
                        let [right, left, upward] = ground.stops[i];
                        dx < 0 && right || dx > 0 && left || dy > 0 && upward
                    };
                    if dx != 0 && dy != 0 {
                        let corner = [[x + dx, y], [x, y + dy]];
                        if !corner.into_iter().any(|t| ground.index(t).is_some_and(|i| ground.open[i])) {
                            continue;
                        }
                    } else if stopped(there) || stopped(tile) {
                        continue;
                    }
                    let side = if dx == 0 { 0. } else { across };
                    match dy {
                        0 => from(there, up, side),
                        1 if up + 1 < levels => from(there, up + 1, side.max(rise)),
                        // Falling uses up the jump, but not the air jumps.
                        -1 if up < air => from(there, up, side.max(fall)),
                        -1 if up == air => (air..levels).for_each(|up| from(there, up, side.max(fall))),
                        _ => {}
                    }
                }
            }
        }
        guide
    }
}

/// The keys of one move, all held for `updates`.
#[derive(Clone, Copy, Debug, Default)]
struct Keys {
    side: i8,
    jump: bool,
    /// The jump key goes down with the move; it is let go for one update first if it was held.
    press: bool,
    lift: bool,
    updates: u16,
}

impl Keys {
    fn inputs(self) -> impl Iterator<Item = Input> + Clone {
        let (left, right) = (self.side < 0, self.side > 0);
        let first = self.lift.then_some(Input { left, right, ..Input::default() });
        let held = (0..self.updates - u16::from(self.lift)).map(move |i| {
            let jump_pressed = self.press && i == 0;
            Input { left, right, jump: self.jump, jump_pressed }
        });
        first.into_iter().chain(held)
    }
}

struct Node {
    state: MoveState,
    time: f32,
    parent: u32,
    keys: Keys,
    /// The details at which its moves have been tried, one bit each.
    looked: u8,
    past: Past,
}

/// What the way to a place has brought that the avatar itself does not show.
#[derive(Clone, Copy, Default)]
struct Past {
    /// The portal where the way starts, until the avatar leaves it: only then it works again.
    portal: Option<u32>,
    hits: u8,
    /// When the last of them is reported.
    hit_at: u64,
}

impl Past {
    /// The hits that the server still remembers.
    fn recent(&self, now: u64) -> u8 {
        if now.saturating_sub(self.hit_at) > HEALS { 0 } else { self.hits }
    }
    /// Counts being hurt. Returns whether that is one more hit.
    fn hit(&mut self, now: u64, absorbed: bool) -> bool {
        let known = self.hit_at + if absorbed { FLASH - 1 } else { 0 };
        if self.hits > 0 && now <= known {
            return false;
        }
        let at = if self.hits == 0 || absorbed { now } else { now.max(self.hit_at + PACKET) };
        self.hits = if self.hits > 0 && at - self.hit_at <= HEALS { self.hits + 1 } else { 1 };
        self.hit_at = at;
        true
    }
}

/// Keys are already well mixed numbers.
#[derive(Default)]
struct Mixed(u64);
impl Hasher for Mixed {
    fn finish(&self) -> u64 {
        self.0
    }
    fn write(&mut self, bytes: &[u8]) {
        bytes.iter().for_each(|&b| self.write_u64(b.into()));
    }
    fn write_u64(&mut self, n: u64) {
        self.0 = (self.0 ^ n).wrapping_mul(0x9e37_79b9_7f4a_7c15);
        self.0 ^= self.0 >> 32;
    }
}

/// A route: the keys for every update and where each update leaves the avatar.
#[derive(Clone, Debug, Default)]
pub struct Plan {
    pub dt: f32,
    pub inputs: Vec<Input>,
    pub places: Vec<[f32; 2]>,
    /// False if it only gets as close as possible.
    pub arrives: bool,
}

struct Search<'a> {
    world: &'a World,
    items: &'a ItemDatabase,
    r: Rehearsal,
    dt: f32,
    ground: Ground,
    guide: Guide,
    target: [i32; 2],
    /// Nothing stands still in the target, so passing through is enough.
    restless: bool,
    /// The target is a portal: it works as soon as the middle of the avatar is in it.
    portal: Option<usize>,
    nodes: Vec<Node>,
    /// What is still to be looked at, for each detail.
    open: [BinaryHeap<Reverse<(u32, u32)>>; 4],
    /// The same states with the least visited tiles first. A place that only looks close to the
    /// target would otherwise keep the search busy for long.
    roam: BinaryHeap<Reverse<(u32, u32, u32)>>,
    visits: Vec<u32>,
    /// Updates tried at each detail, and while roaming.
    spent: [usize; 5],
    /// Best time to each place at each detail.
    seen: HashMap<u64, f32, BuildHasherDefault<Mixed>>,
    /// No way leads to the target, whatever the avatar can do.
    cut_off: bool,
    /// The place to rest that is nearest to the target so far.
    nearest: (f32, u32),
}

impl<'a> Search<'a> {
    /// A search from where `r` is to where the avatar rests in tile `target`.
    fn new(r: Rehearsal, world: &'a World, items: &'a ItemDatabase, target: [i32; 2], dt: f32, past: Past) -> Self {
        let ground = Ground::new(&r, world, items, dt);
        let limit = r.body().pace()[0] * r.body().controls.tuning.speed_scale;
        let mut guide = Guide::new(&ground, target, limit);
        let start = ground.index(key(r.body().position, r.body().size));
        let cut_off = start.is_none_or(|i| guide.cost[(i + 1) * guide.levels - 1] == f32::INFINITY);
        if cut_off {
            guide = Guide::straight(&ground, target, limit);
        }
        let belt = ground.index(target).is_some_and(|i| action(world, items, i) == 60);
        let mut search = Self {
            restless: belt || r.runs_on(),
            portal: ground.index(target).filter(|&i| ground.portal[i]),
            world,
            items,
            r,
            dt,
            ground,
            guide,
            target,
            nodes: Vec::new(),
            open: Default::default(),
            roam: BinaryHeap::new(),
            visits: vec![0; world.tiles.len()],
            spent: [0; 5],
            seen: HashMap::default(),
            cut_off,
            nearest: (f32::INFINITY, 0),
        };
        let state = search.r.move_state();
        let portal = search.centre().filter(|&i| search.ground.portal[i]).map(|i| i as u32);
        let past = Past { portal, ..past };
        search.add(state, 0., u32::MAX, Keys::default(), past, 0);
        search
    }
    fn size(&self) -> [f32; 2] {
        self.r.body().size
    }
    /// Seconds from this state to the target at the very least.
    fn remaining(&self, s: &MoveState) -> f32 {
        let feet = s.position[1] + self.size()[1] - 1.;
        let Some(tile) = self.ground.index(key(s.position, self.size())) else { return f32::INFINITY };
        let lift = if s.grounded { self.ground.lift[tile] } else { None };
        let up = lift.map_or_else(
            || {
                let rise = self.r.rise_from(s, self.world, self.dt) + self.ground.water[tile];
                let rise = rise + self.ground.jump * s.air_jumps() as f32 + 8.;
                let gained = (feet / TILE).floor() - ((feet - rise) / TILE).floor();
                gained.min(MOST_ROWS as f32) as usize
            },
            |rows| rows as usize,
        );
        self.guide.cost[tile * self.guide.levels + up.min(self.guide.levels - 1)]
    }
    /// A number for the place that a state belongs to. Two places practically never share one.
    fn place(&self, s: &MoveState, hits: u8, detail: usize) -> u64 {
        let d = &DETAILS[detail];
        let bin = |v: f32, size: f32| (v / size).round() as i32;
        let x = bin(s.position[0], if s.grounded { d.place * 0.5 } else { d.place });
        let y = bin(s.position[1], d.place);
        let [vx, vy] = [bin(s.velocity[0], d.speed[0]) as i16, bin(s.velocity[1], d.speed[1]) as i16];
        let pair = |a: u32, b: u32| u64::from(a) << 32 | u64::from(b);
        let mut mixed = Mixed::default();
        mixed.write_u64(pair(x as u32, y as u32));
        mixed.write_u64(pair(vx as u16 as u32, vy as u16 as u32));
        mixed.write_u64(pair(u32::from(hits) << 8 | detail as u32, s.mode()));
        mixed.finish()
    }
    /// Keeps a state that `self.r` has just reached, unless its place is known already.
    fn add(&mut self, state: MoveState, time: f32, parent: u32, keys: Keys, past: Past, detail: usize) -> Option<u32> {
        let left = self.remaining(&state);
        if left == f32::INFINITY && parent != u32::MAX {
            return None;
        }
        let id = self.nodes.len() as u32;
        // A gap that only fine moves get through leads to places that coarse ones can take on from.
        let hits = past.recent(state.clock_ms);
        if !self.queue(id, &state, hits, time, left, 0..detail + 1) {
            return None;
        }
        self.nodes.push(Node { state, time, parent, keys, looked: 0, past });
        let tile = self.ground.index(key(state.position, self.size())).unwrap_or(0);
        let visits = self.visits[tile] + ROAM_HIT * u32::from(hits);
        self.roam.push(Reverse((visits, left.to_bits(), id)));
        self.visits[tile] += 1;
        Some(id)
    }
    /// Lines a state up for the coarsest of `details` that does not know its place yet.
    fn queue(
        &mut self,
        id: u32,
        state: &MoveState,
        hits: u8,
        time: f32,
        left: f32,
        details: std::ops::Range<usize>,
    ) -> bool {
        for detail in details {
            if !self.is_known(state, hits, time, detail) {
                self.seen.insert(self.place(state, hits, detail), time);
                let total = time + DETAILS[detail].hurry * left;
                self.open[detail].push(Reverse((total.to_bits(), id)));
                return true;
            }
        }
        false
    }
    /// Whether the avatar gets there about as soon with no more hits than these.
    fn is_known(&self, state: &MoveState, hits: u8, time: f32, detail: usize) -> bool {
        let seen = |hits| self.seen.get(&self.place(state, hits, detail));
        (0..=hits).filter_map(seen).any(|known| time + SOONER > *known)
    }
    /// The tile that the middle of the avatar is in.
    fn centre(&self) -> Option<usize> {
        self.ground.index(self.r.body().center_point().map(|v| (v / TILE).floor() as i32))
    }
    /// Looks at the next most promising place. Returns the last state of a route that arrives,
    /// or `Err` when there is nowhere left to look.
    fn look(&mut self) -> Result<Option<u32>, ()> {
        // Whichever is furthest behind its share of the work.
        let owed = |d: usize| self.spent[d] as f32 / if d == ROAM { ROAM_SHARE } else { DETAILS[d].share };
        let waiting = |&d: &usize| if d == ROAM { !self.roam.is_empty() } else { !self.open[d].is_empty() };
        let turn = (0..=ROAM).filter(waiting).min_by(|&a, &b| owed(a).total_cmp(&owed(b))).ok_or(())?;
        let (id, detail) = if turn == ROAM {
            let Some(Reverse((_, _, id))) = self.roam.pop() else { return Err(()) };
            (id, (self.nodes[id as usize].looked.trailing_ones() as usize).min(ROAM_DETAIL))
        } else {
            let Some(Reverse((_, id))) = self.open[turn].pop() else { return Err(()) };
            (id, turn)
        };
        let node = &mut self.nodes[id as usize];
        let (state, time, hits) = (node.state, node.time, node.past.recent(node.state.clock_ms));
        let first = node.looked & 1 << detail == 0;
        node.looked |= 1 << detail;
        let left = self.remaining(&state);
        if first && state.grounded && left < self.nearest.0 {
            self.r.go_back(&state);
            if let Some(rest) = self.come_to_rest(id, time) {
                self.nearest = (left, rest);
            }
        }
        if turn != ROAM {
            self.queue(id, &state, hits, time, left, detail + 1..DETAILS.len());
        }
        if !first {
            return Ok(None);
        }
        let before: usize = self.spent.iter().sum();
        let found = self.try_all(id, &state, time, detail);
        let after: usize = self.spent.iter().sum();
        if turn == ROAM {
            self.spent[detail] -= after - before;
            self.spent[ROAM] += after - before;
        }
        Ok(found)
    }
    fn try_all(&mut self, id: u32, state: &MoveState, time: f32, detail: usize) -> Option<u32> {
        self.r.go_back(state);
        // Whether holding the jump key pays off even without a jump.
        let thrown = !state.grounded && self.ground.index(self.tile()).is_some_and(|i| self.ground.throws[i]);
        let useful = thrown || self.r.holds_jump();
        let holds = state.holding() && (useful || !state.grounded && state.velocity[1] < 0.);
        let presses = self.r.can_jump(self.world) || useful && !state.holding();
        let span = if state.grounded { DETAILS[detail].ground } else { DETAILS[detail].air };
        let updates = (span / self.dt).round().max(1.) as u16;
        let past = self.nodes[id as usize].past;
        if detail == 0 && state.grounded && past.recent(state.clock_ms) > 0 {
            // The server forgets the hits if the avatar waits.
            let wait = (past.hit_at + HEALS - state.clock_ms) as f32 / 1000. + 2. * self.dt;
            let mut rested = *state;
            rested.velocity = [0.; 2];
            if !self.is_known(&rested, 0, time + wait, detail) {
                let keys = Keys { updates: ((wait / self.dt).ceil() as u16).min(LONGEST), ..Keys::default() };
                if let Some(found) = self.try_out(id, state, time, keys, detail) {
                    return Some(found);
                }
            }
        }
        for side in [-1, 0, 1] {
            for jump in [Some(false), holds.then_some(true)].into_iter().flatten() {
                let keys = Keys { side, jump, updates, ..Keys::default() };
                if let Some(found) = self.try_out(id, state, time, keys, detail) {
                    return Some(found);
                }
            }
            if presses {
                let lift = state.jump_held;
                let keys = Keys { side, jump: true, press: true, lift, updates: updates + u16::from(lift) };
                if let Some(found) = self.try_out(id, state, time, keys, detail) {
                    return Some(found);
                }
            }
        }
        None
    }
    fn try_out(&mut self, id: u32, from: &MoveState, time: f32, keys: Keys, detail: usize) -> Option<u32> {
        self.r.go_back(from);
        let mut cost = time + if keys.press { JUMP_COST } else { 0. };
        let mut before = *from;
        let mut past = self.nodes[id as usize].past;
        let mut done = 0;
        let mut inputs = keys.inputs();
        let held = Input { jump_pressed: false, ..inputs.clone().last().unwrap_or_default() };
        let here = self.place(from, past.recent(from.clock_ms), detail);
        let mut stuck = keys.press;
        loop {
            // A slow start needs more time to get anywhere.
            let slow =
                |s: &Self| !stuck && done < LONGEST && here == s.place(&before, past.recent(before.clock_ms), detail);
            let Some(input) = inputs.next().or_else(|| slow(self).then_some(held)) else { break };
            self.spent[detail] += 1;
            let earlier = past;
            let outcome = self.r.step(input, self.world, self.items, self.dt);
            let now = self.r.move_state();
            let hit = outcome == Outcome::Hurt && past.hit(now.clock_ms, self.r.absorbs());
            let centre = self.centre();
            if outcome == Outcome::Dead || past.hits > MOST_HITS || self.taken(&mut past) {
                return None;
            }
            // The last place before an edge is where the longest jumps start.
            if before.grounded && !now.grounded && !keys.press && done > 0 {
                self.add(before, cost, id, Keys { updates: done, ..keys }, earlier, detail);
            }
            done += 1;
            let deadly = centre.is_some_and(|i| self.ground.deadline[i]);
            cost += self.dt * if deadly { DEADLINE_COST } else { 1. };
            if hit {
                cost += HURT_COST;
            }
            if self.portal.is_some() && centre == self.portal {
                let keys = Keys { updates: done, ..keys };
                self.nodes.push(Node { state: now, time: cost, parent: id, keys, looked: 0, past });
                return Some(self.nodes.len() as u32 - 1);
            }
            if now.grounded != before.grounded && !(keys.press && !now.grounded) || hit {
                break;
            }
            stuck |= now.stuck_since(&before);
            before = now;
        }
        let now = self.r.move_state();
        let node = self.add(now, cost, id, Keys { updates: done, ..keys }, past, detail)?;
        if !now.grounded || self.tile() != self.target {
            return None;
        }
        if self.restless {
            return Some(node);
        }
        self.come_to_rest(node, cost).filter(|_| self.tile() == self.target)
    }
    /// Whether a portal on the way takes the avatar somewhere else now.
    fn taken(&self, past: &mut Past) -> bool {
        let portal = self.centre().filter(|&i| self.ground.portal[i]);
        past.portal = past.portal.filter(|&start| portal == Some(start as usize));
        portal.is_some() && portal != self.portal && past.portal.is_none()
    }
    fn tile(&self) -> [i32; 2] {
        key(self.r.body().position, self.size())
    }
    /// Lets go of the keys. Returns the state in which the avatar stands still, if it does so
    /// soon and unharmed.
    fn come_to_rest(&mut self, node: u32, time: f32) -> Option<u32> {
        let mut past = self.nodes[node as usize].past;
        for updates in 0..60 {
            let state = self.r.move_state();
            if self.taken(&mut past) {
                return None;
            }
            if state.resting() {
                let deadline = self.centre().is_some_and(|i| self.ground.deadline[i]);
                if deadline && self.tile() != self.target {
                    return None;
                }
                // With anti-knockback the avatar can stand on what burns it.
                if self.r.step(Input::default(), self.world, self.items, self.dt) != Outcome::Fine {
                    return None;
                }
                self.r.go_back(&state);
                let keys = Keys { updates, ..Keys::default() };
                self.nodes.push(Node { state, time, parent: node, keys, looked: 0, past: Past::default() });
                return Some(self.nodes.len() as u32 - 1);
            }
            if !state.grounded || self.r.step(Input::default(), self.world, self.items, self.dt) != Outcome::Fine {
                return None;
            }
        }
        None
    }
    /// The keys that lead to `node`, tried out once more from the start.
    fn plan(&mut self, node: u32) -> Plan {
        let mut moves = Vec::new();
        let mut at = node;
        while self.nodes[at as usize].parent != u32::MAX {
            moves.push(self.nodes[at as usize].keys);
            at = self.nodes[at as usize].parent;
        }
        let inputs: Vec<Input> = moves.into_iter().rev().flat_map(Keys::inputs).collect();
        let start = self.nodes[0].state;
        self.r.go_back(&start);
        let mut places = Vec::with_capacity(inputs.len());
        for &input in &inputs {
            self.r.step(input, self.world, self.items, self.dt);
            places.push(self.r.body().position);
        }
        Plan {
            dt: self.dt,
            inputs,
            places,
            arrives: self.tile() == self.target || self.portal.is_some_and(|i| self.centre() == Some(i)),
        }
    }
}

/// Seconds that a plan may take, and how many places it may keep in memory.
const PATIENCE: Duration = Duration::from_secs(if cfg!(test) { 5 } else { 15 });
const MOST_PLACES: usize = if cfg!(target_os = "ios") { 400_000 } else { 1_500_000 };

/// Finds the way from where `r` is to `target`, or as near to it as possible.
fn find(
    r: Rehearsal,
    world: &World,
    items: &ItemDatabase,
    target: [i32; 2],
    dt: f32,
    past: Past,
    watch: &Watch,
) -> Result<Plan, String> {
    let started = Instant::now();
    let mut search = Search::new(r, world, items, target, dt, past);
    let patience = if search.cut_off { PATIENCE / 5 } else { PATIENCE };
    let resting = search.nodes[0].state.resting();
    if resting && search.tile() == target {
        return Ok(Plan { dt, arrives: true, ..Plan::default() });
    }
    let mut looks = 0u32;
    let found = loop {
        looks += 1;
        match search.look() {
            Ok(Some(node)) => break Some(node),
            Ok(None) if search.nodes.len() >= MOST_PLACES => break None,
            Ok(None) => {}
            Err(()) => break None,
        }
        if looks % 256 == 0 {
            watch.looked.store(search.nodes.len(), Relaxed);
            if watch.stop.load(Relaxed) {
                return Err("cancelled".into());
            }
            if started.elapsed() > patience {
                break None;
            }
        }
    };
    if let Some(node) = found {
        return Ok(search.plan(node));
    }
    let (left, node) = search.nearest;
    let plan = if left < f32::INFINITY { search.plan(node) } else { Plan::default() };
    if plan.places.is_empty() { Err("No walking route found.".into()) } else { Ok(plan) }
}

#[derive(Default)]
struct Watch {
    stop: AtomicBool,
    looked: AtomicUsize,
}

struct Watching(Arc<Watch>);

/// A plan being made on another thread.
struct Planning {
    watch: Watching,
    work: JoinHandle<Result<Plan, String>>,
}

impl Planning {
    fn start(r: Rehearsal, world: &World, items: &Arc<ItemDatabase>, target: [i32; 2], dt: f32, past: Past) -> Self {
        let watch = Arc::new(Watch::default());
        let (world, items, seen) = (world.clone(), items.clone(), watch.clone());
        let work = std::thread::spawn(move || find(r, &world, &items, target, dt, past, &seen));
        Self { watch: Watching(watch), work }
    }
}

/// Tells the thread to stop when nobody waits for its plan any more.
impl Drop for Watching {
    fn drop(&mut self) {
        self.0.stop.store(true, Relaxed);
    }
}

/// Seconds ahead that a plan is tried out again while it is carried out, and how often.
const AHEAD: f32 = 1.5;
const CHECK_EVERY: f32 = 0.2;
/// Plans in a row without getting anywhere, and plans for one route, before giving up.
const MOST_PLANS: u32 = 6;
const MOST_PLANS_EVER: u32 = 60;
/// Seconds to wait for a dead or frozen avatar.
const MOST_HELD: f32 = 30.;

/// What a route wants from the avatar in this frame.
#[derive(Debug)]
pub enum Stride {
    Run(Script),
    Arrived,
    /// As near as possible.
    Closest,
    Failed(String),
}

/// A walking route from its first plan to the target.
pub struct Walk {
    pub target: [i32; 2],
    planning: Option<Planning>,
    plan: Plan,
    /// Updates of the plan that have been run.
    at: usize,
    /// Where the plan starts, and the avatar's `placements` then.
    from: [f32; 2],
    placements: u32,
    /// Time that has passed but was not run, in seconds.
    owed: f32,
    checked: f32,
    plans: u32,
    plans_ever: u32,
    /// The avatar was dead or frozen, so it can be anywhere now.
    away: bool,
    held: f32,
    /// It stands still where the next plan starts.
    still: bool,
    /// The hits taken on the way and what `Player::hurt_flash` last was.
    past: Past,
    flash: f32,
    /// The walk is to end at the next safe place, and the plan does not say so yet.
    ending: bool,
    shorten: bool,
}

/// The update length to plan with: what the display shows, or a few frames of a fast one.
fn update_length(frame: f32) -> f32 {
    let frame = if frame.is_finite() { frame.clamp(0.001, 0.1) } else { 1. / 60. };
    if frame > 0.02 { frame / (frame / 0.017).ceil() } else { frame * (0.0125 / frame).ceil() }
}

impl Walk {
    pub fn new(target: [i32; 2]) -> Self {
        Self {
            target,
            planning: None,
            plan: Plan::default(),
            at: 0,
            from: [0.; 2],
            placements: 0,
            owed: 0.,
            checked: 0.,
            plans: 0,
            plans_ever: 0,
            away: true,
            held: 0.,
            still: false,
            past: Past::default(),
            flash: 0.,
            ending: false,
            shorten: false,
        }
    }
    /// Ends the walk at the next place where the avatar can stop safely.
    pub fn end_soon(&mut self) {
        (self.ending, self.shorten) = (true, true);
        self.planning = None;
        self.checked = CHECK_EVERY;
    }
    /// Places looked at so far, while a plan is being made.
    pub fn looked(&self) -> Option<usize> {
        self.planning.as_ref().map(|p| p.watch.0.looked.load(Relaxed))
    }
    /// Seconds of the plan done and in all.
    pub fn progress(&self) -> [f32; 2] {
        [self.at, self.plan.inputs.len()].map(|n| n as f32 * self.plan.dt)
    }
    /// The rest of the way.
    pub fn ahead(&self) -> &[[f32; 2]] {
        &self.plan.places[self.at..]
    }
    /// The next move of the avatar in a frame of `dt` seconds. `frame` is the usual length of one.
    pub fn stride(&mut self, player: &Player, world: &World, items: &Arc<ItemDatabase>, dt: f32, frame: f32) -> Stride {
        let idle = || Stride::Run(Script { dt: dt.clamp(0., 0.1), inputs: vec![Input::default()] });
        // One that cannot stand still is stopped until the plan for this very place is ready.
        let wait = |still: bool| if still { idle() } else { Stride::Run(Script::default()) };
        if player.hurt_flash > self.flash {
            let absorbed = player.controls.contact.hurt == HurtResponse::Absorb;
            self.past.hit(player.move_state().clock_ms, absorbed);
        }
        self.flash = player.hurt_flash;
        let frozen = player.frozen || player.freeze_state != 0;
        let moved = player.placements() != self.placements;
        // A portal takes the avatar away as soon as it touches it.
        let last = self.at.checked_sub(1).map_or(self.from, |i| self.plan.places[i]);
        let centre = [0, 1].map(|i| ((last[i] + player.size[i] * 0.5) / TILE).floor() as i32);
        let taken = !player.dead && !self.away && (frozen || moved) && centre == self.target;
        if taken && player.controls.contact.portals && Ground::is_portal(world, items, self.target) {
            return Stride::Arrived;
        }
        if player.dead || frozen && !player.controls.surfaces.ignore_freeze {
            self.planning = None;
            self.away = true;
            self.held += dt;
            return if self.held > MOST_HELD { Stride::Failed("You cannot move; giving up.".into()) } else { idle() };
        }
        self.held = 0.;
        if self.away || moved || last != player.position {
            return self.start(player, world, items, frame, 0).map_or_else(Stride::Failed, |()| wait(false));
        }
        if let Some(planning) = self.planning.take_if(|p| p.work.is_finished()) {
            match planning.work.join() {
                Ok(Ok(next)) => {
                    self.plan.arrives = next.arrives;
                    self.plan.inputs.extend(next.inputs);
                    self.plan.places.extend(next.places);
                    self.checked = CHECK_EVERY;
                }
                Ok(Err(error)) => return Stride::Failed(error),
                Err(_) => return Stride::Failed("Planning failed.".into()),
            }
        }
        if self.at == self.plan.inputs.len() {
            if self.planning.is_some() {
                // Standing still until the plan is ready.
                return wait(self.still);
            }
            return if self.plan.arrives { Stride::Arrived } else { Stride::Closest };
        }
        self.checked += dt;
        if self.checked >= CHECK_EVERY && self.planning.is_none() {
            self.checked = 0.;
            let (good, all) = self.holding(player, world, items);
            if std::mem::take(&mut self.shorten) {
                self.settle(player, world, items, frame, good);
            } else if !all {
                return self.start(player, world, items, frame, good).map_or_else(Stride::Failed, |()| wait(false));
            }
        }
        self.owed += dt.clamp(0., 0.1);
        // Half an update early or late keeps one update to one frame.
        let updates = (self.owed / self.plan.dt + 0.5).floor().max(0.) as usize;
        self.owed -= updates as f32 * self.plan.dt;
        let end = (self.at + updates).min(self.plan.inputs.len());
        let inputs = self.plan.inputs[self.at..end].to_vec();
        self.at = end;
        Stride::Run(Script { dt: self.plan.dt, inputs })
    }
    /// Tries the next moves out again: a tile may have changed since they were planned. Returns
    /// how many of them still work, and whether all do.
    fn holding(&self, player: &Player, world: &World, items: &ItemDatabase) -> (usize, bool) {
        let mut r = Rehearsal::new(player, world);
        let end = self.plan.inputs.len().min(self.at + (AHEAD / self.plan.dt) as usize);
        let holds = |i: &usize| {
            r.step(self.plan.inputs[*i], world, items, self.plan.dt) != Outcome::Dead
                && r.body().position == self.plan.places[*i]
        };
        let good = (self.at..end).take_while(holds).count();
        (good, self.at + good == end)
    }
    /// Lets the avatar come to rest and plans the way from there. The next `good` updates of
    /// the old plan still work: it may have to finish a jump first.
    fn start(
        &mut self,
        player: &Player,
        world: &World,
        items: &Arc<ItemDatabase>,
        frame: f32,
        good: usize,
    ) -> Result<(), String> {
        let set_back = std::mem::take(&mut self.away) || player.placements() != self.placements;
        // A good stretch without trouble makes up for earlier plans.
        let progress = self.at as f32 * self.plan.dt > 3. && !set_back;
        self.plans = if progress { 1 } else { self.plans + 1 };
        self.plans_ever += 1;
        if self.plans > MOST_PLANS || self.plans_ever > MOST_PLANS_EVER {
            return Err("Lost the route; giving up.".into());
        }
        let r = self.settle(player, world, items, frame, good);
        if !self.ending {
            self.planning = Some(Planning::start(r, world, items, self.target, self.plan.dt, self.past));
        }
        Ok(())
    }
    /// Replaces the plan with one that only brings the avatar to rest unharmed, if possible.
    fn settle(&mut self, player: &Player, world: &World, items: &ItemDatabase, frame: f32, good: usize) -> Rehearsal {
        let mut r = Rehearsal::new(player, world);
        let old = std::mem::take(&mut self.plan);
        let dt = if good > 0 { old.dt } else { update_length(frame) };
        let kept = &old.inputs[self.at..self.at + good];
        let mut states = vec![r.move_state()];
        for &input in kept {
            r.step(input, world, items, dt);
            states.push(r.move_state());
        }
        // Where to let go of the keys: as late as possible, or at once if the walk is to end,
        // but in the air only if there is no landing to wait for.
        let mut turns: Vec<usize> = (0..states.len()).filter(|&i| states[i].grounded).collect();
        if !self.ending {
            turns.reverse();
        }
        if !states[0].grounded {
            turns.push(0);
        }
        let ways = [(false, false), (true, false), (false, true)];
        let ways = ways.map(|(left, right)| Input { left, right, ..Input::default() });
        let (mut inputs, mut doubtful) = (None, None);
        'turns: for i in turns {
            for &keys in if states[i].grounded { &ways[..1] } else { &ways[..] } {
                r.go_back(&states[i]);
                let Ok(rest) = stop(&mut r, world, items, dt, keys) else { continue };
                let whole = [&kept[..i], &rest[..]].concat();
                if bad_place(&r, world, items, self.target) {
                    doubtful.get_or_insert(whole);
                } else {
                    inputs = Some(whole);
                    break 'turns;
                }
            }
        }
        let inputs = inputs.or(doubtful).unwrap_or_else(|| {
            // Harm cannot be avoided any more.
            r.go_back(&states[0]);
            let (Ok(inputs) | Err(inputs)) = stop(&mut r, world, items, dt, Input::default());
            inputs
        });
        self.plan = Plan { dt, inputs, ..Plan::default() };
        (self.from, self.placements) = (player.position, player.placements());
        (self.at, self.owed, self.checked) = (0, 0., 0.);
        r.go_back(&states[0]);
        let mut hurt = self.past;
        for &input in &self.plan.inputs {
            if r.step(input, world, items, dt) == Outcome::Hurt {
                hurt.hit(r.move_state().clock_ms, r.absorbs());
            }
            self.plan.places.push(r.body().position);
        }
        let end = r.move_state();
        self.still = end.calm()
            && (0..3).all(|_| {
                r.step(Input::default(), world, items, dt) == Outcome::Fine && r.body().position == end.position
            });
        r.go_back(&end);
        // One that was hit again and again takes a rest before it goes on.
        let healed = hurt.hit_at + HEALS;
        while self.still && !self.ending && hurt.hits > 1 && r.move_state().clock_ms <= healed {
            r.step(Input::default(), world, items, dt);
            self.plan.inputs.push(Input::default());
            self.plan.places.push(r.body().position);
        }
        r
    }
}

/// Whether the avatar had better not stop where it is: that kills it in time, or a portal takes
/// it away.
fn bad_place(r: &Rehearsal, world: &World, items: &ItemDatabase, target: [i32; 2]) -> bool {
    let [x, y] = r.body().center_point().map(|v| (v / TILE).floor() as i32);
    if x < 0 || y < 0 || x >= world.width as i32 || y >= world.height as i32 {
        return false;
    }
    let kills =
        r.body().controls.contact.lethal && crate::hazards::kills_in_time(world, (y * world.width as i32 + x) as usize);
    kills || [x, y] != target && r.body().controls.contact.portals && Ground::is_portal(world, items, [x, y])
}

/// The keys that bring the avatar to rest: `keys` until it lands, then none. `Err` if it gets
/// hurt that way.
fn stop(
    r: &mut Rehearsal,
    world: &World,
    items: &ItemDatabase,
    dt: f32,
    keys: Input,
) -> Result<Vec<Input>, Vec<Input>> {
    let mut inputs = Vec::new();
    let mut harmed = false;
    // On ice or a belt it may never stand still.
    let mut patience = 1.;
    while patience > 0. && inputs.len() as f32 * dt < 5. {
        let state = r.move_state();
        if state.calm() {
            break;
        }
        let input = if state.grounded { Input::default() } else { keys };
        patience -= if state.grounded { dt } else { 0. };
        harmed |= r.step(input, world, items, dt) != Outcome::Fine;
        inputs.push(input);
    }
    if harmed { Err(inputs) } else { Ok(inputs) }
}

#[cfg(test)]
#[path = "walk_tests.rs"]
pub mod tests;
