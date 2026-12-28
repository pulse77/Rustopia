//! The "Cycle" farm mode: harvest ready trees, collect the drops, place the blocks and break
//! them, collect again, replant, wait for the next tree, repeat.
//!
//! [`decide`] picks the next step from what the client knows and changes nothing. [`Memory`]
//! holds what the farm remembers between frames. [`Cycle`] carries the steps out, only through
//! the session's own `edit_tile`, ordinary walking routes and the movement keys, so reload
//! delays, reach and the server's refusals apply as they do to a player. Items are never
//! dropped, trashed or traded.
use super::automation::{ATTEMPT_LIMIT, FIST, distance, in_reach};
use super::overlay::item_name;
use super::pathfind;
use crate::avatar::{Input, collides_ignoring_one_way};
use crate::interaction::{background, can_tree_grow_here, index, ordinary};
use crate::inventory::Inventory;
use crate::items::ItemDatabase;
use crate::network::Connection;
use crate::world::{TileExtra, World, WorldObject};
use std::collections::{BTreeSet, HashMap};
use std::time::Duration;

const GEMS: u16 = 112;
/// How long the server has to answer a harvest, a placed block or a planted seed.
const ANSWER: Duration = Duration::from_secs(2);
/// Attempts one unanswered request counts for.
const UNANSWERED: u32 = 10;
/// How long one job may go without a request being sent, or a touched drop stay behind.
const STUCK: Duration = Duration::from_secs(5);
/// How long the farm leaves a tile or drop alone after giving up on it.
const RETRY: Duration = Duration::from_secs(60);
/// The farm goes on this long after the player's last movement key.
const RESUME: Duration = Duration::from_secs(3);
/// Drops this many tiles outside the area still belong to the farm.
const MARGIN: i32 = 2;

/// A block and its seed. In items.dat every seed has the odd ID after its block's even ID.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Crop {
    pub block: u16,
    pub seed: u16,
}

