// SPDX-License-Identifier: MIT
//! Regression tests for blocks whose effects come from XML files. The files here are made up;
//! none comes from the game.
use super::*;
use crate::{
    avatar::Camera,
    darkness::Darkness,
    items::ItemDatabase,
    particle_v2::settings::{Birth, EmitterVars, ParticleSettings},
};

fn scene() -> (World, ItemDatabase, Player) {
    let (mut world, db, player) = crate::avatar::tests::scene();
    for tile in &mut world.tiles {
        (tile.foreground, tile.background, tile.flags, tile.extra) = (0, 0, 0, None);
        tile.component = None;
    }
    (world, db, player)
}
fn step(files: &mut TileFiles, world: &World, db: &ItemDatabase, players: &BTreeMap<i32, Player>, x: f32) -> Wanted {
    let input = Input {
        dt: 0.016,
        ms: 0,
        world,
        db,
        darkness: &Darkness::default(),
        camera: Camera { origin: [x, 0.], zoom: 1. },
        size: [256.; 2],
    };
    files.advance(&input, players)
}
fn held(world: &World, db: &ItemDatabase) -> Vec<(usize, &'static str)> {
    let wanted = step(&mut TileFiles::default(), world, db, &BTreeMap::new(), 0.);
    wanted.held.iter().map(|w| (w.index, w.system)).collect()
}
/// `{"MovementSpeed": 80.0, "SpinningSpeed": 90.0, "SelectedPatternID": 1}`.
fn chosen() -> Vec<u8> {
    let mut out = vec![0xa3];
    for (key, value) in [("MovementSpeed", 80f32), ("SpinningSpeed", 90.)] {
        out.push(0x60 + key.len() as u8);
        out.extend(key.bytes());
        out.push(0xfa);
        out.extend(value.to_be_bytes());
    }
    out.push(0x60 + "SelectedPatternID".len() as u8);
    out.extend("SelectedPatternID".bytes());
    out.push(1);
    out
}
/// A file with one system of this name.
fn file(system: &str, emitter: &str, particle: &str) -> Option<Arc<Systems>> {
    let xml = format!(
        r#"<ItemRenderer><Data><Sprite name="s" fileName="game/a.rttex" textureSize="32" frame="0,0"/>
             <ParticleSystems><ParticleSystem name="{system}">
               <Emitter>{emitter}</Emitter><Particle>{particle}</Particle>
             </ParticleSystem></ParticleSystems></Data></ItemRenderer>"#
    );
    Some(Arc::new(Systems::read(&xml).unwrap()))
}

#[test]
fn machines_run_while_they_are_on_and_to_their_side() {
    let (mut world, db, _) = scene();
    for (item, right, left) in [
        (SNOW_MACHINE, "snow_particle_right", "snow_particle_left"),
        (DISPENSER, "particle_right", "particle_left"),
        (ROCKET_BLOCK, "particle_right", "particle_left"),
    ] {
        world.tiles[9].foreground = item;
        world.tiles[9].flags = FLIPPED;
        assert!(held(&world, &db).is_empty());
        world.tiles[9].flags = ON;
        assert_eq!(held(&world, &db), [(9, right)]);
        world.tiles[9].flags = ON | FLIPPED;
        assert_eq!(held(&world, &db), [(9, left)]);
    }
}

#[test]
fn mannequins_always_sparkle_and_only_the_top_of_a_chimney_smokes() {
    let (mut world, db, _) = scene();
    world.tiles[1].foreground = PEARL_MANNEQUIN;
    world.tiles[2].foreground = DIAMOND_MANNEQUIN;
    for i in [12, 20, 28, 40] {
        world.tiles[i].foreground = CHIMNEY;
    }
    let sparkles = "ps_SparklesTrail";
    assert_eq!(held(&world, &db), [(1, sparkles), (2, sparkles), (12, "ps_smoke"), (40, "ps_smoke")]);
}

