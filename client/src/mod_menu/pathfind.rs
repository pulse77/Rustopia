//! Route planning. Fly routes are A* over tiles followed by straight-line smoothing; walk
//! routes chain walks and jumps whose outcome is checked by running the real controller.
use crate::avatar::{Danger, Input, Player, packet_position};
use crate::items::ItemDatabase;
use crate::world::World;
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};
use std::time::{Duration, Instant};

/// Top-left position that centres an avatar of `size` in tile `t`, feet on the tile's floor.
pub fn place(t: [i32; 2], size: [f32; 2]) -> [f32; 2] {
    [t[0] as f32 * 32. + (32. - size[0]) * 0.5, (t[1] as f32 * 32. + 32. - size[1]).max(0.)]
}

/// Where an avatar floats in the middle of a tile.
pub fn centre(t: [i32; 2], size: [f32; 2]) -> [f32; 2] {
    [0, 1].map(|i| t[i] as f32 * 32. + (32. - size[i]) * 0.5)
}

/// The tile an avatar stands in: its centre column and the row of its feet.
pub fn key(position: [f32; 2], size: [f32; 2]) -> [i32; 2] {
    [
        ((position[0] + size[0] * 0.5) / 32.).floor() as i32,
        ((position[1] + size[1] - 1.) / 32.).floor() as i32,
    ]
}

pub struct Terrain<'a> {
    pub world: &'a World,
    pub items: &'a ItemDatabase,
    pub user: Option<i32>,
    pub size: [f32; 2],
    /// Treat deadly and hurting tiles as walls.
    pub avoid_hazards: bool,
}

impl Terrain<'_> {
    fn in_world(&self, p: [f32; 2]) -> bool {
        p[0] >= 0.
            && p[1] >= 0.
            && p[0] + self.size[0] <= self.world.width as f32 * 32.
            && p[1] + self.size[1] <= self.world.height as f32 * 32.
    }
    /// Whether the avatar may occupy `p`.
    pub fn free(&self, p: [f32; 2]) -> bool {
        if !self.in_world(p) {
            return false;
        }
        if crate::avatar::overlaps_solid(self.world, self.items, p, self.size, self.user).unwrap_or(true) {
            return false;
        }
        !self.avoid_hazards || !self.hazard(p)
    }
    fn hazard(&self, p: [f32; 2]) -> bool {
        let w = self.world.width as i32;
        let x0 = (p[0] / 32.).floor() as i32;
        let y0 = (p[1] / 32.).floor() as i32;
        let x1 = ((p[0] + self.size[0]) / 32.).ceil() as i32;
        let y1 = ((p[1] + self.size[1]) / 32.).ceil() as i32;
        // One tile of padding: contact happens one pixel before overlap.
        for y in (y0 - 1).max(0)..(y1 + 1).min(self.world.height as i32) {
            for x in (x0 - 1).max(0)..(x1 + 1).min(w) {
                let index = (y * w + x) as usize;
                if crate::avatar::tile_danger(self.world, self.items, index) != Danger::None {
                    let (tx, ty) = (x as f32 * 32., y as f32 * 32.);
                    if p[0] + self.size[0] + 1. >= tx
                        && p[0] - 1. <= tx + 32.
                        && p[1] + self.size[1] + 1. >= ty
                        && p[1] - 1. <= ty + 32.
                    {
                        return true;
                    }
                }
            }
        }
        false
    }
    fn tile_free(&self, t: [i32; 2]) -> bool {
        t[0] >= 0
            && t[1] >= 0
            && (t[0] as u32) < self.world.width
            && (t[1] as u32) < self.world.height
            && self.free(place(t, self.size))
            && self.free(centre(t, self.size))
    }
}

fn nearest_free(terrain: &Terrain, target: [i32; 2]) -> Option<[i32; 2]> {
    for radius in 0..6i32 {
        let mut best: Option<([i32; 2], i32)> = None;
        for dy in -radius..=radius {
            for dx in -radius..=radius {
                if dx.abs().max(dy.abs()) != radius {
                    continue;
                }
                let t = [target[0] + dx, target[1] + dy];
                let d = dx * dx + dy * dy;
                if terrain.tile_free(t) && best.is_none_or(|(_, b)| d < b) {
                    best = Some((t, d));
                }
            }
        }
        if let Some((t, _)) = best {
            return Some(t);
        }
    }
    None
}

