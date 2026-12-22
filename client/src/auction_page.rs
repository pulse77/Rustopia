// SPDX-License-Identifier: MIT
//! Finding auctions: the two auction buttons on the left, the panel of the auction in this world,
//! and the search window with its item list. Also the scrolling and shade the block's own windows
//! share. 5.63: buttons `140b82d40` -> `140b7fb20`, panel update `140b7f430` and bid
//! `140b7f0a0`; window: request `140b98b30`, reply `140b97840`, page timer `140b96e20`, timeout
//! `140b99310`, sort `140b97140`, clear `140b99370`, visit `140b975c0`, item list `140b9cf70`
//! and choice `140b9c0d0`. Sizes and colours follow the installed UI files, in dp.
use crate::{
    auction::{Bid, Config, SHEET, can_auction, time_left},
    items::ItemDatabase,
    network::wire::Variant,
    render::{Canvas, Rect, Resources, WHITE},
    world::World,
};
use std::time::Duration;

/// The name the search button asks for.
pub const ACTION: &str = "show_auction_ui";
const FIND: &str = "AuctionButton";
const LIVE: &str = "ActiveAuctionButton";
const BUTTONS: &str = "interface/large/event_button5.rttex";
const MAGNIFIER: &str = "interface/large/gui_inv_tab_icons.rttex";
/// Sorts in the order of the menu: number sent, text, picture.
const SORTS: [(i32, &str, &str); 4] = [
    (2, "Time Remaining: Low To High", "interface/large/gui_sorting_price_old_to_new.rttex"),
    (3, "Time Remaining: High To Low", "interface/large/gui_sorting_price_new_to_old.rttex"),
    (0, "Price: Low To High", "interface/large/gui_sorting_price_low_to_high.rttex"),
    (1, "Price: High To Low", "interface/large/gui_sorting_price_high_to_low.rttex"),
];
/// Pictures to give `Resources::load_art` before drawing.
pub const ART: [&str; 7] = [SHEET, BUTTONS, MAGNIFIER, SORTS[0].2, SORTS[1].2, SORTS[2].2, SORTS[3].2];

/// Between two page requests, and after entering a world before leaving it from the list.
const PAUSE: Duration = Duration::from_secs(2);
const TIMEOUT: Duration = Duration::from_secs(30);
const HALF_SECOND: Duration = Duration::from_millis(500);
const MOST_ITEMS: usize = 31;
const SEARCH_LENGTH: usize = 120;
/// Rewrite resource policy, not a native limit.
const MOST_AUCTIONS: usize = 5000;
const WORLD_LOCK: u16 = 242;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Click {
    /// Swallows clicks on a window and the shade behind it.
    Nothing,
    Close,
    /// The search button, and the magnifier of the panel.
    Open,
    /// Slides the panel of this world's auction in or out.
    Panel,
    Bid(i32),
    ChooseItem,
    ClearItem,
    SortMenu,
    Sort(i32),
    Visit(usize),
    Item(u16),
    Back,
}

/// What the session has to do after a click.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Do {
    /// Send this type-2 text.
    Send(String),
    Join(String),
}

// ---- Scrolling and the shade ---------------------------------------------------------------

/// How far a window is scrolled, and since when it is open.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Scroll {
    pub at: f32,
    /// The furthest `at` can go, known once drawn.
    pub range: f32,
    opened: Option<f32>,
}

impl Scroll {
    /// Turns of the wheel, away from the player positive. `s` is pixels per dp.
    pub fn wheel(&mut self, turns: f32, s: f32) {
        self.at = (self.at - turns * 60. * s).clamp(0., self.range);
    }
    /// `contents` and `view` are heights in pixels.
    pub fn fit(&mut self, contents: f32, view: f32) {
        self.range = (contents - view).max(0.);
        self.at = self.at.clamp(0., self.range);
    }
    /// The shade behind a window, darkening over the first fifth of a second. The window
    /// itself appears at once. `time` is in seconds.
    pub fn shade(&mut self, time: f32) -> [u8; 4] {
        let since = time - *self.opened.get_or_insert(time);
        [0, 0, 0, (100. * (since / 0.2).clamp(0., 1.)) as u8]
    }
    /// The bar at the right edge of `view`, when there is something to scroll.
    pub fn bar(&self, c: &mut Canvas, view: Rect, s: f32) {
        if self.range <= 0. || view.h <= 0. {
            return;
        }
        let h = (view.h * view.h / (view.h + self.range)).max(20. * s).min(view.h);
        let y = view.y + (view.h - h) * self.at / self.range;
        c.rect(Rect { x: view.x + view.w - 12. * s, y, w: 10. * s, h }, [135, 184, 204, 102]);
    }
}

