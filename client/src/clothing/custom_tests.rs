use super::*;

const FIG: Figure = Figure { center: 100., bottom: 200., tint: [255; 4], shadow: false, ms: 0 };

fn wearing(slot: usize, id: u16) -> (Player, ItemDatabase) {
    let (_, mut db, mut p) = crate::avatar::tests::scene();
    let blank = db.records[0].clone();
    db.records = (0..10).map(|id| crate::items::ItemInfo { id, ..blank.clone() }).collect();
    p.clothing = [0; 9];
    p.clothing[slot] = id;
    (p.grounded, p.facing_left, p.velocity) = (true, false, [0.; 2]);
    (p, db)
}
fn say(p: &mut Player, name: &str, values: &[Variant]) {
    let mut args = vec![Some(Variant::String(name.as_bytes().to_vec()))];
    args.extend(values.iter().cloned().map(Some));
    assert!(p.custom.receive(name.as_bytes(), &args), "{name}");
}
fn u(value: u32) -> Variant {
    Variant::UInt(value)
}
fn t(text: &str) -> Variant {
    Variant::String(text.as_bytes().to_vec())
}
fn draw<'a>(p: &Player, db: &'a ItemDatabase, list: &str, ms: u64) -> Vec<Sprite<'a>> {
    layers(list, p, db, Figure { ms, ..FIG }, &Effects::default())
}
/// Sheet, cell and place from the middle of the feet.
fn seen<'a>(p: &Player, db: &'a ItemDatabase, list: &str, ms: u64) -> Vec<(&'a str, [u32; 2], [f32; 2])> {
    draw(p, db, list, ms).iter().map(|s| (s.asset, s.cell, [s.anchor[0] - 100., s.anchor[1] - 200.])).collect()
}

#[test]
fn numbers_read_like_strtoul() {
    for (text, value) in [
        ("12", 12),
        (" 0x1F", 31),
        ("010", 8),
        ("-1", u32::MAX),
        ("99999999999", u32::MAX),
        ("", 0),
        ("x", 0),
        ("7up", 7),
        ("0x", 0),
    ] {
        assert_eq!(unsigned(text), value, "{text}");
    }
}

#[test]
fn unknown_names_and_missing_values() {
    let mut state = State::default();
    assert!(!state.receive(b"OnPianoWingsUpdate", &[]));
    assert!(!state.receive(b"OnMusicalMaestro", &[]));
    assert_eq!(state, State::default());
    assert!(state.receive(b"OnRiftCape", &[]));
    assert_eq!((state.cape.tint, state.cape.seconds, state.cape.aura), ([0; 2], 0, [None; 2]));
    assert!(state.receive(b"OnBannerBandolier", &[None, Some(t("5")), Some(Variant::Float(1.))]));
    assert_eq!(state.banner, [0, 1f32.to_bits() as i32]);
}

#[test]
fn cape_message() {
    let (mut p, _) = wearing(6, RIFT_CAPE);
    let bits = 1 | 1 << 3 | 1 << 4 | 1 << 7 | 3 << 8 | 1 << 10 | 1 << 12;
    say(&mut p, "OnRiftCape", &[u(bits), u(1), u(2), u(3), u(4), u(20)]);
    let cape = &p.custom.cape;
    assert_eq!((cape.collar, cape.closed, cape.opens), ([true, false], [false, true], [true, false]));
    assert_eq!((cape.aura_on, cape.aura, cape.change), ([false, true], [Some(2), Some(0)], true));
    assert_eq!((cape.tint, cape.collar_tint, cape.seconds), ([1, 2], [3, 4], 20));
}

