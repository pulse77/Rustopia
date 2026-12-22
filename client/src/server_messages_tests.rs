// SPDX-License-Identifier: MIT
use super::*;

const MS: fn(u64) -> Duration = Duration::from_millis;

fn int(v: i32) -> Option<Variant> {
    Some(Variant::Int(v))
}
fn text(v: &str) -> Option<Variant> {
    Some(Variant::String(v.as_bytes().to_vec()))
}
fn send(m: &mut ServerMessages, name: &str, args: &[Option<Variant>], ms: u64) -> Option<String> {
    m.receive(name, args, MS(ms), 0xb3, false)
}

#[test]
fn the_count_starts_a_second_high_and_stops_at_zero() {
    let mut m = ServerMessages::default();
    send(&mut m, "OnSetMissionTimer", &[int(3661)], 1000);
    assert_eq!(clock(m.time_left(MS(1000)).unwrap()), "01:01:02");
    assert_eq!(clock(m.time_left(MS(1001)).unwrap()), "01:01:01");
    assert_eq!(clock(m.time_left(MS(9_000_000)).unwrap()), "00:00:00");
    send(&mut m, "HideTimer", &[], 0);
    assert!(m.time_left(MS(0)).is_none());
}

#[test]
fn a_zero_second_value_hides_the_count_and_keeps_the_text() {
    let mut m = ServerMessages::default();
    send(&mut m, "OnSetMissionTimer", &[int(5), int(1), text("Go")], 0);
    assert!(m.time_left(MS(0)).is_some());
    assert_eq!(m.extra_text(), "Go");
    send(&mut m, "OnSetMissionTimer", &[int(5), int(0), text("Done")], 0);
    assert!(m.time_left(MS(0)).is_none());
    assert_eq!(m.extra_text(), "Done");
    send(&mut m, "OnSetMissionTimer", &[int(5)], 0);
    assert_eq!(m.extra_text(), "");
}

#[test]
fn boss_health_picks_its_colour_and_needs_a_newer_server() {
    for (health, expected) in [(100, "`2"), (81, "`2"), (80, "`9"), (60, "`8"), (40, "`4"), (5, "`4")] {
        assert_eq!(boss_text(health), format!("{expected}Boss Health:{health}%``"));
    }
    let mut m = ServerMessages::default();
    m.receive("OnUpdateThanksGivingBossUI", &[int(9), int(50)], MS(0), 0xb2, false);
    assert!(m.time_left(MS(0)).is_none());
    send(&mut m, "OnUpdateThanksGivingBossUI", &[int(9), int(50)], 0);
    assert_eq!(m.extra_text(), "`8Boss Health:50%``");
    send(&mut m, "OnUpdateThanksGivingBossUI", &[int(9), int(0)], 0);
    assert!(m.time_left(MS(0)).is_none() && m.extra_text().is_empty());
}

#[test]
fn storyline_text_goes_to_the_console_once() {
    let mut m = ServerMessages::default();
    let args = [text("game/x.rttex"), text("Ahoy")];
    assert_eq!(send(&mut m, "OnShowDialogMessage", &args, 0).as_deref(), Some("Ahoy"));
    assert!(send(&mut m, "OnShowDialogMessage", &args, 0).is_none());
    assert!(send(&mut m, "OnShowDialogMessage", &[text("a"), text("")], 0).is_none());
}

#[test]
fn storyline_figures_go_with_the_mission() {
    assert_eq!([24, 25, 50, 100].map(stat_text), ["`424%``", "`825%``", "`250%``", "`6100%``"]);
    for end in ["OnHideDialogMessage", "OnEndMission"] {
        let mut m = ServerMessages::default();
        send(&mut m, "OnStorylineStatsUpdate", &[int(1), int(2), int(3)], 0);
        send(&mut m, "OnSetMissionTimer", &[int(5)], 0);
        assert_eq!(m.stats, Some([1, 2, 3]));
        send(&mut m, end, &[], 0);
        assert!(m.stats.is_none() && m.time_left(MS(0)).is_none());
    }
}

