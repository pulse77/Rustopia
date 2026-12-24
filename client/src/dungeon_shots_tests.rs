//! The files here are made up; none comes from the game.
use super::*;
use crate::particle_v2::Order;

fn system(name: &str, stage: &str, emitter: &str, particle: &str) -> String {
    format!(
        "<ParticleSystem name=\"{name}\"{stage}><Emitter>{emitter}</Emitter>\
         <Particle><Set name=\"sprite\">s</Set>{particle}</Particle></ParticleSystem>"
    )
}
fn file(systems: &str, rules: &str) -> &'static Effect {
    let xml = format!(
        "<ItemRenderer name=\"Fx\"><Data><Sprite name=\"s\" fileName=\"game/a.rttex\" textureSize=\"32\"/>\
         <ParticleSystems>{systems}</ParticleSystems></Data>{rules}</ItemRenderer>"
    );
    Box::leak(Box::new(Effect::read(&xml).unwrap()))
}
const ONE: &str = "<Set name=\"particlesPerEmission\">1</Set>";
const CREATE: &str = " updateStage=\"OnCreate\"";
const HIT: &str = " updateStage=\"OnHit\"";
/// 100 pixels a second for two seconds, a box of 8; it meets tiles and monsters.
const BOLT: &str = "<Set name=\"initialVelocity\">30,40</Set><Set name=\"lifeTime\">2</Set>\
    <Set name=\"useTargetDir\">true</Set><Set name=\"collisionDamageAmount\">1</Set>\
    <Set name=\"collisionSize\">8,8</Set>\
    <Set name=\"collisionType\"><CollisionType>PROJECTILES</CollisionType></Set>\
    <Set name=\"collisionFlag\"><CollisionFlag>WORLD_TILES</CollisionFlag><CollisionFlag>ENEMY_NPC</CollisionFlag></Set>";
fn bolt(more: &str) -> &'static Effect {
    let shot = system("shot", CREATE, ONE, &format!("{BOLT}{more}"));
    file(&(shot + &system("mark", HIT, ONE, "")), "")
}
fn shot(from: [u16; 2], to: [u16; 2]) -> Shot {
    Shot { seed: 3, kind: 1, from, to, left: false, parent: 9 }
}
fn monster(at: [f32; 2]) -> Target {
    Target { at, size: [32., 32.], kind: ENEMY_NPC, meets: PLAYERS | PROJECTILES }
}
/// How many emitters were started: with a slot, and without one.
fn started(shots: &Shots) -> [usize; 2] {
    let held = shots.outbox.orders().iter().filter(|o| matches!(o, Order::Hold(..))).count();
    [held, shots.outbox.orders().len() - held]
}
fn close(a: [f32; 2], b: [f32; 2]) {
    assert!((a[0] - b[0]).abs() < 0.01 && (a[1] - b[1]).abs() < 0.01, "{a:?} is not {b:?}");
}

#[test]
fn a_file_says_what_starts_what_marks_and_what_can_hit() {
    let systems = [
        system("a", CREATE, ONE, BOLT),
        system("b", " updateStage=\"Update\"", ONE, ""),
        system("c", "", ONE, ""),
        system("d", HIT, ONE, ""),
    ];
    let rules = "<RenderRules><OnHit><ParticleSystemUpdate name=\"c\"/><SpawnNPC NpcType=\"Rat\"/>\
        <ParticleSystemUpdate name=\"nothing\"/></OnHit></RenderRules>";
    let effect = file(&systems.concat(), rules);
    assert_eq!((&effect.starts[..], &effect.hits[..]), (&[0, 1][..], &[2, 3][..]));
    let shape = Shape { size: [8., 8.], kind: PROJECTILES, meets: WORLD_TILES | ENEMY_NPC, destroy: true };
    assert_eq!(effect.shapes, [Some(shape), None, None, None]);
    assert_eq!(effect.systems.files().collect::<Vec<_>>(), ["game/a.rttex"]);
    assert_eq!(flags("PLAYERS| PROJECTILES|NO_COLLISION|What".split('|')), PLAYERS | PROJECTILES);
    // Without damage there is no box, whatever else is said.
    let harmless = BOLT.replace("\"collisionDamageAmount\">1", "\"collisionDamageAmount\">0");
    assert_eq!(file(&system("a", CREATE, ONE, &harmless), "").shapes, [None]);
    for wrong in ["", "<A>", "<A/>", "<A><Data>"] {
        assert!(Effect::read(wrong).is_err(), "{wrong}");
    }
}

