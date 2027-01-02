use super::super::OWN_RENDERER;
use super::*;

fn scene(item: u16) -> (Pet, Owner) {
    let owner = Owner { feet: [1000., 2000.], grounded: true, resting: true, minokawa: 1, ..Owner::default() };
    let mut pet = Pet { item, pos: [984., 2000.], scale: 1., valid: true, ..Pet::default() };
    stand(&mut pet, [0.; 2], false);
    (pet, owner)
}
fn stand(pet: &mut Pet, speed: [f32; 2], left: bool) {
    pet.steps = [Step { pos: pet.pos, speed, grounded: speed[1] == 0., left }; 20];
}
/// Cells relative to the owner's feet.
fn seen(pet: &Pet, owner: &Owner, ms: u64) -> Vec<([i32; 2], [f32; 2], bool)> {
    let parts = pet.own_parts(owner, ms).into_iter();
    parts
        .filter_map(|p| match p {
            Drawn::Cell(c) => Some((c.cell, [c.at[0] - owner.feet[0], c.at[1] - owner.feet[1]], c.left)),
            _ => None,
        })
        .collect()
}
fn run(pet: &mut Pet, owner: &Owner, frames: usize) {
    for _ in 0..frames {
        pet.clock += 1. / 60.;
        pet.advance_own(owner, 1. / 60.);
    }
}

#[test]
fn every_one_has_a_render_object_and_draws_something() {
    assert!(ALL.iter().all(|i| OWN_RENDERER.contains(i)));
    for item in ALL {
        let (mut pet, mut owner) = scene(item);
        for (speed, punch) in [([0.; 2], None), ([150., 0.], None), ([0., 200.], None), ([0.; 2], Some(([900., 1980.], 0.1)))] {
            (owner.speed, owner.grounded, owner.punch) = (speed, speed[1] == 0., punch);
            stand(&mut pet, speed, false);
            run(&mut pet, &owner, 30);
            assert!(!pet.own_parts(&owner, 100_000).is_empty(), "{item}");
            assert!(seen(&pet, &owner, 100_000).iter().all(|p| p.0.iter().all(|&v| (0..32).contains(&v))), "{item}");
        }
    }
}

/// Recorded from the 5.63 code with a clock of 100000 ms.
#[test]
fn followers_sit_where_the_original_puts_them() {
    for (item, idle, at) in [
        (BLOOD_DRAGON, [4, 8], [-52., -32.]),
        (WOLVES[0], [2, 13], [-52., -32.]),
        (THIEF_MASK, [6, 14], [-44., -56.]),
        (PROMETHEUS, [4, 22], [-44., -56.]),
        (MINOKAWA, [11, 5], [-52., -72.]),
        (FIREBALL, [3, 26], [19., -7.]),
        (LEGENDARY_OWL, [0, 1], [-52., -72.]),
    ] {
        let (mut pet, owner) = scene(item);
        run(&mut pet, &owner, 40);
        assert_eq!(seen(&pet, &owner, 100_000), [(idle, at, false)], "{item}");
    }
    // They answer what their owner did twenty steps ago.
    let (mut pet, mut owner) = scene(BLOOD_DRAGON);
    run(&mut pet, &owner, 40);
    (owner.speed, owner.left) = ([-60., 0.], true);
    run(&mut pet, &owner, 19);
    assert_eq!(seen(&pet, &owner, 100_000)[0].0, [4, 8]);
    run(&mut pet, &owner, 1);
    assert_eq!(seen(&pet, &owner, 100_000)[0].0, [8, 8]);
    run(&mut pet, &owner, 60);
    assert_eq!(seen(&pet, &owner, 100_000)[0], ([8, 8], [52., -32.], true));
    // The bird shows in two of the states that the server sets.
    let (mut pet, mut owner) = scene(MINOKAWA);
    run(&mut pet, &owner, 40);
    owner.minokawa = 0;
    assert!(seen(&pet, &owner, 0).is_empty());
}

#[test]
fn a_mech_takes_off_flies_and_lands() {
    let (mut pet, mut owner) = scene(MECHS[0]);
    let cell = |pet: &Pet, owner: &Owner| seen(pet, owner, 0)[0].0;
    run(&mut pet, &owner, 13);
    assert_eq!(seen(&pet, &owner, 0), [([1, 0], [-34., 0.], false)]);
    owner.speed[1] = 60.;
    run(&mut pet, &owner, 3);
    assert_eq!(cell(&pet, &owner), [6, 0]);
    owner.speed[1] = 0.;
    run(&mut pet, &owner, 10);
    assert_eq!(cell(&pet, &owner), [1, 1]);
    owner.punch = Some(([0.; 2], 0.));
    run(&mut pet, &owner, 1);
    assert_eq!(cell(&pet, &owner), [4, 1]);
    owner.punch = None;
    run(&mut pet, &owner, 100);
    assert_eq!(cell(&pet, &owner), [7, 0]);
    run(&mut pet, &owner, 20);
    assert_eq!(pet.own.state, State::Rest);
    // Started on the run, its punch lasts until it stands.
    stand(&mut pet, [60., 0.], false);
    owner.punch = Some(([0.; 2], 0.));
    run(&mut pet, &owner, 1);
    owner.punch = None;
    run(&mut pet, &owner, 60);
    assert_eq!(pet.own.state, State::Punch);
    stand(&mut pet, [0.; 2], false);
    run(&mut pet, &owner, 1);
    assert_eq!(pet.own.state, State::Rest);
}

