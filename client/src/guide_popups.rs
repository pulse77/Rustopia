// SPDX-License-Identifier: MIT
//! What the server opens for new players: the "Start the Tutorial" popup, the camera lock, the
//! help window, the Community Hub, and whether the menu offers "Secure My Account".
//!
//! Read in 5.63: OnFTUECameraLock 140559f80, ShowStartFTUEPopup 14056cba0, CloseFTUEPopup
//! 14078f370, SetHasAccountSecured 14056bea0, OnHelpRequest 14055a4b0, the help records
//! 1407510b0, OnCommunityHubRequest 1405591a0 and CommunityHub_TabOnSelect 1406faac0.
//! 5.43 only, unverified in 5.63: the sizes and colours of the windows, the fields of the hub's
//! records, what its buttons and Back do, and how the camera uses the lock.
//!
//! Every text sent (type 2), always after a click:
//! - `ftue_start_popup_close`: the tutorial popup's button or cross.
//! - `action|communitytabs`, `type|x`: a tab of the hub, or Back when the page names a target.
//! - `action|friends`, `delay|500`: Back in the hub otherwise.
//! - `action|dialog_return` with `buttonClicked|x`: a hub world button without a link.
//! - `action|AccountSecurity`, `location|pausemenu`: [`SECURE_ACCOUNT`]. The server answers with
//!   its own flow; nothing here asks for or holds account details.
use crate::{
    auction_page::{Scroll, trim},
    network::wire::Variant,
    render::{Canvas, Rect, Resources, WHITE},
    store_motion::{Ease, unfolded},
};

/// The menu button's text and what a click on it sends.
pub const SECURE_LABEL: &str = "Secure My Account";
pub const SECURE_ACCOUNT: &str = "action|AccountSecurity\nlocation|pausemenu\n";
/// How long the zoom on entering a world takes.
pub const ENTRY_ZOOM_MS: u32 = 1000;

const POPUP_PICTURE: &str = "interface/large/gui_shop_buybanner.rttex";
/// SetHelpVideoSelectedOverlay draws this sheet's first picture over the chosen button.
const OUTLINE: &str = "interface/large/store_buttons.rttex";
/// Stands in for a world picture that is not downloaded.
const WORLD_PICTURE: &str = "interface/large/social_buttons01.rttex";
const FRAME: &str = "game/gui_box_white.rttex";
const BUTTON: &str = "game/gui_box_upwhite.rttex";
const CROSS: &str = "interface/cross.rttex";

const PICTURE_CELL: [f32; 2] = [512., 200.];
const ROW_CELL: [f32; 2] = [256., 128.];
const TAB_CELL: [f32; 2] = [115., 80.];
// The game writes colours as 0xBBGGRRAA.
const PANEL: [u8; 4] = [39, 125, 159, 210];
const POPUP_PANEL: [u8; 4] = [39, 125, 159, 160];
const BORDER: [u8; 4] = [135, 184, 204, 255];
const NOTE: [u8; 4] = [164, 225, 255, 255];
/// Rewrite resource policy, not a native limit.
const MOST_RECORDS: usize = 512;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Click {
    /// Swallows clicks on a window and the shade behind it.
    Nothing,
    /// The button or the cross of the tutorial popup.
    ClosePopup,
    Back,
    Tab(usize),
    Row(usize),
}

/// What the session has to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Do {
    /// Send this type-2 text.
    Send(String),
    Join(String),
    /// Offer to open this website; ask the player first.
    Link(String),
    /// Show this text as an ordinary server dialog.
    Dialog(String),
    Sound(&'static str),
}

