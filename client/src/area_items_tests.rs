// SPDX-License-Identifier: MIT
use super::*;

const DT: f32 = 1. / 60.;

/// Items 0 to 16400, reaching three tiles; every one names a sound.
fn items() -> ItemDatabase {
    let mut db = crate::avatar::tests::scene().1;
    let blank = db.records[0].clone();
    db.records = (0..=16400)
        .map(|id| {
            let mut item = blank.clone();
            item.id = id;
            item.extension_v10 = Some([3, 0]);
            item.extra_file = format!("audio/{id}.wav").into_bytes();
            item
        })
        .collect();
    db
}
fn wearing(slot: usize, id: u16) -> Player {
    let mut p = crate::avatar::tests::scene().2;
    p.clothing = [0; 9];
    p.clothing[slot] = id;
    (p.grounded, p.facing_left, p.velocity) = (true, false, [0.; 2]);
    p.pending_sounds.clear();
    p
}
fn frame(p: &mut Player) {
    let before = before(p, DT);
    p.pose.left = p.facing_left;
    p.pose.update(p.grounded, p.velocity[0], p.velocity[1], DT);
    after(p, &before, DT);
}
fn frames(p: &mut Player, count: usize) {
    (0..count).for_each(|_| frame(p));
}
/// Dancing with `id` in the hand, from the first figure.
fn dancing(id: u16, action: &[u8]) -> Player {
    let mut p = wearing(HAND, id);
    p.pose.act(action);
    p.pose.phase = 0;
    p
}
fn shown(p: &mut Player) -> Vec<(i32, [f32; 2], f32)> {
    std::mem::take(&mut p.pose.effects)
        .into_iter()
        .filter_map(|e| match e {
            EmoteEffect::Particle { kind, point, angle, .. } => Some((kind, point, angle)),
            _ => None,
        })
        .collect()
}
/// Wearers of `source` items at the given distances from player 9, who wears nothing.
fn crowd(sources: &[(usize, u16, f32)]) -> BTreeMap<i32, Player> {
    let mut actors: BTreeMap<i32, Player> = [(9, wearing(HAT, 0))].into();
    for (i, &(slot, id, distance)) in sources.iter().enumerate() {
        let mut p = wearing(slot, id);
        p.position[0] += distance;
        actors.insert(i as i32 + 1, p);
    }
    actors
}
fn emote(actors: &BTreeMap<i32, Player>) -> Option<Emote> {
    actors[&9].pose.emote()
}
fn rest(actors: &mut BTreeMap<i32, Player>) {
    actors.get_mut(&9).unwrap().pose.state = AnimationState::Idle;
}

#[test]
fn a_helm_shocks_once_until_every_helm_is_out_of_reach() {
    let db = items();
    let mut actors = crowd(&[(HAT, 7102, 50.), (HAT, 7102, -90.)]);
    update(&mut actors, &db, 0.06);
    assert_eq!(emote(&actors), None, "not before 0.1 s");
    update(&mut actors, &db, 0.06);
    assert_eq!(emote(&actors), Some(Emote::Omg));
    rest(&mut actors);
    // One helm leaves, the other still reaches.
    actors.get_mut(&1).unwrap().position[0] += 500.;
    (0..10).for_each(|_| update(&mut actors, &db, 0.06));
    assert_eq!(emote(&actors), None);
    // Both gone, then one comes back.
    actors.get_mut(&2).unwrap().position[0] -= 500.;
    update(&mut actors, &db, 0.06);
    actors.get_mut(&2).unwrap().position[0] += 500.;
    (0..2).for_each(|_| update(&mut actors, &db, 0.06));
    assert_eq!(emote(&actors), Some(Emote::Omg));
}

#[test]
fn the_reach_is_strict_and_only_for_people_standing_still() {
    let db = items();
    let run = |actors: &mut BTreeMap<i32, Player>| {
        (0..10).for_each(|_| update(actors, &db, 0.06));
        emote(actors)
    };
    assert_eq!(run(&mut crowd(&[(HAT, 7102, 96.)])), None);
    assert_eq!(run(&mut crowd(&[(HAT, 7102, 95.)])), Some(Emote::Omg));
    let mut actors = crowd(&[(HAT, 7102, 50.)]);
    actors.get_mut(&9).unwrap().velocity = [20., 0.];
    assert_eq!(run(&mut actors), None);
    let mut alone: BTreeMap<i32, Player> = [(9, wearing(HAT, 7102))].into();
    assert_eq!(run(&mut alone), None, "never its own wearer");
}

