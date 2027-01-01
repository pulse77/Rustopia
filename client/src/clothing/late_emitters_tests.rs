// SPDX-License-Identifier: MIT
use super::*;

fn wearing(slot: usize, id: u16) -> Player {
    let mut p = crate::avatar::tests::scene().2;
    (p.clothing, p.grounded, p.facing_left, p.velocity) = ([0; 9], true, false, [0.; 2]);
    (p.pose.interaction, p.pose.state) = (None, AnimationState::Idle);
    p.clothing[slot] = id;
    p
}
/// The kinds one update holds and sends.
fn kinds(p: &mut Player) -> Vec<u32> {
    let seen = Seen::of(p);
    let mut state = std::mem::take(&mut p.clothing_punches.late);
    state.clock += 16.;
    let (mut held, mut sent) = (Vec::new(), Vec::new());
    hand(p, &seen, &mut state, &mut held, &mut sent);
    moved(p, &seen, &mut state, 0.016, &mut held, &mut sent);
    rest(p, &seen, &mut state, &mut held, &mut sent);
    p.clothing_punches.late = state;
    held.iter().map(|h| h.1.kind).chain(sent.iter().map(|e| e.kind)).collect()
}
fn punch(p: &mut Player) {
    p.pose.interact([200., 10.], false);
}

#[test]
fn phoenix_feet_burn_in_the_air_and_crack_the_ground() {
    let mut p = wearing(SHOES, PHOENIX_FEET);
    kinds(&mut p);
    assert!(kinds(&mut p).is_empty());
    p.grounded = false;
    assert_eq!(kinds(&mut p), [0x50c, 0x50b]);
    assert_eq!(kinds(&mut p), [0x50c, 0x50b]);
    p.grounded = true;
    assert_eq!(kinds(&mut p), [0x50d, 0x50e, 0x50f]);
    assert!(kinds(&mut p).is_empty());
    // Not in the first second after a respawn.
    respawned(&mut p);
    p.grounded = false;
    assert!(kinds(&mut p).is_empty());
}

#[test]
fn scarf_signs_mark_a_start_a_turn_and_a_jump() {
    let mut p = wearing(CHEST, 12630);
    assert!(kinds(&mut p).is_empty());
    p.velocity = [100., 0.];
    assert_eq!(kinds(&mut p), [0x562]);
    assert!(kinds(&mut p).is_empty());
    p.velocity = [-100., 0.];
    assert_eq!(kinds(&mut p), [0x562]);
    p.velocity = [-100., -50.];
    assert_eq!(kinds(&mut p), [0x562]);
}

#[test]
fn a_shield_burns_from_the_second_jump_until_the_landing() {
    let mut p = wearing(BACK, 7678);
    p.grounded = false;
    p.set_jumps(1);
    assert!(kinds(&mut p).is_empty());
    p.set_jumps(2);
    assert_eq!(kinds(&mut p), [0xc9]);
    p.set_jumps(0);
    assert_eq!(kinds(&mut p), [0xc9]);
    p.grounded = true;
    assert!(kinds(&mut p).is_empty());
}

#[test]
fn hand_items_send_their_kinds() {
    for (id, still, punching) in [
        (7098, vec![0x71], vec![0x72]),
        (9118, vec![], vec![0x117]),
        (10652, vec![628, 628, 629, 629], vec![]),
        (10922, vec![], vec![765]),
        (11316, vec![0x3c3], vec![0x3c3]),
        (GAUNTLET, vec![0x60], vec![0x60]),
    ] {
        let mut p = wearing(HAND, id);
        let glints = |k: Vec<u32>| k.into_iter().filter(|k| *k != 0x11d).collect::<Vec<_>>();
        assert_eq!(glints(kinds(&mut p)), still, "{id}");
        punch(&mut p);
        if id != 10652 {
            assert_eq!(kinds(&mut p), punching, "{id}");
        }
    }
}

