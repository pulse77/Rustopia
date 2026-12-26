//! Instant flights: the fewest hops to a tile that the server lets through.
//!
//! The old server takes a movement packet if the new position is free, at most [`HOP`] pixels
//! from the last one, and either in a straight line of sight or found by its own search
//! (`GameWorld::HandleClientPacket` 0x5b9050; docs/research/server-parity/player-session.md).
//! [`Grid`] and [`Search`] repeat those two checks. The live server still works like that: see
//! docs/research/server-parity/anti-cheat.md, "Live check of single hops".
use super::pathfind::{Terrain, centre, key, nearest_free};
use crate::avatar::{collides_ignoring_one_way, packet_position};
use std::collections::VecDeque;

/// Farthest one hop moves from the server's last stored position, inclusive.
pub const HOP: f32 = 300.;
/// Search steps a hop may need. The server gives up after 300; live, 297 passed and 304 did not.
const STEPS: u32 = 290;
/// No hop reaches further than this many tiles along one axis.
const REACH: i32 = (HOP / 32.) as i32 + 1;

/// How close to an edge, in tiles, a line of sight counts as being on both sides.
const EDGE: f32 = 0.01;

/// What the server's movement checks see of each tile.
pub struct Grid {
    size: [i32; 2],
    solid: Vec<bool>,
    /// Collision type, and whether the tile is mirrored.
    kind: Vec<(u8, bool)>,
}

impl Grid {
    pub fn new(terrain: &Terrain) -> Self {
        let world = terrain.world;
        let kind = |i: usize| {
            let tile = &world.tiles[i];
            let kind = terrain.items.records.get(tile.foreground as usize).map_or(0, |item| item.collision_type);
            (kind, tile.flags & 0x20 != 0)
        };
        let kind: Vec<_> = (0..world.tiles.len()).map(kind).collect();
        let solid = |(i, &(kind, _)): (usize, &(u8, bool))| {
            collides_ignoring_one_way(world, i, kind, terrain.user).unwrap_or(true)
        };
        Self { size: [world.width as i32, world.height as i32], solid: kind.iter().enumerate().map(solid).collect(), kind }
    }
    fn index(&self, t: [i32; 2]) -> Option<usize> {
        (t[0] >= 0 && t[1] >= 0 && t[0] < self.size[0] && t[1] < self.size[1])
            .then(|| (t[1] * self.size[0] + t[0]) as usize)
    }
    fn tile(&self, i: usize) -> [i32; 2] {
        [i as i32 % self.size[0], i as i32 / self.size[0]]
    }
    /// Whether tile `i` lets nothing through sideways in direction `dx`.
    fn gate(&self, i: usize, dx: i32) -> bool {
        let (kind, mirrored) = self.kind[i];
        kind == 5 && (dx < 0 && !mirrored || dx > 0 && mirrored)
    }
    /// The tile one step to the side, up or down, if the server's search goes there
    /// (`AddNeighborsToList_AStar` 0x5970a0). It never falls into a platform.
    pub fn step(&self, from: usize, d: [i32; 2]) -> Option<usize> {
        let [x, y] = self.tile(from);
        let to = self.index([x + d[0], y + d[1]])?;
        let stopped = match self.kind[to].0 {
            2 => d[1] > 0,
            7 => d[1] < 0,
            _ => false,
        };
        (!self.solid[to] && !stopped && !self.gate(from, d[0]) && !self.gate(to, d[0])).then_some(to)
    }
    /// `GameClient::SimpleLOSCheck` 0x5187b0, on the safe side.
    fn sees(&self, a: usize, b: usize) -> bool {
        let (from, to) = (self.tile(a), self.tile(b));
        let [dx, dy] = [to[0] - from[0], to[1] - from[1]];
        let steps = (dx.abs() + dy.abs()) * 3;
        let part = [dx as f32 / steps as f32, dy as f32 / steps as f32];
        let mut at = [from[0] as f32 + 0.5, from[1] as f32 + 0.5];
        for _ in 0..steps {
            // Rounding decides on which side of an edge or corner the server looks. Live, it let
            // nobody through between two blocks that touch at a corner, so all sides have to be free.
            for off in [[-EDGE, -EDGE], [EDGE, -EDGE], [-EDGE, EDGE], [EDGE, EDGE]] {
                let Some(i) = self.index([(at[0] + off[0]) as i32, (at[1] + off[1]) as i32]) else { return false };
                let kind = self.kind[i].0;
                if self.solid[i] || dy > 0 && kind == 2 || dy < 0 && kind == 7 || self.gate(i, dx) {
                    return false;
                }
            }
            at = [at[0] + part[0], at[1] + part[1]];
        }
        true
    }
}