#[test]
fn the_crown_screams_and_the_truck_squashes() {
    let db = items();
    let mut actors = crowd(&[(HAT, CROWN, 50.)]);
    (0..5).for_each(|_| update(&mut actors, &db, 0.06));
    assert_eq!(emote(&actors), Some(Emote::Omg));
    assert_eq!(actors[&9].pending_sounds, ["audio/8516.wav"]);
    assert!(actors[&1].pending_sounds.is_empty());
    let mut silent = items();
    silent.records[CROWN as usize].extra_file.clear();
    let mut actors = crowd(&[(HAT, CROWN, 50.)]);
    (0..5).for_each(|_| update(&mut actors, &silent, 0.06));
    assert_eq!(actors[&9].pending_sounds, ["audio/wscream.wav"]);
    let mut actors = crowd(&[(SHOES, 13260, 50.)]);
    (0..5).for_each(|_| update(&mut actors, &db, 0.06));
    assert_eq!(emote(&actors), Some(Emote::Squish));
}

#[test]
fn batons_march_people_along_while_near() {
    let db = items();
    for baton in BATONS {
        let mut actors = crowd(&[(HAND, baton, 50.)]);
        update(&mut actors, &db, DT);
        assert_eq!(emote(&actors), Some(Emote::March), "at once");
        actors.get_mut(&1).unwrap().position[0] += 500.;
        update(&mut actors, &db, DT);
        assert_eq!(emote(&actors), None);
        actors.get_mut(&1).unwrap().position[0] -= 500.;
        update(&mut actors, &db, DT);
        assert_eq!(emote(&actors), Some(Emote::March));
        actors.get_mut(&9).unwrap().velocity = [5., 0.];
        update(&mut actors, &db, DT);
        assert_eq!(emote(&actors), None);
    }
}

#[test]
fn a_baton_holder_marches_on_the_spot_and_walking() {
    let mut p = wearing(HAND, BATONS[0]);
    let mut steps = 0;
    for _ in 0..60 {
        let sub = p.pose.sub;
        frame(&mut p);
        steps += usize::from(sub != p.pose.sub);
    }
    assert_eq!(p.pose.state, AnimationState::Idle);
    assert!(steps >= 3, "{steps}");
    assert_eq!(p.pose.angles[1], -45.);
    p.velocity = [100., 0.];
    frames(&mut p, 60);
    assert_eq!(p.pose.state, AnimationState::Walk);
    assert_ne!(p.pose.angles[1], -45.);
    let mut plain = wearing(HAND, 0);
    frames(&mut plain, 60);
    assert_eq!((plain.pose.angles, plain.pose.bob), ([0.; 2], [0.; 2]));
}

#[test]
fn guitars_strum_and_give_a_note_a_second() {
    for (id, notes) in [(1570, 1), (10526, 1), (12992, 0)] {
        for action in [&b"/dance"[..], b"/dance2"] {
            let mut p = dancing(id, action);
            frames(&mut p, 50);
            assert_eq!((p.pose.body_frame, p.pose.angles[0]), (26, 260.), "{id}");
            assert!((314. ..=346.).contains(&p.pose.angles[1]));
            assert!(shown(&mut p).is_empty());
            frames(&mut p, 15);
            assert_eq!(p.pose.body_frame, 27);
            assert_eq!(shown(&mut p), vec![(NOTE, [8., -23.], 0.); notes], "{id}");
        }
    }
    let mut p = dancing(1570, b"/dance");
    p.facing_left = true;
    frames(&mut p, 65);
    assert_eq!(shown(&mut p), [(NOTE, [-8., -23.], 1.)]);
}

