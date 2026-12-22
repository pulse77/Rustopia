// SPDX-License-Identifier: MIT
//! The Daily Reward menu, and the screen mode the server can set.
//!
//! The menu is the ordinary server dialog with three additions: a line of text over its first
//! nameless picture (the banner), a claim button that may be greyed, and two buttons with
//! packets of their own. Addresses are from the 5.63 runtime dump:
//! `OnDailyRewardRequest` 140559930, create 140708400, build 140707680, countdown text
//! 140707060, claim button state 140708a20, claim click 1407085b0, reset click 140708780 and
//! the generic dialog's own click handler 1407438ab.
use crate::{
    dialog::{Dialog, Record},
    render::{Canvas, Rect, Resources},
};

/// Sent by the inventory menu's Daily Reward button (5.43 only; the text exists in 5.63).
pub const OPEN: &str = "action|dailyrewardmenu\n";
const CLAIM: &str = "action|claimdailyreward\n";
const RESET: &str = "action|resetclaimdailyreward\n";
const CLAIM_NAME: &str = "claimbutton";
const RESET_NAME: &str = "resetclaim";
/// Shown when the server sends an empty countdown.
const NO_COUNTDOWN: &str = "SMASH PINATAS";
/// The original has no limit; every label lands on the same spot.
const MAX_LABELS: usize = 8;
const MAX_LABEL_BYTES: usize = 256;

/// What a click on one of the dialog's rows does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Click {
    /// Not a button of this menu: handle it like any other dialog button.
    Ordinary,
    /// Nothing is sent and the dialog stays open.
    Nothing,
    /// Send this as a type 2 text packet and close the dialog, without a `dialog_return`.
    Send(&'static str),
}

/// One line over the banner, placed relative to the banner's top left corner.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Label {
    pub x: f32,
    pub y: f32,
    pub scale: f32,
}

#[derive(Debug, Default, Clone, PartialEq)]
pub struct DailyReward {
    active: bool,
    banner: Option<usize>,
    claim: Option<usize>,
    reset: Option<usize>,
    can_claim: bool,
    countdowns: Vec<String>,
}

fn button_name(record: &Record) -> Option<&str> {
    match record {
        Record::Button { name, .. } | Record::Link { name, .. } => Some(name),
        _ => None,
    }
}

/// The picture named exactly `_image_`: an `add_image_button` with an empty name.
fn is_banner(record: &Record) -> bool {
    match record {
        Record::Image { caption, .. } => caption.is_empty(),
        Record::Link { name, image, .. } => name.is_empty() && image.is_some(),
        _ => false,
    }
}

impl DailyReward {
    /// While open, a second request is ignored (140708400).
    pub fn active(&self) -> bool {
        self.active
    }

    /// Start the menu for `dialog`, which was parsed from the same `text`. Returns false, and
    /// changes nothing, when the menu is already open.
    pub fn open(&mut self, text: &[u8], dialog: &Dialog) -> bool {
        if self.active {
            return false;
        }
        *self = Self { active: true, ..Self::default() };
        self.banner = dialog.records.iter().position(is_banner);
        // Without a banner the original stops here: no text, and dead claim and reset buttons.
        if self.banner.is_none() {
            return true;
        }
        for line in String::from_utf8_lossy(text).lines() {
            let mut fields = line.split('|');
            if fields.next() != Some("add_countdown") {
                continue;
            }
            // The third field is not read by the original.
            let countdown = fields.next().unwrap_or_default();
            self.can_claim = fields.nth(1) == Some("enable");
            if self.countdowns.len() < MAX_LABELS && countdown.len() <= MAX_LABEL_BYTES {
                self.countdowns.push(countdown.to_owned());
            }
        }
        // Only the first button whose name starts with each word is connected.
        let first = |word: &str| {
            dialog.records.iter().position(|r| button_name(r).is_some_and(|n| n.starts_with(word)))
        };
        self.claim = first(CLAIM_NAME);
        self.reset = first(RESET_NAME);
        true
    }

    /// Call whenever the dialog closes or is replaced.
    pub fn close(&mut self) {
        *self = Self::default();
    }

    /// Index of the dialog row that carries the countdown text.
    pub fn banner(&self) -> Option<usize> {
        self.banner
    }

