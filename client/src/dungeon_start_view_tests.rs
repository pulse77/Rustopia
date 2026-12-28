use super::*;
use crate::{
    auction::tests::database,
    dungeon_start::tests::{FULL, opened},
};

fn game() -> Option<std::path::PathBuf> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../gameFiles/Growtopia v2-994");
    root.is_dir().then_some(root)
}
fn scene(items: &ItemDatabase) -> Scene<'_> {
    Scene { items, world: None, unix: 100, time: 0., device: 1. }
}

#[test]
fn a_countdown_rounds_up_and_ends() {
    let at = Duration::from_millis;
    assert_eq!(countdown(at(5_000), at(4_001)).as_deref(), Some("1s"));
    assert_eq!((countdown(at(5_000), at(5_000)), countdown(at(5_000), at(9_000))), (None, None));
}

#[test]
fn the_banner_of_the_server_is_loaded() {
    let window = opened(r#"{"BannerPath":"interface/large/other.rttex","Challenges":[]}"#);
    assert!(window.art().iter().any(|name| name == "interface/large/other.rttex"));
    assert!(DungeonStart::default().art().is_empty());
}

#[test]
fn the_window_stays_on_the_screen() {
    let Some(root) = game() else { return };
    let res = Resources::load(&root).unwrap();
    let items = database();
    for size in [[1024, 768], [1920, 1080], [640, 360]] {
        for unfolded in [false, true] {
            let mut window = opened(FULL);
            if unfolded {
                window.click(Click::Info);
                (0..5).for_each(|index| _ = window.click(Click::Fold(index)));
            }
            let mut c = Canvas::new(size[0], size[1]);
            let mut seen = Vec::new();
            for _ in 0..60 {
                let list = window.draw(&mut c, &res, &scene(&items), &mut |_, _, _| {});
                assert_eq!(list[0].1, Click::Nothing);
                assert!(c.clip.is_none());
                for (r, click) in list {
                    let inside = r.x >= -1. && r.y >= -1. && r.x + r.w <= size[0] as f32 + 1.;
                    assert!(inside && r.y + r.h <= size[1] as f32 + 1., "{click:?} at {size:?}");
                    seen.push(click);
                }
                window.wheel(-1.);
            }
            for click in [Click::Close, Click::Info, Click::Start, Click::Invite, Click::BuyScroll, Click::League] {
                assert!(seen.contains(&click), "{click:?} at {size:?}");
            }
            assert!(seen.contains(&Click::Fold(4)) && !seen.contains(&Click::BuyPass));
            for index in 0..5 {
                assert_eq!(seen.contains(&Click::Challenge(index)), unfolded && index != 3, "{index} at {size:?}");
            }
        }
    }
}

#[test]
fn a_disabled_start_cannot_be_clicked() {
    let Some(root) = game() else { return };
    let res = Resources::load(&root).unwrap();
    let items = database();
    let mut c = Canvas::new(1024, 768);
    let mut window = opened(r#"{"DisableStart":true,"Challenges":[]}"#);
    let list = window.draw(&mut c, &res, &scene(&items), &mut |_, _, _| {});
    assert!(!list.iter().any(|(_, click)| *click == Click::Start));
    assert!(list.iter().any(|(_, click)| *click == Click::BuyPass), "no pass yet");
}

/// The start window with everything unfolded, and the league table. Needs the game files.
#[test]
#[ignore]
fn picture_of_the_dungeon_windows() {
    let mut res = Resources::load(&game().unwrap()).unwrap();
    let items = database();
    let mut window = opened(FULL);
    for name in window.art() {
        let file = crate::storage::game_files(&name).find(|path| path.is_file());
        if let Some(Ok(texture)) = file.map(crate::assets::load_texture) {
            res.textures.insert(name, texture);
        }
    }
    (0..5).for_each(|index| _ = window.click(Click::Fold(index)));
    for name in ["top", "bottom", "league"] {
        let mut c = Canvas::new(1024, 768);
        c.rect(rect(0., 0., 1024., 768.), [90, 200, 235, 255]);
        window.draw(&mut c, &res, &scene(&items), &mut |_, _, _| {});
        c.write_png(std::path::Path::new(&format!("target/dungeon-{name}.png"))).unwrap();
        if name == "top" {
            window.wheel(-100.);
        } else {
            window.click(Click::League);
            let json = crate::dungeon_leaderboard::tests::answer(45, 55);
            let rows = [Some(crate::network::wire::Variant::String(json))];
            window.receive("OnDungeonRankData", &rows, window.now).unwrap();
        }
    }
}
