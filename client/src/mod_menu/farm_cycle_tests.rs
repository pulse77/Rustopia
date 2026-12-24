use super::*;
use crate::world::{LockData, TreeGrowth};

const BLOCK: u16 = 2;
const SEED: u16 = 3;
const CROP: Crop = Crop { block: BLOCK, seed: SEED };
const GROW: u32 = 31;
const FRAME: Duration = Duration::from_millis(200);

/// A small server and avatar around the decision function. The world is 8x8 with a floor in
/// row 4; the farm area is the row above it.
struct Sim {
    world: World,
    items: ItemDatabase,
    inventory: Inventory,
    memory: Memory,
    position: [f32; 2],
    now: Duration,
    area: [i32; 4],
    keep: u8,
    dead: bool,
    frozen: bool,
    dialog: bool,
    reach: f32,
    others: Vec<([f32; 2], [f32; 2])>,
    walking: Option<[i32; 2]>,
    /// The server ignores requests on these tiles.
    refuses: Vec<[i32; 2]>,
    /// No route leads to these tiles.
    unreachable: Vec<[i32; 2]>,
    /// The server answers a pickup within the same frame.
    near: bool,
    broken: u32,
    steps: Vec<Step>,
}

impl Sim {
    fn new() -> Self {
        let (world, mut items, _) = crate::avatar::tests::scene();
        let template = items.records[0].clone();
        for id in 2..113 {
            let mut item = template.clone();
            item.id = id;
            item.max_amount = 200;
            items.records.push(item);
        }
        let block = &mut items.records[usize::from(BLOCK)];
        (block.action, block.collision_type, block.break_hits) = (17, 1, 18);
        let seed = &mut items.records[usize::from(SEED)];
        (seed.action, seed.grow_time) = (19, GROW);
        let mut inventory = Inventory { capacity: 20, ready: true, ..Inventory::default() };
        inventory.add(FIST, 1, &items).unwrap();
        Self {
            world,
            items,
            inventory,
            memory: Memory::default(),
            position: pathfind::place([3, 3], [20., 30.]),
            now: Duration::from_secs(10),
            area: [1, 3, 6, 3],
            keep: 0,
            dead: false,
            frozen: false,
            dialog: false,
            reach: 64.,
            others: Vec::new(),
            walking: None,
            refuses: Vec::new(),
            unreachable: Vec::new(),
            near: false,
            broken: 0,
            steps: Vec::new(),
        }
    }
    fn give(mut self, item: u16, amount: u8) -> Self {
        self.inventory.add(item, amount, &self.items).unwrap();
        self
    }
    fn at(&self, [x, y]: [i32; 2]) -> usize {
        (y * self.world.width as i32 + x) as usize
    }
    fn tree(&mut self, tile: [i32; 2], elapsed: u32) {
        let i = self.at(tile);
        self.world.tiles[i].foreground = SEED;
        self.world.tiles[i].extra = Some(TileExtra::Tree(TreeGrowth::new(elapsed, 4, self.now)));
    }
    fn drop(&mut self, item: u16, amount: u8, tile: [i32; 2]) -> u32 {
        self.world.last_object_uid += 1;
        self.world.objects.push(WorldObject {
            item,
            x: tile[0] as f32 * 32. + 8.,
            y: tile[1] as f32 * 32. + 8.,
            amount,
            flags: 0,
            uid: self.world.last_object_uid,
            spawned_at: Some(self.now),
            picked_at: None,
        });
        self.world.last_object_uid
    }
    /// Lets the farm look and decide, without acting.
    fn decide(&mut self) -> Step {
        let mut bodies = self.others.clone();
        bodies.push((self.position, [20., 30.]));
        let scene = Scene {
            world: &self.world,
            items: &self.items,
            inventory: &self.inventory,
            position: self.position,
            size: [20., 30.],
            user: Some(77),
            bodies,
            dead: self.dead,
            frozen: self.frozen,
            dialog: self.dialog,
            punch_reach: self.reach,
            build_reach: self.reach,
            now: self.now,
            area: self.area,
            crop: CROP,
            keep_seeds: self.keep,
        };
        self.memory.observe(&scene, self.walking.is_some());
        decide(&scene, &self.memory)
    }
    /// One frame: decide, act, answer as the server, move and pick up.
    fn step(&mut self) -> Step {
        let step = self.decide();
        let mut sent = false;
        match step {
            Step::Use { job, tile } => {
                self.walking = None;
                self.memory.walk = None;
                assert!(in_reach(self.position, [20., 30.], tile, self.reach), "{step:?} is out of reach");
                sent = true;
                self.serve(job, tile);
            }
            Step::Walk { goal, to } => {
                if self.walking.is_none() || self.memory.walk != Some(goal) {
                    self.walking = Some(to);
                    self.memory.walk = Some(goal);
                }
            }
            Step::Nudge { right, .. } => {
                self.walking = None;
                self.memory.walk = None;
                self.position[0] += if right { 8. } else { -8. };
            }
            Step::Wait(_) => {
                self.walking = None;
                self.memory.walk = None;
            }
        }
        self.memory.acted(&step, sent, self.now);
        self.now += FRAME;
        if let Some(to) = self.walking {
            let goal = pathfind::place(to, [20., 30.]);
            let left = goal[0] - self.position[0];
            if self.unreachable.contains(&to) {
                self.walking = None;
            } else {
                self.position[0] += left.clamp(-32., 32.);
                if left.abs() <= 32. {
                    self.walking = None;
                }
            }
        }
        self.pick_up();
        if self.near {
            self.pick_up();
        }
        if self.steps.last() != Some(&step) {
            self.steps.push(step);
        }
        step
    }
    fn serve(&mut self, job: Job, tile: [i32; 2]) {
        let i = self.at(tile);
        assert_ne!(self.world.tiles[i].foreground, 1, "the floor must stay");
        if job == Job::Plant || job == Job::Place {
            assert_eq!(self.world.tiles[i].foreground, 0, "{job:?} on an occupied tile");
            assert!(self.world.tiles[i].extra.is_none());
            assert!(self.inventory.quantity(job.item(CROP)) > 0);
        }
        if self.refuses.contains(&tile) {
            return;
        }
        match job {
            Job::Plant => {
                self.inventory.remove(SEED, 1).unwrap();
                self.tree(tile, 0);
            }
            Job::Place => {
                self.inventory.remove(BLOCK, 1).unwrap();
                self.world.tiles[i].foreground = BLOCK;
            }
            Job::Harvest => {
                let Some(TileExtra::Tree(tree)) = &self.world.tiles[i].extra else { panic!("no tree") };
                let mut tree = tree.clone();
                tree.advance(self.now);
                assert!(tree.elapsed >= GROW, "punched a tree that was not ready");
                self.world.tiles[i].extra = None;
                self.world.tiles[i].foreground = 0;
                self.drop(BLOCK, 3, tile);
            }
            Job::Break => {
                self.world.tiles[i].damage.amount += 6;
                if self.world.tiles[i].damage.amount >= 18 {
                    self.world.tiles[i].damage = Default::default();
                    self.world.tiles[i].foreground = 0;
                    self.broken += 1;
                    // Of every four blocks, two give a seed, one a block and one gems.
                    let item = [SEED, BLOCK, SEED, GEMS][self.broken as usize % 4];
                    self.drop(item, 1, tile);
                }
            }
        }
    }
    fn pick_up(&mut self) {
        // Requests of the last frame are answered, then new ones are made.
        let taken: Vec<_> = self.world.objects.iter().filter(|o| o.picked_at.is_some()).cloned().collect();
        self.world.objects.retain(|o| o.picked_at.is_none());
        for drop in taken {
            self.inventory.pick_up(drop.item, drop.amount, &self.items).unwrap();
        }
        for drop in &mut self.world.objects {
            let grown = drop.spawned_at.is_none_or(|at| self.now - at > Duration::from_millis(630));
            if grown
                && overlap(self.position, [20., 30.], [drop.x, drop.y], [16.; 2])
                && self.inventory.can_fit(drop.item, &self.items)
            {
                drop.picked_at = Some(self.now);
            }
        }
    }
    /// Steps until `test` is true.
    fn until(&mut self, what: &str, test: impl Fn(&Sim) -> bool) {
        for _ in 0..5000 {
            if test(self) {
                return;
            }
            self.step();
        }
        panic!("never: {what}; last steps {:?}", &self.steps[self.steps.len().saturating_sub(12)..]);
    }
    fn trees(&self) -> usize {
        self.world.tiles.iter().filter(|t| t.foreground == SEED).count()
    }
}

