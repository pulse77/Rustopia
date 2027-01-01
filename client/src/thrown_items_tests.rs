// SPDX-License-Identifier: MIT
//! The particles run through `Particles`, so those tests also cover the hooks there.
use super::*;
use crate::{
    particles::{Particles, Scene},
    render::Rect,
};

const FIG: Figure = Figure { center: 100., bottom: 200., tint: [255; 4], shadow: false, ms: 0 };

/// Somebody at (1000, 500), bottom centre, facing right.
fn wearing(items: &[(usize, u16)]) -> Player {
    let mut p = crate::avatar::tests::scene().2;
    (p.size, p.position, p.facing_left) = ([20., 30.], [990., 470.], false);
    p.clothing = [0; 9];
    for &(slot, id) in items {
        p.clothing[slot] = id;
    }
    (p.state, p.grounded, p.velocity) = ([0; 2], true, [0.; 2]);
    p.pose.state = AnimationState::Idle;
    p.pose.interaction = None;
    p
}
fn sit(p: &mut Player, item: u16, flipped: bool) {
    let seat = &mut p.extra.seat;
    (seat.sitting, seat.item, seat.flipped, seat.tile) = (true, item, flipped, [31, 14]);
}
fn close(a: [f32; 2], b: [f32; 2]) {
    assert!(a.iter().zip(b).all(|(a, b)| (a - b).abs() < 0.05), "{a:?} is not {b:?}");
}
fn items() -> ItemDatabase {
    crate::hazards::tests::database(7000)
}
fn held(p: &Player, ms: u64) -> Vec<[f32; 2]> {
    let db = items();
    ball(p, &db, Figure { ms, ..FIG }, [1.; 2]).expect("a ball").iter().map(|s| s.anchor).collect()
}

#[test]
fn a_beach_ball_is_thrown_from_the_shoulder() {
    let p = wearing(&[]);
    let throw = throw(82, &p, [1093., 486.], &mut Rand::seeded(1)).unwrap();
    assert_eq!(throw.arm, None);
    let [shot] = throw.shots[..] else { panic!("one ball") };
    assert_eq!((shot.kind, shot.at), (0xf4, [993., 486.]));
    assert_eq!((shot.add.angle, shot.add.value), (0., 100.));
    assert_eq!(sound(82), Some("audio/arrow_thwip.wav"));
}

#[test]
fn watermelons_and_snow_splash() {
    let p = wearing(&[]);
    for (kind, pellet, flash) in [(83, 0x1e, 0x10), (100, 0x108, 0x109)] {
        let throw = throw(kind, &p, [1105., 480.], &mut Rand::seeded(1)).unwrap();
        assert_eq!(throw.arm, Some(30.));
        let kinds: Vec<_> = throw.shots.iter().map(|s| s.kind).collect();
        assert_eq!(kinds, [pellet, pellet, pellet, pellet, pellet, flash]);
        for shot in &throw.shots[..5] {
            assert!(shot.add.angle.abs() <= 15. && (shot.add.value - 100.).abs() <= 10.);
            assert!(length(shot.at, [1005., 480.]) < 16.);
        }
        assert_eq!((throw.shots[5].at, throw.shots[5].add.value), ([1005., 480.], 100.));
        assert_eq!(sound(kind), Some("audio/splat.wav"));
    }
    assert!(super::throw(3, &p, [0.; 2], &mut Rand::seeded(1)).is_none() && sound(3).is_none());
}

#[test]
fn a_splash_from_a_chair_starts_at_the_chair() {
    // The seat of tile (31, 14) is at (1018, 472), or 8 px further left when it is mirrored.
    for (flipped, target, x, arm) in
        [(false, 1100., 1019.5, 330.), (false, 900., 1013.5, 30.), (true, 1100., 1003., 30.), (true, 900., 997., 330.)]
    {
        let mut p = wearing(&[]);
        sit(&mut p, 0, flipped);
        let throw = throw(83, &p, [target, 480.], &mut Rand::seeded(1)).unwrap();
        assert_eq!((throw.shots[5].at, throw.arm), ([x, 452.], Some(arm)), "{flipped} {target}");
    }
}

