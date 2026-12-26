use super::*;
use crate::avatar::rehearsal::Rehearsal;
use crate::avatar::{Input, Player};
use crate::items::ItemDatabase;
use crate::world::World;

/// A small world drawn with one letter for each tile, and the avatar in it.
struct Scene {
    world: World,
    items: Arc<ItemDatabase>,
    player: Player,
    goal: [i32; 2],
}

/// The letters: tile letter, item, collision type and action of items like it.
const LETTERS: [(char, u16, u8, u8); 11] = [
    ('.', 0, 0, 0),
    ('#', 1, 1, 0),
    // Platform, Mushroom, Lemon Jelly Block, Lava, Death Spikes, portal, Ice, bumper, one-way.
    ('=', 21, 2, 14),
    ('M', 22, 1, 7),
    ('J', 23, 1, 108),
    ('L', 24, 1, 16),
    ('X', 25, 1, 6),
    ('P', 26, 0, 26),
    ('I', 27, 1, 29),
    ('B', 28, 1, 24),
    ('>', 29, 5, 17),
];

fn letter(c: char) -> u16 {
    LETTERS.iter().find(|l| l.0 == c).map_or(0, |l| l.1)
}

/// `S` is where the avatar stands, `G` where it is to go, `~` water and `f` fire.
fn draw(rows: &[&str]) -> Scene {
    let (mut world, mut items, mut player) = crate::avatar::tests::scene();
    let blank = items.records[0].clone();
    items.records.resize(32, blank);
    for (_, id, collision, action) in LETTERS {
        items.records[id as usize].collision_type = collision;
        items.records[id as usize].action = action;
    }
    let tile = |c: char| {
        let flags = match c {
            '~' => crate::tile_visuals::WATER,
            'f' => crate::tile_visuals::FIRE,
            _ => 0,
        };
        crate::world::Tile { foreground: letter(c), flags, ..world.tiles[0].clone() }
    };
    let tiles = rows.iter().flat_map(|row| row.chars()).map(tile).collect();
    (world.width, world.height) = (rows[0].len() as u32, rows.len() as u32);
    world.tiles = tiles;
    let find = |c: char| {
        let y = rows.iter().position(|row| row.contains(c))?;
        Some([rows[y].find(c).unwrap() as i32, y as i32])
    };
    player.position = super::super::pathfind::place(find('S').unwrap(), player.size);
    (player.velocity, player.grounded) = ([0.; 2], true);
    Scene { world, items: Arc::new(items), player, goal: find('G').unwrap_or_default() }
}

/// How a walk went: its end, where the avatar is, the seconds it took and the plans it made.
struct Outing {
    end: Stride,
    tile: [i32; 2],
    seconds: f32,
    hurt: bool,
}

impl Scene {
    /// Walks to the goal with the real controller, in frames of these lengths. `event` can
    /// change things before each frame that the avatar moves in.
    fn walk_with(&mut self, frames: &[f32], mut event: impl FnMut(usize, &mut World, &mut Player)) -> Outing {
        let mut walk = Walk::new(self.goal);
        let usual = frames.iter().sum::<f32>() / frames.len() as f32;
        let (mut seconds, mut hurt, mut moving) = (0., false, 0);
        let mut frames = frames.iter().copied().cycle();
        let end = loop {
            if walk.looked().is_some() {
                std::thread::sleep(Duration::from_millis(1));
            } else {
                event(moving, &mut self.world, &mut self.player);
                moving += 1;
            }
            let dt = frames.next().unwrap();
            match walk.stride(&self.player, &self.world, &self.items, dt, usual) {
                Stride::Run(script) => self.player.script = Some(script),
                end => break end,
            }
            let now = Duration::from_secs_f32(seconds);
            self.player.step(Input::default(), &self.world, &self.items, dt, now).unwrap();
            assert!(self.player.script.is_none());
            hurt |= self.player.hurt_flash > 0.;
            seconds += if walk.looked().is_some() { 0. } else { dt };
            assert!(seconds < 120., "the walk takes for ever");
        };
        Outing { end, tile: key(self.player.position, self.player.size), seconds, hurt }
    }
    fn walk(&mut self) -> Outing {
        self.walk_with(&[1. / 60.], |_, _, _| {})
    }
    fn arrives(&mut self) -> Outing {
        let outing = self.walk();
        assert!(matches!(outing.end, Stride::Arrived), "ended at {:?}: {:?}", outing.tile, outing.end);
        assert_eq!(outing.tile, self.goal);
        assert!(!self.player.dead);
        outing
    }
}

/// Stairs, a tunnel, a wall as high as a jump and a gap that needs a run-up.
const COURSE: [&str; 9] = [
    "..............................",
    "..............................",
    "..................##########..",
    "..................#...........",
    "..................#...........",
    ".............#................",
    "...........###...........####.",
    "S.........####.##............G",
    "##############.##XXXXXX#######",
];

