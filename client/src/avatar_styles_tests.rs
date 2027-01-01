use super::*;
use crate::items::ItemInfo;

const FIG: Figure = Figure { center: 100., bottom: 200., tint: [255; 4], shadow: false, ms: 0 };
const SHADOW: Figure = Figure { shadow: true, ..FIG };

/// Items 0 to 13000, each with its own sheet and cell (2, 5); the hats are overlays.
fn items() -> ItemDatabase {
    let mut db = crate::avatar::tests::scene().1;
    let blank = db.records[0].clone();
    db.records = (0..=13000)
        .map(|id| ItemInfo {
            id,
            texture: b"game/own.rttex".to_vec(),
            texture_x: 2,
            texture_y: 5,
            extension_v7: Some((if matches!(id, 7314 | 8070) { 13 } else { 0 }, Vec::new())),
            ..blank.clone()
        })
        .collect();
    db
}
fn wearing(slot: usize, id: u16) -> Player {
    let mut p = crate::avatar::tests::scene().2;
    p.clothing = [0; 9];
    p.clothing[slot] = id;
    (p.grounded, p.facing_left, p.velocity) = (true, false, [0.; 2]);
    p
}
fn run(state: &mut State, p: &Player, pve: bool, seconds: f32) {
    for _ in 0..(seconds * 100.).round() as u32 {
        state.update(p, pve, 0, 0.01);
    }
}
fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.03
}

#[test]
fn role_skins_replace_the_ordinary_body_only() {
    let p = wearing(SHIRT, 0);
    assert_eq!(role_body(&p, 1, ORDINARY_BODY), Some("game/player_head_skin3.rttex"));
    assert_eq!(role_seated(&p, 4), Some((SIT_SKINS, [1, 1])));
    assert_eq!(role_asleep(&p, 5), Some((SLEEP_SKINS, [0, 1])));
    for unknown in [6, 7, u32::MAX] {
        assert_eq!(role_body(&p, unknown, ORDINARY_BODY), None);
        assert_eq!(role_seated(&p, unknown), None);
    }
    assert_eq!(role_body(&p, 1, "game/other.rttex"), None);
    for (slot, id) in [(HAIR, 7258), (PANTS, 7302), (SHIRT, 7948)] {
        assert_eq!(role_body(&wearing(slot, id), 1, ORDINARY_BODY), None);
    }
}

#[test]
fn role_icons_stand_left_of_the_flag() {
    let mut p = wearing(SHIRT, 0);
    p.badges = CountryBadges::default();
    let icons = |p: &Player, role| role_icon(p, role, [50., 20.], 16., 7., Duration::ZERO);
    let one = icons(&p, 2);
    assert_eq!((one.len(), one[0].sheet), (1, Some("game/gui_rol_2.rttex")));
    assert_eq!((one[0].rect.x, one[0].rect.y, one[0].rect.w), (19., 12., 16.));
    assert!(icons(&p, 6).is_empty() && icons(&p, -1).is_empty());
    p.badges.donor = true;
    assert_eq!(icons(&p, 2)[0].sheet, None);
    p.badges.master = true;
    let master = icons(&p, 2);
    assert!(master[0].additive && master[0].sheet.is_some() && !master[1].additive);
    p.state[0] |= SUPER_SUPPORTER;
    assert_eq!(icons(&p, 2)[1].rect.w, 20.);
}

#[test]
fn ordinary_death_shrinks_after_a_second() {
    let mut p = wearing(SHIRT, 0);
    let mut s = State::default();
    p.dead = true;
    run(&mut s, &p, false, 0.95);
    assert_eq!((s.scale(), s.vanished(), s.death_pose(&p, false)), (1., false, None));
    run(&mut s, &p, false, 0.3);
    assert!(s.scale() < 0.7 && s.scale() > 0.3);
    run(&mut s, &p, false, 0.35);
    assert!(s.vanished());
    p.dead = false;
    run(&mut s, &p, false, 0.25);
    assert!(near(s.scale(), 0.51));
    run(&mut s, &p, false, 0.3);
    assert_eq!(s.scale(), 1.);
}

