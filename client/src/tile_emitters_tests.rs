// SPDX-License-Identifier: MIT
//! Regression tests for blocks with emitters (5.63 `14045da90`, `140458140`, `140477630`).
use super::*;
use crate::{avatar::Camera, darkness::Darkness, items::ItemDatabase};

/// The 8x8 test world without tiles, and a player to copy.
fn scene() -> (World, ItemDatabase, Player) {
    let (mut world, db, player) = crate::avatar::tests::scene();
    for tile in &mut world.tiles {
        (tile.foreground, tile.background, tile.flags, tile.extra) = (0, 0, 0, None);
    }
    (world, db, player)
}

struct Run {
    emitters: Emitters,
    players: BTreeMap<i32, Player>,
    size: [f32; 2],
}
impl Run {
    fn new() -> Self {
        let emitters = Emitters { rand: Rand::seeded(1), ..Default::default() };
        Self { emitters, players: BTreeMap::new(), size: [256.; 2] }
    }
    fn step(&mut self, world: &World, db: &ItemDatabase, dt: f32) -> Started {
        let input = Input {
            dt,
            ms: 0,
            world,
            db,
            darkness: &Darkness::default(),
            camera: Camera { origin: [0.; 2], zoom: 1. },
            size: self.size,
        };
        self.emitters.advance(&input, &self.players)
    }
    /// The kinds that start in some seconds of 60 frames.
    fn kinds(&mut self, world: &World, db: &ItemDatabase, seconds: f32) -> Vec<u32> {
        (0..(seconds * 60.) as usize)
            .flat_map(|_| self.step(world, db, 1. / 60.).once)
            .map(|emit| emit.kind)
            .collect()
    }
}

fn known(kind: u8, words: &[i32]) -> Option<TileExtra> {
    Some(TileExtra::Known { kind, bytes: words.iter().flat_map(|w| w.to_le_bytes()).collect() })
}

#[test]
fn switched_blocks_only_run_while_on() {
    for (id, kind, least, most) in [(GAVLE_GOAT, 0x252, 60, 119), (CRADLE, 0x38a, 5, 50), (FOUNTAIN, 0x2a2, 1, 20)] {
        let (mut world, db, _) = scene();
        world.tiles[9].foreground = id;
        let seconds = if id == FOUNTAIN { 10. } else { 2. };
        assert!(Run::new().kinds(&world, &db, seconds).is_empty(), "{id} is off");
        world.tiles[9].flags = ON;
        let all = Run::new().kinds(&world, &db, seconds);
        assert!(all.iter().all(|k| *k == kind), "{id}");
        assert!((least..=most).contains(&all.len()), "{id}: {}", all.len());
    }
}

#[test]
fn dice_do_not_depend_on_the_frame_rate() {
    let (mut world, db, _) = scene();
    (world.tiles[9].foreground, world.tiles[9].flags) = (GAVLE_GOAT, ON);
    let mut slow = Run::new();
    let count: usize = (0..60).map(|_| slow.step(&world, &db, 1. / 30.).once.len()).sum();
    assert!((60..=119).contains(&count), "{count}");
    // A long stop does not empty the dice all at once.
    assert!(slow.step(&world, &db, 5.).once.len() <= MOST_ROLLS as usize);
}

#[test]
fn a_fountain_splashes_once_per_switch() {
    let (mut world, db, _) = scene();
    (world.tiles[9].foreground, world.tiles[9].flags) = (FOUNTAIN, ON);
    world.tiles[9].effect_timer = Duration::from_millis(501);
    let mut run = Run::new();
    let splashes = |all: Vec<u32>| all.into_iter().filter(|k| matches!(k, 0x2a0 | 0x2a1)).collect::<Vec<_>>();
    assert_eq!(splashes(run.kinds(&world, &db, 1.)), [0x2a0, 0x2a1]);
    world.tiles[9].effect_timer = Duration::from_millis(9001);
    assert_eq!(splashes(run.kinds(&world, &db, 1.)), [0x2a0, 0x2a1]);
}

#[test]
fn tiles_out_of_view_rest() {
    let (mut world, db, _) = scene();
    world.tiles[7].background = SUPERSTAR;
    let mut run = Run::new();
    run.size = [64.; 2];
    assert!(run.kinds(&world, &db, 2.).is_empty());
    run.size = [256.; 2];
    // At once, then every half second.
    assert_eq!(run.kinds(&world, &db, 1.9), [0x5ac; 4]);
}

