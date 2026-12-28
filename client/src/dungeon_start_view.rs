// SPDX-License-Identifier: MIT
//! Draws the dungeon start window. The rules live in `dungeon_start.rs`.
//!
//! Sizes and colours are those of the installed `DungeonStartUi` and `BaseStyles` files, in dp.
//! Our own: the title stays in place while the rest scrolls, corners are square, and the time
//! until the league is ready stands below its text instead of behind it.
use crate::{
    auction::{SHEET, installed, localized, time_left},
    auction_page::{Icon, Scene, trim},
    dungeon_start::{Challenge, Click, DungeonStart, POINTS_ITEM, Stage, Warning, Window},
    dungeon_view::thousands,
    items::ItemDatabase,
    render::{Canvas, Rect, Resources, WHITE},
};
use std::{sync::OnceLock, time::Duration};

pub(crate) const DREAMSICLE: [u8; 4] = [252, 230, 186, 255];
pub(crate) const PINKY: [u8; 4] = [235, 183, 255, 255];
const BRIGHT_PURPLE: [u8; 4] = [255, 143, 243, 255];
const BROWN: [u8; 4] = [255, 202, 111, 255];
const TITLE: [u8; 4] = [245, 203, 92, 255];
const BORDER: [u8; 4] = [135, 184, 204, 255];
const PANEL: [u8; 4] = [39, 125, 159, 204];
pub(crate) const SECTION: [u8; 4] = [0, 63, 77, 125];
const GREEN: [u8; 4] = [58, 170, 53, 255];
const YELLOW: [u8; 4] = [253, 204, 4, 255];
pub(crate) const BLUE: [u8; 4] = [135, 184, 204, 255];
pub(crate) const PURPLE: [u8; 4] = [175, 8, 202, 255];
const GREY: [u8; 4] = [103, 103, 103, 178];

const SCROLLS: u16 = 14730;
const PASS: u16 = 15144;
const CRAZY_JIM: u16 = 3902;

pub(crate) const ARROW: &str = "interface/large/gui_ftue_accordion_arrow.rttex";
const CHECK: &str = "interface/large/gui_dungeons_check_icon.rttex";
const LEAGUE: &str = "interface/large/gui_dungeons_league_bg.rttex";
const STAR: &str = "interface/large/gui_dungeons_rank_star.rttex";
pub(crate) const RANKS: &str = "interface/large/all_rank_banner.rttex";
pub(crate) const PROMOTION: &str = "interface/large/promotion_zone.rttex";
pub(crate) const DEMOTION: &str = "interface/large/demotion_zone.rttex";

/// The height of a line of text, for a font size of 1.
const LINE: f32 = 1.25;

/// The installed game's own words, or short ones of ours.
struct Texts {
    about: String,
    info: String,
    leaving: String,
    shutdown: String,
    cooldown: String,
}

impl Texts {
    fn get() -> &'static Self {
        static TEXTS: OnceLock<Texts> = OnceLock::new();
        TEXTS.get_or_init(|| {
            let files = installed("Localization/Localization.xml");
            let get = |key: &str, fallback: &str| localize(&files, key, fallback);
            Self {
                about: get("[dungeon_start_ui_desc]", "Explore a dungeon with your friends."),
                info: get("[dungeon_info_ui_body]", "Starting a dungeon costs scrolls."),
                leaving: get("[dungeon_start_ui_normal_warning]", "You can't return to a dungeon you left."),
                shutdown: get("[dungeon_start_ui_shutdown_warning]", "The server restarts soon."),
                cooldown: get("[dungeon_start_ui_cooldown_warning]", "The league is being counted. Ready in"),
            }
        })
    }
}

pub(crate) fn localize(files: &[String], key: &str, fallback: &str) -> String {
    let found = files.iter().find_map(|xml| localized(xml, key));
    found.map_or_else(|| fallback.to_owned(), |text| text.replace("&nbsp;", " "))
}

/// What is left of a countdown; nothing once it is over.
pub(crate) fn countdown(end: Duration, now: Duration) -> Option<String> {
    let left = end.saturating_sub(now).as_secs_f64().ceil() as i64;
    time_left(left, 0)
}

