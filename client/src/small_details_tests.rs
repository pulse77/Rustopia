// SPDX-License-Identifier: MIT
use super::*;
use crate::avatar_animation::AnimationState;

/// Somebody with the feet at (1000, 500), facing right.
fn wearing(items: &[(usize, u16)]) -> Player {
    let mut p = crate::avatar::tests::scene().2;
    (p.size, p.position, p.facing_left) = ([20., 30.], [990., 470.], false);
    p.clothing = [0; 9];
    for &(slot, id) in items {
        p.clothing[slot] = id;
    }
    (p.state, p.invisible, p.net_id) = ([0; 2], false, 7);
    p.pose.state = AnimationState::Idle;
    p
}
fn emote(p: &mut Player, emote: Emote, timer: f32) {
    p.pose.state = AnimationState::Emote(emote);
    p.pose.timer = timer;
}
fn particle(kind: i32) -> Particle {
    let mut particles = crate::particles::Particles::default();
    assert!(particles.add(1, [100., 50.], Add::default()));
    let mut p = particles.iter().next().unwrap().clone();
    (p.kind, p.value) = (kind, 5.);
    p
}
fn item(effect: u8, action: u8) -> ItemInfo {
    let mut item = crate::avatar::tests::scene().1.records[1].clone();
    (item.visual_effect, item.action) = (effect, action);
    item
}

#[test]
fn only_a_solid_legendbot_makes_sounds_when_building() {
    assert_eq!(build_sound(&wearing(&[(SHIRT, LEGENDBOT)])), Some("audio/lb_sfx2.wav"));
    assert_eq!(build_sound(&wearing(&[])), None);
    let mut ghost = wearing(&[(SHIRT, LEGENDBOT)]);
    ghost.state[0] = GHOST;
    assert_eq!(build_sound(&ghost), None);
}

#[test]
fn missiles_start_once_with_each_facepalm_or_head_shake() {
    let mut p = wearing(&[(SHIRT, LEGENDBOT)]);
    let mut launch = Launch::default();
    let mut count = 0;
    let mut step = |p: &Player| {
        let sound = launch.update(p, |_, _, _| count += 1);
        (sound.is_some(), std::mem::take(&mut count))
    };
    assert_eq!(step(&p), (false, 0));
    emote(&mut p, Emote::Facepalm, 0.016);
    assert_eq!(step(&p), (true, 4));
    emote(&mut p, Emote::Facepalm, 0.032);
    assert_eq!(step(&p), (false, 0));
    // Started again before the end.
    emote(&mut p, Emote::Facepalm, 0.016);
    assert_eq!(step(&p), (true, 4));
    emote(&mut p, Emote::Smh, 0.05);
    assert_eq!(step(&p), (true, 4));
    emote(&mut p, Emote::Wave, 0.);
    assert_eq!(step(&p), (false, 0));
    // The sound stays when the particles are hidden.
    p.invisible = true;
    emote(&mut p, Emote::Smh, 0.);
    assert_eq!(step(&p), (true, 0));
    p.invisible = false;
    p.clothing[SHIRT] = 0;
    emote(&mut p, Emote::Facepalm, 0.);
    assert_eq!(step(&p), (false, 0));
}

#[test]
fn both_missiles_fly_to_one_point_above_the_back() {
    let mut p = wearing(&[(SHIRT, LEGENDBOT)]);
    // Legendbot moves its particles 11 px ahead and 26 px up.
    let [a, smoke, b, _] = missiles(&p);
    assert_eq!((a.0, a.1), (0x54, [1001., 444.]));
    assert_eq!((a.2.angle, a.2.value), (1019., 454.));
    assert_eq!((smoke.0, smoke.1, smoke.2.value), (0x55, a.1, 1.));
    assert_eq!((b.0, b.1, b.2), (0x54, [1027., 444.], a.2));
    p.facing_left = true;
    let [a, _, b, _] = missiles(&p);
    assert_eq!(a.2.angle, 1003.);
    assert_eq!([a.1[0], b.1[0]], [1021., 995.]);
}

#[test]
fn a_jump_with_the_cape_of_shadows_leaves_a_copy() {
    let mut p = wearing(&[(BACK, CAPE_OF_SHADOWS)]);
    let (kind, at, add) = jumped(&p).unwrap();
    assert_eq!((kind, at, add.hit), (SHADOW_COPY, [990., 470.], 7));
    p.invisible = true;
    assert_eq!(jumped(&p), None);
    assert_eq!(jumped(&wearing(&[])), None);
}

