// SPDX-License-Identifier: MIT
//! The moving parts of the trade window (5.63 TradeSelectComponent::OnTouchStart 1405a44d0 and
//! KillTradeMenu 140552ba0) and the rule for its "Check Prices" button.
use crate::render::Rect;
use std::time::Duration;

/// OneTimeBobEntity (140c74a80): up 10 px in 100 ms, then back down.
const BOB_HEIGHT: f32 = -10.;
const BOB_LEG: Duration = Duration::from_millis(100);
/// HideTradeMenuParent (1407c0cd0).
const FADE: Duration = Duration::from_millis(400);
/// The server protocol of feature 10 (1405ebe90).
const PRICES_PROTO: u32 = 195;

fn smoothstep(t: f32) -> f32 {
    t * t * (3. - 2. * t)
}

/// When each box was last pressed, the player's own four first.
#[derive(Clone, Debug, Default)]
pub struct Bobs([Option<Duration>; 8]);

impl Bobs {
    fn index(mine: bool, slot: usize) -> Option<usize> {
        (slot < 4).then_some(slot + if mine { 0 } else { 4 })
    }
    /// Every box bobs, filled or not. A press while it still moves changes nothing.
    pub fn press(&mut self, mine: bool, slot: usize, now: Duration) {
        let Some(i) = Self::index(mine, slot) else { return };
        if self.0[i].is_none_or(|at| now.saturating_sub(at) >= BOB_LEG * 2) {
            self.0[i] = Some(now);
        }
    }
    /// How far the box, its item, count and accept mark are moved down, in logical pixels.
    pub fn offset(&self, mine: bool, slot: usize, now: Duration) -> f32 {
        let Some(at) = Self::index(mine, slot).and_then(|i| self.0[i]) else { return 0. };
        let t = now.saturating_sub(at).as_secs_f32() / BOB_LEG.as_secs_f32();
        BOB_HEIGHT * if t < 1. { smoothstep(t) } else { 1. - smoothstep((t - 1.).min(1.)) }
    }
}

/// The side (true for the own one) and number of a box drawn by `draw_trade` at `rect`.
pub fn box_of(rect: Rect, [width, height]: [f32; 2]) -> Option<(bool, usize)> {
    let s = (width / 1024.).min(height / 768.);
    if s <= 0. {
        return None;
    }
    let mine = rect.x < width * 0.5;
    let panel = if mine { 10. * s } else { width - 378. * s };
    let slot = (((rect.x - panel) / s - 10.) / 80.).round();
    (0. ..4.).contains(&slot).then_some((mine, slot as usize))
}

/// Opacity of a window closed at `closed`, or None once it is gone. The boxes, items, counts
/// and accept marks are not part of the fade: they disappear at once.
pub fn closing_alpha(closed: Duration, now: Duration) -> Option<f32> {
    let gone = now.saturating_sub(closed);
    (gone < FADE).then(|| 1. - smoothstep(gone.as_secs_f32() / FADE.as_secs_f32()))
}

pub fn faded(color: [u8; 4], alpha: f32) -> [u8; 4] {
    [color[0], color[1], color[2], (f32::from(color[3]) * alpha.clamp(0., 1.)).round() as u8]
}

/// TradeMenu::Init (1407c29be) adds the button only for servers with feature 10.
pub fn prices_shown(server_proto: u32) -> bool {
    server_proto >= PRICES_PROTO
}

/// An empty partner box plays only cant_place_tile.wav; every other box also clicks.
pub fn box_clicks(mine: bool, item: u16) -> bool {
    mine || item != 0
}

#[cfg(test)]
#[path = "trade_motion_tests.rs"]
mod tests;
