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

/// What a position from the server does.
fn send_back(player: &mut Player, to: [f32; 2]) {
    player.correct_for_profile(to, crate::protocol::ProtocolVersion::Modern562).unwrap();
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
    calm.player.controls.contact.hurt = HurtResponse::Ignore;
    assert!(!calm.arrives().hurt);
    let spikes = ["########", "S..X...G", "########"];
    let mut scene = draw(&spikes);
    assert!(matches!(scene.walk().end, Stride::Closest));
    assert!(!scene.player.dead);
}

#[test]
fn one_tile_of_lava_in_an_open_floor_is_jumped_over() {
    for lava in 2..10 {
        let floor: String = (0..12).map(|x| if x == lava { 'L' } else { '#' }).collect();
        let outing = draw(&["............", "............", "............", "S..........G", &floor]).arrives();
        assert!(!outing.hurt, "lava at {lava}");
    }
}

#[test]
fn a_rest_between_two_fields_of_lava_heals() {
    // Each takes about four hits, more than the server allows without a pause.
    let floor = ["###", &"L".repeat(15), "##", &"L".repeat(15), "###"].concat();
    let air = ".".repeat(floor.len());
    let start = format!("S{}G", ".".repeat(floor.len() - 2));
    let outing = draw(&[&air, &air, &air, &start, &floor]).arrives();
    assert!(outing.hurt && outing.seconds > 6., "{} s", outing.seconds);
}

#[test]
fn slow_starts_on_ice_get_somewhere() {
    // The spikes leave no room to hop.
    draw(&["XXXXXXXXXX", "S........G", "IIIIIIIII#"]).arrives();
}

#[test]
fn a_walk_that_gets_no_further_stops_before_a_portal() {
    // Nothing leads over the portal, and the only floor before it is a single tile.
    let mut scene = draw(&["........####", "........####", "........####", "S.......P..G", "###XXXX#####"]);
    let mut furthest = 0.;
    let outing = scene.walk_with(&[1. / 60.], |_, _, player| furthest = player.center_point()[0].max(furthest));
    assert!(matches!(outing.end, Stride::Closest), "{:?}", outing.end);
    assert_eq!(outing.tile, [7, 3]);
    assert!(furthest < 8. * TILE, "{furthest}");
}

#[test]
fn a_portal_next_to_the_one_it_came_out_of_is_avoided() {
    let mut scene = draw(&["......", "......", "......", ".S...G", "######"]);
    scene.world.tiles[3 * 6 + 1].foreground = letter('P');
    scene.world.tiles[3 * 6 + 2].foreground = letter('P');
    let mut entered = false;
    let outing = scene.walk_with(&[1. / 60.], |_, _, player| {
        entered |= player.center_point().map(|v| (v / TILE).floor() as i32) == [2, 3];
    });
    assert!(matches!(outing.end, Stride::Arrived) && !entered, "{:?}", outing.end);
}

#[test]
fn a_portal_on_a_platform_is_entered_from_below() {
    let mut scene = draw(&["#####", "#.P.#", "#.=.#", "#...#", "S....", "#####"]);
    scene.goal = [2, 1];
    let outing = scene.walk();
    assert!(matches!(outing.end, Stride::Arrived), "{:?} at {:?}", outing.end, outing.tile);
}

#[test]
fn a_spring_below_water_is_no_dead_end() {
    // The water carries on what the mushroom starts.
    let mut rows = vec!["......", "......", "...###", "......", "......", "......"];
    rows.extend(["~~~~~~"; 6]);
    rows.extend(["......", "S.M...", "######"]);
    let mut scene = draw(&rows);
    scene.goal = [4, 1];
    let r = Rehearsal::new(&scene.player, &scene.world);
    let search = Search::new(r, &scene.world, &scene.items, scene.goal, 1. / 60., Past::default());
    assert!(!search.cut_off);
    scene.arrives();
}