/// A flight route from `start` (top-left position) to `target`: a position in the centre of every
/// block on the way. Consecutive blocks touch, and a diagonal pair has both corners free.
pub fn fly_route(terrain: &Terrain, start: [f32; 2], target: [i32; 2], noclip: bool) -> Result<Vec<[f32; 2]>, String> {
    let (w, h) = (terrain.world.width as i32, terrain.world.height as i32);
    if target[0] < 0 || target[1] < 0 || target[0] >= w || target[1] >= h {
        return Err("That tile is outside the world.".into());
    }
    let goal = if noclip { target } else { nearest_free(terrain, target).ok_or("No free space near that tile.")? };
    let begin = key(start, terrain.size);
    let begin = [begin[0].clamp(0, w - 1), begin[1].clamp(0, h - 1)];
    let index = |t: [i32; 2]| (t[1] * w + t[0]) as usize;
    let count = (w * h) as usize;
    let mut g = vec![f32::INFINITY; count];
    let mut parent = vec![u32::MAX; count];
    let mut passable: Vec<Option<bool>> = vec![None; count];
    let mut free = |t: [i32; 2]| -> bool {
        let i = index(t);
        *passable[i].get_or_insert_with(|| noclip || t == begin || terrain.tile_free(t))
    };
    let heuristic = |t: [i32; 2]| {
        let dx = (t[0] - goal[0]).abs() as f32;
        let dy = (t[1] - goal[1]).abs() as f32;
        dx.max(dy) + (std::f32::consts::SQRT_2 - 1.) * dx.min(dy)
    };
    let mut open = BinaryHeap::new();
    g[index(begin)] = 0.;
    open.push(Reverse((heuristic(begin).to_bits(), index(begin) as u32)));
    let mut found = false;
    while let Some(Reverse((_, current))) = open.pop() {
        let current = current as usize;
        let t = [current as i32 % w, current as i32 / w];
        if t == goal {
            found = true;
            break;
        }
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)] {
            let n = [t[0] + dx, t[1] + dy];
            if n[0] < 0 || n[1] < 0 || n[0] >= w || n[1] >= h || !free(n) {
                continue;
            }
            // No corner cutting.
            if dx != 0 && dy != 0 && (!free([t[0] + dx, t[1]]) || !free([t[0], t[1] + dy])) {
                continue;
            }
            let cost = g[current] + if dx != 0 && dy != 0 { std::f32::consts::SQRT_2 } else { 1. };
            let ni = index(n);
            if cost < g[ni] {
                g[ni] = cost;
                parent[ni] = current as u32;
                open.push(Reverse(((cost + heuristic(n)).to_bits(), ni as u32)));
            }
        }
    }
    if !found {
        return Err("No route to that tile.".into());
    }
    let mut tiles = vec![goal];
    let mut at = index(goal);
    while parent[at] != u32::MAX {
        at = parent[at] as usize;
        tiles.push([at as i32 % w, at as i32 / w]);
    }
    tiles.reverse();
    // Already in the block of the target: only its centre is left.
    let skip = usize::from(tiles.len() > 1);
    Ok(tiles.iter().skip(skip).map(|t| centre(*t, terrain.size)).collect())
}

/// Follows a flight route by jumping from block to block.
#[derive(Default)]
pub struct Flight {
    /// The positions still ahead.
    pub points: Vec<[f32; 2]>,
    /// Where the last jump ended, or where the route starts.
    at: Option<[f32; 2]>,
    next: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Hop {
    Wait,
    To([f32; 2]),
    /// Something else moved the avatar, most likely the server.
    Displaced,
    /// The next block is no longer free.
    Blocked,
    Arrived,
}

impl Flight {
    /// Starts on a route planned from `start`. The gap since the last jump still counts.
    pub fn follow(&mut self, start: [f32; 2], points: Vec<[f32; 2]>) {
        (self.points, self.at) = (points, Some(start));
    }

