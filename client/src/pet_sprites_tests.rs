use super::super::{OWN_RENDERER, Step};
use super::*;

fn scene(item: u16) -> (Pet, Owner) {
    let owner = Owner { feet: [1000., 500.], grounded: true, resting: true, ..Owner::default() };
    let mut pet = Pet { item, pos: [980., 500.], scale: 1., valid: true, ..Pet::default() };
    pet.steps[0] = Step { pos: pet.pos, grounded: true, ..Step::default() };
    (pet, owner)
}
fn first(pet: &Pet, owner: &Owner, ms: u64) -> ([i32; 2], bool) {
    let part = parts(pet, owner, ms)[0];
    (part.cell, part.left)
}

#[test]
fn every_known_pet_has_a_render_object_and_draws_something() {
    let known: Vec<u16> = OWN_RENDERER.iter().copied().filter(|&i| knows(i)).collect();
    assert_eq!(known.len(), 41);
    let punch = Some(([900., 480.], 0.1));
    for item in known {
        let (mut pet, mut owner) = scene(item);
        for speed in [[0., 0.], [150., 0.], [0., -200.], [0., 200.]] {
            for punch in [None, punch] {
                (pet.steps[0].speed, pet.steps[0].grounded) = (speed, speed[1] == 0.);
                (owner.speed, owner.grounded, owner.punch) = (speed, speed[1] == 0., punch);
                for ms in (0..6000).step_by(50) {
                    let parts = parts(&pet, &owner, ms);
                    assert!(!parts.is_empty() && parts.iter().all(|p| p.cell.iter().all(|&v| (0..32).contains(&v))));
                }
            }
        }
    }
    // One without rules stays undrawn.
    let (pet, owner) = scene(6756);
    assert!(!knows(6756) && parts(&pet, &owner, 0).is_empty());
}

#[test]
fn object_pets_pick_their_cells_by_speed_and_punch() {
    let (mut pet, mut owner) = scene(12282);
    assert_eq!([0, 200, 400, 600].map(|ms| first(&pet, &owner, ms).0), [[0, 0], [1, 0], [2, 0], [0, 0]]);
    pet.steps[0].speed = [-100., 0.];
    pet.steps[0].left = true;
    assert_eq!(first(&pet, &owner, 0), ([3, 0], true));
    pet.steps[0].speed = [0., -100.];
    assert_eq!(first(&pet, &owner, 0).0, [6, 0]);
    owner.punch = Some(([0.; 2], 0.));
    assert_eq!(first(&pet, &owner, 200).0, [9, 0]);
    // The Royal Guard turns to what is punched.
    let (pet, mut owner) = scene(12284);
    owner.punch = Some(([900., 480.], 0.));
    assert_eq!(first(&pet, &owner, 0), ([6, 2], true));
}

#[test]
fn a_runner_stands_to_the_side_and_turns_with_its_owner() {
    let (mut pet, mut owner) = scene(NEWS_VAN);
    assert_eq!(parts(&pet, &owner, 0)[0].at, [972., 500.]);
    (pet.left, pet.pos[0]) = (true, 1020.);
    assert_eq!(parts(&pet, &owner, 0)[0].at, [1028., 500.]);
    (owner.left, pet.steps[0].speed[0]) = (true, -100.);
    assert!(turns(&pet, &owner) && first(&pet, &owner, 0) == ([3, 0], true));
    // The second pet does what its owner does now.
    pet.twin = Some([1054., 500.]);
    let second = parts(&pet, &owner, 0)[1];
    assert_eq!((second.cell, second.at), ([0, 0], [1054., 500.]));
    // Growby punches only with a weapon that has a punch of its own.
    let (pet, mut owner) = scene(GROWBY);
    owner.punch = Some(([900., 480.], 0.));
    assert!(!turns(&pet, &owner));
    owner.punch_type = HAND_PUNCH;
    assert_eq!(first(&pet, &owner, 0).0, [0, 1]);
}

#[test]
fn resting_pets_change_after_a_while() {
    let (mut pet, owner) = scene(BUTLER);
    assert_eq!(first(&pet, &owner, 500).0, [0, 0]);
    pet.calm = [1.5; 2];
    assert_eq!(first(&pet, &owner, 500).0, [5, 0]);
    assert_eq!(first(&pet, &owner, 800).0, [6, 1]);
    assert_eq!([0., 0.5, 2., 4.5].map(glow), [0., 0.5, 1., 0.]);
    let (mut hound, owner) = scene(HOUND);
    hound.calm = [2.; 2];
    let marks = parts(&hound, &owner, 0)[1];
    assert_eq!((marks.cell, marks.alpha), ([10, 14], 1.));
}

#[test]
fn a_spirit_fades_near_its_owner() {
    let (mut pet, owner) = scene(SPIRIT);
    assert_eq!(parts(&pet, &owner, 0)[0].alpha, 0.);
    pet.pos = [900., 500.];
    assert_eq!(parts(&pet, &owner, 0)[0].alpha, 1.);
}

#[test]
fn the_owl_has_a_row_for_rest_flight_and_attack() {
    let (mut pet, mut owner) = scene(LEGENDARY_OWL);
    assert_eq!([0, 100, 300].map(|ms| first(&pet, &owner, ms).0), [[0, 1], [1, 1], [3, 1]]);
    pet.steps[0].speed = [90., 0.];
    assert_eq!(first(&pet, &owner, 0).0, [0, 2]);
    owner.punch = Some(([500., 0.], 0.1));
    assert_eq!(first(&pet, &owner, 0).0, [0, 3]);
    assert_eq!(sheet(LEGENDARY_OWL), (Some("game/ld_lolw.rttex"), 64.));
}