#[test]
fn a_walk_is_the_same_at_every_frame_rate() {
    for frames in [&[1. / 60.][..], &[1. / 144.], &[1. / 30.], &[1. / 240.], &[0.012, 0.021, 0.017, 0.05, 0.004]] {
        let mut scene = draw(&COURSE);
        let outing = scene.walk_with(frames, |_, _, _| {});
        assert!(matches!(outing.end, Stride::Arrived), "{frames:?}: {:?} at {:?}", outing.end, outing.tile);
        assert_eq!(outing.tile, scene.goal);
        assert!(outing.seconds < 8. && !outing.hurt, "{} s", outing.seconds);
    }
}

#[test]
fn walls_are_climbed_only_as_high_as_the_avatar_jumps() {
    let wall = |height: usize| {
        let row = |y: usize| if y < 7 - height { "........" } else { "....####" };
        let mut rows: Vec<&str> = (0..7).map(row).collect();
        rows[6] = "S...####";
        let mut scene = draw(&[&rows[..], &["########"]].concat());
        scene.goal = [6, 6 - height as i32];
        scene
    };
    wall(3).arrives();
    let outing = wall(4).walk();
    assert!(matches!(outing.end, Stride::Closest), "{:?}", outing.end);
    assert_eq!(outing.tile, [3, 6], "right below the wall");
    let mut winged = wall(6);
    winged.player.state[0] |= 2;
    winged.arrives();
}

#[test]
fn things_that_throw_the_avatar_are_used() {
    // Eight rows up, with the jump key held during the rise.
    let spring =
        ["......", "......", "..####", "......", "......", "......", "......", "......", "......", "S..M..", "######"];
    let mut scene = draw(&spring);
    scene.goal = [3, 1];
    scene.arrives();
    let mut jelly = vec!["......"; 4];
    jelly.push("...###");
    jelly.extend(["......"; 10]);
    jelly.extend(["S.....", "##....", "##....", "##....", "##....", "##....", "##....", "##....", "##J###"]);
    let mut scene = draw(&jelly);
    scene.goal = [4, 3];
    scene.arrives();
}

#[test]
fn water_ice_platforms_and_one_way_tiles() {
    let shaft = ["......", "...###", "#~~###", "#~~###", "#~~###", "#~~###", "#~~###", "#~~###", "S~~###", "######"];
    let mut scene = draw(&shaft);
    scene.goal = [4, 0];
    scene.arrives();
    draw(&["..........", "S.....G...", "#IIIIIIIII"]).arrives();
    let ladder = [".G.", "===", "...", "...", "===", "...", "...", "===", "...", "S..", "###"];
    draw(&ladder).arrives();
    // A one-way tile lets nobody back to the right of it.
    let gate = ["#######", "S.>...G", "#######"];
    draw(&gate).arrives();
    let back = ["#######", "G.>...S", "#######"];
    assert!(matches!(draw(&back).walk().end, Stride::Closest));
}

#[test]
fn harm_is_avoided_if_possible_and_death_always() {
    // Over the lava is a longer way round.
    let lava = ["........", "..####..", ".#....#.", "S......G", "###LL###"];
    let outing = draw(&lava).arrives();
    assert!(!outing.hurt);
    // Too wide for one jump, so the avatar has to bounce off the lava once.
    let field = ["............", "............", "............", "S..........G", "##LLLLLLLL##"];
    assert!(draw(&field).arrives().hurt);
    // Fire throws the avatar back, so it closes a corridor unless that is turned off.
    let fire = ["########", "S..f...G", "########"];
    assert!(matches!(draw(&fire).walk().end, Stride::Closest));
    let mut calm = draw(&fire);
    calm.player.controls.contact.hurt = crate::avatar::controls::HurtResponse::Ignore;
    assert!(!calm.arrives().hurt);
    let spikes = ["########", "S..X...G", "########"];
    let mut scene = draw(&spikes);
    assert!(matches!(scene.walk().end, Stride::Closest));
    assert!(!scene.player.dead);
}

#[test]
fn portals_are_jumped_over_but_can_be_left_and_entered() {
    let mut scene = draw(&["......", "......", "......", "S..P.G", "######"]);
    let portal = [3, 3];
    let mut entered = false;
    let outing = scene.walk_with(&[1. / 60.], |_, _, player| {
        entered |= player.center_point().map(|v| (v / TILE).floor() as i32) == portal;
    });
    assert!(matches!(outing.end, Stride::Arrived) && !entered);
    scene.goal = portal;
    scene.arrives();
    // Coming out of a portal the avatar stands in it.
    scene.goal = [0, 3];
    scene.arrives();
}