    /// Something else has moved the avatar since the last jump.
    pub fn displaced(&self, position: [f32; 2]) -> bool {
        self.at.is_some_and(|at| (at[0] - position[0]).hypot(at[1] - position[1]) > 4.)
    }

    /// Decides what happens at `now`; jumps are at least `gap` seconds apart.
    pub fn tick(&mut self, now: f32, gap: f32, position: [f32; 2], free: impl Fn([f32; 2]) -> bool) -> Hop {
        if self.displaced(position) {
            return Hop::Displaced;
        }
        let Some(&next) = self.points.first() else { return Hop::Arrived };
        if now < self.next {
            return Hop::Wait;
        }
        if !free(next) {
            return Hop::Blocked;
        }
        self.points.remove(0);
        self.at = Some(next);
        self.next = now + gap;
        Hop::To(next)
    }
}

/// Most route blocks one instant-flight packet hops over.
const BLINK_BLOCKS: usize = 9;
/// Farthest one blink hop moves from the server's last stored position, inclusive. The old server
/// refuses longer steps (`max_world_pixels_per_movement`, 0x5b9050; see
/// docs/research/server-parity/player-session.md). Not confirmed on the live server.
const BLINK_HOP: f32 = 300.;

/// Cuts a flight route into instant-flight hops in order: at most nine path points per packet,
/// each within the server's movement distance of the previous hop (or `start`). Distances use
/// packet coordinates so the 300 px limit is checked as the server sees it. Returns `None` if
/// even the first path point cannot be reached within one hop from `start`.
pub fn blink_hops(start: [f32; 2], path: &[[f32; 2]]) -> Option<Vec<[f32; 2]>> {
    let mut hops = Vec::new();
    let mut previous = packet_position(start);
    let mut i = 0;
    while i < path.len() {
        let mut last = None;
        for j in i..(i + BLINK_BLOCKS).min(path.len()) {
            let point = packet_position(path[j]);
            let distance = (point[0] - previous[0]).hypot(point[1] - previous[1]);
            if distance > BLINK_HOP {
                break;
            }
            last = Some(j);
        }
        let last = last?;
        previous = packet_position(path[last]);
        hops.push(path[last]);
        i = last + 1;
    }
    Some(hops)
}

/// One walking or jumping move, as key timings.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Move {
    /// -1 left, 0 none, 1 right.
    pub dir: i8,
    /// How long jump is held; zero means no jump.
    pub jump: f32,
    /// How long the direction is held.
    pub hold: f32,
    /// How long the move lasts until the avatar has landed.
    pub duration: f32,
}

impl Move {
    pub fn input(&self, t: f32, first: bool) -> Input {
        Input {
            left: self.dir < 0 && t < self.hold,
            right: self.dir > 0 && t < self.hold,
            jump: self.jump > 0. && t < self.jump,
            jump_pressed: first && self.jump > 0.,
        }
    }
    fn candidates() -> Vec<Move> {
        let mut moves = vec![
            Move { dir: -1, jump: 0., hold: WALK, duration: 0. },
            Move { dir: 1, jump: 0., hold: WALK, duration: 0. },
            Move { dir: 0, jump: 0.12, hold: 0., duration: 0. },
            Move { dir: 0, jump: 0.7, hold: 0., duration: 0. },
        ];
        for dir in [-1, 1] {
            for jump in [0.12, 0.7] {
                for hold in [0.1, 0.22, 0.4, 3.] {
                    moves.push(Move { dir, jump, hold, duration: 0. });
                }
            }
        }
        moves
    }
}

/// A walk holds its direction until the avatar reaches the next tile.
const WALK: f32 = 99.;
const SIM_DT: f32 = 1. / 60.;

