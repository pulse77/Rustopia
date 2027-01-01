//! The shop opened by `OnStoreRequest`: tabs, currency header, picture grid and purchase popup.
//!
//! Layout follows 5.43 `StoreMenu.c`, `StoreMenuTabs.c` and `PopUpMenu.c`. The constants were
//! checked in 5.63: StoreMenuCreateWithTab 1407b88e0, StoreMenuAddScrollContent 1407b3110,
//! AddButton 1407a8f10, StorePopUpCreate 140796630.

use crate::render::{Action, Canvas, Hit, Rect, Resources, WHITE};
use crate::store_details::{Plain, before_big_banner};
use crate::store_motion::{PopupView, View, faded, unfolded};
use crate::store_records::Layout;

pub const GROWTOKEN: u16 = 1486;
pub const MEGA_GROWTOKEN: u16 = 6802;
const PANEL: [u8; 4] = [39, 125, 159, 210];
const POPUP: [u8; 4] = [39, 125, 159, 160];
const BORDER: [u8; 4] = [135, 184, 204, 255];
const AFFORDABLE: [u8; 4] = [25, 190, 25, 255];
const BUTTON_CELL: [f32; 2] = [256., 160.];
const BANNER_CELL: [f32; 2] = [985., 64.];
const BIG_BANNER_CELL: [f32; 2] = [800., 128.];
const TAB_CELL: [f32; 2] = [228., 92.];
const POPUP_CELL: [f32; 2] = [512., 200.];
const GEMS_ICON: &str = "interface/cash_icon_overlay.rttex";
const TOKEN_ICON: &str = "interface/token_icon_overlay.rttex";
const VOUCHER_ICON: &str = "interface/voucher_icon_overlay.rttex";
const PVE_ICON: &str = "interface/token_pve_icon_overlay.rttex";
const GEMS_HEADER: &str = "interface/large/gui_store_top.rttex";
const TOKEN_HEADER: &str = "interface/large/gui_store_growtoken_top.rttex";
const VOUCHER_HEADER: &str = "interface/large/gui_store_voucher_top.rttex";
/// SetStoreSelectedOverlay 1407b2830 draws this sheet's first picture over the chosen item.
const OUTLINE: &str = "interface/large/store_buttons/store_buttons.rttex";
const FRAME_ART: [&str; 8] =
    [OUTLINE, GEMS_ICON, TOKEN_ICON, VOUCHER_ICON, PVE_ICON, GEMS_HEADER, TOKEN_HEADER, VOUCHER_HEADER];