/// Cuts click areas, from the `from`th on, down to the part inside `view`.
pub fn trim<T>(clicks: &mut Vec<(Rect, T)>, from: usize, view: Rect) {
    let mut index = 0;
    clicks.retain_mut(|(r, _)| {
        index += 1;
        if index <= from {
            return true;
        }
        let (x, y) = (r.x.max(view.x), r.y.max(view.y));
        let (right, end) = ((r.x + r.w).min(view.x + view.w), (r.y + r.h).min(view.y + view.h));
        *r = Rect { x, y, w: right - x, h: end - y };
        r.w > 0. && r.h > 0.
    });
}

// ---- State ---------------------------------------------------------------------------------

#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Button {
    text: String,
    active: bool,
    action: String,
}

impl Button {
    /// EventButtonInfo::LoadData (`1405d24e0`): a field that is not sent keeps its value.
    fn load(&mut self, json: &serde_json::Value) {
        if let Some(active) = json["active"].as_bool() {
            self.active = active;
        }
        for (field, key) in [(&mut self.text, "text"), (&mut self.action, "buttonAction")] {
            if let Some(text) = json[key].as_str() {
                *field = text.to_owned();
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Listing {
    item: i32,
    bid: i32,
    end: i64,
    world: String,
}

/// When to ask for the next page without the player asking.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum More {
    No,
    /// After a reply, until the list is long enough to scroll.
    Fill(Duration),
    /// The list was scrolled to its end.
    End,
}

#[derive(Debug, Clone, PartialEq)]
struct Finder {
    choosing: bool,
    sorting: bool,
    list: Vec<Listing>,
    total: i32,
    /// The page the server named last; below -1 there are no more.
    page: i32,
    sort: i32,
    item: i32,
    requested: bool,
    timed_out: bool,
    deadline: Option<Duration>,
    last_request: Option<Duration>,
    more: More,
    scroll: Scroll,
    text: String,
    /// The last key press that the results do not show yet.
    typed: Option<Duration>,
    found: Vec<u16>,
    found_scroll: Scroll,
}

impl Finder {
    fn new() -> Self {
        Self {
            choosing: false,
            sorting: false,
            list: Vec::new(),
            total: 0,
            page: -1,
            sort: 2,
            item: 0,
            requested: false,
            timed_out: false,
            deadline: None,
            last_request: None,
            more: More::No,
            scroll: Scroll::default(),
            text: String::new(),
            typed: None,
            found: Vec::new(),
            found_scroll: Scroll::default(),
        }
    }

    fn rested(&self, now: Duration) -> bool {
        self.last_request.is_none_or(|last| now.saturating_sub(last) >= PAUSE)
    }

    fn request(&mut self, now: Duration) -> Option<String> {
        if self.timed_out || self.page < -1 {
            return None;
        }
        self.last_request = Some(now);
        self.deadline = Some(now + TIMEOUT);
        self.requested = true;
        self.more = More::No;
        Some(format!(
            "action|auction_getpage\npageIndex|{}\nsortType|{}\nsearchItem|{}\n",
            self.page, self.sort, self.item
        ))
    }

    /// Empties the list and asks for its beginning.
    fn restart(&mut self, now: Duration) -> Option<String> {
        self.list.clear();
        self.scroll.at = 0.;
        self.page = -1;
        self.request(now)
    }

    fn incomplete(&self) -> bool {
        !self.requested && self.page >= -1 && (self.list.len() as i64) < i64::from(self.total)
    }

    fn reply(&mut self, args: &[Option<Variant>], now: Duration) -> Result<(), String> {
        self.requested = false;
        if self.timed_out {
            return Ok(());
        }
        self.deadline = None;
        if number(args.first()) == 0 {
            return Ok(());
        }
        self.page = number(args.get(1));
        self.total = number(args.get(2));
        let Some(Some(Variant::String(text))) = args.get(3) else {
            return Err("auction page without a list".into());
        };
        let json: serde_json::Value =
            serde_json::from_slice(text).map_err(|error| format!("auction page: {error}"))?;
        for entry in json["Items"].as_array().into_iter().flatten() {
            if self.list.len() >= MOST_AUCTIONS {
                break;
            }
            let number = |key: &str| entry[key].as_i64().unwrap_or(0);
            self.list.push(Listing {
                item: number("id") as i32,
                bid: number("bid") as i32,
                end: number("endTime"),
                world: entry["world"].as_str().unwrap_or_default().to_owned(),
            });
        }
        self.more = More::Fill(now + HALF_SECOND);
        Ok(())
    }

    fn tick(&mut self, now: Duration, items: Option<&ItemDatabase>) -> (Option<String>, bool) {
        let mut changed = false;
        if self.deadline.is_some_and(|deadline| now >= deadline) {
            self.deadline = None;
            self.timed_out = true;
            changed = true;
        }
        if let (true, Some(typed), Some(items)) = (self.choosing, self.typed, items)
            && now.saturating_sub(typed) >= HALF_SECOND
        {
            self.typed = None;
            self.found = find_items(&self.text, items);
            self.found_scroll.at = 0.;
            changed = true;
        }
        let due = match self.more {
            More::No => false,
            More::Fill(at) if now < at => false,
            // The list's height is known by now; the player scrolls for the rest.
            More::Fill(_) if self.scroll.range > 0. => {
                self.more = More::No;
                false
            }
            _ => true,
        };
        if due && !self.incomplete() {
            self.more = More::No;
        } else if due && !self.choosing && self.rested(now) {
            return (self.request(now), true);
        }
        (None, changed)
    }
}

/// The items an auction can hold whose name contains `text`, sorted by name; all of them, in
/// the game's own order, for an empty text. Never more than 31.
fn find_items(text: &str, items: &ItemDatabase) -> Vec<u16> {
    let wanted = text.to_lowercase();
    let mut found: Vec<(String, u16)> = Vec::new();
    for (id, item) in items.records.iter().enumerate() {
        let name = String::from_utf8_lossy(&item.name).to_lowercase();
        if let Ok(id) = u16::try_from(id)
            && name.contains(&wanted)
        {
            found.push((name, id));
        }
    }
    if !text.is_empty() {
        found.sort();
    }
    found.into_iter().map(|(_, id)| id).filter(|&id| can_auction(id, 0, false, items)).take(MOST_ITEMS).collect()
}

fn number(value: Option<&Option<Variant>>) -> i32 {
    match value {
        Some(Some(Variant::Int(v))) => *v,
        Some(Some(Variant::UInt(v))) => *v as i32,
        Some(Some(Variant::Float(v))) => *v as i32,
        _ => 0,
    }
}

#[derive(Debug, Default)]
pub struct AuctionPage {
    find: Option<Button>,
    live: Option<Button>,
    /// The auction running in this world.
    bid: Option<Bid>,
    /// The panel's bid buttons rest until then.
    rest: Option<Duration>,
    /// The panel slides in from this moment, in seconds.
    panel: Option<Option<f32>>,
    window: Option<Finder>,
    entered: Duration,
}

impl AuctionPage {
    /// Call when a world is left for another. The server's buttons stay.
    pub fn enter_world(&mut self, now: Duration) {
        let (find, live) = (self.find.take(), self.live.take());
        *self = Self { find, live, entered: now, ..Self::default() };
    }

    /// A window covers the game.
    pub fn open(&self) -> bool {
        self.window.is_some()
    }

    /// Keys go to the item search.
    pub fn typing(&self) -> bool {
        self.window.as_ref().is_some_and(|w| w.choosing)
    }

    /// Takes the server's calls by name. `user` is the player's id.
    pub fn receive(
        &mut self,
        name: &str,
        args: &[Option<Variant>],
        now: Duration,
        world: Option<&World>,
        user: Option<i32>,
    ) -> Result<(), String> {
        let text = |i: usize| match args.get(i) {
            Some(Some(Variant::String(text))) => text.as_slice(),
            _ => &[],
        };
        match name {
            "OnEventButtonDataSet" => {
                let slot = match text(0) {
                    name if name == FIND.as_bytes() => &mut self.find,
                    name if name == LIVE.as_bytes() => &mut self.live,
                    _ => return Ok(()),
                };
                if number(args.get(1)) == 0 {
                    *slot = None;
                    return Ok(());
                }
                let json = serde_json::from_slice(text(2)).map_err(|e| format!("event button: {e}"))?;
                slot.get_or_insert_default().load(&json);
            }
            "OnActiveAuctionUpdate" => {
                let first = self.bid.is_none();
                let Some(world) = world else { return Ok(()) };
                let mut bid = match self.bid.take() {
                    Some(bid) => bid,
                    None => Bid::open(world, user, Config::get().delay),
                };
                let done = bid.update(text(0), Some(world));
                if done.is_ok() && !bid.active {
                    self.panel = None;
                    self.rest = None;
                    return Ok(());
                }
                if done.is_ok() {
                    let json: serde_json::Value = serde_json::from_slice(text(0)).unwrap_or_default();
                    bid.item = json["ItemId"].as_i64().map_or(bid.item, |id| id as i32);
                    if first {
                        self.rest = Some(now + pause());
                    }
                }
                if done.is_ok() || !first {
                    self.bid = Some(bid);
                }
                done?;
            }
            "OnRequestAuctionPage" => {
                if let Some(window) = &mut self.window {
                    window.reply(args, now)?;
                }
            }
            _ => {}
        }
        Ok(())
    }

    /// The text to send, if any, and whether the picture changed.
    pub fn tick(&mut self, now: Duration, items: Option<&ItemDatabase>) -> (Option<String>, bool) {
        let mut changed = false;
        if self.rest.is_some_and(|until| now >= until) {
            self.rest = None;
            changed = true;
        }
        if let Some(bid) = &mut self.bid {
            changed |= bid.tick(now);
        }
        let (text, moved) = self.window.as_mut().map_or((None, false), |w| w.tick(now, items));
        (text, changed | moved)
    }

    pub fn click(&mut self, click: Click, now: Duration, world: Option<&World>) -> Option<Do> {
        let Some(window) = &mut self.window else {
            return match click {
                Click::Open => {
                    let mut window = Finder::new();
                    let text = window.request(now);
                    self.window = Some(window);
                    text.map(Do::Send)
                }
                Click::Panel => {
                    self.panel = match self.panel {
                        None if self.bid.is_some() => Some(None),
                        _ => None,
                    };
                    None
                }
                Click::Bid(amount) if self.rest.is_none() => {
                    self.bid.as_mut()?.place(amount, now).map(Do::Send)
                }
                _ => None,
            };
        };
        let sorting = std::mem::take(&mut window.sorting);
        let ready = !window.requested && window.page >= -1 && window.rested(now);
        let text = match click {
            Click::Close => {
                self.window = None;
                None
            }
            Click::ChooseItem => {
                window.choosing = true;
                window.text.clear();
                window.found.clear();
                window.typed = Some(now.saturating_sub(HALF_SECOND));
                None
            }
            Click::Back => {
                window.choosing = false;
                None
            }
            Click::Item(id) => {
                window.choosing = false;
                if window.item == i32::from(id) {
                    return None;
                }
                window.item = id.into();
                window.timed_out = false;
                window.total = 0;
                window.restart(now)
            }
            Click::ClearItem if window.item != 0 && ready => {
                window.item = 0;
                window.restart(now)
            }
            Click::SortMenu => {
                window.sorting = !sorting;
                None
            }
            Click::Sort(sort) if ready && window.total >= 2 && sort != window.sort => {
                window.sort = sort;
                window.restart(now)
            }
            Click::Visit(index) => {
                let to = &window.list.get(index)?.world;
                if !can_visit(to, world) || now.saturating_sub(self.entered) < PAUSE {
                    return None;
                }
                return Some(Do::Join(to.clone()));
            }
            _ => None,
        };
        text.map(Do::Send)
    }

    pub fn type_text(&mut self, text: &str, now: Duration) {
        if let Some(window) = self.window.as_mut().filter(|w| w.choosing) {
            for c in text.chars().filter(|c| !c.is_control()) {
                if window.text.chars().count() < SEARCH_LENGTH {
                    window.text.push(c);
                    window.typed = Some(now);
                }
            }
        }
    }

    pub fn erase(&mut self, now: Duration) {
        if let Some(window) = self.window.as_mut().filter(|w| w.choosing)
            && window.text.pop().is_some()
        {
            window.typed = Some(now);
        }
    }

    /// Escape: back from the item list, else close.
    pub fn escape(&mut self) {
        match &mut self.window {
            Some(window) if window.choosing => window.choosing = false,
            _ => self.window = None,
        }
    }

    pub fn wheel(&mut self, turns: f32) {
        let Some(window) = &mut self.window else { return };
        if window.choosing {
            return window.found_scroll.wheel(turns, 1.);
        }
        window.scroll.wheel(turns, 1.);
        if turns < 0. && window.scroll.at >= window.scroll.range && window.incomplete() {
            window.more = More::End;
        }
    }
}

fn pause() -> Duration {
    Duration::from_millis((i64::from(Config::get().delay) * 1000 + 500).max(0) as u64)
}

fn can_visit(to: &str, world: Option<&World>) -> bool {
    !to.is_empty() && world.is_some_and(|world| !String::from_utf8_lossy(&world.name).eq_ignore_ascii_case(to))
}

/// 1234567 as "1,234,567".
fn money(value: i64) -> String {
    let digits = value.unsigned_abs().to_string();
    let mut out = String::from(if value < 0 { "-" } else { "" });
    for (i, digit) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(digit);
    }
    out
}

/// The line over the list. The installed text has a place for the verb, the number, the plural
/// and the item.
fn count_text(pattern: &str, total: i32, item: Option<&str>) -> String {
    let one = total == 1;
    let item = item.map(|name| format!(" for `5{name}``")).unwrap_or_default();
    let number = total.to_string();
    let words = [if one { "is" } else { "are" }, number.as_str(), if one { "" } else { "s" }, item.as_str()];
    let mut out = pattern.to_owned();
    for word in words {
        out = out.replacen("{}", word, 1);
    }
    out
}

fn count_pattern() -> &'static str {
    static TEXT: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    TEXT.get_or_init(|| {
        let files = crate::auction::installed("Localization/Localization.xml");
        let text = files.iter().find_map(|xml| crate::auction::localized(xml, "[AUC_MAIN_UI_DESC]"));
        text.unwrap_or_else(|| "Auctions {} open: `5{}`` found{}{}.".into())
    })
}

// ---- Drawing -------------------------------------------------------------------------------

const DREAMSICLE: [u8; 4] = [252, 230, 186, 255];
const YELLOW: [u8; 4] = [255, 238, 125, 255];
const GREEN: [u8; 4] = [73, 252, 0, 255];
const PURPLE: [u8; 4] = [235, 183, 255, 255];
const BORDER: [u8; 4] = [135, 184, 204, 255];
const PANEL: [u8; 4] = [39, 125, 159, 204];
const BUTTON: [u8; 4] = [58, 170, 53, 255];
const BUTTON_OFF: [u8; 4] = [103, 103, 103, 178];
const DOT: [u8; 4] = [165, 227, 251, 255];

/// What drawing needs beside the state.
pub struct Scene<'a> {
    pub items: &'a ItemDatabase,
    pub world: Option<&'a World>,
    /// Unix seconds, for the countdowns.
    pub unix: i64,
    /// Seconds, for what moves.
    pub time: f32,
    /// The monitor's own scale, 1 for the canvas.
    pub device: f32,
}