fn item_name(items: &ItemDatabase, id: u16) -> String {
    let item = items.records.get(usize::from(id));
    item.map(|item| String::from_utf8_lossy(&item.name).into_owned()).unwrap_or_default()
}

pub(crate) fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect { x, y, w, h }
}
pub(crate) fn inset(r: Rect, by: f32) -> Rect {
    rect(r.x + by, r.y + by, r.w - by * 2., r.h - by * 2.)
}

/// Draws in dp from an origin. A dry one only measures.
pub(crate) struct Ui<'a> {
    pub c: &'a mut Canvas,
    pub res: &'a Resources,
    pub icon: Icon<'a>,
    /// Pixels per dp.
    pub s: f32,
    /// In pixels.
    pub origin: [f32; 2],
    pub dry: bool,
    pub clicks: Vec<(Rect, Click)>,
}

impl Ui<'_> {
    pub fn px(&self, r: Rect) -> Rect {
        let s = self.s;
        rect(self.origin[0] + r.x * s, self.origin[1] + r.y * s, r.w * s, r.h * s)
    }
    pub fn screen(&self) -> [f32; 2] {
        [self.c.width as f32 / self.s, self.c.height as f32 / self.s]
    }
    fn font(&self, size: f32) -> f32 {
        size * LINE * self.s / f32::from(self.res.big.line_height.max(1))
    }
    pub fn width(&self, text: &str, size: f32) -> f32 {
        self.res.big.text_width(text, self.font(size)) / self.s
    }
    pub fn fill(&mut self, r: Rect, colour: [u8; 4]) {
        if !self.dry {
            let r = self.px(r);
            self.c.rect(r, colour);
        }
    }
    pub fn click(&mut self, r: Rect, click: Click) {
        if !self.dry {
            let r = self.px(r);
            self.clicks.push((r, click));
        }
    }
    /// One line, made smaller when it does not fit into `w`. Returns its width.
    pub fn text(&mut self, text: &str, at: [f32; 2], w: f32, size: f32, colour: [u8; 4]) -> f32 {
        let wide = self.width(text, size);
        let size = if wide > w && wide > 0. { size * w.max(0.) / wide } else { size };
        if !self.dry {
            let (at, font) = (self.px(rect(at[0], at[1], 0., 0.)), self.font(size));
            self.c.text(&self.res.big, text, at.x, at.y, font, colour, true);
        }
        wide.min(w)
    }
    /// One line of several colours.
    pub fn line(&mut self, parts: &[(&str, [u8; 4])], at: [f32; 2], w: f32, size: f32) {
        let wide: f32 = parts.iter().map(|part| self.width(part.0, size)).sum();
        let size = if wide > w && wide > 0. { size * w.max(0.) / wide } else { size };
        let mut x = at[0];
        for (text, colour) in parts {
            x += self.text(text, [x, at[1]], f32::INFINITY, size, *colour);
        }
    }
    pub fn centred(&mut self, text: &str, r: Rect, size: f32, colour: [u8; 4]) {
        let w = self.width(text, size).min(r.w);
        self.text(text, [r.x + (r.w - w) * 0.5, r.y + (r.h - size * LINE) * 0.5], r.w, size, colour);
    }
    /// Several lines, broken between words. Returns their height.
    pub fn paragraph(&mut self, text: &str, at: [f32; 2], w: f32, size: f32, colour: [u8; 4]) -> f32 {
        let font = self.font(size);
        let wrap = |line: &str| crate::dialog_view::wrap(self.res, line, font, w * self.s);
        let text = text.lines().map(wrap).collect::<Vec<_>>().join("\n");
        if !self.dry {
            let at = self.px(rect(at[0], at[1], 0., 0.));
            self.c.text(&self.res.big, &text, at.x, at.y, font, colour, true);
        }
        text.split('\n').count() as f32 * size * LINE
    }
    /// A picture from its own file.
    pub fn art(&mut self, name: &str, r: Rect, tint: [u8; 4]) {
        if !self.dry
            && let Some(texture) = self.res.textures.get(name)
        {
            let r = self.px(r);
            self.c.texture(texture, r, tint);
        }
    }
    /// A 32 pixel picture of the sheet for windows.
    fn sprite(&mut self, at: [f32; 2], r: Rect) {
        if !self.dry
            && let Some(texture) = self.res.textures.get(SHEET)
        {
            let r = self.px(r);
            self.c.blit(texture, rect(at[0], at[1], 32., 32.), r, WHITE, true);
        }
    }
    /// The arrow of something that folds, upside down when unfolded.
    pub fn arrow(&mut self, r: Rect, unfolded: bool) {
        if !self.dry
            && let Some(t) = self.res.textures.get(ARROW)
        {
            let r = self.px(r);
            let whole = rect(0., 0., t.original_width as f32, t.original_height as f32);
            let centre = [r.x + r.w * 0.5, r.y + r.h * 0.5];
            self.c.blit_rotated(t, whole, r, WHITE, false, if unfolded { 180. } else { 0. }, centre);
        }
    }
    pub fn item(&mut self, id: i32, r: Rect) {
        if !self.dry
            && let Some(id) = u16::try_from(id).ok().filter(|&id| id != 0)
        {
            let r = self.px(r);
            (self.icon)(self.c, id, r);
        }
    }
    pub fn button(&mut self, text: &str, r: Rect, size: f32, colour: [u8; 4], click: Click) {
        self.fill(r, colour);
        self.centred(text, inset(r, 3.), size, WHITE);
        self.click(r, click);
    }
    /// The width of a button around `text`.
    fn around(&self, text: &str) -> f32 {
        self.width(text, 30.) + 40.
    }
    /// A coloured box of the width `w` around what `draw` puts at a place in a width. `draw`
    /// returns its height, this the height of the box.
    fn section(
        &mut self,
        [x, y, w]: [f32; 3],
        pad: [f32; 2],
        colour: [u8; 4],
        click: Option<Click>,
        draw: impl Fn(&mut Self, [f32; 2], f32) -> f32,
    ) -> f32 {
        let (at, inner) = ([x + pad[0], y + pad[1]], w - pad[0] * 2.);
        let dry = std::mem::replace(&mut self.dry, true);
        let h = draw(self, at, inner) + pad[1] * 2.;
        self.dry = dry;
        if !dry {
            self.fill(rect(x, y, w, h), colour);
            if let Some(click) = click {
                self.click(rect(x, y, w, h), click);
            }
            draw(self, at, inner);
        }
        h
    }
    /// The league's picture with its stars (`DungeonRankBanner`), `edge` wide and high.
    pub fn banner(&mut self, name: &str, tier: i32, [x, y]: [f32; 2], edge: f32) {
        self.art(name, rect(x, y, edge, edge), WHITE);
        for star in 0..tier.clamp(0, 3) {
            let left = x + edge * (0.3075 + 0.122 * star as f32);
            let row = edge * 0.2;
            self.art(STAR, rect(left, y + edge - row + row * 0.235, edge * 0.122, row * 0.53), WHITE);
        }
    }
    /// The shade, the box and the cross of a window; nothing below can be clicked. Returns the
    /// box, in dp of the screen.
    pub fn window(&mut self, w: f32, h: f32, shade: [u8; 4]) -> Rect {
        let [screen_w, screen_h] = self.screen();
        self.origin = [0.; 2];
        let screen = rect(0., 0., screen_w, screen_h);
        self.fill(screen, shade);
        self.clicks.clear();
        self.click(screen, Click::Nothing);
        let panel = rect((screen_w - w) * 0.5, (screen_h - h) * 0.5, w, h);
        self.fill(inset(panel, 3.), PANEL);
        if let Some(edge) = self.res.textures.get("game/gui_box_white.rttex") {
            let r = self.px(panel);
            crate::world_hud::frame(self.c, edge, r, BORDER, self.s);
        }
        let cross = rect(panel.x + w - 30., (panel.y - 15.).max(0.), 45., 45.);
        self.art("interface/cross.rttex", cross, WHITE);
        self.click(cross, Click::Close);
        panel
    }
}

