//! `DRAWN` is a recording of the 5.63 classes: their machine code ran on a made-up wearer with
//! both arms at 270 degrees (rifles) or at 20 and 40 (the rest), 75 ms into a clock.
use super::*;

/// Sheet, cell, middle from the feet, scale, angle and whether it is mirrored.
type Drawn = (&'static str, [u32; 2], [f32; 2], [f32; 2], f32, bool);
/// Item, facing left, target from the feet.
#[rustfmt::skip]
const DRAWN: &[(u16, bool, [f32; 2], &[Drawn])] = &[
    (10626, false, [80., -100.], &[
        ("player_longhanditem2", [7, 13], [5.63, -20.10], [1.000, 1.000], 350.00, false),
    ]),
    (10626, false, [80., -16.], &[
        ("player_longhanditem2", [7, 13], [4.41, -20.00], [1.000, 1.000], 0.00, false),
    ]),
    (10626, false, [48., 48.], &[
        ("player_longhanditem2", [7, 13], [7.20, -19.10], [1.000, 1.000], 10.00, false),
    ]),
    (10626, true, [-80., -100.], &[
        ("player_longhanditem2", [7, 13], [-2.80, -20.10], [1.000, 1.000], 10.00, true),
    ]),
    (10626, true, [-80., -16.], &[
        ("player_longhanditem2", [7, 13], [-1.59, -20.00], [1.000, 1.000], 0.00, true),
    ]),
    (10626, true, [-48., 48.], &[
        ("player_longhanditem2", [7, 13], [-4.37, -19.10], [1.000, 1.000], 350.00, true),
    ]),
    (11312, false, [80., -100.], &[
        ("player_longhanditem2", [7, 14], [11.22, -20.24], [1.000, 1.000], 345.00, false),
    ]),
    (11312, false, [80., -16.], &[
        ("player_longhanditem2", [7, 14], [9.41, -20.00], [1.000, 1.000], 0.00, false),
    ]),
    (11312, false, [48., 48.], &[
        ("player_longhanditem2", [7, 14], [7.60, -20.24], [1.000, 1.000], 15.00, false),
    ]),
    (11312, true, [-80., -100.], &[
        ("player_longhanditem2", [7, 14], [-8.40, -20.24], [1.000, 1.000], 15.00, true),
    ]),
    (11312, true, [-80., -16.], &[
        ("player_longhanditem2", [7, 14], [-6.59, -20.00], [1.000, 1.000], 0.00, true),
    ]),
    (11312, true, [-48., 48.], &[
        ("player_longhanditem2", [7, 14], [-4.78, -20.24], [1.000, 1.000], 345.00, true),
    ]),
    (11718, false, [80., -100.], &[
        ("particles9", [16, 11], [-56.91, 50.59], [3.877, 0.750], 310.00, false),
    ]),
    (11718, false, [80., -16.], &[
        ("particles9", [16, 11], [-41.98, 32.79], [2.425, 0.750], 310.00, false),
    ]),
    (11718, false, [48., 48.], &[
        ("particles9", [16, 11], [-37.57, 27.53], [1.996, 0.750], 310.00, false),
    ]),
    (11718, true, [-80., -100.], &[
        ("particles9", [16, 11], [56.91, 50.59], [3.877, 0.750], 50.00, true),
    ]),
    (11718, true, [-80., -16.], &[
        ("particles9", [16, 11], [41.98, 32.79], [2.425, 0.750], 50.00, true),
    ]),
    (11718, true, [-48., 48.], &[
        ("particles9", [16, 11], [37.57, 27.53], [1.996, 0.750], 50.00, true),
    ]),
    (11762, false, [80., -100.], &[
        ("particles9", [22, 13], [4.90, -4.72], [1.000, 1.000], 20.00, false),
        ("particles9", [25, 13], [47.81, -53.26], [3.450, 1.000], 314.67, false),
        ("particles9", [24, 13], [76.61, -72.88], [1.000, 1.000], 110.00, false),
        ("particles9", [25, 13], [-0.06, -21.02], [0.617, 1.000], 314.67, false),
        ("particles9", [23, 13], [-8.99, -10.13], [1.000, 1.000], 130.00, false),
        ("particles9", [21, 13], [-14.71, -6.81], [1.000, 1.000], 40.00, false),
    ]),
    (11762, false, [80., -16.], &[
        ("particles9", [22, 13], [4.90, -4.72], [1.000, 1.000], 20.00, false),
        ("particles9", [25, 13], [46.53, -15.72], [2.348, 1.000], 357.37, false),
        ("particles9", [24, 13], [72.15, -2.11], [1.000, 1.000], 110.00, false),
        ("particles9", [25, 13], [2.16, -14.42], [0.573, 1.000], 357.37, false),
        ("particles9", [23, 13], [-6.89, -2.22], [1.000, 1.000], 130.00, false),
        ("particles9", [21, 13], [-14.71, -6.81], [1.000, 1.000], 40.00, false),
    ]),
    (11762, false, [48., 48.], &[
        ("particles9", [22, 13], [4.90, -4.72], [1.000, 1.000], 20.00, false),
        ("particles9", [25, 13], [32.54, 11.68], [2.177, 1.000], 47.49, false),
        ("particles9", [24, 13], [46.24, 47.64], [1.000, 1.000], 110.00, false),
        ("particles9", [25, 13], [-0.88, -7.32], [0.566, 1.000], 47.49, false),
        ("particles9", [23, 13], [-10.40, 5.77], [1.000, 1.000], 130.00, false),
        ("particles9", [21, 13], [-14.71, -6.81], [1.000, 1.000], 40.00, false),
    ]),
    (11762, true, [-80., -100.], &[
        ("particles9", [22, 13], [-4.90, -4.72], [1.000, 1.000], 340.00, true),
        ("particles9", [25, 13], [-47.81, -53.26], [3.450, 1.000], 225.33, false),
        ("particles9", [24, 13], [-76.61, -72.88], [1.000, 1.000], 250.00, true),
        ("particles9", [25, 13], [0.06, -21.02], [0.617, 1.000], 225.33, false),
        ("particles9", [23, 13], [8.99, -10.13], [1.000, 1.000], 230.00, true),
        ("particles9", [21, 13], [14.71, -6.81], [1.000, 1.000], 320.00, true),
    ]),
    (11762, true, [-80., -16.], &[
        ("particles9", [22, 13], [-4.90, -4.72], [1.000, 1.000], 340.00, true),
        ("particles9", [25, 13], [-46.53, -15.72], [2.348, 1.000], 182.63, false),
        ("particles9", [24, 13], [-72.15, -2.11], [1.000, 1.000], 250.00, true),
        ("particles9", [25, 13], [-2.16, -14.42], [0.573, 1.000], 182.63, false),
        ("particles9", [23, 13], [6.89, -2.22], [1.000, 1.000], 230.00, true),
        ("particles9", [21, 13], [14.71, -6.81], [1.000, 1.000], 320.00, true),
    ]),
    (11762, true, [-48., 48.], &[
        ("particles9", [22, 13], [-4.90, -4.72], [1.000, 1.000], 340.00, true),
        ("particles9", [25, 13], [-32.54, 11.68], [2.177, 1.000], 132.51, false),
        ("particles9", [24, 13], [-46.24, 47.64], [1.000, 1.000], 250.00, true),
        ("particles9", [25, 13], [0.88, -7.32], [0.566, 1.000], 132.51, false),
        ("particles9", [23, 13], [10.40, 5.77], [1.000, 1.000], 230.00, true),
        ("particles9", [21, 13], [14.71, -6.81], [1.000, 1.000], 320.00, true),
    ]),
    (12172, false, [80., -100.], &[
        ("particles9", [6, 24], [1.92, -23.02], [0.793, 1.000], 314.67, false),
        ("particles9", [7, 24], [16.57, -37.84], [1.000, 1.000], 314.67, false),
    ]),
    (12172, false, [80., -16.], &[
        ("particles9", [6, 24], [3.92, -14.50], [0.683, 1.000], 357.37, false),
        ("particles9", [7, 24], [22.99, -15.37], [1.000, 1.000], 357.37, false),
    ]),
    (12172, false, [48., 48.], &[
        ("particles9", [6, 24], [0.20, -6.14], [0.666, 1.000], 47.49, false),
        ("particles9", [7, 24], [12.92, 7.73], [1.000, 1.000], 47.49, false),
    ]),
    (12172, true, [-80., -100.], &[
        ("particles9", [6, 24], [-1.92, -23.02], [0.793, 1.000], 225.33, false),
        ("particles9", [7, 24], [-16.57, -37.84], [1.000, 1.000], 45.33, true),
    ]),
    (12172, true, [-80., -16.], &[
        ("particles9", [6, 24], [-3.92, -14.50], [0.683, 1.000], 182.63, false),
        ("particles9", [7, 24], [-22.99, -15.37], [1.000, 1.000], 2.63, true),
    ]),
    (12172, true, [-48., 48.], &[
        ("particles9", [6, 24], [-0.20, -6.14], [0.666, 1.000], 132.51, false),
        ("particles9", [7, 24], [-12.92, 7.73], [1.000, 1.000], 312.51, true),
    ]),
    (13188, false, [80., -100.], &[
        ("particles10", [8, 18], [50.12, -61.61], [3.877, 0.750], 135.33, true),
    ]),
    (13188, false, [80., -16.], &[
        ("particles10", [8, 18], [44.79, -18.89], [2.425, 0.750], 178.68, true),
    ]),
    (13188, false, [48., 48.], &[
        ("particles10", [8, 18], [27.19, 5.89], [1.996, 0.750], 228.42, true),
    ]),
    (13188, true, [-80., -100.], &[
        ("particles10", [8, 18], [-50.12, -61.61], [3.877, 0.750], 224.67, false),
    ]),
    (13188, true, [-80., -16.], &[
        ("particles10", [8, 18], [-44.79, -18.89], [2.425, 0.750], 181.32, false),
    ]),
    (13188, true, [-48., 48.], &[
        ("particles10", [8, 18], [-27.19, 5.89], [1.996, 0.750], 131.58, false),
    ]),
    (13552, false, [80., -100.], &[
        ("particles10", [1, 28], [5.00, -8.00], [0.600, 1.000], 0.00, false),
        ("particles10", [1, 28], [32.69, -34.83], [2.041, 1.000], 305.98, false),
        ("player_longhanditem3", [3, 11], [57.18, -68.57], [1.000, 1.000], 305.98, false),
    ]),
    (13552, false, [80., -16.], &[
        ("particles10", [1, 28], [5.00, -8.00], [0.600, 1.000], 0.00, false),
        ("particles10", [1, 28], [25.15, -9.73], [0.733, 1.000], 353.48, false),
        ("player_longhanditem3", [3, 11], [45.81, -12.10], [1.000, 1.000], 353.48, false),
    ]),
    (13552, false, [48., 48.], &[
        ("particles10", [1, 28], [5.00, -8.00], [0.600, 1.000], 0.00, false),
        ("particles10", [1, 28], [19.43, 1.29], [0.710, 1.000], 58.55, false),
        ("player_longhanditem3", [3, 11], [30.08, 18.70], [1.000, 1.000], 58.55, false),
    ]),
    (13552, true, [-80., -100.], &[
        ("particles10", [1, 28], [-5.00, -8.00], [0.600, 1.000], 0.00, false),
        ("particles10", [1, 28], [-32.69, -34.83], [2.041, 1.000], 234.02, false),
        ("player_longhanditem3", [3, 11], [-57.18, -68.57], [1.000, 1.000], 54.02, true),
    ]),
    (13552, true, [-80., -16.], &[
        ("particles10", [1, 28], [-5.00, -8.00], [0.600, 1.000], 0.00, false),
        ("particles10", [1, 28], [-25.15, -9.73], [0.733, 1.000], 186.52, false),
        ("player_longhanditem3", [3, 11], [-45.81, -12.10], [1.000, 1.000], 6.52, true),
    ]),
    (13552, true, [-48., 48.], &[
        ("particles10", [1, 28], [-5.00, -8.00], [0.600, 1.000], 0.00, false),
        ("particles10", [1, 28], [-19.43, 1.29], [0.710, 1.000], 121.45, false),
        ("player_longhanditem3", [3, 11], [-30.08, 18.70], [1.000, 1.000], 301.45, true),
    ]),
    (13554, false, [80., -100.], &[
        ("particles10", [1, 29], [5.00, -8.00], [0.600, 1.000], 0.00, false),
        ("particles10", [1, 29], [31.62, -33.36], [1.928, 1.000], 305.98, false),
        ("player_longhanditem3", [5, 11], [57.18, -68.57], [1.000, 1.000], 305.98, false),
    ]),
    (13554, false, [80., -16.], &[
        ("particles10", [1, 29], [5.00, -8.00], [0.600, 1.000], 0.00, false),
        ("particles10", [1, 29], [23.36, -9.53], [0.620, 1.000], 353.48, false),
        ("player_longhanditem3", [5, 11], [45.81, -12.10], [1.000, 1.000], 353.48, false),
    ]),
    (13554, false, [48., 48.], &[
        ("particles10", [1, 29], [5.00, -8.00], [0.600, 1.000], 0.00, false),
        ("particles10", [1, 29], [18.48, -0.25], [0.597, 1.000], 58.55, false),
        ("player_longhanditem3", [5, 11], [30.08, 18.70], [1.000, 1.000], 58.55, false),
    ]),
    (13554, true, [-80., -100.], &[
        ("particles10", [1, 29], [-5.00, -8.00], [0.600, 1.000], 0.00, false),
        ("particles10", [1, 29], [-31.62, -33.36], [1.928, 1.000], 234.02, false),
        ("player_longhanditem3", [5, 11], [-57.18, -68.57], [1.000, 1.000], 54.02, true),
    ]),
    (13554, true, [-80., -16.], &[
        ("particles10", [1, 29], [-5.00, -8.00], [0.600, 1.000], 0.00, false),
        ("particles10", [1, 29], [-23.36, -9.53], [0.620, 1.000], 186.52, false),
        ("player_longhanditem3", [5, 11], [-45.81, -12.10], [1.000, 1.000], 6.52, true),
    ]),
    (13554, true, [-48., 48.], &[
        ("particles10", [1, 29], [-5.00, -8.00], [0.600, 1.000], 0.00, false),
        ("particles10", [1, 29], [-18.48, -0.25], [0.597, 1.000], 121.45, false),
        ("player_longhanditem3", [5, 11], [-30.08, 18.70], [1.000, 1.000], 301.45, true),
    ]),
];

const FIG: Figure = Figure { center: 0., bottom: 0., tint: [255; 4], shadow: false, ms: 20075 };

fn wearing(id: u16, left: bool) -> Player {
    let mut p = crate::avatar::tests::scene().2;
    p.clothing = [0; 9];
    p.clothing[5] = id;
    (p.grounded, p.facing_left, p.velocity) = (true, left, [0.; 2]);
    p.pose.interaction = None;
    p.pose.clock = FIG.ms;
    p
}
fn punch(p: &mut Player, [x, y]: [f32; 2], kind: u8) {
    let body = Body::of(p);
    p.pose.interact([body.middle + x, body.bottom + y], false);
    p.pose.interaction.as_mut().unwrap().weapon.kind = kind;
}
fn all(p: &Player, arms: [f32; 2]) -> Vec<Sprite<'static>> {
    let lists = ["RenderBehind", "HandOverBackArm", "HandUnderFrontArm", "HandOverFrontArm", "RenderInFront"];
    lists.iter().flat_map(|list| layers(list, p, FIG, arms)).collect()
}
fn run(p: &mut Player, seconds: f32, hurt: Option<bool>) {
    for _ in 0..(seconds * 100.).round() as u32 {
        update(p, false, 0.01, |_| hurt);
    }
}