#[test]
fn blocks_stop_out_of_view_but_a_projector_goes_on() {
    let (mut world, db, _) = scene();
    world.tiles[0].foreground = DIAMOND_MANNEQUIN;
    world.tiles[8].foreground = PROJECTOR;
    let (mut files, nobody) = (TileFiles::default(), BTreeMap::new());
    // Without what its owner chose there is nothing to show.
    assert_eq!(step(&mut files, &world, &db, &nobody, 0.).held.len(), 1);
    world.tiles[8].component = Some(chosen());
    let wanted = step(&mut files, &world, &db, &nobody, 0.);
    assert_eq!(wanted.held.len(), 2);
    assert_eq!(wanted.held[1].pattern, Some(Pattern { speed: 80., spin: 90., picture: 1. }));
    let wanted = step(&mut files, &world, &db, &nobody, 5000.);
    assert_eq!(wanted.held.iter().map(|w| w.index).collect::<Vec<_>>(), [8]);
    world.tiles[8].foreground = 0;
    assert!(step(&mut files, &world, &db, &nobody, 5000.).held.is_empty());
}

#[test]
fn petals_fly_once_for_each_visit() {
    let (mut world, db, mut player) = scene();
    world.tiles[9].foreground = POTPOURRI_PILE;
    let mut files = TileFiles::default();
    let mut count = |x: f32| {
        player.position = [x, 34.];
        let players = BTreeMap::from([(1, player.clone())]);
        step(&mut files, &world, &db, &players, 0.).once.len()
    };
    assert_eq!([100., 38., 39., 100., 38.].map(|x| count(x)), [0, 1, 0, 0, 1]);
}

#[test]
fn snow_has_the_colour_of_the_block() {
    let (mut world, db, _) = scene();
    world.tiles[9].foreground = SNOW_MACHINE;
    world.tiles[9].flags = ON | 0x2000;
    let mut files = TileFiles::default();
    let wanted = step(&mut files, &world, &db, &BTreeMap::new(), 0.).held[0];
    files.files.insert("SnowMachine", file(wanted.system, r#"<Set name="rgbTint" source="tileColour"/>"#, ""));
    let context = context(&wanted);
    let systems = files.file("SnowMachine").unwrap();
    let tint = systems.emitter(0, &context, &mut Rand::seeded(1)).tint;
    let dark = 60. / 255.;
    assert!(tint.iter().zip([1., dark, dark]).all(|(a, b)| (a - b).abs() < 1e-5), "{tint:?}");
    assert_eq!(files.recipe(&wanted, &context).unwrap().1, [48., 48.]);
}

#[test]
fn a_projector_throws_its_picture_to_its_side() {
    let want = Want {
        index: 0,
        file: "PartyProjector",
        system: "ps_pattern",
        centre: [1000., 1000.],
        left: false,
        tint: [1.; 3],
        pattern: Some(Pattern { speed: 80., spin: 90., picture: 1. }),
    };
    assert_eq!(bounds(&want), Motion::Bounce { at: [1096., 936.], bounds: [1064., 824., 1384., 984.] });
    let left = Want { left: true, ..want };
    assert_eq!(bounds(&left), Motion::Bounce { at: [904., 936.], bounds: [616., 824., 936., 984.] });

    let mut files = TileFiles::default();
    let speed = r#"<Set name="initialVelocity" source="ProjectorMoveSpeed"/>"#;
    files.files.insert("PartyProjector", file("ps_pattern", r#"<Set name="infParticles">true</Set>"#, speed));
    let (recipe, _) = files.recipe(&want, &context(&want)).unwrap();
    let (mut vars, mut particle) = (EmitterVars::default(), ParticleSettings::default());
    let mut rand = Rand::seeded(1);
    (recipe.emitter)(&mut vars, &mut rand);
    let birth = Birth { index: 0, counter: 0, emitter: want.centre, ..Birth::default() };
    (recipe.particle)(&mut particle, &birth, &mut rand);
    assert!(vars.inf_particles && particle.is_background_particle);
    assert_eq!((particle.initial_velocity, particle.animations), ([80.; 2], vec![bounds(&want)]));
}

#[test]
fn a_missing_file_shows_nothing() {
    let (mut world, db, _) = scene();
    world.tiles[9].foreground = DIAMOND_MANNEQUIN;
    let mut files = TileFiles::default();
    files.files.insert("DiamondMannequin", None);
    let mut system = System::default();
    let wanted = step(&mut files, &world, &db, &BTreeMap::new(), 0.);
    files.show(&mut system, wanted.clone());
    assert!(files.recipe(&wanted.held[0], &context(&wanted.held[0])).is_none());
    files.show(&mut system, Wanted::default());
    assert!(files.running.is_empty());
}