impl DungeonStart {
    /// Pictures to give `Resources::load_art` before drawing.
    pub fn art(&self) -> Vec<String> {
        let Some(window) = &self.window else { return Vec::new() };
        let fixed = [SHEET, ARROW, CHECK, LEAGUE, STAR, RANKS, PROMOTION, DEMOTION];
        let mut art: Vec<String> = fixed.map(str::to_owned).to_vec();
        art.push(window.start.banner.clone());
        art
    }

    /// The open windows, over everything else. Returns what can be clicked, the last on top.
    pub fn draw(&mut self, c: &mut Canvas, res: &Resources, scene: &Scene, icon: Icon) -> Vec<(Rect, Click)> {
        let now = self.now;
        let Some(window) = &mut self.window else { return Vec::new() };
        let s = crate::auction_view::unit(c.width as f32, c.height as f32, scene.device);
        let mut ui = Ui { c, res, icon, s, origin: [0.; 2], dry: false, clicks: Vec::new() };
        window.draw(&mut ui, scene, now);
        if let Some(board) = &mut window.board {
            board.draw(&mut ui, scene.time, now);
        }
        ui.clicks
    }
}

impl Window {
    fn draw(&mut self, ui: &mut Ui, scene: &Scene, now: Duration) {
        const HEAD: f32 = 78.;
        const FOOT: f32 = 20.;
        let [screen_w, screen_h] = ui.screen();
        let w = 830f32.min(screen_w * 0.96);
        // The bar takes the last 16 dp.
        let inner = w - 48. - 16.;
        let shade = self.scroll.shade(scene.time);
        ui.dry = true;
        let tall = self.contents(ui, scene, inner, now);
        ui.dry = false;
        let panel = ui.window(w, (tall + HEAD + FOOT).min(screen_h * 0.85), shade);
        let left = panel.x + 24.;
        ui.sprite([128., 960.], rect(left, panel.y + 12., 60., 60.));
        ui.text("Dungeons", [left + 78., panel.y + 14.], w - 160., 46., WHITE);

        let view = ui.px(rect(left, panel.y + HEAD, w - 48., panel.h - HEAD - FOOT));
        self.scroll.fit(tall * ui.s, view.h);
        let from = ui.clicks.len();
        let outer = ui.c.clip.replace(view);
        ui.origin = [view.x, view.y - self.scroll.at];
        self.contents(ui, scene, inner, now);
        ui.origin = [0.; 2];
        ui.c.clip = outer;
        trim(&mut ui.clicks, from, view);
        self.scroll.bar(ui.c, view, ui.s);
    }