#[test]
fn they_draw_what_the_563_classes_draw() {
    for &(id, left, target, drawn) in DRAWN {
        let mut p = wearing(id, left);
        let rifle = matches!(id, ROSE_RIFLE | SPIDER_SNIPER);
        punch(&mut p, target, if rifle { 111 } else { 237 });
        update(&mut p, true, 0., |_| None);
        let ours = all(&p, if rifle { [270.; 2] } else { [20., 40.] });
        assert_eq!(ours.len(), drawn.len(), "{id}");
        for (s, d) in ours.iter().zip(drawn) {
            let what = format!("{id} {left} {target:?} {s:?} {d:?}");
            // The recording began somewhere in the beam's eight pictures.
            let cell = if id == MICROPHONE { s.cell[1] == d.1[1] && (4..12).contains(&s.cell[0]) } else { s.cell == d.1 };
            assert!(s.asset.ends_with(&format!("{}.rttex", d.0)) && cell, "{what}");
            let close = |a: [f32; 2], b: [f32; 2], by| (a[0] - b[0]).abs() < by && (a[1] - b[1]).abs() < by;
            assert!(close(s.anchor, d.2, 0.35) && close(s.scale, d.3, 0.005), "{what}");
            // Mirrored both ways is half a turn.
            let apart = (s.angle - d.4).rem_euclid(360.);
            assert!(apart.min(360. - apart) < 0.05 && s.flipped == d.5, "{what}");
        }
    }
}

