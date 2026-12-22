use super::*;

const AT: [f32; 2] = [336., 176.];
fn wearing(slot: usize, id: u16) -> Hitter {
    let mut looks = [0; 9];
    looks[slot] = id;
    Hitter { looks, punch_type: 0, size: [20., 30.] }
}
fn dirt() -> Struck {
    Struck { foreground: 2, background: 14, at: AT, ..Struck::default() }
}
fn pinata(id: u16) -> Struck {
    Struck { foreground: id, pinata: true, ..dirt() }
}
fn hit(by: Hitter, tile: Struck) -> Vec<Spawn> {
    damaged(&by, &tile, &mut Rand::seeded(3))
}
fn broke(by: Hitter, tile: Struck) -> Vec<Spawn> {
    destroyed(&by, &tile, &mut Rand::seeded(3)).0
}
fn kinds(all: &[Spawn]) -> Vec<i32> {
    all.iter().map(|s| s.kind).collect()
}
fn player() -> Player {
    crate::avatar::tests::scene().2
}
fn run(bits: &mut Bits, seconds: f32) {
    for _ in 0..(seconds * 60.).round() as usize {
        bits.tick(1. / 60., 1024.);
    }
}

#[test]
fn ordinary_and_unknown_items_only_make_smoke() {
    for id in [0, 18, 65535] {
        for slot in 0..9 {
            assert_eq!(hit(wearing(slot, id), dirt()), [still(SMOKE, AT, 2.)]);
            assert_eq!(broke(wearing(slot, id), dirt()), [still(SMOKE, AT, 2.)]);
        }
    }
    assert!(broke(wearing(HAND, 1874), Struck { at: AT, ..Struck::default() }).is_empty());
}

#[test]
fn worn_items_replace_the_smoke_of_a_hit() {
    assert_eq!(hit(wearing(HAND, 7912), dirt()), [still(SPIN, AT, 2.)]);
    for (id, value) in [(8816, 0.), (8822, 1.), (8820, 2.), (8818, 3.)] {
        let all = hit(wearing(FACE, id), dirt());
        assert_eq!(all.len(), 10);
        assert!(all.iter().all(|s| s.kind == GLOW && s.add.value == value));
        assert!(all.iter().all(|s| (s.at[0] - AT[0]).hypot(s.at[1] - AT[1]) <= 10.01));
    }
    // The rose needs its own punch.
    let mut rose = wearing(HAND, 9340);
    assert_eq!(kinds(&hit(rose, dirt())), [SMOKE]);
    rose.punch_type = 111;
    assert_eq!(hit(rose, dirt()), [still(ROSE, AT, 1.5)]);
}

#[test]
fn some_hits_show_nothing() {
    assert!(hit(wearing(HAND, 11006), dirt()).is_empty());
    assert!(hit(wearing(HAND, 9058), dirt()).is_empty());
    assert!(hit(Hitter { punch_type: 170, ..Hitter::default() }, dirt()).is_empty());
    for (id, silent) in [(6398, 0), (10682, 0x40)] {
        for flags in [0, 0x40] {
            let tile = Struck { foreground: id, flags, ..dirt() };
            assert_eq!(hit(Hitter::default(), tile).is_empty(), flags == silent, "{id} {flags}");
        }
    }
}

#[test]
fn pinatas_have_their_own_pieces() {
    let by = Hitter::default();
    let all = hit(by, pinata(836));
    assert_eq!(kinds(&all), [SPARK; 3]);
    assert!(all.iter().all(|s| (-2. ..=0.).contains(&s.add.value)));
    assert_eq!(kinds(&hit(by, pinata(10826))), [STREAMER; 4]);
    assert_eq!(kinds(&hit(by, pinata(9000))), [CONFETTI; 4]);
    assert_eq!(kinds(&hit(wearing(HAND, 9058), pinata(9000))), [CONFETTI; 4]);
    for (id, kind) in [(10826, STREAMER), (836, CONFETTI)] {
        // No shrapnel from a pinata.
        let all = broke(wearing(HAND, 1874), pinata(id));
        assert_eq!((all.len(), all[0].kind), (33, SMOKE));
        assert!(all[1..].iter().all(|s| s.kind == kind));
    }
}

#[test]
fn worn_items_change_a_broken_tile() {
    for (id, kind) in [(8816, 0x13e), (8822, 0x13f), (8820, 0x140), (8818, 0x141)] {
        assert_eq!(kinds(&broke(wearing(FACE, id), dirt())), [kind; 15]);
    }
    assert_eq!(kinds(&broke(wearing(SHOES, 7950), dirt())), [FRUIT; 8]);
    assert_eq!(kinds(&broke(wearing(HAT, 8372), dirt())), [SWEET; 8]);
    let shell = broke(wearing(CHEST, 9254), dirt());
    assert!(shell.len() == 1 && (0x162..=0x165).contains(&shell[0].kind));
    let debris = kinds(&broke(wearing(HAND, 6312), dirt()));
    assert_eq!((&debris[..16], debris[16]), (&[DEBRIS; 16][..], FLASH));
    assert_eq!(broke(wearing(HAND, 7912), dirt()), [still(SPIN, AT, 2.)]);
}

#[test]
fn shrapnel_shows_the_broken_item() {
    for (slot, id) in [(HAND, 1874), (HAND, 9082), (BACK, 8366)] {
        assert_eq!(broke(wearing(slot, id), dirt()), [still(SMOKE, AT, 2.), still(SHRAPNEL, AT, 2.)]);
        let wall = Struck { foreground: 0, ..dirt() };
        assert_eq!(broke(wearing(slot, id), wall)[1], still(SHRAPNEL, AT, 14.));
    }
}

