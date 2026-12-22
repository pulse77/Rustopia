// SPDX-License-Identifier: MIT
use super::*;

const BANNER: &str = "add_image_button||interface/large/banner.rttex|bannerlayout|||\n";

fn script(banner: &str, extra: &str) -> String {
    format!(
        "add_label|big|Daily Reward|left|\n{banner}{extra}add_button|claimbutton|Claim|noflags|0|0|\n\
         add_button|resetclaim|Reset|noflags|0|0|\nadd_button|other|Other|noflags|0|0|\n\
         end_dialog|daily|Close||\n"
    )
}
fn dialog(text: &str) -> Dialog {
    Dialog::parse_for_profile(text.as_bytes(), crate::protocol::ProtocolVersion::Modern562).unwrap()
}
fn opened(text: &str) -> (DailyReward, Dialog) {
    let (mut menu, dialog) = (DailyReward::default(), dialog(text));
    assert!(menu.open(text.as_bytes(), &dialog));
    (menu, dialog)
}
fn button(dialog: &Dialog, name: &str) -> usize {
    dialog.records.iter().position(|r| button_name(r) == Some(name)).unwrap()
}

#[test]
fn an_enabled_claim_sends_its_own_packet() {
    let (mut menu, dialog) = opened(&script(BANNER, "add_countdown|Day 3|x|enable|\n"));
    assert!(matches!(&dialog.records[menu.banner().unwrap()], Record::Image { path, .. } if path.ends_with("banner.rttex")));
    assert_eq!(menu.countdowns, ["Day 3"]);
    let claim = button(&dialog, "claimbutton");
    assert!(!menu.greyed(claim));
    assert_eq!(menu.click(&dialog, claim), Click::Send("action|claimdailyreward\n"));
    assert!(!menu.active());
}

#[test]
fn reset_sends_its_own_packet_and_other_buttons_stay_ordinary() {
    let (mut menu, dialog) = opened(&script(BANNER, "add_countdown|Day 3|x|disable|\n"));
    assert_eq!(menu.click(&dialog, button(&dialog, "other")), Click::Ordinary);
    assert_eq!(menu.click(&dialog, 0), Click::Ordinary);
    assert_eq!(menu.click(&dialog, 999), Click::Ordinary);
    assert!(menu.active());
    assert_eq!(
        menu.click(&dialog, button(&dialog, "resetclaim")),
        Click::Send("action|resetclaimdailyreward\n")
    );
}

#[test]
fn a_greyed_claim_takes_no_click() {
    for state in ["", "add_countdown|a|x|disable|\n", "add_countdown|a|x|enabled|\n", "add_countdown|a\n", "add_countdown\n"] {
        let (mut menu, dialog) = opened(&script(BANNER, state));
        let claim = button(&dialog, "claimbutton");
        assert!(menu.greyed(claim), "{state}");
        assert_eq!(menu.click(&dialog, claim), Click::Nothing);
        assert!(menu.active());
    }
}

#[test]
fn the_last_countdown_line_decides() {
    let lines = "add_countdown|a|x|enable\nadd_countdown||x|disable\n";
    let (menu, dialog) = opened(&script(BANNER, lines));
    assert_eq!(menu.countdowns, ["a", ""]);
    assert!(menu.greyed(button(&dialog, "claimbutton")));
    let lines = "add_countdown|a|x|disable\nadd_countdown|b|x|enable\n";
    let (menu, dialog) = opened(&script(BANNER, lines));
    assert!(!menu.greyed(button(&dialog, "claimbutton")));
}

#[test]
fn without_a_banner_the_buttons_are_dead() {
    let named = "add_image_button|news|interface/large/banner.rttex|bannerlayout|||\n";
    for banner in ["", named] {
        let (mut menu, dialog) = opened(&script(banner, "add_countdown|a|x|enable|\n"));
        assert!(menu.active() && menu.banner().is_none() && menu.countdowns.is_empty());
        for name in ["claimbutton", "resetclaim"] {
            assert_eq!(menu.click(&dialog, button(&dialog, name)), Click::Nothing);
        }
        assert!(!menu.active());
    }
}