impl Scene<'_> {
    fn name(&self, id: i32) -> String {
        let item = usize::try_from(id).ok().and_then(|id| self.items.records.get(id));
        item.map(|item| String::from_utf8_lossy(&item.name).into_owned()).unwrap_or_default()
    }
}

/// Draws an item's icon into a square.
pub type Icon<'a> = &'a mut dyn FnMut(&mut Canvas, u16, Rect);

struct Ui<'a> {
    c: &'a mut Canvas,
    res: &'a Resources,
    icon: Icon<'a>,
    s: f32,
    clicks: Vec<(Rect, Click)>,
}

fn inset(r: Rect, by: f32) -> Rect {
    Rect { x: r.x + by, y: r.y + by, w: r.w - by * 2., h: r.h - by * 2. }
}

impl Ui<'_> {
    fn font(&self, size: f32) -> f32 {
        size * 1.25 * self.s / f32::from(self.res.big.line_height.max(1))
    }
    fn width(&self, text: &str, size: f32) -> f32 {
        self.res.big.text_width(text, self.font(size))
    }
    /// Draws one line, made smaller when it does not fit into `w`. Returns its width.
    fn text(&mut self, text: &str, at: [f32; 2], w: f32, size: f32, colour: [u8; 4]) -> f32 {
        let wide = self.width(text, size);
        let size = if wide > w && wide > 0. { size * w / wide } else { size };
        self.c.text(&self.res.big, text, at[0], at[1], self.font(size), colour, true);
        wide.min(w)
    }
    fn centred(&mut self, text: &str, r: Rect, size: f32, colour: [u8; 4]) {
        let w = self.width(text, size).min(r.w);
        let y = r.y + (r.h - size * 1.25 * self.s) * 0.5;
        self.text(text, [r.x + (r.w - w) * 0.5, y], r.w, size, colour);
    }
    fn button(&mut self, text: &str, r: Rect, size: f32, on: bool, click: Click) {
        self.c.rect(r, if on { BUTTON } else { BUTTON_OFF });
        self.centred(text, inset(r, 3. * self.s), size, WHITE);
        if on {
            self.clicks.push((r, click));
        }
    }
    fn item(&mut self, id: i32, r: Rect) {
        if let Some(id) = u16::try_from(id).ok().filter(|&id| id != 0) {
            (self.icon)(self.c, id, r);
        }
    }
    fn sprite(&mut self, name: &str, src: [f32; 4], r: Rect) {
        if let Some(texture) = self.res.textures.get(name) {
            let [x, y, w, h] = src;
            self.c.blit(texture, Rect { x, y, w, h }, r, WHITE, true);
        }
    }
    fn frame(&mut self, r: Rect) {
        if let Some(edge) = self.res.textures.get("game/gui_box_white.rttex") {
            crate::world_hud::frame(self.c, edge, r, BORDER, self.s);
        }
    }
    /// "Expires In: 2h 5m", or the end.
    fn expiry(&mut self, end: i64, unix: i64, at: [f32; 2], w: f32, size: f32) {
        match time_left(end, unix) {
            None => {
                self.text("Expired!", at, w, size, DREAMSICLE);
            }
            Some(left) => {
                let after = self.text("Expires In: ", at, w, size, DREAMSICLE);
                self.text(&left, [at[0] + after, at[1]], w - after, size, PURPLE);
            }
        }
    }
    /// The shade, the box, its title and the cross. Returns the space for the contents.
    fn window(&mut self, width: f32, title: &str, shade: [u8; 4]) -> Rect {
        let (w, h, s) = (self.c.width as f32, self.c.height as f32, self.s);
        let screen = Rect { x: 0., y: 0., w, h };
        self.c.rect(screen, shade);
        self.clicks.push((screen, Click::Nothing));
        let (pw, ph) = ((width * s).min(w * 0.96), h * 0.8);
        let panel = Rect { x: (w - pw) * 0.5, y: (h - ph) * 0.5, w: pw, h: ph };
        self.c.rect(inset(panel, 3. * s), PANEL);
        self.frame(panel);
        let inner = inset(panel, 24. * s);
        let icon = Rect { x: inner.x, y: panel.y + 12. * s, w: 60. * s, h: 60. * s };
        self.sprite(SHEET, [992., 192., 32., 32.], icon);
        self.text(title, [inner.x + 78. * s, panel.y + 14. * s], inner.w - 100. * s, 46., WHITE);
        let cross = Rect { x: panel.x + pw - 30. * s, y: panel.y - 15. * s, w: 45. * s, h: 45. * s };
        if let Some(texture) = self.res.textures.get("interface/cross.rttex") {
            self.c.texture(texture, cross, WHITE);
        }
        self.clicks.push((cross, Click::Close));
        let top = panel.y + 84. * s;
        Rect { y: top, h: panel.y + ph - 20. * s - top, ..inner }
    }
}

