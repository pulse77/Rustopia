// SPDX-License-Identifier: MIT
use super::*;

fn wearing(worn: &[(usize, u16)]) -> Player {
    let mut p = crate::avatar::tests::scene().2;
    p.clothing = [0; 9];
    for &(slot, id) in worn {
        p.clothing[slot] = id;
    }
    p
}

#[test]
fn some_clothes_punch_only_once_they_have_transformed_their_wearer() {
    for (kind, slot, item, bit) in [
        (BY_CHEST, CHEST, 11554, 20),
        (BY_CHEST, CHEST, 13220, 20),
        (BY_CHEST, CHEST, 12650, 23),
        (BY_CHEST, CHEST, 13896, 23),
        (BY_SHOES, SHOES, 14070, 28),
    ] {
        let mut p = wearing(&[(slot, item)]);
        assert_eq!(change(&p, kind), 0, "{item}");
        p.body.may_2019 = 1 << bit;
        assert_eq!(change(&p, kind), kind, "{item}");
        assert_eq!(change(&p, 3), kind, "the transformation takes over any punch");
        p.body.may_2019 = 0;
        p.clothing[SHIRT] = STEALTH_DEVICE;
        assert_eq!(change(&p, kind), STEALTH, "{item}");
    }
}

#[test]
fn a_transformation_chooses_its_type() {
    let mut p = wearing(&[]);
    for (bit, kind) in [(20, 248), (21, 237), (23, 248), (25, 237), (26, 241), (27, 246), (28, 244)] {
        p.body.may_2019 = 1 << bit;
        assert_eq!(change(&p, 0), kind, "{bit}");
    }
    p.body.may_2019 = 0;
    assert_eq!((change(&p, 0), change(&p, 8)), (0, 8));
}

#[test]
fn seats_and_single_items() {
    let mut p = wearing(&[(HAND, 13414)]);
    assert_eq!((change(&p, 0), change(&p, 3)), (237, 3));
    p = wearing(&[(HAND, 13934), (SHIRT, STEALTH_DEVICE)]);
    assert_eq!(change(&p, 237), 167);
    p.extra.seat.sitting = true;
    assert_eq!(change(&p, 237), 237);
    for kind in [167, 190, 205, 225, 232] {
        assert_eq!(change(&p, kind), 0);
    }
    p = wearing(&[(SHOES, 13498)]);
    assert_eq!(change(&p, 244), 244);
    p.extra.seat.sitting = true;
    assert_eq!(change(&p, 244), 0);
    p = wearing(&[(CHEST, 13630), (FACE, 0x10c0)]);
    assert_eq!(change(&p, 248), 0);
}

#[test]
fn a_few_clothes_change_only_the_pose() {
    assert_eq!(pose(&wearing(&[(PANTS, 12392)]), 167), 0);
    assert_eq!(pose(&wearing(&[(HAND, 11542), (SHIRT, STEALTH_DEVICE)]), 237), 167);
    assert_eq!(pose(&wearing(&[(HAND, 11542)]), 237), 237);
}
