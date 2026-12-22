use super::*;
use crate::auction::tests::{database, world_with};

const fn at(ms: u64) -> Duration {
    Duration::from_millis(ms)
}

fn string(text: &str) -> Option<Variant> {
    Some(Variant::String(text.as_bytes().to_vec()))
}

fn page(next: f32, total: f32, items: &str) -> [Option<Variant>; 4] {
    [
        Some(Variant::Int(1)),
        Some(Variant::Float(next)),
        Some(Variant::Float(total)),
        string(&format!(r#"{{"Items":[{items}]}}"#)),
    ]
}

const ONE: &str = r#"{"id":2,"bid":1500,"endTime":4000,"world":"SHOP"}"#;

fn opened() -> AuctionPage {
    let mut auctions = AuctionPage::default();
    let text = auctions.click(Click::Open, at(0), None);
    let first = "action|auction_getpage\npageIndex|-1\nsortType|2\nsearchItem|0\n";
    assert_eq!(text, Some(Do::Send(first.into())));
    auctions
}

fn receive(auctions: &mut AuctionPage, name: &str, args: &[Option<Variant>], ms: u64) {
    auctions.receive(name, args, at(ms), None, None).unwrap();
}

#[test]
fn a_short_list_asks_for_its_next_page_until_it_can_scroll() {
    let mut auctions = opened();
    receive(&mut auctions, "OnRequestAuctionPage", &page(0., 3., ONE), 100);
    assert_eq!(auctions.window.as_ref().unwrap().list.len(), 1);
    assert_eq!(auctions.tick(at(1900), None).0, None, "two seconds between requests");
    let next = auctions.tick(at(2000), None).0.unwrap();
    assert!(next.contains("pageIndex|0\n"));
    receive(&mut auctions, "OnRequestAuctionPage", &page(1., 3., ONE), 2100);
    auctions.window.as_mut().unwrap().scroll.range = 50.;
    assert_eq!(auctions.tick(at(9000), None).0, None);
    auctions.wheel(-1.);
    assert!(auctions.tick(at(9100), None).0.unwrap().contains("pageIndex|1\n"));
    receive(&mut auctions, "OnRequestAuctionPage", &page(2., 3., ONE), 9200);
    assert_eq!(auctions.tick(at(20000), None).0, None, "the list is complete");
}

#[test]
fn no_reply_for_half_a_minute_gives_up_until_another_item_is_chosen() {
    let mut auctions = opened();
    assert_eq!(auctions.tick(at(29_999), None), (None, false));
    assert_eq!(auctions.tick(at(30_000), None), (None, true));
    receive(&mut auctions, "OnRequestAuctionPage", &page(0., 1., ONE), 30_100);
    assert!(auctions.window.as_ref().unwrap().list.is_empty());
    auctions.click(Click::ChooseItem, at(31_000), None);
    let Some(Do::Send(text)) = auctions.click(Click::Item(2), at(31_100), None) else { panic!() };
    assert!(text.ends_with("searchItem|2\n"));
}

#[test]
fn sorting_and_clearing_wait_for_the_last_request() {
    let mut auctions = opened();
    receive(&mut auctions, "OnRequestAuctionPage", &page(0., 2., &[ONE, ONE].join(",")), 100);
    assert_eq!(auctions.click(Click::Sort(0), at(1500), None), None);
    assert_eq!(auctions.click(Click::Sort(2), at(2500), None), None, "already sorted so");
    let Some(Do::Send(text)) = auctions.click(Click::Sort(0), at(2500), None) else { panic!() };
    assert!(text.contains("pageIndex|-1\nsortType|0\n"));
    assert_eq!(auctions.click(Click::ClearItem, at(9000), None), None, "no item is chosen");
}

#[test]
fn a_listing_leads_to_its_world_but_not_to_this_one() {
    let (mut world, _) = world_with([0; 5]);
    let mut auctions = AuctionPage::default();
    auctions.enter_world(at(1000));
    auctions.click(Click::Open, at(1000), None);
    receive(&mut auctions, "OnRequestAuctionPage", &page(0., 1., ONE), 1100);
    assert_eq!(auctions.click(Click::Visit(0), at(2900), Some(&world)), None);
    assert_eq!(auctions.click(Click::Visit(0), at(3000), Some(&world)), Some(Do::Join("SHOP".into())));
    world.name = b"SHOP".to_vec();
    assert_eq!(auctions.click(Click::Visit(0), at(3000), Some(&world)), None);
    assert_eq!(auctions.click(Click::Visit(5), at(3000), Some(&world)), None);
}

#[test]
fn the_item_search_filters_by_name_after_a_pause() {
    let mut items = database();
    for (id, name) in [(2, "Dirt"), (10, "Big Dirt"), (0xf2, "World Lock")] {
        items.records[id].name = name.as_bytes().to_vec();
    }
    let mut auctions = opened();
    auctions.click(Click::ChooseItem, at(1000), None);
    assert!(auctions.typing());
    auctions.tick(at(1000), Some(&items));
    assert!(auctions.window.as_ref().unwrap().found.len() <= MOST_ITEMS);
    auctions.type_text("dIrT", at(1100));
    assert!(!auctions.tick(at(1500), Some(&items)).1);
    assert!(auctions.tick(at(1600), Some(&items)).1);
    let expected: Vec<u16> = [10, 2].into_iter().filter(|&id| can_auction(id, 0, false, &items)).collect();
    assert_eq!(auctions.window.as_ref().unwrap().found, expected);
    auctions.escape();
    assert!(auctions.open() && !auctions.typing());
    auctions.escape();
    assert!(!auctions.open());
}

#[test]
fn buttons_come_and_go_and_the_panel_needs_a_running_auction() {
    let mut auctions = AuctionPage::default();
    let json = r#"{"active":true,"buttonAction":"show_auction_ui","text":"Find Auction"}"#;
    let args = [string(FIND), Some(Variant::Int(1)), string(json)];
    receive(&mut auctions, "OnEventButtonDataSet", &args, 0);
    let args = [string(FIND), Some(Variant::Int(1)), string(r#"{"text":"Find"}"#)];
    receive(&mut auctions, "OnEventButtonDataSet", &args, 0);
    let button = Button { text: "Find".into(), active: true, action: ACTION.into() };
    assert_eq!(auctions.find, Some(button));
    auctions.enter_world(at(5));
    assert!(auctions.find.is_some());
    receive(&mut auctions, "OnEventButtonDataSet", &[string(FIND), Some(Variant::Int(0))], 0);
    assert_eq!(auctions.find, None);

    auctions.click(Click::Panel, at(0), None);
    assert!(auctions.panel.is_none());
    let (world, _) = world_with([2, 1, 5, 1, 4000]);
    let update = r#"{"Active":true,"ItemId":2,"HighestBidWlCount":10,"AvailableLocks":100,"AlreadyPlaced":0,"BidEndTime":4000}"#;
    auctions.receive("OnActiveAuctionUpdate", &[string(update)], at(0), Some(&world), Some(-5)).unwrap();
    auctions.click(Click::Panel, at(0), Some(&world));
    assert!(auctions.panel.is_some());
    let amount = Config::get().bids[0];
    assert_eq!(auctions.click(Click::Bid(amount), at(0), Some(&world)), None, "rests at first");
    let later = pause();
    assert!(auctions.tick(later, None).1);
    let sent = format!("action|auction_place_bid\nbidAmount|{amount}\n");
    assert_eq!(auctions.click(Click::Bid(amount), later, Some(&world)), Some(Do::Send(sent)));
    let over = [string(r#"{"Active":false}"#)];
    auctions.receive("OnActiveAuctionUpdate", &over, later, Some(&world), Some(-5)).unwrap();
    assert!(auctions.panel.is_none() && auctions.bid.is_none());
}

#[test]
fn numbers_and_the_line_over_the_list_read_as_in_the_original() {
    assert_eq!([money(0), money(999), money(1000), money(1234567)], ["0", "999", "1,000", "1,234,567"]);
    let pattern = "There {} currently `5{}`` auction{}{}.";
    assert_eq!(count_text(pattern, 1, None), "There is currently `51`` auction.");
    assert_eq!(count_text(pattern, 2, Some("Dirt")), "There are currently `52`` auctions for `5Dirt``.");
}

#[test]
fn scrolling_stops_at_the_ends_and_cuts_hidden_clicks() {
    let mut scroll = Scroll::default();
    scroll.fit(300., 100.);
    scroll.wheel(-9., 1.);
    assert_eq!((scroll.at, scroll.range), (200., 200.));
    scroll.fit(50., 100.);
    assert_eq!((scroll.at, scroll.range), (0., 0.));
    assert_eq!(scroll.shade(3.)[3], 0);
    assert_eq!(scroll.shade(9.)[3], 100);
    let rect = |y| Rect { x: 0., y, w: 10., h: 10. };
    let mut clicks = vec![(rect(-50.), 0), (rect(-5.), 1), (rect(-20.), 2)];
    trim(&mut clicks, 1, Rect { x: 0., y: 0., w: 10., h: 100. });
    assert_eq!(clicks.iter().map(|c| c.1).collect::<Vec<_>>(), [0, 1]);
    assert_eq!((clicks[1].0.y, clicks[1].0.h), (0., 5.));
}

#[test]
fn every_window_stays_on_the_screen() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../gameFiles/Growtopia v2-994");
    if !root.is_dir() {
        return;
    }
    let res = Resources::load(&root).unwrap();
    let items = database();
    for size in [[1024, 768], [1920, 1080], [500, 900]] {
        let mut auctions = opened();
        receive(&mut auctions, "OnRequestAuctionPage", &page(0., 40., &[ONE; 40].join(",")), 100);
        let mut c = Canvas::new(size[0], size[1]);
        let scene = Scene { items: &items, world: None, unix: 100, time: 0., device: 1. };
        let list = auctions.draw_window(&mut c, &res, &scene, &mut |_, _, _| {});
        assert!(auctions.window.as_ref().unwrap().scroll.range > 0. && c.clip.is_none());
        assert_eq!(list[0].1, Click::Nothing);
        for click in [Click::Close, Click::ChooseItem, Click::SortMenu] {
            assert!(list.iter().any(|(_, c)| *c == click), "{click:?}");
        }
        for (r, click) in &list {
            assert!(r.x >= -1. && r.x + r.w <= size[0] as f32 + 1., "{click:?} at {size:?}");
        }
    }
}

/// Draws the search page and the world's buttons for a look by eye: needs the installed game.
#[test]
#[ignore]
fn picture_of_the_search_page() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../gameFiles/Growtopia v2-994");
    let game = std::path::PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap()).join("Growtopia");
    let mut res = Resources::load(&root).unwrap();
    for name in ART {
        res.load_art(name, &game, &game.join("cache"));
        assert!(res.textures.contains_key(name), "{name}");
    }
    let items = database();
    let mut auctions = opened();
    let json = r#"{"active":true,"buttonAction":"show_auction_ui","text":"Find Auction"}"#;
    receive(&mut auctions, "OnEventButtonDataSet", &[string(FIND), Some(Variant::Int(1)), string(json)], 0);
    let mut c = Canvas::new(1024, 1536);
    c.pixels.fill(90);
    let (mut top, mut low) = (Canvas::new(1024, 768), Canvas::new(1024, 768));
    let scene = Scene { items: &items, world: None, unix: 100, time: 9., device: 1. };
    low.pixels.fill(90);
    top.pixels.fill(90);
    auctions.window = None;
    auctions.draw_buttons(&mut low, &res, &scene, &mut |_, _, _| {});
    let mut auctions = opened();
    receive(&mut auctions, "OnRequestAuctionPage", &page(0., 40., &[ONE; 40].join(",")), 100);
    auctions.draw_window(&mut top, &res, &scene, &mut |_, _, _| {});
    let half = top.pixels.len();
    c.pixels[..half].copy_from_slice(&top.pixels);
    c.pixels[half..].copy_from_slice(&low.pixels);
    c.write_png(std::path::Path::new("target/auction-page.png")).unwrap();
}