impl Crop {
    /// The pair that `id`, the block or the seed, belongs to.
    pub fn of(items: &ItemDatabase, id: u16) -> Result<Self, String> {
        let (block, seed) = (id & !1, id | 1);
        let action = |id: u16| items.records.get(id as usize).map(|i| i.action);
        let placeable = block != 0 && action(block).is_some_and(|a| ordinary(a) && !background(a));
        if placeable && action(seed) == Some(19) {
            Ok(Self { block, seed })
        } else {
            Err(format!("{} can't be farmed. Choose an ordinary block or its seed.", item_name(items, id)))
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Job {
    Harvest,
    Break,
    Place,
    Plant,
}

impl Job {
    fn item(self, crop: Crop) -> u16 {
        match self {
            Job::Harvest | Job::Break => FIST,
            Job::Place => crop.block,
            Job::Plant => crop.seed,
        }
    }
}

/// What a walk or a stretch of attempts is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Goal {
    Work(Job, [i32; 2]),
    Drop(u32),
    /// Waiting beside the tree that is ready first.
    NextTree([i32; 2]),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reason {
    Dead,
    Frozen,
    Dialog,
    /// The server has not answered the last request yet.
    Answer,
    /// Standing on a drop that has not been picked up yet.
    Pickup(u32),
    /// Seconds until the next tree.
    Growing(u32),
    BagFull,
    NothingToPlant,
    Locked,
    /// The server refused this many tiles, or they can't be reached.
    Refused(usize),
    NoGround,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Step {
    Use { job: Job, tile: [i32; 2] },
    Walk { goal: Goal, to: [i32; 2] },
    /// Hold a movement key for this frame.
    Nudge { goal: Goal, right: bool },
    Wait(Reason),
}

impl Step {
    /// What the step works on, except for walks, which have the pathfinder's own limits.
    fn effort(&self) -> Option<Goal> {
        match *self {
            Step::Use { job, tile } => Some(Goal::Work(job, tile)),
            Step::Nudge { goal, .. } => Some(goal),
            Step::Wait(Reason::Pickup(uid)) => Some(Goal::Drop(uid)),
            Step::Walk { .. } | Step::Wait(_) => None,
        }
    }

    pub fn text(&self, items: &ItemDatabase, crop: Crop) -> String {
        let work = |job: Job, [x, y]: [i32; 2]| match job {
            Job::Harvest => format!("Harvesting the tree at {x},{y}."),
            Job::Break => format!("Breaking the block at {x},{y}."),
            Job::Place => format!("Placing {} at {x},{y}.", item_name(items, crop.block)),
            Job::Plant => format!("Planting {} at {x},{y}.", item_name(items, crop.seed)),
        };
        match *self {
            Step::Use { job, tile } => work(job, tile),
            Step::Walk { goal, to: [x, y] } => match goal {
                Goal::Work(Job::Harvest, _) => format!("Walking to the ready tree at {x},{y}."),
                Goal::Work(..) => format!("Walking to {x},{y}."),
                Goal::Drop(_) => format!("Walking to the drop at {x},{y}."),
                Goal::NextTree(_) => format!("Walking to the next tree, at {x},{y}."),
            },
            Step::Nudge { goal: Goal::Drop(_), .. } => "Collecting a drop.".into(),
            Step::Nudge { .. } => "Stepping aside to make room for a block.".into(),
            Step::Wait(reason) => match reason {
                Reason::Dead => "Waiting to respawn.".into(),
                Reason::Frozen => "Waiting: you are frozen.".into(),
                Reason::Dialog => "Waiting for you to close the open window.".into(),
                Reason::Answer => "Waiting for the server.".into(),
                Reason::Pickup(_) => "Collecting a drop.".into(),
                Reason::Growing(left) => format!("Waiting for the next tree: {}.", clock(left)),
                Reason::BagFull => "Your bag is full. Make room and the farm goes on.".into(),
                Reason::NothingToPlant => format!(
                    "Out of {} and {}.",
                    item_name(items, crop.block),
                    item_name(items, crop.seed)
                ),
                Reason::Locked => "The area is locked: you can't build here.".into(),
                Reason::Refused(n) => {
                    format!("{n} tiles were refused or can't be reached. Trying them again within a minute.")
                }
                Reason::NoGround => "No free tile above solid ground in the area.".into(),
            },
        }
    }
}

fn clock(seconds: u32) -> String {
    let (h, m, s) = (seconds / 3600, seconds / 60 % 60, seconds % 60);
    if h > 0 { format!("{h}:{m:02}:{s:02}") } else { format!("{m}:{s:02}") }
}

/// What the farm sees this frame.
pub struct Scene<'a> {
    pub world: &'a World,
    pub items: &'a ItemDatabase,
    pub inventory: &'a Inventory,
    pub position: [f32; 2],
    pub size: [f32; 2],
    pub user: Option<i32>,
    /// Position and size of every avatar here, the player included. No block fits on them.
    pub bodies: Vec<([f32; 2], [f32; 2])>,
    pub dead: bool,
    pub frozen: bool,
    /// A dialog, trade or other window is open.
    pub dialog: bool,
    pub punch_reach: f32,
    pub build_reach: f32,
    pub now: Duration,
    pub area: [i32; 4],
    pub crop: Crop,
    /// Seeds planted only when nothing is left growing.
    pub keep_seeds: u8,
}

fn overlap(a: [f32; 2], a_size: [f32; 2], b: [f32; 2], b_size: [f32; 2]) -> bool {
    a[0] < b[0] + b_size[0] && b[0] < a[0] + a_size[0] && a[1] < b[1] + b_size[1] && b[1] < a[1] + a_size[1]
}

fn corner(tile: [i32; 2]) -> [f32; 2] {
    [tile[0] as f32 * 32., tile[1] as f32 * 32.]
}

/// The tile a drop lies in, by its centre as in `Session::collect_object`.
fn drop_tile(drop: &WorldObject) -> [i32; 2] {
    [((drop.x + 8.) / 32.).floor() as i32, ((drop.y + 8.) / 32.).floor() as i32]
}

impl Scene<'_> {
    fn foreground(&self, tile: [i32; 2]) -> Option<u16> {
        index(self.world, tile).ok().map(|i| self.world.tiles[i].foreground)
    }
    fn stands_in(&self) -> [i32; 2] {
        pathfind::key(self.position, self.size)
    }
    fn covers_self(&self, tile: [i32; 2]) -> bool {
        overlap(self.position, self.size, corner(tile), [32.; 2])
    }
    fn covered(&self, tile: [i32; 2]) -> bool {
        self.covers_self(tile) || self.bodies.iter().any(|(at, size)| overlap(*at, *size, corner(tile), [32.; 2]))
    }
    fn reaches(&self, job: Job, tile: [i32; 2]) -> bool {
        let reach = if job.item(self.crop) == FIST { self.punch_reach } else { self.build_reach };
        in_reach(self.position, self.size, tile, reach)
    }
    fn touches(&self, drop: &WorldObject) -> bool {
        overlap(self.position, self.size, [drop.x, drop.y], [16.; 2])
    }
    fn fits(&self, item: u16) -> bool {
        self.inventory.can_fit(item, self.items)
    }
    fn solid(&self, tile: [i32; 2]) -> bool {
        let Ok(i) = index(self.world, tile) else { return true };
        let kind = self.items.records.get(self.world.tiles[i].foreground as usize).map_or(1, |r| r.collision_type);
        collides_ignoring_one_way(self.world, i, kind, self.user).unwrap_or(true)
    }
    /// The farm's own kinds of drop in and around the area.
    fn drops(&self) -> impl Iterator<Item = &WorldObject> {
        let [ax, ay, bx, by] = self.area;
        let columns = ax.min(bx) - MARGIN..=ax.max(bx) + MARGIN;
        let rows = ay.min(by) - MARGIN..=ay.max(by) + MARGIN;
        self.world.objects.iter().filter(move |o| {
            let [x, y] = drop_tile(o);
            (o.item == GEMS || o.item == self.crop.block || o.item == self.crop.seed)
                && columns.contains(&x)
                && rows.contains(&y)
        })
    }
}

/// Totals since the farm was started.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Counts {
    pub harvested: u32,
    pub broken: u32,
    pub planted: u32,
    /// Blocks and seeds picked up. Gems are not counted.
    pub collected: u32,
}

struct Sent {
    job: Job,
    tile: [i32; 2],
    at: Duration,
}

#[derive(Default)]
pub struct Memory {
    pub counts: Counts,
    /// The walk under way, if the farm started one.
    pub walk: Option<Goal>,
    /// Tiles the farm put a block on. Only these are broken.
    placed: BTreeSet<[i32; 2]>,
    /// Unanswered or fruitless attempts on a tile.
    attempts: HashMap<[i32; 2], u32>,
    /// Tiles and drops left alone until a time.
    skip_tiles: HashMap<[i32; 2], Duration>,
    skip_drops: HashMap<u32, Duration>,
    sent: Option<Sent>,
    /// What the farm is busy with, and since when without anything being sent.
    effort: Option<(Goal, Duration)>,
    /// Damage last seen on the block being broken.
    damage: u8,
    /// The farm's blocks and seeds on the ground, as last seen.
    drops: Vec<WorldObject>,
    /// Placing and breaking: drops wait until the blocks are used up.
    breaking: bool,
}

impl Memory {
    fn give_up(&mut self, goal: Goal, now: Duration) {
        match goal {
            Goal::Work(_, tile) | Goal::NextTree(tile) => {
                self.attempts.remove(&tile);
                self.skip_tiles.insert(tile, now + RETRY);
            }
            Goal::Drop(uid) => {
                self.skip_drops.insert(uid, now + RETRY);
            }
        }
    }

