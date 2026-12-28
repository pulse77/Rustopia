//! Movement of the shop: opening, closing and fading of the page and its popup, and scrolling
//! by dragging.
//!
//! Times and curves were checked in 5.63: StoreMenuCreateWithTab 1407b88e0, KillStoreMenu
//! 1407ae710, StorePopUpCreate 140796630, PopUpMenuOnSelect 1407954f0, Variant::Interpolate
//! 140d18520 and ScrollComponent (140caa7d0..140cacc60).

use crate::render::{Canvas, Rect};
use crate::store::{Purse, Store};

/// `eInterpolateType`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Ease {
    #[default]
    Linear,
    Smoothstep,
    To,
    From,
    ToQuartic,
    FromQuartic,
    BounceTo,
}
impl Ease {
    /// Names the server can send. Unknown ones become linear.
    pub fn named(name: &str) -> Self {
        match name {
            "INTERPOLATE_SMOOTHSTEP" | "INTERPOLATE_SMOOTHSTEP_AS_COLOR" => Self::Smoothstep,
            "INTERPOLATE_EASE_TO" => Self::To,
            "INTERPOLATE_EASE_FROM" => Self::From,
            "INTERPOLATE_EASE_TO_QUARTIC" => Self::ToQuartic,
            "INTERPOLATE_EASE_FROM_QUARTIC" => Self::FromQuartic,
            "INTERPOLATE_BOUNCE_TO" => Self::BounceTo,
            _ => Self::Linear,
        }
    }
    /// Variant::Interpolate 140d18520, for `t` from 0 to 1.
    pub fn at(self, t: f32) -> f32 {
        let t = t.clamp(0., 1.);
        let bounce = |from: f32, lift: f32| 7.5625 * (t - from) * (t - from) + lift;
        match self {
            Self::Linear => t,
            Self::Smoothstep => (3. - 2. * t) * t * t,
            Self::To => 1. - (1. - t).powi(2),
            Self::From => t * t,
            Self::ToQuartic => 1. - (1. - t).powi(4),
            Self::FromQuartic => t.powi(4),
            Self::BounceTo if t < 1. / 2.75 => bounce(0., 0.),
            Self::BounceTo if t < 2. / 2.75 => bounce(1.5 / 2.75, 0.75),
            Self::BounceTo if t < 2.5 / 2.75 => bounce(2.25 / 2.75, 0.9375),
            Self::BounceTo => bounce(2.625 / 2.75, 0.984375),
        }
    }
    /// Progress `ms` after the start of a movement of `length` ms that waits `delay` ms.
    fn progress(self, ms: f32, delay: f32, length: f32) -> f32 {
        self.at((ms - delay) / length)
    }
}

/// Height the panel grows from and shrinks to (1407b9bdf).
const FOLDED: f32 = 21.;
/// Darkening behind a page with tabs. 1407b8d38 picks 0x28 only below protocol 197, and 5.63
/// speaks 230. `store_details` lightens it for a page without tabs.
const PAGE_SHADE: f32 = 125.;
/// `g_targetAlpha`, 0.7 in the 5.63 dump (140796a2e). ErrorPopUpCreate 14078f70d sets it to
/// 0.8 for good, which is not ported.
const POPUP_SHADE: f32 = 0.7 * 255.;
/// Both the page and the popup are deleted this long after closing starts.
const CLOSE_MS: f32 = 500.;

/// How far the page's movements are. The default is a page at rest.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View {
    /// Alpha of the black rectangle behind the page.
    pub shade: u8,
    /// Unfolded part of the panel and of the scroll area, 0 to 1.
    pub panel: f32,
    pub scroll: f32,
    pub popup: PopupView,
    /// Time since the page was filled, for `add_entity_animation`.
    pub page_ms: f32,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PopupView {
    /// Alpha of the black rectangle behind the popup.
    pub shade: u8,
    /// Opacity of the box and, on top of that, of its buy button.
    pub panel: f32,
    pub button: f32,
}
impl Default for PopupView {
    fn default() -> Self {
        Self { shade: POPUP_SHADE as u8, panel: 1., button: 1. }
    }
}
impl Default for View {
    fn default() -> Self {
        let popup = PopupView::default();
        Self { shade: PAGE_SHADE as u8, panel: 1., scroll: 1., popup, page_ms: 0. }
    }
}
/// Height of a panel that is `full` high once unfolded.
pub fn unfolded(full: f32, part: f32) -> f32 {
    FOLDED + (full - FOLDED) * part
}

