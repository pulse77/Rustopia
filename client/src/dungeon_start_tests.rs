use super::*;

const fn at(ms: u64) -> Duration {
    Duration::from_millis(ms)
}

fn string(text: &str) -> Option<Variant> {
    Some(Variant::String(text.as_bytes().to_vec()))
}

/// Challenges 4 to 8: startable, running, done, done and claimed, and an ordinary one.
pub(crate) const FULL: &str = r#"{"EnterCost":7,"PiggyProgress":2,"PiggyTarget":5,"ScrollTimer":60,
    "HasDungeonPass":true,"DungeonPassTimeRemaining":90,"LeagueTier":2,"Challenges":[
    {"Id":4,"Icon":2,"Title":"A","Description":"Go","Progress":0,"Target":3,"IsChallenge":true},
    {"Id":5,"IsChallenge":true,"IsActivated":true},
    {"Id":6,"IsChallenge":true,"IsComp":true,"Rewards":[{"Id":112,"Count":50},{"Id":16226,"Count":1200}]},
    {"Id":7,"IsComp":true,"ClaimedReward":true,"Rewards":[{"Id":112}]},
    {"Id":8,"IsComp":true,"Rewards":[{"Id":112}]}]}"#;

pub(crate) fn opened(json: &str) -> DungeonStart {
    let mut window = DungeonStart::default();
    window.open(string(json).as_ref(), at(0)).unwrap();
    window
}
fn start(window: &DungeonStart) -> &Start {
    &window.window.as_ref().unwrap().start
}

#[test]
fn the_data_fills_the_window() {
    let window = opened(FULL);
    let start = start(&window);
    assert_eq!((start.cost, start.scrolls, start.most_scrolls, start.tier), (7, 2, 5, 2));
    assert!(!start.disabled && start.has_pass && start.warning == Warning::Leaving);
    let stages: Vec<_> = start.challenges.iter().map(|c| c.stage).collect();
    use Stage::*;
    assert_eq!(stages, [NotStarted, InProgress, Completed, Claimed, Completed]);
    let buttons: Vec<_> = start.challenges.iter().map(Challenge::button).collect();
    assert_eq!(buttons, [Some("Start"), Some("Give Up"), Some("Claim"), None, Some("Claim")]);
    // The points leave the list of items; a count that is not sent is 2.
    assert_eq!((start.challenges[2].points, &start.challenges[2].rewards), (1200, &vec![(112, 50)]));
    assert_eq!(start.challenges[3].rewards, [(112, 2)]);
}

