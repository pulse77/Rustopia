use super::*;

const AT: [f32; 2] = [100., 200.];
fn run(p: &mut Particles, seconds: f32, player: Option<[f32; 2]>) {
    let look = |id: i32| player.filter(|_| id == 7).map(|c| (c, false));
    let hold = |id: i32| look(id).map(|(spot, _)| Hold { spot, string: [spot[0], spot[1] + 8.], item: 0x10b6 });
    for _ in 0..(seconds * 60.) as usize {
        // A wall at x = 1000; nobody is drawn away from where it stands but player 7, by [3, -2].
        let offset = |id: i32| if id == 7 { [3., -2.] } else { [0.; 2] };
        let solid = |at: [f32; 2]| at[0] >= 1000.;
        let scene = Scene { player: &look, hold: &hold, offset: &offset, solid: &solid, ..QUIET };
        p.tick(1. / 60., &scene);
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
    assert_eq!((mark.pos, mark.value, mark.value2), ([14., 20.], 1., 1.));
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

#[test]
fn notes_play_the_pitch_of_their_row() {
    let mut p = Particles::default();
    // Row 6 is 13; the value moves it down. A drum has seven sounds.
    for (kind, value, file) in [
        (0x4a, 0., "piano_13"),
        (0x4b, 2., "bass_11"),
        (0xe0, -40., "sax_25"),
        (0x107, 40., "lyre_0"),
        (0x184, -1., "electric_guitar_14"),
        (0x4c, 0., "drum_6"),
        (0x4c, 8., "drum_5"),
    ] {
        p.music.clear();
        assert!(p.add(kind, AT, Add { value, ..Add::default() }));
        assert_eq!(p.music, [format!("audio/notes/{file}.wav")]);
    }
    assert!(p.sounds.is_empty());
    let look = p.look(p.iter().next().unwrap(), &crate::hazards::tests::database(5667)).unwrap();
    assert!(matches!(look.cell, [10 | 11, 1]) && look.tint == [0, 0, 0, 255] && look.size == [2.; 2]);
}

#[test]
fn a_paper_airplane_dives_and_falls_at_a_wall() {
    let mut p = Particles::default();
    p.add(0xbf, [900., 200.], Add { angle: 0., value: 80., ..Add::default() });
    assert_eq!(p.sounds, [("audio/mlaunch.wav", [900., 200.])]);
    let first = p.iter().next().unwrap().clone();
    assert_eq!((first.value, first.vel, first.frame), (400., [100., 0.], 0));
    run(&mut p, 0.5, None);
    let flying = p.iter().next().unwrap().clone();
    assert!(flying.angle > 0. && flying.angle < 90. && flying.pos[1] > 200., "{flying:?}");
    run(&mut p, 1., None);
    let hit = p.iter().next().unwrap().clone();
    assert_eq!((hit.frame, p.sounds.len()), (2, 2));
    assert!(hit.vel[0] <= 0.);
    run(&mut p, 4.1, None);
    assert!(kinds(&p).is_empty());
    // Thrown to the left it is drawn upside down, so that its top stays up.
    p.add(0xd0, AT, Add { angle: 180., value: 80., ..Add::default() });
    let look = p.look(p.iter().next().unwrap(), &crate::hazards::tests::database(5667)).unwrap();
    assert!(look.flipped && look.angle == 360. && look.cell[1] == 11);
}

#[test]
fn a_big_firework_whitens_the_sky_once() {
    let mut p = Particles::default();
    p.add(0x25, AT, Add { angle: 270., value: 10., ..Add::default() });
    run(&mut p, 1., None);
    assert!(!p.flash);
    p.add(0x49, AT, Add::default());
    run(&mut p, 1., None);
    assert!(std::mem::take(&mut p.flash));
    run(&mut p, 1., None);
    assert!(!p.flash);
}

#[test]
fn shadow_pets_fade_and_smells_linger() {
    let mut p = Particles::default();
    p.add(0x7f, AT, Add { hit: 7, ..Add::default() });
    p.add(0xdc, AT, Add::default());
    let shadow = p.shadows().next().unwrap();
    assert_eq!(shadow, (7, AT, 1.));
    run(&mut p, 0.4, None);
    let shadow = p.shadows().next().unwrap();
    assert!(shadow.2 < 0.6 && shadow.1 != AT);
    assert_eq!(p.smells.len(), 1);
    run(&mut p, 0.2, None);
    assert_eq!(p.shadows().count(), 0);
    run(&mut p, 3., None);
    assert!(p.smells.is_empty());
}

#[test]
fn the_ghost_machine_sucks_from_higher_than_the_jar() {
    let mut p = Particles::default();
    p.add(0xf0, AT, Add::default());
    let bar = p.iter().next().unwrap().clone();
    assert_eq!((bar.pos, bar.vel, bar.value2), ([100., 56.], [0., 576.], 6.6));
    for _ in 0..50 {
        p.add(0xef, AT, Add::default());
    }
    for dot in p.iter().filter(|p| p.kind == 0xef) {
        let up = AT[1] - dot.pos[1];
        assert!((32. ..=144.).contains(&up) && (dot.pos[0] - AT[0]).abs() <= up * 211.2 / 288. + 0.01);
    }
}

#[test]
fn trumpet_and_bongo_notes_are_silent_and_come_in_two_colours() {
    let db = crate::hazards::tests::database(5667);
    for kind in [0x172, 0x173] {
        let mut p = Particles::default();
        let mut tints = std::collections::BTreeSet::new();
        for _ in 0..40 {
            assert!(p.add(kind, AT, Add::default()));
        }
        for note in p.iter() {
            let look = p.look(note, &db).unwrap();
            assert!(matches!(look.cell, [10 | 11, 1]) && look.size == [2.; 2]);
            tints.insert(look.tint);
        }
        assert_eq!(tints.into_iter().collect::<Vec<_>>(), [[0, 255, 255, 255], [255, 0, 255, 255]]);
        assert!(p.music.is_empty() && p.sounds.is_empty());
    }
}

/// `WorldCamera::RenderWithCameraAnim` takes the column before the row (5.43 `Particle::Render`).
#[test]
fn pictures_are_taken_by_column_and_row() {
    let (_, db, _) = crate::avatar::tests::scene();
    for (kind, cell) in
        [(2, [10, 0]), (0x57, [13, 2]), (0x59, [13, 2]), (0x6d, [1, 6]), (0x6e, [0, 6]), (0x7a, [9, 6]), (0x86, [5, 7]), (0x8b, [10, 7])]
    {
        let mut p = Particles::default();
        assert!(p.add(kind, AT, Add { value: 0.5, ..Add::default() }));
        let one = p.iter().find(|one| one.kind == kind).unwrap();
        assert_eq!(p.look(one, &db).map(|look| look.cell), Some(cell), "{kind:#x}");
    }
}