    /// The claim button is drawn at half strength and takes no clicks until it is enabled.
    pub fn greyed(&self, record: usize) -> bool {
        self.claim == Some(record) && !self.can_claim
    }

    /// Ask this before the dialog's own button handling, for every dialog: the generic click
    /// handler treats these names the same way outside the Daily Reward menu.
    /// After `Send`, close the dialog and call [`Self::close`].
    pub fn click(&mut self, dialog: &Dialog, record: usize) -> Click {
        // The menu switches off the banner's own button.
        if self.greyed(record) || self.banner == Some(record) {
            return Click::Nothing;
        }
        let Some(name) = dialog.records.get(record).and_then(button_name) else {
            return Click::Ordinary;
        };
        if !name.starts_with(CLAIM_NAME) && !name.starts_with(RESET_NAME) {
            return Click::Ordinary;
        }
        let packet = if self.claim == Some(record) {
            Some(CLAIM)
        } else if self.reset == Some(record) && name == RESET_NAME {
            Some(RESET)
        } else {
            None
        };
        // The generic handler clears the open flag, so the server may send the menu again.
        self.active = false;
        packet.map_or(Click::Nothing, Click::Send)
    }

    /// Draw the countdown over the banner. `unit` is the dialog's size factor (its `s`).
    pub fn draw(&self, c: &mut Canvas, res: &Resources, banner: Rect, unit: f32) {
        for countdown in &self.countdowns {
            let (text, empty) = shown(countdown);
            let measure = |scale| [res.big.text_width(text, scale), res.big.text_height(text, scale)];
            if let Some(label) = place([banner.w / unit, banner.h / unit], empty, measure) {
                c.text(
                    &res.big,
                    text,
                    banner.x + label.x * unit,
                    banner.y + label.y * unit,
                    label.scale * unit,
                    [255; 4],
                    false,
                );
            }
        }
    }
}

fn shown(countdown: &str) -> (&str, bool) {
    if countdown.is_empty() { (NO_COUNTDOWN, true) } else { (countdown, false) }
}

/// 140707060. The wider the text, the smaller it gets; it is not truly centred. `measure`
/// gives the text's size at a scale. None when the text is too wide to have a size at all.
fn place(banner: [f32; 2], empty: bool, measure: impl Fn(f32) -> [f32; 2]) -> Option<Label> {
    if banner.iter().any(|side| !side.is_finite() || *side <= 0.) {
        return None;
    }
    let scale = if empty { 0.7 } else { 1. } - measure(1.)[0] / banner[0];
    if scale <= 0. {
        return None;
    }
    // The size read here is the scaled one (5.43 `TextRenderComponent::OnScaleChanged`).
    let [width, height] = measure(scale);
    Some(Label {
        x: banner[0] * 0.5 - width / 3.,
        y: banner[1] * 4. / 5. - if empty { 0. } else { height / 6. },
        scale,
    })
}

/// `OnHideMenusRequest` 14055a890 -> `App::SetScreenUIMode` 14039b6d0 -> `ApplyScreenMode`.
/// The original also has modes for screenshots and pet battles, which it sets itself.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum ScreenMode {
    #[default]
    Normal,
    /// The first-time tutorial: most buttons are away.
    Tutorial,
}

/// Parts of the world screen that depend on the mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    /// The panel along the top edge, which slides away over 0.2 seconds.
    TopPanel,
    /// Menu, chat, shop, photo and friends buttons on the right.
    RightButtons,
    EventButtons,
    /// The handle that drags the inventory up and down.
    InventoryHandle,
    Inventory,
    ChatLog,
    TouchControls,
}

impl ScreenMode {
    pub fn from_value(value: u32) -> Self {
        if value == 1 { Self::Tutorial } else { Self::Normal }
    }

    pub fn shows(self, part: Part) -> bool {
        self == Self::Normal
            || matches!(part, Part::Inventory | Part::ChatLog | Part::TouchControls)
    }

    /// Entering the tutorial mode closes the chat input and puts the inventory back in place.
    pub fn resets_panels(self) -> bool {
        self == Self::Tutorial
    }
}

#[cfg(test)]
#[path = "daily_reward_tests.rs"]
mod tests;
