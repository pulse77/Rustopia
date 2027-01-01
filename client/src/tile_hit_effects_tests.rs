// SPDX-License-Identifier: MIT
//! Regression tests for the emitters of hit and broken blocks (5.63 `1403bd030`, `1403bf840`).
use super::*;

const AT: [f32; 2] = [336., 176.];

fn wearing(slot: usize, id: u16) -> By {
    let mut by = By { feet: [300., 192.], ..By::default() };
    by.looks[slot] = id;
    by
}
fn punching(mut by: By, punch: u8) -> By {
    (by.punch, by.started) = (punch, started(punch, &by.looks, by.flags, by.may_2019));
    by
}
fn dirt() -> Struck {
    Struck { foreground: 2, background: 14, at: AT, ..Struck::default() }
}
fn hit(by: By) -> Shown {
    damaged(&by, &dirt(), 4., &mut Rand::seeded(3))
}
fn broke(by: By) -> Shown {
    destroyed(&by, &dirt(), Some(0x1122_33ff), 0, &mut Rand::seeded(3))
}
fn kinds(shown: &Shown) -> Vec<u32> {
    shown.bursts.iter().map(|b| b.emit.kind).collect()
}

#[test]
fn ordinary_items_leave_it_to_the_older_particles() {
    for slot in 0..9 {
        for id in [0, 18, 65535] {
            for shown in [hit(wearing(slot, id)), broke(wearing(slot, id))] {
                assert!(shown.older && shown.bursts.is_empty());
            }
        }
    }
}

#[test]
fn items_with_their_own_effect_replace_the_smoke() {
    for (slot, id, hits, breaks) in [
        (HAND, 6110, vec![0x40], vec![0x4, 0x41, 0x42]),
        (HAND, 7044, vec![0x68], vec![0x6b, 0x69, 0x6a]),
        (HAND, 7650, vec![0xb1], vec![0xb4, 0xb2, 0xb3]),
        (CHEST, 7192, vec![0x79], vec![0x7a]),
        (FACE, 7402, vec![0xa1, 0xa1], vec![0x90, 0x91, 0x92]),
    ] {
        let (hit, broke) = (hit(wearing(slot, id)), broke(wearing(slot, id)));
        assert_eq!((kinds(&hit), kinds(&broke)), (hits, breaks), "{id}");
        assert!(!hit.older && !broke.older, "{id}");
        assert!(hit.bursts.iter().chain(&broke.bursts).all(|b| b.emit.at == AT));
    }
    // A Scimitar of light adds to the smoke of a hit.
    let shown = hit(wearing(HAND, 9120));
    assert_eq!((kinds(&shown), shown.older), (vec![0x11a], true));
}

#[test]
fn some_effects_need_the_punch_that_starts_them() {
    let by = wearing(HAND, 10722);
    assert!(hit(by).bursts.is_empty());
    assert_eq!(kinds(&hit(punching(by, 196))), [0x2c8, 0x2ca, 0x2cb]);
    assert_eq!(kinds(&broke(punching(by, 196))), [0x2cc]);
    // A plain look punches like an empty hand.
    let plain = By { flags: PLAIN, ..by };
    assert!(hit(punching(plain, 196)).bursts.is_empty());
    let water = hit(punching(By::default(), 210));
    assert_eq!((water.bursts[0].count, water.bursts[0].emit.angle), (Some(10), 360.));
}

#[test]
fn a_disguised_player_shows_nothing() {
    let by = By { quiet: true, ..wearing(HAND, 6110) };
    assert_eq!(hit(by), Shown::default());
    assert_eq!(broke(by), Shown::default());
}

#[test]
fn the_ultra_pinata_bursts() {
    let tile = Struck { foreground: 10294, pinata: true, ..dirt() };
    let rand = &mut Rand::seeded(3);
    let shown = damaged(&By::default(), &tile, 0., rand);
    assert_eq!(kinds(&shown), [0x231]);
    assert!(!shown.bursts[0].emit.sound && shown.bursts[0].emit.angle == 3.);
    let shown = destroyed(&By::default(), &tile, None, 0, rand);
    assert_eq!(kinds(&shown), [0x231; 8]);
    assert!(shown.older);
}

#[test]
fn broken_blocks_leave_pieces_in_their_colour() {
    let shown = broke(wearing(HAND, 4840));
    assert_eq!(kinds(&shown), [0x5; 6]);
    for burst in &shown.bursts {
        assert_eq!(burst.emit.tint, [0x33, 0x22, 0x11].map(|c| c as f32 / 255.));
        assert!((0..2).all(|i| (burst.emit.at[i] - AT[i]).abs() <= 4.));
    }
}

#[test]
fn zodiac_signs() {
    for (month, day, sign) in [
        (3, 20, 11),
        (3, 21, 0),
        (4, 19, 0),
        (4, 20, 1),
        (12, 21, 8),
        (12, 22, 9),
        (1, 19, 9),
        (1, 20, 10),
        (2, 19, 11),
        (0, 5, 0),
    ] {
        assert_eq!(zodiac(month, day), sign, "{day}.{month}.");
    }
    let shown = destroyed(&wearing(HAND, 11158), &dirt(), None, 5, &mut Rand::seeded(1));
    assert_eq!(shown.bursts[0].cell, Some([7, 8]));
}

#[test]
fn a_mark_stays_until_the_tile_heals_or_breaks() {
    let by = punching(By::default(), 226);
    let shown = hit(by);
    assert_eq!(kinds(&shown), [0x382, 0x384]);
    assert_eq!(shown.bursts[1].lasts, Some(4.5));
    let (mut stamps, mut system) = (Stamps::default(), System::default());
    stamps.show(&mut system, &shown, AT, false);
    assert_eq!(stamps.list.len(), 1);
    stamps.tick(&mut system, 4.4);
    assert_eq!(stamps.list.len(), 1);
    stamps.tick(&mut system, 0.2);
    assert!(stamps.list.is_empty());
    stamps.show(&mut system, &shown, AT, false);
    stamps.show(&mut system, &Shown::default(), [0.; 2], true);
    assert_eq!(stamps.list.len(), 1);
    stamps.show(&mut system, &Shown::default(), AT, true);
    assert!(stamps.list.is_empty());
}

#[test]
fn the_dragon_charm_bursts_in_the_colour_of_its_dragon() {
    let by = By { dragon: 1, ..punching(wearing(8, 10246), 175) };
    let shown = hit(by);
    let burst = shown.bursts.iter().find(|b| b.emit.kind == 0x214).expect("a burst");
    assert!(matches!(burst.cell, Some([1 | 2, 2])), "{:?}", burst.cell);
}
