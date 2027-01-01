// SPDX-License-Identifier: MIT
//! Regression tests for the 5.43-audit avatar items: CalcColors (5.63 1403fd0c0), the face,
//! hair, hat, chest and frontpack order (5.63 Render 140401f50), NO_ARMS shirts, face
//! colours and alternate sheets, the extra emotes and the held item.
use super::*;
use crate::avatar_animation::{AnimationState, Appearance};

/// A database where items 1..=40 and the special IDs used below have their own sheet.
fn scene() -> (ItemDatabase, Player) {
    let (_, mut db, player) = crate::avatar::tests::scene();
    let template = db.records[1].clone();
    db.records.resize(0x3000, template);
    for (id, record) in db.records.iter_mut().enumerate() {
        record.id = id as u32;
        record.texture = format!("item{id}.rttex").into_bytes();
    }
    (db, player)
}

fn find<'a>(list: &'a [Layer<'a>], asset: &str) -> Option<usize> {
    list.iter().position(|l| l.asset == asset)
}

fn tint_of(list: &[Layer], asset: &str) -> [u8; 4] {
    list[find(list, asset).unwrap()].tint
}

#[test]
fn colour_helpers_match_563_byte_arithmetic() {
    // ColorCombine 140d0e070: white keeps the first colour, else a + b - 255 per byte.
    assert_eq!(combine(0x1234_56ff, 0xffff_ffff), 0x1234_56ff);
    assert_eq!(combine(0x8080_ffff, 0x8080_80ff), 0x0101_80ff);
    // ColorCombineMix 140d0e170: a + (b - a)·f, truncated.
    assert_eq!(mix(0x0000_00ff, 0x8080_ffff, 1.), 0x8080_ffff);
    assert_eq!(mix(0x0000_00ff, 0x8080_ffff, 0.5), 0x4040_7fff);
    assert!(colorized(20) && colorized(22) && colorized(27) && colorized(38) && colorized(39));
    assert!(!colorized(4) && !colorized(21) && !colorized(40));
}

#[test]
fn hurt_tint_lerps_skin_and_clothes_to_red_and_fades_over_the_last_200_ms() {
    let (mut db, mut player) = scene();
    db.records[3].visual_effect = 0;
    player.clothing[0] = 3;
    player.skin = 0x8295_c3ff;
    player.hurt_flash = 0.4;
    let list = layers(&player, &db, [0.; 2], false);
    let red = color(HURT);
    assert_eq!(red, [255, 128, 128, 255]);
    // Skin layers and clothes are exactly the override colour, not a multiply.
    assert_eq!(tint_of(&list, "game/player_head.rttex"), red);
    assert_eq!(tint_of(&list, "item3.rttex"), red);
    // Eyes and pupils keep their own colours; the face lines follow the clothes.
    assert_eq!(tint_of(&list, "game/player_eyes.rttex"), WHITE);
    assert_eq!(tint_of(&list, "game/player_eyes2.rttex"), [0, 0, 0, 255]);
    // 100 ms left: half way back, and the clothes carry the mixed skin colour.
    player.hurt_flash = 0.1;
    let half = tints(&player);
    assert_eq!(half.skin, mix(player.skin, HURT, 0.5));
    assert_eq!(half.other, half.skin);
    player.hurt_flash = 0.;
    assert_eq!(tints(&player), Tints { skin: player.skin, other: 0xffff_ffff });
    // The silhouette ignores it.
    player.hurt_flash = 0.4;
    assert!(layers(&player, &db, [0.; 2], true).iter().all(|l| l.tint == [0, 0, 0, 255]));
}

#[test]
fn dying_avatar_is_pale_green_unless_hair_1216_greys_it() {
    let (db, mut player) = scene();
    player.clothing[7] = 0x4c0;
    assert_eq!(tints(&player).other, 0x8080_80ff);
    player.killed();
    player.pose.update(false, 0., 0., 0.1);
    let list = layers(&player, &db, [0.; 2], false);
    assert_eq!(color(DEAD), [200, 240, 220, 255]);
    assert_eq!(tint_of(&list, "game/player_head.rttex"), color(0x8080_80ff));
    assert_eq!(tint_of(&list, "item1216.rttex"), color(0x8080_80ff));
    player.clothing[7] = 0;
    let list = layers(&player, &db, [0.; 2], false);
    assert_eq!(tint_of(&list, "game/player_head.rttex"), color(DEAD));
    player.respawned();
    assert_eq!(tints(&player).skin, player.skin);
}