impl AuctionPage {
    /// The two buttons at the left edge and the panel, drawn with the rest of the world's
    /// buttons. Returns what can be clicked, the last entry on top.
    pub fn draw_buttons(&mut self, c: &mut Canvas, res: &Resources, scene: &Scene, icon: Icon) -> Vec<(Rect, Click)> {
        let s = crate::auction_view::unit(c.width as f32, c.height as f32, scene.device);
        let mut ui = Ui { c, res, icon, s, clicks: Vec::new() };
        let shown = |button: &Option<Button>| button.clone().filter(|button| button.active);
        let list = [
            shown(&self.find).filter(|button| button.action == ACTION).map(|b| (b, Click::Open)),
            shown(&self.live).map(|b| (b, Click::Panel)),
        ];
        let count = list.iter().flatten().count() as f32;
        if count == 0. {
            return Vec::new();
        }
        let column = Rect { x: 8. * s, y: 90. * s, w: 90. * s, h: (count * 90. + 10.) * s };
        ui.c.rect(column, [24, 107, 139, 170]);
        let mut y = column.y + 10. * s;
        for (button, click) in list.into_iter().flatten() {
            let r = Rect { x: column.x + 5. * s, y, w: 80. * s, h: 80. * s };
            let live = click == Click::Panel;
            ui.sprite(BUTTONS, [if live { 0. } else { 256. }, 0., 128., 128.], r);
            if live {
                let id = self.bid.as_ref().map_or(0, |bid| bid.item);
                ui.item(id, Rect { x: r.x + r.w * 0.15, y: r.y + r.h * 0.14, w: r.w * 0.4, h: r.h * 0.4 });
                let row = if self.panel.is_some() { 0. } else { 128. };
                ui.sprite(BUTTONS, [128., row, 128., 128.], r);
            }
            let size = if live { 15. } else { 12. };
            if !button.text.is_empty() {
                let label = Rect { x: r.x, y: r.y + 60. * s, w: r.w, h: size * s + 5. * s };
                ui.sprite(BUTTONS, [0., 218., 128., 28.], label);
                ui.centred(&button.text, label, size, if live { YELLOW } else { WHITE });
            }
            ui.clicks.push((r, click));
            if live {
                self.panel(&mut ui, scene, r);
            }
            y += 90. * s;
        }
        ui.clicks
    }