    fn count_attempts(&mut self, job: Job, tile: [i32; 2], n: u32, now: Duration) {
        let attempts = self.attempts.entry(tile).or_default();
        *attempts += n;
        if *attempts >= ATTEMPT_LIMIT {
            self.give_up(Goal::Work(job, tile), now);
        }
    }

    /// Forgets the walk and the time spent, without blaming their targets.
    fn interrupt(&mut self) {
        self.walk = None;
        self.effort = None;
    }

    /// Takes in what changed since the last frame. `walking`: the farm's own route is under way.
    pub fn observe(&mut self, s: &Scene, walking: bool) {
        let now = s.now;
        self.skip_tiles.retain(|_, until| *until > now);
        self.skip_drops.retain(|_, until| *until > now);
        if let Some(Sent { job, tile, at }) = self.sent.take() {
            let foreground = s.foreground(tile).unwrap_or(0);
            let done = match job {
                Job::Harvest => foreground != s.crop.seed,
                Job::Break => foreground != s.crop.block,
                Job::Place => foreground == s.crop.block,
                Job::Plant => foreground == s.crop.seed,
            };
            if done {
                self.attempts.remove(&tile);
                match job {
                    Job::Harvest => self.counts.harvested += 1,
                    Job::Break => {
                        self.counts.broken += 1;
                        self.placed.remove(&tile);
                    }
                    Job::Place => {}
                    Job::Plant => self.counts.planted += 1,
                }
            } else if job == Job::Break {
                // Damage shows that the server accepts the punches.
                let damage = index(s.world, tile).map_or(0, |i| s.world.tiles[i].damage.amount);
                if damage > self.damage {
                    self.attempts.remove(&tile);
                }
                self.damage = damage;
                self.sent = Some(Sent { job, tile, at });
            } else if now.saturating_sub(at) < ANSWER {
                self.sent = Some(Sent { job, tile, at });
            } else {
                self.count_attempts(job, tile, UNANSWERED, now);
            }
        }
        // An empty tile stays listed: the server's answer may still be on its way.
        self.placed.retain(|t| s.foreground(*t).is_some_and(|f| f == 0 || f == s.crop.block));
        if !walking && let Some(goal) = self.walk.take() {
            let arrived = match goal {
                Goal::Work(job, tile) => s.reaches(job, tile),
                Goal::NextTree(tile) => s.reaches(Job::Harvest, tile),
                Goal::Drop(uid) => s
                    .world
                    .objects
                    .iter()
                    .find(|o| o.uid == uid)
                    .is_none_or(|o| s.touches(o) || drop_tile(o) == s.stands_in()),
            };
            if !arrived {
                self.give_up(goal, now);
            }
        }
        // A near server takes a drop away before the next frame, so its pickup is never seen
        // under way: one that is gone from where the player stands was picked up too.
        let present: BTreeSet<u32> = s.world.objects.iter().map(|o| o.uid).collect();
        let gone = self.drops.iter().filter(|o| !present.contains(&o.uid));
        self.counts.collected +=
            gone.filter(|o| o.picked_at.is_some() || s.touches(o)).map(|o| u32::from(o.amount)).sum::<u32>();
        self.drops.clear();
        self.drops.extend(s.drops().filter(|o| o.item != GEMS).cloned());
    }