#[test]
fn a_shot_flies_at_its_target_until_its_time_is_over() {
    let (world, items, _) = crate::avatar::tests::scene();
    let mut shots = Shots::default();
    shots.start(bolt(""), &shot([20, 20], [20, 90]));
    assert_eq!(started(&shots), [1, 0]);
    // The length of the speed, times the life time.
    close(shots.pieces[0].settings.initial_velocity, [0., 100.]);
    shots.advance(0.5, &world, &items, &[]);
    close(shots.pieces[0].at, [20., 70.]);
    // A shot at its own place goes nowhere, and ends all the same.
    let mut shots = Shots::default();
    shots.start(bolt(""), &shot([20, 20], [20, 20]));
    shots.advance(0.9, &world, &items, &[]);
    close(shots.pieces[0].at, [20., 20.]);
    shots.advance(0.9, &world, &items, &[]);
    shots.advance(0.9, &world, &items, &[]);
    assert!(shots.pieces.is_empty() && shots.gone.is_empty());
}

#[test]
fn the_server_shows_the_shots_of_others_only() {
    let effect = bolt("");
    let others = shot([20, 20], [200, 20]);
    let own = Shot { parent: 1, ..others };
    let unknown = Shot { kind: 2, ..others };
    let find = |kind| (kind == 1).then_some(effect);
    let mut shots = Shots::default();
    shots.receive(&[own, unknown, others], Some(1), find);
    assert_eq!(shots.pieces.len(), 1);
    // Before the local player is in the world, all are somebody else's.
    let mut shots = Shots::default();
    shots.receive(&[own, unknown, others], None, find);
    assert_eq!(shots.pieces.len(), 2);
}

#[test]
fn tiles_end_a_shot_and_leave_its_mark() {
    let (world, items, _) = crate::avatar::tests::scene();
    let mut shots = Shots::default();
    shots.start(bolt(""), &shot([20, 90], [20, 200]));
    shots.advance(1., &world, &items, &[]);
    assert_eq!((shots.pieces.len(), &shots.gone[..], started(&shots)), (0, &[0][..], [1, 1]));
    let Some(Order::Emit(_, mark)) = shots.outbox.orders().last() else { panic!("a mark") };
    // Where the box of 8 reaches the ground at 128, at most one step deep.
    assert!(mark.at[0] == 20. && (124. ..=128.).contains(&mark.at[1]), "{:?}", mark.at);
    shots.show(&mut System::default());
    assert!(shots.gone.is_empty() && shots.outbox.orders().is_empty());
    // A particle that goes on after a hit passes tiles.
    let mut shots = Shots::default();
    shots.start(bolt("<Set name=\"destroyOnCollision\">false</Set>"), &shot([20, 90], [20, 200]));
    shots.advance(1., &world, &items, &[]);
    assert_eq!((shots.pieces.len(), started(&shots)), (1, [1, 0]));
}

#[test]
fn both_sides_must_meet_each_other() {
    let (world, items, _) = crate::avatar::tests::scene();
    let deaf = Target { meets: PLAYERS, ..monster([70., 20.]) };
    let player = Target::player([60., 5.], [20., 30.]);
    assert_eq!(player.at, [70., 20.]);
    for (target, hit) in [(monster([70., 20.]), true), (monster([70., 80.]), false), (deaf, false), (player, false)] {
        let mut shots = Shots::default();
        shots.start(bolt(""), &shot([20, 20], [200, 20]));
        shots.advance(0.8, &world, &items, &[target]);
        assert_eq!(shots.pieces.is_empty(), hit, "{target:?}");
        assert_eq!(started(&shots), [1, usize::from(hit)]);
    }
    // A slash goes on and marks once.
    let mut shots = Shots::default();
    shots.start(bolt("<Set name=\"destroyOnCollision\">false</Set>"), &shot([20, 20], [200, 20]));
    shots.advance(0.8, &world, &items, &[monster([70., 20.])]);
    assert_eq!((shots.pieces.len(), shots.gone.len(), started(&shots)), (1, 0, [1, 1]));
}