#[test]
fn cape_opens_while_moving_and_shuts_in_steps() {
    let (mut p, db) = wearing(6, RIFT_CAPE);
    assert_eq!(seen(&p, &db, "RenderBackpack", 400), [(RIFT, [2, 1], [0., -32.])]);
    // Shut, open on move, with a collar and the third aura.
    let bits = 3 | 3 << 2 | 3 << 4 | 3 << 6 | 15 << 8;
    say(&mut p, "OnRiftCape", &[u(bits), u(0xff), u(0xff), u(WHITE), u(WHITE), u(10)]);
    p.velocity = [100., 0.];
    update(&mut p, 1000, 0.016);
    assert_eq!(seen(&p, &db, "RenderBackpack", 1000), [(RIFT, [1, 1], [0., -32.])]);
    assert_eq!(seen(&p, &db, "RenderFrontpack", 1000), [(RIFT, [4, 1], [0., -32.])]);
    p.velocity = [0.; 2];
    update(&mut p, 1200, 0.016);
    let cells = |ms| seen(&p, &db, "RenderBackpack", ms).iter().map(|s| s.1).collect::<Vec<_>>();
    assert_eq!(cells(1100), [[0, 0]]);
    assert_eq!(cells(1200), [[4, 0], [5, 2]]);
    assert_eq!(cells(1400), [[5, 0]]);
    assert!(!hides_front_arm(&p, 1200) && hides_front_arm(&p, 1400));
    let front = draw(&p, &db, "RenderFrontpack", 1400);
    assert_eq!(front.iter().map(|s| s.cell).collect::<Vec<_>>(), [[5, 0], [4, 1]]);
    assert_eq!(front[0].tint, [0, 0, 0, 255]);
    assert_eq!(seen(&p, &db, "RenderBehind", 100), [(LARGE1, [4, 7], [0., -32.])]);
    assert_eq!(seen(&p, &db, "RenderInFront", 100), [(PARTICLES6, [9, 7], [0., -16.])]);
    p.state[0] = 1 << 16;
    assert!(draw(&p, &db, "RenderBackpack", 0).is_empty() && !hides_front_arm(&p, 1400));
}

#[test]
fn cape_changes_its_preset() {
    let (mut p, db) = wearing(6, RIFT_CAPE);
    say(&mut p, "OnRiftCape", &[u(1 << 12), u(WHITE), u(0xff), u(0), u(0), u(1)]);
    update(&mut p, 1000, 1.);
    assert!(draw(&p, &db, "RenderInFront", 1000).is_empty());
    update(&mut p, 1016, 0.016);
    assert_eq!(seen(&p, &db, "RenderInFront", 1016), [(LARGE1, [0, 1], [0., -28.])]);
    update(&mut p, 1516, 0.016);
    assert_eq!(p.custom.cape.turn.preset, 0);
    update(&mut p, 1517, 0.016);
    assert_eq!(p.custom.cape.turn.preset, 1);
    update(&mut p, 1920, 0.016);
    assert_eq!(seen(&p, &db, "RenderInFront", 1920), [(LARGE1, [1, 2], [0., -28.])]);
    update(&mut p, 2017, 0.016);
    assert!(draw(&p, &db, "RenderInFront", 2017).is_empty());
}

#[test]
fn rift_trails_and_stamps_come_from_the_message() {
    let (mut p, _) = wearing(6, RIFT_WINGS);
    assert_eq!((p.custom.wings.trail(), p.custom.wings.stamp()), (Some(0), true));
    // Stamp off; trail on, the third kind.
    say(&mut p, "OnRiftWings", &[u(1 << 6 | 3 << 8), u(1), u(2), u(3), u(4), u(2)]);
    assert_eq!((p.custom.wings.trail(), p.custom.wings.stamp()), (Some(2), false));
    say(&mut p, "OnRiftWings", &[u(1 << 4 | 3 << 8), u(1), u(2), u(3), u(4), u(2)]);
    assert_eq!((p.custom.wings.trail(), p.custom.wings.stamp()), (None, true));
    say(&mut p, "OnRiftCape", &[u(1 << 6 | 2 << 8), u(1), u(2), u(3), u(4), u(2)]);
    assert_eq!(p.custom.cape.aura(), Some(1));
    say(&mut p, "OnRiftCape", &[u(2 << 8), u(1), u(2), u(3), u(4), u(2)]);
    assert_eq!(p.custom.cape.aura(), None);
}