#[test]
fn a_walk_goes_on_after_the_world_or_the_server_interferes() {
    // A block appears in the way, and later the server sends the avatar back.
    let mut scene = draw(&["............", "............", "............", "S..........G", "############"]);
    let mut sent_back = false;
    let outing = scene.walk_with(&[1. / 60.], |_, world, player| {
        if player.position[0] > 100. {
            world.tiles[3 * 12 + 6].foreground = 1;
        }
        if player.position[0] > 260. && !sent_back {
            sent_back = true;
            player.correct([70., 98.]).unwrap();
        }
    });
    assert!(matches!(outing.end, Stride::Arrived), "{:?}", outing.end);
    assert!(sent_back && outing.tile == scene.goal);
}

#[test]
fn a_jump_over_spikes_is_finished_before_planning_again() {
    let pit = ["............", "............", "............", "S..........G", "###XXXX#####"];
    let mut scene = draw(&pit);
    let mut closed = false;
    let outing = scene.walk_with(&[1. / 60.], |_, world, player| {
        // Behind the landing a wall comes up while the avatar is over the spikes.
        if !closed && !player.grounded && player.position[0] > 110. {
            closed = true;
            world.tiles[3 * 12 + 9].foreground = 1;
            world.tiles[2 * 12 + 9].foreground = 1;
        }
    });
    assert!(closed && matches!(outing.end, Stride::Arrived), "{:?}", outing.end);
}

#[test]
fn a_portal_that_is_the_target_ends_the_walk() {
    let mut scene = draw(&["......", "S..G..", "######"]);
    scene.world.tiles[6 + 3].foreground = letter('P');
    let outing = scene.walk_with(&[1. / 60.], |_, _, player| {
        // What the doors do on contact.
        if player.center_point()[0] >= 96. {
            player.freeze_state = 1;
        }
    });
    assert!(matches!(outing.end, Stride::Arrived) && scene.player.freeze_state == 1);
}

#[test]
fn a_click_in_the_air_or_on_a_block_leads_to_a_place_to_stand() {
    let scene = draw(&["......", "S.....", "##....", ".#....", ".#..##", "######"]);
    let goal = |t| goal(&scene.world, &scene.items, &scene.player, t);
    assert_eq!(goal([4, 1]), Some([4, 3]));
    assert_eq!(goal([0, 2]), Some([0, 1]));
    assert_eq!(goal([4, 4]), Some([4, 3]));
    assert_eq!(goal([9, 9]), None);
}

#[test]
fn a_rehearsal_moves_exactly_like_the_avatar() {
    let rows = [
        "..............",
        "..............",
        ".....==.......",
        "S.....~~...I..",
        ".##M..~~..III.",
        "###LJB~~>#####",
        "##############",
    ];
    let Scene { world, items, mut player, .. } = draw(&rows);
    player.state[0] |= 2;
    let mut r = Rehearsal::new(&player, &world);
    let start = r.move_state();
    let (mut seed, mut input) = (7u32, Input::default());
    for i in 0..20_000 {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let jump = if i % 7 == 0 { seed >> 30 != 0 } else { input.jump };
        let [left, right] =
            if i % 11 == 0 { [seed >> 28 & 1 != 0, seed >> 27 & 1 != 0] } else { [input.left, input.right] };
        input = Input { left, right, jump, jump_pressed: jump && !input.jump };
        // The state alone has to say everything about the next move.
        let state = r.move_state();
        r.go_back(&start);
        r.step(Input { right: true, ..Input::default() }, &world, &items, 0.05);
        r.go_back(&state);
        r.step(input, &world, &items, 1. / 60.);
        player.step(input, &world, &items, 1. / 60., Duration::from_millis(i * 17)).unwrap();
        assert_eq!((r.body().position, r.body().velocity), (player.position, player.velocity), "update {i}");
    }
}

/// A world saved with "Export world" and the installed item catalog.
pub fn dump() -> (World, ItemDatabase, Player) {
    let read = |name: &str| std::fs::read(std::env::var_os(name).unwrap_or_else(|| panic!("set {name}"))).unwrap();
    let items = ItemDatabase::parse_offline(&read("ITEMS_DAT")).unwrap();
    let json: serde_json::Value = serde_json::from_slice(&read("WORLD_DUMP")).unwrap();
    let (mut world, _, player) = crate::avatar::tests::scene();
    (world.width, world.height) = (json["width"].as_u64().unwrap() as u32, json["height"].as_u64().unwrap() as u32);
    let blank = world.tiles[0].clone();
    world.tiles = json["tiles"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| {
            let n = |i: usize| t[i].as_u64().unwrap() as u16;
            crate::world::Tile { foreground: n(0), background: n(1), flags: n(2), ..blank.clone() }
        })
        .collect();
    (world, items, player)
}