/// The order in which the server looks at the tiles around one.
const AROUND: [[i32; 2]; 4] = [[-1, 0], [0, -1], [0, 1], [1, 0]];

/// Room for the searches, kept because there are many.
struct Search<'a> {
    grid: &'a Grid,
    /// The search in which a tile was last closed.
    closed: Vec<u32>,
    round: u32,
    waiting: Vec<VecDeque<usize>>,
    /// Steps on foot from `near_from`, for tiles near it.
    near: Vec<u32>,
    touched: Vec<usize>,
}

impl<'a> Search<'a> {
    fn new(grid: &'a Grid) -> Self {
        let count = grid.solid.len();
        Self { grid, closed: vec![0; count], round: 0, waiting: Vec::new(), near: vec![u32::MAX; count], touched: Vec::new() }
    }
    /// Finds what is near `from` on foot. Whatever is not, no search finds either.
    fn look_around(&mut self, from: usize) {
        self.touched.drain(..).for_each(|i| self.near[i] = u32::MAX);
        self.near[from] = 0;
        self.touched.push(from);
        let mut next = 0;
        while next < self.touched.len() {
            let at = self.touched[next];
            next += 1;
            for to in AROUND.into_iter().filter_map(|d| self.grid.step(at, d)) {
                if self.near[to] == u32::MAX && self.near[at] < STEPS {
                    self.near[to] = self.near[at] + 1;
                    self.touched.push(to);
                }
            }
        }
    }
    /// The steps that `GameWorld::PlayerCanTravel_AStar` 0x597350 takes from `a` to `b`, if not
    /// more than `STEPS`. It takes the first waiting tile with the least distance to both ends
    /// together. A tile can wait several times, so open space uses up the steps quickly.
    fn steps(&mut self, a: usize, b: usize) -> Option<u32> {
        self.round += 1;
        self.waiting.iter_mut().for_each(VecDeque::clear);
        let (from, to) = (self.grid.tile(a), self.grid.tile(b));
        let away = |t: [i32; 2], end: [i32; 2]| (t[0] - end[0]).abs() + (t[1] - end[1]).abs();
        let least = away(from, to);
        let mut at = a;
        // The first look around the start does not count.
        for taken in 0..=STEPS {
            self.closed[at] = self.round;
            for d in AROUND {
                let Some(next) = self.grid.step(at, d) else { continue };
                if next == b {
                    return Some(taken);
                }
                if self.closed[next] == self.round {
                    continue;
                }
                // Every step changes the sum by 0 or 2. Tiles with the same sum wait in line.
                let t = self.grid.tile(next);
                let line = ((away(t, from) + away(t, to) - least) / 2) as usize;
                if self.waiting.len() <= line {
                    self.waiting.resize_with(line + 1, VecDeque::new);
                }
                self.waiting[line].push_back(next);
            }
            at = self.waiting.iter_mut().find_map(VecDeque::pop_front)?;
        }
        None
    }
    /// Whether the server lets a hop from `a` to `b` through. `look_around(a)` comes first.
    fn passes(&mut self, a: usize, b: usize) -> bool {
        a == b || self.grid.sees(a, b) || self.near[b] != u32::MAX && self.steps(a, b).is_some()
    }
}

