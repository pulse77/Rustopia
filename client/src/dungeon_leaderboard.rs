// SPDX-License-Identifier: MIT
//! The league table of the dungeons, opened over the start window. 5.63: controller `140bb0170`,
//! model `140baab80` and `140bae710`, data `140bb2980`, answer `140bb0fe0`.
//!
//! It sends one text (type 2, `140bb1770`): `action|dungeonleaderboard_getrange` with
//! `startIndex|a`, `endIndex|b` and `relative|1` for places around the player's own or
//! `relative|0`. That happens when it opens, on "Go To Your Rank" and near the ends of the list.
use crate::{
    auction_page::Scroll,
    dungeon_start::{int, text},
};
use serde_json::Value;
use std::{sync::OnceLock, time::Duration};

/// Entries kept while scrolling.
const MOST_ENTRIES: usize = 100;
/// How long an answer may take (`140bb2460`).
const PATIENCE: Duration = Duration::from_millis(5000);
/// `140bb04c0`: the pause between two requests, upwards and downwards.
const PAUSE: [Duration; 2] = [Duration::from_millis(500), Duration::from_millis(250)];
/// How near to an end the list asks for more, in pixels.
const EDGE: f32 = 5.;

// ---- Prizes --------------------------------------------------------------------------------

/// The items `DungeonLeaderboardRewards.yaml` names, with the ids of the item database.
const ITEMS: [(&str, u16); 13] = [
    ("ITEM_ID_GEMS", 112),
    ("ITEM_ID_RIDING_AXEBEAK", 14698),
    ("ITEM_ID_FREAKERS_TORMENTED_GRASP", 14700),
    ("ITEM_ID_OOOPSIS_ANCIENT_LICH", 14702),
    ("ITEM_ID_CHIGGALAMS_HACHIMAKI", 14706),
    ("ITEM_ID_HAT_OF_LOCKSLEY", 14772),
    ("ITEM_ID_MOON_GREATSWORD", 14982),
    ("ITEM_ID_DUNGEONS_BADGE_BRONZE", 16160),
    ("ITEM_ID_DUNGEONS_BADGE_SILVER", 16162),
    ("ITEM_ID_DUNGEONS_BADGE_GOLD", 16164),
    ("ITEM_ID_DUNGEONS_BADGE_RUBY", 16166),
    ("ITEM_ID_DUNGEONS_BADGE_EMERALD", 16168),
    ("ITEM_ID_DUNGEONS_BADGE_SAPPHIRE", 16170),
];

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
enum Rule {
    #[default]
    Never,
    /// Places, both ends included.
    Rank,
    /// Hundredths of all players.
    Percent,
}

#[derive(Debug, Clone, Default, PartialEq)]
struct Prize {
    rule: Rule,
    from: f64,
    to: f64,
    items: Vec<(u16, i32)>,
}

impl Prize {
    /// `1405e5ce0`.
    fn goes_to(&self, place: i32, players: i32) -> bool {
        let (place, players) = (f64::from(place), f64::from(players));
        let part = |percent: f64| (percent / 100. * players).floor();
        match self.rule {
            Rule::Never => false,
            Rule::Rank => self.from <= place && place <= self.to,
            Rule::Percent => part(self.from) + 1. <= place && place <= part(self.to).min(players),
        }
    }
}

/// What the places of one league win.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct League {
    name: String,
    prizes: Vec<Prize>,
}

/// The installed list.
pub fn prizes() -> &'static [League] {
    static PRIZES: OnceLock<Vec<League>> = OnceLock::new();
    PRIZES.get_or_init(|| {
        let files = crate::auction::installed("Configs/DungeonLeaderboardRewards.yaml");
        read_prizes(files.first().map_or("", String::as_str))
    })
}