/// Runs `mv` from `start` through the controller. Returns the landed state, or None when
/// the move hurts, kills, gets stuck or never lands.
pub fn simulate(start: &Player, mv: &mut Move, world: &World, items: &ItemDatabase) -> Option<Player> {
    let mut p = start.clone();
    let origin = key(p.position, p.size);
    let walk = mv.hold == WALK;
    let mut left_ground = false;
    let mut t = 0.;
    let mut flash = p.hurt_flash;
    for frame in 0..240 {
        let input = mv.input(t, frame == 0);
        p.step(input, world, items, SIM_DT, Duration::ZERO).ok()?;
        p.springs.clear();
        p.pending_sounds.clear();
        t += SIM_DT;
        if p.dead || p.contact_death.is_some() || p.hurt_flash > flash {
            return None;
        }
        flash = p.hurt_flash;
        if walk {
            if mv.hold == WALK && key(p.position, p.size) != origin {
                mv.hold = t;
            }
            if mv.hold != WALK && p.grounded && p.velocity[1] >= 0. {
                mv.duration = t;
                return Some(p);
            }
        } else {
            left_ground |= !p.grounded;
            if left_ground && p.grounded && p.velocity[1] >= 0. {
                mv.duration = t;
                return (key(p.position, p.size) != origin).then_some(p);
            }
        }
    }
    None
}

struct Node {
    key: [i32; 2],
    player: Player,
    g: f32,
    parent: Option<(usize, Move)>,
}

/// Incremental A* over landing spots; call `advance` once per frame with a time budget.
pub struct WalkPlanner {
    target: [i32; 2],
    nodes: Vec<Node>,
    open: BinaryHeap<Reverse<(u32, usize)>>,
    seen: HashMap<[i32; 2], usize>,
    moves: Vec<Move>,
    pub result: Option<Result<Vec<(Move, [i32; 2])>, String>>,
    pub expanded: usize,
}

const NODE_LIMIT: usize = 4000;

