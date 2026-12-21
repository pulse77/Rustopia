use super::*;
use crate::avatar::tests::scene;

fn player() -> Player {
    scene().2
}

/// The scene's local avatar 1 and a second one, 2, both in team `teams`.
fn battle(teams: [u8; 2]) -> (Players, World) {
    let (world, _, _) = scene();
    let mut players = Players::default();
    for (id, team) in (1..).zip(teams) {
        let mut player = player();
        player.net_id = id;
        player.name = format!("P{id}");
        players.actors.insert(id, player);
        Battle::join(&mut players, id, team.into());
    }
    players.local_id = Some(1);
    (players, world)
}
fn state(teams: u8, scores: &[i32]) -> Vec<u8> {
    let mut out = vec![2, 0, b'T', b'D', 60, 0, 0, 0, teams];
    out.extend(scores.iter().flat_map(|v| v.to_le_bytes()));
    out
}
fn line(reply: Reply) -> String {
    reply.line.unwrap_or_default()
}

#[test]
fn joining_names_the_team_and_clears_the_score() {
    let (mut p, _) = battle([0, 1]);
    p.actors.get_mut(&1).unwrap().extra.battle.score = 4;
    assert_eq!(line(Battle::join(&mut p, 1, 1)), "You joined the `1Blue Bombers``!");
    assert_eq!(p.actors[&1].extra.battle, Member { team: 1, flag: NO_TEAM, score: 0 });
    assert_eq!(line(Battle::join(&mut p, 2, 3)), "P2 joined the `#Purple Penguins``!");
    assert_eq!(line(Battle::join(&mut p, 1, 4)), "You joined the game!");
    assert_eq!(line(Battle::join(&mut p, 2, 4)), "P2 joined the game!");
    assert_eq!(Battle::join(&mut p, 9, 0), Reply::default());
}

#[test]
fn a_team_battle_starts_scores_and_ends() {
    let (mut p, mut w) = battle([0, 1]);
    // Nothing counts before the battle starts.
    assert_eq!(Battle::event(&mut p, &mut w, (2, 1, 1, 0), &[]), Reply::default());
    let start = Battle::event(&mut p, &mut w, (0, 0, 0, 0), &state(2, &[3, 5]));
    assert_eq!(start.music, Some(Some(MUSIC)));
    assert_eq!((p.battle.active, p.battle.name.as_str(), p.battle.scores), (true, "TD", [3, 5, 0, 0]));
    let one = Battle::event(&mut p, &mut w, (2, 1, 1, 0), &[]);
    assert_eq!(one.sound.unwrap().0, "audio/getpoint.wav");
    assert_eq!(line(one), "`4P1 scored a point!``");
    let lost = Battle::event(&mut p, &mut w, (2, 2, -3, 0), &[]);
    assert_eq!((lost.sound, p.actors[&2].extra.battle.score), (None, -3));
    assert_eq!(lost.line.unwrap(), "`1P2 lost 3 points!``");
    assert_eq!(line(Battle::event(&mut p, &mut w, (3, -1, 2, 1), &[])), "`1Blue Bombers`` scored 2 points!``");
    assert_eq!(p.battle.scores[1], 7);
    let end = Battle::event(&mut p, &mut w, (1, -1, 0, 0), &[]);
    assert_eq!((end.music, p.battle.active), (Some(None), false));
    assert_eq!(p.actors[&1].extra.battle.team, NO_TEAM);
}

#[test]
fn settings_can_silence_the_music_and_the_log() {
    let (mut p, mut w) = battle([0, 1]);
    assert_eq!(Battle::event(&mut p, &mut w, (0, 0, 0xc0, 0), &state(2, &[0, 0])).music, None);
    let scored = Battle::event(&mut p, &mut w, (2, 1, 1, 0), &[]);
    assert!(scored.line.is_none() && scored.sound.is_some());
    // Cut-off and oversized states are refused.
    assert_eq!(Battle::event(&mut p, &mut w, (0, 0, 0, 0), &state(4, &[0])), Reply::default());
    assert_eq!(Battle::event(&mut p, &mut w, (0, 0, 0, 0), &[]), Reply::default());
}