/// A tile named in the environment as "x,y".
fn pair(name: &str) -> [i32; 2] {
    let text = std::env::var(name).unwrap();
    let (x, y) = text.split_once(',').unwrap();
    [x.parse().unwrap(), y.parse().unwrap()]
}

/// Finds out what can be reached without the planner: random keys for random times, always from
/// a random place that was reached before. Returns the standing tiles it came to rest in.
fn mash_keys(
    world: &World,
    items: &ItemDatabase,
    player: &Player,
    seed: u64,
    seconds: f32,
) -> HashMap<[i32; 2], usize> {
    let mut r = Rehearsal::new(player, world);
    let mut seed = seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1;
    let mut random = move |below: usize| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed >> 20) as usize % below
    };
    // One state for each tile, rough speed and footing; the least visited are tried first.
    let mut index: HashMap<([i32; 2], [i32; 2], bool), usize> = HashMap::new();
    let mut found: Vec<(MoveState, u32)> = vec![];
    let mut stood = HashMap::new();
    let size = player.size;
    found.push((r.move_state(), 0));
    let started = Instant::now();
    while started.elapsed().as_secs_f32() < seconds {
        for _ in 0..200 {
            let pick = (0..6).map(|_| random(found.len())).min_by_key(|&i| found[i].1).unwrap();
            found[pick].1 += 1;
            r.go_back(&found[pick].0);
            let mut held = r.move_state().jump_held;
            'mash: for _ in 0..1 + random(6) {
                let side = random(3);
                let jump = random(5) < 3;
                let longest = if random(2) == 0 { 6 } else { 30 };
                for i in 0..1 + random(longest) {
                    let input =
                        Input { left: side == 0, right: side == 1, jump, jump_pressed: jump && !held && i == 0 };
                    if r.step(input, world, items, 1. / 60.) != Outcome::Fine {
                        break 'mash;
                    }
                }
                held = jump;
                let s = r.move_state();
                let tile = key(s.position, size);
                let centre = r.body().center_point().map(|v| (v / 32.).floor() as usize);
                if items.records[world.tiles[centre[1] * world.width as usize + centre[0]].foreground as usize].action
                    == 26
                {
                    break;
                }
                let cell = (tile, s.velocity.map(|v| (v / 150.).round() as i32), s.grounded);
                index.entry(cell).or_insert_with(|| {
                    found.push((s, 0));
                    found.len() - 1
                });
                if s.grounded && s.velocity[0].abs() < 60. {
                    *stood.entry(tile).or_insert(0) += 1;
                }
            }
        }
    }
    stood
}

/// Run it with `cargo test random_keys -- --ignored --nocapture`. `FROM` is a tile to stand on.
#[test]
#[ignore = "needs WORLD_DUMP, ITEMS_DAT and FROM"]
fn every_place_that_random_keys_reach_has_a_route() {
    let (world, items, mut player) = dump();
    let r = Rehearsal::new(&player, &world);
    player.position = standing_place(&world, &items, &r, pair("FROM")).unwrap();
    for _ in 0..60 {
        player.step(Input::default(), &world, &items, 1. / 60., Duration::ZERO).unwrap();
    }
    let mut reached = std::collections::BTreeSet::new();
    std::thread::scope(|scope| {
        let mash = |seed| mash_keys(&world, &items, &player, seed, 20.);
        let runs: Vec<_> = (1..13).map(|seed| scope.spawn(move || mash(seed))).collect();
        runs.into_iter().for_each(|run| reached.extend(run.join().unwrap().into_keys()));
    });
    reached.retain(|&t| standing_place(&world, &items, &r, t).is_some());
    let targets: Vec<_> = reached.iter().copied().step_by(5).collect();
    let (next, slowest) = (AtomicUsize::new(0), std::sync::Mutex::new(Duration::ZERO));
    let missed = std::sync::Mutex::new(Vec::new());
    std::thread::scope(|scope| {
        for _ in 0..12 {
            scope.spawn(|| {
                while let Some(&target) = targets.get(next.fetch_add(1, Relaxed)) {
                    let started = Instant::now();
                    let r = Rehearsal::new(&player, &world);
                    let plan = find(r, &world, &items, target, 1. / 60., &Watch::default());
                    if !plan.is_ok_and(|plan| plan.arrives) {
                        missed.lock().unwrap().push(target);
                    }
                    let mut slowest = slowest.lock().unwrap();
                    *slowest = started.elapsed().max(*slowest);
                }
            });
        }
    });
    let slowest = slowest.into_inner().unwrap();
    println!("{} places reached, {} planned for, the slowest in {slowest:?}", reached.len(), targets.len());
    assert_eq!(missed.into_inner().unwrap(), Vec::<[i32; 2]>::new());
}
