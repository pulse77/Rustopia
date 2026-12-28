use super::*;

const FEET: [f32; 2] = [100., 200.];
fn wearing(slot: usize, id: u16) -> Wearer {
    let mut worn = [0; 9];
    worn[slot] = id;
    Wearer { worn, feet: FEET, size: [20., 30.], motion: Motion { on_ground: true, ..Motion::default() }, ..Wearer::default() }
}
/// Everything given off in `seconds`, at sixty updates a second, relative to the feet.
fn watch(w: &Wearer, seconds: f32) -> Vec<Spawn> {
    let mut gear = Gear { rand: Rand::seeded(7), ..Gear::default() };
    let mut all = Vec::new();
    for _ in 0..(seconds * 60.).round() as usize {
        gear.update(w, 1. / 60.);
        all.extend(gear.take());
    }
    for s in &mut all {
        s.at = [s.at[0] - FEET[0], s.at[1] - FEET[1]];
    }
    all
}
fn walking(mut w: Wearer, vx: f32) -> Wearer {
    w.motion.velocity = [vx, 0.];
    w.motion.left = vx < 0.;
    w
}
fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.01
}

#[test]
fn every_rule_gives_off_its_particle() {
    for rule in RULES {
        for &id in rule.items {
            let all = watch(&walking(wearing(rule.slot, id), 100.), 10.);
            assert!(all.iter().any(|s| s.kind == rule.kind), "{id} {:#x}", rule.kind);
        }
        assert!(watch(&walking(wearing(rule.slot, 2), 100.), 3.).is_empty());
    }
}

#[test]
fn smoke_leaves_the_pipe_on_the_side_the_wearer_looks() {
    let mut w = wearing(FACE, 2406);
    let all = watch(&w, 10.1);
    assert!((4..=5).contains(&all.len()), "{}", all.len());
    assert!(all.iter().all(|s| s.kind == 0x11 && near(s.at[0], 13.) && near(s.at[1], -23.)));
    w.motion.left = true;
    assert!(watch(&w, 5.).iter().all(|s| near(s.at[0], -13.)));
}

#[test]
fn moving_ghosts_and_hidden_players_follow_the_conditions() {
    let still = wearing(SHOES, 760);
    assert!(watch(&still, 2.).is_empty());
    let mut w = walking(still, 100.);
    assert!(!watch(&w, 2.).is_empty());
    w.motion.ghost = true;
    assert!(watch(&w, 2.).is_empty());
    let mut hat = wearing(HAT, 4820);
    assert!(!watch(&hat, 1.).is_empty());
    hat.motion.hidden = true;
    assert!(watch(&hat, 1.).is_empty());
}

#[test]
fn mud_follows_only_on_the_ground() {
    let mut w = walking(wearing(SHOES, 8370), -100.);
    let all = watch(&w, 1.);
    assert!(all.len() > 50);
    assert!(all.iter().all(|s| s.kind == 0x126 && near(s.at[0], 15.) && s.add.angle == 0.));
    w.motion.on_ground = false;
    assert!(watch(&w, 1.).is_empty());
}

#[test]
fn cars_raise_dust_behind_them() {
    let all = watch(&walking(wearing(SHOES, 0x2fe), 100.), 1.);
    assert!(all.iter().all(|s| s.kind == 0x14 && near(s.at[0], -10.) && s.add.angle == 180.));
    // The items the original leaves out.
    for id in [0x8a8, 0x1038, 0x10a6, 0x24da, 0x29e0, 0x2aee, 0xe42, 0xe52] {
        assert!(!CARS.contains(&id));
    }
    let mut w = walking(wearing(SHOES, 0x1cd8), 100.);
    w.worn[PANTS] = 0xd88;
    assert!(watch(&w, 1.).is_empty());
}

#[test]
fn hands_carry_their_sparks() {
    // Arm down: the hand is 6 below the shoulder, and the item points forward.
    let w = wearing(HAND, 3578);
    assert!(watch(&w, 1.).iter().all(|s| near(s.at[0], 8.) && near(s.at[1], -10.) && s.add.value == -1.));
    let mut w = wearing(HAND, 4996);
    let both = watch(&w, 1.);
    assert!(both.iter().any(|s| near(s.at[0], -7.)) && both.iter().any(|s| near(s.at[0], 8.)));
    w.motion.punching = true;
    assert!(watch(&w, 1.).iter().all(|s| near(s.at[0], -7.) && near(s.at[1], -6.)));
}

#[test]
fn horns_burn_ahead_and_name_their_colour() {
    let mut w = wearing(HAT, 8010);
    let right = watch(&w, 1.);
    assert!(right.iter().all(|s| s.kind == 0x112 && s.add.value2 == 8010. && (-8.1..=16.1).contains(&s.at[0])));
    w.motion.left = true;
    assert!(watch(&w, 1.).iter().all(|s| (-18.1..=6.1).contains(&s.at[0])));
}