fn run(p: &mut Particles, seconds: f32) {
    let scene = Scene {
        player: &|_| None,
        hold: &|_| None,
        offset: &|_| [0.; 2],
        solid: &|_| false,
        ..crate::particles::QUIET
    };
    for _ in 0..(seconds * 100.).round() as usize {
        p.tick(0.01, &scene);
    }
}
fn particle(kind: i32) -> Particles {
    let mut p = Particles::default();
    assert!(p.add(kind, [100., 200.], Add { angle: 0., value: 80., ..Add::default() }), "{kind:#x}");
    p
}

#[test]
fn the_ball_reaches_its_target_and_bounces_back() {
    let mut p = particle(0xf4);
    run(&mut p, 0.2);
    let ball = p.iter().next().unwrap();
    assert!((ball.pos[0] - 164.).abs() < 1. && !look(ball).unwrap().flipped);
    run(&mut p, 0.1);
    let ball = p.iter().next().unwrap();
    assert!(ball.frame == 1 && ball.vel[0] < 0. && look(ball).unwrap().flipped);
    run(&mut p, 1.2);
    assert_eq!(p.iter().count(), 0);
}

#[test]
fn a_snowflake_bursts_halfway() {
    let mut p = particle(0x108);
    run(&mut p, 0.1);
    assert_eq!(look(p.iter().next().unwrap()).unwrap().cell, [9, 7]);
    run(&mut p, 0.2);
    let flake = p.iter().next().unwrap();
    assert!(look(flake).unwrap().cell == [10, 7] && flake.vel == [0.; 2] && flake.value2 < 1.);
    run(&mut p, 0.4);
    assert_eq!(p.iter().count(), 0);
    let mut flash = particle(0x109);
    run(&mut flash, 0.05);
    let shown = look(flash.iter().next().unwrap()).unwrap();
    assert!(shown.cell == [11, 7] && shown.angle == -90. && (shown.opacity - 0.5).abs() < 0.05);
    run(&mut flash, 0.1);
    assert_eq!(flash.iter().count(), 0);
}

#[test]
fn a_basketball_bounces_only_while_its_owner_is_on_the_ground() {
    let mut p = wearing(&[(HAND, BASKETBALL)]);
    close(held(&p, 100)[0], [106., 196.]);
    close(held(&p, 300)[0], [106., 188.]);
    p.facing_left = true;
    close(held(&p, 300)[0], [94., 188.]);
    // In the air it is 8 px down the arm, 3 px higher.
    p.facing_left = false;
    p.pose.state = AnimationState::Air;
    p.pose.angles[1] = 270.;
    close(held(&p, 300)[0], [101., 185.]);
    p.pose.interact([0.; 2], false);
    assert!(held(&p, 0).is_empty());
    let db = items();
    assert!(ball(&wearing(&[(HAND, 2892)]), &db, FIG, [1.; 2]).is_none());
}

#[test]
fn a_yo_yo_hangs_on_a_string() {
    let mut p = wearing(&[(HAND, YO_YO)]);
    p.pose.angles[1] = 270.;
    let db = items();
    let shown = ball(&p, &db, Figure { ms: 200, ..FIG }, [1.; 2]).unwrap();
    let [string, yo_yo] = &shown[..] else { panic!("a string and a yo-yo") };
    close(yo_yo.anchor, [100. + 6. * 0.5f32.sqrt(), 204.]);
    // It starts at the hand.
    let end = direction(string.angle + 90.).map(|v| v * string.scale[1] * 0.5);
    close([string.anchor[0] - end[0], string.anchor[1] - end[1]], [101., 185.]);
    close([string.anchor[0] + end[0], string.anchor[1] + end[1]], yo_yo.anchor);
    // The ordinary dance swings it in a circle.
    p.pose.state = AnimationState::Emote(Emote::Dance);
    close(held(&p, 200)[1], [76., 212.]);
    p.pose.state = AnimationState::Emote(Emote::Wave);
    assert_eq!(held(&p, 200).len(), 1);
    p.pose.state = AnimationState::Idle;
    assert_eq!(ball(&p, &db, Figure { shadow: true, ..FIG }, [1.; 2]).unwrap().len(), 1);
}

#[test]
fn a_beach_ball_rests_beside_the_arm() {
    let mut p = wearing(&[(HAND, BEACH_BALL)]);
    p.pose.angles[1] = 0.;
    let db = items();
    let shown = ball(&p, &db, FIG, [1.; 2]).unwrap()[0];
    close(shown.anchor, [95., 188.]);
    assert_eq!((shown.alignment, shown.pivot, shown.flipped), (5, [0., 1.], false));
    assert_eq!(sitting_arm(&p), None);
    sit(&mut p, 0, false);
    assert_eq!(sitting_arm(&p), Some(240.));
    // 9 px along 330 degrees, and 9 px higher.
    close(held(&p, 0)[0], [93. + 9. * 0.75f32.sqrt(), 188. - 4.5 - 9.]);
}

