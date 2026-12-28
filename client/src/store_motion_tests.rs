use super::*;

const PAGE: &str = "add_button|lock|Lock|sheet.rttex|A lock.|0|0|50|\n";

fn shop() -> Store {
    Store::parse(PAGE)
}
fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.001
}

#[test]
fn curves_start_and_end_in_place() {
    for name in [
        "INTERPOLATE_LINEAR",
        "INTERPOLATE_SMOOTHSTEP",
        "INTERPOLATE_EASE_TO",
        "INTERPOLATE_EASE_FROM",
        "INTERPOLATE_EASE_TO_QUARTIC",
        "INTERPOLATE_EASE_FROM_QUARTIC",
        "INTERPOLATE_BOUNCE_TO",
    ] {
        let ease = Ease::named(name);
        assert!(near(ease.at(0.), 0.) && near(ease.at(1.), 1.), "{name}");
        assert!(near(ease.at(-3.), 0.) && near(ease.at(9.), 1.), "{name}");
    }
    assert!(near(Ease::To.at(0.5), 0.75));
    assert!(near(Ease::From.at(0.5), 0.25));
    assert!(near(Ease::ToQuartic.at(0.5), 0.9375));
    assert!(near(Ease::BounceTo.at(0.5), 0.765_625), "between the first two bounces");
    assert_eq!(Ease::named("nonsense"), Ease::Linear);
}

#[test]
fn a_shop_unfolds_once_and_folds_away() {
    let mut motion = Motion::default();
    let store = shop();
    let open = Some((&store, Purse::default(), 7.));
    assert_eq!(motion.update(open, true, 10.), Some(Sound::Open));
    let view = motion.view();
    assert_eq!((view.shade, view.panel, view.scroll), (0, 0., 0.));
    assert_eq!(unfolded(600., view.panel), 21.);
    assert!(motion.moving());

    // The scroll area is unfolded 100 ms before the panel.
    assert_eq!(motion.update(open, false, 10.95), None);
    let view = motion.view();
    assert!(near(view.scroll, 1.) && view.panel < 1.);
    assert_eq!(view.shade, 125);

    // Another tab restarts the page's own animations but not the panel's.
    assert_eq!(motion.update(open, true, 12.), None);
    assert!(near(motion.view().panel, 1.) && motion.view().page_ms == 0.);
    assert!(!motion.moving());

    assert_eq!(motion.update(None, false, 13.), Some(Sound::Close));
    assert_eq!(motion.closing().unwrap().0.scroll, 7.);
    assert_eq!(motion.update(None, false, 13.225), None);
    let (_, view) = motion.closing().unwrap();
    assert!((view.panel - 0.75).abs() < 0.01, "EASE_FROM half-way through 450 ms");
    motion.update(None, false, 13.51);
    assert!(motion.closing().is_none() && !motion.moving());
}

#[test]
fn the_popup_fades_both_ways() {
    let mut motion = Motion::default();
    let mut store = shop();
    motion.update(Some((&store, Purse::default(), 0.)), true, 0.);
    store.click(0);
    assert!(store.popup_open());
    motion.update(Some((&store, Purse::default(), 0.)), false, 5.);
    assert_eq!(motion.view().popup, PopupView { shade: 0, panel: 0., button: 0. });
    motion.update(Some((&store, Purse::default(), 0.)), false, 5.31);
    let popup = motion.view().popup;
    assert!(near(popup.panel, 1.) && popup.button < 0.2, "the button comes later");
    motion.update(Some((&store, Purse::default(), 0.)), false, 5.7);
    assert_eq!(motion.view().popup, PopupView::default());
    assert_eq!(motion.view().popup.shade, 178);

    store.close_popup();
    motion.update(Some((&store, Purse::default(), 0.)), false, 6.);
    let (ghost, popup) = motion.popup_closing().unwrap();
    assert!(ghost.store.popup_open(), "the closed popup is still drawn");
    assert!(near(popup.panel, 1.));
    motion.update(Some((&store, Purse::default(), 0.)), false, 6.45);
    let (_, popup) = motion.popup_closing().unwrap();
    assert!(popup.shade == 0 && popup.panel > 0.);
    motion.update(Some((&store, Purse::default(), 0.)), false, 6.6);
    assert!(motion.popup_closing().is_none());
}

