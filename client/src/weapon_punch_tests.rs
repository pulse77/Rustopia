use super::*;

/// A player at (1000, 500), bottom centre, about to punch 64 px to its right.
fn punching(kind: u8, hand: u16) -> Player {
    let mut p = crate::avatar::tests::scene().2;
    (p.size, p.position, p.facing_left) = ([20., 30.], [990., 470.], false);
    p.clothing = [0; 9];
    p.pending_sounds.clear();
    p.extra.punch_type = kind;
    p.clothing[5] = hand;
    p.pose.interact([1064., 480.], false);
    p
}
fn start(p: &mut Player) -> Vec<Shot> {
    begin(p, &crate::hazards::tests::database(5667), &mut Rand::seeded(1), 1000)
}
fn kinds(shots: &[Shot]) -> Vec<i32> {
    shots.iter().map(|s| s.kind).collect()
}

#[test]
fn a_plain_punch_only_swishes() {
    let mut p = punching(0, 0);
    assert!(start(&mut p).is_empty());
    assert_eq!(p.pending_sounds, ["audio/punch_miss.wav"]);
    assert!(p.pose.stretched().is_some());
    assert!(update(&mut p, &mut Rand::seeded(1), 0.016).is_empty());
}

#[test]
fn weapons_fire_from_the_arm_towards_the_target() {
    let mut p = punching(3, 0);
    let shots = start(&mut p);
    assert_eq!(kinds(&shots), [0xf, 0x10]);
    let muzzle = shots[0].at;
    // 16 px along the shot from the shoulder at (993, 486), and 4 px above it.
    assert!((muzzle[0] - 1008.6).abs() < 0.5 && (muzzle[1] - 480.7).abs() < 0.5, "{muzzle:?}");
    assert!((shots[0].add.value - 55.4).abs() < 0.5);
    assert_eq!(p.pending_sounds, ["audio/gunshot.wav"]);
    assert!(p.pose.stretched().is_none(), "no stretched fist");
    for (kind, shots) in [
        (5, vec![0x1e, 0x1e, 0x1e, 0x1e, 0x1e, 0x10]),
        (8, vec![0xa, 0xb]),
        (10, vec![0x34, 0x35, 0x35, 0x35, 0x35, 0x35]),
        (20, vec![0x54, 0x55, 0x54, 0x55]),
        (30, vec![0x6e]),
        (44, vec![0x85, 0x86]),
        (53, vec![0x93]),
        (62, vec![0xa0]),
    ] {
        assert_eq!(kinds(&start(&mut punching(kind, 0))), shots, "{kind}");
    }
}

#[test]
fn hands_and_packs_choose_the_punch() {
    let mut p = punching(0, 0x6d4);
    for (pack, kind) in [(0x6d2, 19), (0x7a8, 28), (0xac6, 48), (0x2146, 125)] {
        p.clothing[6] = pack;
        assert_eq!(effective(&p), kind);
    }
    p.clothing = [0; 9];
    p.clothing[4] = 0x10c0;
    assert_eq!(effective(&p), 53);
    p.extra.punch_type = 18;
    assert_eq!(effective(&p), 18);
    p.clothing[4] = 0;
    p.extra.punch_type = 3;
    // Without particles the gun is only a fist.
    p.state[0] = 0x10000;
    assert_eq!(effective(&p), 0);
    p.extra.punch_type = 72;
    assert_eq!(effective(&p), 72);
}

#[test]
fn flames_burn_for_a_fifth_of_a_second() {
    let mut p = punching(19, 0);
    assert!(start(&mut p).is_empty());
    let mut rand = Rand::seeded(1);
    let mut count = 0;
    let mut frames = 0;
    while p.pose.interaction.is_some() {
        let shots = update(&mut p, &mut rand, 0.01);
        assert!(shots.iter().all(|s| s.kind == 0x2b));
        count += shots.len();
        frames += 1;
        assert!(frames < 100);
    }
    assert!((9..=11).contains(&count), "{count}");
    assert!((25..=26).contains(&frames), "{frames}");
}