// ---- Camera --------------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq)]
struct Shot {
    position: [f32; 2],
    /// Only the first number is used for our single zoom.
    scale: [f32; 2],
    locked: bool,
    valid: bool,
}
impl Default for Shot {
    fn default() -> Self {
        Self { position: [0.; 2], scale: [1.; 2], locked: false, valid: false }
    }
}
impl Shot {
    fn zoom(&self) -> f32 {
        if self.scale[0].is_finite() { self.scale[0].clamp(0.05, 20.) } else { 1. }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct CameraLock {
    now: Shot,
    next: Shot,
}
impl CameraLock {
    fn receive(&mut self, args: &[Option<Variant>]) {
        let shot = Shot {
            position: vec2(args, 1).map(|v| (v + 0.5).floor()),
            scale: vec2(args, 2),
            locked: int(args, 0) != 0,
            valid: true,
        };
        *(if int(args, 3) == 0 { &mut self.now } else { &mut self.next }) = shot;
    }
    /// Where the camera looks instead of at the player.
    pub fn focus(&self) -> Option<[f32; 2]> {
        self.now.locked.then_some(self.now.position)
    }
    /// The zoom while locked, given the best zoom for the screen.
    pub fn zoom(&self, best: f32) -> Option<f32> {
        self.now.locked.then(|| best * self.now.zoom())
    }
    /// Takes over the lock kept for this world. Returns the zoom to ease to over
    /// [`ENTRY_ZOOM_MS`], or nothing when none was kept.
    pub fn enter_world(&mut self, best: f32) -> Option<f32> {
        self.now = std::mem::take(&mut self.next);
        self.now.valid.then(|| best * self.now.zoom())
    }
}

// ---- Records -------------------------------------------------------------------------------

#[derive(Debug, Clone, Default, PartialEq)]
struct Art {
    path: String,
    cell: [i32; 2],
}

#[derive(Debug, Clone, PartialEq)]
struct Tab {
    code: String,
    art: Art,
    description: String,
}

#[derive(Debug, Clone, PartialEq)]
enum Row {
    /// A picture that opens a website.
    Video { url: String, art: Art, description: String },
    /// A picture of a world.
    World { url: String, prompt: String, name: String, art: Art, description: String },
    /// A framed line of text for a world.
    Featured { code: String, text: String, url: String, prompt: String },
    Welcome(Art),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Help,
    Hub,
}

#[derive(Debug, Clone, PartialEq)]
struct Window {
    kind: Kind,
    tabs: Vec<Tab>,
    rows: Vec<Row>,
    description: String,
    back_target: String,
    selected: Option<usize>,
    scroll: Scroll,
    opened: Option<f32>,
}

fn arg<'a>(args: &'a [Option<Variant>], index: usize) -> Option<&'a Variant> {
    args.get(index).and_then(Option::as_ref)
}
/// Missing numbers read as 0, as in the game.
fn int(args: &[Option<Variant>], index: usize) -> i32 {
    match arg(args, index) {
        Some(Variant::Int(v)) => *v,
        Some(Variant::UInt(v)) => *v as i32,
        _ => 0,
    }
}
fn vec2(args: &[Option<Variant>], index: usize) -> [f32; 2] {
    match arg(args, index) {
        Some(Variant::Vec2(v)) => v.map(|v| if v.is_finite() { v } else { 0. }),
        _ => [0.; 2],
    }
}
fn string(args: &[Option<Variant>], index: usize) -> Option<String> {
    match arg(args, index) {
        Some(Variant::String(bytes)) => Some(String::from_utf8_lossy(bytes).into_owned()),
        _ => None,
    }
}
fn number(text: &str) -> i32 {
    let text = text.trim_start();
    let end = text
        .char_indices()
        .find(|&(i, c)| !(c.is_ascii_digit() || i == 0 && (c == '-' || c == '+')))
        .map_or(text.len(), |(i, _)| i);
    text[..end].parse().unwrap_or(0)
}
fn website(url: &str) -> bool {
    let url_start = url.get(..8).unwrap_or(url).to_ascii_lowercase();
    (url_start.starts_with("https://") || url_start.starts_with("http://"))
        && !url.chars().any(|c| c.is_control() || c.is_whitespace())
}
/// The pages CommunityHubMenuCreateType fills with a generic dialog.
fn dialog_page(kind: &str) -> bool {
    matches!(
        kind,
        "community_communityworlds"
            | "communityworlds_toprated"
            | "communityworlds_toptoday"
            | "communityworlds_topyesterday"
            | "communityworlds_topoverall"
    )
}