#[test]
fn each_instrument_has_its_pose_and_note() {
    type Range = (f32, f32);
    let cases: [(u16, u8, Range, Range, Option<(i32, [f32; 2])>); 6] = [
        (1714, 8, (70., 70.), (134., 161.), None),
        (4644, 28, (119., 141.), (289., 301.), Some((NOTE, [16., -8.]))),
        (9618, 0, (-140., -130.), (-10., 10.), Some((BONGO_NOTE, [21., -8.]))),
        (9620, 28, (-140., -130.), (-10., 10.), Some((TRUMPET_NOTE, [26., -18.]))),
        (10816, 28, (0., 0.), (0., 0.), Some((TRUMPET_NOTE, [26., -18.]))),
        (7246, 26, (0., 0.), (289., 301.), Some((NOTE, [16., -8.]))),
    ];
    for (id, face, first, second, note) in cases {
        let mut p = dancing(id, b"/dance");
        frames(&mut p, 55);
        assert_eq!(p.pose.body_frame, face, "{id}");
        let within = |v: f32, r: Range| (r.0 - 0.01..=r.1 + 0.01).contains(&v);
        // The tambourine arm is still on its way to 330 at 70 degrees a second.
        if id != 1714 {
            assert!(within(p.pose.angles[0], first), "{id}: {:?}", p.pose.angles);
        }
        assert!(within(p.pose.angles[1], second), "{id}: {:?}", p.pose.angles);
        frames(&mut p, 10);
        let expected: Vec<_> = note.into_iter().map(|(kind, at)| (kind, at, 0.)).collect();
        assert_eq!(shown(&mut p), expected, "{id}");
    }
    // The pan flute has no floss of its own.
    let mut p = dancing(10816, b"/dance2");
    frames(&mut p, 10);
    assert_eq!(p.pose.body_frame, 8);
}

#[test]
fn bagpipes_blow_and_leak_notes() {
    let mut p = dancing(7996, b"/dance");
    frames(&mut p, 600);
    assert_eq!(p.pose.mood.kind, 21);
    let leaks = shown(&mut p).into_iter().filter(|(_, at, _)| at[1] < -35.).collect::<Vec<_>>();
    assert!((60..=140).contains(&leaks.len()), "{}", leaks.len());
    assert!(leaks.iter().all(|(kind, at, _)| matches!(*kind, NOTE | SECOND_NOTE) && (at[0] + 20.).abs() < 4.01));
}

#[test]
fn moving_ends_the_music_and_a_music_punch_lasts_a_moment() {
    let mut p = dancing(1570, b"/dance");
    p.velocity = [20., 0.];
    frame(&mut p);
    assert_eq!(p.pose.state, AnimationState::Walk);
    let punch = |id: u16, kind: u8| {
        let mut p = wearing(HAND, id);
        p.pose.interact([0.; 2], false);
        p.pose.interaction.as_mut().unwrap().weapon.kind = kind;
        punched(&mut p);
        p
    };
    assert!(punch(9620, 0).pose.interaction.is_some());
    let mut p = punch(9620, crate::weapon_punch::MUSIC);
    assert_eq!(p.pose.emote(), Some(Emote::Dance));
    p.pose.clock += 1500;
    frame(&mut p);
    assert_eq!(p.pose.emote(), Some(Emote::Dance));
    p.pose.clock += 1;
    frame(&mut p);
    assert_eq!(p.pose.state, AnimationState::Idle);
    // A dance started by hand goes on.
    p.pose.act(b"/dance");
    p.pose.clock += 9000;
    frame(&mut p);
    assert_eq!(p.pose.emote(), Some(Emote::Dance));
}

#[test]
fn maracas_shake_in_turns() {
    let db = items();
    let mut p = dancing(MARACAS, b"/dance");
    // Up to the first hop (0.1 s) and its landing (0.4 s), but not the next (0.7 s).
    frames(&mut p, 33);
    let mut actors: BTreeMap<i32, Player> = [(1, p)].into();
    update(&mut actors, &db, DT);
    assert_eq!(actors[&1].pending_sounds, ["audio/3594.wav", "audio/clatter2.wav"]);
    let mut p = dancing(MARACAS, b"/dab");
    frames(&mut p, 33);
    assert_eq!(p.area.shakes, [false, true]);
    let mut p = dancing(0, b"/dance");
    frames(&mut p, 33);
    assert!(p.area.shakes.is_empty());
}