    /// The panel beside the button; it slides in from the left in a fifth of a second.
    fn panel(&mut self, ui: &mut Ui, scene: &Scene, button: Rect) {
        let s = ui.s;
        let (Some(opened), Some(bid)) = (&mut self.panel, &self.bid) else { return };
        if time_left(bid.end, scene.unix).is_none() {
            self.panel = None;
            return;
        }
        let part = ((scene.time - *opened.get_or_insert(scene.time)) / 0.2).clamp(0., 1.);
        let edge = button.x + button.w + 11. * s;
        let w = (580. * s).min(ui.c.width as f32 - edge - 4. * s);
        let r = Rect { x: edge - 830. * s * (1. - part), y: button.y - 20. * s, w, h: 140. * s };
        let outer = ui.c.clip.replace(Rect { x: edge, y: 0., w: ui.c.width as f32 - edge, h: ui.c.height as f32 });
        ui.c.rect(inset(r, 3. * s), [39, 125, 159, 225]);
        ui.frame(r);
        let from = ui.clicks.len();
        ui.clicks.push((r, Click::Nothing));
        let (left, right) = (r.x + 14. * s, r.x + r.w * 0.45);
        let (left_w, right_w) = (right - left - 10. * s, r.x + r.w - right - 14. * s);
        ui.text(&scene.name(bid.item), [left, r.y + 14. * s], left_w, 24., WHITE);
        let after = ui.text("Current Bid: ", [right, r.y + 10. * s], right_w, 20., DREAMSICLE);
        let amount = format!("{} WL", money(bid.high_bid.into()));
        ui.text(&amount, [right + after, r.y + 10. * s], right_w - after, 20., YELLOW);
        ui.text(&bid.high_name, [right, r.y + 38. * s], right_w, 16., GREEN);
        ui.expiry(bid.end, scene.unix, [right, r.y + 60. * s], right_w, 16.);

        let row = r.y + 88. * s;
        let find = Rect { x: left, y: row, w: 42. * s, h: 38. * s };
        ui.c.rect(find, [121, 194, 222, 255]);
        ui.sprite(MAGNIFIER, [128., 180., 64., 60.], inset(find, 3. * s));
        ui.clicks.push((find, Click::Open));
        ui.item(WORLD_LOCK.into(), Rect { x: left + 52. * s, y: row + 3. * s, w: 32. * s, h: 32. * s });
        let locks = money(bid.available + bid.placed);
        ui.text(&locks, [left + 90. * s, row + 6. * s], left_w - 90. * s, 20., WHITE);
        if !bid.owner {
            let mut x = right + ui.text("Bid: ", [right, row + 8. * s], right_w, 17., DREAMSICLE) + 6. * s;
            let resting = self.rest.is_some() || bid.waiting();
            for &amount in &Config::get().bids {
                let label = if resting { "...".into() } else { format!("+{amount}") };
                let button = Rect { x, y: row, w: ui.width(&label, 20.).max(30. * s) + 16. * s, h: 35. * s };
                ui.button(&label, button, 20., !resting && bid.allows(amount), Click::Bid(amount));
                x += button.w + 10. * s;
            }
        }
        ui.c.clip = outer;
        let view = Rect { x: edge, y: 0., w: ui.c.width as f32, h: ui.c.height as f32 };
        trim(&mut ui.clicks, from, view);
    }