impl Window {
    fn new(kind: Kind) -> Self {
        Self {
            kind,
            tabs: Vec::new(),
            rows: Vec::new(),
            description: String::new(),
            back_target: String::new(),
            selected: None,
            scroll: Scroll::default(),
            opened: None,
        }
    }

    fn fill(&mut self, text: &str, tab: &str) {
        self.tabs.clear();
        self.rows.clear();
        self.description.clear();
        self.back_target.clear();
        self.selected = None;
        self.scroll = Scroll::default();
        let mut described = None;
        for line in text.lines().take(MOST_RECORDS) {
            let f: Vec<&str> = line.split('|').collect();
            let at = |i: usize| f.get(i).copied().unwrap_or("").to_string();
            let art = || Art {
                path: at(3).trim_start_matches('/').into(),
                cell: [number(&at(5)).max(0), number(&at(6)).max(0)],
            };
            let video = || Row::Video { url: at(1), art: art(), description: at(4) };
            match (self.kind, f[0]) {
                (_, "set_description_text") => described = Some(at(1)),
                (Kind::Help, "add_button") if f.len() >= 3 => self.rows.push(video()),
                (Kind::Hub, "add_commnty_growtorial_bttn" | "add_cmmnty_inflncr_bttn") if f.len() >= 3 => {
                    self.rows.push(video());
                }
                (Kind::Hub, "add_cmmnty_wotd_bttn") if f.len() >= 3 => self.rows.push(Row::World {
                    url: at(1),
                    prompt: at(7),
                    name: at(2),
                    art: art(),
                    description: at(4),
                }),
                (Kind::Hub, "add_cmmnty_ft_wrld_bttn") if f.len() >= 6 => self.rows.push(Row::Featured {
                    code: at(1),
                    text: at(2).replace("<CR>", "\n") + "``",
                    url: at(4),
                    prompt: at(5),
                }),
                (Kind::Hub, "add_welcome_image") if f.len() >= 3 => self.rows.push(Row::Welcome(art())),
                (Kind::Hub, "set_back_target") => self.back_target = at(1),
                (Kind::Hub, "select_item") => {
                    let code = at(1);
                    self.selected = self.rows.iter().position(|row| row.code() == code);
                }
                (Kind::Hub, "add_tab_button") if f.len() >= 8 => {
                    self.tabs.push(Tab { code: at(1), art: art(), description: at(4) });
                }
                _ => {}
            }
        }
        let shown = self.tabs.iter().find(|one| one.code == tab).map(|one| one.description.clone());
        self.description = described.or(shown).unwrap_or_default();
    }

    /// Milliseconds since the window was first drawn.
    fn age(&mut self, time: f32) -> f32 {
        (time - *self.opened.get_or_insert(time)) * 1000.
    }
}

impl Row {
    fn code(&self) -> &str {
        match self {
            Self::Video { url, .. } | Self::World { url, .. } => url,
            Self::Featured { code, .. } => code,
            Self::Welcome(_) => "",
        }
    }
}

// ---- State ---------------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
struct Popup {
    title: String,
    text: String,
    opened: Option<f32>,
}

#[derive(Debug, Default)]
pub struct GuidePopups {
    pub camera: CameraLock,
    secured: bool,
    popup: Option<Popup>,
    window: Option<Window>,
    /// `g_communitySelectedCodeName`; outlives the window.
    tab: String,
}

impl GuidePopups {
    /// The calls [`Self::receive`] handles.
    pub const CALLS: [&'static str; 5] = [
        "OnFTUECameraLock",
        "ShowStartFTUEPopup",
        "SetHasAccountSecured",
        "OnHelpRequest",
        "OnCommunityHubRequest",
    ];

