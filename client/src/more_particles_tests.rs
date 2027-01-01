use super::*;
use crate::particles::{Particles, QUIET, Smell};

const AT: [f32; 2] = [100., 200.];
const STEP: f32 = 1. / 60.;

fn scene() -> Scene<'static> {
    Scene {
        player: &|id| (id == 7).then_some(([300., 400.], false)),
        offset: &|_| [3., -2.],
        speed: &|id| (id == 7).then_some([100., -50.]),
        feet: &|id| (id == 7).then_some(415.),
        water: &|_| true,
        ..QUIET
    }
}
fn add(kind: i32, arg: Add) -> Particles {
    let mut all = Particles::default();
    assert!(all.add(kind, AT, arg), "{kind:#x}");
    all
}
fn one(kind: i32, arg: Add) -> Particle {
    add(kind, arg).iter().next().unwrap().clone()
}
fn kinds(all: &Particles) -> Vec<i32> {
    all.iter().map(|p| p.kind).collect()
}
fn picture(p: &Particle) -> Look {
    look(p, 0., |_| None).unwrap()
}

/// The projector's copies are drawn with its tile.
#[test]
fn every_number_of_the_game_is_known() {
    let missing: Vec<_> = (1..0x18c).filter(|&k| !Particles::default().add(k, AT, Add::default())).collect();
    assert_eq!(missing, [0x10b]);
}

#[test]
fn every_particle_moves_is_drawn_and_ends() {
    for &kind in KNOWN {
        for value in [0., 1., 7., -3.] {
            let mut all = add(kind, Add { angle: 90., value, value2: 1., hit: 7 });
            let mut drawn = false;
            for _ in 0..(45. / STEP) as usize {
                drawn |= all.iter().any(|p| look(p, 0., |_| None).is_some());
                all.tick(STEP, &scene());
                assert!(all.iter().all(|p| p.pos.iter().chain(&p.vel).all(|v| v.is_finite())), "{kind:#x}");
            }
            assert!(kinds(&all).is_empty(), "{kind:#x} never ends");
            assert!(drawn || matches!(kind, 0x124 | 0x146 | 0x154 | 0x156), "{kind:#x} is never drawn");
        }
    }
}

#[test]
fn groups_add_their_members() {
    let count = |kind| {
        let all = add(kind, Add { value: 7., hit: 48, ..Add::default() });
        let mut found: Vec<(i32, usize)> = Vec::new();
        for k in kinds(&all) {
            match found.iter_mut().find(|f| f.0 == k) {
                Some(f) => f.1 += 1,
                None => found.push((k, 1)),
            }
        }
        (found, all.sounds.iter().map(|s| s.0).collect::<Vec<_>>())
    };
    assert_eq!(count(0x95), (vec![(0x11, 4)], vec!["audio/burn.wav"]));
    assert_eq!(count(0xe8), (vec![(0xe9, 5)], vec![]));
    assert_eq!(count(0x10e), (vec![(0x10f, 3)], vec![]));
    assert_eq!(count(0x121), (vec![(0x11f, 8), (0x120, 1)], vec!["audio/bigboom.wav", "audio/splat.wav"]));
    assert_eq!(count(0x155), (vec![(0x154, 36)], vec![]));
    assert_eq!(count(0x157), (vec![(0x156, 36)], vec!["audio/secret.wav"]));
    assert_eq!(count(0x167), (vec![(0x169, 4)], vec![]));
    // One in four, on average.
    for (kind, child) in [(0x119, 0x118), (0x126, 0x125), (0x128, 0x127), (0x174, 0x125)] {
        let mut all = Particles::default();
        for _ in 0..200 {
            all.add(kind, AT, Add::default());
        }
        let n = all.iter().count();
        assert!((20..90).contains(&n) && all.iter().all(|p| p.kind == child), "{kind:#x}: {n}");
    }
}

#[test]
fn a_shell_bursts_into_sparks_of_its_colour() {
    for (kind, first, smoke, colour) in [(0x15e, SHELL, 1, Some(2)), (0x162, DRAGON_SHELL, 0, Some(0)), (0x15f, SHELL, 1, None)] {
        let mut all = add(kind, Add { angle: -90., value: 40., ..Add::default() });
        let p = all.iter().next().unwrap();
        assert_eq!((p.kind, p.frame, p.vel[1]), (first, kind - first, -40.));
        for _ in 0..40 {
            all.tick(STEP, &scene());
        }
        let sparks: Vec<_> = all.iter().filter(|p| p.kind == SPARK).map(|p| p.frame).collect();
        assert_eq!(sparks.len(), 48);
        assert_eq!(all.iter().filter(|p| p.kind == SMOKE).count(), smoke);
        match colour {
            Some(c) => assert!(sparks.iter().all(|&f| f == c)),
            None => assert!((0..3).all(|c| sparks.contains(&c))),
        }
        assert_eq!(all.sounds.last().unwrap().0, "audio/fire_pop.wav");
    }
}

#[test]
fn stink_is_smelled_in_three_ways() {
    for (kind, smell) in [
        (0xe, Some(Smell::Bad(None))),
        (0x11, Some(Smell::Bad(Some(7)))),
        (0xdc, Some(Smell::Good)),
        (0x186, Some(Smell::ReallyGood(7))),
        (0x10f, None),
    ] {
        let mut all = add(kind, Add { hit: 7, ..Add::default() });
        all.tick(STEP, &scene());
        assert_eq!(all.smells.first().map(|s| s.1), smell);
    }
}