    /// The open window, over everything else. Returns what can be clicked, the last on top.
    pub fn draw_window(&mut self, c: &mut Canvas, res: &Resources, scene: &Scene, icon: Icon) -> Vec<(Rect, Click)> {
        let Some(window) = &mut self.window else { return Vec::new() };
        let s = crate::auction_view::unit(c.width as f32, c.height as f32, scene.device);
        let mut ui = Ui { c, res, icon, s, clicks: Vec::new() };
        if window.choosing {
            window.draw_items(&mut ui, scene);
        } else {
            window.draw_list(&mut ui, scene);
        }
        ui.clicks
    }
}

impl Finder {
    fn draw_list(&mut self, ui: &mut Ui, scene: &Scene) {
        let s = ui.s;
        let shade = self.scroll.shade(scene.time);
        let body = ui.window(850., "Auction Search", shade);
        let name = (self.item != 0).then(|| scene.name(self.item));
        let count = count_text(count_pattern(), self.total, name.as_deref());
        ui.text(&count, [body.x, body.y], body.w, 20., DREAMSICLE);

        let row = body.y + 38. * s;
        ui.button("Search", Rect { x: body.x, y: row, w: 110. * s, h: 36. * s }, 24., true, Click::ChooseItem);
        let clear = Rect { x: body.x + 118. * s, y: row, w: 100. * s, h: 36. * s };
        ui.button("Clear", clear, 24., self.item != 0, Click::ClearItem);
        let menu = (430. * s).min(body.w - 300. * s);
        let menu = Rect { x: body.x + body.w - menu, y: row, w: menu, h: 36. * s };
        ui.text("Sort:", [menu.x - 58. * s, row + 5. * s], 56. * s, 20., DREAMSICLE);
        ui.clicks.push((menu, Click::SortMenu));
        let chosen = SORTS.iter().find(|sort| sort.0 == self.sort).unwrap_or(&SORTS[0]);
        sort_entry(ui, menu, chosen);

        let top = row + 48. * s;
        let view = Rect { x: body.x, y: top, w: body.w, h: body.y + body.h - top };
        let loading = self.requested && !self.timed_out;
        let pitch = 82. * s;
        let after = if loading { 60. * s } else { 0. };
        self.scroll.fit(self.list.len() as f32 * pitch + after, view.h);
        let from = ui.clicks.len();
        let outer = ui.c.clip.replace(view);
        for (index, entry) in self.list.iter().enumerate() {
            let y = view.y + index as f32 * pitch - self.scroll.at;
            if y + pitch < view.y || y > view.y + view.h {
                continue;
            }
            let r = Rect { x: view.x, y, w: view.w - 16. * s, h: 76. * s };
            ui.c.rect(r, [80, 157, 188, 175]);
            let square = Rect { x: r.x + 10. * s, y: y + 9. * s, w: 58. * s, h: 58. * s };
            ui.c.rect(square, [124, 187, 212, 255]);
            ui.c.rect(inset(square, 4. * s), [20, 62, 80, 255]);
            ui.item(entry.item, inset(square, 9. * s));
            let x = r.x + 80. * s;
            let right = r.x + r.w - 200. * s;
            ui.text(&scene.name(entry.item), [x, y + 10. * s], right - x - 10. * s, 22., WHITE);
            ui.text(&format!("{} WL", money(entry.bid.into())), [x, y + 42. * s], right - x, 20., YELLOW);
            let there = can_visit(&entry.world, scene.world);
            let label = if there { "Go To World" } else { "Current World" };
            let go = Rect { x: right, y: y + 8. * s, w: 190. * s, h: 34. * s };
            ui.button(label, go, 20., there, Click::Visit(index));
            ui.expiry(entry.end, scene.unix, [right, y + 48. * s], 190. * s, 16.);
        }
        let end = view.y + self.list.len() as f32 * pitch - self.scroll.at;
        let line = Rect { x: view.x, y: end + 6. * s, w: view.w, h: 30. * s };
        if self.timed_out {
            ui.centred("Server is taking too long to respond. Please try again later.", line, 20., YELLOW);
        } else if loading {
            ui.centred("Loading", line, 20., DREAMSICLE);
            dots(ui, [view.x + view.w * 0.5, line.y + 42. * s], scene.time);
        } else if self.list.is_empty() {
            ui.centred("No auctions to display.", line, 20., DREAMSICLE);
        }
        ui.c.clip = outer;
        trim(&mut ui.clicks, from, view);
        self.scroll.bar(ui.c, view, s);

        if self.sorting {
            for (index, sort) in SORTS.iter().enumerate() {
                let r = Rect { y: menu.y + (index + 1) as f32 * menu.h, ..menu };
                sort_entry(ui, r, sort);
                ui.clicks.push((r, Click::Sort(sort.0)));
            }
        }
    }