#[test]
fn places_in_a_large_world_are_told_apart() {
    let row = ".".repeat(200);
    let scene = draw(&[&format!("S{}G", &row[2..]), &"#".repeat(200)]);
    let r = Rehearsal::new(&scene.player, &scene.world);
    let search = Search::new(r, &scene.world, &scene.items, scene.goal, 1. / 60., Past::default());
    let (near, mut far) = (scene.player.move_state(), scene.player.move_state());
    far.position[0] += 4096.;
    for detail in 0..DETAILS.len() {
        assert_ne!(search.place(&near, 0, detail), search.place(&far, 0, detail));
        assert_ne!(search.place(&near, 0, detail), search.place(&near, 1, detail));
    }
}

#[test]
fn a_click_on_a_platform_leads_onto_it() {
    let scene = draw(&["....", "....", ".==.", "....", "S...", "####"]);
    assert_eq!(goal(&scene.world, &scene.items, &scene.player, [1, 2]), Some([1, 1]));
    assert_eq!(goal(&scene.world, &scene.items, &scene.player, [1, 3]), Some([1, 4]));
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
            send_back(player, [70., 98.]);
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
fn a_server_that_answers_at_once_still_ends_a_walk_into_a_portal() {
    let mut scene = draw(&["......", "S..G..", "######"]);
    scene.world.tiles[6 + 3].foreground = letter('P');
    let outing = scene.walk_with(&[1. / 60.], |_, _, player| {
        // The other side is reached before the next frame.
        if player.center_point()[0] >= 96. {
            send_back(player, [6., 34.]);
        }
    });
    assert!(matches!(outing.end, Stride::Arrived));
    assert_eq!(outing.tile, [0, 1], "it does not walk back");
}

#[test]
fn a_walk_that_is_always_sent_back_gives_up() {
    let long = ["S".to_string() + &".".repeat(38) + "G", "#".repeat(40)];
    let mut scene = draw(&[&".".repeat(40), &long[0], &long[1]]);
    let mut times = 0;
    let outing = scene.walk_with(&[1. / 60.], |_, _, player| {
        // More than three seconds away.
        if player.position[0] > 1000. {
            times += 1;
            send_back(player, [6., 34.]);
        }
    });
    assert!(matches!(outing.end, Stride::Failed(_)), "{:?}", outing.end);
    assert_eq!(times, MOST_PLANS);
}

#[test]
fn hits_that_are_only_reported_count_too() {
    // A corridor over lava: with anti-knockback the avatar could run through it, but the server
    // would kill it after five reports.
    let bed = |length: usize| {
        ["#".repeat(length), format!("S{}G", ".".repeat(length - 2)), format!("#{}#", "L".repeat(length - 2))]
    };
    let walk = |length: usize, hurt: HurtResponse| {
        let rows = bed(length);
        let mut scene = draw(&rows.each_ref().map(|row| row.as_str()));
        scene.player.controls.contact.hurt = hurt;
        scene.walk().end
    };
    assert!(matches!(walk(40, HurtResponse::Ignore), Stride::Arrived));
    // Hopping between the burns, four of them are enough for this one.
    assert!(matches!(walk(30, HurtResponse::Absorb), Stride::Arrived));
    // It does not go as far as it can and burn there: the start is the last safe place.
    let end = walk(40, HurtResponse::Absorb);
    assert!(matches!(end, Stride::Failed(_)), "{end:?}");
}

#[test]
fn hits_are_counted_like_the_packets_that_report_them() {
    let mut past = Past::default();
    // Touching something twice within one packet is two reports, a third time is not more.
    assert!(past.hit(1000, false) && past.hit(1050, false) && !past.hit(1150, false));
    assert_eq!((past.hits, past.hit_at), (2, 1200));
    assert!(past.hit(1210, false) && past.hits == 3);
    assert!(past.hit(4500, false) && past.hits == 1, "three quiet seconds heal");
    let mut absorbed = Past::default();
    assert!(absorbed.hit(1000, true) && !absorbed.hit(1399, true) && absorbed.hit(1400, true));
}

#[test]
fn a_walk_that_is_called_off_finishes_its_jump() {
    let mut scene = draw(&["............", "............", "............", "S..........G", "###XXXX#####"]);
    let mut walk = Walk::new(scene.goal);
    let end = (0..5000).find_map(|_| {
        if walk.looked().is_some() {
            std::thread::sleep(Duration::from_millis(1));
        }
        if !scene.player.grounded && scene.player.position[0] > 110. && !walk.ending {
            walk.end_soon();
        }
        match walk.stride(&scene.player, &scene.world, &scene.items, 1. / 60., 1. / 60.) {
            Stride::Run(script) => scene.player.script = Some(script),
            end => return Some(end),
        }
        scene.player.step(Input::default(), &scene.world, &scene.items, 1. / 60., Duration::ZERO).unwrap();
        None
    });
    let x = key(scene.player.position, scene.player.size)[0];
    assert!(matches!(end, Some(Stride::Closest)) && !scene.player.dead && scene.player.grounded);
    assert!((7..11).contains(&x), "it stops behind the spikes, at {x}");
}

#[test]
fn a_frozen_avatar_waits_unless_that_is_turned_off() {
    let mut scene = draw(&["......", "S....G", "######"]);
    let outing = scene.walk_with(&[1. / 60.], |frame, _, player| {
        player.freeze_state = u8::from((5..90).contains(&frame));
    });
    assert!(matches!(outing.end, Stride::Arrived) && outing.seconds > 1.5);
    let mut free = draw(&["......", "S....G", "######"]);
    free.player.controls.surfaces.ignore_freeze = true;
    free.player.freeze_state = 1;
    let outing = free.walk();
    assert!(matches!(outing.end, Stride::Arrived) && outing.seconds < 1.5, "{:?}", outing.end);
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
pub fn pair(name: &str) -> [i32; 2] {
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
    let (next, slowest) = (AtomicUsize::new(0), std::sync::Mutex::new((Duration::ZERO, 0, 0)));
    let missed = std::sync::Mutex::new(Vec::new());
    std::thread::scope(|scope| {
        for _ in 0..6 {
            scope.spawn(|| {
                while let Some(&target) = targets.get(next.fetch_add(1, Relaxed)) {
                    let (started, watch) = (Instant::now(), Watch::default());
                    let r = Rehearsal::new(&player, &world);
                    let plan = find(r, &world, &items, target, 1. / 60., Past::default(), &watch);
                    if !plan.is_ok_and(|plan| plan.arrives) {
                        missed.lock().unwrap().push(target);
                    }
                    let mut slowest = slowest.lock().unwrap();
                    let looked = watch.looked.load(Relaxed);
                    *slowest = (started.elapsed().max(slowest.0), looked.max(slowest.1), slowest.2 + looked);
                }
            });
        }
    });
    let (slowest, most, all) = slowest.into_inner().unwrap();
    println!("{} places reached, {} planned for, the slowest in {slowest:?}", reached.len(), targets.len());
    println!("{most} places looked at for one plan at most, {all} for all");
    assert_eq!(missed.into_inner().unwrap(), Vec::<[i32; 2]>::new());
}

/// The server moves the fires every eight seconds: some go out, others spread to a neighbour.
fn move_fires(world: &mut World, random: &mut impl FnMut(usize) -> usize) {
    use crate::tile_visuals::{FIRE, WATER};
    let mut fires: Vec<usize> = (0..world.tiles.len()).filter(|&i| world.tiles[i].flags & FIRE != 0).collect();
    for _ in 0..random(10.min(fires.len() / 5).max(1)) + 1 {
        let Some(&at) = fires.get(random(fires.len().max(1))) else { return };
        if random(7) == 0 {
            world.tiles[at].flags &= !FIRE;
            fires.retain(|&i| i != at);
        } else if fires.len() < 200 {
            let width = world.width as usize;
            let next = [at.wrapping_sub(1), at + 1, at + width, at.wrapping_sub(width)][random(4)];
            let burns = |t: &crate::world::Tile| (t.foreground | t.background) != 0 && t.flags & (FIRE | WATER) == 0;
            if world.tiles.get(next).is_some_and(burns) && !matches!(world.tiles[next].foreground, 6 | 8) {
                world.tiles[next].flags |= FIRE;
                fires.push(next);
            }
        }
    }
}

/// Walks through a real world while its fires move, without god mode. The server kills an
/// avatar that reports five hits without three quiet seconds in between. `FIRES` is the number
/// of updates between two moves of the fires, 480 on the server.
#[test]
#[ignore = "needs WORLD_DUMP, ITEMS_DAT and FROM"]
fn walks_survive_moving_fires() {
    let (world, items, mut player) = dump();
    let (items, r) = (Arc::new(items), Rehearsal::new(&player, &world));
    let pause: usize = std::env::var("FIRES").map_or(480, |n| n.parse().unwrap());
    player.position = standing_place(&world, &items, &r, pair("FROM")).unwrap();
    for _ in 0..60 {
        player.step(Input::default(), &world, &items, 1. / 60., Duration::ZERO).unwrap();
    }
    let reached = mash_keys(&world, &items, &player, 5, 15.);
    let mut targets: Vec<_> =
        reached.into_keys().filter(|&t| standing_place(&world, &items, &r, t).is_some()).collect();
    targets.sort_unstable();
    let targets: Vec<_> = targets.iter().copied().step_by(targets.len().div_ceil(60)).collect();
    let (next, lines) = (AtomicUsize::new(0), std::sync::Mutex::new(Vec::new()));
    std::thread::scope(|scope| {
        for _ in 0..8 {
            scope.spawn(|| {
                loop {
                    let number = next.fetch_add(1, Relaxed);
                    let Some(&target) = targets.get(number) else { break };
                    let (mut world, mut player, mut walk) = (world.clone(), player.clone(), Walk::new(target));
                    let mut seed = number as u64 * 7919 + 1;
                    let mut random = |below: usize| {
                        seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
                        (seed >> 33) as usize % below
                    };
                    let (mut pool, mut hits, mut last_hit, mut hurt, mut flash) = (0, 0, -10., false, 0.);
                    let end = (0..60 * 300).find_map(|frame| {
                        let now = frame as f32 / 60.;
                        if frame % pause == pause - 1 {
                            move_fires(&mut world, &mut random);
                        }
                        if walk.looked().is_some() {
                            std::thread::sleep(Duration::from_millis(4));
                        }
                        match walk.stride(&player, &world, &items, 1. / 60., 1. / 60.) {
                            Stride::Run(script) => player.script = Some(script),
                            end => return Some(format!("{end:?}")),
                        }
                        player.step(Input::default(), &world, &items, 1. / 60., Duration::ZERO).unwrap();
                        hurt |= player.hurt_flash > flash;
                        flash = player.hurt_flash;
                        if hurt && frame % 12 == 0 {
                            pool = if now - last_hit > 3. { 1 } else { pool + 1 };
                            (hits, last_hit, hurt) = (hits + 1, now, false);
                        }
                        (player.dead || pool >= 5).then(|| format!("Dead at {:?}", key(player.position, player.size)))
                    });
                    let end = end.unwrap_or_else(|| "for ever".into());
                    lines.lock().unwrap().push((target, end, hits, walk.plans_ever));
                }
            });
        }
    });
    let lines = lines.into_inner().unwrap();
    let hits: u32 = lines.iter().map(|l| l.2).sum();
    let plans: u32 = lines.iter().map(|l| l.3).sum();
    println!("{} walks, {hits} hits, {plans} plans", lines.len());
    let bad: Vec<_> = lines.iter().filter(|l| l.1 != "Arrived").collect();
    bad.iter().for_each(|l| println!("{l:?}"));
    assert!(!lines.iter().any(|l| l.1.starts_with("Dead") || l.1 == "for ever"));
}
