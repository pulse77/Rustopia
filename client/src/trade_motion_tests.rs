// SPDX-License-Identifier: MIT
use super::*;

const fn ms(v: u64) -> Duration {
    Duration::from_millis(v)
}

#[test]
fn a_box_goes_up_and_back_once() {
    let mut bobs = Bobs::default();
    assert_eq!(bobs.offset(true, 1, ms(5)), 0.);
    bobs.press(true, 1, ms(1000));
    for (at, want) in [(1000, 0.), (1050, -5.), (1100, -10.), (1150, -5.), (1200, 0.), (9000, 0.)] {
        assert!((bobs.offset(true, 1, ms(at)) - want).abs() < 0.01, "{at}");
    }
    assert_eq!(bobs.offset(false, 1, ms(1100)), 0.);
    assert_eq!(bobs.offset(true, 0, ms(1100)), 0.);
}

#[test]
fn a_moving_box_does_not_start_again() {
    let mut bobs = Bobs::default();
    bobs.press(false, 3, ms(0));
    bobs.press(false, 3, ms(100));
    assert!((bobs.offset(false, 3, ms(100)) + 10.).abs() < 0.01);
    bobs.press(false, 3, ms(200));
    assert!((bobs.offset(false, 3, ms(300)) + 10.).abs() < 0.01);
    bobs.press(false, 4, ms(0));
    assert_eq!(bobs.offset(false, 4, ms(100)), 0.);
}

#[test]
fn boxes_are_found_from_where_they_are_drawn() {
    for [w, h] in [[1024., 768.], [1920., 1080.], [800., 900.]] {
        let s = (w / 1024_f32).min(h / 768.);
        for slot in 0..4 {
            for (mine, panel) in [(true, 10. * s), (false, w - 378. * s)] {
                let x = panel + (10. + 80. * slot as f32) * s;
                let rect = Rect { x, y: 0., w: 78. * s, h: 78. * s };
                assert_eq!(box_of(rect, [w, h]), Some((mine, slot)));
            }
        }
    }
    assert_eq!(box_of(Rect { x: 0., y: 0., w: 1., h: 1. }, [0., 0.]), None);
}

#[test]
fn a_closed_window_fades_for_400_ms() {
    assert_eq!(closing_alpha(ms(50), ms(50)), Some(1.));
    assert!((closing_alpha(ms(50), ms(250)).unwrap() - 0.5).abs() < 0.001);
    assert_eq!(closing_alpha(ms(50), ms(450)), None);
    assert_eq!(faded([1, 2, 3, 200], 0.5), [1, 2, 3, 100]);
}

#[test]
fn prices_and_clicks_follow_the_original_rules() {
    assert!(!prices_shown(194));
    assert!(prices_shown(195));
    assert!(box_clicks(true, 0) && box_clicks(true, 2) && box_clicks(false, 2));
    assert!(!box_clicks(false, 0));
}