fn read_prizes(yaml: &str) -> Vec<League> {
    let mut leagues: Vec<League> = Vec::new();
    for line in yaml.lines() {
        let line = line.split('#').next().unwrap_or("").trim();
        let line = line.strip_prefix("- ").unwrap_or(line);
        let Some((key, value)) = line.split_once(':') else { continue };
        let value = value.trim().trim_matches(['\'', '"']);
        if key == "Name" {
            leagues.push(League { name: value.to_owned(), prizes: Vec::new() });
            continue;
        }
        let Some(league) = leagues.last_mut() else { continue };
        if key == "Condition" {
            league.prizes.push(Prize::default());
            continue;
        }
        let Some(prize) = league.prizes.last_mut() else { continue };
        match key {
            "Type" => {
                prize.rule = match value {
                    "Rank" => Rule::Rank,
                    "Percent" => Rule::Percent,
                    _ => Rule::Never,
                }
            }
            "Min" => prize.from = value.parse().unwrap_or(0.),
            "Max" => prize.to = value.parse().unwrap_or(0.),
            // An unknown item keeps its place until its count is read; 0 is not shown.
            "ItemID" => prize.items.push((ITEMS.iter().find(|item| item.0 == value).map_or(0, |item| item.1), 0)),
            "Count" => {
                if let Some(item) = prize.items.last_mut() {
                    item.1 = value.parse().unwrap_or(0);
                }
            }
            _ => {}
        }
    }
    leagues
}