#[test]
fn a_near_server_changes_no_counts() {
    let mut sim = Sim::new().give(SEED, 6);
    sim.near = true;
    sim.until("three harvests of the whole row", |s| s.memory.counts.harvested >= 18);
    let counts = sim.memory.counts;
    assert!(counts.collected >= counts.broken, "{counts:?}");
}

#[test]
fn the_farm_runs_several_cycles_by_itself() {
    let mut sim = Sim::new().give(SEED, 6);
    sim.until("three harvests of the whole row", |s| s.memory.counts.harvested >= 18);
    let counts = sim.memory.counts;
    assert!(counts.planted >= 18 && counts.broken >= 36, "{counts:?}");
    assert!(counts.collected >= counts.broken, "{counts:?}");
    assert_eq!(counts.broken, sim.broken);
    assert!(sim.steps.iter().any(|s| matches!(s, Step::Wait(Reason::Growing(_)))));
    assert!(sim.world.tiles[32..40].iter().all(|t| t.foreground == 1), "the floor is untouched");
}

#[test]
fn one_cycle_goes_through_its_stages_in_order() {
    let mut sim = Sim::new();
    sim.tree([4, 3], GROW + 1);
    sim.until("a replanted seed", |s| s.memory.counts.planted > 0);
    let first = |test: fn(&Step) -> bool| sim.steps.iter().position(test).unwrap();
    let order = [
        first(|s| matches!(s, Step::Use { job: Job::Harvest, .. })),
        first(|s| matches!(s, Step::Wait(Reason::Pickup(_)))),
        first(|s| matches!(s, Step::Use { job: Job::Place, .. })),
        first(|s| matches!(s, Step::Use { job: Job::Break, .. })),
        first(|s| matches!(s, Step::Use { job: Job::Plant, .. })),
    ];
    assert!(order.is_sorted(), "{:?}", sim.steps);
}