#[test]
fn other_items_send_their_kinds() {
    for (slot, id, still, walking, punching) in [
        (BACK, 10438, vec![], vec![0x24f], vec![]),
        (BACK, 10170, vec![], vec![0x1f2, 0x1f2], vec![]),
        (BACK, 10500, vec![0x25c, 0x25d], vec![0x25c, 0x25d, 0x247], vec![]),
        (CHEST, 8954, vec![0x10d], vec![0x10d], vec![0x10d]),
        (CHEST, 10260, vec![], vec![], vec![0x21b]),
        (HAT, 14078, vec![], vec![], vec![900]),
        (SHOES, 9612, vec![0x15b], vec![], vec![0x15b]),
        (SHIRT, TUNIC, vec![0x56], vec![0x56], vec![0x56, 0x57]),
    ] {
        assert_eq!(kinds(&mut wearing(slot, id)), still, "{id}");
        let mut p = wearing(slot, id);
        (p.velocity, p.pose.state) = ([150., 0.], AnimationState::Walk);
        assert_eq!(kinds(&mut p), walking, "{id}");
        if id != 10500 {
            let mut p = wearing(slot, id);
            punch(&mut p);
            assert_eq!(kinds(&mut p), punching, "{id}");
        }
    }
}

#[test]
fn nobody_invisible_or_a_ghost_sends_anything() {
    let mut p = wearing(SHIRT, TUNIC);
    p.state[0] |= GHOST;
    update(&mut p, 0.016);
    assert_eq!(p.clothing_punches.late.clock, 0.);
}

#[test]
fn aqua_wings_splash_once_for_each_of_two_jumps() {
    let mut p = wearing(BACK, 10170);
    (p.grounded, p.velocity) = (false, [0., -200.]);
    assert_eq!(kinds(&mut p), [0x1f1; 2]);
    assert!(kinds(&mut p).is_empty());
    p.set_jumps(2);
    assert_eq!(kinds(&mut p), [0x1f1; 2]);
    assert!(kinds(&mut p).is_empty());
}

#[test]
fn a_meteor_hits_who_dies_in_raptor_legs() {
    let mut p = wearing(PANTS, RAPTOR_LEGS);
    p.dead = true;
    assert_eq!(kinds(&mut p), [0x45]);
    p.effects.take();
    for _ in 0..30 {
        update(&mut p, 1. / 60.);
    }
    let kinds: Vec<_> = p.effects.take().into_iter().map(|one| one.kind).collect();
    assert_eq!((kinds.len(), kinds[0], kinds[16]), (17, FLAMETHROWER, SMOKE), "only once");
    p.dead = false;
    p.pose.state = AnimationState::Walk;
    update(&mut p, 0.016);
    let dust: Vec<_> = p.effects.take().into_iter().map(|one| (one.kind, one.add.angle)).collect();
    assert_eq!(dust, [(PUFF, if p.facing_left { 0. } else { 180. })]);
}

#[test]
fn the_growformer_is_heard_twice_a_second() {
    let mut p = wearing(SHOES, 7384);
    p.state[1] |= 1 << 19;
    p.velocity = [150., 0.];
    for _ in 0..62 {
        update(&mut p, 1. / 60.);
    }
    assert_eq!(p.pending_sounds.iter().filter(|s| s.as_ref() == "audio/lb_sfx2.wav").count(), 3);
}

#[test]
fn a_cloud_rains_and_an_enfield_leaves_a_trail() {
    let mut p = wearing(HAND, 12350);
    p.pet = crate::pets::Pet::worn(12350);
    assert_eq!(kinds(&mut p), [0x52f, 0x52e]);
    p.clothing[SHIRT] = STEALTH_DEVICE;
    assert!(kinds(&mut p).is_empty());
    let mut p = wearing(HAT, 14266);
    p.pet = crate::pets::Pet::worn(14266);
    assert!(kinds(&mut p).is_empty());
    // Away from where its owner walked, it flies.
    p.pet.pos[1] -= 20.;
    assert_eq!(kinds(&mut p), [0x715]);
}

#[test]
fn fall_wings_throw_leaves_only_for_their_own_punch() {
    let mut p = wearing(BACK, 11238);
    punch(&mut p);
    assert!(kinds(&mut p).is_empty());
    p.extra.punch_type = 230;
    assert_eq!(kinds(&mut p), [0x393]);
}

