// SPDX-License-Identifier: MIT
//! Draws the dungeon league table. The rules live in `dungeon_leaderboard.rs`.
//!
//! Sizes and colours are those of the installed `Leaderboard` files, in dp. Our own: on a low
//! screen the list gets shorter where the original scrolls the whole window, and "League
//! Information" lies over the list where the original pushes it down.
use crate::{
    auction_page::trim,
    dungeon_leaderboard::{Entry, Leaderboard, Request},
    dungeon_start::Click,
    dungeon_start_view::{
        BLUE, DEMOTION, DREAMSICLE, PINKY, PROMOTION, PURPLE, RANKS, SECTION, Ui, countdown, inset, localize, rect,
    },
    dungeon_view::thousands,
    render::{Rect, WHITE},
};
use std::{sync::OnceLock, time::Duration};

/// The window without its list: title, top, information, header, Back and the edges.
const REST: f32 = 440.;
const LOWEST_LIST: f32 = 60.;
/// Where a row's place, name, points and prizes start, in a row of `ROW` dp.
const COLUMNS: [f32; 4] = [20., 112., 408., 588.];
const ROW: f32 = 870.;
/// A prize with the gap behind it, and how many stand side by side.
const PRIZE: f32 = 62.;
const PRIZES: usize = 4;
/// `promotion_zone.rttex` and `demotion_zone.rttex`.
const ZONE: [f32; 2] = [640., 64.];

struct Texts {
    both: String,
    up: String,
    ends: String,
    expired: String,
    columns: [String; 3],
    loading: String,
    empty: String,
    info: String,
    about: String,
}

impl Texts {
    fn get() -> &'static Self {
        static TEXTS: OnceLock<Texts> = OnceLock::new();
        TEXTS.get_or_init(|| {
            let files = crate::auction::installed("Localization/Localization.xml");
            let get = |key: &str, fallback: &str| localize(&files, &format!("[DUNGEON_LEADERBOARD_{key}]"), fallback);
            Self {
                both: get("DESCRIPTION_1", "The top {}% move up a league, the bottom {}% move down."),
                up: get("DESCRIPTION_2", "The top {}% move up a league."),
                ends: get("TIMER_PREFIX", "Ends In: "),
                expired: get("TIMER_EXPIRED", "Expired"),
                columns: [get("NAME", "Name"), get("POINTS", "Points"), get("REWARDS", "Rewards")],
                loading: get("LOADING", "Loading..."),
                empty: get("EMPTY", "No entries found"),
                info: get("LEAGUE_INFO_TITLE", "League Information"),
                about: get("LEAGUE_INFO_TEXT", "Points from dungeons move you up."),
            }
        })
    }
}

/// `text` with separators when it is a whole number.
fn number(text: &str) -> String {
    text.trim().parse::<i32>().map_or_else(|_| text.to_owned(), thousands)
}

fn row_height(entry: &Entry) -> f32 {
    // 2 above, the border, and the text or the rows of prizes.
    4. + if entry.prizes.is_empty() { 47. } else { entry.prizes.len().div_ceil(PRIZES) as f32 * PRIZE }
}

