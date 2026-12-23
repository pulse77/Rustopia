//! The pictures here are blank: nothing in these tests has a right or wrong place for the piece.
use super::*;
use std::time::{Duration, Instant};

const CALL: &[u8] = b"onShowCaptcha";

fn string(text: &str) -> [Option<Variant>; 1] {
    [Some(Variant::String(text.as_bytes().to_vec()))]
}
fn no_download(_: &Picture) -> Result<Vec<u8>, String> {
    Err("no download expected".into())
}
fn blank(w: u32, h: u32) -> TextureData {
    TextureData {
        key: Default::default(),
        width: w,
        height: h,
        original_width: w,
        original_height: h,
        rgba: vec![255; (w * h * 4) as usize],
    }
}
fn pointer(at: [f32; 2], pressed: bool, released: bool) -> PlayerPointer {
    PlayerPointer { at: Some(at), pressed, released }
}
/// A drawn window, without the drawing.
fn shown() -> LoginPrompts {
    let layout = Layout::new([1024., 768.], [300., 200.], [50., 200.], [64., 64.], 50., 60.);
    let shown = Shown {
        picture: blank(300, 200),
        piece: blank(50, 200),
        progress: START,
        grab: None,
        opened: Some(0.),
        layout: Some(layout),
    };
    let puzzle = Puzzle { id: "some-id".into(), stage: Stage::Shown(Box::new(shown)) };
    LoginPrompts { puzzle: Some(puzzle), ..Default::default() }
}
fn view(prompts: &LoginPrompts) -> &Shown {
    match &prompts.puzzle.as_ref().unwrap().stage {
        Stage::Shown(shown) => shown,
        Stage::Loading(_) => panic!("still loading"),
    }
}
fn handle(prompts: &LoginPrompts) -> [f32; 2] {
    let shown = view(prompts);
    let r = shown.layout.unwrap().handle(shown.progress);
    [r.x + r.w * 0.5, r.y + r.h * 0.5]
}
fn wait(prompts: &mut LoginPrompts) -> Result<bool, String> {
    let end = Instant::now() + Duration::from_secs(5);
    loop {
        match prompts.tick() {
            Ok(false) if Instant::now() < end => std::thread::sleep(Duration::from_millis(1)),
            result => return result,
        }
    }
}

#[test]
fn a_captcha_without_the_puzzle_command_is_an_ordinary_dialog() {
    let mut prompts = LoginPrompts::default();
    let text = "add_label|big|A question|left\nadd_text_input|answer|Answer:||5|\nend_dialog|captcha||OK|";
    let opened = prompts.receive(CALL, &string(text), no_download).unwrap();
    assert_eq!(opened.as_deref(), Some(text.as_bytes()), "passed on unchanged");
    assert!(!prompts.open());
    assert_eq!(prompts.receive(CALL, &string(""), no_download), Ok(None));
    assert_eq!(prompts.receive(CALL, &[None], no_download), Ok(None));
    assert!(prompts.receive(CALL, &string("add_puzzle_captcha|a|b"), no_download).is_err());
    assert!(!prompts.open());
}

#[test]
fn a_captcha_dialog_needs_the_players_press_and_the_next_dialog_does_not() {
    let mut prompts = LoginPrompts::default();
    prompts.receive(CALL, &string("end_dialog|captcha||OK|"), no_download).unwrap();
    prompts.receive(b"OnDialogRequest", &[], no_download).unwrap();
    assert!(!prompts.may_answer("captcha"));
    prompts.pointer(&pointer([0., 0.], true, false), true);
    assert!(prompts.may_answer("captcha"));
    assert!(!prompts.may_answer("captcha"), "a press counts once");
    prompts.pointer(&pointer([0., 0.], true, false), true);
    prompts.pointer(&pointer([0., 0.], false, false), true);
    assert!(!prompts.may_answer("captcha"), "a press counts in its own frame");
    prompts.receive(b"OnDialogRequest", &[], no_download).unwrap();
    assert!(prompts.may_answer("popup"));
}

#[test]
fn the_rules_are_accepted_only_by_a_press_and_never_by_default() {
    let mut prompts = LoginPrompts::default();
    assert!(!prompts.rules_accepted);
    assert!(!prompts.may_answer(RULES));
    prompts.answered("popup");
    prompts.close();
    assert!(!prompts.rules_accepted);
    prompts.pointer(&pointer([0., 0.], true, false), true);
    assert!(prompts.may_answer(RULES));
    prompts.answered(RULES);
    assert!(prompts.rules_accepted);
}

#[test]
fn both_pictures_come_from_the_named_host_in_order() {
    let (sender, asked) = mpsc::channel();
    let sender = Mutex::new(sender);
    let mut prompts = LoginPrompts::default();
    let text = "add_puzzle_captcha|0/captcha/a.rttex|0/captcha/b.rttex|cdn.invalid|some-id|\nmore";
    let fetch = move |picture: &Picture| {
        let _ = sender.lock().unwrap().send(format!("{} {}", picture.host, picture.path));
        // One RGB pixel.
        let mut file = vec![0u8; 124];
        file[..6].copy_from_slice(b"RTTXTR");
        for at in [8, 12, 20, 24, 32, 100, 104] {
            file[at] = 1;
        }
        file[16..20].copy_from_slice(&5121u32.to_le_bytes());
        file[108] = 3;
        file.extend([9; 3]);
        Ok(file)
    };
    assert_eq!(prompts.receive(CALL, &string(text), fetch), Ok(None));
    assert!(prompts.open(), "covers the game while loading");
    assert_eq!(wait(&mut prompts), Ok(true));
    let asked: Vec<String> = asked.iter().collect();
    assert_eq!(asked, ["cdn.invalid 0/captcha/a.rttex", "cdn.invalid 0/captcha/b.rttex"]);
    assert_eq!(view(&prompts).progress, START);
    // Not drawn yet, so there is nothing to grab.
    assert!(prompts.pointer(&pointer([500., 400.], true, true), true).is_none());
}