#[test]
fn a_love_curtain_needs_two() {
    let (mut world, db, player) = scene();
    world.tiles[9].foreground = LOVE_CURTAIN;
    let mut run = Run::new();
    let mut one = player;
    one.position = [36., 34.];
    one.state[1] = HEARTS;
    let mut two = one.clone();
    run.players.insert(1, one);
    assert!(run.kinds(&world, &db, 1.).is_empty());
    run.players.insert(2, two.clone());
    assert_eq!(run.step(&world, &db, 0.01).once, [Emit::new(0x3a, [48., 48.])]);
    assert!(run.step(&world, &db, 0.2).once.is_empty());
    two.state[1] = 0;
    run.players.insert(2, two);
    assert_eq!(run.step(&world, &db, 0.06).once, [Emit::new(0x39, [48., 48.])]);
}

#[test]
fn a_cracked_slab_shakes_before_it_breaks() {
    let (mut world, db, _) = scene();
    world.tiles[9].foreground = CRACKED_SLAB;
    world.tiles[9].extra = known(73, &[1]);
    let mut run = Run::new();
    assert!(run.kinds(&world, &db, 1.).is_empty());
    world.tiles[9].extra = known(73, &[2]);
    let all = run.kinds(&world, &db, 2.);
    assert!(all.iter().all(|k| *k == 0x98) && (15..=60).contains(&all.len()), "{}", all.len());
    let mut seen = false;
    for _ in 0..30 {
        run.step(&world, &db, 0.02);
        let [x, y] = run.emitters.shake(9);
        assert!((-3. ..=2.).contains(&x) && (-1. ..=0.).contains(&y));
        seen |= x != 0.;
    }
    assert!(seen);
    assert_eq!(run.emitters.shake(10), [0.; 2]);
}

#[test]
fn doors_and_mannequins_wait_for_somebody_and_their_clothes() {
    let (mut world, db, mut player) = scene();
    world.tiles[9].foreground = MANSION_DOOR;
    let mut run = Run::new();
    assert!(run.kinds(&world, &db, 5.).is_empty() && !run.emitters.haunted(9));
    player.position = [40., 40.];
    run.players.insert(1, player);
    let all: Vec<Emit> = (0..600).flat_map(|_| run.step(&world, &db, 1. / 60.).once).collect();
    assert!(run.emitters.haunted(9) && !run.emitters.haunted(10));
    assert!(!all.is_empty() && all.iter().all(|e| e.kind == 0x20b && e.offset == [0., 16.]));

    world.tiles[9].foreground = SHINY_MANNEQUIN;
    assert!(run.kinds(&world, &db, 5.).is_empty());
    world.tiles[9].extra = known(14, &[0; 8]);
    let all: Vec<Emit> = (0..600).flat_map(|_| run.step(&world, &db, 1. / 60.).once).collect();
    assert!(!all.is_empty());
    for emit in all {
        assert_eq!(emit.kind, 0x5e8);
        assert!((emit.at[0] - 48.).abs() <= 12. && (emit.at[1] - 48.).abs() <= 16.);
    }
}

#[test]
fn power_cubes_and_lasers_keep_their_own_time() {
    let (mut world, db, _) = scene();
    world.tiles[9].foreground = POWER_CUBE;
    world.tiles[10].foreground = LASER_LIGHT;
    let mut run = Run::new();
    let (mut cubes, mut lasers) = (0, 0);
    // A little less than four seconds.
    for _ in 0..39 {
        let started = run.step(&world, &db, 0.1);
        cubes += started.once.len();
        lasers += started.lasers.len();
    }
    assert!((9..=10).contains(&cubes), "{cubes}");
    assert_eq!(lasers, 2);
}

#[test]
fn fog_reaches_past_its_tile_on_the_side_it_faces() {
    let (mut world, db, _) = scene();
    let mut run = Run::new();
    // Two columns and one of padding on screen.
    run.size = [64.; 2];
    for (index, flags, seen) in [(6, ON, false), (6, ON | FLIPPED, true), (1, ON, true), (6, FLIPPED, false)] {
        for tile in &mut world.tiles {
            tile.foreground = 0;
        }
        (world.tiles[index].foreground, world.tiles[index].flags) = (STAGE_FOG, flags);
        assert_eq!(run.step(&world, &db, 0.02).fogs.len(), usize::from(seen), "{index} {flags:x}");
    }
    (world.tiles[1].foreground, world.tiles[1].flags) = (STAGE_FOG, ON | 0x2000);
    let fog = run.step(&world, &db, 0.02).fogs[0];
    assert_eq!(fog.tint, crate::tile_visuals::paint_color(0x2000));
}