impl Leaderboard {
    pub(crate) fn draw(&mut self, ui: &mut Ui, time: f32, now: Duration) {
        let texts = Texts::get();
        let [_, screen_h] = ui.screen();
        // Fits the lowest list into any window.
        ui.s *= (screen_h * 0.96 / (REST + LOWEST_LIST)).min(1.);
        let [screen_w, screen_h] = ui.screen();
        let w = 900f32.min(screen_w * 0.96);
        let list = (screen_h * 0.32).min(screen_h * 0.96 - REST).max(LOWEST_LIST);
        let shade = self.scroll.shade(time);
        let panel = ui.window(w, REST + list, shade);
        let (x, inner) = (panel.x + 24., w - 48.);
        ui.text(&self.title(), [x, panel.y + 14.], inner - 30., 46., WHITE);
        self.top(ui, texts, [x, panel.y + 78.], inner, now);

        let y = panel.y + 254.;
        let info = rect(x, y, ui.width(&texts.info, 22.) + 80., 46.);
        ui.button("", info, 22., PURPLE, Click::LeagueInfo);
        ui.text(&texts.info, [info.x + 10., y + 9.], info.w, 22., WHITE);
        ui.arrow(rect(info.x + info.w - 55., y + 3., 40., 40.), self.info);

        let y = y + 56.;
        ui.fill(rect(x, y, inner, 40.), [0, 0, 0, 128]);
        for (text, left) in texts.columns.iter().zip(&COLUMNS[1..]) {
            ui.text(text, [x + left * inner / ROW, y + 3.], 170., 26., DREAMSICLE);
        }
        let view = rect(x, y + 46., inner, list);
        self.list(ui, view);
        let waiting = match self.request {
            Request::Waiting => Some(&texts.loading),
            Request::Answered => Some(&texts.empty),
            Request::GivenUp => None,
        };
        if let Some(text) = waiting.filter(|_| self.entries.is_empty()) {
            ui.fill(rect(x, view.y, inner, 60.), [60, 137, 166, 224]);
            ui.centred(text, rect(x, view.y, inner, 60.), 20., WHITE);
        }
        let back = rect(x + (inner - 110.) * 0.5, view.y + list + 10., 110., 50.);
        if self.info {
            self.about(ui, texts, rect(x, y, inner, back.y - 6. - y));
        }
        ui.button("Back", back, 30., BLUE, Click::Back);
    }

    fn top(&self, ui: &mut Ui, texts: &Texts, [x, y]: [f32; 2], w: f32, now: Duration) {
        const HIGH: f32 = 166.;
        let left = rect(x, y, (w - 10.) * 1.6 / 2.6, HIGH);
        ui.fill(left, SECTION);
        ui.banner(&self.banner, self.tier, [x + 16., y + 19.], 128.);
        let (at, room) = (x + 154., left.w - 170.);
        match countdown(self.end, now) {
            Some(time) => {
                ui.line(&[(&*texts.ends, DREAMSICLE), (&*time, PINKY)], [at, y + 8.], room, 26.);
            }
            None => _ = ui.text(&texts.expired, [at, y + 8.], room, 20., WHITE),
        }
        let text = if self.demotion > 0 { &texts.both } else { &texts.up };
        let text = text.replacen("{}", &self.promotion.to_string(), 1);
        let text = text.replacen("{}", &self.demotion.to_string(), 1);
        ui.paragraph(&text, [at, y + 44.], room, 20., WHITE);

        let right = rect(left.x + left.w + 10., y, w - left.w - 10., HIGH);
        ui.fill(right, SECTION);
        let (at, room) = (right.x + 16., right.w - 32.);
        ui.text(&format!("Your Position: {}", self.place_info), [at, y + 14.], room, 20., DREAMSICLE);
        if i64::from(self.place) > self.promoted() {
            let next = format!("Next Promotion: {}", number(&self.promotion_info));
            ui.text(&next, [at, y + 43.], room, 20., DREAMSICLE);
        }
        ui.text(&format!("Your Points: {}", thousands(self.points)), [at, y + 72.], room, 20., DREAMSICLE);
        let wide = (ui.width("Go To Your Rank", 20.) + 40.).min(room);
        ui.button("Go To Your Rank", rect(at, y + 110., wide, 42.), 20., BLUE, Click::GoToPlayer);
    }

    /// The zone sign below a row, if any.
    fn sign(&self, place: i32) -> [bool; 2] {
        let place = i64::from(place);
        [place == self.promoted() && self.players > 1, place == self.demoted() && self.players > 2]
    }