#[test]
fn rift_wings() {
    let (mut p, db) = wearing(6, RIFT_WINGS);
    let list = draw(&p, &db, "RenderBackpack", 200);
    assert_eq!(
        list.iter().map(|s| (s.cell, s.anchor, s.flipped)).collect::<Vec<_>>(),
        [
            ([10, 12], [68., 216.], false),
            ([10, 12], [132., 216.], true),
            ([3, 9], [68., 216.], false),
            ([3, 9], [132., 216.], true),
        ]
    );
    assert_eq!((list[0].tint, list[2].tint), ([0x5d, 0x16, 0xc8, 255], [0xdc, 0x48, 0xff, 255]));
    // Always open with the third wings; the second preset has none.
    say(&mut p, "OnRiftWings", &[u(1 | 3 << 12 | 1 << 16), u(1), u(2), u(3), u(4), u(2)]);
    let wings = &p.custom.wings;
    assert_eq!((wings.open, wings.closed, wings.kind), ([true, false], [false; 2], [Some(2), None]));
    assert_eq!((wings.tint, wings.metal, wings.seconds, wings.change), ([1, 2], [3, 4], 2, true));
    let cells = |p: &Player, ms| seen(p, &db, "RenderBackpack", ms).iter().map(|s| s.1).collect::<Vec<_>>();
    assert_eq!(cells(&p, 0), [[15, 9], [15, 9], [0, 9], [0, 9]]);
    update(&mut p, 5000, 0.016);
    update(&mut p, 7001, 0.016);
    assert_eq!(seen(&p, &db, "RenderInFront", 0), [(LARGE4, [0, 10], [0., -28.])]);
    update(&mut p, 7502, 0.016);
    assert!(cells(&p, 0).is_empty());
    update(&mut p, 7800, 0.016);
    assert_eq!(cells(&p, 0), [[3, 9], [3, 9]]);
    update(&mut p, 8002, 0.016);
    assert!(draw(&p, &db, "RenderInFront", 0).is_empty());
}

#[test]
fn infinity_crown() {
    let (mut p, db) = wearing(0, INFINITY_CROWN);
    let list = draw(&p, &db, "RenderHat", 250);
    let cells: Vec<_> = list.iter().map(|s| (s.asset, s.cell)).collect();
    assert_eq!(
        cells,
        [
            (PARTICLES10, [24, 8]),
            (PARTICLES10, [25, 8]),
            (COSMETICS2, [0, 28]),
            (COSMETICS2, [1, 28]),
            (PARTICLES10, [22, 8]),
            (PARTICLES10, [23, 8]),
        ]
    );
    assert_eq!((list[0].anchor, list[4].tint, list[5].tint[3]), ([100., 184.], [255, 0, 255, 255], 127));
    // No crystal, floating; the second list is too short and changes nothing.
    say(&mut p, "OnInfinityCrown", &[u(1 << 6 | 1 << 8), u(3), t("0xff0000ff,2,3"), t("1,2")]);
    let crown = &p.custom.crown;
    assert_eq!((crown.crystal, crown.floating, crown.seconds), ([false; 2], [true, false], 3));
    assert_eq!(crown.tints, [[0xff0000ff, 2, 3], Crown::default().tints[1]]);
    let list = draw(&p, &db, "RenderHat", 250);
    assert_eq!((list.len(), list[0].anchor, list[0].tint), (4, [100., 182.], [0, 0, 255, 255]));
    let shadow = Figure { tint: [0, 0, 0, 255], shadow: true, ..FIG };
    assert_eq!(layers("RenderHat", &p, &db, shadow, &Effects::default()).len(), 2);
    update(&mut p, 1000, 0.016);
    update(&mut p, 4001, 0.016);
    update(&mut p, 4751, 0.016);
    assert_eq!(p.custom.crown.turn.preset, 0);
    let flash = draw(&p, &db, "RenderInFront", 0);
    assert_eq!((flash[0].asset, flash[0].cell, flash[0].tint), (LARGE7, [15, 2], [0, 0, 0, 255]));
    update(&mut p, 4752, 0.016);
    assert_eq!(p.custom.crown.turn.preset, 1);
    assert_eq!(draw(&p, &db, "RenderInFront", 0)[0].tint, [0, 0, 0, 255]);
}