/// The fewest hops from `start`, where the server has the avatar, to `target` or the nearest
/// free tile. Each one ends in the middle of a block.
pub fn route(terrain: &Terrain, start: [f32; 2], target: [i32; 2]) -> Result<Vec<[f32; 2]>, String> {
    let grid = Grid::new(terrain);
    if grid.index(target).is_none() {
        return Err("That tile is outside the world.".into());
    }
    let goal = nearest_free(terrain, target).and_then(|t| grid.index(t)).ok_or("No free space near that tile.")?;
    let begin = grid.index(key(start, terrain.size)).ok_or("You are outside the world.")?;
    let middle = |i: usize| centre(grid.tile(i), terrain.size);
    let free: Vec<bool> = (0..grid.solid.len()).map(|i| !grid.solid[i] && terrain.free(middle(i))).collect();
    // Breadth first: the first way to a tile is one with the fewest hops. `None` is the start.
    let mut before: Vec<Option<Option<usize>>> = vec![None; free.len()];
    let mut layer = vec![None];
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get()).min(8);
    while before[goal].is_none() {
        // Tiles as many hops away as each other are looked at side by side.
        let look = |from: &[Option<usize>]| {
            let mut search = Search::new(&grid);
            let mut found = Vec::new();
            for &from in from {
                let (tile, position) = from.map_or((begin, start), |i| (i, middle(i)));
                let (at, [x, y]) = (packet_position(position), grid.tile(tile));
                search.look_around(tile);
                for [dx, dy] in (-REACH..=REACH).flat_map(|dy| (-REACH..=REACH).map(move |dx| [dx, dy])) {
                    let to = grid.index([x + dx, y + dy]).filter(|&i| free[i] && before[i].is_none());
                    let Some(to) = to else { continue };
                    let end = packet_position(middle(to));
                    if (end[0] - at[0]).hypot(end[1] - at[1]) <= HOP && search.passes(tile, to) {
                        found.push((from, to));
                    }
                }
            }
            found
        };
        let parts = layer.chunks(layer.len().div_ceil(threads).max(1));
        let found: Vec<_> = std::thread::scope(|scope| {
            let running: Vec<_> = parts.map(|part| scope.spawn(|| look(part))).collect();
            running.into_iter().flat_map(|part| part.join().unwrap_or_default()).collect()
        });
        layer.clear();
        for (from, to) in found {
            if before[to].is_none() {
                before[to] = Some(from);
                layer.push(Some(to));
            }
        }
        if layer.is_empty() {
            return Err("No route to that tile.".into());
        }
    }
    let way = std::iter::successors(Some(goal), |&i| before[i].flatten());
    let mut hops: Vec<_> = way.map(middle).collect();
    hops.reverse();
    Ok(hops)
}

/// The hops of a visit to a tile.
pub struct Trip {
    pub there: Vec<[f32; 2]>,
    /// Ends exactly at the home position. `None` if there is no way back.
    pub back: Option<Vec<[f32; 2]>>,
}