#[test]
fn a_challenge_without_a_choice_or_a_prize_has_no_button() {
    let window = opened(r#"{"Challenges":[{"Id":1},{"Id":2,"IsComp":true}]}"#);
    assert!(start(&window).challenges.iter().all(|c| c.button().is_none() && c.press().is_none()));
}

#[test]
fn a_shutdown_comes_before_a_cooldown() {
    let warning = |json: &str| start(&opened(json)).warning;
    assert_eq!(warning(r#"{"IsShuttingDown":true,"IsInCoolDown":true,"Challenges":[]}"#), Warning::ShuttingDown);
    assert_eq!(warning(r#"{"IsInCoolDown":true,"Challenges":[]}"#), Warning::Cooldown);
}

#[test]
fn malformed_data_still_opens_the_window() {
    for json in [
        "{",
        "[]",
        "null",
        "{}",
        r#"{"Challenges":7}"#,
        r#"{"Challenges":[3]}"#,
        r#"{"Challenges":[{"Id":"x"}]}"#,
        r#"{"Challenges":[{"Rewards":{}}]}"#,
        r#"{"Challenges":[{"Rewards":["a",{"Id":[]}]}]}"#,
        r#"{"EnterCost":"free"}"#,
        r#"{"DisableStart":1}"#,
        r#"{"BannerPath":null}"#,
    ] {
        let mut window = DungeonStart::default();
        assert!(window.open(string(json).as_ref(), at(0)).is_err(), "{json}");
        assert!(window.is_open() && start(&window).cost == 5, "{json}");
    }
    for nothing in [None, string(""), Some(Variant::Int(3))] {
        let mut window = DungeonStart::default();
        window.open(nothing.as_ref(), at(0)).unwrap();
        assert_eq!(start(&window), &Start::default());
    }
    let mut window = opened(
        r#"{"EnterCost":1e99,"ScrollTimer":-5,"LeagueTier":-9999999999,"DungeonPassTimeRemaining":2147483647,
        "HasDungeonPass":true,"Challenges":[]}"#,
    );
    assert_eq!(start(&window).cost, i32::MAX);
    window.tick(at(1));
}

#[test]
fn the_buttons_send_their_text_and_close() {
    let no_pass = r#"{"Challenges":[]}"#;
    for (click, text) in [
        (Click::Start, "action|startdungeonbtn\n"),
        (Click::Invite, "action|showdungeoninvitefriends\n"),
        (Click::BuyScroll, "action|purchase_dungeon_scroll\n"),
        (Click::BuyPass, "action|purchase_dungeon_pass\n"),
    ] {
        let mut window = opened(no_pass);
        assert_eq!(window.click(click).as_deref(), Some(text));
        assert!(!window.is_open());
        assert_eq!(window.click(click), None, "nothing is open");
    }
    let mut window = opened(no_pass);
    assert_eq!(window.click(Click::Close), None);
    assert!(!window.is_open());
}

#[test]
fn a_disabled_start_and_an_owned_pass_send_nothing() {
    let json = r#"{"DisableStart":true,"HasDungeonPass":true,"DungeonPassTimeRemaining":9,"Challenges":[]}"#;
    let mut window = opened(json);
    assert_eq!((window.click(Click::Start), window.click(Click::BuyPass)), (None, None));
    assert!(window.is_open());
}

#[test]
fn a_challenge_changes_only_when_the_server_says_so() {
    let mut window = opened(FULL);
    let activate = "action|activatedungeonchallenge\n|chalid|4\n";
    assert_eq!(window.click(Click::Challenge(0)).as_deref(), Some(activate));
    assert_eq!(start(&window).challenges[0].stage, Stage::NotStarted);
    window.receive("OnDungeonChallengeActivate", &[Some(Variant::Int(4))], at(0)).unwrap();
    assert_eq!(start(&window).challenges[0].stage, Stage::InProgress);
    let give_up = "action|giveupdungeonchallenge\n|chalid|4\n";
    assert_eq!(window.click(Click::Challenge(0)).as_deref(), Some(give_up));
    window.receive("OnDungeonChallengeGiveUp", &[Some(Variant::UInt(4))], at(0)).unwrap();
    assert_eq!(start(&window).challenges[0].stage, Stage::NotStarted);

    // 8 is not one that is started, 99 is unknown.
    for id in [8, 99, -1] {
        window.receive("OnDungeonChallengeGiveUp", &[Some(Variant::Int(id))], at(0)).unwrap();
    }
    assert_eq!(start(&window).challenges[4].stage, Stage::Completed);
    assert!(window.receive("OnDungeonChallengeGiveUp", &[], at(0)).is_err());
    assert!(window.receive("OnDungeonChallengeActivate", &[string("4")], at(0)).is_err());
}

#[test]
fn claiming_closes_the_window() {
    for (index, text) in [
        (2, "action|claimdungeonchallengerewards\n|questid|6\n|isChal|1\n"),
        (4, "action|claimdungeonchallengerewards\n|questid|8\n|isChal|0\n"),
    ] {
        let mut window = opened(FULL);
        assert_eq!(window.click(Click::Challenge(index)).as_deref(), Some(text));
        assert!(!window.is_open());
    }
    let mut window = opened(FULL);
    assert_eq!((window.click(Click::Challenge(3)), window.click(Click::Challenge(50))), (None, None));
    assert!(window.is_open());
    let mut window = opened(r#"{"Challenges":[{"Id":-1,"IsChallenge":true}]}"#);
    assert_eq!(window.click(Click::Challenge(0)), None);
}

#[test]
fn parts_unfold() {
    let mut window = opened(FULL);
    for click in [Click::Info, Click::Fold(1), Click::Fold(50)] {
        assert_eq!(window.click(click), None);
    }
    let open = window.window.as_ref().unwrap();
    assert!(open.info);
    assert_eq!(open.unfolded, [false, true, false, false, false]);
}

#[test]
fn countdowns_end() {
    let mut window = opened(FULL);
    assert!(!window.tick(at(59_999)));
    assert!(window.tick(at(60_000)) && start(&window).scroll_seconds == 0);
    assert!(start(&window).has_pass);
    assert!(window.tick(at(90_000)) && !start(&window).has_pass);
    assert!(!window.tick(at(200_000)));

    let mut window = opened(r#"{"IsInCoolDown":true,"CooldownTimeLeft":3,"Challenges":[]}"#);
    assert!(!window.tick(at(2_999)) && window.tick(at(3_000)));
    assert_eq!(start(&window).warning, Warning::Leaving);
}

#[test]
fn the_league_table_lies_over_the_window() {
    let mut window = opened(FULL);
    let first = "action|dungeonleaderboard_getrange\nstartIndex|-5\nendIndex|5\nrelative|1\n";
    assert_eq!(window.click(Click::League).as_deref(), Some(first));
    let board = window.window.as_ref().unwrap().board.as_ref().unwrap();
    assert_eq!((board.tier, board.banner.as_str()), (2, "interface/large/gui_dungeons_rank_bronze.rttex"));
    // The window below gets no clicks.
    assert_eq!(window.click(Click::Start), None);
    assert_eq!(window.click(Click::GoToPlayer).as_deref(), Some(first));
    assert!(window.receive("OnDungeonRankData", &[None], at(0)).is_err());
    assert!(window.receive("OnDungeonRankData", &[string("{")], at(0)).is_err());
    for back in [Click::Back, Click::Close] {
        assert_eq!(window.click(back), None);
        assert!(window.is_open() && window.window.as_ref().unwrap().board.is_none());
        window.click(Click::League);
    }
    window.click(Click::Back);
    window.receive("OnDungeonRankData", &[string("{")], at(0)).unwrap();
}

#[test]
fn nobody_listens_without_a_window() {
    let mut window = DungeonStart::default();
    window.receive("OnDungeonChallengeActivate", &[], at(0)).unwrap();
    assert!(!window.tick(at(5)) && window.wheel(1.).is_none() && !window.is_open());
}