#[test]
fn every_punch_type_ends_and_keeps_finite_shots() {
    for kind in 0..=255u8 {
        for left in [false, true] {
            let mut p = punching(kind, 0);
            p.facing_left = left;
            let mut rand = Rand::seeded(7);
            let mut shots = begin(&mut p, &crate::hazards::tests::database(5667), &mut rand, 1000);
            for _ in 0..60 {
                shots.extend(update(&mut p, &mut rand, 0.016));
            }
            assert!(shots.iter().all(|s| s.at.iter().all(|v| v.is_finite()) && s.add.angle.is_finite()));
            assert!(p.pose.interaction.is_none() || p.pose.stretched().is_some(), "{kind} never ends");
            assert!(p.pose.angles.iter().all(|a| a.is_finite()));
        }
    }
}

#[test]
fn a_worn_sound_replaces_the_weapon_s_own() {
    let mut p = punching(8, 0);
    p.extra.weapon_sfx[0] = "audio/custom.wav".into();
    start(&mut p);
    assert_eq!(p.pending_sounds, ["audio/custom.wav"]);
}

#[test]
fn transmuted_clothes_look_like_their_link() {
    let links = crate::avatar::parse_links("98:100,200:300;98:5,7:8|60");
    assert_eq!(links, [(98, 100), (200, 300), (7, 8)]);
    let mut p = punching(0, 0);
    p.clothing = [0, 200, 0, 0, 0, 98, 7, 9, 0];
    p.extra.links = links;
    assert_eq!(p.looks(), [0, 300, 0, 0, 0, 100, 8, 9, 0]);
    assert_eq!(p.clothing[5], 98);
    assert!(crate::avatar::parse_links(";|x:y,").is_empty());
}

#[test]
fn some_plain_starts_still_have_a_pose() {
    for (kind, face) in [(85, 4), (133, 4), (162, 4), (166, 4), (175, 4), (182, 4), (183, 4), (199, 4)] {
        let mut p = punching(kind, 0);
        assert!(start(&mut p).is_empty(), "{kind}");
        assert_eq!(p.pending_sounds, ["audio/punch_miss.wav"], "{kind}");
        assert!(p.pose.stretched().is_none(), "{kind}");
        update(&mut p, &mut Rand::seeded(1), 0.016);
        assert_eq!(p.pose.body_frame, face, "{kind}");
    }
    // The Lightning Ball strikes from around the head.
    let mut p = punching(133, 0);
    start(&mut p);
    let shots = update(&mut p, &mut Rand::seeded(1), 0.016);
    assert_eq!(kinds(&shots), [0x147, 0x148]);
    let [x, y] = shots[1].at;
    assert!((1000. ..1018.).contains(&x) && (461. ..=468.).contains(&y), "{x} {y}");
}

#[test]
fn two_pets_breathe_only_what_clothes_make_of_it() {
    for kind in [206, 229] {
        for (face, flames) in [(0, vec![]), (0x1390, vec![0xed])] {
            let mut p = punching(kind, 0);
            p.clothing[4] = face;
            begin(&mut p, &crate::hazards::tests::database(5667), &mut Rand::seeded(1), 1000);
            assert_eq!(kinds(&update(&mut p, &mut Rand::seeded(1), 0.016)), flames, "{kind} {face:x}");
        }
    }
}

#[test]
fn the_shoulder_of_a_bigger_avatar_is_higher() {
    let p = punching(3, 0);
    let mut rand = Rand::seeded(1);
    let mut s = stance(&p, [1064., 480.], &mut rand);
    assert_eq!(s.shoulder(), [993., 486.]);
    s.scale = [2.; 2];
    assert_eq!(s.shoulder(), [986., 472.]);
}
#[test]
fn a_gun_in_the_hand_chooses_its_own_type() {
    for (hand, sent, kind) in [(0x1cee, 0, 97), (0x24ea, 5, 97), (0x20f0, 0, 123), (0x20f6, 0, 123), (11240, 237, 227), (11240, 0, 0)] {
        let mut p = punching(sent, hand);
        assert_eq!(effective(&p), kind, "{hand}");
        p.state[0] |= 0x10000;
        assert_eq!(effective(&p), 0);
    }
}