#[test]
fn no_arms_shirt_hides_the_front_arm_and_item_and_the_back_arm_unless_building() {
    let (mut db, mut player) = scene();
    db.records[5].visual_effect = 8;
    player.clothing[1] = 5;
    player.clothing[5] = 9;
    let arms = |player: &Player, db: &ItemDatabase| {
        layers(player, db, [0.; 2], false)
            .iter()
            .filter(|l| l.asset.starts_with("game/player_arm") || l.asset == "game/player_puncharm.rttex")
            .count()
    };
    assert_eq!(arms(&player, &db), 0);
    assert!(find(&layers(&player, &db, [0.; 2], false), "item9.rttex").is_none());
    player.pose.interact([40., 0.], true);
    assert_eq!(arms(&player, &db), 1);
    db.records[5].visual_effect = 0;
    player.pose.interaction = None;
    assert_eq!(arms(&player, &db), 2);
}

#[test]
fn face_hair_hat_chest_and_frontpack_follow_the_563_order() {
    let (mut db, mut player) = scene();
    // hat 10, shirt 11, face 12, back 13, hair 14, chest 15
    player.clothing = [10, 11, 0, 0, 12, 0, 13, 14, 15];
    let order = |db: &ItemDatabase, player: &Player| -> Vec<String> {
        layers(player, db, [0.; 2], false)
            .iter()
            .filter(|l| l.asset.starts_with("item") && l.asset != "item250.rttex" || l.asset == "game/player_eyes.rttex")
            .map(|l| l.asset.trim_end_matches(".rttex").to_owned())
            .collect()
    };
    assert_eq!(order(&db, &player), ["item13", "game/player_eyes", "item11", "item15", "item12", "item14", "item10"]);
    // Hair effects 15..17: face item above the hair.
    db.records[14].visual_effect = 16;
    assert_eq!(order(&db, &player)[3..], ["item15", "item14", "item12", "item10"]);
    // A face item with flag 0x2000 goes above the hat; so does such a chest item.
    db.records[12].flags |= 0x2000;
    db.records[15].flags |= 0x2000;
    assert_eq!(order(&db, &player)[3..], ["item14", "item10", "item12", "item15"]);
    // UNDERFACE (13): before the face.
    db.records[12].visual_effect = 13;
    assert_eq!(order(&db, &player)[..3], ["item13", "item12", "game/player_eyes"]);
    // Frontpack: a back item with flag 0x2000 draws its next frame over the shirt.
    db.records[13].flags |= 0x2000;
    db.records[13].texture_x = 4;
    let list = layers(&player, &db, [0.; 2], false);
    let backs: Vec<_> = list.iter().enumerate().filter(|(_, l)| l.asset == "item13.rttex").collect();
    assert_eq!(backs.len(), 2);
    assert_eq!(backs[1].1.cell[0], 5);
    assert!(backs[1].0 > find(&list, "item11.rttex").unwrap());
}

#[test]
fn pants_and_face_item_effect_21_take_the_shirt_seed_overlay_colour() {
    let (mut db, mut player) = scene();
    player.clothing[1] = 20;
    player.clothing[2] = 22;
    db.records[21].seed_overlay_color = 0x3366_99ff;
    db.records[22].visual_effect = 21;
    let list = layers(&player, &db, [0.; 2], false);
    assert_eq!(tint_of(&list, "item22.rttex"), color(0x3366_99ff));
    db.records[22].visual_effect = 0;
    assert_eq!(tint_of(&layers(&player, &db, [0.; 2], false), "item22.rttex"), WHITE);
}

