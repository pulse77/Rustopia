// SPDX-License-Identifier: MIT
use super::*;

/// A player at (1000, 500), bottom centre, about to punch 64 px to its right.
fn punching(kind: u8, worn: &[(usize, u16)]) -> Player {
    let mut p = crate::avatar::tests::scene().2;
    (p.size, p.position, p.facing_left) = ([20., 30.], [990., 470.], false);
    p.clothing = [0; 9];
    p.pending_sounds.clear();
    p.extra.punch_type = kind;
    for &(slot, id) in worn {
        p.clothing[slot] = id;
    }
    p.pose.angles = [0.; 2];
    p.pose.interact([1064., 486.], false);
    p.pose.interaction.as_mut().unwrap().weapon.kind = kind;
    p
}
fn items() -> ItemDatabase {
    crate::hazards::tests::database(12500)
}
fn describe(id: u16, text: &str) -> ItemDatabase {
    let mut db = items();
    db.records[usize::from(id)].extension_v11 = Some(text.as_bytes().to_vec());
    db
}
fn start(p: &mut Player, db: &ItemDatabase) -> Vec<Shot> {
    let kind = p.extra.punch_type;
    begin(p, db, kind, &mut Rand::seeded(1))
}
fn hear(p: &mut Player, db: &ItemDatabase, now_ms: u64) -> Option<Option<Cow<'static, str>>> {
    let kind = p.extra.punch_type;
    sound(kind, p, db, &mut Rand::seeded(1), now_ms)
}
fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.01
}

#[test]
fn customized_punches_are_read_as_the_original_reads_them() {
    let c = Custom::parse(
        b"ONPUNCHSTART;op_particle1:308;op_punch_pattern:1;op_params:10,-44;op_audio:audio/laser.wav;UPDATEPUNCH;up_face:04;up_arm1:-60;up_arm2:60",
    );
    assert!(c.starts && c.moves.updates && !c.moves.spins && !c.moves.hides);
    assert_eq!((c.particle, c.emitter, c.pattern, c.moves.face), (308, 0, 1, 4));
    assert_eq!((c.params, c.audio.as_str()), (vec![10., -44.], "audio/laser.wav"));
    assert_eq!(c.moves.arms, [Some(-60.), Some(60.)]);
    // Words the parser does not know do nothing.
    let c = Custom::parse(b"UP_ARM1Angle:-60;op_shoulder_offset:0;");
    assert_eq!(c, Custom::default());
}

#[test]
fn a_giving_growaxe_slashes_and_spins() {
    let text = "ONPUNCHSTART;op_particle1:109;op_params:0,0;op_audio:audio/slash.wav;UPDATEPUNCH;up_face:4;UP_SPINARM2";
    let db = describe(0x2a1c, text);
    let mut p = punching(111, &[(HAND, 0x2a1c)]);
    assert_eq!(hear(&mut p, &db, 1000), Some(Some("audio/slash.wav".into())));
    let shots = start(&mut p, &db);
    assert_eq!(shots.len(), 1);
    // The arm hangs down, so the hand is 6 px below the shoulder and 4 px ahead of it.
    assert_eq!(shots[0].kind, 109);
    assert!(close(shots[0].at[0], 997.) && close(shots[0].at[1], 494.), "{:?}", shots[0].at);
    assert!(pose(&mut p, &mut Rand::seeded(1), 0.1));
    assert!(close(p.pose.angles[1], 150.) && p.pose.angles[0] == 0.);
    assert_eq!(p.pose.body_frame, 4);
    // Nothing is described for this one.
    let mut p = punching(111, &[(HAND, 0x2a1d)]);
    assert_eq!(hear(&mut p, &db, 1000), Some(None));
    assert!(start(&mut p, &db).is_empty());
}

#[test]
fn thrown_weapons_leave_the_hand_and_trolls_aim() {
    let db = describe(0x1e38, "ONPUNCHSTART;op_particle2:193;UPDATEPUNCH;up_face:4;UP_SPINARM2;RFA_HIDEITEM");
    let mut p = punching(111, &[(HAND, 0x1e38)]);
    assert!(!hides_hand(&p));
    assert!(start(&mut p, &db).is_empty(), "a ParticleV2 emitter");
    let sent: Vec<_> = p.v2.once.iter().map(|e| (e.kind, e.single)).collect();
    assert_eq!(sent, [(193, true)]);
    assert!(hides_hand(&p));
    let db = describe(0x2490, "ONPUNCHSTART;op_particle1:143;op_params:16,-28;UPDATEPUNCH;up_face:4;OP_ARM2TARGET");
    for left in [false, true] {
        let mut p = punching(126, &[(SHOES, 0x2490)]);
        p.facing_left = left;
        p.pose.interaction.as_mut().unwrap().target = [if left { 936. } else { 1064. }, 486.];
        assert_eq!(start(&mut p, &db)[0].kind, 143);
        let arm = p.pose.angles[1];
        assert!((200. ..340.).contains(&arm), "the arm is raised ahead: {arm}");
        assert!(pose(&mut p, &mut Rand::seeded(1), 0.1));
        assert_eq!(p.pose.angles[1], arm, "and stays there");
    }
}