#[test]
fn flags_are_taken_dropped_captured_and_returned() {
    let (mut p, mut w) = battle([0, 1]);
    Battle::event(&mut p, &mut w, (0, 0, 0, 0), &state(2, &[0, 0]));
    w.tiles[9].foreground = FLAG;
    w.tiles[9].extra = Some(TileExtra::Known { kind: 16, bytes: vec![1] });
    let taken = Battle::event(&mut p, &mut w, (4, 1, 9, 0), &[]);
    assert_eq!(taken.sound, Some(("audio/balloon.wav", [48., 48.])));
    assert_eq!(line(taken), "`4P1`` got the `1Blue Bombers`` Flag!");
    assert_eq!(w.tiles[9].foreground, FLAG_GONE);
    let mut five = |id, value, extra| line(Battle::event(&mut p, &mut w, (5, id, value, extra), &[]));
    assert_eq!(five(1, 1, 0), "`4P1`` got the `1Blue Bombers`` Flag!");
    assert_eq!(five(1, 0xff, 1), "`4P1`` captured the `1Blue Bombers`` Flag!");
    five(1, 1, 0);
    assert_eq!(five(1, 0xff, 0), "`4P1`` dropped the `1Blue Bombers`` Flag!");
    assert_eq!(five(2, 1, 0), "`1P2`` returned the `1Blue Bombers`` Flag!");
    assert_eq!(five(-1, 1, 0), "The `1Blue Bombers`` Flag was returned!");
    assert_eq!(five(-1, 4, 0), "The flag was returned!``");
    assert_eq!(five(1, 5, 0), "`bP1 got an egg!``");
    assert_eq!(p.actors[&1].extra.battle.flag, 5);
    Battle::event(&mut p, &mut w, (6, 1, 0, 0), &[]);
    assert_eq!(p.actors[&1].extra.battle.team, NO_TEAM);
}

#[test]
fn dropped_flags_need_a_team_and_free_hands() {
    let free = Member::default();
    let playing = Member { team: 2, ..free };
    assert!(free.may_take(2) && !free.may_take(1626) && playing.may_take(5996));
    assert!(!Member { flag: 1, ..playing }.may_take(1626));
}

#[test]
fn a_free_for_all_lists_the_best_three() {
    let (mut p, _) = battle([4, 4]);
    for (id, score) in [(1, 2), (2, 2), (3, 1), (4, 5), (5, 9)] {
        let mut player = player();
        player.net_id = id;
        player.extra.battle = Member { team: if id == 5 { NO_TEAM } else { 4 }, flag: NO_TEAM, score };
        p.actors.insert(id, player);
    }
    assert_eq!(Battle::leaders(&p).iter().map(|p| p.net_id).collect::<Vec<_>>(), [4, 2, 1]);
}

#[test]
fn clocks_read_like_the_original() {
    let mut player = player();
    let now = Duration::from_millis(100_000);
    assert_eq!(clock_text(&player, now), None);
    player.race_start = Some(Duration::from_millis(34_950));
    assert_eq!(clock_text(&player, now).unwrap().0, "1:05.05");
    player.extra.countdown = (62.25, 7);
    assert_eq!(clock_text(&player, now), Some(("1:02.25  Score: 7".into(), [255; 4])));
    player.extra.countdown = (4.75, -1);
    assert_eq!(clock_text(&player, now), Some(("04.75".into(), [255, 0, 0, 255])));
}

#[test]
fn a_newcomer_sees_the_teams_flags_and_scores_of_a_running_battle() {
    let spawn = |extra: &str| {
        let text = format!(
            "spawn|avatar\nnetID|1\nname|Probe\ntype|remote\ninvis|0\nmstate|0\nsmstate|0\nposXY|32|98\ncolrect|0|0|20|30\n{extra}"
        );
        Player::spawn(text.as_bytes()).unwrap().extra.battle
    };
    assert_eq!(spawn("battle|1\nbflag|0\nbscore|250\n"), Member { team: 1, flag: 0, score: 250 });
    assert_eq!(spawn("battle|2\n"), Member { team: 2, flag: NO_TEAM, score: 0 });
    // Without a team the flag and score are not read.
    assert_eq!(spawn("bflag|0\nbscore|9\n"), Member::default());
}