    fn draw_items(&mut self, ui: &mut Ui, scene: &Scene) {
        let s = ui.s;
        let body = ui.window(700., "Item Search", [0, 0, 0, 100]);
        let label = ui.text("Search: ", [body.x, body.y + 8. * s], body.w, 20., DREAMSICLE);
        let field = Rect { x: body.x + label, y: body.y, w: body.w - label, h: 40. * s };
        ui.frame(field);
        let at = [field.x + 12. * s, field.y + 7. * s];
        let wide = ui.text(&self.text, at, field.w - 28. * s, 20., WHITE);
        if (scene.time * 2.).fract() < 0.5 {
            let caret = Rect { x: at[0] + wide + s, y: at[1], w: s.max(1.), h: 25. * s };
            ui.c.rect(caret, WHITE);
        }
        ui.text("Select the item from the list below:", [body.x, body.y + 52. * s], body.w, 20., DREAMSICLE);
        let top = body.y + 86. * s;
        let view = Rect { x: body.x, y: top, w: body.w, h: body.y + body.h - 50. * s - top };
        let pitch = 46. * s;
        let from = ui.clicks.len();
        let outer = ui.c.clip.replace(view);
        if self.typed.is_some() {
            dots(ui, [view.x + view.w * 0.5, view.y + 40. * s], scene.time);
        } else if self.found.is_empty() {
            ui.centred("No items found!", Rect { h: 40. * s, ..view }, 20., DREAMSICLE);
        } else {
            self.found_scroll.fit(self.found.len() as f32 * pitch, view.h);
            for (index, &id) in self.found.iter().enumerate() {
                let y = view.y + index as f32 * pitch - self.found_scroll.at;
                if y + pitch < view.y || y > view.y + view.h {
                    continue;
                }
                let r = Rect { x: view.x, y, w: view.w - 16. * s, h: 40. * s };
                ui.c.rect(r, [80, 157, 188, 150]);
                ui.item(id.into(), Rect { x: r.x + 6. * s, y: y + 5. * s, w: 30. * s, h: 30. * s });
                ui.text(&scene.name(id.into()), [r.x + 46. * s, y + 8. * s], r.w - 54. * s, 20., WHITE);
                ui.clicks.push((r, Click::Item(id)));
            }
        }
        ui.c.clip = outer;
        trim(&mut ui.clicks, from, view);
        self.found_scroll.bar(ui.c, view, s);
        let back = Rect { x: body.x + (body.w - 100. * s) * 0.5, y: body.y + body.h - 40. * s, w: 100. * s, h: 40. * s };
        ui.button("Back", back, 24., true, Click::Back);
    }
}

