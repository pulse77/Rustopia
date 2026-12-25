use super::*;
use serde_json::json;

const fn at(ms: u64) -> Duration {
    Duration::from_millis(ms)
}

const YAML: &str = "Rewards:
- Name: Bronze_1
  ConditionalItems:
  - Condition:
      Type: Rank
      Min: 1
      Max: 2
    Items:
    - ItemID: ITEM_ID_DUNGEONS_BADGE_BRONZE
      Count: 1
    - ItemID: ITEM_ID_NOT_KNOWN
      Count: 9
    Achievements:
    - EventID: WIN
      Points: 1
  - Condition:
      Type: Percent
      Min: 0
      Max: 10
    Items:
    - ItemID: ITEM_ID_GEMS
      Count: 10000
- Name: Bronze_2
  ConditionalItems:
";

/// The answer for the places `from` to `to` of 200, with the player on 50.
pub(crate) fn answer(from: i32, to: i32) -> Vec<u8> {
    let entry = |place| json!({"Position": place, "Name": format!("P{place}"), "Score": 1000 - place});
    json!({
        "Entries": (from..=to).map(entry).collect::<Vec<_>>(),
        "Position": 50, "Points": 950, "PlayerCount": 200, "Promotion": 10, "Demotion": 20, "EndTime": 3600,
        "PositionInfo": "50 of 200", "PromotionInfo": "1200", "GroupName": "Bronze_1",
    })
    .to_string()
    .into_bytes()
}

fn opened() -> Leaderboard {
    Leaderboard::open(String::new(), 1, at(0)).0
}
fn asks(from: i32, to: i32) -> Option<String> {
    Some(format!("action|dungeonleaderboard_getrange\nstartIndex|{from}\nendIndex|{to}\nrelative|0\n"))
}
fn places(board: &Leaderboard) -> [i32; 2] {
    [board.entries.first().unwrap().place, board.entries.last().unwrap().place]
}

#[test]
fn an_answer_fills_the_table() {
    let mut board = opened();
    assert_eq!(board.request, Request::Waiting);
    board.receive(&answer(45, 55), &[], at(100)).unwrap();
    assert_eq!((board.request, places(&board)), (Request::Answered, [45, 55]));
    assert_eq!((board.points, board.end, board.title().as_str()), (950, at(3_600_100), "Bronze 1 League"));
    assert_eq!((board.promoted(), board.demoted()), (20, 160));
    assert_eq!(board.target, Some(Target { place: 50, part: 0.5 }));
}

#[test]
fn zones_keep_their_smallest_places() {
    let mut board = opened();
    assert_eq!((board.promoted(), board.demoted()), (1, 2));
    [board.promotion, board.demotion, board.players] = [i32::MAX, i32::MIN, i32::MAX];
    assert!(board.promoted() > 1 && board.demoted() == i64::from(i32::MAX) + 1);
    board.demotion = i32::MAX;
    assert_eq!(board.demoted(), 2);
}

#[test]
fn malformed_answers_change_nothing() {
    let mut board = opened();
    board.receive(&answer(45, 55), &[], at(0)).unwrap();
    for key in [
        "Entries",
        "Position",
        "Points",
        "PlayerCount",
        "Promotion",
        "Demotion",
        "EndTime",
        "PositionInfo",
        "PromotionInfo",
        "GroupName",
    ] {
        let mut json: Value = serde_json::from_slice(&answer(1, 2)).unwrap();
        json.as_object_mut().unwrap().remove(key);
        assert!(board.receive(json.to_string().as_bytes(), &[], at(0)).is_err(), "{key}");
        json[key] = json!([{}]);
        assert!(board.receive(json.to_string().as_bytes(), &[], at(0)).is_err(), "{key}");
    }
    for json in [&b""[..], b"{", b"[]", b"3", b"\xff"] {
        assert!(board.receive(json, &[], at(0)).is_err());
    }
    assert_eq!(places(&board), [45, 55]);
}