#[test]
fn eye_and_pupil_colours_come_from_packet_20_and_survive_respawn() {
    let (db, mut player) = scene();
    player.pose.appearance = Appearance { hair_dye: 0, eyes: 0x00ff_00ff, pupils: 0x0000_ffff };
    let list = layers(&player, &db, [0.; 2], false);
    assert_eq!(tint_of(&list, "game/player_eyes.rttex"), color(0x00ff_00ff));
    assert_eq!(tint_of(&list, "game/player_eyes2.rttex"), color(0x0000_ffff));
    assert_eq!(tint_of(&list, "game/player_face.rttex"), WHITE);
    player.pose.respawned();
    assert_eq!(player.pose.appearance.eyes, 0x00ff_00ff);
    // Zero means the defaults: white eyes, black pupils.
    assert_eq!(Appearance::default().eye_color(), 0xffff_ffff);
    assert_eq!(Appearance::default().pupil_color(), 0xff);
}

#[test]
fn hair_dye_combines_with_the_hair_colour() {
    let (db, mut player) = scene();
    player.clothing[7] = 30;
    player.pose.appearance.hair_dye = 0x8080_ffff;
    assert_eq!(tint_of(&layers(&player, &db, [0.; 2], false), "item30.rttex"), color(0x8080_ffff));
}

#[test]
fn worried_and_neutral_smileys_use_the_alternate_face_sheets() {
    let (db, mut player) = scene();
    player.pose.speak(b"oh 0-0");
    assert_eq!(player.pose.mood.kind, 25);
    let list = layers(&player, &db, [0.; 2], false);
    for sheet in ["game/player_eyes3.rttex", "game/player_face2.rttex", "game/player_iris1.rttex"] {
        assert_eq!(list[find(&list, sheet).unwrap()].cell, [0, 0], "{sheet}");
    }
    assert!(find(&list, "game/player_eyes.rttex").is_none());
    // Skin layer of the second face sheet, row + 4.
    assert!(list.iter().any(|l| l.asset == "game/player_face2.rttex" && l.cell == [0, 4]));
    player.pose.speak(b"-_-");
    assert_eq!(player.pose.face_sheet(0), (1, true));
    assert!(player.pose.act(b"/shy"));
    assert_eq!(player.pose.face_sheet(0), (2, true));
    assert!(player.pose.act(b"/grumpy"));
    assert_eq!(player.pose.face_sheet(0), (3, true));
}

fn run(pose: &mut crate::avatar_animation::PlayerAnimation, grounded: bool, steps: usize) {
    for _ in 0..steps {
        pose.update(grounded, 0., 0., 1. / 60.);
    }
}

#[test]
fn sassy_and_smh_follow_543_targets_and_end_after_three_seconds() {
    let (db, mut player) = scene();
    assert!(player.pose.act(b"/sassy"));
    run(&mut player.pose, true, 120);
    assert_eq!(player.pose.angles, [270., 0.]);
    assert_eq!(player.pose.body_frame, 17);
    let list = layers(&player, &db, [0.; 2], false);
    let pointer = &list[find(&list, "game/player_arm_pointerup.rttex").unwrap()];
    assert_eq!((pointer.size, pointer.pivot_offset), ([8, 16], [0., 2.]));
    run(&mut player.pose, true, 70);
    assert_eq!(player.pose.state, AnimationState::Idle);

    assert!(player.pose.act(b"/smh"));
    run(&mut player.pose, true, 30);
    assert_eq!(player.pose.angles, [150., 210.]);
    assert_eq!(player.pose.body_frame, 19);
    assert!(player.pose.head[1] > 0.);
    // The back arm moves in front of the body, drawn just before the enlarged front arm.
    let list = layers(&player, &db, [0.; 2], false);
    let arms: Vec<_> = list.iter().enumerate().filter(|(_, l)| l.asset == "game/player_arm.rttex").collect();
    assert_eq!(arms.len(), 2);
    assert!(arms[0].0 > find(&list, "game/player_head.rttex").unwrap());
    assert_eq!((arms[0].1.scale, arms[1].1.scale), ([1.5; 2], [1.5; 2]));
    run(&mut player.pose, true, 160);
    assert_eq!(player.pose.state, AnimationState::Idle);
}

