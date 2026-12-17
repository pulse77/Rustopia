//! Opt-in observation and test hooks at the network edge. Everything here is off by
//! default; with defaults the session and transport behave exactly as before.
use serde::{Deserialize, Serialize};
use std::{collections::VecDeque, time::Duration};

/// A game-level action the local player performed, as opposed to the mouse or key
/// gesture that caused it. Replaying these through the same session calls repeats them.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GameAction {
    /// The movement keys changed.
    Input(crate::avatar::Input),
    /// Punch, place, plant, use or wrench `tile` with `item` selected.
    Edit { tile: [i32; 2], item: u16 },
    /// Activate a door or other tile.
    Activate { tile: [i32; 2] },
    /// Activate whatever is nearby (the E key).
    ActivateNearby,
    /// Chat line or command.
    Chat(String),
}

/// Bounded record of local actions with session timestamps.
#[derive(Clone, Debug, Default)]
pub struct Journal {
    pub entries: Vec<(Duration, GameAction)>,
    last_input: Option<crate::avatar::Input>,
}

impl Journal {
    pub const LIMIT: usize = 200_000;
    pub fn push(&mut self, at: Duration, action: GameAction) {
        if let GameAction::Input(input) = &action {
            if self.last_input == Some(*input) {
                return;
            }
            self.last_input = Some(*input);
        }
        if self.entries.len() < Self::LIMIT {
            self.entries.push((at, action));
        }
    }
}

/// A server position correction of the local avatar.
#[derive(Clone, Copy, Debug)]
pub struct Correction {
    pub at: Duration,
    pub from: [f32; 2],
    pub to: [f32; 2],
}

impl Correction {
    pub fn distance(&self) -> f32 {
        (self.to[0] - self.from[0]).hypot(self.to[1] - self.from[1])
    }
}

/// Client-side interaction limits. Defaults are the recovered native values; the server
/// applies its own limits regardless.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct InteractionTuning {
    /// Fist range in blocks. Windows 1401aa994 returns (modifier + 2) * 32 pixels.
    pub punch_range: f32,
    /// Range in blocks for everything else (placing, wrench, consumables).
    /// Windows 1401aa8f4 returns (modifier + 2) * 32 pixels.
    pub build_range: f32,
    /// Extra margin around the avatar for collecting dropped items (native 0).
    pub pickup_margin: f32,
}

impl Default for InteractionTuning {
    fn default() -> Self {
        Self { punch_range: 2., build_range: 2., pickup_margin: 0. }
    }
}

impl InteractionTuning {
    /// Pixels the avatar's collision box grows on each side for the fist.
    pub fn punch_reach(&self) -> f32 {
        self.punch_range * 32.
    }
    /// Pixels the avatar's collision box grows on each side for other items.
    pub fn build_reach(&self) -> f32 {
        self.build_range * 32.
    }
    /// Windows 1401bb140 picks the getter by selected item: the fist uses the punch range,
    /// everything else the build range.
    pub fn reach_for(&self, item: u16) -> f32 {
        if item == 18 { self.punch_reach() } else { self.build_reach() }
    }
}

#[derive(Clone, Debug)]
pub struct TrafficEntry {
    pub at: Duration,
    pub outbound: bool,
    /// Made by this client for testing rather than received or produced by play.
    pub injected: bool,
    pub bytes: Vec<u8>,
}

/// Ring buffer of application packets in both directions.
#[derive(Clone, Debug)]
pub struct TrafficLog {
    pub entries: VecDeque<TrafficEntry>,
    pub capacity: usize,
    pub total: u64,
}

impl TrafficLog {
    pub fn new(capacity: usize) -> Self {
        Self { entries: VecDeque::new(), capacity: capacity.max(1), total: 0 }
    }
    pub fn push(&mut self, at: Duration, outbound: bool, injected: bool, bytes: &[u8]) {
        while self.entries.len() >= self.capacity {
            self.entries.pop_front();
        }
        // Large world maps are kept as a prefix; the viewer only summarizes them.
        let bytes = bytes[..bytes.len().min(64 * 1024)].to_vec();
        self.entries.push_back(TrafficEntry { at, outbound, injected, bytes });
        self.total += 1;
    }
}

/// Simulated network trouble, applied by this client to its own traffic.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct LinkConditions {
    /// Added one-way delay in both directions.
    pub latency_ms: u32,
    /// Random extra delay up to this many milliseconds. Order is always preserved.
    pub jitter_ms: u32,
    /// Share of unreliable outgoing packets (movement) dropped, 0-100.
    pub loss_percent: f32,
}

impl LinkConditions {
    pub fn is_clear(&self) -> bool {
        self.latency_ms == 0 && self.jitter_ms == 0 && self.loss_percent <= 0.
    }
    pub(super) fn delay(&self, rng: &mut u64) -> Duration {
        let jitter = if self.jitter_ms == 0 { 0 } else { next(rng) % (u64::from(self.jitter_ms) + 1) };
        Duration::from_millis(u64::from(self.latency_ms) + jitter)
    }
    pub(super) fn drops(&self, rng: &mut u64) -> bool {
        self.loss_percent > 0. && (next(rng) % 10_000) as f32 / 100. < self.loss_percent
    }
}

fn next(state: &mut u64) -> u64 {
    // xorshift64*: a test aid, not a security primitive.
    let mut x = (*state).max(1);
    x ^= x >> 12;
    x ^= x << 25;
    x ^= x >> 27;
    *state = x;
    x.wrapping_mul(0x2545_f491_4f6c_dd1d)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn journal_keeps_only_input_changes() {
        let mut journal = Journal::default();
        let idle = crate::avatar::Input::default();
        let right = crate::avatar::Input { right: true, ..idle };
        for input in [idle, idle, right, right, idle] {
            journal.push(Duration::ZERO, GameAction::Input(input));
        }
        journal.push(Duration::ZERO, GameAction::ActivateNearby);
        assert_eq!(journal.entries.len(), 4);
    }

    #[test]
    fn traffic_log_is_bounded() {
        let mut log = TrafficLog::new(3);
        for i in 0..5u8 {
            log.push(Duration::ZERO, i % 2 == 0, false, &[i]);
        }
        assert_eq!(log.entries.len(), 3);
        assert_eq!(log.total, 5);
        assert_eq!(log.entries[0].bytes, [2]);
    }

    #[test]
    fn link_conditions_default_clear_and_bounded() {
        assert!(LinkConditions::default().is_clear());
        let link = LinkConditions { latency_ms: 50, jitter_ms: 20, loss_percent: 0. };
        let mut rng = 7;
        for _ in 0..100 {
            let d = link.delay(&mut rng).as_millis();
            assert!((50..=70).contains(&d));
            assert!(!link.drops(&mut rng));
        }
    }
}

#[cfg(test)]
mod reach_tests {
    use super::InteractionTuning;

    #[test]
    fn native_ranges_are_two_blocks_and_split_by_item() {
        let mut t = InteractionTuning::default();
        assert_eq!((t.reach_for(18), t.reach_for(2)), (64., 64.));
        t.punch_range = 5.;
        assert_eq!((t.reach_for(18), t.reach_for(32), t.reach_for(2)), (160., 64., 64.));
        assert_eq!(crate::interaction::consumable_reach(0x12ec, &[0; 9], t.build_reach()), Some(96.));
        // Settings saved before the split still load with native ranges.
        let old: InteractionTuning = serde_json::from_str(r#"{"reach":64.0,"pickup_margin":8.0}"#).unwrap();
        assert_eq!((old.punch_range, old.build_range, old.pickup_margin), (2., 2., 8.));
    }
}