    /// Takes the server's call by name; other names do nothing. `dialog_open`: a server dialog
    /// is on screen, over which the help window does not open.
    pub fn receive(
        &mut self,
        name: &str,
        args: &[Option<Variant>],
        dialog_open: bool,
    ) -> Result<Vec<Do>, String> {
        let text = |index| string(args, index).ok_or_else(|| format!("{name} needs a text"));
        match name {
            "OnFTUECameraLock" => self.camera.receive(args),
            "SetHasAccountSecured" => self.secured = int(args, 0) != 0,
            "ShowStartFTUEPopup" => {
                self.popup = Some(Popup { title: text(0)?, text: text(1)?, opened: None });
            }
            "OnHelpRequest" => {
                let text = text(0)?;
                let open = self.window.as_ref().is_some_and(|window| window.kind == Kind::Help);
                if !open && dialog_open {
                    return Ok(Vec::new());
                }
                return Ok(self.show(Kind::Help, &text));
            }
            "OnCommunityHubRequest" => {
                let text = text(0)?;
                if let Some(kind) = text.lines().find_map(|line| line.strip_prefix("community_hub_type|")) {
                    self.tab = kind.split('|').next().unwrap_or("").into();
                }
                if dialog_page(&self.tab) {
                    // The game shows this dialog inside the hub, we show it in its own window.
                    self.window = None;
                    return Ok(vec![Do::Dialog(dialog_part(&text))]);
                }
                return Ok(self.show(Kind::Hub, &text));
            }
            _ => {}
        }
        Ok(Vec::new())
    }

    fn show(&mut self, kind: Kind, text: &str) -> Vec<Do> {
        let known = self.window.as_ref().is_some_and(|window| window.kind == kind);
        if !known {
            self.window = Some(Window::new(kind));
        }
        if let Some(window) = &mut self.window {
            window.fill(text, &self.tab);
        }
        if known { Vec::new() } else { vec![Do::Sound("audio/dialog_open.wav")] }
    }

    /// The menu shows [`SECURE_LABEL`].
    pub fn offers_security(&self, has_grow_id: bool, protocol: u32) -> bool {
        has_grow_id && !self.secured && protocol > 0x22
    }

    /// A window covers the game.
    pub fn is_open(&self) -> bool {
        self.popup.is_some() || self.window.is_some()
    }

    /// Without telling the server, as when a world is left. The camera stays for
    /// [`CameraLock::enter_world`].
    pub fn close(&mut self) {
        self.popup = None;
        self.window = None;
    }

    /// Carry out the results in order.
    pub fn click(&mut self, click: Click) -> Vec<Do> {
        if self.popup.is_some() {
            if click != Click::ClosePopup {
                return Vec::new();
            }
            self.popup = None;
            return vec![Do::Send("ftue_start_popup_close".into())];
        }
        let Some(window) = &mut self.window else { return Vec::new() };
        match click {
            Click::Back => {
                let mut todo = vec![Do::Sound("audio/dialog_close.wav")];
                if window.kind == Kind::Hub {
                    todo.push(Do::Send(match window.back_target.as_str() {
                        "" => "action|friends\ndelay|500\n".into(),
                        target => tab_request(target),
                    }));
                }
                self.window = None;
                todo
            }
            Click::Tab(index) => {
                let Some(tab) = window.tabs.get(index) else { return Vec::new() };
                self.tab = tab.code.clone();
                window.description = tab.description.clone();
                let asks = ["community_", "communityworlds_"].iter().any(|part| tab.code.contains(part));
                asks.then(|| Do::Send(tab_request(&tab.code))).into_iter().collect()
            }
            Click::Row(index) => {
                let Some(row) = window.rows.get(index) else { return Vec::new() };
                match row {
                    Row::Video { description, .. } | Row::World { description, .. } => {
                        window.selected = Some(index);
                        if !description.is_empty() {
                            window.description = description.clone();
                        }
                    }
                    _ => {}
                }
                let (url, prompt) = match row {
                    Row::Video { url, .. } => {
                        return website(url).then(|| Do::Link(url.clone())).into_iter().collect();
                    }
                    Row::World { url, prompt, .. } | Row::Featured { url, prompt, .. } => (url, prompt),
                    Row::Welcome(_) => return Vec::new(),
                };
                if url.is_empty() {
                    let code = row.code();
                    return vec![Do::Send(format!(
                        "action|dialog_return\ndialog_name|\nbuttonClicked|{code}\n\n"
                    ))];
                }
                if url == "OPENWORLD" {
                    let to = prompt.clone();
                    if to.is_empty() {
                        return Vec::new();
                    }
                    self.window = None;
                    return vec![Do::Join(to)];
                }
                website(url).then(|| Do::Link(url.clone())).into_iter().collect()
            }
            Click::Nothing | Click::ClosePopup => Vec::new(),
        }
    }