#[test]
fn another_punch_shows_nothing_here() {
    for id in [ROSE_RIFLE, HARP, GAUNTLETS, CHAINS, MICROPHONE, ANCHOR, SCYTHE] {
        let mut p = wearing(id, false);
        punch(&mut p, [80., -16.], 43);
        run(&mut p, 0.1, None);
        assert!(all(&p, [0.; 2]).is_empty() && !away(&p) && shift(&p, 50) == 0., "{id}");
        let mut ghost = wearing(id, false);
        ghost.state[0] |= 0x10000;
        punch(&mut ghost, [80., -16.], if id == ROSE_RIFLE { 111 } else { 237 });
        run(&mut ghost, 0.1, None);
        assert!(all(&ghost, [0.; 2]).is_empty(), "{id}");
    }
}

#[test]
fn the_rifles_hold_both_arms() {
    let mut p = wearing(ROSE_RIFLE, false);
    for (y, back) in [(-100., 230.), (-16., 250.), (48., 270.)] {
        punch(&mut p, [60., y], 111);
        assert_eq!(arms(&p, [0.; 2]), [back, 270.]);
    }
    assert!((shift(&p, 50) - 1.).abs() < 0.001 && (shift(&p, 150) + 3.).abs() < 0.001);
    p.pose.interaction = None;
    assert_eq!((arms(&p, [1., 2.]), shift(&p, 50)), ([1., 2.], 0.));
}