impl WalkPlanner {
    pub fn new(mut start: Player, target: [i32; 2]) -> Self {
        start.controls.fly = None;
        start.controls.steer = None;
        let key = key(start.position, start.size);
        let mut planner = Self {
            target,
            nodes: vec![],
            open: BinaryHeap::new(),
            seen: HashMap::new(),
            moves: Move::candidates(),
            result: None,
            expanded: 0,
        };
        let h = planner.heuristic(key);
        planner.nodes.push(Node { key, player: start, g: 0., parent: None });
        planner.seen.insert(key, 0);
        planner.open.push(Reverse((h.to_bits(), 0)));
        planner
    }
    fn heuristic(&self, k: [i32; 2]) -> f32 {
        let dx = (k[0] - self.target[0]) as f32 * 32.;
        let dy = (k[1] - self.target[1]) as f32 * 32.;
        dx.hypot(dy) / 450.
    }
    fn path_to(&self, mut at: usize) -> Vec<(Move, [i32; 2])> {
        let mut path = Vec::new();
        while let Some((parent, mv)) = self.nodes[at].parent {
            path.push((mv, self.nodes[at].key));
            at = parent;
        }
        path.reverse();
        path
    }
    fn closest(&self) -> usize {
        (0..self.nodes.len())
            .min_by(|a, b| {
                self.heuristic(self.nodes[*a].key).total_cmp(&self.heuristic(self.nodes[*b].key))
            })
            .unwrap_or(0)
    }
    pub fn advance(&mut self, world: &World, items: &ItemDatabase, budget: Duration) {
        if self.result.is_some() {
            return;
        }
        let deadline = Instant::now() + budget;
        while Instant::now() < deadline {
            let Some(Reverse((_, current))) = self.open.pop() else {
                self.finish_partial("No walking route found.");
                return;
            };
            if self.nodes[current].key == self.target {
                self.result = Some(Ok(self.path_to(current)));
                return;
            }
            self.expanded += 1;
            if self.nodes.len() >= NODE_LIMIT {
                self.finish_partial("Search limit reached.");
                return;
            }
            for mut mv in self.moves.clone() {
                let Some(landed) = simulate(&self.nodes[current].player, &mut mv, world, items) else {
                    continue;
                };
                let k = key(landed.position, landed.size);
                let g = self.nodes[current].g + mv.duration;
                match self.seen.get(&k) {
                    Some(&i) if self.nodes[i].g <= g => continue,
                    _ => {}
                }
                let i = self.nodes.len();
                self.nodes.push(Node { key: k, player: landed, g, parent: Some((current, mv)) });
                self.seen.insert(k, i);
                self.open.push(Reverse(((g + self.heuristic(k)).to_bits(), i)));
            }
        }
    }
    fn finish_partial(&mut self, reason: &str) {
        let best = self.closest();
        self.result = Some(if best == 0 { Err(reason.into()) } else { Ok(self.path_to(best)) });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A 20x10 world of air over a floor of item 1 (solid) in row 8.
    fn scene() -> (World, ItemDatabase, Player) {
        let (mut world, items, player) = crate::avatar::tests::scene();
        let empty = crate::world::Tile { foreground: 0, ..world.tiles[0].clone() };
        (world.width, world.height) = (20, 10);
        world.tiles = vec![empty; 200];
        for x in 0..20 {
            world.tiles[8 * 20 + x].foreground = 1;
        }
        (world, items, player)
    }

    #[test]
    fn fly_route_goes_around_a_wall() {
        let (mut world, items, player) = scene();
        let w = world.width as i32;
        // A wall at x = 8 from the floor up, with a gap near the top.
        let floor = (0..world.height as i32)
            .find(|y| world.tiles[(y * w + 8) as usize].foreground != 0)
            .unwrap();
        for y in 3..floor {
            world.tiles[(y * w + 8) as usize].foreground = world.tiles[(floor * w + 8) as usize].foreground;
        }
        let terrain = Terrain { world: &world, items: &items, user: None, size: player.size, avoid_hazards: true };
        let start = place([4, floor - 1], player.size);
        let route = fly_route(&terrain, start, [12, floor - 1], false).unwrap();
        let end = *route.last().unwrap();
        assert_eq!(key(end, player.size), [12, floor - 1]);
        let mut previous = key(start, player.size);
        for point in &route {
            let tile = key(*point, player.size);
            assert_eq!(*point, centre(tile, player.size));
            assert!((0..2).all(|i| (tile[i] - previous[i]).abs() <= 1), "{previous:?} -> {tile:?} skips a block");
            assert!(terrain.free(*point), "{tile:?} is in the wall");
            previous = tile;
        }
        assert!(route.iter().any(|p| p[1] < (floor - 1) as f32 * 32. - 32.), "route must rise over the wall");
    }

    #[test]
    fn a_flight_keeps_a_block_away_from_spikes_around_the_corner() {
        let (mut world, mut items, player) = scene();
        let mut spike = items.records[1].clone();
        spike.action = 6; // deadly
        items.records.push(spike);
        // A wall with a spike on its top: the short way round would brush the spike.
        for y in 4..8 {
            world.tiles[y * 20 + 8].foreground = 1;
        }
        world.tiles[3 * 20 + 8].foreground = 2;
        assert_ne!(crate::avatar::tile_danger(&world, &items, 3 * 20 + 8), Danger::None);
        let terrain = Terrain { world: &world, items: &items, user: None, size: player.size, avoid_hazards: true };
        let route = fly_route(&terrain, place([5, 7], player.size), [11, 7], false).unwrap();
        for point in &route {
            let [x, y] = key(*point, player.size);
            assert!((x - 8).abs() > 1 || (y - 3).abs() > 1 || x != 8 && y != 3, "{x},{y} touches the spike");
        }
        assert_eq!(key(*route.last().unwrap(), player.size), [11, 7]);
    }

    #[test]
    fn a_noclip_flight_still_visits_every_block() {
        let (world, items, player) = scene();
        let terrain = Terrain { world: &world, items: &items, user: None, size: player.size, avoid_hazards: false };
        // Row 8 is solid.
        let route = fly_route(&terrain, place([3, 5], player.size), [3, 9], true).unwrap();
        let tiles: Vec<_> = route.iter().map(|p| key(*p, player.size)).collect();
        assert_eq!(tiles, [[3, 6], [3, 7], [3, 8], [3, 9]]);
    }

    #[test]
    fn blink_hops_keep_chunks_of_nine_within_the_server_step() {
        let straight: Vec<[f32; 2]> = (1..=20).map(|i| [i as f32 * 32., 0.]).collect();
        let hops = blink_hops([0., 0.], &straight).unwrap();
        assert_eq!(hops, vec![[9. * 32., 0.], [18. * 32., 0.], [20. * 32., 0.]]);
        let diagonal: Vec<[f32; 2]> = (1..=12).map(|i| [i as f32 * 32., i as f32 * 32.]).collect();
        let hops = blink_hops([0., 0.], &diagonal).unwrap();
        assert_eq!(hops.len(), 2, "each diagonal block is about 45 px");
        let mut previous = [0., 0.];
        for hop in &hops {
            assert!((hop[0] - previous[0]).hypot(hop[1] - previous[1]) <= BLINK_HOP);
            previous = *hop;
        }
        assert_eq!(hops.last(), diagonal.last());
        assert_eq!(blink_hops([0., 0.], &straight[..3]).unwrap(), vec![[3. * 32., 0.]]);
        assert!(blink_hops([0., 0.], &[]).unwrap().is_empty());
    }

    #[test]
    fn blink_hops_accept_exactly_300_from_the_first_packet_position() {
        assert_eq!(blink_hops([0., 0.], &[[300., 0.]]).unwrap(), vec![[300., 0.]]);
        assert_eq!(
            blink_hops([0., 0.], &[[300., 0.], [600., 0.]]).unwrap(),
            vec![[300., 0.], [600., 0.]]
        );
        assert!(blink_hops([0., 0.], &[[301., 0.]]).is_none());
        // Packet positions round half up, as the server reads them.
        assert_eq!(blink_hops([0.6, 0.], &[[301., 0.]]).unwrap(), vec![[301., 0.]]);
        assert!(blink_hops([0.4, 0.], &[[301., 0.]]).is_none());
    }

    #[test]
    fn jumps_keep_their_gap_and_stop_when_something_is_wrong() {
        let (a, b) = ([6., 1.], [38., 1.]);
        let mut flight = Flight::default();
        flight.follow([0., 0.], vec![a, b]);
        assert_eq!(flight.tick(10., 0.2, [0., 0.], |_| true), Hop::To(a));
        assert_eq!(flight.tick(10.1, 0.2, a, |_| true), Hop::Wait);
        assert_eq!(flight.tick(10.25, 0.2, [0., 90.], |_| true), Hop::Displaced);
        assert_eq!(flight.tick(10.25, 0.2, a, |_| false), Hop::Blocked);
        assert_eq!(flight.tick(10.25, 0.2, a, |_| true), Hop::To(b));
        assert_eq!(flight.tick(10.26, 0.2, b, |_| true), Hop::Arrived);
        flight.follow(b, vec![a]);
        assert_eq!(flight.tick(10.3, 0.2, b, |_| true), Hop::Wait);
    }

    #[test]
    fn walk_planner_reaches_a_tile_along_the_floor_and_up_a_step() {
        let (mut world, items, mut player) = scene();
        let w = world.width as i32;
        let floor = (0..world.height as i32)
            .find(|y| world.tiles[(y * w + 6) as usize].foreground != 0)
            .unwrap();
        let block = world.tiles[(floor * w + 6) as usize].foreground;
        // One-tile step at x = 10.
        for x in 10..14 {
            world.tiles[((floor - 1) * w + x) as usize].foreground = block;
        }
        player.position = place([5, floor - 1], player.size);
        player.velocity = [0.; 2];
        player.grounded = true;
        let mut planner = WalkPlanner::new(player, [12, floor - 2]);
        for _ in 0..200 {
            planner.advance(&world, &items, Duration::from_millis(50));
            if planner.result.is_some() {
                break;
            }
        }
        let path = planner.result.unwrap().unwrap();
        assert_eq!(path.last().unwrap().1, [12, floor - 2]);
        assert!(path.iter().any(|(mv, _)| mv.jump > 0.), "the step needs a jump");
    }
}
