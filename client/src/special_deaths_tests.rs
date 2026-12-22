// SPDX-License-Identifier: MIT
use super::*;

const DT: f32 = 1. / 60.;
const FIG: Figure = Figure { center: 100., bottom: 200., tint: [255; 4], shadow: false, ms: 0 };

fn wearing(slot: usize, id: u16) -> Player {
    let mut p = crate::avatar::tests::scene().2;
    p.clothing = [0; 9];
    p.clothing[slot] = id;
    (p.grounded, p.facing_left, p.velocity) = (true, false, [0.; 2]);
    p.pending_sounds.clear();
    p
}
fn frames(p: &mut Player, count: usize) {
    for i in 0..count {
        update(p, i as u64 * 16, DT);
    }
}
/// The particles left by the death of `p`.
fn die(p: &mut Player) -> Vec<Spawn> {
    p.dead = true;
    frames(p, 1);
    p.deaths.take()
}
fn kinds(list: &[Spawn]) -> Vec<(i32, usize)> {
    let mut out: Vec<(i32, usize)> = Vec::new();
    for s in list {
        match out.last_mut() {
            Some(last) if last.0 == s.kind => last.1 += 1,
            _ => out.push((s.kind, 1)),
        }
    }
    out
}
fn heard(p: &mut Player) -> Vec<String> {
    p.pending_sounds.drain(..).map(|s| s.to_string()).collect()
}

#[test]
fn an_ordinary_death_leaves_one_angel() {
    let mut p = wearing(HAT, 0);
    frames(&mut p, 3);
    assert!(p.deaths.take().is_empty());
    let left = die(&mut p);
    assert_eq!(kinds(&left), [(ANGEL, 1)]);
    let middle = [0, 1].map(|i| (p.position[i] + p.size[i] * 0.5).floor());
    assert_eq!((left[0].at, left[0].add), (middle, Add::default()));
    // Only once, and nothing for coming back.
    frames(&mut p, 10);
    p.dead = false;
    frames(&mut p, 1);
    assert!(p.deaths.take().is_empty() && heard(&mut p).is_empty());
}

#[test]
fn items_leave_something_of_their_own() {
    for (slot, id, expected) in [
        (BACK, 1166, vec![(BAT, 16), (SMOKE, 1)]),
        (BACK, 3112, vec![(BAT, 16), (SMOKE, 1)]),
        (BACK, 1674, vec![(FLAME, 16), (SMOKE, 1)]),
        (HAT, 4820, vec![(FLAME, 16), (SMOKE, 1), (2, 1)]),
        (BACK, 1970, vec![(BLACK_HOLE, 1)]),
        (BACK, 2642, vec![(BLACK_HOLE, 1)]),
        (BACK, 1934, vec![(0x63, 8)]),
        (BACK, 1936, vec![(0x64, 8)]),
        (HAND, 7392, vec![]),
        (HAT, 5278, vec![]),
        (SHOES, 7762, vec![]),
        (SHOES, 8834, vec![(ETHERBOARD, 10)]),
        (CHEST, 9012, vec![(CURSED_SPIRIT, 1)]),
        (CHEST, 9011, vec![(ANGEL, 1)]),
        (CHEST, 3106, vec![(GHOST, 1)]),
    ] {
        let mut p = wearing(slot, id);
        let left = die(&mut p);
        assert_eq!(kinds(&left), expected, "item {id}");
        let inside = |s: &Spawn| (0..2).all(|i| (p.position[i]..=p.position[i] + p.size[i]).contains(&s.at[i]));
        assert!(left.iter().all(inside), "item {id}");
    }
    let bats = die(&mut wearing(BACK, 3112));
    assert!(bats[..16].iter().all(|s| s.add.value == 1. && (135. ..=405.).contains(&s.add.angle)));
}

#[test]
fn the_first_item_decides() {
    let mut p = wearing(BACK, 1166);
    p.clothing[CHEST] = 3106;
    p.clothing[HAND] = DOOMSTAFF;
    assert_eq!(kinds(&die(&mut p)), [(BAT, 16), (SMOKE, 1)]);
    assert!(p.deaths.doomstaff().is_none());
    // A bought death switches the angel off, not the bats.
    let mut p = wearing(CHEST, 3106);
    p.extra.death_anim = 2;
    assert!(die(&mut p).is_empty());
    // A disguised avatar leaves nothing.
    let mut p = wearing(BACK, 1166);
    p.extra.disguise = 2;
    assert!(die(&mut p).is_empty());
}

#[test]
fn the_maw_leaves_nothing_and_shrinks_nobody() {
    for (slot, id) in [(HAT, 0), (BACK, 1166), (HAND, 6878), (HAND, DOOMSTAFF)] {
        let mut p = wearing(slot, id);
        p.deaths.maw = true;
        assert!(die(&mut p).is_empty() && heard(&mut p).is_empty());
        assert!(held(&p) && !hidden(&p) && p.deaths.doomstaff().is_none());
        p.dead = false;
        frames(&mut p, 1);
        assert!(!held(&p) && !p.deaths.maw);
    }
    // Only the Phoenix Crown still hides its wearer.
    let mut p = wearing(HAT, PHOENIX_CROWN);
    p.deaths.maw = true;
    die(&mut p);
    assert!(hidden(&p));
}

