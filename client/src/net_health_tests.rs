// SPDX-License-Identifier: MIT
use super::*;

fn ms(value: u64) -> Duration {
    Duration::from_millis(value)
}

#[test]
fn a_slow_answer_warns_after_half_a_second_and_drops_after_thirty() {
    let mut clock = ReplyClock::default();
    assert_eq!(clock.update(ms(90_000), true, false), Link::Fine, "nothing was asked");
    clock.sent(ms(100));
    clock.sent(ms(550)); // the first request counts
    assert_eq!(clock.update(ms(600), true, false), Link::Fine);
    assert_eq!(clock.update(ms(601), true, false), Link::Slow);
    assert_eq!(clock.update(ms(30_100), true, false), Link::Slow);
    assert_eq!(clock.update(ms(30_101), true, true), Link::Slow, "the store is open");
    assert_eq!(clock.update(ms(30_101), false, false), Link::Fine, "outside a world");
    assert_eq!(clock.update(ms(30_101), true, false), Link::Lost);
}

#[test]
fn any_game_packet_ends_the_wait_and_the_next_request_starts_a_new_one() {
    let mut clock = ReplyClock::default();
    clock.sent(ms(0));
    assert_eq!(clock.update(ms(501), true, false), Link::Slow);
    assert!(clock.icon_visible(ms(801)));
    clock.answered();
    assert_eq!(clock.update(ms(802), true, false), Link::Fine);
    assert!(!clock.icon_visible(ms(802)));
    clock.sent(ms(1000));
    assert_eq!(clock.update(ms(1500), true, false), Link::Fine);
    assert_eq!(clock.update(ms(1501), true, false), Link::Slow);
}

#[test]
fn the_icon_blinks_every_300_ms_and_starts_hidden() {
    let mut clock = ReplyClock::default();
    clock.sent(ms(0));
    clock.update(ms(1000), true, false);
    clock.update(ms(1200), true, false); // the blink goes on from its start
    let seen = [1000, 1299, 1300, 1599, 1600, 1900].map(|t| clock.icon_visible(ms(t)));
    assert_eq!(seen, [false, false, true, true, false, true]);
}

#[test]
fn the_icon_hangs_below_the_right_edge_of_the_gem() {
    let gem = Rect { x: 1470., y: 420., w: 51., h: 52.5 };
    let r = icon_rect(gem, 1300., [32., 32.]);
    assert_eq!([r.x, r.y, r.w, r.h], [1489., 520., 32., 32.]);
}

#[test]
fn only_gems_and_pearls_are_balances() {
    let (mut gems, mut pearls) = (24, 0);
    assert!(collected(GEMS, 100, &mut gems, &mut pearls));
    assert!(collected(PEARLS, 5, &mut gems, &mut pearls));
    assert!(!collected(2, 9, &mut gems, &mut pearls));
    assert_eq!((gems, pearls), (124, 5));
}

#[test]
fn the_counter_waits_for_the_gem_and_then_counts_one_every_100_ms() {
    let mut counter = GemCounter::new(24);
    // Picked up, but still in the air.
    assert_eq!(counter.update(ms(1000), 0.02, 26), Counted::default());
    assert_eq!(counter.shown(), 24);
    counter.wake();
    let mut sounds = 0;
    let mut now = 1000;
    while counter.shown() != 26 {
        now += 20;
        assert!(now < 2000);
        sounds += u32::from(counter.update(ms(now), 0.02, 26).sound);
    }
    assert!((1200..=1220).contains(&now), "{now}");
    // The first update after a new counter also plays, as the original's does.
    assert_eq!(sounds, 3);
    assert_eq!(counter.update(ms(now + 20), 0.02, 26), Counted::default(), "asleep again");
}

#[test]
fn a_big_change_runs_faster_and_sounds_at_most_every_50_ms() {
    let mut counter = GemCounter::new(0);
    counter.balance_set(5000, false);
    assert!(counter.update(ms(1000), 0.02, 5000).sound);
    assert_eq!(counter.shown(), 200);
    let next = counter.update(ms(1050), 0.02, 5000);
    assert_eq!(next, Counted { changed: true, sound: false });
    assert!(counter.update(ms(1051), 0.02, 5000).sound);
    // Down as well, and by smaller steps when less is left.
    let mut counter = GemCounter::new(500);
    counter.balance_set(300, false);
    counter.update(ms(1000), 0.02, 300);
    assert_eq!(counter.shown(), 480);
}

#[test]
fn a_balance_can_also_jump() {
    let mut counter = GemCounter::new(10);
    counter.balance_set(1_000_000, true);
    assert_eq!(counter.shown(), 1_000_000);
    assert_eq!(counter.update(ms(1000), 0.02, 1_000_000), Counted::default());
}