#[test]
fn a_shadow_copy_grows_stays_and_shrinks() {
    let mut rand = Rand::seeded(1);
    let mut p = particle(SHADOW_COPY);
    assert!(init(&mut p, &mut rand));
    assert_eq!((p.life, p.value), (3., 0.));
    assert!(p.vel.iter().all(|v| v.abs() <= 10.));
    let mut sizes = Vec::new();
    loop {
        p.life -= 0.05;
        if !update(&mut p, 0.05, &mut rand).unwrap() {
            break;
        }
        sizes.push(p.value);
        assert!(sizes.len() < 100);
    }
    assert!((sizes[0] - 0.1).abs() < 0.001);
    assert_eq!(sizes[20], 1.);
    assert!(*sizes.last().unwrap() < 0.2);
    // It is gone when its three seconds are over.
    assert!((55..=60).contains(&sizes.len()), "{}", sizes.len());
    let mut other = particle(1);
    assert!(!init(&mut other, &mut rand));
    assert_eq!(update(&mut other, 0.05, &mut rand), None);
}

#[test]
fn a_shadow_is_half_as_dark_as_the_skin_is_opaque() {
    assert_eq!(darkness(0x8295_c3ff), 127);
    assert_eq!(darkness(0x8295_c301), 0);
}

#[test]
fn darkening_mixes_overlapping_parts_once() {
    let mut c = Canvas::new(8, 8);
    c.pixels.fill(200);
    let camera = Camera { origin: [0., 0.], zoom: 1. };
    darken(&mut c, &camera, [4., 20.], 127, |c| {
        c.pixels[..4].copy_from_slice(&[0, 0, 0, 255]);
    });
    assert_eq!(c.pixels[0], 100);
    assert_eq!(c.pixels[4], 200);
}

#[test]
fn a_portrait_keeps_the_role_of_its_player() {
    let portrait = |hat: u16, hair: u16, state: bool, role: u32| {
        let mut bytes = vec![1, 0, b'x'];
        bytes.extend([0; 16]);
        for id in [0, hat, hair] {
            bytes.extend(u16::to_le_bytes(id));
        }
        if state {
            bytes.extend([9; 8]);
        }
        bytes.extend(role.to_le_bytes());
        if hat == 12958 {
            bytes.extend([2, 0, b'h', b'i']);
        }
        let mut clothes = [0; 9];
        (clothes[0], clothes[7]) = (hat, hair);
        portrait_role(&TileExtra::Known { kind: 48, bytes }, &clothes)
    };
    assert_eq!(portrait(41, 0, false, 3), Some(3));
    assert_eq!(portrait(12958, 0, false, 2), Some(2));
    assert_eq!(portrait(12958, 5712, true, 1), Some(1));
    assert_eq!(portrait(0, 10044, true, 5), Some(5));
    assert_eq!(portrait_role(&TileExtra::Known { kind: 48, bytes: vec![1] }, &[0; 9]), None);
    let mut p = wearing(&[]);
    assert_eq!(portrait_head(&p), None);
    p.styles.role_skin = Some(2);
    assert_eq!(portrait_head(&p), Some(("game/player_head_sleep.rttex", [1, 0])));
    // Six stands for no role.
    p.styles.role_skin = Some(6);
    assert_eq!(portrait_head(&p), None);
}

#[test]
fn special_items_have_their_own_layers() {
    let mut seed = item(0, 19);
    (seed.seed_color, seed.seed_overlay_color) = (0x3020_10ff, 0x6050_40ff);
    let clock = Some(Duration::ZERO);
    let of = |effect| layers(&item(effect, 20), Some(&seed), clock);
    let (base, top) = ([0x10, 0x20, 0x30, 255], [0x40, 0x50, 0x60, 255]);
    for effect in [20, 22, 27, 39] {
        assert_eq!(of(effect).unwrap(), [Layer { cell: [0, 0], tint: base }, Layer { cell: [1, 0], tint: top }]);
    }
    assert_eq!(of(38).unwrap()[1].tint, WHITE);
    assert_eq!(of(36).unwrap(), [Layer { cell: [0, 0], tint: top }]);
    assert_eq!(of(26).unwrap()[0].cell, [0, 1]);
    assert_eq!(of(25).unwrap()[0].tint, [255, 0, 0, 255]);
    assert_eq!(layers(&item(25, 20), Some(&seed), None), None);
    for effect in [0, 6, 21, 30] {
        assert_eq!(of(effect), None);
    }
}