#[test]
fn infinity_aura_parts() {
    let (mut p, _) = wearing(0, 0);
    p.custom.other = INFINITY_AURA;
    let part = |p: &Player, name| gate(p, INFINITY_AURA, name, false).unwrap();
    assert_eq!(part(&p, "fireParticle1").tint, Some([0x3f, 0xfb, 0xff, 0xff]));
    assert!(part(&p, "windFeetLeftParticle").on && !part(&p, "timeDilation").on && !stops_walk(&p));
    assert_eq!(gate(&p, INFINITY_AURA, "rocksSprite", false), None);
    // As the 5.63 code decodes it: every bit but the changes, and numbers in any base.
    say(&mut p, "OnInfinityAura", &[u(0b01_0101 | 1 << 12), u(0), t("0x11,0x22,0x33"), t("7")]);
    let aura = &p.custom.aura;
    assert_eq!((aura.fire, aura.wind, aura.lightning), ([true, false], [true, false], [true, false]));
    assert_eq!((aura.rocks, aura.spikes, aura.floating), ([false; 2], [false; 2], [true, false]));
    assert_eq!((aura.change, aura.seconds), (false, 1));
    assert_eq!(aura.tints, [[0x11, 0x22, 0x33], Aura::default().tints[1]]);
    assert!(!part(&p, "rocksParticle").on && stops_walk(&p));
    say(&mut p, "OnInfinityAura", &[u(0x7fff), u(1)]);
    update(&mut p, 1000, 0.016);
    update(&mut p, 2001, 0.016);
    assert_eq!(p.custom.aura.turn.preset, 1);
    let flash = part(&p, "timeDilation");
    assert_eq!((flash.on, flash.scale, flash.tint), (true, 0.7, Some([0x96, 0x32, 0x96, 0xff])));
    update(&mut p, 2352, 0.016);
    assert!(!part(&p, "timeDilation").on);
}

#[test]
fn fist_of_infinity_parts() {
    let (mut p, _) = wearing(HAND, INFINITY_FIST);
    let part = |p: &Player, name| gate(p, INFINITY_FIST, name, false).unwrap();
    assert!(part(&p, "ps_punchSlash").on && !part(&p, "s_punchLaser").on);
    assert_eq!(part(&p, "s_gauntletPower").tint, Some(color(0x00ff4eff)));
    say(&mut p, "OnInfinityWeapon", &[u(0), t("0,5"), t("1,2,3"), t("oops"), t("1,0")]);
    let fist = &p.custom.fist;
    assert_eq!((fist.change, fist.seconds, fist.dilation), (false, 1, 5));
    assert_eq!((fist.tints, fist.projectile), ([[1, 2, 3], Fist::default().tints[1]], [LASER, FIRE]));
    assert_eq!((part(&p, "s_punchLaser").on, part(&p, "s_punchLaser").jitter), (true, 4.));
    assert_eq!(part(&p, "s_gauntletBase").tint, Some(color(1)));
    assert_eq!(gate(&p, INFINITY_FIST, "s_gauntletBase", true), None);
    assert_eq!(gate(&p, 2, "s_gauntletBase", false), None);
}

#[test]
fn equinox_scarf() {
    let (mut p, db) = wearing(8, EQUINOX_SCARF);
    say(&mut p, "OnScarfOfSeasons", &[u(2), u(1)]);
    p.facing_left = true;
    let list = seen(&p, &db, "RenderChestItem", 400);
    assert_eq!(list, [(PARTICLES9, [4, 16], [-8., 2.]), (PARTICLES9, [8, 13], [5., 1.])]);
    assert_eq!(list, seen(&p, &db, "RenderChestBackItem", 400));
    say(&mut p, "OnScarfOfSeasons", &[u(9)]);
    assert_eq!(seen(&p, &db, "RenderChestItem", 0)[0].1, [0, 14]);
}