#[test]
fn medusa_fires_three_beams() {
    let text = "ONPUNCHSTART;op_particle1:358;op_punch_pattern:1;op_params:5,-26;UPDATEPUNCH;up_face:12;up_arm1:-60";
    let db = describe(MEDUSA_CROWN, text);
    let mut p = punching(119, &[(HAT, MEDUSA_CROWN)]);
    let shots = start(&mut p, &db);
    assert_eq!(shots.iter().map(|s| (s.kind, s.at)).collect::<Vec<_>>(), [
        (META_LASER, [992., 469.]),
        (META_LASER, [1005., 461.]),
        (META_LASER, [1015., 464.]),
    ]);
    assert!(pose(&mut p, &mut Rand::seeded(1), 0.1));
    assert_eq!((p.pose.body_frame, p.pose.angles), (12, [0.; 2]), "hats do not move the arms");
}

#[test]
fn sniper_rifles_stay_level() {
    for (arm, seat, to) in [
        (10., None, 80.),
        (90., None, 90.),
        (170., None, 100.),
        (200., None, 260.),
        (300., None, 280.),
        (200., Some(true), 100.),
        (270., Some(true), 90.),
        (300., Some(true), 80.),
        (20., Some(false), 260.),
        (90., Some(false), 270.),
        (120., Some(false), 280.),
        (50., Some(true), 80.),
    ] {
        assert_eq!(sniper_arm(arm, seat), to, "{arm} {seat:?}");
    }
}

#[test]
fn special_types_fire_their_own_particles() {
    let db = items();
    for (kind, worn, kinds) in [
        (8, (NECK, SHOULDER_CANNON), vec![0xf8, 0xf9]),
        (8, (NECK, 0), vec![]),
        (122, (HAT, 0), vec![0x122]),
        (128, (FACE, 0x2276), vec![0x13b, 0x137]),
        (128, (FACE, 0), vec![]),
        (134, (HAT, 0), vec![0x149]),
        (142, (HAT, 0), vec![0x15a]),
        (181, (HAT, 0), vec![CLAW_SLASH]),
        (3, (HAT, 0), vec![]),
    ] {
        let mut p = punching(kind, &[worn]);
        let shots = start(&mut p, &db);
        assert_eq!(shots.iter().map(|s| s.kind).collect::<Vec<_>>(), kinds, "{kind}");
        p.invisible = true;
        assert!(start(&mut p, &db).is_empty());
    }
    let mut p = punching(142, &[]);
    p.facing_left = true;
    assert_eq!(start(&mut p, &db)[0].kind, 0x159);
}

#[test]
fn streamers_sometimes_send_a_firework_up() {
    let (db, mut rand) = (items(), Rand::seeded(1));
    let mut fired = 0;
    for _ in 0..1000 {
        for s in begin(&mut punching(109, &[]), &db, 109, &mut rand) {
            assert!((0x25..=0x28).contains(&s.kind) && s.add.angle == -45.);
            fired += 1;
        }
    }
    assert!((20..120).contains(&fired), "{fired}");
    let mut p = punching(109, &[]);
    for _ in 0..100 {
        begin(&mut p, &db, 109, &mut rand);
    }
    assert!((80..100).contains(&p.v2.once.len()) && p.v2.once.iter().all(|e| e.kind == 0xb7));
}

#[test]
fn sounds_follow_the_type_and_the_item() {
    let mut db = items();
    for (kind, name) in [
        (109, "audio/gunshot.wav"),
        (149, "audio/ch_slash.wav"),
        (139, "audio/galac_mini.wav"),
        (178, "audio/fireball.wav"),
        (188, "audio/harp.wav"),
        (195, "audio/sheep_machine_gun2.wav"),
    ] {
        assert_eq!(hear(&mut punching(kind, &[]), &db, 1000), Some(Some(name.into())), "{kind}");
    }
    db.records[0x2a86].extra_file = b"audio/own.wav".to_vec();
    assert_eq!(hear(&mut punching(200, &[]), &db, 1000), Some(Some("audio/own.wav".into())));
    assert_eq!(hear(&mut punching(3, &[]), &db, 1000), None, "a plain gun");
    let mut p = punching(112, &[]);
    p.extra.audio_timer = 0;
    assert_eq!(hear(&mut p, &db, 1000), Some(Some("audio/ratatat.wav".into())));
    assert_eq!(hear(&mut p, &db, 1100), Some(None));
}

#[test]
fn each_type_moves_its_arms() {
    let mut rand = Rand::seeded(1);
    for (kind, arms) in [
        (120, [240., 0.]),
        (173, [270., 0.]),
        (188, [200., 200.]),
        (190, [0., 270.]),
        (197, [0., 257.7]),
    ] {
        let mut p = punching(kind, &[]);
        for _ in 0..60 {
            assert!(pose(&mut p, &mut rand, 0.016));
        }
        for (arm, to) in p.pose.angles.iter().zip(arms) {
            assert!((arm - to).abs() < 1., "{kind}: {:?}", p.pose.angles);
        }
    }
    assert!(!pose(&mut punching(3, &[]), &mut rand, 0.016));
}

#[test]
fn speaking_hats_scratch_two_times_in_three() {
    let mut rand = Rand::seeded(1);
    let mut worn = [0; 9];
    assert!(!(0..100).any(|_| claws(&worn, &mut rand)));
    worn[HAT] = 0xe98;
    let hits = (0..3000).filter(|_| claws(&worn, &mut rand)).count();
    assert!((1800..2200).contains(&hits), "{hits}");
}