    /// Everything below the title, in the width `w`. Returns the height.
    fn contents(&self, ui: &mut Ui, scene: &Scene, w: f32, now: Duration) -> f32 {
        let texts = Texts::get();
        let mut y = 10.;
        y += ui.paragraph(&texts.about, [0., y], w, 26., DREAMSICLE) + 15.;
        y += ui.section([0., y, w], [20., 10.], SECTION, Some(Click::Info), |ui, [x, y], w| {
            ui.text("Dungeon Information", [x, y + 4.], w - 50., 26., WHITE);
            ui.arrow(rect(x + w - 40., y, 40., 40.), self.info);
            if !self.info {
                return 40.;
            }
            40. + ui.paragraph(&texts.info, [x, y + 40.], w, 20., DREAMSICLE)
        });
        y += 15.;
        y += ui.section([0., y, w], [20., 20.], SECTION, None, |ui, at, w| self.start_section(ui, scene, at, w, now));
        y += 15.;
        y += self.league(ui, y, w) + 15.;
        if !self.start.challenges.is_empty() {
            y += ui.section([0., y, w], [20., 20.], SECTION, None, |ui, at, w| self.challenges(ui, scene, at, w));
            y += 15.;
        }
        let close = ui.around("Close");
        ui.button("Close", rect((w - close) * 0.5, y, close, 52.), 30., YELLOW, Click::Close);
        y + 52.
    }