#[test]
fn recipes_describe_fog_and_lasers() {
    use crate::particle_v2::settings::{Birth, EmitterVars, ParticleSettings};
    let mut rand = Rand::seeded(5);
    let fog = Fog { index: 1, centre: [48.; 2], flipped: true, tint: Some([255, 0, 0, 255]) };
    let recipe = fog_recipe(fog);
    let mut vars = EmitterVars::default();
    (recipe.emitter)(&mut vars, &mut rand);
    assert!(vars.inf_particles && vars.particles_per_emission == 5);
    let mut s = ParticleSettings::default();
    let birth = Birth { index: 4, emitter: [47., 57.6], ..Birth::default() };
    (recipe.particle)(&mut s, &birth, &mut rand);
    assert_eq!(s.world_pos[0], 47. - 160.);
    assert_eq!((s.initial_rgb, s.life_time), ([1., 0., 0.], 4.));
    assert!(matches!(s.anim_frames[..], [[3 | 4, 19]]));

    let angles = |ms: u32, index: i32| {
        let mut s = ParticleSettings { world_pos: [48., 131.], ..Default::default() };
        (laser(ms).particle)(&mut s, &Birth { index, ..Birth::default() }, &mut Rand::seeded(1));
        assert_eq!(s.initial_scale, [1.2, 2.5]);
        s.curves[0].keys.iter().map(|(_, v)| v[0]).collect::<Vec<_>>()
    };
    assert_eq!(angles(0, 0), [0., 50., 0.]);
    assert_eq!(angles(1500, 0), [0., -50., 0.]);
    assert_eq!(angles(0, 1), [0., 50., -50., 0.]);
    assert_eq!(angles(0, 2), [0., -50., 0.]);
}

#[test]
fn four_field_nodes_shoot_around_their_square() {
    let (mut world, db, _) = scene();
    for index in [9, 13, 41, 45] {
        (world.tiles[index].foreground, world.tiles[index].flags) = (FIELD_NODE, ON);
    }
    let mut run = Run::new();
    let shots = run.step(&world, &db, 0.02).once;
    assert_eq!(shots.len(), 4);
    // Every beam follows a side, never the diagonal, and they close the loop.
    for (i, shot) in shots.iter().enumerate() {
        assert_eq!(shot.kind, 0x3e);
        assert!(shot.at[0] == shot.target[0] || shot.at[1] == shot.target[1]);
        assert_eq!(shot.target, shots[(i + 1) % 4].at);
    }
    assert!(run.step(&world, &db, 0.7).once.is_empty());
    assert_eq!(run.step(&world, &db, 0.06).once.len(), 4);
    // One node off: no square, and the others have no links.
    world.tiles[45].flags = 0;
    assert!((0..20).all(|_| run.step(&world, &db, 0.2).once.is_empty()));
}

#[test]
fn a_linked_field_node_shoots_at_nodes_that_are_on() {
    let (mut world, db, _) = scene();
    (world.tiles[9].foreground, world.tiles[9].flags) = (FIELD_NODE, ON);
    // m_otherData, then the list with its length.
    world.tiles[9].extra = known(67, &[0, 1, 12]);
    world.tiles[12].foreground = FIELD_NODE;
    let mut run = Run::new();
    assert!((0..20).all(|_| run.step(&world, &db, 0.2).once.is_empty()));
    world.tiles[12].flags = ON;
    let shots: Vec<Emit> = (0..60).flat_map(|_| run.step(&world, &db, 0.1).once).collect();
    assert!((2..=12).contains(&shots.len()), "{}", shots.len());
    assert!(shots.iter().all(|s| s.at == [48., 48.] && s.target == [144., 48.]));
    // A link that points outside of the world is ignored.
    world.tiles[9].extra = known(67, &[0, 1, -1]);
    let mut run = Run::new();
    assert!((0..5).all(|_| run.step(&world, &db, 0.2).once.is_empty()));
}