#[test]
fn an_egg_raises_both_arms() {
    let mut p = wearing(&[]);
    p.pose.angles = [0., 10.];
    p.extra.battle.flag = 1;
    carry_egg(&mut p, 0.1);
    assert_eq!(p.pose.angles, [0., 10.]);
    p.extra.battle.flag = 5;
    for _ in 0..3 {
        carry_egg(&mut p, 1. / 60.);
    }
    close(p.pose.angles, [270., 280.]);
}

#[test]
fn hand_wings_beat_in_the_air() {
    for id in [TURKEY_WINGS, FLAMINGO_WINGS] {
        let mut p = wearing(&[(HAND, id)]);
        assert_eq!(wing_arms(&p, [0.; 2]), [None; 2]);
        p.pose.state = AnimationState::Air;
        let targets = |p: &Player, before| wing_arms(p, before).map(|arm| arm.unwrap());
        assert_eq!(targets(&p, [200., 80.]), [(270., 500.), (135., 500.)]);
        assert_eq!(targets(&p, [300., 100.]), [(180., 500.), (45., 500.)]);
        assert_eq!(targets(&p, [270., 90.]), [(200., 500.); 2]);
        p.velocity[1] = 5.;
        assert_eq!(targets(&p, [270., 90.]), [(330., 500.); 2]);
    }
}

#[test]
fn superstar_shades_flash_and_fade() {
    let mut shades = Shades::default();
    shades.update(&wearing(&[]), 10, 0.016);
    assert_eq!(shades.tone(), None);
    let p = wearing(&[(FACE, SUPERSTAR_SHADES)]);
    shades.update(&p, 10, 1. / 60.);
    let tone = shades.tone().expect("a flash");
    assert!((tone.brightness - 3.7).abs() < 0.01 && (tone.contrast + 0.675).abs() < 0.01);
    assert!((1010..5010).contains(&shades.next));
    shades.next = u64::MAX;
    for _ in 0..90 {
        shades.update(&p, 20, 1. / 60.);
    }
    assert_eq!(shades.tone(), None);
}

#[test]
fn a_worn_file_recolours_its_wearer_while_it_says_so() {
    let (mut shades, p) = (Shades::default(), wearing(&[]));
    // The Just Dance Filter sets these every frame; one step of the fade is seen.
    for _ in 0..3 {
        shades.set([Some(0.5), Some(4.), Some(-0.75)]);
        shades.update(&p, 10, 1. / 60.);
        let tone = shades.tone().expect("a filter");
        assert!((tone.brightness - 3.7).abs() < 0.01 && (tone.saturation - 0.55).abs() < 0.01);
    }
    for _ in 0..90 {
        shades.set([None; 3]);
        shades.update(&p, 20, 1. / 60.);
    }
    assert_eq!(shades.tone(), None);
}

#[test]
fn a_flash_burns_out_bright_colours_and_keeps_black() {
    assert_eq!(Tone::PLAIN.apply([0.2, 0.4, 0.6]).map(|v| (v * 10.).round()), [2., 4., 6.]);
    assert_eq!(Tone::FLASH.apply([0.; 3]), [0.; 3]);
    assert_eq!(Tone::FLASH.apply([0.5; 3]), [1.; 3]);
}

#[test]
fn auras_leave_two_growing_copies() {
    let mut p = wearing(&[(BACK, ANGELIC_AURA)]);
    let copies = echoes(&p, 750);
    assert_eq!(copies.iter().map(|e| e.paint).collect::<Vec<_>>(), [
        Paint::Flat([255, 235, 87]),
        Paint::Flat([255; 3])
    ]);
    close([copies[0].scale, copies[1].scale], [1.05, 1.025]);
    close(copies[0].shift, [0., 0.8]);
    p.state[0] = GHOST;
    assert!(echoes(&p, 750).is_empty());
    p.state[0] = 0;
    p.clothing[SHIRT] = STEALTH_DEVICE;
    assert!(echoes(&p, 750).is_empty());

    let p = wearing(&[(BACK, UV_AURA)]);
    let colour = |ms| echoes(&p, ms)[0].paint;
    let uv = |colour| Paint::Toned(colour, Tone { saturation: 10., brightness: 1., contrast: 1. });
    assert_eq!(colour(0), uv([255, 0, 255, 255]));
    assert_eq!(colour(1500), uv([255, 0, 0, 255]));
    assert_eq!(colour(3000), uv([0, 255, 255, 255]));
    assert_eq!(colour(4500), colour(0));
}