/// Plans a visit to `target` itself, from where the server has the avatar and back to `home`.
pub fn round_trip(terrain: &Terrain, start: [f32; 2], home: [f32; 2], target: [i32; 2]) -> Result<Trip, String> {
    let there = route(terrain, start, target)?;
    let landing = *there.last().ok_or("No route to that tile.")?;
    if key(landing, terrain.size) != target {
        return Err("There is no free space in that tile.".into());
    }
    let mut back = route(terrain, landing, key(home, terrain.size)).ok();
    if let Some(back) = &mut back
        && back.last() != Some(&home)
    {
        back.push(home);
    }
    Ok(Trip { there, back })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::avatar::Player;
    use crate::items::ItemDatabase;
    use crate::world::World;

    /// `#` is solid, `=` a platform, `>` and `<` let nobody back, `S` the start, `G` the goal.
    fn draw(rows: &[&str]) -> (World, ItemDatabase, Player, [[i32; 2]; 2]) {
        let (mut world, mut items, player) = crate::avatar::tests::scene();
        let blank = items.records[0].clone();
        items.records.resize(4, blank);
        for (id, kind) in [(1, 1), (2, 2), (3, 5)] {
            items.records[id].collision_type = kind;
        }
        let blank = world.tiles[0].clone();
        let tile = |c: char| crate::world::Tile {
            foreground: "#=>".find(c).map_or(if c == '<' { 3 } else { 0 }, |i| i as u16 + 1),
            flags: if c == '<' { 0x20 } else { 0 },
            ..blank.clone()
        };
        world.tiles = rows.iter().flat_map(|row| row.chars()).map(tile).collect();
        (world.width, world.height) = (rows[0].len() as u32, rows.len() as u32);
        let find = |c: char| {
            let y = rows.iter().position(|row| row.contains(c)).unwrap();
            [rows[y].find(c).unwrap() as i32, y as i32]
        };
        let ends = [find('S'), find('G')];
        (world, items, player, ends)
    }
    fn hops(rows: &[&str]) -> Result<Vec<[i32; 2]>, String> {
        let (world, items, player, [start, goal]) = draw(rows);
        let terrain = Terrain { world: &world, items: &items, user: None, size: player.size, avoid_hazards: true };
        let hops = route(&terrain, centre(start, player.size), goal)?;
        Ok(hops.into_iter().map(|p| key(p, player.size)).collect())
    }

    #[test]
    fn hops_in_the_open_are_as_long_as_the_server_allows() {
        let row = |gap: usize| format!("S{}G", ".".repeat(gap));
        assert_eq!(hops(&[&row(17)]).unwrap().len(), 2, "two hops of nine blocks");
        assert_eq!(hops(&[&row(18)]).unwrap().len(), 3);
    }

    #[test]
    fn a_wall_is_hopped_around_only_where_the_server_finds_the_way() {
        assert_eq!(hops(&["...", "S#G"]).unwrap(), [[2, 1]], "the server finds its way over one block");
        assert!(hops(&[".#.", "S#G"]).is_err());
    }

    #[test]
    fn nobody_slips_between_blocks_that_touch_at_a_corner() {
        assert!(hops(&["#G", "S#"]).is_err());
        assert_eq!(hops(&[".G", "S#"]).unwrap(), [[1, 0]]);
    }

    #[test]
    fn open_space_uses_up_the_steps_of_the_server() {
        // Both hops are as long; only the room around the wall differs.
        let steps = |rows: &[&str]| {
            let (world, items, player, [a, b]) = draw(rows);
            let terrain = Terrain { world: &world, items: &items, user: None, size: player.size, avoid_hazards: true };
            let grid = Grid::new(&terrain);
            let (a, b) = (grid.index(a).unwrap(), grid.index(b).unwrap());
            assert!(!grid.sees(a, b));
            Search::new(&grid).steps(a, b)
        };
        let narrow = ["S#######", ".#######", ".#######", ".#######", ".......G"];
        let wide = ["S.......", "........", "...##...", "........", "........", ".......G"];
        assert_eq!(steps(&narrow), Some(10));
        assert!(steps(&wide).is_none_or(|steps| steps > 50));
    }

    #[test]
    fn platforms_are_passed_upwards_and_one_way_blocks_forwards() {
        assert_eq!(hops(&["G", "=", "S"]).unwrap(), [[0, 0]]);
        assert!(hops(&["S", "=", "G"]).is_err());
        assert_eq!(hops(&["S>G"]).unwrap(), [[2, 0]]);
        assert!(hops(&["G>S"]).is_err());
        assert_eq!(hops(&["G<S"]).unwrap(), [[0, 0]]);
    }

    #[test]
    fn a_visit_ends_where_it_began_or_stays_without_a_way_back() {
        let visit = |rows: &[&str]| {
            let (world, items, player, [a, b]) = draw(rows);
            let terrain = Terrain { world: &world, items: &items, user: None, size: player.size, avoid_hazards: true };
            let mut home = centre(a, player.size);
            home[0] += 3.;
            (home, round_trip(&terrain, home, home, b), centre(b, player.size))
        };
        let (home, trip, goal) = visit(&["S..............G"]);
        let trip = trip.unwrap();
        assert_eq!(trip.there.last(), Some(&goal));
        assert_eq!(trip.back.unwrap().last(), Some(&home));
        let (_, trip, goal) = visit(&["S>G"]);
        let trip = trip.unwrap();
        assert_eq!(trip.there.last(), Some(&goal));
        assert!(trip.back.is_none());
        assert!(visit(&["S#G"]).1.is_err());
    }

    /// `ITEMS_DAT`, `WORLD_DUMP`, `FROM` and `TO` as for the walking routes.
    #[test]
    #[ignore = "needs a world dump"]
    fn a_dumped_world_is_crossed() {
        let (world, items, player) = crate::mod_menu::walk::tests::dump();
        let pair = crate::mod_menu::walk::tests::pair;
        let terrain = Terrain { world: &world, items: &items, user: Some(1), size: player.size, avoid_hazards: false };
        let began = std::time::Instant::now();
        let hops = route(&terrain, centre(pair("FROM"), player.size), pair("TO")).unwrap();
        println!("{} hops in {:?}", hops.len(), began.elapsed());
        hops.iter().for_each(|&p| println!("{:?}", key(p, player.size)));
    }
}
