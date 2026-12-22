use super::*;

const FIG: Figure = Figure { center: 100., bottom: 200., tint: [255; 4], shadow: false, ms: 0 };

fn wearing(artifact: u16, slot: usize, item: u16) -> Player {
    let mut p = crate::avatar::tests::scene().2;
    p.clothing = [0; 9];
    p.clothing[slot] = item;
    p.custom.other = artifact;
    (p.facing_left, p.state) = (false, [0; 2]);
    p
}
fn draw(p: &Player, list: &str, ms: u64) -> Vec<Sprite<'static>> {
    layers(list, p, Figure { ms, ..FIG })
}
fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.01
}
/// The only picture: its cell, place from the feet and size.
fn one(p: &Player, list: &str, ms: u64) -> ([u32; 2], [f32; 2], f32) {
    let all = draw(p, list, ms);
    assert_eq!(all.len(), 1, "{list} at {ms}");
    (all[0].cell, [all[0].anchor[0] - 100., all[0].anchor[1] - 200.], all[0].scale[0])
}

#[test]
fn artifacts_match_one_item_each() {
    for (item, low, high) in [
        (3236, &[5126, 5128][..], &[5130, 5132, 5134][..]),
        (3790, &[5144, 5146], &[5148, 5150, 5152]),
        (4778, &[5162, 5164], &[5166, 5168, 5170]),
        (310, &[5180, 5182], &[5184, 5186, 5188]),
        (3124, &[7168, 7170], &[7172, 7174, 9212]),
    ] {
        for group in [low, high] {
            for &artifact in group {
                assert_eq!(resonance(artifact, item), Some(group[0]), "{artifact}");
                assert_eq!(resonance(artifact, 2), None);
                assert!(!sheets(artifact).is_empty(), "{artifact}");
            }
        }
    }
    assert_eq!(resonance(5126, 3790), None);
    assert_eq!(resonance(0, 3236), None);
}

#[test]
fn robes_visors_and_monocles_replace_the_ordinary_picture() {
    for (artifact, slot, item, list, first, second) in [
        (5126, CHEST, 3236, "RenderChestItem", [3, 0], [4, 0]),
        (5134, CHEST, 3236, "RenderChestItem", [5, 0], [6, 0]),
        (5146, FACE, 3790, "RenderFaceItem", [2, 1], [2, 1]),
        (5148, FACE, 3790, "RenderFaceItem", [3, 1], [0, 2]),
        (5180, FACE, 310, "RenderFaceItem", [1, 2], [1, 2]),
        (5184, FACE, 310, "RenderFaceItem", [2, 2], [3, 2]),
    ] {
        let mut p = wearing(artifact, slot, item);
        p.pose.head = [0.; 2];
        assert!(replaces(&p, slot), "{artifact}");
        assert_eq!(one(&p, list, 0), (first, [0.; 2], 1.), "{artifact}");
        assert_eq!(one(&p, list, 350).0, second, "{artifact}");
        p.facing_left = true;
        assert!(draw(&p, list, 0)[0].flipped);
        p.clothing[slot] = 2;
        assert!(!replaces(&p, slot) && draw(&p, list, 0).is_empty());
    }
    let mut p = wearing(5180, FACE, 310);
    p.pose.head = [1., 2.];
    assert_eq!(one(&p, "RenderFaceItem", 0).1, [1., 2.]);
}

#[test]
fn the_whip_changes_in_the_hand_and_grows_a_vine() {
    let p = wearing(5162, HAND, 4778);
    assert_eq!(whip(&p), Some((HANDS, [0, 7])));
    assert!(!replaces(&p, HAND));
    assert!(draw(&p, "RenderBehind", 0).is_empty());
    let p = wearing(5166, HAND, 4778);
    assert_eq!(one(&p, "RenderBehind", 200), ([1, 4], [0.; 2], 1.));
    let p = wearing(5166, HAND, 0);
    assert!(whip(&p).is_none() && draw(&p, "RenderBehind", 0).is_empty());
}