    /// Records a step that was carried out. `sent`: a request went to the server.
    pub fn acted(&mut self, step: &Step, sent: bool, now: Duration) {
        match step {
            Step::Use { job, .. } => self.breaking = matches!(job, Job::Place | Job::Break),
            Step::Walk { goal, .. } | Step::Nudge { goal, .. } => {
                self.breaking = matches!(goal, Goal::Work(Job::Place | Job::Break, _));
            }
            Step::Wait(Reason::Answer | Reason::Dialog) => {}
            Step::Wait(_) => self.breaking = false,
        }
        if let Step::Use { job, tile } = *step
            && sent
        {
            if !matches!(&self.sent, Some(s) if s.job == job && s.tile == tile) {
                self.damage = 0;
            }
            self.sent = Some(Sent { job, tile, at: now });
            self.effort = None;
            match job {
                Job::Place => {
                    self.placed.insert(tile);
                }
                Job::Break => self.count_attempts(job, tile, 1, now),
                Job::Harvest | Job::Plant => {}
            }
            return;
        }
        match (step.effort(), self.effort) {
            (Some(goal), Some((current, since))) if goal == current => {
                if now.saturating_sub(since) > STUCK {
                    self.effort = None;
                    self.give_up(goal, now);
                }
            }
            (goal, _) => self.effort = goal.map(|goal| (goal, now)),
        }
    }