#[test]
fn the_anchor_stays_in_a_damaged_block() {
    let mut p = wearing(ANCHOR, false);
    punch(&mut p, [80., -16.], 237);
    update(&mut p, true, 0.01, |_| Some(false));
    run(&mut p, 0.2, Some(true));
    assert_eq!((p.clothing_punches.aimed.anchor, p.clothing_punches.aimed.way), (Anchor::Thrown, 1.));
    p.pose.interaction = None;
    run(&mut p, 2., Some(true));
    assert_eq!(p.clothing_punches.aimed.anchor, Anchor::Stuck);
    assert!(away(&p) && arms(&p, [0.; 2]) == [315.; 2]);
    // The anchor keeps its place while the wearer walks off and turns.
    let tip = |p: &Player| {
        let fig = Figure { center: Body::of(p).middle, bottom: Body::of(p).bottom, ..FIG };
        let drawn = layers("HandOverFrontArm", p, fig, [0.; 2]);
        (drawn[1].anchor, drawn[1].angle.rem_euclid(360.), drawn[1].flipped, drawn[0].scale[0])
    };
    let before = tip(&p);
    p.position[0] -= 64.;
    let walked = tip(&p);
    assert!((walked.0[0] - before.0[0]).abs() < 0.01 && walked.1 == before.1 && walked.3 > before.3 + 1.9);
    p.facing_left = true;
    let around = tip(&p);
    assert!((around.0[0] - before.0[0]).abs() < 0.01 && (around.0[1] - before.0[1]).abs() < 0.01);
    assert!((around.1 - before.1).abs() < 0.01 && around.2 == before.2);
    // A whole block lets go.
    run(&mut p, 0.05, Some(false));
    assert_eq!(p.clothing_punches.aimed.anchor, Anchor::Returning);
    run(&mut p, 0.2, Some(false));
    assert!(!away(&p));
    // So do seven seconds.
    punch(&mut p, [-80., -16.], 237);
    update(&mut p, true, 0.01, |_| Some(true));
    p.pose.interaction = None;
    run(&mut p, 6.9, Some(true));
    assert_eq!(p.clothing_punches.aimed.anchor, Anchor::Stuck);
    run(&mut p, 0.3, Some(true));
    assert!(!away(&p));
}