#[test]
fn crops_pair_even_blocks_with_the_next_odd_seed() {
    let mut sim = Sim::new();
    assert_eq!(Crop::of(&sim.items, BLOCK), Ok(CROP));
    assert_eq!(Crop::of(&sim.items, SEED), Ok(CROP));
    // The fist, a background, a door, bedrock, an item without a seed and an unknown ID.
    for (id, action) in [(18, 0), (4, 18), (6, 13), (8, 15), (10, 2)] {
        sim.items.records[id].action = action;
        sim.items.records[id + 1].action = 19;
        assert!(Crop::of(&sim.items, id as u16).is_err(), "{id}");
    }
    sim.items.records[12].action = 17;
    assert!(Crop::of(&sim.items, 12).is_err());
    assert!(Crop::of(&sim.items, 0).is_err() && Crop::of(&sim.items, 60000).is_err());
}

#[test]
fn the_selected_item_is_the_crop_unless_one_was_chosen() {
    let mut sim = Sim::new();
    sim.items.records[20].action = 17;
    sim.items.records[21].action = 19;
    let mut cycle = Cycle::default();
    assert!(cycle.settle_crop(&sim.items, None, FIST).is_err(), "nothing to farm yet");
    assert_eq!(cycle.settle_crop(&sim.items, None, SEED), Ok(CROP));
    // The farm itself selects the fist and items while it works.
    assert_eq!(cycle.settle_crop(&sim.items, None, 20), Ok(CROP));
    cycle.restart();
    assert_eq!(cycle.settle_crop(&sim.items, None, FIST), Ok(CROP), "a restart keeps the crop");
    cycle.restart();
    assert_eq!(cycle.settle_crop(&sim.items, None, 21), Ok(Crop { block: 20, seed: 21 }));
    assert_eq!(cycle.settle_crop(&sim.items, Some(BLOCK), 21), Ok(CROP));
    assert!(cycle.settle_crop(&sim.items, Some(FIST), 21).is_err());
}