    fn start_section(&self, ui: &mut Ui, scene: &Scene, [x, y]: [f32; 2], w: f32, now: Duration) -> f32 {
        let top = y;
        let start = &self.start;
        let whole = rect(x, y, w, 60.);
        ui.fill(whole, if start.disabled { GREY } else { PURPLE });
        let cost = start.cost.to_string();
        let label = ui.width("Start Dungeon", 30.);
        let left = x + (w - label - 60. - ui.width(&cost, 30.)) * 0.5;
        ui.text("Start Dungeon", [left, y + 11.], label, 30., WHITE);
        ui.item(SCROLLS.into(), rect(left + label + 10., y + 10., 40., 40.));
        ui.text(&cost, [left + label + 60., y + 11.], w, 30., WHITE);
        if !start.disabled {
            ui.click(whole, Click::Start);
        }

        let y = y + 70.;
        let scrolls = item_name(scene.items, SCROLLS);
        let invite = ui.width("Invite Friends", 30.) + 80.;
        let button = rect(x + w - invite, y + 4., invite, 60.);
        ui.fill(button, BLUE);
        ui.sprite([128., 992.], rect(button.x + 10., button.y + 10., 40., 40.));
        ui.text("Invite Friends", [button.x + 60., button.y + 11.], invite - 60., 30., WHITE);
        ui.click(button, Click::Invite);
        let room = w - invite - 20.;
        ui.item(SCROLLS.into(), rect(x, y, 40., 40.));
        let have = format!("{scrolls}: {}/{}", start.scrolls, start.most_scrolls);
        ui.text(&have, [x + 60., y + 7.], room - 60., 20., DREAMSICLE);
        let more = countdown(self.end(start.scroll_seconds), now).unwrap_or_else(|| "--".into());
        ui.text(&format!("More in: {more}"), [x, y + 43.], room, 20., BRIGHT_PURPLE);

        let y = y + 78.;
        let buy = format!("Buy {scrolls}");
        ui.button(&buy, rect(x, y, ui.around(&buy).min(w * 0.48), 52.), 30., GREEN, Click::BuyScroll);
        if start.has_pass {
            let (name, end) = ("Dungeon Pass: ", self.end(start.pass_seconds));
            let left = countdown(end, now).unwrap_or_default();
            let wide = (ui.width(name, 20.) + ui.width(&left, 20.)).min(w * 0.48);
            ui.line(&[(name, DREAMSICLE), (&*left, PINKY)], [x + w - wide, y + 13.], wide, 20.);
        } else {
            let buy = format!("Buy {}", item_name(scene.items, PASS));
            let wide = ui.around(&buy).min(w * 0.48);
            ui.button(&buy, rect(x + w - wide, y, wide, 52.), 30., GREEN, Click::BuyPass);
        }

        let y = y + 62.;
        let h = ui.section([x, y, w], [20., 20.], SECTION, None, |ui, at, w| {
            let texts = Texts::get();
            match start.warning {
                Warning::Leaving => ui.paragraph(&texts.leaving, at, w, 20., BROWN),
                Warning::ShuttingDown => ui.paragraph(&texts.shutdown, at, w, 20., BROWN),
                Warning::Cooldown => {
                    let h = ui.paragraph(&texts.cooldown, at, w, 20., BROWN);
                    let left = countdown(self.end(start.cooldown_seconds), now).unwrap_or_default();
                    ui.text(&left, [at[0], at[1] + h], w, 20., PINKY);
                    h + 25.
                }
            }
        });
        y + h - top
    }

    fn league(&self, ui: &mut Ui, y: f32, w: f32) -> f32 {
        let whole = rect(0., y, w, 138.);
        ui.fill(whole, SECTION);
        if !ui.dry
            && let Some(t) = ui.res.textures.get(LEAGUE)
        {
            // Covers the box; what is too much of the picture is cut off evenly.
            let (tw, th) = (t.original_width as f32, t.original_height as f32);
            let zoom = (whole.w / tw.max(1.)).max(whole.h / th.max(1.));
            let (sw, sh) = (whole.w / zoom, whole.h / zoom);
            let r = ui.px(whole);
            ui.c.blit(t, rect((tw - sw) * 0.5, (th - sh) * 0.5, sw, sh), r, [255, 255, 255, 125], true);
        }
        ui.text("Your Rank:", [20., y + 10.], 200., 20., DREAMSICLE);
        ui.banner(&self.start.banner, self.start.tier, [20., y + 38.], 90.);
        let wide = ui.around("League Standings");
        ui.button("League Standings", rect(w - 20. - wide, y + 43., wide, 52.), 30., BLUE, Click::League);
        whole.h
    }