#[test]
fn some_avatars_shake() {
    let mut chair = wearing(&[]);
    sit(&mut chair, URANIUM_CHAIR, false);
    for p in [wearing(&[(SHIRT, CHAOS_CORRUPTION)]), chair] {
        let shifts: Vec<_> = (0..50).map(|i| echoes(&p, i * 16)[0].shift).collect();
        assert!(shifts.iter().flatten().all(|v| v.abs() <= 3.));
        assert!(shifts.iter().any(|s| s[0] > 1.) && shifts.iter().any(|s| s[0] < -1.));
    }
    assert!(echoes(&wearing(&[]), 0).is_empty());
}

/// A canvas of one grey, a camera on the player, and a square drawn as the player.
fn canvas() -> (Canvas, Camera) {
    let mut c = Canvas::new(64, 64);
    c.fill([100, 100, 100, 255]);
    (c, Camera { origin: [968., 453.], zoom: 1. })
}
fn square(c: &mut Canvas, camera: &Camera, colour: [u8; 4]) {
    let [x, y] = camera.project([1000., 485.]);
    c.rect(Rect { x, y, w: 4., h: 4. }, colour);
}
fn pixel(c: &Canvas, x: usize, y: usize) -> [u8; 3] {
    let i = (y * 64 + x) * 4;
    [c.pixels[i], c.pixels[i + 1], c.pixels[i + 2]]
}

#[test]
fn copies_are_painted_over_the_background() {
    let (mut c, camera) = canvas();
    let p = wearing(&[(BACK, ANGELIC_AURA)]);
    let mut drawn = 0;
    // The silhouette lies 4 px left of and below the avatar, and the copy exactly behind it.
    draw_echoes(&mut c, &camera, &p, 0, |c, camera, scale, silhouette| {
        assert!(silhouette == Coat::Black && scale == 1.);
        drawn += 1;
        if drawn == 1 {
            let [x, y] = camera.project([996., 489.]);
            c.rect(Rect { x, y, w: 4., h: 4. }, [0, 0, 0, 255]);
        }
    });
    assert_eq!(drawn, 2);
    assert_eq!(pixel(&c, 33, 33), [255, 235, 87]);
    assert_eq!(pixel(&c, 20, 20), [100; 3]);
}

#[test]
fn a_flash_changes_the_avatar_and_nothing_else() {
    let (mut c, camera) = canvas();
    let p = wearing(&[]);
    let mut shades = Shades::default();
    draw_flashing(&mut c, &camera, &p, shades.tone(), |c| square(c, &camera, [50, 50, 50, 255]));
    assert_eq!(pixel(&c, 33, 33), [50; 3]);
    shades.tone = Tone::FLASH;
    draw_flashing(&mut c, &camera, &p, shades.tone(), |c| square(c, &camera, [50, 50, 50, 255]));
    // 50 * 4 - 0.75 * 255
    assert_eq!(pixel(&c, 33, 33), [9; 3]);
    assert_eq!(pixel(&c, 20, 20), [100; 3]);
}

#[test]
fn a_ring_of_water_wobbles() {
    assert_eq!(ring(&wearing(&[]), 0), None);
    let p = wearing(&[(HAND, RING_OF_WATER)]);
    assert_eq!(ring(&p, 0), Some([1.5; 2]));
    assert!((ring(&p, 250).unwrap()[0] - 1.6).abs() < 0.001);
}

#[test]
fn a_tinted_copy_is_see_through_and_darkened() {
    let (mut c, camera) = canvas();
    let p = wearing(&[]);
    draw_tinted(&mut c, &camera, &p, [255, 0, 0, 128], |c, camera, _, coat| {
        assert_eq!(coat, Coat::Bare);
        square(c, camera, [200, 200, 200, 255]);
    });
    // Half of 200 red over half of grey 100.
    assert_eq!(pixel(&c, 33, 33), [150, 50, 50]);
    assert_eq!(pixel(&c, 20, 20), [100; 3]);
}