#[test]
fn the_anchor_comes_back_from_the_air_and_circles_who_stands_still() {
    let mut p = wearing(ANCHOR, false);
    punch(&mut p, [80., -16.], 237);
    update(&mut p, true, 0.01, |_| None);
    p.pose.interaction = None;
    update(&mut p, false, 0.01, |_| None);
    assert_eq!(p.clothing_punches.aimed.anchor, Anchor::Returning);
    run(&mut p, 2.5, None);
    assert!(!away(&p));
    run(&mut p, 1., None);
    assert!(away(&p) && arms(&p, [5., 6.]) == [0., 6.]);
    // Half of the round behind the wearer and half before.
    let seen = |list: &str, ms| layers(list, &p, Figure { ms, ..FIG }, [0.; 2]).len();
    for ms in (0..935).step_by(50) {
        assert_eq!(seen("RenderBehind", ms) + seen("RenderInFront", ms), 1);
    }
    assert_eq!((seen("RenderBehind", 0), seen("RenderInFront", 468)), (1, 1));
    p.velocity = [50., 0.];
    run(&mut p, 0.01, None);
    assert!(!away(&p));
}

#[test]
fn the_scythe_flies_there_and_back() {
    let mut p = wearing(SCYTHE, false);
    assert_eq!(arms(&p, [0.; 2]), [200., 0.]);
    punch(&mut p, [80., -24.], 237);
    update(&mut p, true, 0.01, |_| None);
    let x = |p: &Player| layers("RenderBehind", p, FIG, [0.; 2]).first().map(|s| (s.anchor[0], s.anchor[1]));
    p.pose.interaction = None;
    run(&mut p, 0.24, None);
    let (far, y) = x(&p).unwrap();
    assert!((far - 64.).abs() < 0.1 && (y + 24.).abs() < 0.1 && away(&p));
    run(&mut p, 0.1, None);
    assert_eq!(p.clothing_punches.aimed.flight, Flight::Returning);
    run(&mut p, 0.3, None);
    assert!(x(&p).is_none() && !away(&p));
    // As long as the punch lasts it goes again.
    punch(&mut p, [80., -24.], 237);
    run(&mut p, 2., None);
    assert!(away(&p));
}