#[test]
fn a_two_coloured_item_is_drawn_from_two_cells() {
    let mut db = crate::avatar::tests::scene().1;
    let mut seed = item(0, 19);
    seed.id = 2;
    (seed.seed_color, seed.seed_overlay_color) = (0x0000_ffff, 0x00ff_00ff);
    db.records.push(seed);
    let mut shirt = item(20, 20);
    (shirt.id, shirt.texture, shirt.texture_type) = (1, "shirt.rttex".into(), 1);
    (shirt.texture_x, shirt.texture_y, shirt.clothing_type) = (0, 0, 1);
    // The left cell is white in its upper half, the right one in its lower half; rows are stored
    // from the bottom up.
    let mut rgba = Vec::new();
    for y in 0..32 {
        for x in 0..64 {
            rgba.extend([if (x < 32) == (y >= 16) { 255 } else { 0 }; 4]);
        }
    }
    let sheet = TextureData { key: Default::default(), width: 64, height: 32, original_width: 64, original_height: 32, rgba };
    let textures = HashMap::from([("game/shirt.rttex".to_owned(), sheet)]);
    let r = Rect { x: 0., y: 0., w: 32., h: 32. };
    let draw = |item: &ItemInfo, colour, shadow| {
        let mut c = Canvas::new(32, 32);
        c.fill([255; 4]);
        let drawn = draw_item(&mut c, &textures, &db, item, r, colour, None, shadow);
        let at = |y: usize| c.pixels[(y * 32 + 16) * 4..][..3].to_vec();
        (drawn, at(4), at(28))
    };
    assert_eq!(draw(&shirt, WHITE, false), (true, vec![255, 0, 0], vec![0, 255, 0]));
    // A shadow is only the first layer.
    let (drawn, upper, lower) = draw(&shirt, [0, 0, 0, 255], true);
    assert_eq!((drawn, upper, lower), (true, vec![0; 3], vec![255; 3]));
    shirt.visual_effect = 0;
    assert!(!draw(&shirt, WHITE, false).0);
}

#[test]
fn fish_show_their_weight() {
    let mut fish = item(0, 64);
    fish.id = 3000;
    assert_eq!(count_text(&fish, 14), ("14lb".into(), false, 3.));
    assert_eq!(count_text(&fish, 15), ("15lb".into(), true, 3.));
    assert_eq!(count_text(&item(0, 17), 15), ("15".into(), false, 0.));
    assert!(boxless(&item(0, 129)) && !boxless(&fish));
}

#[test]
fn icons_take_the_rainbow_and_the_skin_colour() {
    let mut item = crate::avatar::tests::scene().1.records[1].clone();
    let state = |seconds| IconState { clock: Duration::from_secs(seconds), skin: 0xb48a_78ff };
    item.visual_effect = 0;
    assert_eq!(state(3).tint(&item), WHITE);
    item.visual_effect = 14;
    assert_eq!(state(3).tint(&item), crate::avatar_render::color(0xb48a_78ff));
    (item.visual_effect, item.action) = (25, 17);
    assert_eq!([0, 6].map(|s| state(s).tint(&item)), [[255, 0, 0, 255], [0, 255, 0, 255]]);
}

#[test]
fn guild_items_are_drawn_in_layers() {
    let mut seed = item(0, 19);
    (seed.seed_color, seed.seed_overlay_color) = (0x1122_33ff, 0x4455_66ff);
    let (cloth, print) = (item_color(seed.seed_color), item_color(seed.seed_overlay_color));
    let mut flag = item(0, 17);
    (flag.id, flag.texture_x, flag.texture_y) = (5838, 0, 1);
    flag.name = b"Guild Flag - Tatters (Harlequin)".to_vec();
    let of = |item: &ItemInfo, icon| {
        let layers = guild_layers(item, Some(&seed), 16, icon)?;
        Some(layers.iter().map(|l| (l.cell, l.tint)).collect::<Vec<_>>())
    };
    let pole = [([8, 12], WHITE), ([15, 15], WHITE)];
    let cells = |c, p| [([0, 1], c), ([1, 1], c), ([6, 1], p), ([7, 1], p)];
    assert_eq!(of(&flag, true).unwrap(), [&pole[..], &cells(cloth, print)].concat());
    assert_eq!(of(&flag, false).unwrap(), [&pole[..], &cells(WHITE, WHITE)].concat());
    flag.name = b"Guild Flag - Tatters".to_vec();
    assert_eq!(of(&flag, false).unwrap()[4].0, [2, 1]);
    (flag.id, flag.texture_y) = (5822, 11);
    assert_eq!(of(&flag, false).unwrap().iter().map(|l| l.0).collect::<Vec<_>>(), [[12, 11], [13, 11], [14, 11], [15, 11]]);
    (flag.id, flag.texture_x, flag.texture_y) = (5832, 4, 12);
    assert_eq!(of(&flag, false).unwrap(), [([8, 12], WHITE)]);
    assert_eq!(of(&flag, true), None);
    flag.id = 5839;
    assert_eq!(of(&flag, false), None);
}