#[test]
fn a_bought_death_stands_still_on_known_servers() {
    let mut p = wearing(SHIRT, 0);
    p.dead = true;
    // Numbers without an animation switch the ordinary death off too.
    for id in [1, 2, 3, 99] {
        p.extra.death_anim = id;
        let mut s = State::default();
        run(&mut s, &p, false, 3.);
        assert_eq!((death(&p, false), s.scale()), (Some(Death::Frozen), 1.));
        let pose = s.death_pose(&p, false).unwrap();
        assert_eq!((pose.face, pose.arms, pose.alpha), (None, None, 1.));
        assert_eq!(s.take_sound().is_some(), id == 3);
        assert_eq!(s.take_sound(), None);
    }
    p.extra.death_anim = u32::MAX;
    assert_eq!(death(&p, false), Some(Death::Ordinary));
    p.clothing[SHOES] = VANISHING_SHOES;
    assert_eq!(death(&p, false), Some(Death::Gone));
    p.clothing[HAND] = 6874;
    assert_eq!(death(&p, false), Some(Death::Gauntlet));
    p.dead = false;
    assert_eq!(death(&p, false), None);
}

#[test]
fn death_animations_start_and_end_on_the_special_server() {
    let mut p = wearing(SHIRT, 0);
    p.dead = true;
    for id in [1, 2] {
        p.extra.death_anim = id;
        let mut s = State::default();
        run(&mut s, &p, true, 0.45);
        assert_eq!(s.scale(), 1.);
        run(&mut s, &p, true, 0.65);
        assert!(s.vanished());
    }
    let mut s = State::default();
    run(&mut s, &p, true, 0.4);
    let pose = s.death_pose(&p, true).unwrap();
    assert_eq!(pose.face, Some(11));
    assert!(pose.arms.unwrap().iter().all(|a| (155. ..=205.).contains(a)));

    p.extra.death_anim = 3;
    let mut s = State::default();
    run(&mut s, &p, true, 0.15);
    let pose = s.death_pose(&p, true).unwrap();
    assert_eq!((pose.arms, pose.offset, pose.alpha, pose.shadow), (Some([180.; 2]), 0., 1., false));
    run(&mut s, &p, true, 0.7);
    let pose = s.death_pose(&p, true).unwrap();
    assert!(near(s.scale(), 0.5) && near(pose.alpha, 0.333) && (pose.offset + 16.).abs() < 0.5);
    run(&mut s, &p, true, 0.6);
    assert!(s.vanished());
}

#[test]
fn an_angel_hides_the_avatar_for_600_ms() {
    let mut p = wearing(SHIRT, 0);
    for (id, hidden) in [(3, true), (1, false), (77, false)] {
        p.extra.respawn_anim = id;
        let mut s = State::default();
        p.dead = true;
        run(&mut s, &p, false, 0.2);
        (p.dead, p.extra.respawns) = (false, p.extra.respawns + 1);
        run(&mut s, &p, false, 0.55);
        assert_eq!(s.vanished(), hidden);
        run(&mut s, &p, false, 0.65);
        assert_eq!(s.scale(), 1.);
    }
}

#[test]
fn hats_need_their_state_bit() {
    let db = items();
    let mut p = wearing(SHIRT, 0);
    let mut s = State { mad_hat: 7314, bunny_hat: 8070, ..State::default() };
    s.update(&p, false, 0, 0.01);
    assert!(hats(&p, &s, &db, FIG).is_empty());
    p.state[1] = MAD_HAT;
    s.update(&p, false, 0, 0.01);
    let one = hats(&p, &s, &db, FIG);
    assert_eq!((one.len(), one[0].asset, one[0].cell, one[0].anchor), (1, "game/own.rttex", [2, 5], [100., 168.]));
    p.state[1] |= BUNNY_HAT;
    s.update(&p, false, 0, 0.01);
    assert_eq!(hats(&p, &s, &db, FIG).len(), 2);
    assert!(hats(&p, &s, &db, SHADOW).is_empty());
    // An item that is no overlay, and one that does not exist.
    for id in [5, 60000, -4] {
        s.mad_hat = id;
        assert_eq!(hats(&p, &s, &db, FIG).len(), 1);
    }
    p.state[1] = 0;
    s.update(&p, false, 0, 0.01);
    assert_eq!((s.mad_hat, s.bunny_hat), (0, 0));
}