#[test]
fn floss_steps_through_ten_figures_and_march_alternates_the_feet() {
    let mut pose = crate::avatar_animation::PlayerAnimation::default();
    assert!(pose.act(b"/dance2"));
    assert_eq!((pose.sub, pose.targets), (1, [1., 1.]));
    let mut seen = std::collections::BTreeSet::new();
    let mut faced = std::collections::BTreeSet::new();
    for _ in 0..600 {
        pose.update(true, 0., 0., 1. / 60.);
        seen.insert(pose.phase);
        faced.insert(pose.facing);
        assert_eq!(pose.bob[0], pose.bob[1]);
        assert!(pose.angles[0] == pose.angles[1]);
    }
    assert_eq!(seen.len(), 10);
    assert_eq!(faced.len(), 2);
    pose.jumped();
    assert_eq!(pose.state, AnimationState::Idle);

    let mut pose = crate::avatar_animation::PlayerAnimation::default();
    assert!(pose.act(b"/march"));
    assert_eq!((pose.sub, pose.targets), (1, [0., -2.]));
    let mut swaps = 0;
    let mut last = pose.sub;
    for _ in 0..240 {
        pose.update(true, 0., 0., 1. / 60.);
        swaps += usize::from(pose.sub != last);
        last = pose.sub;
        assert_eq!(pose.body_frame, 0);
        assert_eq!(pose.lift, 0.);
    }
    assert!(swaps >= 4, "{swaps}");
    pose.jumped();
    assert_eq!(pose.state, AnimationState::Idle);
}

#[test]
fn ouch_lasts_only_while_airborne_and_burns_emit_fire() {
    let mut pose = crate::avatar_animation::PlayerAnimation::default();
    pose.damaged(true);
    pose.update(false, 0., 100., 0.12);
    assert_eq!(pose.state, AnimationState::Emote(Emote::Ouch));
    assert_eq!((pose.body_frame, pose.targets), (3, [1.; 2]));
    let fires = pose.effects.iter().filter(|e| matches!(e, crate::emotes::EmoteEffect::Particle { kind: 2, .. })).count();
    assert_eq!(fires, 3);
    pose.update(true, 0., 0., 0.016);
    assert_eq!(pose.state, AnimationState::Idle);
    pose.killed();
    pose.damaged(false);
    assert_eq!(pose.state, AnimationState::Dead);
}

#[test]
fn squish_fishing_and_wall_hang_handlers() {
    let mut pose = crate::avatar_animation::PlayerAnimation::default();
    pose.squish();
    run(&mut pose, true, 30);
    assert_eq!(pose.body_frame, 11);
    run(&mut pose, true, 40);
    assert_eq!(pose.state, AnimationState::Idle);

    pose.fishing(Some([2, 5]), 200.);
    run(&mut pose, true, 40);
    assert_eq!(pose.facing, Some(true));
    assert_eq!(pose.angles[1], 315.);
    assert!(pose.effects.contains(&crate::emotes::EmoteEffect::Sound("audio/splash.wav")));
    pose.fishing(None, 0.);
    assert_eq!(pose.state, AnimationState::Idle);

    pose.wall_hang();
    run(&mut pose, true, 20);
    assert_eq!((pose.angles, pose.body_frame), ([245.; 2], 3));
    pose.update(false, 0., 5., 0.016);
    assert_eq!(pose.state, AnimationState::Air);
}

