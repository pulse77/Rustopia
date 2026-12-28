// SPDX-License-Identifier: MIT
//! The window that starts a dungeon, with its daily challenges. Its league table lives in
//! `dungeon_leaderboard.rs`, the drawing in `dungeon_start_view.rs`.
//!
//! 5.63: route `140b45f2f`, handler `140b4a750`, data `140bb69d0`, challenges `140bbba20`.
//!
//! Every text the start window sends (type 2), each only after a click:
//! - `action|startdungeonbtn` (`140bbdfe0`), `action|showdungeoninvitefriends` (`140bbe4b0`),
//!   `action|purchase_dungeon_scroll` (`140bbe100`), `action|purchase_dungeon_pass`
//!   (`140bbe330`): the four buttons, which also close the window.
//! - `action|activatedungeonchallenge`, `action|giveupdungeonchallenge`, `|chalid|n` and
//!   `action|claimdungeonchallengerewards`, `|questid|n`, `|isChal|1 or 0` (`140bbc6b0`): the
//!   button of a challenge. Only claiming closes the window.
//!
//! A challenge that starts or stops changes here only when the server says so.
use crate::{auction_page::Scroll, dungeon_leaderboard::Leaderboard, network::wire::Variant};
use serde_json::Value;
use std::time::Duration;

/// The OnDialogRequestRML name that opens the window.
pub const ROUTE: &[u8] = b"show_dungeon_start_ui";
/// The points of the league table. Among the rewards they are named, not shown as an item.
pub const POINTS_ITEM: u16 = 16226;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Click {
    /// Swallows clicks on a window and the shade behind it.
    Nothing,
    /// The cross of the window on top, or the start window's Close.
    Close,
    /// Opens or closes "Dungeon Information".
    Info,
    Start,
    Invite,
    BuyScroll,
    BuyPass,
    League,
    /// Opens or closes a challenge.
    Fold(usize),
    /// The button of a challenge.
    Challenge(usize),
    // The league table.
    Back,
    GoToPlayer,
    LeagueInfo,
}

// ---- What the server sends -----------------------------------------------------------------