#[test]
fn bubble_gum_grows_at_the_mouth_and_pops() {
    let mut all = add(0x53, Add { value: 7., ..Add::default() });
    for _ in 0..115 {
        all.tick(STEP, &scene());
    }
    let p = all.iter().next().unwrap();
    assert_eq!((p.pos, p.frame), ([311., 393.], 0));
    assert!(p.value > 0.9 && all.sounds.is_empty());
    for _ in 0..10 {
        all.tick(STEP, &scene());
    }
    let p = all.iter().next().unwrap();
    assert_eq!((p.frame, p.value, all.sounds[0].0), (1, 1., "audio/pop.wav"));
    assert_eq!(picture(p).at, [301., 389.]);
    // Gone with its player.
    all.tick(STEP, &QUIET);
    assert_eq!(all.iter().count(), 0);
}

#[test]
fn streams_fall_and_hang_from_their_start() {
    for kind in [0x52, 0x10c, 0x171, 0xee, 0xfd] {
        let mut all = add(kind, Add { angle: 30., value: 10., value2: 1., hit: 0 });
        let p = all.iter().next().unwrap();
        assert!(p.vel[1] > 240. && p.angle < 0., "{kind:#x}");
        all.tick(STEP, &scene());
        let p = all.iter().next().unwrap();
        assert!((45. ..=135.).contains(&p.angle));
        assert_eq!(picture(p).anchor, LEFT);
    }
}

#[test]
fn a_beam_and_a_slash_are_drawn_half_way_to_their_target() {
    // To the middle of tile 9, 6: 204 px right, 8 down.
    let p = one(0x99, Add { angle: 9., value: 6., ..Add::default() });
    let middle = picture(&p).at;
    assert!((middle[0] - 202.).abs() < 0.1 && (middle[1] - 204.).abs() < 0.1);
    let p = one(0x12f, Add { angle: 90., value: 64., ..Add::default() });
    assert!((picture(&p).at[1] - 232.).abs() < 0.01);
}

#[test]
fn a_bubble_ends_outside_water() {
    let mut all = add(0x21, Add { value: 1., ..Add::default() });
    assert_eq!(all.iter().next().unwrap().value, 0.2);
    all.tick(STEP, &scene());
    assert_eq!(all.iter().count(), 1);
    all.tick(STEP, &QUIET);
    assert_eq!(all.iter().count(), 0);
}

#[test]
fn darkness_circles_the_world() {
    let mut all = add(0x36, Add::default());
    for _ in 0..30 {
        all.tick(STEP, &scene());
        let p = all.iter().next().unwrap();
        let far = (p.pos[0] - 1600.).hypot(p.pos[1] - 480.);
        assert!(far <= 1600.);
    }
}

#[test]
fn a_disc_breaks_on_a_wall() {
    let mut all = add(0xf7, Add { value: 80., ..Add::default() });
    assert_eq!(all.sounds[0].0, "audio/mlaunch.wav");
    let wall = Scene { solid: &|at| at[0] > 150., ..scene() };
    for _ in 0..60 {
        all.tick(STEP, &wall);
    }
    let p = all.iter().next().unwrap();
    assert!(p.hit == 2 && p.vel[0] <= 0.);
    assert_eq!(all.sounds[1].0, "audio/wood_damage.wav");
}

#[test]
fn pictures_come_from_the_right_sheet_and_cell() {
    let at = |kind, arg| {
        let l = picture(&one(kind, arg));
        (l.sheet, l.cell, l.additive)
    };
    let v = |value| Add { value, ..Add::default() };
    assert_eq!(at(4, v(0.)), (0, [13, 0], false));
    assert_eq!(at(TEAM_ICON, v(3.)), (-1, [3, 0], false));
    assert_eq!(at(0x13, Add { value: 5., ..Add::default() }), (0, [2, 6], false));
    assert_eq!(at(0x140, v(0.)), (4, [8, 3], true));
    assert_eq!(at(0x112, Add { value2: 8010., ..Add::default() }), (2, [1, 14], true));
    assert_eq!(at(0x112, Add { value2: 8006., ..Add::default() }), (2, [0, 14], false));
    assert_eq!(at(0x17a, v(0.)), (5, [0, 2], false));
    assert_eq!(at(0x177, v(0.)), (5, [8, 1], false));
    assert_eq!(at(0x18a, Add { hit: 2, ..Add::default() }), (8, [8, 10], false));
    // A splash takes the seed colour of its block.
    let p = one(0xe9, Add { hit: 48, ..Add::default() });
    let tint = look(&p, 0., |id| (id == 49).then_some(u32::from_le_bytes([255, 1, 2, 3]))).unwrap().tint;
    assert_eq!(tint, [1, 2, 3, 255]);
}

#[test]
fn three_kinds_stay_with_the_local_player() {
    for (kind, follows) in [(0x17b, true), (0x17c, true), (0x17d, true), (0x6f, false)] {
        let mut all = add(kind, Add { value: 1., ..Add::default() });
        all.tick(0.01, &Scene { local: Some([10., 20.]), ..scene() });
        let before = all.iter().next().unwrap().pos;
        all.tick(0.01, &Scene { local: Some([15., 18.]), ..scene() });
        let after = all.iter().next().unwrap().pos;
        assert_eq!([after[0] - before[0], after[1] - before[1]] == [5., -2.], follows, "{kind:#x}");
    }
}