    fn challenges(&self, ui: &mut Ui, scene: &Scene, [x, y]: [f32; 2], w: f32) -> f32 {
        ui.item(CRAZY_JIM.into(), rect(x, y, 50., 50.));
        ui.text("Dungeon Daily Challenges", [x + 70., y + 9.], w - 70., 26., WHITE);
        let mut tall = 50.;
        for (index, challenge) in self.start.challenges.iter().enumerate() {
            tall += 10.;
            let open = self.unfolded.get(index).copied().unwrap_or(false);
            let colour = match challenge.stage {
                Stage::NotStarted => [126, 42, 16, 204],
                Stage::InProgress => [0, 63, 77, 204],
                Stage::Completed => [58, 170, 53, 127],
                Stage::Claimed => [154, 154, 154, 127],
            };
            let click = Some(Click::Fold(index));
            tall += ui.section([x, y + tall, w], [10., 10.], colour, click, |ui, at, w| {
                challenge.head(ui, scene.items, at, w, open);
                if open { 50. + challenge.body(ui, index, [at[0] + 10., at[1] + 60.], w - 20.) + 20. } else { 50. }
            });
        }
        tall
    }
}

impl Challenge {
    fn head(&self, ui: &mut Ui, items: &ItemDatabase, [x, y]: [f32; 2], w: f32, open: bool) {
        ui.item(self.icon, rect(x, y + 5., 40., 40.));
        if self.stage == Stage::Claimed {
            ui.art(CHECK, rect(x + 4., y + 9., 32., 32.), WHITE);
        }
        let (left, room) = (x + 50., w - 100.);
        let running = matches!(self.stage, Stage::NotStarted | Stage::InProgress);
        let progress = if running { format!("({}/{})", self.progress, self.target) } else { String::new() };
        let after = if running { ": " } else { "" };
        let mut below = Vec::new();
        if self.stage == Stage::Claimed {
            below.push(("(Claimed) ", DREAMSICLE));
        }
        let points = format!("{} {}", thousands(self.points), item_name(items, POINTS_ITEM));
        if self.points > 0 {
            below.push((points.as_str(), PINKY));
        }
        let top = if below.is_empty() { y + 9. } else { y - 3. };
        ui.line(&[(&*self.title, TITLE), (after, TITLE), (&*progress, DREAMSICLE)], [left, top], room, 26.);
        ui.line(&below, [left, y + 27.], room, 20.);
        ui.arrow(rect(x + w - 40., y + 5., 40., 40.), open);
    }

    fn body(&self, ui: &mut Ui, index: usize, [x, y]: [f32; 2], w: f32) -> f32 {
        const BOX: f32 = 66.;
        let mut tall = ui.paragraph(&self.about, [x, y], w, 20., DREAMSICLE);
        if !self.rewards.is_empty() {
            tall += 10.;
            let columns = ((w + 10.) / (BOX + 10.)).floor().max(1.) as usize;
            for (i, (id, count)) in self.rewards.iter().enumerate() {
                let at = [(i % columns) as f32, (i / columns) as f32].map(|n| n * (BOX + 10.));
                let r = rect(x + at[0], y + tall + at[1], BOX, BOX);
                ui.fill(r, WHITE);
                ui.fill(inset(r, 3.), [40, 60, 66, 255]);
                ui.item(*id, inset(r, 8.));
                let count = count.to_string();
                let wide = ui.width(&count, 20.).min(BOX - 8.);
                ui.text(&count, [r.x + BOX - 6. - wide, r.y + BOX - 27.], wide, 20., WHITE);
                if self.stage == Stage::Claimed {
                    ui.fill(r, [110, 125, 130, 128]);
                }
            }
            tall += self.rewards.len().div_ceil(columns) as f32 * (BOX + 10.) - 10.;
        }
        let Some(label) = self.button() else { return tall };
        let colour = match self.stage {
            Stage::InProgress => YELLOW,
            Stage::Completed => GREEN,
            _ => BLUE,
        };
        ui.button(label, rect(x, y + tall + 15., ui.around(label), 52.), 30., colour, Click::Challenge(index));
        tall + 67.
    }
}

#[cfg(test)]
#[path = "dungeon_start_view_tests.rs"]
mod tests;