/// A whole number, read as the original's JSON library does. Without a default it must be there.
pub(crate) fn int(json: &Value, key: &str, default: Option<i32>) -> Result<i32, String> {
    match json.get(key) {
        Some(Value::Number(n)) => Ok(n.as_i64().map_or_else(|| n.as_f64().unwrap_or(0.) as i32, |n| n as i32)),
        Some(Value::Bool(b)) => Ok(i32::from(*b)),
        Some(_) => Err(format!("{key} is not a number")),
        None => default.ok_or_else(|| format!("{key} is missing")),
    }
}
pub(crate) fn text(json: &Value, key: &str, default: Option<&str>) -> Result<String, String> {
    match json.get(key) {
        Some(Value::String(s)) => Ok(s.clone()),
        Some(_) => Err(format!("{key} is not a text")),
        None => default.map(str::to_owned).ok_or_else(|| format!("{key} is missing")),
    }
}
fn flag(json: &Value, key: &str) -> Result<bool, String> {
    match json.get(key) {
        Some(Value::Bool(b)) => Ok(*b),
        Some(_) => Err(format!("{key} is not a boolean")),
        None => Ok(false),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stage {
    NotStarted,
    InProgress,
    Completed,
    Claimed,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Challenge {
    pub id: i32,
    pub icon: i32,
    pub title: String,
    pub about: String,
    pub progress: i32,
    pub target: i32,
    /// The player starts it and may give it up (`IsChallenge`); the others always run.
    pub optional: bool,
    pub stage: Stage,
    pub points: i32,
    /// Items and how many.
    pub rewards: Vec<(i32, i32)>,
}

impl Challenge {
    /// `140bbba20`.
    fn read(json: &Value) -> Result<Self, String> {
        if !json.is_object() {
            return Err("a challenge is not an object".into());
        }
        let (claimed, optional) = (flag(json, "ClaimedReward")?, flag(json, "IsChallenge")?);
        let active = flag(json, "IsActivated")?;
        let stage = match (flag(json, "IsComp")?, claimed) {
            (true, true) => Stage::Claimed,
            (true, false) => Stage::Completed,
            _ if !optional || active => Stage::InProgress,
            _ => Stage::NotStarted,
        };
        let mut rewards = Vec::new();
        match json.get("Rewards") {
            None => {}
            Some(Value::Array(list)) => {
                for reward in list {
                    rewards.push((int(reward, "Id", Some(0))?, int(reward, "Count", Some(2))?));
                }
            }
            Some(_) => return Err("Rewards is not a list".into()),
        }
        let points = rewards.iter().position(|reward| reward.0 == i32::from(POINTS_ITEM));
        Ok(Self {
            id: int(json, "Id", Some(0))?,
            icon: int(json, "Icon", Some(0))?,
            title: text(json, "Title", Some(""))?,
            about: text(json, "Description", Some(""))?,
            progress: int(json, "Progress", Some(0))?,
            target: int(json, "Target", Some(0))?,
            optional,
            stage,
            points: points.map_or(0, |index| rewards.remove(index).1),
            rewards,
        })
    }

    pub fn has_prize(&self) -> bool {
        !self.rewards.is_empty() || self.points > 0
    }

    /// The button's text, when there is a button.
    pub fn button(&self) -> Option<&'static str> {
        match self.stage {
            Stage::NotStarted => Some("Start"),
            Stage::InProgress if self.optional => Some("Give Up"),
            Stage::Completed if self.has_prize() => Some("Claim"),
            _ => None,
        }
    }

    /// What the button sends (`140bbc6b0`).
    fn press(&self) -> Option<String> {
        self.button()?;
        let id = self.id;
        if id < 0 {
            return None;
        }
        Some(match self.stage {
            Stage::NotStarted => format!("action|activatedungeonchallenge\n|chalid|{id}\n"),
            Stage::InProgress => format!("action|giveupdungeonchallenge\n|chalid|{id}\n"),
            _ => {
                let optional = i32::from(self.optional);
                format!("action|claimdungeonchallengerewards\n|questid|{id}\n|isChal|{optional}\n")
            }
        })
    }
}

/// The line at the bottom of the start section.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Warning {
    Leaving,
    ShuttingDown,
    Cooldown,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Start {
    pub cost: i32,
    /// The start button is grey.
    pub disabled: bool,
    pub has_pass: bool,
    pub pass_seconds: i32,
    pub scrolls: i32,
    pub most_scrolls: i32,
    pub scroll_seconds: i32,
    pub banner: String,
    pub tier: i32,
    pub cooldown_seconds: i32,
    pub warning: Warning,
    pub challenges: Vec<Challenge>,
}

impl Default for Start {
    fn default() -> Self {
        Self {
            cost: 5,
            disabled: false,
            has_pass: false,
            pass_seconds: 0,
            scrolls: 0,
            most_scrolls: 0,
            scroll_seconds: 0,
            banner: "interface/large/gui_dungeons_rank_bronze.rttex".into(),
            tier: 1,
            cooldown_seconds: 0,
            warning: Warning::Leaving,
            challenges: Vec::new(),
        }
    }
}

impl Start {
    /// `140bb69d0`. What was read before a mistake is kept.
    fn read(&mut self, json: &[u8]) -> Result<(), String> {
        let json: Value = serde_json::from_slice(json).map_err(|error| error.to_string())?;
        if !json.is_object() {
            return Err("not an object".into());
        }
        self.cost = int(&json, "EnterCost", Some(self.cost))?;
        self.disabled = flag(&json, "DisableStart")?;
        self.has_pass = flag(&json, "HasDungeonPass")?;
        self.pass_seconds = int(&json, "DungeonPassTimeRemaining", Some(0))?;
        self.scrolls = int(&json, "PiggyProgress", Some(0))?;
        self.most_scrolls = int(&json, "PiggyTarget", Some(0))?;
        self.scroll_seconds = int(&json, "ScrollTimer", Some(0))?;
        self.banner = text(&json, "BannerPath", Some(&self.banner))?;
        self.tier = int(&json, "LeagueTier", Some(self.tier))?;
        self.cooldown_seconds = int(&json, "CooldownTimeLeft", Some(0))?;
        self.warning = if flag(&json, "IsShuttingDown")? {
            Warning::ShuttingDown
        } else if flag(&json, "IsInCoolDown")? {
            Warning::Cooldown
        } else {
            Warning::Leaving
        };
        let list = json.get("Challenges").and_then(Value::as_array).ok_or("Challenges is not a list")?;
        for challenge in list {
            self.challenges.push(Challenge::read(challenge)?);
        }
        Ok(())
    }
}

// ---- The open window -----------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Window {
    pub start: Start,
    opened: Duration,
    /// "Dungeon Information" is unfolded.
    pub info: bool,
    /// The unfolded challenges.
    pub unfolded: Vec<bool>,
    pub scroll: Scroll,
    /// The league table, over this window.
    pub board: Option<Leaderboard>,
}

impl Window {
    /// When a countdown given in seconds is over.
    pub fn end(&self, seconds: i32) -> Duration {
        self.opened + Duration::from_secs(seconds.max(0) as u64)
    }

    /// The ends of the countdowns: `140bba900`, `140bba830` and `140bba9d0`. That one of 0
    /// seconds ends at once is assumed.
    fn tick(&mut self, now: Duration) -> bool {
        let over = |seconds| now >= self.end(seconds);
        let scrolls = self.start.scroll_seconds > 0 && over(self.start.scroll_seconds);
        let pass = self.start.has_pass && over(self.start.pass_seconds);
        let cooldown = self.start.warning == Warning::Cooldown && over(self.start.cooldown_seconds);
        if scrolls {
            self.start.scroll_seconds = 0;
        }
        if pass {
            self.start.has_pass = false;
        }
        if cooldown {
            self.start.warning = Warning::Leaving;
        }
        scrolls || pass || cooldown
    }
}

#[derive(Debug, Default)]
pub struct DungeonStart {
    pub(crate) window: Option<Window>,
    /// The session's clock at the last frame.
    pub(crate) now: Duration,
}

impl DungeonStart {
    /// Opens the window. `json` is the call's second argument; without one the original keeps
    /// its defaults. With a mistake in it the window still opens, which is assumed: the original
    /// catches the error and logs it.
    pub fn open(&mut self, json: Option<&Variant>, now: Duration) -> Result<(), String> {
        self.now = now;
        let mut start = Start::default();
        let read = match json {
            Some(Variant::String(json)) if !json.is_empty() => start.read(json),
            _ => Ok(()),
        };
        let unfolded = vec![false; start.challenges.len()];
        let scroll = Scroll::default();
        self.window = Some(Window { start, opened: now, info: false, unfolded, scroll, board: None });
        read
    }

    /// A window covers the game.
    pub fn is_open(&self) -> bool {
        self.window.is_some()
    }

    /// True when something changed by itself.
    pub fn tick(&mut self, now: Duration) -> bool {
        self.now = now;
        let Some(window) = &mut self.window else { return false };
        let changed = window.tick(now);
        window.board.as_mut().is_some_and(|board| board.tick(now)) || changed
    }

    /// Takes the server's calls by name; the original listens only while the window is open.
    pub fn receive(&mut self, name: &str, args: &[Option<Variant>], now: Duration) -> Result<(), String> {
        let Some(window) = &mut self.window else { return Ok(()) };
        // `140bbe5c0` and `140bbdfa0`, both through `140bbae30`.
        let stage = match name {
            "OnDungeonChallengeActivate" => Stage::InProgress,
            "OnDungeonChallengeGiveUp" => Stage::NotStarted,
            "OnDungeonRankData" => {
                let Some(board) = &mut window.board else { return Ok(()) };
                let Some(Some(Variant::String(json))) = args.first() else {
                    return Err("league table without data".into());
                };
                return board.receive(json, crate::dungeon_leaderboard::prizes(), now);
            }
            _ => return Ok(()),
        };
        let id = match args.first() {
            Some(Some(Variant::Int(id))) => *id,
            Some(Some(Variant::UInt(id))) => *id as i32,
            _ => return Err(format!("{name} without a number")),
        };
        if let Some(challenge) = window.start.challenges.iter_mut().find(|c| c.optional && c.id == id) {
            challenge.stage = stage;
        }
        Ok(())
    }

    /// Returns the text to send.
    pub fn click(&mut self, click: Click) -> Option<String> {
        let window = self.window.as_mut()?;
        if let Some(board) = &mut window.board {
            match click {
                // Back returns to the start window (`140bb2320`). That the cross does the same
                // is assumed.
                Click::Back | Click::Close => window.board = None,
                Click::GoToPlayer => return Some(board.go_to_player(self.now)),
                Click::LeagueInfo => board.info = !board.info,
                _ => {}
            }
            return None;
        }
        let sent = match click {
            // The original's handler does not look at the flag; the style of a disabled button
            // takes the pointer away while it is pressed.
            Click::Start if window.start.disabled => return None,
            Click::Start => "action|startdungeonbtn\n".to_owned(),
            Click::Invite => "action|showdungeoninvitefriends\n".to_owned(),
            Click::BuyScroll => "action|purchase_dungeon_scroll\n".to_owned(),
            Click::BuyPass if window.start.has_pass => return None,
            Click::BuyPass => "action|purchase_dungeon_pass\n".to_owned(),
            Click::Close => {
                self.window = None;
                return None;
            }
            Click::League => {
                let (banner, tier) = (window.start.banner.clone(), window.start.tier);
                let (board, text) = Leaderboard::open(banner, tier, self.now);
                window.board = Some(board);
                return Some(text);
            }
            Click::Info => {
                window.info = !window.info;
                return None;
            }
            Click::Fold(index) => {
                if let Some(open) = window.unfolded.get_mut(index) {
                    *open = !*open;
                }
                return None;
            }
            Click::Challenge(index) => {
                let challenge = window.start.challenges.get(index)?;
                let text = challenge.press()?;
                if challenge.stage != Stage::Completed {
                    return Some(text);
                }
                text
            }
            Click::Nothing | Click::Back | Click::GoToPlayer | Click::LeagueInfo => return None,
        };
        self.window = None;
        Some(sent)
    }

    /// Turns of the wheel. Near an end the league table asks for more of itself.
    pub fn wheel(&mut self, turns: f32) -> Option<String> {
        let window = self.window.as_mut()?;
        match &mut window.board {
            Some(board) => board.wheel(turns, self.now),
            None => {
                window.scroll.wheel(turns, 1.);
                None
            }
        }
    }
}

#[cfg(test)]
#[path = "dungeon_start_tests.rs"]
pub(crate) mod tests;