#[test]
fn a_yin_yang_pendant_puffs_more_often_on_the_move() {
    let count = |speed: f32| {
        let mut p = wearing(CHEST, 10132);
        (p.velocity, p.grounded) = ([speed, 0.], true);
        for _ in 0..200 {
            update(&mut p, 0.01);
        }
        p.v2.orders().len()
    };
    assert_eq!((count(0.), count(50.)), (7, 31));
}
#[test]
fn the_cauldron_hurries_while_its_wearer_punches() {
    let mut p = wearing(CHEST, crate::clothing::orbits::CAULDRON);
    let step = |p: &mut Player| {
        let (seen, mut held) = (Seen::of(p), Vec::new());
        cauldron(p, &seen, 0.016, &mut held);
        held.iter().map(|h| h.1.kind).collect::<Vec<_>>()
    };
    assert_eq!(step(&mut p), [0x47b]);
    let calm = p.clothing_punches.cauldron;
    punch(&mut p);
    step(&mut p);
    assert!((p.clothing_punches.cauldron - calm * 5.).abs() < 0.01);
    p.clothing[CHEST] = 0;
    assert!(step(&mut p).is_empty());
    assert_eq!(p.clothing_punches.cauldron, 0.);
}
#[test]
fn the_royal_clam_glows_at_rest_and_throws_stars_on_the_move() {
    let mut p = wearing(SHOES, ROYAL_CLAM);
    let step = |p: &mut Player, dt: f32| {
        let (seen, mut state, mut held) = (Seen::of(p), State::default(), Vec::new());
        clam(p, &seen, &mut state, dt, &mut held);
        held
    };
    let drawn = |p: &Player, list: &str| {
        let fig = crate::clothing::effects::Figure { center: 0., bottom: 0., ms: 0, tint: [255; 4], shadow: false };
        crate::clothing::hands::worn_layers(list, p, fig).iter().map(|s| s.cell).collect::<Vec<_>>()
    };
    assert!(step(&mut p, 0.5).is_empty());
    assert_eq!(drawn(&p, "RenderBehind"), [[0, 3]]);
    step(&mut p, 2.);
    assert_eq!(drawn(&p, "RenderBehind"), [[0, 3], [11, 3]]);
    assert_eq!(drawn(&p, "RenderInFront"), [[19, 1], [25, 1]]);
    p.velocity = [100., 0.];
    let stars = step(&mut p, 0.016);
    assert_eq!(stars[0].1.kind, 0x3b8);
    assert!(stars[0].1.target[0] < stars[0].1.at[0]);
    assert!(!drawn(&p, "RenderBehind").contains(&[11, 3]));
}

#[test]
fn raptor_claws_tap_after_five_seconds_of_standing_still() {
    let mut state = State::default();
    let mut ups = 0;
    for tick in 0..1500 {
        state.clock = f64::from(tick) * 20.;
        state.tap(true, false);
        assert!(tick > 250 || !state.claws_up());
        ups += u32::from(state.claws_up());
    }
    // It stops for five seconds again after some taps.
    assert!((20..600).contains(&ups), "{ups}");
    state.tap(false, false);
    assert!(!state.claws_up());
}

#[test]
fn the_rocket_sled_sparks_while_it_rides_and_is_squeezed_by_a_jump() {
    let mut p = wearing(SHOES, SLED);
    let run = |p: &mut Player, frames: usize| -> Vec<u32> {
        (0..frames)
            .flat_map(|_| {
                let (seen, mut held) = (Seen::of(p), Vec::new());
                let mut state = std::mem::take(&mut p.clothing_punches.late);
                state.clock += 20.;
                sled(p, &seen, &mut state, &mut held);
                p.clothing_punches.late = state;
                held.into_iter().map(|h| h.1.kind)
            })
            .collect()
    };
    assert!(run(&mut p, 5).is_empty());
    (p.velocity, p.pose.state) = ([100., 0.], AnimationState::Walk);
    let ride = run(&mut p, 60);
    assert_eq!((ride[0], ride.iter().filter(|k| **k == 0x15d).count(), ride.len()), (0x15d, 2, 60));
    (p.grounded, p.velocity, p.pose.state) = (false, [0., -100.], AnimationState::Air);
    p.set_jumps(1);
    assert_eq!(run(&mut p, 6), [0x15d; 6]);
    assert!((p.clothing_punches.late.sled_width() - 0.75).abs() < 0.02);
    run(&mut p, 10);
    assert_eq!(p.clothing_punches.late.sled_width(), 1.);
    // The jump in the air has one spark.
    p.set_jumps(2);
    assert_eq!(run(&mut p, 6), [0x15d]);
}
