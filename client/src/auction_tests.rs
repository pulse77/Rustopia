use super::*;
use crate::world::LockData;

const OWNER: i32 = 7;

pub(crate) fn database() -> ItemDatabase {
    crate::hazards::tests::database(0x3d00)
}

/// Item, hours, price, state and end time as the server's CBOR map.
fn component(values: [i64; 5]) -> Vec<u8> {
    let mut out = vec![0xa5];
    for (key, value) in ["Item", "DurationHrs", "StartingPrice", "State", "EndTime"].iter().zip(values) {
        out.push(0x60 | key.len() as u8);
        out.extend(key.as_bytes());
        out.push(0x1b);
        out.extend((value as u64).to_be_bytes());
    }
    out
}

/// A world locked by the returned player, with an Auction Block on tile 5.
pub(crate) fn world_with(values: [i64; 5]) -> (World, Option<i32>) {
    let (mut world, ..) = crate::avatar::tests::scene();
    world.tiles[0].foreground = 242;
    world.tiles[0].extra = Some(TileExtra::Lock(LockData {
        modern_tail: None,
        flags: 0,
        owner: OWNER,
        access: vec![9],
        guild: None,
    }));
    world.world_lock = Some(0);
    world.tiles[5].foreground = AUCTION_BLOCK;
    world.tiles[5].component = Some(component(values));
    (world, Some(OWNER))
}

#[test]
fn names_open_their_window_and_only_unknown_ones_are_sent_back() {
    assert_eq!(route(b"show_auction_block_ui_setup"), Route::Setup);
    assert_eq!(route(b"show_auction_block_ui_bid"), Route::Bid);
    assert_eq!(route(b"show_world_lock_storage"), Route::Other);
    assert_eq!(route(b"show_auction_block_ui_bid|1"), Route::Unknown);
    assert_eq!(unknown_reply(b"some_window"), "action|some_window\n");
    let (world, user) = world_with([0; 5]);
    assert!(matches!(Window::open(b"show_auction_block_ui_bid", &world, user), Some(Window::Bid(_))));
    assert!(Window::open(b"some_window", &world, user).is_none());
}

#[test]
fn the_first_block_of_the_world_is_used_and_a_bare_one_is_empty() {
    let (mut world, _) = world_with([2, 3, 40, 1, 1234]);
    let block = Block::read(&world.tiles[5]).unwrap();
    assert_eq!(block, Block { item: 2, hours: 3, price: 40, state: State::Active, end: 1234 });
    world.tiles[3].foreground = AUCTION_BLOCK;
    assert_eq!(find_block(&world), Some(3));
    assert_eq!(Block::read(&world.tiles[3]), Some(Block::default()));
    assert_eq!(Block::read(&world.tiles[4]), None);
}

#[test]
fn the_owner_is_whoever_owns_the_lock_over_the_tile() {
    let (mut world, user) = world_with([0; 5]);
    assert!(is_actual_owner(&world, 5, user));
    assert!(!is_actual_owner(&world, 5, Some(9)), "access is not ownership");
    assert!(!is_actual_owner(&world, 5, None));
    world.tiles[5].parent = 6;
    assert!(!is_actual_owner(&world, 5, user), "its own lock is gone");
    world.tiles[6].extra = world.tiles[0].extra.clone();
    world.world_lock = None;
    assert!(is_actual_owner(&world, 5, user));
    world.tiles[5].parent = 0;
    assert!(is_actual_owner(&world, 5, Some(1)), "nothing locks it");
}

#[test]
fn setup_saves_changes_when_it_closes_or_starts() {
    let (world, user) = world_with([0; 5]);
    let mut setup = Setup::open(&world, user);
    assert_eq!((setup.hours, setup.price.as_str(), setup.enabled), (1, "0", true));
    assert_eq!(setup.closing(&world), None, "nothing changed");
    assert_eq!(setup.start(&world), None, "no item");
    setup.picked(2, 1, false, &database());
    setup.erase_price();
    "12345678".chars().for_each(|c| setup.type_price(c));
    assert_eq!(setup.price, "1234567");
    setup.hours = 3;
    let sent = |state| format!("action|set_auction_tile\nitem|2|price|1234567|duration|3|state|{state}");
    assert_eq!(setup.closing(&world), Some(sent(0)));
    assert_eq!(setup.start(&world), Some(sent(1)));
}

#[test]
fn a_visitor_cannot_change_or_send_anything() {
    let (world, _) = world_with([2, 0, 5, 0, 0]);
    let mut setup = Setup::open(&world, Some(1));
    setup.type_price('9');
    setup.erase_price();
    assert_eq!(setup.price, "5");
    assert!(!setup.ready());
    assert_eq!(setup.start(&world), None);
    assert_eq!(Window::Setup(setup).close(Some(&world)), None);
}

#[test]
fn refused_items_leave_the_last_choice() {
    let mut db = database();
    let (world, user) = world_with([2, 1, 5, 0, 0]);
    let mut setup = Setup::open(&world, user);
    setup.picking = true;
    setup.picked(18, 1, false, &db);
    assert_eq!((setup.item, setup.refused, setup.picking), (2, true, false));
    setup.picked(4, 1, false, &db);
    assert_eq!((setup.item, setup.refused), (4, false));

    for id in [0, 32, 242, 0xca, 0xce, 0x1992, 0x1c14, 0x3a3e, 0x3cff + 1] {
        assert!(!can_auction(id, 5, false, &db), "{id:#x}");
    }
    assert!(can_auction(0x100, 1, false, &db));
    assert!(!can_auction(0x100, 1, true, &db), "the only one, and it is linked");
    assert!(can_auction(0x100, 2, true, &db));
    for (flags, action, allowed) in [(1 << 8, 1, false), (1 << 10, 1, false), (1 << 15, 1, false),
        (1 << 9, 1, true), (0, 0x40, false), (0, 4, false), (0, 20, true)] {
        db.records[0x100].flags = flags;
        db.records[0x100].action = action;
        assert_eq!(can_auction(0x100, 1, false, &db), allowed, "{flags:#x} {action}");
    }
}