#[test]
fn held_items_animate_colourise_and_place_long_items_on_the_arm() {
    let (mut db, mut player) = scene();
    player.clothing[5] = 40;
    db.records[40].texture_x = 2;
    // ANIM (4) uses the item's effect time.
    db.records[40].visual_effect = 4;
    db.records[40].audio_volume = 500;
    let held = |player: &Player, db: &ItemDatabase, ms| -> Vec<[u32; 2]> {
        outfit_layers(player, db, [0.; 2], false, ms).iter().filter(|l| l.asset == "item40.rttex").map(|l| l.cell).collect()
    };
    assert_eq!(held(&player, &db, 499), [[2, 0]]);
    assert_eq!(held(&player, &db, 500), [[3, 0]]);
    db.records[40].visual_effect = 7;
    assert_eq!(held(&player, &db, 200), [[3, 0]]);
    // Colourised: base in the seed colour of id+1, then the overlay frame.
    db.records[40].visual_effect = 20;
    db.records[41].seed_color = 0x4080_c0ff;
    db.records[41].seed_overlay_color = 0x1020_30ff;
    let list = outfit_layers(&player, &db, [0.; 2], false, 0);
    let items: Vec<_> = list.iter().filter(|l| l.asset == "item40.rttex").collect();
    assert_eq!(items.len(), 2);
    assert_eq!((items[0].cell, items[0].tint), ([2, 0], color(0x4080_c0ff)));
    assert_eq!((items[1].cell, items[1].tint), ([3, 0], color(0x1020_30ff)));
    // LONG_HAND_ITEM64x32: centred 8 px down the hanging arm.
    db.records[40].visual_effect = 0;
    let mut v9 = [0u32; 16];
    v9[0] = 0x10000;
    db.records[40].extension_v9 = Some(v9);
    let list = layers(&player, &db, [0.; 2], false);
    let item = list[find(&list, "item40.rttex").unwrap()];
    let arm = list[list.iter().rposition(|l| l.asset == "game/player_arm.rttex").unwrap()];
    assert_eq!((item.size, item.alignment), ([64, 32], 1));
    assert!((item.anchor[0] - arm.anchor[0]).abs() < 1e-4 && (item.anchor[1] - arm.anchor[1] - 8.).abs() < 1e-4);
    // Item 3300 is never drawn in the hand.
    player.clothing[5] = 0xce4;
    assert!(find(&layers(&player, &db, [0.; 2], false), "item3300.rttex").is_none());
}

#[test]
fn facepalm_keeps_instrument_10526_at_normal_size_and_keeps_its_dab_arm_behind() {
    let (db, mut player) = scene();
    player.clothing[5] = 10526;
    player.pose.act(b"/fp");
    run(&mut player.pose, true, 5);
    let list = layers(&player, &db, [0.; 2], false);
    let front = list[list.iter().rposition(|l| l.asset == "game/player_arm.rttex").unwrap()];
    assert_eq!(front.scale, [1., 1.]);
    player.clothing[5] = 9;
    let list = layers(&player, &db, [0.; 2], false);
    let front = list[list.iter().rposition(|l| l.asset == "game/player_arm.rttex").unwrap()];
    assert_eq!(front.scale, [1.8; 2]);
    // Dab: the back arm stays behind the body only with an instrument.
    player.pose.act(b"/dab");
    player.clothing[5] = 10526;
    let list = layers(&player, &db, [0.; 2], false);
    assert!(find(&list, "game/player_arm.rttex").unwrap() < find(&list, "game/player_head.rttex").unwrap());
}

#[test]
fn worn_items_hide_the_parts_items_dat_names() {
    let (mut db, mut player) = scene();
    for id in [3, 4, 5, 6] {
        db.records[id].visual_effect = 0;
    }
    // A hat, a face item and a shirt, with a pet in the hand that decides what is seen.
    (player.clothing[0], player.clothing[4], player.clothing[1], player.clothing[5]) = (3, 4, 5, 6);
    let shown = |db: &ItemDatabase, player: &Player, parts: u8| {
        let mut db = db.clone();
        db.records[6].hides_parts = parts;
        layers(player, &db, [0.; 2], false).iter().map(|l| l.asset.to_owned()).collect::<Vec<_>>()
    };
    let has = |list: &[String], asset: &str| list.iter().any(|a| a == asset);
    let all = shown(&db, &player, 0);
    for asset in ["game/player_head.rttex", "game/player_face.rttex", "item3.rttex", "item4.rttex", "item5.rttex"] {
        assert!(has(&all, asset), "{asset}");
    }
    let faceless = shown(&db, &player, part::FACE);
    assert!(!has(&faceless, "game/player_face.rttex") && !has(&faceless, "game/player_eyes.rttex"));
    assert!(!has(&faceless, "item4.rttex") && has(&faceless, "item3.rttex"));
    let headless = shown(&db, &player, part::HEAD);
    assert!(has(&headless, "game/player_body_only.rttex") && !has(&headless, "game/player_head.rttex"));
    assert!(!has(&headless, "item3.rttex") && has(&headless, "item5.rttex"));
    let bodiless = shown(&db, &player, part::BODY);
    assert!(has(&bodiless, "game/player_severedhead.rttex") && !has(&bodiless, "item5.rttex"));
    let gone = shown(&db, &player, 63);
    assert!(gone.is_empty(), "{gone:?}");
}