    pub fn escape(&mut self) -> Vec<Do> {
        self.click(if self.popup.is_some() { Click::ClosePopup } else { Click::Back })
    }

    pub fn wheel(&mut self, turns: f32) {
        if let Some(window) = self.window.as_mut().filter(|_| self.popup.is_none()) {
            window.scroll.wheel(turns, 1.);
        }
    }

    /// Pictures to give `Resources::load_art` before drawing.
    pub fn art(&self) -> Vec<String> {
        let mut paths = Vec::new();
        if self.popup.is_some() {
            paths.push(POPUP_PICTURE.to_string());
        }
        if let Some(window) = &self.window {
            paths.extend([OUTLINE, WORLD_PICTURE].map(String::from));
            paths.extend(window.tabs.iter().map(|tab| tab.art.path.clone()));
            paths.extend(window.rows.iter().filter_map(|row| match row {
                Row::Video { art, .. } | Row::World { art, .. } | Row::Welcome(art) => Some(art.path.clone()),
                Row::Featured { .. } => None,
            }));
        }
        paths.retain(|path| !path.is_empty());
        paths.sort_unstable();
        paths.dedup();
        paths
    }

    /// Draws the open windows and returns their click areas, the last on top. `time` in seconds.
    pub fn draw(&mut self, c: &mut Canvas, res: &Resources, time: f32) -> Vec<(Rect, Click)> {
        let mut clicks = Vec::new();
        if let Some(window) = &mut self.window {
            window.draw(c, res, time, &self.tab, &mut clicks);
        }
        if let Some(popup) = &mut self.popup {
            clicks.clear();
            popup.draw(c, res, time, &mut clicks);
        }
        clicks
    }
}

fn tab_request(kind: &str) -> String {
    format!("action|communitytabs\ntype|{kind}\n")
}

/// The records of a hub page that belong to its dialog.
fn dialog_part(text: &str) -> String {
    const HUB: [&str; 5] =
        ["community_hub_type", "add_tab_button", "set_back_target", "set_description_text", "select_item"];
    let mut out = String::new();
    for line in text.lines().filter(|line| !HUB.contains(&line.split('|').next().unwrap_or(""))) {
        out += line;
        out.push('\n');
    }
    out
}

// ---- Drawing -------------------------------------------------------------------------------

