use super::*;

const AT: [f32; 2] = [100., 200.];
fn run(p: &mut Particles, seconds: f32, player: Option<[f32; 2]>) {
    let look = |id: i32| player.filter(|_| id == 7).map(|c| (c, false));
    let hold = |id: i32| look(id).map(|(spot, _)| Hold { spot, string: [spot[0], spot[1] + 8.], item: 0x10b6 });
    for _ in 0..(seconds * 60.) as usize {
        p.tick(1. / 60., &Scene { player: &look, hold: &hold, camera: [512., 384.] });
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

/// The kinds that leave no picture on their first frame: they wait or grow from nothing.
fn cells(kind: i32) -> Vec<[u32; 2]> {
    let mut p = Particles::default();
    p.add(kind, AT, Add { angle: 30., value: 64., value2: 0., hit: 7 });
    let first = p.iter().next().unwrap().clone();
    p.look(&first, &crate::hazards::tests::database(5667)).map(|l| l.cell).into_iter().collect()
}

#[test]
fn weapon_shots_have_their_pictures_and_splashes() {
    for (kind, cell) in [(0xf, [5, 1]), (0xaa, [11, 9]), (0x91, [13, 7]), (0xd1, [4, 11]), (0x9e, [5, 9]), (0x54, [15, 4])] {
        assert_eq!(cells(kind), [cell], "{kind:#x}");
    }
    for (kind, splash) in [(0x122, 0x123), (0x104, 0x105), (0x12b, 0x12c)] {
        let mut p = Particles::default();
        p.add(kind, AT, Add { angle: 0., value: 64., ..Add::default() });
        run(&mut p, 0.27, None);
        assert_eq!(kinds(&p), [splash]);
        assert!((p.iter().next().unwrap().pos[0] - 164.).abs() < 6., "arrives in a quarter of a second");
        assert_eq!(p.sounds[0].0, "audio/splat.wav");
    }
}

#[test]
fn a_yoyo_comes_back_and_a_whip_follows_the_hand() {
    let mut p = Particles::default();
    p.add(0xcf, AT, Add { angle: 0., value: 64., value2: 0., hit: 7 });
    run(&mut p, 0.12, Some([100., 200.]));
    assert!(p.iter().next().unwrap().pos[0] > 150.);
    run(&mut p, 0.12, Some([100., 200.]));
    assert!(p.iter().next().is_none_or(|p| p.pos[0] < 125.));
    let mut p = Particles::default();
    p.add(0xe2, AT, Add { angle: 0., value: 64., value2: 0., hit: 7 });
    run(&mut p, 0.1, Some([10., 20.]));
    assert_eq!(p.iter().next().unwrap().pos, [10., 22.]);
    run(&mut p, 0.1, None);
    assert!(kinds(&p).is_empty(), "gone with its owner");
}

#[test]
fn a_missile_climbs_turns_and_explodes_on_its_target() {
    let mut p = Particles::default();
    p.add(0x54, AT, Add { angle: 300., value: 260., ..Add::default() });
    run(&mut p, 0.05, None);
    assert!(p.iter().find(|p| p.kind == 0x54).unwrap().pos[1] < AT[1]);
    run(&mut p, 0.35, None);
    assert!(p.sounds.iter().any(|(name, at)| *name == "audio/boom.wav" && *at == [300., 260.]));
    assert!(kinds(&p).contains(&0x56) && kinds(&p).contains(&0x55));
}
