// SPDX-License-Identifier: MIT
use super::*;

fn text(value: &str) -> Option<Variant> {
    Some(Variant::String(value.into()))
}
fn open(name: &str, page: &str) -> GuidePopups {
    let mut guide = GuidePopups::default();
    let todo = guide.receive(name, &[text(page)], false).unwrap();
    assert_eq!(todo, [Do::Sound("audio/dialog_open.wav")]);
    guide
}
fn send(value: &str) -> Vec<Do> {
    vec![Do::Send(value.into())]
}

const HELP: &str = "add_button|https://example.com/a|Moving|interface/large/help_buttons.rttex|How to walk|1|2|\n\
    add_button|short\nset_description_text|Pick a video\n";
const HUB: &str = "community_hub_type|community_wotd\n\
    add_tab_button|community_wotd|Worlds|interface/large/btn.rttex|Best worlds|0|3|0\n\
    add_tab_button|community_videos|Videos|interface/large/btn.rttex|Videos to see|0|4|0\n\
    add_tab_button|too|short\n\
    add_welcome_image|x|y|interface/large/w.rttex|||\n\
    add_cmmnty_wotd_bttn|OPENWORLD|Start|cache/a.rttex|Nice|0|0|START\n\
    add_cmmnty_ft_wrld_bttn|first|One<CR>Two|x|||\n\
    add_cmmnty_ft_wrld_bttn|second|Site|x|https://example.com|Open?\n\
    add_commnty_growtorial_bttn|file:///c:/x|Bad|a.rttex|No|0|0|\n";

#[test]
fn camera_locks_now_or_in_the_next_world() {
    let mut guide = GuidePopups::default();
    let call = |lock, next| {
        let v = |x, y| Some(Variant::Vec2([x, y]));
        [Some(Variant::Int(lock)), v(100.4, 63.5), v(1.5, 1.5), Some(Variant::Int(next))]
    };
    guide.receive("OnFTUECameraLock", &call(1, 0), false).unwrap();
    assert_eq!(guide.camera.focus(), Some([100., 64.]));
    assert_eq!(guide.camera.zoom(2.), Some(3.));
    guide.receive("OnFTUECameraLock", &call(0, 0), false).unwrap();
    assert_eq!((guide.camera.focus(), guide.camera.zoom(2.)), (None, None));

    guide.receive("OnFTUECameraLock", &call(1, 1), false).unwrap();
    assert_eq!(guide.camera.focus(), None);
    assert_eq!(guide.camera.enter_world(2.), Some(3.));
    assert_eq!(guide.camera.focus(), Some([100., 64.]));
    // The world after that is an ordinary one again.
    assert_eq!(guide.camera.enter_world(2.), None);
    assert_eq!(guide.camera.focus(), None);
}

#[test]
fn broken_camera_numbers_are_harmless() {
    let mut guide = GuidePopups::default();
    let bad = Some(Variant::Vec2([f32::NAN, f32::INFINITY]));
    guide.receive("OnFTUECameraLock", &[Some(Variant::Int(1)), bad.clone(), bad], false).unwrap();
    assert_eq!(guide.camera.focus(), Some([0., 0.]));
    assert!(guide.camera.zoom(2.).unwrap() > 0.);
}

#[test]
fn tutorial_popup_answers_once() {
    let mut guide = GuidePopups::default();
    assert!(guide.receive("ShowStartFTUEPopup", &[text("Hi")], false).is_err());
    assert!(!guide.is_open());
    guide.receive("ShowStartFTUEPopup", &[text("Hi"), text("Play")], false).unwrap();
    assert!(guide.is_open());
    assert_eq!(guide.click(Click::Back), []);
    assert_eq!(guide.click(Click::ClosePopup), send("ftue_start_popup_close"));
    assert_eq!(guide.click(Click::ClosePopup), []);
    assert!(!guide.is_open());
}

#[test]
fn security_button_follows_the_account() {
    let mut guide = GuidePopups::default();
    assert!(guide.offers_security(true, 200));
    assert!(!guide.offers_security(false, 200));
    assert!(!guide.offers_security(true, 0x22));
    guide.receive("SetHasAccountSecured", &[Some(Variant::Int(1))], false).unwrap();
    assert!(!guide.offers_security(true, 200));
}

#[test]
fn help_lists_videos_and_asks_before_a_link() {
    let mut guide = open("OnHelpRequest", HELP);
    let window = guide.window.as_ref().unwrap();
    assert_eq!((window.rows.len(), window.description.as_str()), (1, "Pick a video"));
    assert_eq!(guide.click(Click::Row(0)), [Do::Link("https://example.com/a".into())]);
    let window = guide.window.as_ref().unwrap();
    assert_eq!((window.selected, window.description.as_str()), (Some(0), "How to walk"));
    assert_eq!(guide.click(Click::Row(9)), []);
    assert_eq!(guide.escape(), [Do::Sound("audio/dialog_close.wav")]);
    assert!(!guide.is_open());
}