fn sort_entry(ui: &mut Ui, r: Rect, &(_, text, picture): &(i32, &str, &str)) {
    let s = ui.s;
    ui.c.rect(r, [24, 107, 139, 255]);
    ui.sprite(picture, picture_size(ui.res, picture), Rect { x: r.x + 4. * s, y: r.y + 3. * s, w: 60. * s, h: 30. * s });
    ui.text(text, [r.x + 72. * s, r.y + 6. * s], r.w - 80. * s, 18., WHITE);
}

fn picture_size(res: &Resources, name: &str) -> [f32; 4] {
    let size = res.textures.get(name).map_or([0; 2], |t| [t.original_width, t.original_height]);
    [0., 0., size[0] as f32, size[1] as f32]
}

/// Five dots swelling and shrinking together every two seconds.
fn dots(ui: &mut Ui, middle: [f32; 2], time: f32) {
    let part = (time * 0.5).fract();
    // From 0.8 to 1.4 and back, quadratic in and out on each half.
    let half = if part < 0.5 { part * 2. } else { 2. - part * 2. };
    let eased = if half < 0.5 { 2. * half * half } else { 1. - 2. * (1. - half) * (1. - half) };
    let size = 10. * ui.s * (0.8 + 0.6 * eased);
    for index in 0..5 {
        let x = middle[0] + (index as f32 - 2.) * 25. * ui.s;
        ui.c.rect(Rect { x: x - size * 0.5, y: middle[1] - size * 0.5, w: size, h: size }, DOT);
    }
}

#[cfg(test)]
#[path = "auction_page_tests.rs"]
mod tests;