#[test]
fn a_koala_rides_on_for_ten_seconds() {
    let (mut pet, mut owner) = scene(KOALA);
    pet.idle_time = 3.;
    run(&mut pet, &owner, 1);
    assert_eq!(seen(&pet, &owner, 0), [([5, 0], [-16., 4.], false)]);
    pet.idle_time = 0.;
    stand(&mut pet, [60., 0.], false);
    run(&mut pet, &owner, 1);
    assert_eq!(seen(&pet, &owner, 0), [([5, 0], [-7., -8.], false)]);
    run(&mut pet, &owner, 610);
    assert_eq!(seen(&pet, &owner, 200), [([1, 0], [-16., 0.], false)]);
    // On a seat it stays with its owner, and a punch shakes it off.
    (pet.idle_time, owner.chair) = (8., Some([1000., 1990.]));
    stand(&mut pet, [0.; 2], false);
    run(&mut pet, &owner, 1);
    assert_eq!(seen(&pet, &owner, 1000), [([7, 0], [-7., -8.], false)]);
    owner.punch = Some(([0.; 2], 0.));
    run(&mut pet, &owner, 1);
    assert_eq!(seen(&pet, &owner, 0)[0].0, [8, 0]);
}

#[test]
fn a_ball_of_fire_flies_to_the_target_and_back() {
    let (mut pet, mut owner) = scene(FIREBALL);
    run(&mut pet, &owner, 40);
    owner.punch = Some(([1100., 1993.], 0.0625));
    assert_eq!(seen(&pet, &owner, 0), [([5, 26], [59.5, -7.], false)]);
    owner.punch = Some(([1100., 1993.], 0.1875));
    assert_eq!(seen(&pet, &owner, 0), [([3, 26], [59.5, -7.], false)]);
}

#[test]
fn a_bear_climbs_its_owner_and_runs_back_to_punch() {
    let (mut pet, mut owner) = scene(BEAR);
    assert_eq!(seen(&pet, &owner, 0), [([0, 15], [-16., 0.], false)]);
    pet.idle_time = 8.;
    assert_eq!(seen(&pet, &owner, 400), [([7, 15], [-9., -2.], false)]);
    pet.idle_time = 0.;
    owner.punch = Some(([0.; 2], 0.));
    run(&mut pet, &owner, 1);
    assert_eq!(seen(&pet, &owner, 0), [([8, 15], [-25., -2.], false)]);
    owner.punch = Some(([0.; 2], 0.05));
    assert_eq!(seen(&pet, &owner, 0), [([8, 15], [-9., -2.], false)]);
}

#[test]
fn balloons_swing_and_lights_fade() {
    let (mut pet, mut owner) = scene(CLOUD);
    for (speed, reach) in [(0., 8.), (60., 12.)] {
        owner.speed[0] = speed;
        let mut most = 0f32;
        for _ in 0..600 {
            run(&mut pet, &owner, 1);
            most = most.max(pet.own.sway.offset.abs());
        }
        assert!((most - reach).abs() < 1.5, "{speed}: {most}");
    }
    let (mut pet, owner) = scene(TURKEY);
    run(&mut pet, &owner, 90);
    assert!((1. ..13.).contains(&pet.own.sway.offset.abs()));
    let strings = pet.own_parts(&owner, 0).iter().filter(|p| matches!(p, Drawn::String(..))).count();
    assert_eq!(strings, 3);
    assert_eq!([0.25, 0.75, 1.5, 2.25, 2.75].map(lights), [0., 0.5, 1., 0.5, 0.]);
}

#[test]
fn ravens_and_guards_come_in_pairs() {
    let (mut pet, mut owner) = scene(RAVENS);
    pet.idle_time = 3.;
    run(&mut pet, &owner, 120);
    let looks = |pet: &Pet, owner: &Owner| -> Vec<Option<(i32, [f32; 2])>> {
        let parts = pet.own_parts(owner, 0).into_iter();
        parts.map(|p| if let Drawn::Pet(l) = p { Some((l.frame / 8, l.at)) } else { None }).collect()
    };
    assert_eq!(looks(&pet, &owner), [Some((1, [1015., 1992.])), Some((0, [984., 2000.]))]);
    owner.chair = Some([1000., 1990.]);
    assert_eq!(looks(&pet, &owner), [Some((1, [1007., 1978.])), Some((0, [980., 1978.]))]);
    owner.seat = HIDING_SEAT;
    assert!(looks(&pet, &owner).is_empty());
    // One guard behind the owner, one before.
    let (mut pet, owner) = scene(GUARDS);
    run(&mut pet, &owner, 1);
    assert_eq!(looks(&pet, &owner), [Some((0, [1034., 2000.])), None, Some((0, [974., 2000.]))]);
}
