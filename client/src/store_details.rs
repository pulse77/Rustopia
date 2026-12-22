// SPDX-License-Identifier: MIT
//! Smaller parts of the shop: what its cross does, pages without tabs, team icons, item boxes,
//! picture alignment and disabled buttons.
//!
//! Read in 5.63: OnStoreRequest 140560580 (`enable_tabs`), StoreMenuAddScrollContent 1407b3110,
//! StoreMenuOnSelect 1407b68b0 (the cross), StoreMenuCreate 1407b5670 and
//! CreateStoreBottomSection 1407ad0c0 (pages without tabs), AddButton 1407a8f10, AddBanner
//! 1407a8760, AddBigBanner 1407a8ab0, AddCustomButton 14071a130, CreateIconButton 1407385d0,
//! SetupEntityIconFromTeam 14074c7b0, GetBorderFromString 1407457a0, ItemRenderComponent
//! 14057a040, GetItemBoxColorFromItemInfo 140438180, OnClickGenericDialogButton 1407481b0,
//! KillGenericDialogMenu 140746e50 and SendGenericDialogResultsToServer 140749720.
//!
//! 5.43 only, unverified in 5.63: a disabled button looks like any other, and the words "Buy"
//! and "Back" are as wide as described at [`Plain`]. Nothing here was compared with the running
//! game, and no captured page uses any of it.

use crate::render::{Action, Canvas, Hit, Rect, Resources, WHITE};

/// Darkening behind a page with tabs (1407b8d38, protocol 197 and later; the 5.63 client speaks
/// 230) and behind one without (1407b5c89).
const TABBED_SHADE: u32 = 0x7d;
const PLAIN_SHADE: u32 = 0x28;
const PANEL: [u8; 4] = [39, 125, 159, 210];
const BORDER: [u8; 4] = [135, 184, 204, 255];
const FRAME_ART: &str = "game/gui_box_white.rttex";
const BUTTON_ART: &str = "game/gui_box_upwhite.rttex";
const BOX_ART: &str = "game/gui_itembox.rttex";

fn ipad(v: f32, screen: f32) -> f32 {
    (v * screen).trunc() / 1024.
}
fn iphone(v: f32, screen: f32) -> f32 {
    (v * screen).trunc() / 480.
}
fn iphone_y(v: f32, screen: f32) -> f32 {
    (v * screen).trunc() / 320.
}
/// Text that can be put into a packet line.
fn clean(text: &str) -> bool {
    text.len() <= 128 && !text.contains(['|', '\n', '\r', '\0'])
}

/// Settings of the original that outlive a page, because they are global there.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Memory {
    plain: bool,
    focus: String,
}
impl Memory {
    /// Call for every page the server sends, after it was read.
    pub fn apply(&mut self, text: &str, page: &mut Details) {
        // A page that does not mention tabs looks like the one before it.
        if text.contains("enable_tabs") {
            self.plain = !text.contains("enable_tabs|1");
        }
        page.plain = self.plain;
        match &page.focus {
            Some(focus) => self.focus.clone_from(focus),
            None => page.focus = Some(self.focus.clone()),
        }
    }
}

/// One page's own settings.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Details {
    /// The page has no tabs, header or products, but a text and two buttons below it.
    pub plain: bool,
    /// Text of that box.
    pub about: String,
    /// The page the cross goes back to. Every new page forgets it.
    back: String,
    focus: Option<String>,
    /// A dialog button was pressed: the page's contents no longer react.
    pub answered: bool,
}
impl Details {
    /// Reads one record; others are left alone.
    pub fn read(&mut self, f: &[&str]) {
        let Some(value) = f.get(1) else { return };
        match f[0] {
            "set_description_text" => self.about = value.replace("<CR>", "\n"),
            "set_back_target" => self.back = (*value).into(),
            "set_back_focus" => self.focus = Some(format!("{value}_menu")),
            _ => {}
        }
    }
    /// What the cross and "Back" send when the page names one to go back to. The shop then
    /// stays open. Without one it closes with [`Self::close_packet`].
    pub fn back_packet(&self) -> Option<String> {
        let focus = self.focus.as_deref().unwrap_or("");
        (!self.back.is_empty() && clean(&self.back) && clean(focus))
            .then(|| format!("action|storenavigate\nitem|{}\nselection|{focus}\n", self.back))
    }
    /// Sent when the shop closes. A picture that opens a dialog closes it even when there is
    /// a page to go back to, and then names that page.
    pub fn close_packet(&self) -> String {
        let back = if clean(&self.back) { self.back.as_str() } else { "" };
        format!("action|killstore\nitem|{back}\n")
    }
    /// The page's darkening, from the one a page with tabs would have at this moment.
    pub fn shade(&self, tabbed: u8) -> u8 {
        if self.plain { (u32::from(tabbed) * PLAIN_SHADE / TABBED_SHADE) as u8 } else { tabbed }
    }
    /// Space around banners.
    pub fn gap(&self) -> f32 {
        if self.plain { 5. } else { 10. }
    }
}