    /// The session refused a request with an error.
    pub fn refused(&mut self, job: Job, tile: [i32; 2], now: Duration) {
        self.count_attempts(job, tile, UNANSWERED, now);
    }
}

/// The area's tiles by what can be done with them.
#[derive(Default)]
struct Survey {
    ready: Vec<[i32; 2]>,
    blocks: Vec<[i32; 2]>,
    /// Empty, above ground that holds a tree. Used for blocks first, then for a tree.
    free: Vec<[i32; 2]>,
    /// Trees of the crop, ready or not.
    trees: usize,
    /// The tree that is ready first, and the seconds left.
    next: Option<([i32; 2], u32)>,
    locked: usize,
    skipped: usize,
}

fn survey(s: &Scene, m: &Memory) -> Survey {
    let mut v = Survey::default();
    let [ax, ay, bx, by] = s.area;
    let (w, h) = (s.world.width as i32, s.world.height as i32);
    for y in ay.min(by).max(0)..=ay.max(by).min(h - 1) {
        for x in ax.min(bx).max(0)..=ax.max(bx).min(w - 1) {
            let at = [x, y];
            let i = (y * w + x) as usize;
            let tile = &s.world.tiles[i];
            let tree = match &tile.extra {
                Some(TileExtra::Tree(tree)) if tile.foreground == s.crop.seed => Some(tree),
                _ => None,
            };
            let own = tile.foreground == s.crop.block && m.placed.contains(&at);
            let free = tile.foreground == 0
                && tile.extra.is_none()
                && can_tree_grow_here(s.world, Some(s.items), at)
                && !m.placed.contains(&[x, y + 1]);
            if tree.is_none() && !own && !free {
                continue;
            }
            if !s.world.can_edit(i, s.user).unwrap_or(false) {
                v.locked += 1;
                continue;
            }
            v.trees += usize::from(tree.is_some());
            if m.skip_tiles.contains_key(&at) {
                v.skipped += 1;
                continue;
            }
            if let Some(tree) = tree {
                let mut tree = tree.clone();
                tree.advance(s.now);
                // One second more than the item says: a punch too early only damages the tree.
                let grow = s.items.records.get(tile.foreground as usize).map_or(0, |r| r.grow_time);
                let left = grow.saturating_add(1).saturating_sub(tree.elapsed);
                if left == 0 {
                    v.ready.push(at);
                } else if v.next.is_none_or(|(_, best)| left < best) {
                    v.next = Some((at, left));
                }
            } else if own {
                v.blocks.push(at);
            } else {
                v.free.push(at);
            }
        }
    }
    v
}

/// The nearest of `tiles` in reach, else a walk to one of them.
fn work(s: &Scene, m: &Memory, job: Job, tiles: &[[i32; 2]]) -> Option<Step> {
    let nearest = |reachable: bool| {
        tiles
            .iter()
            .copied()
            .filter(|t| !reachable || s.reaches(job, *t))
            .min_by(|a, b| distance(s.position, *a).total_cmp(&distance(s.position, *b)))
    };
    if let Some(tile) = nearest(true) {
        return Some(Step::Use { job, tile });
    }
    // Keep to the walk under way, although another tile may have become nearer.
    let tile = match m.walk {
        Some(Goal::Work(j, tile)) if j == job && tiles.contains(&tile) => tile,
        _ => nearest(false)?,
    };
    Some(Step::Walk { goal: Goal::Work(job, tile), to: tile })
}

fn place(s: &Scene, m: &Memory, free: &[[i32; 2]]) -> Option<Step> {
    let open: Vec<_> = free.iter().copied().filter(|t| !s.covered(*t)).collect();
    if !open.is_empty() {
        return work(s, m, Job::Place, &open);
    }
    // The player stands on the only free tile: step off it, to the nearer side.
    let tile = free.iter().copied().find(|t| s.covers_self(*t))?;
    let right = s.position[0] + s.size[0] * 0.5 >= tile[0] as f32 * 32. + 16.;
    let safe = |right: bool| {
        let side = [tile[0] + if right { 1 } else { -1 }, tile[1]];
        !s.solid(side) && can_tree_grow_here(s.world, Some(s.items), side)
    };
    let right = if safe(right) { right } else { !right };
    safe(right).then_some(Step::Nudge { goal: Goal::Work(Job::Place, tile), right })
}

fn collect(s: &Scene, m: &Memory) -> Option<Step> {
    let mut wanted = Vec::new();
    for drop in s.drops().filter(|o| s.fits(o.item) && !m.skip_drops.contains_key(&o.uid)) {
        if s.touches(drop) {
            return Some(Step::Wait(Reason::Pickup(drop.uid)));
        }
        if !s.solid(drop_tile(drop)) {
            wanted.push(drop);
        }
    }
    let far = |o: &WorldObject| (o.x + 8. - s.position[0]).hypot(o.y + 8. - s.position[1]);
    let drop = match m.walk {
        Some(Goal::Drop(uid)) => wanted.iter().find(|o| o.uid == uid),
        _ => None,
    }
    .or_else(|| wanted.iter().min_by(|a, b| far(a).total_cmp(&far(b))))?;
    let (goal, to) = (Goal::Drop(drop.uid), drop_tile(drop));
    Some(if to == s.stands_in() {
        Step::Nudge { goal, right: drop.x + 8. > s.position[0] + s.size[0] * 0.5 }
    } else {
        Step::Walk { goal, to }
    })
}

/// The next step, or why there is none.
pub fn decide(s: &Scene, m: &Memory) -> Step {
    if s.dead {
        return Step::Wait(Reason::Dead);
    }
    if s.dialog {
        return Step::Wait(Reason::Dialog);
    }
    if s.frozen {
        return Step::Wait(Reason::Frozen);
    }
    // One request at a time: a second seed on a tile just planted would be a splice.
    if m.sent.as_ref().is_some_and(|sent| sent.job != Job::Break) {
        return Step::Wait(Reason::Answer);
    }
    let v = survey(s, m);
    let (blocks, seeds) = (s.inventory.quantity(s.crop.block), s.inventory.quantity(s.crop.seed));
    if let Some(step) = work(s, m, Job::Break, &v.blocks) {
        return step;
    }
    // With a full stack of blocks, use some first, unless only a harvest makes room for that.
    if (s.fits(s.crop.block) || blocks > 0 && v.free.is_empty())
        && let Some(step) = work(s, m, Job::Harvest, &v.ready)
    {
        return step;
    }
    let placing = if blocks > 0 { place(s, m, &v.free) } else { None };
    if m.breaking && let Some(step) = placing {
        return step;
    }
    if let Some(step) = collect(s, m).or(placing) {
        return step;
    }
    if (seeds > s.keep_seeds || seeds > 0 && v.trees == 0)
        && let Some(step) = work(s, m, Job::Plant, &v.free)
    {
        return step;
    }
    if !v.ready.is_empty() {
        return Step::Wait(Reason::BagFull);
    }
    if let Some((tile, left)) = v.next {
        return if s.reaches(Job::Harvest, tile) {
            Step::Wait(Reason::Growing(left))
        } else {
            Step::Walk { goal: Goal::NextTree(tile), to: tile }
        };
    }
    Step::Wait(if s.drops().any(|o| !s.fits(o.item)) {
        Reason::BagFull
    } else if v.skipped > 0 {
        Reason::Refused(v.skipped)
    } else if v.locked > 0 && v.free.is_empty() {
        Reason::Locked
    } else if blocks == 0 && seeds == 0 {
        Reason::NothingToPlant
    } else {
        Reason::NoGround
    })
}

/// The route the menu is following.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Routing {
    Idle,
    /// Started by the farm.
    Farm,
    /// Started by the player or a script.
    Other,
}