#[test]
fn an_answer_may_stay_away() {
    let mut board = opened();
    assert!(!board.tick(at(4_999)) && board.tick(at(5_000)));
    assert_eq!(board.request, Request::GivenUp);
    assert!(!board.tick(at(9_000)));
}

#[test]
fn the_ends_of_the_list_ask_for_more() {
    let mut board = opened();
    board.receive(&answer(45, 55), &[], at(0)).unwrap();
    board.scroll.at = 0.;
    assert_eq!(board.scrolled(at(1000)), None, "nothing to scroll");
    board.scroll.range = 300.;
    assert_eq!(board.scrolled(at(499)), None, "too soon");
    assert_eq!(board.scrolled(at(500)), asks(35, 44));
    board.receive(&answer(35, 44), &[], at(600)).unwrap();
    assert_eq!((places(&board), board.target), ([35, 55], Some(Target { place: 45, part: 0. })));

    board.scroll.at = 150.;
    assert_eq!(board.scrolled(at(2000)), None, "in the middle");
    board.scroll.at = 295.;
    assert_eq!(board.scrolled(at(749)), None, "too soon");
    assert_eq!(board.scrolled(at(750)), asks(56, 65));
    board.receive(&answer(56, 65), &[], at(800)).unwrap();
    assert_eq!((places(&board), board.target), ([35, 65], Some(Target { place: 55, part: 1. })));
}

#[test]
fn the_first_and_the_last_place_end_the_list() {
    let mut board = opened();
    board.scroll.range = 300.;
    assert_eq!(board.scrolled(at(1000)), None, "an empty list");
    board.receive(&answer(1, 11), &[], at(0)).unwrap();
    board.scroll.at = 0.;
    assert_eq!(board.scrolled(at(1000)), None);
    board.entries.clear();
    board.receive(&answer(190, 200), &[], at(0)).unwrap();
    board.scroll.at = 300.;
    assert_eq!(board.scrolled(at(1000)), None);
}

#[test]
fn a_long_list_drops_its_far_end() {
    let mut board = opened();
    board.receive(&answer(41, 140), &[], at(0)).unwrap();
    board.way = Way::Up;
    board.receive(&answer(31, 40), &[], at(0)).unwrap();
    assert_eq!((board.entries.len(), places(&board)), (100, [31, 130]));
    board.way = Way::Down;
    board.receive(&answer(131, 140), &[], at(0)).unwrap();
    assert_eq!((board.entries.len(), places(&board)), (100, [41, 140]));
    // Starting over empties it.
    assert!(board.go_to_player(at(0)).ends_with("startIndex|-5\nendIndex|5\nrelative|1\n"));
    assert!(board.entries.is_empty() && board.request == Request::Waiting);
}

#[test]
fn the_list_of_prizes_gives_each_place_its_items() {
    let leagues = read_prizes(YAML);
    assert_eq!(leagues.len(), 2);
    let mut board = opened();
    board.receive(&answer(1, 21), &leagues, at(0)).unwrap();
    let prizes = |place: usize| board.entries[place - 1].prizes.clone();
    assert_eq!(prizes(2), [(16160, 1), (112, 10000)]);
    assert_eq!(prizes(20), [(112, 10000)], "a tenth of 200");
    assert!(prizes(21).is_empty());
}

#[test]
fn malformed_prizes_are_passed_over() {
    for yaml in ["", "Count: 1", "- Name:", "Name: A\nMin: 1\nItemID: ITEM_ID_GEMS", "Name: A\nCondition:\nCount: x"] {
        read_prizes(yaml);
    }
    let yaml = "- Name: Bronze_1\n- Condition:\n Type: Rank\n Min: a\n Max: \n - ItemID: ITEM_ID_GEMS\n";
    let leagues = read_prizes(yaml);
    let mut board = opened();
    board.receive(&answer(1, 1), &leagues, at(0)).unwrap();
    assert!(board.entries[0].prizes.is_empty());
}