#[test]
fn a_box_turns_with_its_flight_and_hangs_on_its_point() {
    let long = BOLT.replace("8,8", "40,4") + "<Set name=\"rotateWithVelocity\">true</Set>";
    let effect = |more: &str| file(&system("shot", CREATE, ONE, &format!("{long}{more}")), "");
    let shape = |more: &str| {
        let mut shots = Shots::default();
        shots.start(effect(more), &shot([50, 50], [50, 90]));
        shots.pieces[0].shape()
    };
    let (middle, half, angle) = shape("");
    close(middle, [50., 50.]);
    assert_eq!(half, [20., 2.]);
    assert!((angle - 90.).abs() < 0.01);
    close(shape("<Set name=\"renderAlignment\">LEFT_CENTER</Set>").0, [50., 70.]);
    let (world, items, _) = crate::avatar::tests::scene();
    let mut shots = Shots::default();
    shots.start(effect(""), &shot([50, 50], [50, 90]));
    // 20 pixels aside: only the unturned box would reach it.
    let small = |at| Target { size: [8., 8.], ..monster(at) };
    assert!(!shots.pieces[0].touches(&world, &items, &[small([70., 50.])]));
    assert!(shots.pieces[0].touches(&world, &items, &[small([50., 70.])]));
}

#[test]
fn the_first_piece_to_end_takes_the_marks_along() {
    let (world, items, _) = crate::avatar::tests::scene();
    let two = "<Set name=\"particlesPerEmission\">2</Set>";
    let apart = "<Select name=\"offset\" input=\"particleIndex\"><Item>0,0</Item><Item>0,-40</Item></Select>";
    let systems = system("shot", CREATE, two, &format!("{BOLT}{apart}")) + &system("mark", HIT, ONE, "");
    let mut shots = Shots::default();
    shots.start(file(&systems, ""), &shot([20, 90], [20, 200]));
    assert_eq!(shots.pieces.iter().map(|p| p.at[1]).collect::<Vec<_>>(), [90., 50.]);
    shots.advance(1., &world, &items, &[]);
    assert_eq!((shots.pieces.len(), &shots.gone[..], started(&shots)), (0, &[0, 1][..], [2, 1]));
}

#[test]
fn numbers_from_files_and_the_server_have_limits() {
    let many = "<Set name=\"particlesPerEmission\">2000000</Set>";
    let effect = file(&system("shot", CREATE, many, BOLT), "");
    let mut shots = Shots::default();
    for _ in 0..100 {
        shots.start(effect, &shot([20, 20], [200, 20]));
    }
    assert_eq!((shots.pieces.len(), started(&shots)), (MAX_PIECES, [MAX_PIECES, 0]));
    // Without a life there is nothing to follow.
    let dead = BOLT.replace("\"lifeTime\">2", "\"lifeTime\">0");
    let mut shots = Shots::default();
    shots.start(file(&system("shot", CREATE, ONE, &dead), ""), &shot([20, 20], [200, 20]));
    // An effect that somebody would have to stop does not start.
    let endless = format!("{ONE}<Set name=\"infLifeTime\">true</Set><Set name=\"infParticles\">true</Set>");
    shots.start(file(&system("stamp", CREATE, &endless, ""), ""), &shot([20, 20], [200, 20]));
    assert_eq!((shots.pieces.len(), started(&shots)), (0, [0, 0]));
}

#[test]
fn speeds_fall_and_follow_curves() {
    let keys = [(0., [0.; 4]), (0.5, [10., -4., 0., 0.]), (1., [0.; 4])];
    close(along(&keys, 0.25), [5., -2.]);
    close(along(&keys, 2.), [0., 0.]);
    close(along(&[], 0.5), [0., 0.]);
    let mut shots = Shots::default();
    let falls = "<Set name=\"useGravity\">true</Set><Set name=\"gravityVector\">0,90</Set>";
    shots.start(bolt(falls), &shot([20, 20], [200, 20]));
    let piece = &mut shots.pieces[0];
    piece.life = 1.;
    close(piece.velocity(), [100., 90.]);
}

#[test]
#[ignore = "reads the installed game"]
fn every_installed_file_can_be_read() {
    let files = folder("GameData/WorldRenderers");
    assert!(!files.is_empty());
    for file in &files {
        let effect = Effect::read(&file.text).unwrap_or_else(|e| panic!("{}: {e}", file.name("name")));
        assert!(!effect.systems.list.is_empty(), "{}", file.name("name"));
        assert_eq!(effect.systems.list.len(), effect.shapes.len());
    }
}