#[test]
fn a_full_bag_stops_the_harvest_until_there_is_room() {
    let mut sim = Sim::new();
    sim.tree([4, 3], GROW + 1);
    sim.inventory.capacity = 1;
    assert_eq!(sim.step(), Step::Wait(Reason::BagFull));
    sim.inventory.capacity = 20;
    assert_eq!(sim.step(), Step::Use { job: Job::Harvest, tile: [4, 3] });
}

#[test]
fn a_full_stack_of_blocks_is_used_before_the_harvest() {
    let mut sim = Sim::new().give(BLOCK, 200);
    sim.tree([4, 3], GROW + 1);
    assert!(matches!(sim.step(), Step::Use { job: Job::Place, .. }));
    // Without a free tile, only the harvest makes one.
    let mut sim = Sim::new().give(BLOCK, 200);
    for x in 1..=6 {
        sim.tree([x, 3], GROW + 1);
    }
    assert!(matches!(sim.step(), Step::Use { job: Job::Harvest, .. }));
}

#[test]
fn drops_that_do_not_fit_or_do_not_belong_to_the_farm_are_left() {
    let mut sim = Sim::new().give(SEED, 200);
    sim.keep = 200;
    sim.tree([3, 3], 0);
    sim.drop(SEED, 1, [5, 3]);
    sim.drop(40, 1, [5, 3]);
    assert!(matches!(sim.step(), Step::Wait(Reason::Growing(_))));
    let uid = sim.drop(BLOCK, 1, [5, 3]);
    assert_eq!(sim.step(), Step::Walk { goal: Goal::Drop(uid), to: [5, 3] });
}

#[test]
fn it_says_when_there_is_nothing_to_plant() {
    let mut sim = Sim::new();
    let step = sim.step();
    assert_eq!(step, Step::Wait(Reason::NothingToPlant));
    assert!(step.text(&sim.items, CROP).starts_with("Out of"));
}

#[test]
fn without_blocks_it_plants_and_without_seeds_it_breaks() {
    let mut sim = Sim::new().give(SEED, 2);
    assert!(matches!(sim.step(), Step::Use { job: Job::Plant, .. }));
    let mut sim = Sim::new().give(BLOCK, 2);
    assert!(matches!(sim.step(), Step::Use { job: Job::Place, .. }));
}

#[test]
fn seeds_kept_back_are_planted_only_when_nothing_is_growing() {
    let mut sim = Sim::new().give(SEED, 5);
    sim.keep = 3;
    sim.until("waiting for the trees", |s| matches!(s.steps.last(), Some(Step::Wait(Reason::Growing(_)))));
    assert_eq!((sim.trees(), sim.inventory.quantity(SEED)), (2, 3));
    let mut sim = Sim::new().give(SEED, 3);
    sim.keep = 3;
    assert!(matches!(sim.step(), Step::Use { job: Job::Plant, .. }));
}

#[test]
fn a_tile_the_server_refuses_is_given_up_and_tried_again_later() {
    let mut sim = Sim::new().give(SEED, 1);
    sim.area = [4, 3, 4, 3];
    sim.refuses = vec![[4, 3]];
    let start = sim.now;
    sim.until("giving up", |s| s.steps.last() == Some(&Step::Wait(Reason::Refused(1))));
    let requests = sim.steps.iter().filter(|s| matches!(s, Step::Use { .. })).count();
    assert_eq!(requests as u32, ATTEMPT_LIMIT / UNANSWERED);
    assert!(sim.now - start < Duration::from_secs(10));
    sim.refuses.clear();
    sim.until("another try", |s| s.trees() == 1);
    assert!(sim.now - start > RETRY);
}