#[test]
fn stones_circle_the_wearer() {
    for (artifact, cell, up, side, front) in [
        (5132, [9, 13], 26., 16.97, 0.45),
        (5150, [12, 13], 32., 14.14, 0.5625),
        (5168, [11, 13], 16., 16.97, 0.84375),
        (5186, [24, 1], 24., 14.14, 0.28125),
        (7174, [5, 5], 26., 16.97, 0.45),
    ] {
        let p = wearing(artifact, 0, 0);
        assert!(draw(&p, "RenderBehind", 250).is_empty());
        let (at, place, size) = one(&p, "RenderInFront", 250);
        assert_eq!((at, place[1]), (cell, -up), "{artifact}");
        assert!(close(place[0], side) && close(size, front), "{artifact} {place:?} {size}");
        // Half a turn later it is behind, on the other side and smaller.
        assert!(draw(&p, "RenderInFront", 1250).is_empty());
        let (_, place, size) = one(&p, "RenderBehind", 1250);
        assert!(close(place[0], -side) && size < front, "{artifact}");
    }
    let p = wearing(5150, 0, 0);
    assert!(close(draw(&p, "RenderInFront", 500)[0].angle, 45.));
}

#[test]
fn stones_need_a_visible_wearer_and_follow_the_seat() {
    let mut p = wearing(5132, 0, 0);
    for fig in [Figure { shadow: true, ..FIG }, Figure { tint: [255, 255, 255, 0xe0], ..FIG }] {
        assert!(layers("RenderInFront", &p, fig).is_empty());
    }
    (p.position, p.size) = ([326., 0.], [20., 30.]);
    (p.extra.seat.sitting, p.extra.seat.tile, p.extra.seat.item) = (true, [10, 0], 0);
    // The avatar's middle is at 336, the one of the tile too.
    assert_eq!(one(&p, "RenderInFront", 0).1, [0., -34.]);
    p.position[0] = 330.;
    p.extra.seat.item = THEATER_SEAT;
    assert_eq!(one(&p, "RenderInFront", 0).1, [-4., -30.]);
}

#[test]
fn shards_follow_the_measured_places() {
    // The places the original classes drew at 20000 and 21000 ms.
    let mut p = wearing(SHARDS, 0, 0);
    let behind = draw(&p, "RenderBehind", 20_000);
    assert_eq!(behind.iter().map(|s| s.cell).collect::<Vec<_>>(), [[10, 11], [4, 11], [4, 11]]);
    for (s, at) in behind.iter().zip([[1.29, -46.], [-17.32, -10.33], [17.32, -10.33]]) {
        assert!(close(s.anchor[0] - 100., at[0]) && close(s.anchor[1] - 200., at[1]), "{:?}", s.anchor);
    }
    assert!(close(behind[1].scale[0], 0.4375));
    assert_eq!(draw(&p, "RenderBehind", 21_100).len(), 1);
    let front = draw(&p, "RenderInFront", 21_100);
    assert_eq!((front.len(), front[0].cell), (2, [3, 11]));
    p.state[0] = 1 << 16;
    assert!(draw(&p, "RenderBehind", 20_000).is_empty());
}

#[test]
fn the_orb_of_time_changes_the_soul_orb() {
    let orb = || vec![sprite("orb", [6, 4], [10., 20.], 1, [255; 4])];
    let mut p = wearing(7170, HAND, SOUL_ORB);
    p.pose.angles = [0.; 2];
    let one = soul_orb(&p, SOUL_ORB, 160, orb());
    assert_eq!((one.len(), one[0].asset, one[0].cell, one[0].anchor), (1, ORBS, [1, 6], [10., 20.]));
    p.custom.other = 7172;
    let two = soul_orb(&p, SOUL_ORB, 0, orb());
    assert_eq!((two.len(), two[0].cell, two[1].cell), (2, [0, 6], [2, 6]));
    // The hand is at (10, 15); the arm hangs down.
    assert!(close(two[0].anchor[0], 15.) && close(two[0].anchor[1], 19.), "{:?}", two[0].anchor);
    assert_eq!(two[1].anchor, [10., 20.]);
    // Without an Orb of Time, or for the Magic Stones, nothing changes.
    assert_eq!(soul_orb(&p, 9356, 0, orb()), orb());
    p.custom.other = 5126;
    assert_eq!(soul_orb(&p, SOUL_ORB, 0, orb()), orb());
}