fn ipad(v: f32, screen: f32) -> f32 {
    (v * screen).trunc() / 1024.
}
fn iphone(v: f32, screen: f32) -> f32 {
    (v * screen).trunc() / 480.
}
fn iphone_y(v: f32, screen: f32) -> f32 {
    (v * screen).trunc() / 320.
}
fn line(res: &Resources) -> f32 {
    f32::from(res.big.line_height).max(1.)
}
fn fade(colour: [u8; 4], part: f32) -> [u8; 4] {
    [colour[0], colour[1], colour[2], (f32::from(colour[3]) * part.clamp(0., 1.)) as u8]
}
fn wrapped(res: &Resources, text: &str, scale: f32, width: f32) -> String {
    let lines = text.lines().map(|line| crate::dialog_view::wrap(res, line, scale, width));
    lines.collect::<Vec<_>>().join("\n")
}
/// Text centred in `r`, at most `height` tall.
fn centred(c: &mut Canvas, res: &Resources, text: &str, r: Rect, height: f32, colour: [u8; 4]) {
    let scale = height / line(res);
    let scale = scale * (r.w * 0.9 / res.big.text_width(text, scale).max(1.)).min(1.);
    let (w, h) = (res.big.text_width(text, scale), line(res) * scale);
    c.text(&res.big, text, r.x + (r.w - w) * 0.5, r.y + (r.h - h) * 0.5, scale, colour, true);
}
/// One picture of a sheet. False when the sheet is not there.
fn cell(c: &mut Canvas, res: &Resources, art: &Art, size: [f32; 2], r: Rect, tint: [u8; 4]) -> bool {
    let Some(texture) = res.textures.get(&art.path) else { return false };
    let src = Rect { x: art.cell[0] as f32 * size[0], y: art.cell[1] as f32 * size[1], w: size[0], h: size[1] };
    if src.x + src.w > texture.original_width as f32 || src.y + src.h > texture.original_height as f32 {
        return false;
    }
    c.blit(texture, src, r, tint, true);
    true
}

impl Popup {
    /// StorePopUpCreate with a picture above the title.
    fn draw(&mut self, c: &mut Canvas, res: &Resources, time: f32, clicks: &mut Vec<(Rect, Click)>) {
        let (w, h) = (c.width as f32, c.height as f32);
        let ms = (time - *self.opened.get_or_insert(time)) * 1000.;
        let part = |delay: f32, length: f32| Ease::Smoothstep.at((ms - delay) / length);
        let screen = Rect { x: 0., y: 0., w, h };
        c.rect(screen, [0, 0, 0, (178.5 * part(0., 400.)) as u8]);
        clicks.push((screen, Click::Nothing));
        let (panel, button_part) = (part(0., 300.), part(250., 300.));
        let white = fade(WHITE, panel);
        let base = h * if w > 1400. { 0.5 } else { 0.57 };
        let bottom = (h + base) * 0.5;
        let r = Rect { x: w * 0.2, y: bottom - h * 0.7, w: w * 0.6, h: h * 0.7 };
        c.rect(r, fade(POPUP_PANEL, panel));
        crate::world_hud::frame(c, res.tex(FRAME), r, white, w / 1536.);
        let margin = [iphone(10., w), iphone_y(10., h)];
        let inner = r.w - margin[0] * 2.;
        let mut y = r.y + margin[1];
        let picture = Rect { x: r.x + margin[0], y, w: inner, h: inner * PICTURE_CELL[1] / PICTURE_CELL[0] };
        let art = Art { path: POPUP_PICTURE.into(), cell: [2, 0] };
        if cell(c, res, &art, PICTURE_CELL, picture, white) {
            y += picture.h + margin[1];
        }
        let height = ipad(40., w);
        let scale = height / line(res);
        let scale = scale * (inner / res.big.text_width(&self.title, scale).max(1.)).min(1.);
        c.text(&res.big, &self.title, r.x + margin[0], y, scale, white, true);
        y += height + margin[1];

        let button = Rect {
            x: r.x + iphone(62., w),
            y: bottom + (455. * h).trunc() / 768. - 0.57 * h,
            w: ipad(350., w),
            h: (66. * h).trunc() / 768.,
        };
        // 32 lines to a screen, smaller only when the text would run into the button.
        let mut scale = h / 32. / line(res);
        let mut body = wrapped(res, &self.text, scale, inner);
        while res.big.text_height(&body, scale) > button.y - y && scale > 0.15 {
            scale *= 0.92;
            body = wrapped(res, &self.text, scale, inner);
        }
        c.text(&res.big, &body, r.x + margin[0], y, scale, white, false);
        let shown = panel * button_part;
        c.nine_slice(res.tex(BUTTON), button, fade(BORDER, shown), 6. * w / 1024.);
        centred(c, res, "Start the Tutorial", button, button.h * 0.7, fade(WHITE, shown));
        clicks.push((button, Click::ClosePopup));
        let size = w * 0.00390625 * 11.;
        let close = Rect { x: r.x + r.w - size - margin[0], y: r.y + margin[1], w: size, h: size };
        if let Some(cross) = res.textures.get(CROSS) {
            c.texture(cross, close, white);
        }
        clicks.push((close, Click::ClosePopup));
    }
}