// ---- State ---------------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub place: i32,
    pub name: String,
    pub score: i32,
    pub prizes: Vec<(u16, i32)>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Request {
    Answered,
    Waiting,
    /// No answer came: neither "Loading" nor "No entries" is shown.
    GivenUp,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Way {
    ToPlayer,
    Up,
    Down,
}

/// Where the list goes once its rows are laid out: a place and which part of the view it takes,
/// 0 for the top, 1 for the bottom.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Target {
    pub place: i32,
    pub part: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Leaderboard {
    pub banner: String,
    pub tier: i32,
    pub entries: Vec<Entry>,
    pub place: i32,
    pub points: i32,
    pub players: i32,
    /// Percentages of the players that move up and down.
    pub promotion: i32,
    pub demotion: i32,
    pub end: Duration,
    pub place_info: String,
    pub promotion_info: String,
    pub group: String,
    pub request: Request,
    asked: Duration,
    way: Way,
    /// "League Information" is shown.
    pub info: bool,
    pub scroll: Scroll,
    pub target: Option<Target>,
}

/// The part of an answer that replaces what was there.
struct Answer {
    entries: Vec<Entry>,
    numbers: [i32; 6],
    texts: [String; 3],
}

impl Answer {
    /// Everything must be there (`140bb2980`).
    fn read(json: &[u8], leagues: &[League]) -> Result<Self, String> {
        let json: Value = serde_json::from_slice(json).map_err(|error| error.to_string())?;
        let number = |key| int(&json, key, None);
        let numbers = [
            number("Position")?,
            number("Points")?,
            number("PlayerCount")?,
            number("Promotion")?,
            number("Demotion")?,
            number("EndTime")?,
        ];
        let line = |key| text(&json, key, None);
        let texts = [line("PositionInfo")?, line("PromotionInfo")?, line("GroupName")?];
        let league = leagues.iter().find(|league| league.name == texts[2]);
        let mut entries = Vec::new();
        for entry in json.get("Entries").and_then(Value::as_array).ok_or("Entries is not a list")? {
            let place = int(entry, "Position", None)?;
            let won = league.into_iter().flat_map(|league| &league.prizes);
            let won = won.filter(|prize| prize.goes_to(place, numbers[2]));
            entries.push(Entry {
                place,
                name: text(entry, "Name", None)?,
                score: int(entry, "Score", None)?,
                prizes: won.flat_map(|prize| prize.items.iter().copied()).filter(|item| item.0 != 0).collect(),
            });
        }
        Ok(Self { entries, numbers, texts })
    }
}

impl Leaderboard {
    /// `140baa960`, then the first request (`140bb0b30`).
    pub fn open(banner: String, tier: i32, now: Duration) -> (Self, String) {
        let mut board = Self {
            banner,
            tier,
            entries: Vec::new(),
            place: 0,
            points: 0,
            players: 0,
            promotion: 0,
            demotion: 0,
            end: now,
            place_info: String::new(),
            promotion_info: String::new(),
            group: String::new(),
            request: Request::Waiting,
            asked: now,
            way: Way::ToPlayer,
            info: false,
            scroll: Scroll::default(),
            target: None,
        };
        let text = board.go_to_player(now);
        (board, text)
    }

    fn ask(&mut self, from: i64, to: i64, relative: bool, now: Duration) -> String {
        self.request = Request::Waiting;
        self.asked = now;
        let relative = i32::from(relative);
        format!("action|dungeonleaderboard_getrange\nstartIndex|{from}\nendIndex|{to}\nrelative|{relative}\n")
    }

    /// "Go To Your Rank" (`140bb1420`): starts over around the player.
    pub fn go_to_player(&mut self, now: Duration) -> String {
        self.entries.clear();
        self.way = Way::ToPlayer;
        self.ask(-5, 5, true, now)
    }

    pub fn tick(&mut self, now: Duration) -> bool {
        let late = self.request == Request::Waiting && now.saturating_sub(self.asked) >= PATIENCE;
        if late {
            self.request = Request::GivenUp;
        }
        late
    }

    pub fn wheel(&mut self, turns: f32, now: Duration) -> Option<String> {
        self.scroll.wheel(turns, 1.);
        self.scrolled(now)
    }

    /// `140bb04c0`: asks for the ten places before or after the ones shown.
    fn scrolled(&mut self, now: Duration) -> Option<String> {
        // A list that cannot be scrolled tells nobody that it was.
        if self.scroll.range <= 0. {
            return None;
        }
        let waited = now.saturating_sub(self.asked);
        let (first, last) = (i64::from(self.entries.first()?.place), i64::from(self.entries.last()?.place));
        let (way, from, to, pause) = if self.scroll.at <= EDGE {
            (Way::Up, (first - 10).max(0), first - 1, PAUSE[0])
        } else if self.scroll.at >= self.scroll.range - EDGE {
            (Way::Down, last + 1, (last + 10).min(self.players.into()), PAUSE[1])
        } else {
            return None;
        };
        if waited < pause || from >= to {
            return None;
        }
        self.way = way;
        Some(self.ask(from, to, false, now))
    }

    /// OnDungeonRankData (`140bb0fe0`).
    pub fn receive(&mut self, json: &[u8], leagues: &[League], now: Duration) -> Result<(), String> {
        self.request = Request::Answered;
        let answer = Answer::read(json, leagues).map_err(|error| format!("league table: {error}"))?;
        let ends = [self.entries.first(), self.entries.last()].map(|entry| entry.map(|entry| entry.place));
        let seconds;
        [self.place, self.points, self.players, self.promotion, self.demotion, seconds] = answer.numbers;
        [self.place_info, self.promotion_info, self.group] = answer.texts;
        self.end = now + Duration::from_secs(seconds.max(0) as u64);
        self.entries.extend(answer.entries);
        self.entries.sort_by_key(|entry| entry.place);
        let excess = self.entries.len().saturating_sub(MOST_ENTRIES);
        // The places seen before stay in view; at which edge is assumed.
        self.target = match self.way {
            Way::ToPlayer => Some(Target { place: self.place, part: 0.5 }),
            Way::Up => {
                self.entries.truncate(MOST_ENTRIES);
                ends[0].map(|place| Target { place, part: 0. })
            }
            Way::Down => {
                self.entries.drain(..excess);
                ends[1].map(|place| Target { place, part: 1. })
            }
        };
        Ok(())
    }

    // `140bae710`.

    /// The last place that moves up.
    pub fn promoted(&self) -> i64 {
        (i64::from(self.promotion) * i64::from(self.players) / 100).max(1)
    }
    /// The places after this one move down.
    pub fn demoted(&self) -> i64 {
        let players = i64::from(self.players);
        let place = if self.demotion < 1 { players + 1 } else { (100 - i64::from(self.demotion)) * players / 100 };
        place.max(2)
    }
    pub fn title(&self) -> String {
        format!("{} League", self.group).replace('_', " ")
    }
}

#[cfg(test)]
#[path = "dungeon_leaderboard_tests.rs"]
pub(crate) mod tests;