fn opening(ms: f32) -> View {
    View {
        shade: (PAGE_SHADE * Ease::Smoothstep.progress(ms, 1., 500.)) as u8,
        panel: Ease::BounceTo.progress(ms, 0., 1000.),
        scroll: Ease::BounceTo.progress(ms, 0., 900.),
        ..View::default()
    }
}
fn closing(ms: f32) -> View {
    let folded = Ease::From.progress(ms, 0., 450.);
    View {
        shade: (PAGE_SHADE * (1. - Ease::Smoothstep.progress(ms, 0., 450.))) as u8,
        panel: 1. - folded,
        scroll: 1. - folded,
        ..View::default()
    }
}
fn popup_opening(ms: f32) -> PopupView {
    PopupView {
        shade: (POPUP_SHADE * Ease::Smoothstep.progress(ms, 0., 400.)) as u8,
        panel: Ease::Smoothstep.progress(ms, 0., 300.),
        button: Ease::Smoothstep.progress(ms, 250., 300.),
    }
}
fn popup_closing(ms: f32) -> PopupView {
    PopupView {
        shade: (POPUP_SHADE * (1. - Ease::Smoothstep.progress(ms, 0., 400.))) as u8,
        panel: 1. - Ease::Smoothstep.progress(ms, 0., 500.),
        button: 1.,
    }
}

/// What to play after an update.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Sound {
    Open,
    Close,
}
impl Sound {
    pub fn file(self) -> &'static str {
        match self {
            Self::Open => "audio/dialog_open.wav",
            Self::Close => "audio/dialog_close.wav",
        }
    }
}

/// A page or popup the game has already closed but that is still fading out.
#[derive(Clone, Debug)]
pub struct Ghost {
    pub store: Store,
    pub purse: Purse,
    pub scroll: f32,
    since: f32,
}

/// Follows the open shop from frame to frame. All times are seconds.
#[derive(Clone, Debug, Default)]
pub struct Motion {
    /// The page as last seen, kept to draw it while it closes.
    last: Option<Ghost>,
    opened: f32,
    filled: f32,
    popup_opened: f32,
    closing: Option<Ghost>,
    popup_closing: Option<Ghost>,
    now: f32,
}
impl Motion {
    /// Call once per frame with the open shop, before drawing. `new_page` is set when
    /// the server sent a page since the last call.
    pub fn update(
        &mut self,
        shop: Option<(&Store, Purse, f32)>,
        new_page: bool,
        now: f32,
    ) -> Option<Sound> {
        self.now = now;
        let over = |ghost: &Option<Ghost>| {
            ghost.as_ref().is_some_and(|g| (now - g.since) * 1000. >= CLOSE_MS)
        };
        if over(&self.closing) {
            self.closing = None;
        }
        if over(&self.popup_closing) {
            self.popup_closing = None;
        }
        let Some((store, purse, scroll)) = shop else {
            self.popup_closing = None;
            let mut ghost = self.last.take()?;
            ghost.store.close_popup();
            ghost.since = now;
            self.closing = Some(ghost);
            return Some(Sound::Close);
        };
        let mut sound = None;
        let had_popup = self.last.as_ref().is_some_and(|g| g.store.popup_open());
        if self.last.is_none() {
            // Only a shop that was not open yet unfolds; another tab just replaces the page.
            self.opened = now;
            self.filled = now;
            self.closing = None;
            sound = Some(Sound::Open);
        } else if new_page {
            self.filled = now;
        }
        if store.popup_open() && !had_popup {
            self.popup_opened = now;
            self.popup_closing = None;
        } else if !store.popup_open() && had_popup {
            self.popup_closing = self.last.take().map(|g| Ghost { since: now, ..g });
        }
        match &mut self.last {
            Some(last) => {
                if last.store != *store {
                    last.store = store.clone();
                }
                (last.purse, last.scroll) = (purse, scroll);
            }
            None => self.last = Some(Ghost { store: store.clone(), purse, scroll, since: now }),
        }
        sound
    }
    fn ms(&self, since: f32) -> f32 {
        ((self.now - since) * 1000.).max(0.)
    }
    /// The open page.
    pub fn view(&self) -> View {
        View {
            popup: popup_opening(self.ms(self.popup_opened)),
            page_ms: self.ms(self.filled),
            ..opening(self.ms(self.opened))
        }
    }
    /// The page that is closing.
    pub fn closing(&self) -> Option<(&Ghost, View)> {
        let ghost = self.closing.as_ref()?;
        let page_ms = self.ms(self.filled);
        Some((ghost, View { page_ms, ..closing(self.ms(ghost.since)) }))
    }
    /// The popup that is closing over an open page.
    pub fn popup_closing(&self) -> Option<(&Ghost, PopupView)> {
        let ghost = self.popup_closing.as_ref()?;
        Some((ghost, popup_closing(self.ms(ghost.since))))
    }
    /// Whether the next frame will look different.
    pub fn moving(&self) -> bool {
        let popup = self.last.as_ref().is_some_and(|g| g.store.popup_open());
        self.closing.is_some()
            || self.popup_closing.is_some()
            || (self.last.is_some() && self.ms(self.opened) < 1050.)
            || (popup && self.ms(self.popup_opened) < 600.)
    }
}