#[test]
fn the_scythe_has_no_smoke_and_the_hammer_thunders() {
    let mut rand = Rand::seeded(3);
    let (all, sound) = destroyed(&wearing(HAND, 10498), &dirt(), &mut rand);
    assert_eq!((all, sound), (vec![still(SHRAPNEL, AT, 1358.)], None));
    assert_eq!(destroyed(&wearing(HAND, 7650), &dirt(), &mut rand).1, Some("audio/thunderclap.wav"));
}

#[test]
fn the_servers_weapon_sound_wins_and_waits_its_turn() {
    let mut p = player();
    p.extra.weapon_sfx = Default::default();
    assert_eq!(weapon_sound(&mut p, "audio/a.wav".into(), 1000).as_deref(), Some("audio/a.wav"));
    assert_eq!(weapon_sound(&mut p, "audio/a.wav".into(), 1150), None);
    p.extra.weapon_sfx[0] = "audio/own.wav".into();
    assert_eq!(weapon_sound(&mut p, "audio/a.wav".into(), 1151).as_deref(), Some("audio/own.wav"));
    p.extra.weapon_sfx[0].clear();
    assert_eq!(weapon_sound(&mut p, "".into(), 2000), None);
}

#[test]
fn hit_sounds_fade_with_distance() {
    let volume = |x: f32| crate::sound::positioned_volume([0.; 2], [1024., 768.], [512. + x, 384.]);
    assert_eq!(volume(0.), 1.);
    assert!((volume(352.) - 0.5).abs() < 0.001);
    assert_eq!(volume(352.), volume(-352.));
    assert!(volume(800.) <= 0.);
}

#[test]
fn only_the_cactus_changes_the_face() {
    let mut p = player();
    for (id, face) in [(0, None), (10800, Some(22)), (10578, None), (-1, None)] {
        p.extra.hit_effect_item = id;
        assert_eq!(stung_face(&p), face);
    }
}

#[test]
fn only_a_paint_marker_punches_for_paint() {
    let mut p = player();
    p.pose.interaction = None;
    p.extra.punch_type = 0;
    paint_punch(&mut p, 205, 100);
    assert!(p.pose.interaction.is_none());
    p.extra.punch_type = 115;
    paint_punch(&mut p, 205, 0);
    assert!(p.pose.interaction.is_none());
    paint_punch(&mut p, 205, 100);
    assert!(p.pose.interaction.is_some());
}

#[test]
fn other_kinds_and_broken_numbers_are_refused() {
    let mut bits = Bits::default();
    for kind in [-1, 0, SMOKE, CONFETTI, SHRAPNEL, 0x161, 0x166, 0x168, 9999] {
        assert!(!bits.spawn(still(kind, AT, 1.)), "{kind:#x}");
    }
    bits.spawn(still(SPIN, [f32::NAN, 0.], 1.));
    assert!(bits.list.is_empty());
    for _ in 0..MOST + 9 {
        bits.spawn(still(SPIN, AT, 1.));
    }
    assert_eq!(bits.list.len(), MOST);
}

#[test]
fn particles_end_on_time() {
    for (kind, value, there, gone) in [
        (SPIN, 2., 0.4, 0.6),
        (GLOW, 0., 0.4, 0.6),
        (RISING, 1., 1.1, 1.3),
        (STREAMER, 0., 1.9, 2.1),
        (ROSE, 1.5, 0.9, 1.1),
    ] {
        let mut bits = Bits::default();
        assert!(bits.spawn(still(kind, AT, value)));
        run(&mut bits, there);
        assert!(!bits.list.is_empty(), "{kind:#x}");
        run(&mut bits, gone - there);
        assert!(bits.list.is_empty(), "{kind:#x}");
    }
}

#[test]
fn a_shell_bursts_into_its_colour() {
    for (kind, mixed) in [(0x162, false), (0x164, false), (0x165, true)] {
        let mut bits = Bits::default();
        bits.spawn(still(kind, AT, 0.));
        bits.tick(1. / 60., 1024.);
        assert_eq!(bits.take_sounds(), [("audio/launch.wav", AT), ("audio/fire_pop.wav", AT)]);
        assert_eq!(bits.list.len(), 48);
        assert!(
            bits.list
                .iter()
                .all(|p| p.kind == SHELL_SPARK && if mixed { p.frame < 3 } else { p.frame == kind - SHELL })
        );
        run(&mut bits, 2.1);
        assert!(bits.list.is_empty());
    }
}

#[test]
fn thrown_fruit_leaves_a_trail() {
    let mut bits = Bits::default();
    bits.spawn(still(FRUIT, AT, 6994.));
    run(&mut bits, 1.);
    let trail = bits.take_children();
    assert_eq!(kinds(&trail), [TRAIL; 6]);
    assert!(bits.take_children().is_empty());
}

#[test]
fn pictures_come_from_loaded_sheets() {
    let mut rand = Rand::seeded(5);
    let mut bits = Bits::default();
    for (kind, sheet, row) in [
        (FRUIT, SHEET2, 12),
        (SWEET, SHEET2, 15),
        (SPIN, SHEET2, 13),
        (0x141, SHEET4, 3),
        (GLOW, SHEET4, 3),
        (SHELL, SHEET4, 9),
        (PETAL, SHEET4, 10),
        (STREAMER, SHEET7, 8),
    ] {
        let p = bits.start(still(kind, AT, 1.));
        let look = Bits::look(&p, &mut rand);
        assert_eq!((look.sheet, look.cell[1]), (sheet, row), "{kind:#x}");
        assert!(ASSETS.contains(&look.sheet) && (0..16).contains(&look.cell[0]));
    }
}