#[test]
fn the_balloon_has_four_styles() {
    let mut p = wearing(SHOES, AIR_BALLOON);
    let s = |style| State { balloon_style: style, ..State::default() };
    let cell = |p: &Player, style, ms| balloon(p, &s(style), Figure { ms, ..FIG }).unwrap()[2].cell;
    assert_eq!(
        [cell(&p, 0, 200), cell(&p, 1, 200), cell(&p, 2, 0), cell(&p, 3, 200)],
        [[2, 3], [5, 3], [6, 3], [6, 2]]
    );
    assert_eq!([cell(&p, 4, 0), cell(&p, -1, 0)], [[2, 3]; 2]);
    p.velocity[0] = 50.;
    assert_eq!(cell(&p, 0, 200), [3, 3]);
    let (_, ropes) = balloon_behind(&p, &s(3), FIG);
    assert_eq!((ropes[0].from, ropes[0].to), ([90., 196.], [85., 159.]));
    assert!(balloon_behind(&p, &s(3), SHADOW).1.is_empty());
    p.clothing[SHOES] = 0;
    assert!(balloon(&p, &s(1), FIG).is_none());
}

#[test]
fn the_balloon_sways_and_burns() {
    let mut p = wearing(SHOES, AIR_BALLOON);
    let mut s = State::default();
    assert!(balloon_behind(&p, &s, FIG).0.is_none());
    p.velocity = [50., -50.];
    run(&mut s, &p, false, 0.5);
    assert!((16. ..17.).contains(&s.balloon.sway));
    let light = balloon_behind(&p, &s, FIG).0.unwrap();
    assert!((120..=135).contains(&light.tint[3]) && light.cell == [7, 2]);
    p.velocity = [0.; 2];
    run(&mut s, &p, false, 1.05);
    assert!(balloon_behind(&p, &s, FIG).0.is_none());
    assert!(s.balloon.sway < 12.);
}

#[test]
fn the_heart_changes_colour_over_five_seconds() {
    let p = wearing(SHIRT, PLASMA_HEART);
    let mut s = State::default();
    s.update(&p, false, 0, 0.01);
    assert_eq!(plasma_shirt(&p, &s, FIG).unwrap()[1].cell, [0, 10]);
    let sparks = plasma_behind(&p, &s, FIG);
    assert_eq!((sparks.len(), sparks[0].tint, sparks[0].cell), (2, [0x0f, 0x37, 0xd2, 204], [0, 3]));
    assert_eq!((sparks[0].anchor, plasma_front(&p, &s, FIG)[0].cell), ([100., 180.], [1, 2]));
    s.set_plasma(2, true);
    run(&mut s, &p, false, 2.5);
    let front = plasma_front(&p, &s, FIG);
    assert_eq!((front.len(), front[0].cell, front[1].cell), (2, [1, 2], [3, 2]));
    run(&mut s, &p, false, 2.6);
    assert_eq!(plasma_front(&p, &s, FIG).len(), 1);
    // At once, and unknown.
    s.set_plasma(1, false);
    assert_eq!(plasma_shirt(&p, &s, FIG).unwrap()[1].cell, [2, 10]);
    assert_eq!(plasma_front(&p, &s, FIG).len(), 1);
    s.set_plasma(9, false);
    assert_eq!(plasma_shirt(&p, &s, FIG).unwrap()[1].cell, [0, 10]);
    assert!(plasma_behind(&p, &s, SHADOW).is_empty());
    assert!(plasma_shirt(&wearing(SHIRT, 1), &s, FIG).is_none());
}