#[test]
fn the_server_can_take_the_eyes_and_mouth_away() {
    let (db, mut player) = scene();
    let eyes = |player: &Player| find(&layers(player, &db, [0.; 2], false), "game/player_eyes.rttex").is_some();
    assert!(eyes(&player));
    let state = player.state[0];
    for bit in [4, 12] {
        player.state[0] = state | 1 << bit;
        assert!(!eyes(&player), "bit {bit}");
        // The skin-coloured lines stay.
        assert!(find(&layers(&player, &db, [0.; 2], false), "game/player_face.rttex").is_some());
    }
}

#[test]
fn face_items_that_are_not_drawn_leave_no_question_mark() {
    let (mut db, mut player) = scene();
    db.records[4].visual_effect = 28;
    for id in [4, 1170, 1336] {
        player.clothing[4] = id;
        let asset = format!("item{id}.rttex");
        assert_eq!(find(&layers(&player, &db, [0.; 2], false), &asset), None, "{id}");
    }
}

/// The cell each of these items shows now.
fn cell_of(player: &Player, db: &ItemDatabase, id: u16) -> [u32; 2] {
    let list = layers(player, db, [0.; 2], false);
    let asset = format!("item{id}.rttex");
    list[find(&list, &asset).unwrap()].cell
}

#[test]
fn two_face_turns_the_monkey_blinks_and_snakes_and_springs_strike_in_a_punch() {
    let (mut db, mut player) = scene();
    for id in [7300usize, 2900, 8814, 8960] {
        let item = &mut db.records[id];
        (item.texture_x, item.texture_y, item.visual_effect) = (3, 4, 0);
        // Only the last two are animated.
        item.extension_v7 = Some((if id > 8000 { 0x21 } else { 0 }, Vec::new()));
        (item.on_frames, item.off_frames) = (vec![[3, 4]], vec![[9, 9]]);
    }
    (player.clothing[4], player.clothing[8], player.clothing[7]) = (7300, 2900, 8814);
    player.clothing[5] = 8960;
    player.pose.blink = 0.;
    player.facing_left = true;
    assert_eq!(cell_of(&player, &db, 7300), [3, 4]);
    assert_eq!(cell_of(&player, &db, 2900), [3, 4]);
    assert_eq!(cell_of(&player, &db, 8814), [3, 4]);
    assert_eq!(cell_of(&player, &db, 8960), [3, 4]);
    player.facing_left = false;
    player.pose.blink = 1.;
    assert_eq!(cell_of(&player, &db, 7300), [4, 4]);
    assert_eq!(cell_of(&player, &db, 2900), [5, 4]);
    player.pose.interact([40., 0.], false);
    player.pose.interaction.as_mut().unwrap().weapon.kind = 134;
    assert_eq!(cell_of(&player, &db, 8814), [9, 9]);
    assert_eq!(cell_of(&player, &db, 8960), [9, 9]);
}

#[test]
fn raptor_legs_have_their_own_feet_and_hide_shoes_nobody_rides() {
    let (db, mut player) = scene();
    (player.clothing[2], player.clothing[3]) = (6294, 9);
    let list = layers(&player, &db, [0.; 2], false);
    let claws: Vec<_> = list.iter().filter(|l| l.asset == "game/player_feet7.rttex").collect();
    assert_eq!(claws.iter().map(|l| l.cell).collect::<Vec<_>>(), [[4, 4], [4, 5]]);
    let legs = list[find(&list, "item6294.rttex").unwrap()].anchor[1];
    assert_eq!(claws[0].anchor[1], legs + 3.);
    assert_eq!(find(&list, "item9.rttex"), None);
    // Something to ride stays, and keeps the rider where it is.
    player.clothing[3] = 760;
    let list = layers(&player, &db, [0.; 2], false);
    assert!(find(&list, "item760.rttex").is_some());
    assert_eq!(crate::clothing::mounts::claw_lift(&player), 0.);
}