/// Where the parts of a window are on a screen.
#[derive(Debug, Clone, Copy)]
struct Layout {
    tabs: f32,
    panel: Rect,
    note: Rect,
    back: Rect,
}
impl Layout {
    fn new(kind: Kind, [w, h]: [f32; 2]) -> Self {
        let pad = ipad(10., w);
        let tabs = match kind {
            Kind::Help => 0.,
            Kind::Hub => (((w * 0.87).min(2048.) / 1024. - 1.) * 41.5).max(0.) + 83.,
        };
        let panel = Rect {
            x: pad,
            y: pad * 2.4 + tabs,
            w: w * 0.87,
            h: (h - pad * 2. - h * 0.3 - tabs).max(1.),
        };
        let gap = ipad(12., w);
        let note = Rect { x: panel.x, y: h * 0.74 - gap, w: panel.w - gap, h: h * 0.26 };
        let x = note.x + note.w + pad;
        let wide = (w - x - pad).max(1.);
        let back = Rect { x, y: note.y + note.h - wide * 0.6, w: wide, h: wide * 0.6 };
        Self { tabs, panel, note, back }
    }
}

impl Row {
    /// Places the row at the cursor and moves it on: two pictures side by side, 5 px apart.
    fn place(&self, cursor: &mut [f32; 2], width: f32, res: &Resources, scale: f32) -> Rect {
        if let Self::Featured { text, .. } = self {
            cursor[1] += 5.;
            let size = [res.big.text_width(text, scale), res.big.text_height(text, scale)];
            let r = Rect { x: cursor[0] + 10., y: cursor[1], w: size[0] + 20., h: size[1] + 20. };
            cursor[1] += r.h;
            return r;
        }
        let (wide, ratio) = match self {
            Self::Welcome(art) => {
                let sheet = res.textures.get(&art.path);
                let ratio = sheet.map_or(0., |t| t.original_height as f32 / t.original_width.max(1) as f32);
                (width - 5., ratio)
            }
            _ => ((width - 5.) * 0.5, ROW_CELL[1] / ROW_CELL[0]),
        };
        let r = Rect { x: cursor[0], y: cursor[1], w: wide, h: wide * ratio };
        cursor[0] += wide + 5.;
        if cursor[0] > width {
            *cursor = [5., cursor[1] + r.h + 5.];
        }
        r
    }
}