#[test]
fn some_items_take_the_body_away() {
    for (id, gone) in [(1166, true), (1674, true), (1970, true), (2642, true), (9114, true), (3112, false), (1934, false)] {
        let mut p = wearing(BACK, id);
        assert!(!hidden(&p));
        p.dead = true;
        assert_eq!(hidden(&p), gone, "back {id}");
    }
}

#[test]
fn the_phoenix_crown_burns_again_on_return() {
    let mut p = wearing(HAT, PHOENIX_CROWN);
    die(&mut p);
    p.dead = false;
    frames(&mut p, 2);
    let back = p.deaths.take();
    assert_eq!(kinds(&back), [(FLAME, 16), (SMOKE, 1)]);
    assert!(back[..16].iter().all(|s| s.add.value == 20.));
}

#[test]
fn gauntlets_sound_by_rank() {
    for (id, death, spawn) in [(6872, false, false), (6874, true, false), (6876, true, false), (6878, true, true)] {
        let mut p = wearing(HAND, id);
        // The lesser ones die the ordinary way.
        assert_eq!(die(&mut p).is_empty(), death, "gauntlet {id}");
        assert_eq!(heard(&mut p), if death { vec!["audio/gauntlet_death.wav"] } else { vec![] });
        p.dead = false;
        frames(&mut p, 1);
        assert_eq!(heard(&mut p), if spawn { vec!["audio/gauntlet_spawn.wav"] } else { vec![] });
    }
}

#[test]
fn the_doomstaff_draws_its_bearer_in() {
    let mut p = wearing(HAND, DOOMSTAFF);
    assert!(!staff_away(&p) && behind(&p, FIG).is_none());
    assert!(die(&mut p).is_empty() && held(&p));
    frames(&mut p, 11);
    let staff = p.deaths.doomstaff().unwrap();
    // Twelve frames of 1.5 px up; the staff is only 2 px to the side.
    assert!((staff.offset[1] + 18.).abs() < 0.01, "{:?}", staff.offset);
    assert!(staff.scale[0] < 0.65 && staff.scale[0] > 0.5);
    frames(&mut p, 130);
    let staff = p.deaths.doomstaff().unwrap();
    // It stops shrinking at a length of a half and circles the top of the staff.
    assert!(staff.scale[0] > 0.35 && staff.scale[0] < 0.37, "{:?}", staff.scale);
    assert!((-65. ..-30.).contains(&staff.offset[1]), "{:?}", staff.offset);
    let feet = [100., 200.];
    let [x, y] = staff.place([100., 180.], feet);
    assert!((x - 100. - staff.offset[0]).abs() < 0.01 && y < 170.);
    p.dead = false;
    frames(&mut p, 1);
    assert!(p.deaths.doomstaff().is_none() && !held(&p));
}

#[test]
fn the_staff_stands_behind_the_dead() {
    let mut p = wearing(HAND, DOOMSTAFF);
    p.dead = true;
    let right = behind(&p, FIG).unwrap();
    assert_eq!((right.anchor, right.angle, right.flipped, right.cell), ([102., 161.], -90., false, [2, 5]));
    p.facing_left = true;
    let left = behind(&p, Figure { ms: 1000, ..FIG }).unwrap();
    assert_eq!((left.anchor, left.angle, left.flipped, left.cell), ([98., 161.], 90., true, [0, 5]));
    assert!(behind(&p, Figure { shadow: true, ..FIG }).is_none());
}

#[test]
fn two_wings_are_heard_in_the_air() {
    for (id, flags, sound) in [
        (7582, BACK_ACTIVE, Some("audio/metalwingz.wav")),
        (7582, DOUBLE_JUMP, None),
        (7734, DOUBLE_JUMP, Some("audio/wing_flap.wav")),
        (7734, 0, None),
        (7834, DOUBLE_JUMP, None),
    ] {
        let mut p = wearing(BACK, id);
        jumped(&mut p, flags);
        assert_eq!(heard(&mut p).first().map(String::as_str), sound, "wings {id}");
    }
}

#[test]
fn hoverboard_pieces_fly_the_way_they_were_thrown() {
    for (angle, axis, sign) in [(0., 0, 1.), (180., 0, -1.), (90., 1, 1.), (270., 1, -1.)] {
        let mut particles = crate::particles::Particles::default();
        assert!(particles.add(ETHERBOARD, [0.; 2], Add { angle, value: 20., ..Add::default() }));
        let vel = particles.iter().next().unwrap().vel;
        assert!((60. ..=200.).contains(&(vel[axis] * sign)), "{angle}: {vel:?}");
        assert!(vel[1 - axis].abs() < 0.01);
    }
}