/// Reply of a custom button with the action `dialog`. A shop page has no dialog name, but the
/// line is still there. The shop stays open; only its contents stop reacting (1407476bc).
pub fn dialog_reply(name: &str) -> String {
    format!("action|dialog_return\ndialog_name|\nbuttonClicked|{name}\n\n")
}

/// Moves to where a big banner goes. Unlike a small banner it leaves two rows of buttons free
/// when the line has already begun, and nothing otherwise (1407a8c01).
pub fn before_big_banner(x: &mut f32, y: &mut f32, gap: f32, button_height: f32) {
    if *x > gap {
        *x = gap;
        *y += 2. * button_height + gap;
    }
}

/// Screen positions of a page without tabs.
#[derive(Clone, Copy, Debug)]
pub struct Plain {
    pub panel: Rect,
    pub scroll: Rect,
    /// Width the page is laid out in.
    pub content: f32,
    /// The text box below the panel, and the text in it.
    about: Rect,
    text: Rect,
    buy: Rect,
    back: Rect,
    /// How wide "Back" is written.
    word: f32,
}
impl Plain {
    pub fn new(w: f32, h: f32) -> Self {
        let pad = ipad(10., w);
        let panel = Rect { x: pad, y: 2.4 * pad, w: 0.87 * w, h: h - 2. * pad - 0.3 * h };
        let inset = [iphone(5., w), iphone_y(5., h)];
        let scroll = Rect {
            x: panel.x + inset[0] + 1.,
            y: panel.y + inset[1] + 4.,
            w: panel.w - Self::sides(w) - 2.,
            h: panel.h - 2. * inset[1] - 5.,
        };
        let content = panel.w - 60.;
        let content = if w > 1200. { content.min(1200.) } else { content };

        let margin = ipad(12., w);
        let height = 0.26 * h;
        let about = Rect { x: panel.x, y: h - height - margin, w: panel.w - margin, h: height };
        let text = Rect {
            x: about.x + margin,
            y: h - height,
            w: about.w - 2. * margin - 10.,
            h: height - 2. * margin,
        };
        let side = w - (2. * margin + about.w + 10.);
        let buy = Rect { x: about.x + about.w + 10., y: about.y, w: side, h: 0.6 * side };
        let back = Rect { y: about.y + about.h - buy.h, ..buy };
        Self { panel, scroll, content, about, text, buy, back, word: side - 10. - ipad(10., w) }
    }
    fn sides(w: f32) -> f32 {
        2. * iphone(5., w) + 10.
    }
    /// The panel is no wider than what is on it needs. `widest` is the right edge of that.
    pub fn narrow(&mut self, widest: f32, w: f32) {
        let width = (self.scroll.w + 2.).min(widest + 16.);
        self.scroll.w = width - 2.;
        self.panel.w = width + Self::sides(w);
    }
    /// The text box, "Buy" and "Back". "Buy" buys the chosen product, and a page without tabs
    /// has none in 5.63: AddButton leaves such a page alone (1407a8fa7).
    pub fn draw_bottom(&self, c: &mut Canvas, res: &Resources, about: &str) {
        c.rect(self.about, PANEL);
        if let Some(art) = res.textures.get(FRAME_ART) {
            crate::world_hud::frame(c, art, self.about, BORDER, c.width as f32 / 1536.);
        }
        let line = f32::from(res.big.line_height).max(1.);
        // 26 lines to a screen on wide screens, else the small font at its own size.
        let height = if c.width > 1600 {
            c.height as f32 / 26.
        } else {
            f32::from(res.normal.line_height)
        };
        let scale = height / line;
        let lines = about.lines().map(|l| crate::dialog_view::wrap(res, l, scale, self.text.w));
        let text = lines.collect::<Vec<_>>().join("\n");
        let before = c.clip.replace(self.text);
        c.text(&res.big, &text, self.text.x, self.text.y, scale, WHITE, true);
        c.clip = before;

        let scale = self.word.max(0.) / res.big.text_width("Back", 1.).max(1.);
        for (word, r) in [("Buy", self.buy), ("Back", self.back)] {
            if let Some(art) = res.textures.get(BUTTON_ART) {
                c.nine_slice(art, r, BORDER, 6. * c.width as f32 / 1024.);
            }
            let x = r.x + (r.w - res.big.text_width(word, scale)) * 0.5;
            let y = r.y + 0.46 * r.h - line * scale * 0.5;
            c.text(&res.big, word, x, y, scale, WHITE, true);
        }
        c.hits.push(Hit { rect: self.back, action: Action::DialogCancel });
    }
}