#[test]
fn streaks_point_the_way_the_wearer_moves() {
    let mut w = walking(wearing(CHEST, 4988), 100.);
    assert!(watch(&w, 1.).iter().all(|s| s.kind == 0xec && s.add.angle == 0. && near(s.add.value, 0.5)));
    w.motion.velocity = [0., -200.];
    assert!(watch(&w, 1.).iter().all(|s| near(s.add.angle, -90.) && near(s.add.value, 1.)));
}

#[test]
fn pets_sparkle_only_when_there_is_one() {
    let mut w = wearing(HAND, 7998);
    assert!(watch(&w, 1.).is_empty());
    w.pet = Some([150., 180.]);
    let all = watch(&w, 1.);
    assert!(!all.is_empty());
    assert!(all.iter().all(|s| s.kind == 0x66 && (39.0..=61.).contains(&s.at[0]) && (-31.0..=-9.).contains(&s.at[1])));
}

#[test]
fn a_moving_pet_leaves_bubbles() {
    let mut gear = Gear::default();
    let mut w = wearing(CHEST, 0x21a6);
    let mut bubbles = 0;
    for i in 0..60 {
        w.pet = Some([100. + i as f32 * 2., 180.]);
        gear.update(&w, 1. / 60.);
        bubbles += gear.take().iter().filter(|s| s.kind == 8 && s.add.angle == 180.).count();
    }
    assert!(bubbles >= 8, "{bubbles}");
}

#[test]
fn bad_numbers_are_ignored() {
    let mut w = wearing(HAT, 4820);
    w.feet[0] = f32::NAN;
    assert!(watch(&w, 1.).is_empty());
    let mut gear = Gear::default();
    gear.update(&wearing(HAT, 4820), f32::NAN);
    assert!(gear.take().is_empty());
    let bad = Spawn { kind: 6, at: [f32::INFINITY, 0.], add: Add::default() };
    assert!(!Sparks::default().spawn(bad));
}

#[test]
fn own_kinds_live_and_die() {
    for kind in KINDS {
        let mut sparks = Sparks { rand: Rand::seeded(3), ..Sparks::default() };
        for _ in 0..40 {
            assert!(sparks.spawn(Spawn { kind, at: FEET, add: Add { angle: 180., value: 1., ..Add::default() } }));
        }
        assert!(!sparks.is_empty(), "{kind:#x}");
        let mut rand = Rand::seeded(1);
        for _ in 0..300 {
            sparks.tick(0.01, |_| Some(FEET));
            for p in &sparks.list {
                let look = p.look(&mut rand);
                assert!(look.cell[0] < 16 && look.cell[1] < 16, "{kind:#x} {:?}", look.cell);
                assert!(look.at.iter().chain(&look.scale).all(|v| v.is_finite()), "{kind:#x}");
            }
        }
        assert!(sparks.is_empty(), "{kind:#x}");
    }
    assert!(!Sparks::default().spawn(Spawn { kind: 0x66, at: FEET, add: Add::default() }));
}

/// Values recorded from the 5.63 `Particle::Update` in steps of 50 ms.
#[test]
fn motion_matches_the_recording() {
    let run = |kind: i32, angle: f32, value: f32, steps: usize| {
        let mut sparks = Sparks::default();
        sparks.spawn(Spawn { kind, at: [0.; 2], add: Add { angle, value, ..Add::default() } });
        for _ in 0..steps {
            sparks.tick(0.05, |_| None);
        }
        sparks.list.first().copied()
    };
    let coin = run(0x82, 200., 10., 5).unwrap();
    assert!(near(coin.at[0], -2.349) && near(coin.at[1], -8.355) && near(coin.value2, 0.2375));
    let drop = run(0x125, 100., 0., 3).unwrap();
    assert!(near(drop.at[0], -1.563) && near(drop.at[1], 9.763) && near(drop.angle, 97.7));
    let heart = run(6, 0., 0., 5).unwrap();
    assert!(near(heart.value, 0.75) && near(heart.value2, 1.35));
    let flame = run(0x3a, 270., 30., 5).unwrap();
    assert!(near(flame.value, 1.75) && near(flame.value2, 0.625));
    let twinkle = run(0xdf, 0., 0., 4).unwrap();
    assert!(near(twinkle.value, 0.61));
    let star = run(0x50, 45., 10., 2).unwrap();
    assert!(near(star.at[0], 0.707) && near(star.value, 0.8) && near(star.value2, 0.2));
    // Nobody to follow.
    assert!(run(0x7e, 0., 0., 1).is_none());
}