#[test]
fn loud_items_send_waves() {
    let waves = |p: &mut Player| {
        let list = shown(p);
        assert!(list.iter().all(|w| w.0 == SONIC_WAVE));
        list.into_iter().map(|w| w.1).collect::<Vec<_>>()
    };
    let mut p = dancing(PARTY_BLASTER, b"/dance");
    frames(&mut p, 55);
    assert_eq!(p.pose.body_frame, 17);
    let list = waves(&mut p);
    assert!(!list.is_empty() && list.iter().all(|at| *at == [12., -6.]));
    let mut p = wearing(BACK, FLOATING_SPEAKERS);
    p.pose.act(b"/dance2");
    frames(&mut p, 55);
    let list = waves(&mut p);
    assert!(!list.is_empty() && list.iter().all(|at| *at == [0., -32.]), "{list:?}");
    // The Dabstep shoes only join the dab, and only in its poses.
    let mut p = wearing(SHOES, DABSTEP_SHOES);
    p.pose.act(b"/dance");
    frames(&mut p, 300);
    assert!(waves(&mut p).is_empty());
    p.pose.act(b"/dab");
    frames(&mut p, 600);
    let list = waves(&mut p);
    assert!(!list.is_empty() && list.iter().all(|at| *at == [0.; 2]));
}

#[test]
fn some_shoes_keep_the_feet_down() {
    for id in STILL_FEET {
        let mut p = wearing(SHOES, id);
        p.pose.act(b"/dance");
        for _ in 0..60 {
            frame(&mut p);
            assert_eq!(p.pose.bob, [0.; 2]);
        }
    }
}

#[test]
fn sliding_down_a_flag_pole_spreads_the_arms() {
    let mut p = wearing(HAND, 0);
    (p.grounded, p.velocity) = (false, [0., 100.]);
    for _ in 0..60 {
        fall_over(&mut p, FLAG_POLE, false);
        frame(&mut p);
    }
    assert_eq!((p.pose.body_frame, p.pose.angles), (3, [115., 245.]));
    frames(&mut p, 10);
    assert_eq!(p.pose.body_frame, 2);
    fall_over(&mut p, FLAG_POLE, true);
    fall_over(&mut p, 2, false);
    frame(&mut p);
    assert_eq!(p.pose.body_frame, 2);
}

#[test]
fn mirage_platforms_pick_a_size_by_column_and_user() {
    assert_eq!([0, 2, 4, 6].map(|x| mirage(x, 0)), [1.25, 1.35, 1.45, 1.25]);
    assert_eq!([1, 3, 5].map(|x| mirage(x, 0)), [0.55, 0.65, 0.55]);
    assert_eq!((mirage(0, 5), mirage(1, 1)), (1.5, 0.6));
}

#[test]
fn avatars_grow_and_shrink_smoothly() {
    let mut world = crate::avatar::tests::scene().0;
    let mut p = wearing(HAND, 0);
    resize(&mut p, &world, 1.);
    assert_eq!(scale(&p), [1.; 2]);
    p.state[1] = 1 << 10;
    resize(&mut p, &world, 0.1);
    assert!((scale(&p)[0] - 0.8).abs() < 1e-5);
    resize(&mut p, &world, 1.);
    assert_eq!(scale(&p), [0.5; 2]);
    assert_eq!(place(&p, [110., 180.], [100., 200.]), [105., 190.]);
    p.state[1] = 0;
    p.clothing[HAND] = FATTENATOR;
    resize(&mut p, &world, 1.);
    assert_eq!(scale(&p), [1.25, 1.]);
    p.pose.squish();
    resize(&mut p, &world, 1.);
    assert_eq!(scale(&p), [1.5, 0.75]);
    // A platform comes before the other reasons.
    p.pose.state = AnimationState::Idle;
    let tile = crate::hazards::center_tile(&world, p.position, p.size).unwrap();
    let x = tile % world.width as usize;
    world.tiles[tile].foreground = MIRAGE_PLATFORM;
    p.user_id = Some(1);
    resize(&mut p, &world, 1.);
    assert_eq!(scale(&p), [mirage(x, 1); 2]);
    // The dead keep the size they had.
    p.dead = true;
    world.tiles[tile].foreground = 0;
    resize(&mut p, &world, 1.);
    assert_eq!(scale(&p), [mirage(x, 1); 2]);
}
