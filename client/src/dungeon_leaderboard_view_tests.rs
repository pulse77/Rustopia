use super::*;
use crate::{
    auction::tests::database,
    auction_page::Scene,
    dungeon_leaderboard::tests::answer,
    dungeon_start::tests::opened,
    network::wire::Variant,
    render::{Canvas, Resources},
};

#[test]
fn numbers_get_separators_and_other_texts_stay() {
    assert_eq!((number("12345"), number("-"), number("")), ("12,345".into(), "-".into(), String::new()));
}

#[test]
fn zones_colour_the_rows() {
    let (mut board, _) = Leaderboard::open(String::new(), 1, Duration::ZERO);
    board.receive(&answer(1, 200), &[], Duration::ZERO).unwrap();
    assert_eq!((board.sign(20), board.sign(160), board.sign(50)), ([true, false], [false, true], [false, false]));
    let colours = [20, 21, 50, 160, 161].map(|place| board.colour(place)[0]);
    assert_eq!(colours, [139, 104, 171, 104, 177]);
    // Alone in a league, no sign is shown.
    board.players = 1;
    assert_eq!(board.sign(1), [false, false]);
}

#[test]
fn the_table_stays_on_the_screen() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../gameFiles/Growtopia v2-994");
    if !root.is_dir() {
        return;
    }
    let res = Resources::load(&root).unwrap();
    let items = database();
    let scene = Scene { items: &items, world: None, unix: 100, time: 0., device: 1. };
    for size in [[1024, 768], [1920, 1080], [640, 360], [1600, 300]] {
        let mut c = Canvas::new(size[0], size[1]);
        let mut window = opened(r#"{"Challenges":[]}"#);
        window.click(Click::League);
        // Loading, then with rows, then with the information over them.
        for step in 0..3 {
            let list = window.draw(&mut c, &res, &scene, &mut |_, _, _| {});
            assert_eq!(list[0].1, Click::Nothing);
            assert!(c.clip.is_none());
            for click in [Click::Close, Click::Back, Click::GoToPlayer, Click::LeagueInfo] {
                assert!(list.iter().any(|(_, c)| *c == click), "{click:?} at {size:?}");
            }
            assert!(!list.iter().any(|(_, c)| *c == Click::Start), "the window below is covered");
            for (r, click) in &list {
                let inside = r.x >= -1. && r.y >= -1. && r.x + r.w <= size[0] as f32 + 1.;
                assert!(inside && r.y + r.h <= size[1] as f32 + 1., "{click:?} at {size:?}");
            }
            if step == 0 {
                let rows = Some(Variant::String(answer(1, 60)));
                window.receive("OnDungeonRankData", &[rows], Duration::ZERO).unwrap();
            } else {
                let board = window.window.as_ref().unwrap().board.as_ref().unwrap();
                assert!(board.target.is_none() && board.scroll.at > 0. && board.scroll.at < board.scroll.range);
                window.click(Click::LeagueInfo);
            }
        }
    }
}
