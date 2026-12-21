use super::*;

const AT: [f32; 2] = [100., 200.];
fn run(p: &mut Particles, seconds: f32, player: Option<[f32; 2]>) {
    let look = |id: i32| player.filter(|_| id == 7).map(|c| (c, false));
    for _ in 0..(seconds * 60.) as usize {
        p.tick(1. / 60., &Scene { player: &look, camera: [512., 384.] });
    }
}
fn kinds(p: &Particles) -> Vec<i32> {
    p.iter().map(|p| p.kind).collect()
}

/// Every type the server sends, and what it leaves behind.
#[test]
fn every_known_type_starts_moves_and_ends() {
    let metas = [0x1d, 0x22, 0x24, 0x2c, 0x2e, 0x30, 0x42, 0x43, 0x5a, 0x61, 0x77, 0x7d, 0x88, 0x96, 0x97, 0xa2, 0xa8, 0xcc, 0xd6, 0xd7, 0xdd];
    for &kind in SINGLE.iter().chain(&metas) {
        let mut p = Particles::default();
        // 7 is both a sane speed and the followed player's net ID.
        assert!(p.add(kind, AT, Add { value: 7., ..Add::default() }), "{kind:#x}");
        assert!(p.iter().count() > 0);
        for _ in 0..45 {
            run(&mut p, 1., Some([50., 50.]));
            assert!(p.iter().all(|p| p.pos.iter().chain(&p.vel).all(|v| v.is_finite())), "{kind:#x}");
            assert!(p.iter().count() <= LIMIT);
        }
        assert!(kinds(&p).is_empty(), "{kind:#x} never ends");
    }
    assert!(!Particles::default().add(999, AT, Add::default()));
    assert!(!Particles::default().add(1, [f32::NAN, 0.], Add::default()));
}

#[test]
fn a_firework_climbs_then_bursts_into_forty_eight_sparks() {
    let mut p = Particles::default();
    p.add(0x26, AT, Add { angle: 270., value: 80., ..Add::default() });
    assert_eq!(p.sounds, [("audio/launch.wav", AT)]);
    run(&mut p, 0.9, None);
    let shell = p.iter().next().unwrap().clone();
    assert_eq!((shell.kind, shell.frame), (0x25, 1));
    assert!(shell.pos[1] < AT[1] - 30.);
    run(&mut p, 0.2, None);
    assert_eq!(kinds(&p).iter().filter(|&&k| k == 0x29).count(), 48);
    assert!(p.iter().filter(|p| p.kind == 0x29).all(|p| p.frame == 1));
    assert_eq!(p.sounds[1].0, "audio/fire_pop.wav");
}

#[test]
fn splats_replace_their_own_oldest_from_thirty_on() {
    let mut p = Particles::default();
    for _ in 0..40 {
        p.add(0x2a, AT, Add::default());
    }
    assert_eq!(p.iter().count(), 30);
    // A full pool gives up the lowest priority first.
    for _ in 0..LIMIT {
        p.add(0x14, AT, Add::default());
    }
    assert_eq!(p.iter().count(), LIMIT);
    assert_eq!(kinds(&p).iter().filter(|&&k| k == 0x2a).count(), 0);
}

#[test]
fn a_carved_mark_follows_its_player_and_replaces_the_last_one() {
    let mut p = Particles::default();
    p.add(0x84, AT, Add { value: 7., ..Add::default() });
    p.add(0x94, AT, Add { value: 7., ..Add::default() });
    assert_eq!(kinds(&p), [0x94]);
    run(&mut p, 1., Some([10., 20.]));
    let mark = p.iter().next().unwrap();
    assert_eq!((mark.pos, mark.value, mark.value2), ([11., 22.], 1., 1.));
    run(&mut p, 0.1, None);
    assert!(kinds(&p).is_empty(), "gone with the player");
}

#[test]
fn a_homing_heart_reaches_its_player() {
    let mut p = Particles::default();
    p.add(0xd, AT, Add { value: 7., ..Add::default() });
    run(&mut p, 1.95, Some([300., 40.]));
    let heart = p.iter().next().unwrap();
    assert!((heart.pos[0] - 300.).hypot(heart.pos[1] - 40.) < 12., "{:?}", heart.pos);
}

#[test]
fn packed_colours_have_blue_in_the_high_byte() {
    assert_eq!(unpack(0x11223344), [0x33, 0x22, 0x11]);
}