/// Draws something at partial opacity as one picture, so overlapping parts do not show
/// through each other.
pub fn faded(c: &mut Canvas, area: Rect, opacity: f32, draw: impl FnOnce(&mut Canvas)) {
    if opacity >= 1. {
        return draw(c);
    }
    if c.list.is_some() {
        return c.layer(area, crate::gpu_list::UNCHANGED, opacity, draw);
    }
    let limit = |v: f32, max: u32| v.clamp(0., max as f32) as usize;
    let (x0, x1) = (limit(area.x.floor(), c.width), limit((area.x + area.w).ceil(), c.width));
    let (y0, y1) = (limit(area.y.floor(), c.height), limit((area.y + area.h).ceil(), c.height));
    let stride = c.width as usize * 4;
    let rows = (y0..y1).map(|y| y * stride + x0 * 4..y * stride + x1.max(x0) * 4);
    let before: Vec<u8> = rows.clone().flat_map(|row| c.pixels[row].to_vec()).collect();
    draw(c);
    let part = (opacity.max(0.) * 256.) as i32;
    let mut old = before.iter();
    for row in rows {
        for (new, old) in c.pixels[row].iter_mut().zip(&mut old) {
            let old = i32::from(*old);
            *new = (old + (((i32::from(*new) - old) * part) >> 8)) as u8;
        }
    }
}

/// Dragging and the glide after it (ScrollComponent). The position itself stays with the
/// caller and grows downwards; pointer positions are screen pixels.
#[derive(Clone, Copy, Debug, Default)]
pub struct Drag {
    held: Option<f32>,
    travelled: f32,
    scrolling: bool,
    velocity: f32,
}
impl Drag {
    /// 140cab286: past this distance the press is a scroll and no longer a click.
    const SWIPE: f32 = 25.;
    /// 140cab056.
    const POWER: f32 = 0.15;
    /// 140caaf83.
    const FRICTION: f32 = 0.1;
    /// A wheel step in OnInput 140cabfe0.
    const WHEEL: f32 = 10.;
    /// GameTimer counts in steps of 20 ms (5.43 GameTimer.c).
    const TICKS_PER_SECOND: f32 = 50.;

    pub fn press(&mut self, y: f32) {
        self.held = Some(y);
        self.travelled = 0.;
        self.scrolling = false;
    }
    /// True once the press has become a scroll; the button under it must then stay unpressed.
    pub fn moved(&mut self, y: f32) -> bool {
        if let Some(last) = self.held.filter(|_| y.is_finite()) {
            let step = y - last;
            self.held = Some(y);
            self.velocity += step * Self::POWER;
            self.travelled += step;
            self.scrolling |= self.travelled.abs() > Self::SWIPE;
        }
        self.scrolling
    }
    /// Ends the press and says whether it was a click. The page keeps gliding.
    pub fn release(&mut self) -> bool {
        self.held.take().is_some() && !self.scrolling
    }
    pub fn held(&self) -> bool {
        self.held.is_some()
    }
    /// The wheel pushes the page too; positive is up.
    pub fn wheel(&mut self, steps: f32) {
        if steps != 0. && steps.is_finite() {
            self.velocity += Self::WHEEL.copysign(steps);
        }
    }
    /// Glides over `pixels` and stops there; positive is up, as with the wheel.
    pub fn glide(&mut self, pixels: f32) {
        self.velocity += pixels * Self::FRICTION;
    }
    /// Stops at once, for a page that was replaced or closed.
    pub fn stop(&mut self) {
        *self = Self::default();
    }
    /// Moves `scroll` between 0 and `limit`; true when it changed.
    pub fn update(&mut self, scroll: &mut f32, limit: f32, seconds: f32) -> bool {
        let ticks = (seconds * Self::TICKS_PER_SECOND).max(0.);
        let before = *scroll;
        *scroll = (*scroll - ticks * self.velocity).clamp(0., limit.max(0.));
        self.velocity *= (1. - Self::FRICTION * ticks).max(0.);
        if self.velocity.abs() < 1e-6 {
            self.velocity = 0.;
        }
        (*scroll - before).abs() > 0.01
    }
}

#[cfg(test)]
#[path = "store_motion_tests.rs"]
mod tests;