#[test]
fn fading_mixes_with_what_was_there() {
    let mut c = Canvas::new(4, 1);
    c.fill([100, 100, 100, 255]);
    let all = Rect { x: 0., y: 0., w: 4., h: 1. };
    let left = Rect { w: 2., ..all };
    faded(&mut c, left, 0.5, |c| c.rect(all, [200, 0, 100, 255]));
    assert_eq!(c.pixels[..4], [150, 50, 100, 255]);
    assert_eq!(c.pixels[12..], [200, 0, 100, 255], "outside the faded area");
    faded(&mut c, Rect { x: -50., y: -50., w: 10., h: 10. }, 0.5, |_| {});
}

#[test]
fn a_short_press_clicks_and_a_long_one_scrolls() {
    let mut drag = Drag::default();
    drag.press(100.);
    assert!(!drag.moved(80.), "20 pixels are still a click");
    assert!(drag.release());
    assert!(!drag.release(), "only once");

    let (mut drag, mut scroll) = (Drag::default(), 50.);
    drag.press(100.);
    assert!(drag.moved(60.));
    assert!(drag.update(&mut scroll, 1000., 0.02));
    assert!(near(scroll, 56.), "15% of 40 pixels in one 20 ms step: {scroll}");
    assert!(!drag.release());
    for _ in 0..400 {
        drag.update(&mut scroll, 1000., 0.02);
    }
    assert!((scroll - 110.).abs() < 0.1, "the glide adds up to 1.5 times the drag: {scroll}");
    assert!(!drag.update(&mut scroll, 1000., 0.02), "and ends");
}

#[test]
fn scrolling_stays_on_the_page() {
    let (mut drag, mut scroll) = (Drag::default(), 5.);
    drag.wheel(1.);
    drag.update(&mut scroll, 300., 0.02);
    assert_eq!(scroll, 0.);
    drag.stop();
    drag.wheel(-3.);
    for _ in 0..200 {
        drag.update(&mut scroll, 300., 0.02);
    }
    assert!((scroll - 100.).abs() < 0.1, "a wheel step is worth 100 pixels: {scroll}");
    drag.wheel(-1.);
    drag.update(&mut scroll, 40., 5.);
    assert_eq!(scroll, 40., "a long frame or a shorter page");
    drag.update(&mut scroll, -10., 0.02);
    assert_eq!(scroll, 0.);
}

/// docs/evidence/inventory-scroll: the bag of the running 5.63 game, with real wheel and pointer
/// messages. A message acts on the update after the one it was sent in.
#[test]
fn drag_moves_like_the_recorded_5_63_inventory() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../docs/evidence/inventory-scroll/native-5.63.json");
    let file: serde_json::Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    let number = |v: &serde_json::Value| v.as_f64().unwrap() as f32;
    let info = &file["info"];
    let limit = -number(&info["bounds"][1]);
    let top = number(&info["pos"][1]);
    let inside = top..top + number(&info["size"][1]);
    for (name, run) in file["runs"].as_object().unwrap() {
        let rows = run["rows"].as_array().unwrap();
        let (mut drag, mut scroll) = (Drag::default(), -number(&rows[0][1]));
        for (i, row) in rows.iter().enumerate().skip(1) {
            for event in run["events"].as_array().unwrap().iter().filter(|e| e[0].as_u64() == Some(i as u64 - 1)) {
                let y = number(&event[3]);
                match event[1].as_str().unwrap() {
                    "wheel" => drag.wheel(y),
                    "press" => drag.press(y),
                    "release" => _ = drag.release(),
                    // The original drops moves outside the panel.
                    _ if inside.contains(&y) => _ = drag.moved(y),
                    _ => {}
                }
            }
            drag.update(&mut scroll, limit, number(&row[0]) / 50.);
            assert!((scroll + number(&row[1])).abs() < 0.05, "{name} update {i}: {scroll} native {}", row[1]);
        }
    }
}