#[test]
fn every_punch_takes_a_bite() {
    let mut p = wearing(HAND, PIZZA_PADDLE);
    let mut s = State { paddle: 2, ..State::default() };
    assert_eq!(paddle_cell(&p, &s), Some([5, 14]));
    p.pose.interact([0.; 2], false);
    s.update(&p, false, 0, 0.01);
    s.update(&p, false, 0, 0.01);
    assert_eq!(paddle_cell(&p, &s), Some([6, 14]));
    p.pose.interaction = None;
    s.update(&p, false, 0, 0.01);
    p.pose.interact([0.; 2], false);
    s.update(&p, false, 0, 0.01);
    assert_eq!(paddle_cell(&p, &s), Some([3, 14]));
    s.paddle = 50;
    assert_eq!(paddle_cell(&p, &s), Some([3, 14]));
    p.clothing[HAND] = 0;
    assert_eq!(paddle_cell(&p, &s), None);
}

#[test]
fn a_pure_being_is_white_or_black() {
    let mut p = wearing(PANTS, PURE_BEING);
    p.extra.pure_being = 0;
    assert_eq!(pure_being(&p).map(Pure::colour), Some([255; 3]));
    p.extra.pure_being = 1;
    assert_eq!(pure_being(&p).map(Pure::colour), Some([0; 3]));
    p.extra.pure_being = 2;
    assert_eq!(pure_being(&p), None);
    p.extra.pure_being = 0;
    p.clothing[PANTS] = 0;
    assert_eq!(pure_being(&p), None);
}

#[test]
fn billboards_show_the_item_on_a_board() {
    let db = items();
    let mut board = Billboard::default();
    assert!(billboard(board, &db, [100., 200.]).is_empty());
    board.set(300, "1,0", 1, false);
    let all = billboard(board, &db, [100., 200.]);
    let face: Vec<_> = all.iter().filter(|i| i.tint == WHITE).map(|i| (i.item, i.centre, i.scale)).collect();
    assert_eq!(face, [(12438, [76., 168.], 0.7), (300, [75., 167.], 0.42)]);
    assert_eq!((all[0].centre, all[2].centre), ([75., 169.], [74., 168.]));
    board.set(0, "1,1", 1, false);
    assert_eq!((board.item, billboard(board, &db, [0.; 2])[0].item), (300, 8282));
    // An item the client does not know leaves the empty board.
    board.set(60000, "1,0", 1, false);
    assert_eq!(billboard(board, &db, [0.; 2]).len(), 2);
    board.set(300, "0,0", 1, false);
    assert!(billboard(board, &db, [0.; 2]).is_empty());
}

#[test]
fn a_pure_beings_face_keeps_its_colours() {
    use crate::avatar_render::Body;
    let db = items();
    let mut p = wearing(PANTS, PURE_BEING);
    let faces = |p: &Player, body: Body| {
        let all = crate::furniture::layers(p, &db, [0.; 2], false, 0, &body);
        let face = all.iter().filter(|l| l.asset.starts_with("game/player_eyes") || l.asset.starts_with("game/player_face."));
        let coloured = face.clone().filter(|l| l.tint[..3] != [0; 3]).count();
        let flat = all.iter().filter(|l| l.tint[..3] == [0; 3]).count();
        (all.len(), face.count(), coloured, flat)
    };
    // The black figure has its face in between; a white one gets it in a second pass.
    p.extra.pure_being = 1;
    let (_, count, coloured, flat) = faces(&p, Body::default());
    assert!(count > 0 && coloured > 0 && flat > 0);
    p.extra.pure_being = 0;
    let (all, count, _, flat) = faces(&p, Body::default());
    assert_eq!((count, flat), (0, all));
    let (all, count, coloured, _) = faces(&p, Body { flags: Body::COLOURED_ONLY, ..Body::default() });
    assert!(count > 0 && coloured > 0 && all < 6);
}