/// What the `icon` of a custom button stands for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Icon {
    Item(u16),
    /// Column of `game_icons`: -10 is the first team, -11 the second.
    Team(u8),
    /// Takes up room but shows nothing.
    Blank,
    /// -1: there is no button at all.
    Gone,
}
impl Icon {
    pub fn new(number: i32) -> Self {
        match number {
            -1 => Self::Gone,
            ..=-10 => u8::try_from(-10 - i64::from(number)).map_or(Self::Blank, Self::Team),
            _ => match u16::try_from(number) {
                Ok(id) if id != 0 => Self::Item(id),
                _ => Self::Blank,
            },
        }
    }
}
/// Draws a team's icon; false when the sheet is missing or has no such column.
pub fn draw_team(c: &mut Canvas, res: &Resources, team: u8, r: Rect, tint: [u8; 4]) -> bool {
    let src = crate::battle::icon(team);
    let art = res.textures.get(crate::battle::ICONS);
    let Some(art) = art.filter(|t| src.x + src.w <= t.original_width as f32) else {
        return false;
    };
    c.blit(art, src, r, tint, false);
    true
}

/// The `border` of a custom button that shows an item. Team icons have none.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Border {
    /// Frame of `gui_itembox`.
    Frame(u8),
    /// `frame`: the colour the item's type has in the inventory.
    OfItem,
}
impl Border {
    pub fn named(name: &str) -> Option<Self> {
        Some(Self::Frame(match name {
            "blue" => 0,
            "beige" => 1,
            "red" => 2,
            "green" => 3,
            "yellow" => 4,
            "purple" => 5,
            "orange" => 6,
            "grey" => 7,
            "white" => 8,
            "pink" => 9,
            "redFavTab" => 10,
            "frame" => return Some(Self::OfItem),
            _ => return None,
        }))
    }
    /// `item_type` is the item's `action`; an unknown item gets the grey frame.
    fn frame(self, item_type: Option<u8>) -> u8 {
        match (self, item_type) {
            (Self::Frame(frame), _) => frame,
            (_, None | Some(37 | 64 | 129)) => 7,
            (_, Some(3)) => 6,
            (_, Some(8)) => 5,
            (_, Some(18 | 22 | 23 | 28)) => 1,
            (_, Some(19)) => 3,
            (_, Some(20 | 107)) => 8,
            _ => 0,
        }
    }
}
/// Draws the box over the whole icon and returns where the item goes: inside it, at 0.8 of its
/// size.
pub fn draw_box(
    c: &mut Canvas,
    res: &Resources,
    border: Border,
    item_type: Option<u8>,
    r: Rect,
) -> Rect {
    let frame = border.frame(item_type);
    // The favourites' red is the white frame in colour.
    let (cell, tint) = if frame == 10 { (8, [255, 0, 64, 255]) } else { (frame, WHITE) };
    let src =
        Rect { x: f32::from(cell % 3) * 40., y: f32::from(cell / 3) * 40., w: 40., h: 40. };
    if let Some(art) = res.textures.get(BOX_ART).filter(|t| src.y + 40. <= t.height as f32) {
        c.blit(art, src, r, tint, false);
    }
    Rect { x: r.x + 0.1 * r.w, y: r.y + 0.1 * r.h, w: 0.8 * r.w, h: 0.8 * r.h }
}

/// Part of a picture that lies left of and above its position, for `iconAlignment`. The names
/// are those of a label's `alignment`; any other means the upper left corner.
pub fn pivot(name: &str) -> [f32; 2] {
    match name {
        "ALIGNMENT_CENTER" => [0.5, 0.5],
        "ALIGNMENT_DOWN_CENTER" => [0.5, 1.],
        "ALIGNMENT_UPPER_RIGHT" => [1., 0.],
        "ALIGNMENT_DOWN_LEFT" => [0., 1.],
        "ALIGNMENT_UPPER_CENTER" => [0.5, 0.],
        "ALIGNMENT_LEFT_CENTER" => [0., 0.5],
        "ALIGNMENT_DOWN_RIGHT" => [1., 1.],
        "ALIGNMENT_RIGHT_CENTER" => [1., 0.5],
        _ => [0., 0.],
    }
}

/// `state:disabled` stops a button only this long after the page was filled (14071b3eb).
pub const DISABLED_AFTER_MS: f32 = 1000.;
pub fn pressable(disabled: bool, page_ms: f32) -> bool {
    !disabled || page_ms < DISABLED_AFTER_MS
}

#[cfg(test)]
#[path = "store_details_tests.rs"]
mod tests;