#[test]
fn the_sheets_are_loaded_with_the_item() {
    for id in [ROSE_RIFLE, SPIDER_SNIPER, HARP, GAUNTLETS, CHAINS, MICROPHONE, ANCHOR, ROYAL_ANCHOR, SCYTHE] {
        let all = hands::sheets(id);
        assert!(!sheets(id).is_empty() && sheets(id).iter().all(|s| all.contains(s)), "{id}");
    }
}

#[test]
fn the_bat_floats_behind_its_wearer() {
    let mut p = wearing(BAT, false);
    run(&mut p, 5., None);
    let body = Body::of(&p);
    let near = |p: &Player, to: [f32; 2]| length(p.clothing_punches.aimed.bat().unwrap(), to) < 6.;
    assert!(near(&p, body.at(-30., -30.)));
    p.facing_left = true;
    update(&mut p, false, 0.01, |_| None);
    assert!(near(&p, body.at(-30., -30.)), "it needs time to change sides");
    run(&mut p, 5., None);
    assert!(near(&p, Body::of(&p).at(-30., -30.)));
    let drawn = layers("RenderInFront", &p, FIG, [0.; 2]);
    assert!(drawn[0].flipped && (drawn[0].anchor[0] - 30.).abs() < 6., "{drawn:?}");
}

#[test]
fn the_scepter_of_shadows_fires_a_beam_that_fades() {
    let mut p = crate::avatar::tests::scene().2;
    p.clothing[5] = SCEPTER;
    let fig = Figure { center: 0., bottom: 0., tint: [255; 4], shadow: false, ms: 100 };
    let drawn = |p: &Player| layers("RenderInFront", p, fig, [0.; 2]);
    update(&mut p, false, 0.1, |_| None);
    assert!(drawn(&p).is_empty());
    p.pose.interact([p.position[0] + 100., p.position[1]], false);
    p.pose.interaction.as_mut().unwrap().weapon.kind = 237;
    update(&mut p, true, 0.1, |_| None);
    let [beam, flare] = drawn(&p)[..] else { panic!() };
    assert_eq!((beam.cell, beam.tint[3], flare.cell), ([29, 4], 255, [1, 6]));
    assert_eq!(glow(&p, 0), Some(1.));
    p.pose.interaction = None;
    update(&mut p, false, 0.125, |_| None);
    let [beam] = drawn(&p)[..] else { panic!() };
    assert_eq!(beam.tint[3], 127);
    assert!(glow(&p, 0).unwrap() < 1.);
    update(&mut p, false, 0.3, |_| None);
    assert!(drawn(&p).is_empty());
}

#[test]
fn the_mallet_of_sucelles_pulses_and_leaves_the_hand_in_a_punch() {
    let mut p = crate::avatar::tests::scene().2;
    p.clothing[5] = MALLET;
    assert_eq!([0, 750, 1500, 2250].map(|ms| glow(&p, ms).unwrap()), [0., 0.5, 1., 0.5]);
    assert!(!mallet_away(&p));
    p.pose.interact([0.; 2], false);
    p.pose.interaction.as_mut().unwrap().weapon.kind = 237;
    assert!(mallet_away(&p));
}
