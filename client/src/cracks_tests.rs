// SPDX-License-Identifier: MIT
use super::*;
use std::time::Duration;

fn damage(source: i32) -> TileDamage {
    TileDamage { amount: 1, expires: Duration::from_secs(4), source, ..TileDamage::default() }
}
fn shown(d: &TileDamage, h: f32) -> Vec<(String, [i32; 2])> {
    let named = |_: u16| Some("game/named.rttex");
    pictures(d, h, 1_000, &named).iter().map(|p| (p.sheet.to_string(), p.cell)).collect()
}
fn one(source: i32, h: f32) -> (String, [i32; 2]) {
    let mut all = shown(&damage(source), h);
    assert_eq!(all.len(), 1, "{source}");
    all.remove(0)
}

#[test]
fn a_fist_leaves_the_ordinary_cracks() {
    for source in [-1, 0, 2, 9999] {
        assert_eq!(one(source, 0.99), (CRACK.into(), [0, 0]));
        assert_eq!(one(source, 0.1), (CRACK.into(), [3, 0]));
    }
    assert_eq!(pictures(&damage(0), 0.5, 0, &|_| None)[0].alpha, 128);
}

#[test]
fn items_with_a_picture_of_their_own_move_on_with_the_damage() {
    for (source, sheet, fresh, broken) in [
        (10406, P6, [0, 6], [2, 6]),
        (10676, P7, [1, 1], [4, 1]),
        (11324, P9, [28, 3], [30, 3]),
        (12404, P10, [6, 4], [9, 4]),
        (12870, "game/named.rttex", [11, 7], [14, 7]),
        (13324, P10, [24, 18], [27, 18]),
        (14026, LARGE11, [12, 12], [15, 12]),
        (14148, P11, [0, 9], [3, 9]),
    ] {
        assert_eq!(one(source, 0.95), (sheet.into(), fresh), "{source}");
        assert_eq!(one(source, 0.05), (sheet.into(), broken), "{source}");
    }
}

#[test]
fn some_count_the_hits_and_lie_on_the_cracks() {
    let d = TileDamage { hits: 6, ..damage(13494) };
    assert_eq!(shown(&d, 0.5), [(CRACK.into(), [1, 0]), (P10.into(), [4, 26])]);
    assert_eq!(shown(&TileDamage { hits: 7, ..damage(13710) }, 0.5), [(P10.into(), [12, 29])]);
}

#[test]
fn a_tile_an_item_does_not_know_stays_clean() {
    for source in [YOYO, GARUDA, SCARF, MAGIC, WINGS, SICKLES] {
        let mut d = damage(source.into());
        assert!(shown(&d, 0.5).is_empty(), "{source}");
        d.mark = Some((source, 1));
        assert!(!shown(&d, 0.5).is_empty(), "{source}");
        d.mark = Some((2, 1));
        assert!(shown(&d, 0.5).is_empty(), "{source}");
    }
    let ring = TileDamage { mark: Some((ZODIAC_RING as u16, 6)), ..damage(ZODIAC_RING) };
    assert_eq!(shown(&ring, 0.5), [(P8.into(), [9, 8])]);
}

#[test]
fn a_shattered_tile_has_other_cracks() {
    let shattered = |source| TileDamage { shattered: true, ..damage(source) };
    assert_eq!(shown(&shattered(SHATTERER), 0.5), [(SHATTERED.into(), [1, 0])]);
    assert_eq!(shown(&shattered(12404), 0.5), [(CRACK.into(), [1, 0])]);
    assert_eq!(shown(&shattered(MINOKAWA), 0.5), [(P10.into(), [19, 2])]);
}

#[test]
fn three_items_add_a_picture_that_moves() {
    assert_eq!(shown(&damage(10442), 0.5)[1], (P6.into(), [14, 8]));
    let all = pictures(&damage(10578), 0.5, 3_500, &|_| None);
    assert_eq!((all[1].cell, all[1].alpha), ([11, 12], 127));
}

#[test]
fn a_file_says_what_stays_below_its_stamp() {
    let read = |body: &str| {
        let xml = format!("<ItemRenderer name=\"x\"><Data><TileStampData>{body}</TileStampData></Data></ItemRenderer>");
        crate::item_renderer::Renderer::read(&xml).unwrap().stamp
    };
    let set = |name: &str, value: &str| format!("<Set name=\"{name}\">{value}</Set>");
    assert!(read(&set("FrameCount", "4")).is_none());
    let text = [set("FileName", "game/a.rttex"), set("EndFrame", "12,15"), set("FrameCount", "4")].concat();
    let stamp: &'static TileStamp = Box::leak(Box::new(read(&text).unwrap()));
    // It counts only where the item has no picture in the program.
    let with = |source| TileDamage { stamp: Some(stamp), ..damage(source) };
    assert_eq!(shown(&with(12404), 0.5), [("game/a.rttex".into(), [10, 15])]);
    assert_eq!(shown(&with(10676), 0.5), [(P7.into(), [2, 1])]);
    let text = [
        set("RenderObjectName", "b"),
        set("RenderDefaultCracks", "true"),
        "<Sprites><Sprite fname=\"game/b.rttex\" scale=\"1.5,1\"><Animation animTime=\"100\"><Frame>7,19</Frame><Frame>8,19</Frame></Animation></Sprite>\
         <Sprite fname=\"game/b.rttex\" scale=\"1.5,1\"><Animation animTime=\"100\"><Frame>9,19</Frame></Animation></Sprite></Sprites>"
            .into(),
    ]
    .concat();
    let stamp: &'static TileStamp = Box::leak(Box::new(read(&text).unwrap()));
    let d = TileDamage { stamp: Some(stamp), ..damage(0) };
    let all = pictures(&d, 0.9, 100, &|_| None);
    assert_eq!((all.len(), all[1].cell, all[1].offset), (2, [8, 19], [-8., 0.]));
    assert_eq!(pictures(&d, 0.1, 100, &|_| None)[1].cell, [9, 19]);
}

#[test]
fn installed_stamps_are_read() {
    let Some(stamp) = installed("RidingRobot.xml") else { return };
    assert_eq!((stamp.cell, stamp.count, stamp.offset, stamp.cracks), ([27, 21], 4, [0., -22.], true));
    let flames = installed("VolcanicGauntlets.xml").unwrap();
    assert_eq!((flames.sprites.len(), flames.sprites[3].frames.len()), (4, 4));
    assert!(effect(flames.object.as_deref().unwrap()).is_some());
}
fn installed(name: &str) -> Option<&'static TileStamp> {
    crate::item_renderer::installed(name.as_bytes())?.stamp.as_ref()
}