#[test]
fn a_block_that_takes_no_damage_is_given_up_but_a_hard_one_is_not() {
    let mut sim = Sim::new().give(BLOCK, 1);
    sim.area = [4, 3, 4, 3];
    sim.step();
    sim.refuses = vec![[4, 3]];
    sim.until("giving up", |s| s.steps.last() == Some(&Step::Wait(Reason::Refused(1))));
    // A block needing more hits than the limit shows damage, so the farm goes on.
    let mut sim = Sim::new().give(BLOCK, 1);
    sim.area = [4, 3, 4, 3];
    sim.step();
    let i = sim.at([4, 3]);
    for n in 0..ATTEMPT_LIMIT * 2 {
        assert!(matches!(sim.step(), Step::Use { job: Job::Break, .. }));
        sim.world.tiles[i].damage.amount = if n % 2 == 0 { 1 } else { 2 };
    }
}

#[test]
fn unreachable_tiles_and_drops_are_skipped() {
    let mut sim = Sim::new().give(SEED, 1);
    sim.reach = 16.;
    sim.position = pathfind::place([1, 3], [20., 30.]);
    sim.area = [5, 3, 6, 3];
    sim.unreachable = vec![[5, 3]];
    let uid = sim.drop(BLOCK, 1, [5, 3]);
    assert_eq!(sim.step(), Step::Walk { goal: Goal::Drop(uid), to: [5, 3] });
    assert_eq!(sim.step(), Step::Walk { goal: Goal::Work(Job::Plant, [5, 3]), to: [5, 3] });
    sim.until("the other tile", |s| s.trees() == 1);
    assert_eq!(sim.world.tiles[sim.at([6, 3])].foreground, SEED);
}

#[test]
fn a_drop_that_is_never_handed_over_is_given_up() {
    let mut sim = Sim::new();
    let uid = sim.drop(BLOCK, 1, [3, 3]);
    let start = sim.now;
    loop {
        let step = sim.decide();
        if step != Step::Wait(Reason::Pickup(uid)) {
            assert_eq!(step, Step::Wait(Reason::NothingToPlant));
            break;
        }
        sim.memory.acted(&step, false, sim.now);
        sim.now += FRAME;
        assert!(sim.now - start < STUCK * 2);
    }
}

#[test]
fn locked_doors_and_bedrock_tiles_are_never_touched() {
    let mut sim = Sim::new().give(SEED, 6).give(BLOCK, 3);
    for (x, foreground) in [(1, 6), (2, 8), (3, BLOCK), (4, 6), (5, 8)] {
        let i = sim.at([x, 3]);
        sim.world.tiles[i].foreground = foreground;
    }
    sim.position = pathfind::place([7, 3], [20., 30.]);
    // The block at 3,3 was there before, so it is not the farm's to break.
    sim.until("a tree on the only free tile", |s| s.trees() == 1);
    for (x, foreground) in [(1, 6), (2, 8), (3, BLOCK), (4, 6), (5, 8)] {
        assert_eq!(sim.world.tiles[sim.at([x, 3])].foreground, foreground);
    }
    // Someone else's lock over the area.
    let mut sim = Sim::new().give(SEED, 6);
    sim.world.tiles[0].foreground = 40;
    sim.world.tiles[0].extra =
        Some(TileExtra::Lock(LockData { flags: 0, owner: 5, access: vec![], guild: None, modern_tail: None }));
    sim.world.world_lock = Some(0);
    assert_eq!(sim.step(), Step::Wait(Reason::Locked));
}

#[test]
fn it_waits_beside_the_tree_that_is_ready_first() {
    let mut sim = Sim::new();
    sim.reach = 0.;
    sim.position = pathfind::place([1, 3], [20., 30.]);
    sim.tree([3, 3], 0);
    sim.tree([6, 3], GROW - 10);
    assert_eq!(sim.step(), Step::Walk { goal: Goal::NextTree([6, 3]), to: [6, 3] });
    sim.until("waiting", |s| matches!(s.steps.last(), Some(Step::Wait(Reason::Growing(_)))));
    let step = sim.decide();
    assert!(matches!(step, Step::Wait(Reason::Growing(1..=11))), "{step:?}");
    assert_eq!(sim.memory.counts.harvested, 0);
    sim.until("the harvest", |s| s.memory.counts.harvested == 1);
    assert_eq!(sim.world.tiles[sim.at([3, 3])].foreground, SEED, "the young tree is not punched");
}