    fn list(&mut self, ui: &mut Ui, view: Rect) {
        let below = |board: &Self, entry: &Entry| {
            board.sign(entry.place).into_iter().filter(|shown| *shown).count() as f32 * ZONE[1]
        };
        let mut tall = 0.;
        let mut goal = None;
        for entry in &self.entries {
            let h = row_height(entry);
            if let Some(target) = self.target.filter(|target| target.place == entry.place) {
                goal = Some(tall - (view.h - h) * target.part);
            }
            tall += h + below(self, entry);
        }
        let area = ui.px(view);
        self.scroll.fit(tall * ui.s, area.h);
        if self.target.take().is_some()
            && let Some(goal) = goal
        {
            self.scroll.at = (goal * ui.s).clamp(0., self.scroll.range);
        }
        let from = ui.clicks.len();
        let outer = ui.c.clip.replace(area);
        let mut y = view.y - self.scroll.at / ui.s;
        for entry in &self.entries {
            let h = row_height(entry);
            if y + h > view.y && y < view.y + view.h {
                self.row(ui, entry, rect(view.x, y + 2., view.w - 16., h - 2.));
            }
            y += h;
            for (shown, art) in self.sign(entry.place).into_iter().zip([PROMOTION, DEMOTION]) {
                if shown {
                    let w = ZONE[0].min(view.w - 16.);
                    ui.art(art, rect(view.x + (view.w - 16. - w) * 0.5, y, w, ZONE[1]), WHITE);
                    y += ZONE[1];
                }
            }
        }
        ui.c.clip = outer;
        trim(&mut ui.clicks, from, area);
        self.scroll.bar(ui.c, area, ui.s);
    }

    fn colour(&self, place: i32) -> [u8; 4] {
        let own = place == self.place;
        let place = i64::from(place);
        match (own, place > self.demoted(), place <= self.promoted()) {
            (true, true, _) => [254, 87, 65, 250],
            (false, true, _) => [177, 146, 130, 200],
            (true, _, true) => [58, 170, 53, 250],
            (false, _, true) => [139, 177, 130, 200],
            (true, ..) => [171, 224, 235, 250],
            (false, ..) => [104, 134, 141, 200],
        }
    }

    fn row(&self, ui: &mut Ui, entry: &Entry, r: Rect) {
        ui.fill(r, self.colour(entry.place));
        let [place, name, points, prizes] = COLUMNS.map(|x| x * r.w / ROW);
        let y = r.y + (r.h - 27.5) * 0.5;
        ui.text(&entry.place.to_string(), [r.x + place, y], name - place - 10., 22., WHITE);
        ui.text(&entry.name, [r.x + name, y], points - name - 15., 22., WHITE);
        ui.text(&thousands(entry.score), [r.x + points, y], prizes - points - 10., 22., WHITE);
        let zoom = ((r.w - prizes) / (PRIZE * PRIZES as f32)).min(1.);
        for (i, (id, count)) in entry.prizes.iter().enumerate() {
            let left = r.x + prizes + (i % PRIZES) as f32 * PRIZE * zoom;
            let edge = 54. * zoom;
            let square = rect(left, r.y + 5. + (i / PRIZES) as f32 * PRIZE, edge, edge);
            ui.fill(square, WHITE);
            ui.fill(inset(square, 2.), [48, 64, 68, 255]);
            ui.item((*id).into(), inset(square, 5.));
            if *count > 1 {
                let count = thousands(*count);
                let wide = ui.width(&count, 14.).min(edge - 4.);
                ui.text(&count, [left + edge - 4. - wide, square.y + edge - 14.], wide, 14., WHITE);
            }
        }
    }

    /// The panel of "League Information".
    fn about(&self, ui: &mut Ui, texts: &Texts, r: Rect) {
        ui.fill(r, PURPLE);
        ui.fill(inset(r, 2.), [58, 28, 84, 255]);
        let w = r.w - 34.;
        ui.dry = true;
        let text = ui.paragraph(&texts.about, [0., 0.], w, 20., DREAMSICLE);
        ui.dry = false;
        let h = (r.h - text - 40.).clamp(0., 120f32.min(w * 120. / 705.));
        let wide = h * 705. / 120.;
        ui.art(RANKS, rect(r.x + (r.w - wide) * 0.5, r.y + 17., wide, h), WHITE);
        ui.paragraph(&texts.about, [r.x + 17., r.y + 22. + h], w, 20., DREAMSICLE);
    }
}

#[cfg(test)]
#[path = "dungeon_leaderboard_view_tests.rs"]
mod tests;