/// What the menu does for the farm this frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Act {
    None,
    Walk([i32; 2]),
    /// End the farm's own route.
    Halt,
    Keys(Input),
}

/// Runs the farm.
#[derive(Default)]
pub struct Cycle {
    pub status: String,
    pub crop: Option<Crop>,
    memory: Memory,
    /// The crop was settled since the last start.
    settled: bool,
    hold: Duration,
}

impl Cycle {
    /// Starts over, and still breaks the blocks it had placed.
    pub fn restart(&mut self) {
        self.memory = Memory { placed: std::mem::take(&mut self.memory.placed), ..Memory::default() };
        self.settled = false;
        self.status.clear();
    }
    /// Another world: nothing remembered applies.
    pub fn left_world(&mut self) {
        *self = Self { crop: self.crop, ..Self::default() };
    }
    pub fn counts(&self) -> Counts {
        self.memory.counts
    }

    /// Why the farm must leave the avatar alone, if it must. `manual`: a movement key is held.
    fn paused(&mut self, now: Duration, manual: bool, routing: Routing) -> Option<String> {
        if manual {
            self.hold = now + RESUME;
        }
        let text = if now < self.hold {
            format!("Paused while you move. Goes on {} seconds after you stop.", RESUME.as_secs())
        } else if routing == Routing::Other {
            "Paused until your route ends.".to_string()
        } else {
            return None;
        };
        self.memory.interrupt();
        Some(text)
    }