#[test]
fn seeds_are_judged_by_what_they_grow() {
    let mut db = database();
    assert!(!invalid_for_trade_scan(0x101, &db));
    db.records[0x100].flags = 1 << 2;
    assert!(invalid_for_trade_scan(0x101, &db));
    db.records[0x262].flags = 1 << 2;
    assert!(!invalid_for_trade_scan(0x263, &db));
    db.records[0x100].flags = 0;
    db.records[0x100].action = 20;
    db.records[0x100].ingredients = [3, 0];
    assert!(invalid_for_trade_scan(0x101, &db));
    db.records[0x100].ingredients = [3, 5];
    assert!(!invalid_for_trade_scan(0x101, &db));
    // Only the first seed of a family drops.
    for id in 0x246..0x24a {
        db.records[id].flags = 0x800;
    }
    assert!(!invalid_for_trade_scan(0x247, &db));
    assert!(invalid_for_trade_scan(0x249, &db));
    assert_eq!(base_item(0x10d7, &db.records[0x247]), 0x4eb);
}

#[test]
fn a_bid_follows_the_auction_and_rests_afterwards() {
    let (world, _) = world_with([2, 1, 5, 1, 4000]);
    let mut bid = Bid::open(&world, Some(1), 2);
    assert!(!bid.owner && !bid.allows(1), "no update yet");
    let update = |bid: &mut Bid, text: &str| bid.update(text.as_bytes(), Some(&world)).unwrap();
    update(&mut bid, r#"{"Active":true,"HighestBidUserName":"Ann","HighestBidWlCount":20,
        "AvailableLocks":15,"AlreadyPlaced":10,"BidDelay":9,"BidEndTime":5000}"#);
    assert_eq!((bid.high_name.as_str(), bid.high_bid, bid.bidder, bid.end), ("Ann", 20, true, 5000));
    assert!(bid.allows(5) && !bid.allows(6));

    let start = Duration::from_secs(10);
    assert_eq!(bid.place(5, start).as_deref(), Some("action|auction_place_bid\nbidAmount|5\n"));
    assert_eq!(bid.place(1, start), None);
    assert!(!bid.tick(start + Duration::from_millis(2499)));
    assert!(bid.tick(start + Duration::from_millis(2500)));
    assert!(bid.allows(5));

    // At the starting price nobody has bid yet.
    update(&mut bid, r#"{"Active":true,"HighestBidWlCount":5}"#);
    assert!(!bid.bidder);
    update(&mut bid, r#"{"Active":false}"#);
    assert!(!bid.active);
    assert!(bid.update(b"not json", Some(&world)).is_err());
}

#[test]
fn owners_never_bid_on_their_own_block() {
    let (world, user) = world_with([2, 1, 5, 1, 4000]);
    let mut bid = Bid::open(&world, user, 0);
    bid.update(br#"{"Active":true,"AvailableLocks":100,"BidDelay":4}"#, Some(&world)).unwrap();
    assert!(!bid.allows(1));
    assert_eq!(bid.delay, 4, "used when the settings have none");
}

#[test]
fn the_countdown_shows_the_two_largest_units() {
    for (left, text) in [
        (1, "1s"),
        (60, "1m"),
        (125, "2m"),
        (3600, "1h"),
        (3725, "1h 2m"),
        (90_000 + 120, "1d 1h"),
        (86_400 + 120, "1d 2m"),
    ] {
        assert_eq!(time_left(1000 + left, 1000).as_deref(), Some(text), "{left}");
    }
    assert_eq!(time_left(1000, 1000), None);
    assert_eq!(time_left(0, 1000), None);
}

#[test]
fn settings_and_texts_are_read_with_fallbacks() {
    let config = Config::parse("bidDelayTime: '4'\npossibleBids:\n- 2\n- '7'\nother:\n- 9\npossibleDurations:\n  - 6\n");
    assert_eq!(config, Config { delay: 4, bids: vec![2, 7], hours: vec![6] });
    assert_eq!(Config::parse("").bids, [1, 5, 10]);
    let xml = r#"<String id="[AUC_BLOCK_BID_NONE]">none &amp; &lt;x&gt;&#10;two &#x41; a&b</String>"#;
    let texts = Texts::parse(&[String::new(), xml.into()]);
    assert_eq!(texts.no_bids, "none & <x>\ntwo A a&b");
    assert!(!texts.setup.is_empty());
    assert_eq!([atoi(" 12x"), atoi("-3"), atoi("x"), atoi("99999999999")], [12, -3, 0, i32::MAX]);
}

#[test]
fn the_block_shows_its_state_and_the_item_on_the_shelf() {
    let look_of = |state| look(&world_with([2, 1, 5, state, 0]).0.tiles[5]);
    assert_eq!(look_of(0), Some(([29, 6], None)));
    assert_eq!(look_of(1), Some(([28, 6], Some(2))));
    assert_eq!(look_of(2), Some(([30, 6], None)));
    assert_eq!(look(&world_with([0; 5]).0.tiles[4]), None);
    let r = item_rect(Rect { x: 64., y: 32., w: 64., h: 64. });
    assert!((r.w - 28.8).abs() < 0.01);
    // It stands above row 18, where the sprite's counter begins.
    assert!(r.y >= 32. && r.y + r.h <= 32. + 36.);
}