impl Window {
    fn draw(&mut self, c: &mut Canvas, res: &Resources, time: f32, tab: &str, clicks: &mut Vec<(Rect, Click)>) {
        let (w, h) = (c.width as f32, c.height as f32);
        let ms = self.age(time);
        let screen = Rect { x: 0., y: 0., w, h };
        c.rect(screen, [0, 0, 0, (40. * (ms / 500.).clamp(0., 1.)) as u8]);
        clicks.push((screen, Click::Nothing));
        let at = Layout::new(self.kind, [w, h]);
        let border = w / 1536.;

        let mut x = at.panel.x;
        let size = [at.tabs / 83. * TAB_CELL[0], at.tabs / 83. * TAB_CELL[1]];
        for (index, one) in self.tabs.iter().enumerate() {
            let r = Rect { x, y: at.panel.y - size[1], w: size[0], h: size[1] };
            let mut art = one.art.clone();
            if one.code == tab {
                art.cell[0] = 1;
            }
            cell(c, res, &art, TAB_CELL, r, WHITE);
            clicks.push((r, Click::Tab(index)));
            x += size[0];
        }

        let panel = Rect { h: unfolded(at.panel.h, Ease::BounceTo.at(ms / 1000.)), ..at.panel };
        c.rect(panel, PANEL);
        crate::world_hud::frame(c, res.tex(FRAME), panel, BORDER, border);
        let edge = [iphone(5., w), iphone_y(5., h)];
        let view = Rect {
            x: panel.x + edge[0],
            y: panel.y + edge[1],
            w: panel.w - edge[0] * 2.,
            h: (panel.h - edge[1] * 2.).max(0.),
        };
        let width = (view.w - 60.).clamp(20., 1200.);
        let scale = h / 26. / line(res);
        let from = clicks.len();
        let old = c.clip.replace(view);
        let mut cursor = [5., 5.];
        let mut end: f32 = 0.;
        for (index, row) in self.rows.iter().enumerate() {
            let mut r = row.place(&mut cursor, width, res, scale);
            end = end.max(r.y + r.h + 5.);
            r.x += view.x;
            r.y += view.y - self.scroll.at;
            if r.y > view.y + view.h || r.y + r.h < view.y {
                continue;
            }
            match row {
                Row::Welcome(art) => {
                    if let Some(texture) = res.textures.get(&art.path) {
                        c.texture(texture, r, WHITE);
                    }
                    continue;
                }
                Row::Featured { text, .. } => {
                    c.nine_slice(res.tex(BUTTON), r, BORDER, 6. * w / 1024.);
                    c.text(&res.big, text, r.x + 10., r.y + 10., scale, WHITE, true);
                }
                Row::Video { art, .. } => {
                    cell(c, res, art, ROW_CELL, r, WHITE);
                }
                Row::World { art, name, .. } => {
                    if !cell(c, res, art, ROW_CELL, r, WHITE) {
                        cell(c, res, &Art { path: WORLD_PICTURE.into(), ..art.clone() }, ROW_CELL, r, WHITE);
                    }
                    let label = Rect { y: r.y + r.h * 0.8, h: r.h * 0.2, ..r };
                    centred(c, res, name, label, r.h * 0.15, WHITE);
                }
            }
            if self.selected == Some(index) {
                cell(c, res, &Art { path: OUTLINE.into(), cell: [0, 0] }, ROW_CELL, r, WHITE);
            }
            clicks.push((r, Click::Row(index)));
        }
        c.clip = old;
        trim(clicks, from, view);
        self.scroll.fit(end, view.h);
        self.scroll.bar(c, view, 1.);

        c.rect(at.note, PANEL);
        crate::world_hud::frame(c, res.tex(FRAME), at.note, BORDER, border);
        let gap = ipad(12., w);
        let room = [at.note.w - gap * 2. - 10., at.note.h - gap * 2.];
        // The game scrolls a long text; ours gets smaller.
        let mut scale = h / if w > 1600. { 26. } else { 20. } / line(res);
        let mut text = wrapped(res, &self.description, scale, room[0]);
        while res.big.text_height(&text, scale) > room[1] && scale > 0.15 {
            scale *= 0.92;
            text = wrapped(res, &self.description, scale, room[0]);
        }
        c.text(&res.big, &text, at.note.x + gap, at.note.y + gap, scale, NOTE, true);
        c.nine_slice(res.tex(BUTTON), at.back, BORDER, 6. * w / 1024.);
        centred(c, res, "Back", at.back, at.back.h * 0.6, WHITE);
        clicks.push((at.back, Click::Back));
    }
}

#[cfg(test)]
#[path = "guide_popups_tests.rs"]
mod tests;