#[test]
fn help_does_not_open_over_a_dialog() {
    let mut guide = GuidePopups::default();
    assert_eq!(guide.receive("OnHelpRequest", &[text(HELP)], true).unwrap(), []);
    assert!(!guide.is_open());
    // An open help window is filled again, without the sound.
    let mut guide = open("OnHelpRequest", HELP);
    assert_eq!(guide.receive("OnHelpRequest", &[text("")], true).unwrap(), []);
    assert!(guide.window.as_ref().unwrap().rows.is_empty());
}

#[test]
fn hub_reads_its_records() {
    let guide = open("OnCommunityHubRequest", HUB);
    let window = guide.window.as_ref().unwrap();
    assert_eq!((window.tabs.len(), window.rows.len()), (2, 5));
    assert_eq!(window.description, "Best worlds");
    assert!(matches!(&window.rows[2], Row::Featured { text, .. } if text == "One\nTwo``"));
    assert!(guide.art().contains(&"interface/large/w.rttex".to_string()));
}

#[test]
fn hub_clicks() {
    let mut guide = open("OnCommunityHubRequest", HUB);
    assert_eq!(guide.click(Click::Tab(1)), send("action|communitytabs\ntype|community_videos\n"));
    assert_eq!(guide.tab, "community_videos");
    assert_eq!(guide.click(Click::Row(0)), []);
    let reply = "action|dialog_return\ndialog_name|\nbuttonClicked|first\n\n";
    assert_eq!(guide.click(Click::Row(2)), send(reply));
    assert_eq!(guide.click(Click::Row(3)), [Do::Link("https://example.com".into())]);
    // Only websites are offered.
    assert_eq!(guide.click(Click::Row(4)), []);
    assert_eq!(guide.click(Click::Row(1)), [Do::Join("START".into())]);
    assert!(!guide.is_open());
}

#[test]
fn hub_back_goes_to_friends_or_to_the_named_page() {
    let mut guide = open("OnCommunityHubRequest", HUB);
    assert_eq!(guide.click(Click::Back)[1..], send("action|friends\ndelay|500\n"));
    let mut guide = open("OnCommunityHubRequest", "set_back_target|community_main\n");
    assert_eq!(guide.click(Click::Back)[1..], send("action|communitytabs\ntype|community_main\n"));
}

#[test]
fn world_lists_are_dialogs() {
    let mut guide = GuidePopups::default();
    let page = "community_hub_type|communityworlds_toprated\nadd_label|big|Top|left|\nend_dialog|a|b|c|\n";
    let todo = guide.receive("OnCommunityHubRequest", &[text(page)], false).unwrap();
    assert_eq!(todo, [Do::Dialog("add_label|big|Top|left|\nend_dialog|a|b|c|\n".into())]);
    assert!(!guide.is_open());
}

#[test]
fn windows_fit_the_screen() {
    for size in [[800., 600.], [1024., 768.], [1920., 1080.], [2560., 1440.]] {
        for kind in [Kind::Help, Kind::Hub] {
            let at = Layout::new(kind, size);
            for r in [at.panel, at.note, at.back] {
                assert!(r.x >= 0. && r.x + r.w <= size[0], "{r:?} at {size:?}");
                assert!(r.y >= 0. && r.y + r.h <= size[1], "{r:?} at {size:?}");
            }
            assert!(at.back.x >= at.note.x + at.note.w);
        }
    }
}

/// The three windows. Needs the supplied game files.
#[test]
#[ignore]
fn picture_of_the_guide_windows() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../gameFiles/Growtopia v2-994");
    let mut res = Resources::load(&root).unwrap();
    let mut popup = GuidePopups::default();
    popup.receive("ShowStartFTUEPopup", &[text("Welcome to Growtopia!"), text("Start")], false).unwrap();
    for (name, mut guide) in
        [("popup", popup), ("help", open("OnHelpRequest", HELP)), ("hub", open("OnCommunityHubRequest", HUB))]
    {
        let mut c = Canvas::new(1024, 768);
        c.rect(Rect { x: 0., y: 0., w: 1024., h: 768. }, [90, 200, 235, 255]);
        for art in guide.art() {
            res.load_art(&art, &root, &root);
        }
        guide.draw(&mut c, &res, 0.);
        guide.draw(&mut c, &res, 5.);
        c.write_png(std::path::Path::new(&format!("target/guide-{name}.png"))).unwrap();
    }
}