    /// Uses `choice` when the player set one, else the item selected at the start.
    fn settle_crop(&mut self, items: &ItemDatabase, choice: Option<u16>, selected: u16) -> Result<Crop, String> {
        if let Some(id) = choice {
            self.crop = Some(Crop::of(items, id)?);
        } else if !self.settled
            && let Ok(crop) = Crop::of(items, selected)
        {
            self.crop = Some(crop);
        }
        self.settled = self.crop.is_some();
        self.crop.ok_or("Select the block or the seed to farm.".into())
    }

    /// One frame of farming.
    pub fn tick(
        &mut self,
        connection: &mut Connection,
        area: Option<[i32; 4]>,
        choice: Option<u16>,
        keep_seeds: u8,
        manual: bool,
        routing: Routing,
    ) -> Act {
        let now = connection.clock();
        let halt = if routing == Routing::Farm { Act::Halt } else { Act::None };
        if let Some(text) = self.paused(now, manual, routing) {
            self.status = text;
            return halt;
        }
        let session = &mut connection.session;
        let (Some(world), Some(items), Some(player)) =
            (session.world.as_ref(), session.items.clone(), session.avatars.local())
        else {
            return halt;
        };
        let Some(area) = area else {
            self.status = "Mark the farm area with Alt+drag.".into();
            return halt;
        };
        let crop = match self.settle_crop(&items, choice, session.inventory.selected) {
            Ok(crop) => crop,
            Err(text) => {
                self.status = text;
                return halt;
            }
        };
        let scene = Scene {
            world,
            items: &items,
            inventory: &session.inventory,
            position: player.position,
            size: player.size,
            user: player.user_id,
            bodies: session.avatars.actors.values().map(|a| (a.position, a.size)).collect(),
            dead: player.dead,
            frozen: player.frozen,
            dialog: session.dialog_open() || session.trading(),
            punch_reach: session.reach_for(FIST),
            build_reach: session.reach_for(crop.block),
            now,
            area,
            crop,
            keep_seeds,
        };
        self.memory.observe(&scene, routing == Routing::Farm);
        let step = decide(&scene, &self.memory);
        self.status = step.text(&items, crop);
        let mut sent = false;
        let act = match step {
            Step::Use { job, tile } => {
                session.inventory.selected = job.item(crop);
                match session.edit_tile(tile) {
                    Ok(done) => sent = done,
                    Err(error) => {
                        self.memory.refused(job, tile, now);
                        self.status = error;
                    }
                }
                halt
            }
            Step::Walk { goal, to } => {
                // With a seed in hand, planting shoes would splice it into trees on the way.
                session.inventory.selected = FIST;
                if routing == Routing::Farm && self.memory.walk == Some(goal) {
                    Act::None
                } else {
                    self.memory.walk = Some(goal);
                    Act::Walk(to)
                }
            }
            Step::Nudge { .. } if routing == Routing::Farm => Act::Halt,
            Step::Nudge { right, .. } => Act::Keys(Input { left: !right, right, ..Input::default() }),
            Step::Wait(_) => halt,
        };
        if !matches!(act, Act::Walk(_) | Act::None) {
            self.memory.walk = None;
        }
        self.memory.acted(&step, sent, now);
        act
    }
}

#[cfg(test)]
#[path = "farm_cycle_tests.rs"]
mod tests;