#[test]
fn seeds_never_land_on_a_tree_even_while_the_answer_is_late() {
    let mut sim = Sim::new().give(SEED, 5);
    // A young tree of another kind and one of the crop fill the area.
    sim.area = [4, 3, 5, 3];
    sim.tree([4, 3], 0);
    let i = sim.at([5, 3]);
    sim.tree([5, 3], 0);
    sim.world.tiles[i].foreground = 21;
    assert!(matches!(sim.step(), Step::Wait(Reason::Growing(_))));
    // The server's answer to the first seed is late: no second seed follows it.
    let mut sim = Sim::new().give(SEED, 5);
    sim.refuses = (1..=6).map(|x| [x, 3]).collect();
    let Step::Use { job: Job::Plant, tile } = sim.step() else { panic!("no seed planted") };
    for _ in 0..5 {
        assert_eq!(sim.step(), Step::Wait(Reason::Answer));
    }
    sim.tree(tile, 0);
    assert!(!matches!(sim.step(), Step::Use { tile: next, .. } if next == tile));
    assert_eq!(sim.memory.counts.planted, 1);
}

#[test]
fn death_freezing_and_open_windows_pause_the_farm() {
    let mut sim = Sim::new().give(SEED, 5);
    sim.dead = true;
    assert_eq!(sim.step(), Step::Wait(Reason::Dead));
    // It goes on from wherever the avatar respawned.
    sim.dead = false;
    sim.position = pathfind::place([0, 3], [20., 30.]);
    assert!(matches!(sim.step(), Step::Use { job: Job::Plant, .. }));
    let mut sim = Sim::new().give(SEED, 5);
    sim.dialog = true;
    assert_eq!(sim.step(), Step::Wait(Reason::Dialog));
    sim.dialog = false;
    sim.frozen = true;
    assert_eq!(sim.step(), Step::Wait(Reason::Frozen));
}

#[test]
fn moving_yourself_pauses_the_farm_and_letting_go_resumes_it() {
    let mut cycle = Cycle::default();
    cycle.memory.walk = Some(Goal::Work(Job::Plant, [4, 3]));
    let at = Duration::from_secs(20);
    assert_eq!(cycle.paused(at, false, Routing::Farm), None);
    assert!(cycle.paused(at, true, Routing::Farm).is_some());
    assert_eq!(cycle.memory.walk, None, "the interrupted walk is not held against its tile");
    assert!(cycle.memory.skip_tiles.is_empty());
    assert!(cycle.paused(at + RESUME / 2, false, Routing::Idle).is_some());
    assert_eq!(cycle.paused(at + RESUME, false, Routing::Idle), None);
    // The player's own route comes first too.
    assert!(cycle.paused(at + RESUME, false, Routing::Other).is_some());
}

#[test]
fn leaving_the_world_forgets_the_farm_but_a_restart_keeps_its_blocks() {
    let mut cycle = Cycle { crop: Some(CROP), ..Cycle::default() };
    cycle.memory.placed.insert([4, 3]);
    cycle.memory.counts.broken = 7;
    cycle.restart();
    assert!(cycle.memory.placed.contains(&[4, 3]));
    assert_eq!(cycle.counts(), Counts::default());
    cycle.left_world();
    assert!(cycle.memory.placed.is_empty());
    assert_eq!(cycle.crop, Some(CROP));
}

#[test]
fn it_steps_off_the_only_free_tile_and_builds_on_no_one() {
    let mut sim = Sim::new().give(BLOCK, 1);
    sim.area = [3, 3, 3, 3];
    assert!(matches!(sim.step(), Step::Nudge { goal: Goal::Work(Job::Place, [3, 3]), .. }));
    sim.until("the block", |s| s.broken == 1);
    let mut sim = Sim::new().give(BLOCK, 1);
    sim.area = [5, 3, 5, 3];
    sim.others = vec![(pathfind::place([5, 3], [20., 30.]), [20., 30.])];
    assert_eq!(sim.step(), Step::Wait(Reason::NoGround));
}

#[test]
fn waiting_times_are_readable() {
    assert_eq!([clock(9), clock(75), clock(3725)], ["0:09", "1:15", "1:02:05"]);
}