/// One frame of a sprite sheet.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Art {
    pub path: String,
    pub cell: [i32; 2],
}
impl Art {
    fn new(path: &str, column: &str, row: &str) -> Self {
        // Some captured records write the path with a leading slash.
        Self { path: path.trim_start_matches('/').into(), cell: [int(column), int(row)] }
    }
    /// SetupAnim overlays need a file and a non-negative frame.
    fn shown(&self) -> bool {
        !self.path.is_empty() && self.cell.iter().all(|v| *v >= 0)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Price {
    Gems(u32),
    Growtokens(u32),
    Vouchers(u32),
    DungeonTokens(u32),
    /// Paid for outside the game.
    Money,
}
impl Price {
    fn icon(self) -> Option<&'static str> {
        match self {
            Self::Gems(_) => Some(GEMS_ICON),
            Self::Growtokens(_) => Some(TOKEN_ICON),
            Self::Vouchers(_) => Some(VOUCHER_ICON),
            Self::DungeonTokens(_) => Some(PVE_ICON),
            Self::Money => None,
        }
    }
    fn amount(self) -> Option<u32> {
        match self {
            Self::Gems(n) | Self::Growtokens(n) | Self::Vouchers(n) | Self::DungeonTokens(n) => Some(n),
            Self::Money => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Product {
    pub code: String,
    pub title: String,
    pub art: Art,
    pub description: String,
    pub price: Price,
    pub overlay_text: String,
    pub overlay: Art,
    pub popup: Art,
    pub enabled: bool,
    pub disabled_overlay: Art,
    pub disabled_text: String,
    pub disabled_time: String,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Entry {
    Product(Box<Product>),
    Banner(Art),
    BigBanner(Art),
    /// A picture as wide as the page; `frames` is the sheet's frame count.
    Image { art: Art, frames: [i32; 2], command: String, target: String },
}

#[derive(Clone, Debug, PartialEq)]
pub struct Tab {
    pub code: String,
    pub art: Art,
}

/// What a click on a shop picture does.
#[derive(Clone, Debug, PartialEq)]
pub enum Click {
    /// The purchase popup opened.
    Shown,
    Dialog(String),
    Url(String),
    /// Ask the server for this page.
    Page(String),
    None,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Store {
    pub tabs: Vec<Tab>,
    pub entries: Vec<Entry>,
    /// Entry whose purchase popup is open.
    pub selected: Option<usize>,
    /// Entry with the white outline.
    pub outlined: Option<usize>,
    /// The page replaced another one, so it is laid out in the panel's shrunken width.
    pub switched: bool,
    /// Reply to the last purchase.
    pub result: Option<String>,
    /// Bars, buttons, labels and animations.
    pub extra: crate::store_records::Records,
    /// Back target, tabs and the text below a page without them.
    pub details: crate::store_details::Details,
}

/// Amounts shown in the header.
#[derive(Clone, Copy, Debug, Default)]
pub struct Purse {
    pub gems: i64,
    pub growtokens: i64,
    pub vouchers: i64,
}

/// `atoi`.
fn int(text: &str) -> i32 {
    let text = text.trim_start();
    let end = text
        .char_indices()
        .find(|(i, c)| !(c.is_ascii_digit() || (*i == 0 && matches!(c, '-' | '+'))))
        .map_or(text.len(), |(i, _)| i);
    text[..end].parse().unwrap_or(0)
}
fn is_url(text: &str) -> bool {
    text.starts_with("https://") || text.starts_with("http://")
}
fn dialog_name(text: &str) -> Option<&str> {
    text.strip_prefix("OPENDIALOG&")
}

impl Store {
    /// Unknown and malformed records are skipped, as in 1407b3110.
    pub fn parse(text: &str) -> Self {
        let mut store = Self::default();
        for line in text.lines() {
            let f: Vec<&str> = line.trim_end_matches('\r').split('|').collect();
            let at = |i: usize| f.get(i).copied().unwrap_or("");
            store.extra.read(&f, store.entries.len());
            store.details.read(&f);
            match f[0] {
                "add_tab_button" if f.len() >= 7 => store.tabs.push(Tab {
                    code: at(1).into(),
                    art: Art::new(at(3), at(5), at(6)),
                }),
                "add_button" if f.len() >= 8 => {
                    store.entries.push(Entry::Product(Box::new(Product::parse(&at, f.len()))))
                }
                "add_banner" if f.len() >= 4 => {
                    store.entries.push(Entry::Banner(Art::new(at(1), at(2), at(3))))
                }
                "add_big_banner" if f.len() >= 4 => {
                    store.entries.push(Entry::BigBanner(Art::new(at(1), at(2), at(3))))
                }
                "add_image_button" if f.len() >= 5 => {
                    let sheet: Vec<i32> = at(3)
                        .strip_prefix("flag_frames,")
                        .map(|v| v.split(',').map(int).collect())
                        .unwrap_or_default();
                    let (frames, cell) = match sheet[..] {
                        [x, y, column, row, ..] if x > 0 && y > 0 => ([x, y], [column, row]),
                        _ => ([1, 1], [0, 0]),
                    };
                    store.entries.push(Entry::Image {
                        art: Art { path: at(2).trim_start_matches('/').into(), cell },
                        frames,
                        command: at(4).into(),
                        target: at(5).into(),
                    });
                }
                "select_item" if f.len() >= 2 => {
                    store.outlined = store.entries.iter().position(
                        |e| matches!(e, Entry::Product(p) if p.code == at(1)),
                    );
                }
                _ => {}
            }
        }
        store
    }
    /// Every sheet this page draws.
    pub fn textures(&self) -> Vec<&str> {
        let mut paths: Vec<&str> = FRAME_ART.to_vec();
        paths.extend(self.tabs.iter().map(|tab| tab.art.path.as_str()));
        for entry in &self.entries {
            match entry {
                Entry::Product(p) => paths.extend(
                    [&p.art, &p.overlay, &p.popup, &p.disabled_overlay].map(|art| art.path.as_str()),
                ),
                Entry::Banner(art) | Entry::BigBanner(art) | Entry::Image { art, .. } => {
                    paths.push(&art.path)
                }
            }
        }
        paths.extend(self.extra.textures());
        paths.retain(|path| !path.is_empty());
        paths.sort_unstable();
        paths.dedup();
        paths
    }
    /// The page a tab asks the server for.
    pub fn tab_page(&self, index: usize) -> Option<&str> {
        self.tabs.get(index).map(|tab| page_name(&tab.code).unwrap_or(&tab.code))
    }
    /// StoreMenuOnSelect 1407b68b0.
    pub fn click(&mut self, index: usize) -> Click {
        if matches!(self.entries.get(index), Some(Entry::Product(_))) {
            self.outlined = Some(index);
        }
        match self.entries.get(index) {
            Some(Entry::Product(p)) => {
                if let Some(page) = page_name(&p.code) {
                    Click::Page(page.into())
                } else if let Some(name) = dialog_name(&p.description) {
                    Click::Dialog(name.into())
                } else if is_url(&p.description) {
                    Click::Url(p.description.clone())
                } else if p.enabled && p.price != Price::Money {
                    self.selected = Some(index);
                    self.result = None;
                    Click::Shown
                } else {
                    Click::None
                }
            }
            Some(Entry::Image { command, target, .. }) if command == "OPENDIALOG" => {
                Click::Dialog(target.clone())
            }
            Some(Entry::Image { command, target, .. }) if is_url(target) || is_url(command) => {
                Click::Url(if is_url(target) { target } else { command }.clone())
            }
            _ => Click::None,
        }
    }
    pub fn chosen(&self) -> Option<&Product> {
        match self.entries.get(self.selected?) {
            Some(Entry::Product(p)) => Some(p),
            _ => None,
        }
    }
    pub fn popup_open(&self) -> bool {
        self.result.is_some() || self.chosen().is_some()
    }
    pub fn close_popup(&mut self) {
        self.selected = None;
        self.result = None;
    }
}

impl Product {
    fn parse<'a>(at: &dyn Fn(usize) -> &'a str, fields: usize) -> Self {
        // 1407b3110 leaves out the later arguments when the record is short.
        let count = |i: usize| u32::try_from(int(at(i))).unwrap_or(0);
        let price = int(at(7));
        // Currency order of OnStoreBuy 1407aeef0.
        let price = if count(24) > 0 {
            Price::DungeonTokens(count(24))
        } else if count(23) > 0 {
            Price::Vouchers(count(23))
        } else if price > 0 {
            Price::Gems(price as u32)
        } else if price < 0 {
            Price::Growtokens(price.unsigned_abs())
        } else {
            Price::Money
        };
        // Items paid for with money keep their text in a separate field, which can instead
        // name a dialog to open.
        let iap = at(16);
        let description = if dialog_name(iap).is_some() { iap } else { at(4) };
        let removes_overlay = at(25).contains("removeOverlay");
        Self {
            code: at(1).into(),
            title: at(2).into(),
            art: Art::new(at(3), at(5), at(6)),
            description: description.replace("<CR>", "\n"),
            price,
            overlay_text: at(9).into(),
            overlay: if removes_overlay { Art::default() } else { Art::new(at(10), at(11), at(12)) },
            popup: Art::new(at(13), at(14), at(15)),
            enabled: fields <= 17 || int(at(17)) != 0,
            disabled_overlay: Art::new(at(18), at(19), at(20)),
            disabled_text: at(21).into(),
            disabled_time: at(22).into(),
        }
    }
}

/// Codes with `_menu` name a page. StoreMenuOnSelect (1407b68b0) sends the part before it; the
/// live server takes the whole code for a purchase of an unknown item.
fn page_name(code: &str) -> Option<&str> {
    code.find("_menu").map(|end| &code[..end])
}

/// "Purchase Unsuccessful." for the refusals OnStoreGotResultFromServer looks for.
pub fn result_title(text: &str) -> &'static str {
    let refused = [
        "You can't afford",
        "You already have too many of those",
        "slots free to buy that!",
        "You don't have enough space",
    ];
    if refused.iter().any(|part| text.contains(part)) {
        "Purchase Unsuccessful."
    } else {
        "Thank you for your purchase!"
    }
}

/// `float_to_money`: a comma before every three digits.
pub(crate) fn thousands(n: impl Into<i128>) -> String {
    let n = n.into();
    let digits = n.unsigned_abs().to_string();
    let mut out = String::from(if n < 0 { "-" } else { "" });
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// Screen positions from 1407b88e0.
struct Frame {
    tab: f32,
    pad: f32,
    panel: Rect,
    scroll: Rect,
    tab_y: f32,
    header_y: f32,
    /// Width the page content is laid out in.
    content: f32,
}
fn ipad(v: f32, screen: f32) -> f32 {
    (v * screen).trunc() / 1024.
}
fn iphone(v: f32, screen: f32) -> f32 {
    (v * screen).trunc() / 480.
}
fn iphone_y(v: f32, screen: f32) -> f32 {
    (v * screen).trunc() / 320.
}
impl Frame {
    fn of(store: &Store, w: f32, h: f32) -> Self {
        let mut frame = Self::new(w, h, store.switched);
        if store.details.plain {
            let plain = Plain::new(w, h);
            (frame.panel, frame.scroll, frame.content) = (plain.panel, plain.scroll, plain.content);
        }
        frame
    }
    fn new(w: f32, h: f32, switched: bool) -> Self {
        let wide = w > 1400.;
        let tab = if wide { w * 0.055 } else { 83. };
        let pad = ipad(10., w);
        let height = h - 2. * pad - h * 0.1 - if wide { 1.28 } else { 1. } * tab;
        let width = w * 0.88;
        let inset = [iphone(5., w), iphone_y(5., h)];
        let sides = iphone(5., w) + 10. + inset[0];
        // The page is filled at the full width, then the panel shrinks to 12 less.
        let inner = width - ipad(12., w) - sides;
        let content = if switched { inner + sides } else { width } - 50.;
        let panel = Rect {
            x: (w - width) * 0.5,
            y: if wide { 1.2 } else { 1. } * tab + pad * 5.4,
            w: inner + sides,
            h: height,
        };
        Self {
            tab,
            pad,
            scroll: Rect {
                x: panel.x + inset[0],
                y: panel.y + inset[1],
                w: inner - 2.,
                h: height - 2. * inset[1] - 5.,
            },
            tab_y: pad * 5.4,
            header_y: pad * 2.2,
            panel,
            content,
        }
    }
}

fn fit(size: [f32; 2], width: f32) -> [f32; 2] {
    [width, width * size[1] / size[0]]
}
fn image_size(res: &Resources, art: &Art, frames: [i32; 2]) -> [f32; 2] {
    res.textures.get(&art.path).map_or(BANNER_CELL, |t| {
        [t.original_width as f32 / frames[0] as f32, t.original_height as f32 / frames[1] as f32]
    })
}

/// Page positions of every entry and the total height.
fn place<'a>(
    store: &'a Store,
    res: &'a Resources,
    page: [f32; 2],
    screen: [f32; 2],
) -> (Vec<Rect>, f32, Layout<'a>) {
    let width = page[0];
    let mut extra = store.extra.layout(res, page, screen);
    let (mut x, mut y, mut bottom) = (10_f32, 5_f32, 0_f32);
    let space = store.details.gap();
    // Static in the original, so it is empty until the first product.
    let mut button_height = 0.;
    let mut out = Vec::with_capacity(store.entries.len());
    for entry in &store.entries {
        extra.advance(&out, &mut x, &mut y);
        let full_width = |x: &mut f32, y: &mut f32, [w, h]: [f32; 2], gap: f32| {
            if *x > space {
                *x = space;
                *y += 1.1 * (space + button_height);
            } else {
                *y += 0.1 * (space + button_height);
            }
            let rect = Rect { x: *x, y: *y, w, h };
            *y += h * gap + space;
            rect
        };
        let rect = match entry {
            // 5.63 AddButton adds nothing to a page without tabs.
            Entry::Product(_) if store.details.plain => Rect { x, y, w: 0., h: 0. },
            Entry::Product(_) => {
                let [w, h] = fit(BUTTON_CELL, (width - 10.) / 3. * 0.95);
                button_height = h;
                let rect = Rect { x, y, w, h };
                x += w + 10.;
                if x > 0.9 * width {
                    x = 10.;
                    y += h + 10.;
                }
                rect
            }
            Entry::Banner(_) => {
                full_width(&mut x, &mut y, fit(BANNER_CELL, width * 0.97 - space), 1.1)
            }
            Entry::BigBanner(_) => {
                before_big_banner(&mut x, &mut y, space, button_height);
                let [w, h] = fit(BIG_BANNER_CELL, width * 0.97 - space);
                let rect = Rect { x, y, w, h };
                x = space;
                y += h * 1.1 + space;
                rect
            }
            Entry::Image { art, frames, .. } => {
                let size = fit(image_size(res, art, *frames), width - ipad(20., screen[0]) - 10.);
                full_width(&mut x, &mut y, size, 1.)
            }
        };
        bottom = bottom.max(rect.y + rect.h);
        out.push(rect);
    }
    extra.advance(&out, &mut x, &mut y);
    let bottom = bottom.max(extra.bottom());
    (out, bottom + 10., extra)
}
pub fn scroll_limit(store: &Store, res: &Resources, w: f32, h: f32) -> f32 {
    let frame = Frame::of(store, w, h);
    (place(store, res, [frame.content, frame.scroll.h], [w, h]).1 - frame.scroll.h).max(0.)
}

fn cell(c: &mut Canvas, res: &Resources, art: &Art, size: [f32; 2], dst: Rect) -> bool {
    let Some(texture) = res.textures.get(&art.path).filter(|_| art.shown()) else {
        return false;
    };
    let src = Rect {
        x: art.cell[0] as f32 * size[0],
        y: art.cell[1] as f32 * size[1],
        w: size[0],
        h: size[1],
    };
    if src.x + src.w > texture.width as f32 || src.y + src.h > texture.height as f32 {
        return false;
    }
    c.blit(texture, src, dst, WHITE, true);
    true
}
fn line(res: &Resources) -> f32 {
    f32::from(res.big.line_height).max(1.)
}
/// Text centred on a point, `height` tall and never wider than `max`.
fn centred(c: &mut Canvas, res: &Resources, text: &str, at: [f32; 2], height: f32, max: f32) {
    let scale = height / line(res);
    let scale = scale * (max / res.big.text_width(text, scale).max(1.)).min(1.);
    let w = res.big.text_width(text, scale);
    let h = scale * line(res);
    c.text(&res.big, text, at[0] - w * 0.5, at[1] - h * 0.5, scale, WHITE, true);
}
/// `spread` is the room kept for the icon and where the text starts, in icon widths.
fn price_row(
    c: &mut Canvas,
    res: &Resources,
    price: Price,
    r: Rect,
    [height, middle]: [f32; 2],
    spread: [f32; 2],
) {
    let Some(amount) = price.amount() else { return };
    let text = thousands(i64::from(amount));
    let scale = height / line(res);
    let text_width = res.big.text_width(&text, scale);
    let icon = price.icon().and_then(|path| res.textures.get(path));
    let icon_width = icon.map_or(0., |t| {
        height * t.original_width as f32 / t.original_height.max(1) as f32
    });
    let x = r.x + (r.w - icon_width * spread[0] - text_width) * 0.5;
    if let Some(icon) = icon {
        c.texture(icon, Rect { x, y: middle - height * 0.5, w: icon_width, h: height }, WHITE);
    }
    c.text(&res.big, &text, x + icon_width * spread[1], middle - height * 0.5, scale, WHITE, true);
}
fn draw_product(c: &mut Canvas, res: &Resources, p: &Product, r: Rect) {
    if !cell(c, res, &p.art, BUTTON_CELL, r) {
        // A picture this install lacks still needs a name to click on.
        c.rect(r, BORDER);
        centred(c, res, &p.title, [r.x + r.w * 0.5, r.y + r.h * 0.5], r.h * 0.2, r.w * 0.9);
    }
    cell(c, res, &p.overlay, BUTTON_CELL, r);
    if !p.overlay_text.is_empty() {
        let at = [r.x + r.w * 0.5, r.y + r.h * 0.85];
        centred(c, res, &p.overlay_text, at, r.h * 0.17, r.w);
    }
    if p.enabled {
        price_row(c, res, p.price, r, [r.h * 0.2, r.y + r.h * 0.86], [1.7, 1.15]);
        return;
    }
    if cell(c, res, &p.disabled_overlay, BUTTON_CELL, r) && !p.disabled_text.is_empty() {
        let at = [r.x + r.w * 0.5, r.y + r.h * 0.3];
        centred(c, res, &p.disabled_text, at, r.h * 0.2, r.w * 0.6);
    }
    if !p.disabled_time.is_empty() {
        let at = [r.x + r.w * 0.5, r.y + r.h * 0.85];
        centred(c, res, &p.disabled_time, at, r.h * 0.2, r.w * 0.5);
    }
}
fn cross(c: &mut Canvas, res: &Resources, r: Rect, action: Action) {
    if let Some(texture) = res.textures.get("interface/cross.rttex") {
        c.texture(texture, r, WHITE);
    }
    c.hits.push(Hit { rect: r, action });
}

/// Draws the page and returns the item pictures for the caller to draw.
pub fn draw(
    c: &mut Canvas,
    res: &Resources,
    store: &Store,
    purse: Purse,
    scroll: f32,
    view: &View,
) -> Vec<crate::store_records::ItemIcon> {
    let (w, h) = (c.width as f32, c.height as f32);
    let mut f = Frame::of(store, w, h);
    c.hits.clear();
    c.rect(Rect { x: 0., y: 0., w, h }, [0, 0, 0, store.details.shade(view.shade)]);

    // Header: title, close button, then the currencies from right to left.
    if !store.details.plain {
    let title = 0.6 * f.tab / line(res);
    c.text(&res.big, "SHOP", f.panel.x + f.pad, f.header_y + f.pad * 0.5, title, WHITE, true);
    let mut right = f.panel.w * 0.95 + f.pad;
    let exit = h * 0.1 * 0.55;
    let top = f.header_y + f.pad;
    cross(c, res, Rect { x: f.panel.x + right, y: top, w: exit, h: exit }, Action::DialogCancel);
    // Room for the dungeon tokens, which have no picture in this install.
    right -= f.pad;
    for (path, amount, text_x) in [
        (TOKEN_HEADER, purse.growtokens, 0.4),
        (GEMS_HEADER, purse.gems, 0.2),
        (VOUCHER_HEADER, purse.vouchers, 0.4),
    ] {
        let Some(texture) = res.textures.get(path) else { continue };
        let height = h * 0.1 * 0.5;
        let width = height * texture.original_width as f32 / texture.original_height.max(1) as f32;
        right -= width + f.pad;
        let r = Rect { x: f.panel.x + right, y: top, w: width, h: height };
        c.texture(texture, r, WHITE);
        let text = thousands(amount);
        let scale = height * 0.7 / line(res);
        let room = width * (0.95 - text_x);
        let scale = scale * (room / res.big.text_width(&text, scale).max(1.)).min(1.);
        c.text(&res.big, &text, r.x + width * text_x, r.y + height * 0.1, scale, WHITE, true);
    }

    let mut x = f.panel.x + 5.;
    for (index, tab) in store.tabs.iter().enumerate() {
        let height = f.tab * if w > 1400. { 0.8925 } else { 0.6 };
        let r = Rect {
            x,
            y: f.tab_y + 29.,
            w: height * TAB_CELL[0] / TAB_CELL[1],
            h: height,
        };
        if !cell(c, res, &tab.art, TAB_CELL, r) {
            c.rect(r, BORDER);
        }
        c.hits.push(Hit { rect: r, action: Action::StoreTab(index) });
        x += r.w + 2.;
    }

    }

    let (mut rects, total, mut extra) = place(store, res, [f.content, f.scroll.h], [w, h]);
    let plain = store.details.plain.then(|| {
        let mut plain = Plain::new(w, h);
        plain.narrow(rects.iter().map(|r| r.x + r.w).fold(extra.right(), f32::max), w);
        (f.panel.w, f.scroll.w) = (plain.panel.w, plain.scroll.w);
        plain
    });
    let scroll = scroll.clamp(0., (total - f.scroll.h).max(0.));
    extra.animate(&mut rects, view.page_ms);
    let page = f.scroll.h;
    // The page unfolds and folds without moving what is on it.
    f.panel.h = unfolded(f.panel.h, view.panel);
    f.scroll.h = unfolded(f.scroll.h, view.scroll);
    c.rect(f.panel, PANEL);
    crate::world_hud::frame(c, res.tex("game/gui_box_white.rttex"), f.panel, BORDER, w / 1536.);
    c.clip = Some(f.scroll);
    for (index, (entry, at)) in store.entries.iter().zip(rects).enumerate() {
        let r = Rect { x: f.scroll.x + at.x, y: f.scroll.y + at.y - scroll, ..at };
        let end = f.scroll.y + f.scroll.h;
        if r.y >= end || r.y + r.h <= f.scroll.y {
            continue;
        }
        let clickable = match entry {
            Entry::Product(_) if store.details.plain => false,
            Entry::Product(p) => {
                draw_product(c, res, p, r);
                if store.outlined == Some(index) {
                    cell(c, res, &Art { path: OUTLINE.into(), cell: [0, 0] }, BUTTON_CELL, r);
                }
                true
            }
            Entry::Banner(art) => {
                cell(c, res, art, BANNER_CELL, r);
                false
            }
            Entry::BigBanner(art) => {
                cell(c, res, art, BIG_BANNER_CELL, r);
                false
            }
            Entry::Image { art, frames, .. } => {
                cell(c, res, art, image_size(res, art, *frames), r);
                true
            }
        };
        if clickable {
            // Only the part inside the page can be clicked.
            let y = r.y.max(f.scroll.y);
            let rect = Rect { y, h: (r.y + r.h).min(end) - y, ..r };
            c.hits.push(Hit { rect, action: Action::StoreItem(index) });
        }
    }
    let icons = extra.draw(c, [f.scroll.x, f.scroll.y - scroll], f.scroll, Action::StoreExtra);
    c.clip = None;
    if store.details.answered {
        c.hits.retain(|h| !matches!(h.action, Action::StoreItem(_) | Action::StoreExtra(_)));
    }
    if let Some(plain) = plain {
        plain.draw_bottom(c, res, &store.details.about);
    }
    if total > page {
        // Measured from 5.63 screenshots at 1024x768.
        let bar = Rect {
            x: f.panel.x + f.panel.w - ipad(20., w),
            y: f.scroll.y + scroll / total * f.scroll.h,
            w: ipad(10., w),
            h: f.scroll.h * f.scroll.h / total,
        };
        c.rect(bar, [135, 184, 204, 100]);
    }
    if store.popup_open() {
        draw_popup(c, res, store, purse, view.popup);
    }
    icons
}

/// StorePopUpCreate 140796630.
pub fn draw_popup(c: &mut Canvas, res: &Resources, store: &Store, purse: Purse, popup: PopupView) {
    let (w, h) = (c.width as f32, c.height as f32);
    let product = store.chosen().filter(|_| store.result.is_none());
    let (title, text) = match (&store.result, product) {
        (Some(text), _) => (result_title(text), text.as_str()),
        (_, Some(p)) => (p.title.as_str(), p.description.as_str()),
        _ => return,
    };
    c.hits.clear();
    c.rect(Rect { x: 0., y: 0., w, h }, [0, 0, 0, popup.shade]);
    let height = h * if w > 1400. { 0.5 } else { 0.57 };
    let mut r = Rect { x: w * 0.2, y: (h - height) * 0.5, w: w * 0.6, h: height };
    let picture = product.map(|p| &p.popup).filter(|art| {
        art.shown() && res.textures.contains_key(&art.path)
    });
    if picture.is_some() {
        // The box grows upwards to make room for the picture.
        r.y -= h * 0.7 - r.h;
        r.h = h * 0.7;
    }
    faded(c, r, popup.panel, |c| {
        c.rect(r, POPUP);
        crate::world_hud::frame(c, res.tex("game/gui_box_white.rttex"), r, WHITE, w / 1536.);
        let margin = [iphone(10., w), iphone_y(10., h)];
        let exit = w * 0.00390625 * 11.;
        let title_height = ipad(40., w);
        let inner = r.w - iphone(20., w);
        let scale = title_height / line(res);
        let scale = scale
            * ((inner - exit) / res.big.text_width(title, scale).max(1.)).min(1.);
        c.text(&res.big, title, r.x + margin[0], r.y + margin[1], scale, WHITE, true);
        let mut y = r.y + margin[1] * 2. + title_height;
        if let Some(art) = picture {
            let [iw, ih] = fit(POPUP_CELL, inner);
            cell(c, res, art, POPUP_CELL, Rect { x: r.x + margin[0], y, w: iw, h: ih });
            y += ih + margin[1];
        }
        // 32 lines to a screen, smaller only when the text would leave the box.
        let mut scale = h / 32. / line(res);
        let wrapped = |scale| {
            let lines = text.lines().map(|l| crate::dialog_view::wrap(res, l, scale, inner));
            lines.collect::<Vec<_>>().join("\n")
        };
        let mut body = wrapped(scale);
        while res.big.text_height(&body, scale) > r.y + r.h - y && scale > 0.15 {
            scale *= 0.92;
            body = wrapped(scale);
        }
        c.clip = Some(r);
        c.text(&res.big, &body, r.x + margin[0], y, scale, WHITE, false);
        c.clip = None;

        let button = Rect {
            x: r.x + iphone(62., w),
            y: r.y + r.h + (455. * h).trunc() / 768. - 0.57 * h,
            w: ipad(350., w),
            h: (66. * h).trunc() / 768.,
        };
        let affordable = match product.map(|p| p.price) {
            Some(Price::Gems(n)) => purse.gems >= i64::from(n),
            Some(Price::Growtokens(n)) => purse.growtokens >= i64::from(n),
            Some(Price::Vouchers(n)) => purse.vouchers >= i64::from(n),
            Some(_) => false,
            None => result_title(text) != "Purchase Unsuccessful.",
        };
        let action = if product.is_some() { Action::StoreBuy } else { Action::StoreClosePopup };
        faded(c, button, popup.button, |c| {
            c.nine_slice(
                res.tex("game/gui_box_upwhite.rttex"),
                button,
                if affordable { AFFORDABLE } else { BORDER },
                6. * w / 1024.,
            );
            let middle = button.y + button.h * 0.48;
            match product {
                Some(p) => price_row(c, res, p.price, button, [button.h * 0.5, middle], [1., 1.]),
                None => centred(
                    c,
                    res,
                    "Continue",
                    [button.x + button.w * 0.5, middle],
                    button.h * 0.7,
                    button.w * 0.9,
                ),
            }
        });
        c.hits.push(Hit { rect: button, action });
        let close = Rect { x: r.x + r.w - exit - margin[0], y: r.y + margin[1], w: exit, h: exit };
        cross(c, res, close, Action::StoreClosePopup);
    });
}

#[cfg(test)]
#[path = "store_tests.rs"]
mod tests;