#[test]
fn a_failed_download_closes_the_puzzle_and_names_nothing() {
    let mut prompts = LoginPrompts::default();
    let text = "add_puzzle_captcha|secret.rttex|b.rttex|cdn.invalid|some-id";
    prompts.receive(CALL, &string(text), |p| Err(format!("404 {}", p.path))).unwrap();
    let error = wait(&mut prompts).unwrap_err();
    assert!(!error.contains("secret") && !error.contains("some-id"));
    assert!(!prompts.open());
}

#[test]
fn nothing_is_sent_before_the_player_drags_and_lets_go() {
    let mut prompts = shown();
    assert_eq!(prompts.tick(), Ok(false));
    // A press elsewhere, then a drag over the handle.
    let at = handle(&prompts);
    assert!(prompts.pointer(&pointer([at[0], 1.], true, false), true).is_none());
    assert!(prompts.pointer(&pointer(at, false, false), true).is_none());
    assert!(prompts.pointer(&pointer(at, false, true), true).is_none());
    assert_eq!(view(&prompts).progress, START);
    // The window loses the focus while the handle is held.
    prompts.pointer(&pointer(at, true, false), true);
    prompts.let_go();
    assert!(prompts.pointer(&pointer(at, false, true), true).is_none());
    assert!(prompts.open());
    prompts.close();
    assert!(!prompts.open());
}

#[test]
fn the_handle_follows_the_pointer_inside_its_range_and_the_release_is_passed_on() {
    let mut prompts = shown();
    let at = handle(&prompts);
    let width = view(&prompts).layout.unwrap().track.w;
    prompts.pointer(&pointer(at, true, false), true);
    prompts.pointer(&pointer([at[0] + width * 0.2, at[1]], false, false), true);
    assert!((view(&prompts).progress - START - 0.2).abs() < 1e-4);
    prompts.pointer(&pointer([at[0] + width * 5., at[1]], false, false), true);
    assert_eq!(view(&prompts).progress, RANGE.1);
    prompts.pointer(&pointer([at[0] - width * 9., at[1]], false, false), true);
    assert_eq!(view(&prompts).progress, RANGE.0);
    let left = PlayerPointer { at: None, pressed: false, released: true };
    let Some(Release::Send(text)) = prompts.pointer(&left, true) else { panic!("no reply") };
    let start = "action|dialog_return\ndialog_name|puzzle_captcha_submit\ncaptcha_answer|";
    assert!(text.starts_with(start) && text.ends_with("|CaptchaID|some-id\n"));
    assert_eq!(text.lines().count(), 3);
    assert!(!prompts.open(), "one reply per puzzle");
    assert!(prompts.pointer(&left, true).is_none());
}

#[test]
fn a_release_after_the_connection_is_gone_sends_nothing() {
    let mut prompts = shown();
    let at = handle(&prompts);
    prompts.pointer(&pointer(at, true, false), true);
    let release = prompts.pointer(&pointer(at, false, true), false);
    assert!(matches!(release, Some(Release::TooLate)));
    assert!(!prompts.open());
}

#[test]
fn floats_are_written_like_a_cpp_stream() {
    for (value, text) in [
        (0.5, "0.5"),
        (0., "0"),
        (-0.25, "-0.25"),
        (1. / 3., "0.333333"),
        (100000., "100000"),
        (1000000., "1e+06"),
        (0.00001, "1e-05"),
    ] {
        assert_eq!(general(value), text);
    }
}

/// The window with blank pictures, for a look by eye: needs the installed game.
#[test]
#[ignore]
fn picture_of_the_puzzle_window() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../gameFiles/Growtopia v2-994");
    let game = std::path::PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap()).join("Growtopia");
    let mut res = Resources::load(&root).unwrap();
    for name in ART {
        res.load_art(name, &game, &game.join("cache"));
        assert!(res.textures.contains_key(name), "{name}");
    }
    let mut prompts = shown();
    let Stage::Shown(shown) = &mut prompts.puzzle.as_mut().unwrap().stage else { unreachable!() };
    shown.picture.rgba.chunks_exact_mut(4).for_each(|p| p.copy_from_slice(&[90, 150, 90, 255]));
    for size in [[1024, 768], [1920, 1080]] {
        let mut c = Canvas::new(size[0], size[1]);
        c.pixels.fill(90);
        prompts.draw(&mut c, &res, 9.);
        let file = format!("target/puzzle-window-{}.png", size[0]);
        c.write_png(std::path::Path::new(&file)).unwrap();
    }
}

#[test]
fn the_puzzle_window_and_its_help_fit_the_screen() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../gameFiles/Growtopia v2-994");
    if !root.is_dir() {
        return;
    }
    let res = Resources::load(&root).unwrap();
    for size in [[1024, 768], [1920, 1080], [1280, 720], [800, 600]] {
        let mut prompts = shown();
        prompts.draw(&mut Canvas::new(size[0], size[1]), &res, 9.);
        let panel = view(&prompts).layout.unwrap().panel;
        assert!(panel.y >= 0. && panel.y + panel.h <= size[1] as f32, "{panel:?} at {size:?}");
    }
}