#[test]
fn minokawa_wings() {
    let (mut p, db) = wearing(6, MINOKAWA);
    assert_eq!(seen(&p, &db, "RenderBackpack", 200), [(LARGE7, [7, 4], [-32., 6.]), (LARGE7, [7, 4], [32., 6.]),]);
    // Wings start fully open, which is the last of the four cells used in the air.
    p.grounded = false;
    assert_eq!(seen(&p, &db, "RenderBackpack", 200)[0].1, [12, 4]);
    say(&mut p, "OnMinokawaWings", &[u(1)]);
    assert!(draw(&p, &db, "RenderBackpack", 0).is_empty());
    say(&mut p, "OnMinokawaWings", &[u(2)]);
    assert_eq!(draw(&p, &db, "RenderBackpack", 0).len(), 2);
}

#[test]
fn crown_of_seasons() {
    let (mut p, db) = wearing(0, SEASONS_CROWN);
    say(&mut p, "OnCernuousMask", &[u(3), u(1)]);
    assert_eq!(seen(&p, &db, "RenderHat", 0), [(HAIR5, [4, 0], [0., -16.])]);
    assert_eq!(draw(&p, &db, "RenderHat", 0)[0].tint, [0xff, 0x76, 0xac, 0xe1]);
    assert!(draw(&p, &db, "RenderBehind", 0).is_empty() && draw(&p, &db, "RenderInFront", 0).is_empty());
    p.pose.interact([0.; 2], false);
    update(&mut p, 0, 0.5);
    let head = p.pose.head;
    let hat = draw(&p, &db, "RenderHat", 0);
    assert_eq!((hat[0].cell, hat[1].cell, hat[1].tint[3]), ([5, 0], [6, 0], 127));
    assert_eq!(hat[0].anchor, [100. + head[0] * 0.5, 184. + head[1] * 0.5]);
    assert_eq!(seen(&p, &db, "RenderBehind", 800), [(PHARI, [3, 3], [0., 1.])]);
    let front = draw(&p, &db, "RenderInFront", 200);
    assert_eq!((front[0].cell, front[0].tint), ([5, 2], [0xec, 0x7e, 0x14, 127]));
    // Too large a season: the aura is summer and the particle white.
    say(&mut p, "OnCernuousMask", &[u(1), u(9)]);
    assert_eq!((p.custom.seasons.aura, p.custom.seasons.particle), (2, 9));
    assert_eq!(draw(&p, &db, "RenderHat", 0)[0].tint, [255; 4]);
}

#[test]
fn eq_aura_wakes_up_with_music() {
    let (mut p, db) = wearing(0, 0);
    p.custom.other = EQ_AURA;
    assert_eq!(seen(&p, &db, "RenderBehind", 300), [(LARGE7, [0, 4], [0., -16.])]);
    assert_eq!(seen(&p, &db, "RenderInFront", 300), [(COSMETICS2, [28, 24], [0., 0.])]);
    say(&mut p, "OnEqAura", &[u(1866)]);
    assert_eq!(seen(&p, &db, "RenderBehind", 300)[0].1, [4, 4]);
    assert_eq!(seen(&p, &db, "RenderInFront", 300)[0].1, [29, 24]);
    say(&mut p, "OnEqAura", &[Variant::Int(-1)]);
    p.pose.act(b"/dance");
    assert_eq!(seen(&p, &db, "RenderInFront", 300)[0].1, [29, 24]);
}