#[test]
fn an_npc_line_stays_until_cleared() {
    let mut m = ServerMessages::default();
    send(&mut m, "OnPersistentNPCMessage", &[int(7), text("Hi"), int(1)], 0);
    assert!(m.npc_line(MS(0)).is_none());
    assert_eq!(m.npc_line(MS(60_000)), Some((7, "Hi", 1.)));
    send(&mut m, "OnClearNPCMessage", &[], 60_000);
    assert_eq!(m.npc_line(MS(60_500)), Some((7, "Hi", 0.5)));
    assert!(m.npc_line(MS(61_000)).is_none());
    // Without the flag it lasts a second.
    send(&mut m, "OnPersistentNPCMessage", &[int(8), text("Yo"), int(0)], 70_000);
    assert_eq!(m.npc_line(MS(70_500)), Some((8, "Yo", 0.5)));
    assert!(m.npc_line(MS(71_000)).is_none());
}

#[test]
fn the_input_decides_the_npc_line() {
    let args = [int(1), text("Press"), text("Tap")];
    for (touch, expected) in [(false, "Press"), (true, "Tap")] {
        let mut m = ServerMessages::default();
        m.receive("OnPersistentNPCMessageInputDependent", &args, MS(0), 0, touch);
        assert_eq!(m.npc_line(MS(5000)).unwrap().1, expected);
    }
}

#[test]
fn npc_lines_hang_lower_when_zoomed_out() {
    // Zoom 1.5: 2 + 2 rows and 32 more.
    assert_eq!(npc_anchor([3, 10], 54, 2, 1.5), [112., 14. * 32. + 32.]);
    assert_eq!(npc_anchor([3, 10], 54, 2, 4.), [112., 12. * 32. + 16.]);
    // Too near the bottom: its own tile.
    assert_eq!(npc_anchor([3, 50], 54, 2, 1.5), [112., 50. * 32. + 32.]);
    assert_eq!(npc_anchor([3, 10], 54, GUZZLER, 1.5), [112., 320.]);
}

#[test]
fn hands_are_replaced_by_name_and_removed() {
    let mut m = ServerMessages::default();
    let hand = |name, kind, tile| [text(name), int(90), int(1), int(kind), int(tile), text("")];
    send(&mut m, "OnTutorialArrow", &hand("a", 0, 5), 0);
    send(&mut m, "OnTutorialArrow", &hand("b", 0, 6), 0);
    send(&mut m, "OnTutorialArrow", &hand("a", 0, 9), 0);
    assert_eq!(m.arrows.iter().map(|a| a.tile).collect::<Vec<_>>(), [6, 9]);
    // A target that cannot be followed still replaces the old hand.
    send(&mut m, "OnTutorialArrow", &hand("a", 1, 9), 0);
    assert_eq!(m.arrows.len(), 1);
    send(&mut m, "OnClearTutorialArrow", &[text("b")], 0);
    assert!(m.arrows.is_empty());
    send(&mut m, "OnTutorialArrow", &hand("a", 0, 5), 0);
    send(&mut m, "OnClearAllTutorialArrows", &[], 0);
    assert!(m.arrows.is_empty());
}

#[test]
fn a_hand_points_at_its_tile_and_nods() {
    assert_eq!(nod(MS(0)), 1.);
    assert!(nod(MS(250)) < 0.001);
    assert_eq!(nod(MS(1250)), 1.);
    let near = |a: [f32; 2], b: [f32; 2]| a.iter().zip(b).all(|(a, b)| (a - b).abs() < 0.001);
    // Below the tile, left of it, right of it.
    assert!(near(arrow_offset(0, MS(0)), [0., 24.]));
    assert!(near(arrow_offset(90, MS(0)), [-24., 0.]));
    assert!(near(arrow_offset(270, MS(0)), [24., 0.]));
}