#[test]
fn a_longer_name_claims_but_does_not_reset() {
    let text = script(BANNER, "add_countdown|a|x|enable|\n")
        .replace("|claimbutton|", "|claimbutton2|")
        .replace("|resetclaim|", "|resetclaim2|");
    let (mut menu, dialog) = opened(&text);
    assert_eq!(menu.click(&dialog, button(&dialog, "resetclaim2")), Click::Nothing);
    assert_eq!(menu.click(&dialog, button(&dialog, "claimbutton2")), Click::Send(CLAIM));
}

#[test]
fn a_second_request_is_ignored_while_open() {
    let text = script(BANNER, "add_countdown|a|x|enable|\n");
    let (mut menu, first) = opened(&text);
    let before = menu.clone();
    assert!(!menu.open(b"add_countdown|b|x|disable", &first));
    assert_eq!(menu, before);
    menu.close();
    assert!(!menu.active() && menu.open(text.as_bytes(), &first));
}

#[test]
fn malformed_text_is_bounded() {
    let (mut menu, dialog) = (DailyReward::default(), dialog(&script(BANNER, "")));
    let mut text = b"\xff\xfe|\nadd_countdownx|a|x|enable\n||||\n".to_vec();
    text.extend(format!("add_countdown|{}|x|enable\n", "w".repeat(5000)).bytes());
    text.extend("add_countdown|a|x|enable\n".repeat(100).bytes());
    assert!(menu.open(&text, &dialog));
    assert_eq!(menu.countdowns, vec!["a"; MAX_LABELS]);
}

#[test]
fn the_label_shrinks_with_its_width() {
    // A made-up font: the text is 200 wide and 60 high at full size.
    let measure = |scale: f32| [200. * scale, 60. * scale];
    let near = |label: Label, x: f32, y: f32, scale: f32| {
        assert!((label.x - x).abs() < 0.01 && (label.y - y).abs() < 0.01, "{label:?}");
        assert!((label.scale - scale).abs() < 0.0001, "{label:?}");
    };
    near(place([800., 100.], false, measure).unwrap(), 350., 72.5, 0.75);
    near(place([800., 100.], true, measure).unwrap(), 370., 80., 0.45);
    near(place([400., 100.], false, measure).unwrap(), 166.6667, 75., 0.5);
    assert!(place([200., 100.], false, measure).is_none());
    assert!(place([0., 100.], false, measure).is_none());
    assert!(place([f32::NAN, 100.], false, measure).is_none());
}

#[test]
fn only_one_turns_the_tutorial_mode_on() {
    for value in [0, 2, 3, u32::MAX] {
        assert_eq!(ScreenMode::from_value(value), ScreenMode::Normal);
    }
    let mode = ScreenMode::from_value(1);
    assert!(mode.resets_panels() && !ScreenMode::Normal.resets_panels());
    for part in [Part::TopPanel, Part::RightButtons, Part::EventButtons, Part::InventoryHandle] {
        assert!(!mode.shows(part) && ScreenMode::Normal.shows(part));
    }
    for part in [Part::Inventory, Part::ChatLog, Part::TouchControls] {
        assert!(mode.shows(part) && ScreenMode::Normal.shows(part));
    }
}

/// The countdown at two window sizes. Needs the supplied game files.
#[test]
#[ignore]
fn picture_of_the_countdown() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../gameFiles/Growtopia v2-994");
    let res = Resources::load(&root).unwrap();
    for (w, h) in [(1024, 768), (1600, 900)] {
        let unit = (w as f32 / 1024.).min(h as f32 / 768.);
        let mut c = Canvas::new(w, h);
        for (row, text) in ["12h 30m", ""].iter().enumerate() {
            let (menu, _) = opened(&script(BANNER, &format!("add_countdown|{text}|x|enable\n")));
            let banner = Rect {
                x: 60. * unit,
                y: (100. + 200. * row as f32) * unit,
                w: 900. * unit,
                h: 110. * unit,
            };
            c.rect(banner, [40, 90, 140, 255]);
            let before = c.pixels.clone();
            menu.draw(&mut c, &res, banner, unit);
            assert!(before != c.pixels, "{text:?} drew nothing");
        }
        c.write_png(std::path::Path::new(&format!("target/daily-reward-{w}.png"))).unwrap();
    }
}