#[test]
fn banner_shows_its_item() {
    let (mut p, mut db) = wearing(8, BANDOLIER);
    let plain = [
        (LARGE5, [14, 2], [0., -14.]),
        (BANNERS, [0, 1], [0., -32.]),
        (BANNERS, [1, 1], [0., -32.]),
        (BANNERS, [6, 1], [0., -32.]),
        (BANNERS, [7, 1], [0., -32.]),
    ];
    assert_eq!(seen(&p, &db, "RenderChestBackItem", 0), plain);
    assert_eq!(draw(&p, &db, "RenderChestBackItem", 0)[3].tint, [0x50, 0x50, 0x50, 255]);
    assert!(draw(&p, &db, "RenderChestItem", 0).is_empty() && !replaces(&p, 8));
    let item = &mut db.records[2];
    (item.texture, item.texture_x, item.texture_y) = (b"game/own.rttex".to_vec(), 3, 4);
    item.texture_type = 1;
    let seed = &mut db.records[3];
    (seed.seed_color, seed.seed_overlay_color) = (0x102030ff, 0x405060ff);
    say(&mut p, "OnBannerBandolier", &[u(2), u(3)]);
    let list = draw(&p, &db, "RenderChestBackItem", 0);
    assert_eq!((list[1].tint, list[3].tint), ([0x30, 0x20, 0x10, 255], [0x60, 0x50, 0x40, 255]));
    assert_eq!((list[3].cell, list[4].cell), ([4, 3], [5, 3]));
    assert_eq!(
        (list[5].asset, list[5].cell, list[5].anchor, list[5].scale),
        ("game/own.rttex", [3, 4], [100., 150.], [0.5; 2])
    );
    say(&mut p, "OnBannerBandolier", &[u(60000), u(99)]);
    let list = draw(&p, &db, "RenderChestBackItem", 0);
    assert_eq!((list.len(), list[3].cell, list[4].cell), (5, [0, 0], [0, 0]));
}

#[test]
fn dragon_charm() {
    let (mut p, db) = wearing(8, DRAGON_CHARM);
    assert!(draw(&p, &db, "RenderBehind", 0).is_empty() && !replaces(&p, 8));
    say(&mut p, "OnDaylightDragon", &[u(0)]);
    let list = draw(&p, &db, "RenderBehind", 24000);
    // Measured in 5.63 at this tick.
    let cells: Vec<_> = list.iter().map(|s| (s.cell, s.anchor, s.tint[3])).collect();
    assert_eq!(
        cells,
        [
            ([0, 5], [92., 167.], 225),
            ([1, 5], [92., 167.], 14),
            ([0, 7], [90., 168.], 225),
            ([2, 5], [90., 163.5], 225),
        ]
    );
    // Without "now" or a fade a new dragon waits; the same one changes nothing.
    say(&mut p, "OnDaylightDragon", &[u(2)]);
    say(&mut p, "OnDaylightDragon", &[u(0), u(1), u(1), u(9), u(9), u(9)]);
    assert_eq!(p.custom.dragon, Dragon { current: 0, ..Dragon::default() });
    say(&mut p, "OnDaylightDragon", &[u(2), u(0), u(1), u(10), u(4), u(1)]);
    assert_eq!(p.custom.dragon, Dragon { current: 0, next: 2, total: 10., timer: 4. });
    update(&mut p, 0, 1.);
    let list = draw(&p, &db, "RenderBehind", 0);
    // The night has no clouds.
    assert_eq!((list.len(), list[0].tint[3], list[1].tint[3], list[1].cell), (7, 112, 112, [2, 6]));
    update(&mut p, 0, 5.1);
    assert_eq!(p.custom.dragon.current, 2);
    p.pose.interact([0.; 2], false);
    p.extra.punch_type = 175;
    assert_eq!(draw(&p, &db, "RenderBehind", 250)[2].cell, [6, 0]);
    say(&mut p, "OnDaylightDragon", &[u(3), u(1)]);
    assert!(draw(&p, &db, "RenderBehind", 0).is_empty());
}

#[test]
fn every_sheet_is_listed() {
    for id in [
        RIFT_CAPE,
        RIFT_WINGS,
        INFINITY_CROWN,
        EQUINOX_SCARF,
        EQ_AURA,
        MINOKAWA,
        SEASONS_CROWN,
        DRAGON_CHARM,
        BANDOLIER,
    ] {
        assert!(!sheets(id).is_empty(), "{id}");
    }
    assert!(sheets(2).is_empty());
}
