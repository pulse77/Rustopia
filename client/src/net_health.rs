// SPDX-License-Identifier: MIT
//! What the client itself does with the gem and pearl balances and with a slow server.
//!
//! Read in the 5.63 dump:
//! - Waiting for an answer: the clock starts in `OnPacketRequiringReplySent` (`14055b8a0`),
//!   called for a fist request from `HandleTouchAtWorldCoordinates` (`14057d592`) and for
//!   `respawn_spike` from `NetAvatar::OnTouchedDeadly` (`140513c5f`), and nowhere else. Every
//!   game update packet stops it (`OnGotPacketReply` `14055a470`, called from `14056426f` and
//!   `140564567`). `GameLogicComponent::OnUpdate` (`140562820`) looks at it, and
//!   `SetNetworkingProblem` (`14056c2b0`) shows or removes the blinking icon.
//! - Pickups: `ProcessTankUpdatePacket` (`140567188`, `140567202`) adds the object's count to
//!   the gems or pearls of the local player. `OnSetBux` (`14055eaa0`) replaces the gems.
//! - The gem counter: `RenderBuxComponent` (`140586ba0` and up). It sleeps until a gem has
//!   flown to it (`EffectObject::Update` `14042ae12`) or `OnSetBux` wakes it.
//!
//! The names come from 5.43. Not covered: the captcha that the timeout closes and the check
//! for a rewarded advertisement.
use crate::{
    assets::TextureData,
    render::{Canvas, Rect},
};
use std::time::Duration;

/// Beside the pearls (`GameData/UI/WorldUI/WorldUI.rcss`).
pub const PEARL_ICON: &str = "interface/large/pearl_icon_overlay.rttex";
pub const WARNING_ICON: &str = "interface/large/network.rttex";
pub const COUNTER_SOUND: &[u8] = b"audio/gem_pickup.wav";
pub const GEMS: u16 = 112;
pub const PEARLS: u16 = 12250;

/// `OnUpdate` 140562842 and 140562874; both are passed only by a later millisecond.
const SLOW_MS: u128 = 500;
const LOST_MS: u128 = 30_000;
/// The default `blinkSpeedMS` of `BlinkComponent` (`140c472b7`).
const BLINK_MS: u128 = 300;
/// `RenderBuxComponent` `140587c0d`: the shortest time between two sounds.
const SOUND_GAP_MS: u128 = 50;

/// What `ReplyClock::update` found.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Link {
    Fine,
    Slow,
    /// The server has been silent for too long: disconnect and log in again.
    Lost,
}

/// The time since the first request that the server has not answered.
#[derive(Clone, Debug, Default)]
pub struct ReplyClock {
    waiting: Option<Duration>,
    warning: Option<Duration>,
}
impl ReplyClock {
    /// A request went out that the server must answer. Later ones do not restart the clock.
    pub fn sent(&mut self, now: Duration) {
        self.waiting.get_or_insert(now);
    }

    /// A game update packet came in, of any type. The icon goes with the next update.
    pub fn answered(&mut self) {
        self.waiting = None;
    }

    /// Once per frame. An open store only holds back `Lost`.
    pub fn update(&mut self, now: Duration, in_world: bool, store_open: bool) -> Link {
        let passed = |limit| {
            self.waiting
                .is_some_and(|since| now.as_millis() > since.as_millis() + limit)
        };
        if !in_world || !passed(SLOW_MS) {
            self.warning = None;
            return Link::Fine;
        }
        let lost = passed(LOST_MS) && !store_open;
        self.warning.get_or_insert(now);
        if lost { Link::Lost } else { Link::Slow }
    }

    /// Whether the icon is in its visible half. The first update of the blink already turns it
    /// off, so it appears one blink after the warning starts.
    pub fn icon_visible(&self, now: Duration) -> bool {
        self.warning
            .is_some_and(|since| now.saturating_sub(since).as_millis() / BLINK_MS % 2 == 1)
    }
}

/// Where the icon goes: its upper right corner is a thirteenth of the screen's height below
/// the upper right corner of the counter's gem. It keeps its own size in pixels.
pub fn icon_rect(gem: Rect, screen_height: f32, size: [f32; 2]) -> Rect {
    Rect {
        x: gem.x + gem.w - size[0],
        y: gem.y + screen_height / 13.,
        w: size[0],
        h: size[1],
    }
}

/// Draws the icon; `gem` is the rectangle of the counter's gem on the canvas.
pub fn draw_icon(canvas: &mut Canvas, icon: &TextureData, gem: Rect) {
    let size = [icon.original_width as f32, icon.original_height as f32];
    let rect = icon_rect(gem, canvas.height as f32, size);
    canvas.texture(icon, rect, [255; 4]);
}

/// The local player picked up `count` of `item`. True when it is a balance and not an item for
/// the inventory. A later `OnSetBux` replaces the gems, so they are never counted twice.
pub fn collected(item: u16, count: u8, gems: &mut u64, pearls: &mut u64) -> bool {
    let balance = match item {
        GEMS => gems,
        PEARLS => pearls,
        _ => return false,
    };
    *balance = balance.saturating_add(count.into());
    true
}

/// What the counter did in one update.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Counted {
    /// The number on the screen changed.
    pub changed: bool,
    /// `COUNTER_SOUND` plays now.
    pub sound: bool,
}

/// The number next to the gem, which runs towards the balance.
#[derive(Clone, Debug, Default)]
pub struct GemCounter {
    value: f64,
    last: i64,
    awake: bool,
    next_sound: u128,
}
impl GemCounter {
    /// A new counter, as on entering a world: it shows the balance and sleeps.
    pub fn new(gems: u64) -> Self {
        Self { value: gems as f64, ..Default::default() }
    }

    pub fn shown(&self) -> u64 {
        self.value as u64
    }

    /// A gem's flight ended, or there was none to wait for.
    pub fn wake(&mut self) {
        self.awake = true;
    }

    /// `OnSetBux`: with a second argument other than zero the number jumps, otherwise it runs.
    pub fn balance_set(&mut self, gems: u64, jump: bool) {
        if jump {
            self.value = gems as f64;
        } else {
            self.awake = true;
        }
    }

    pub fn update(&mut self, now: Duration, dt: f32, gems: u64) -> Counted {
        let mut counted = Counted::default();
        if !self.awake || !dt.is_finite() || dt <= 0. {
            return counted;
        }
        let target = gems as f64;
        // The speed is per 20 ms, in whole milliseconds, and follows what is left to count.
        let speed = match (gems as i64).abs_diff(self.value as i64) {
            1000.. => 200.,
            100.. => 20.,
            11.. => 2.,
            _ => 0.2,
        };
        let step = speed * (f64::from(dt) * 1000.).round() / 20.;
        self.value += (target - self.value).clamp(-step, step);
        let number = self.value as i64;
        if number != self.last {
            self.last = number;
            counted.changed = true;
            let now = now.as_millis();
            if self.next_sound < now {
                self.next_sound = now + SOUND_GAP_MS;
                counted.sound = true;
            }
        }
        if number == gems as i64 {
            self.awake = false;
        }
        counted
    }
}

#[cfg(test)]
#[path = "net_health_tests.rs"]
mod tests;
