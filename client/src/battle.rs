//! Game Generator battles: teams, scores, flags, the score table and the race and countdown
//! clocks. 5.63 packet 27 (140564500 case 27), HandleBattleEvent 14054e5f0,
//! BattleStatus::Serialize 140636e70, RenderBattleScores 140636110; names from 5.43.

use crate::avatar::{Player, Players};
use crate::render::{Canvas, Rect, Resources};
use crate::world::{Tile, TileExtra, World};
use std::time::Duration;

pub const NO_TEAM: u8 = 0xff;
pub const ICONS: &str = "interface/flags/game_icons.rttex";
/// Game Flag, its missing look, and the Easter egg nests that work the same way.
pub const FLAG: u16 = 1622;
const FLAG_GONE: u16 = 1624;
pub const NEST: u16 = 5992;
const NEST_EMPTY: u16 = 5994;
/// The sheets a carried flag (item 1648) or egg (5992) is drawn from.
pub const CARRIED_SHEETS: [u16; 2] = [1648, NEST];
const MUSIC: &str = "audio/mp3/battle_theme_loop.mp3";

/// The avatar's m_battleTeam (+0x2a5), m_battleFlagInHand (+0x2a6) and m_battleScore.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Member {
    pub team: u8,
    pub flag: u8,
    pub score: i32,
}
impl Default for Member {
    fn default() -> Self {
        Self { team: NO_TEAM, flag: NO_TEAM, score: 0 }
    }
}
impl Member {
    /// OnSpawn: `battle`, `bflag` and `bscore` tell a newcomer about a battle under way.
    /// Flag and score only count for an avatar with a team.
    pub fn spawned(field: impl Fn(&'static [u8]) -> Option<i32>) -> Self {
        field(b"battle").map_or_else(Self::default, |team| Self {
            team: team as u8,
            flag: field(b"bflag").map_or(NO_TEAM, |flag| flag as u8),
            score: field(b"bscore").unwrap_or(0),
        })
    }
    /// Flags and eggs on the ground (1626, 5996) are for players with a team and free hands.
    pub fn may_take(self, item: u16) -> bool {
        !matches!(item, 1626 | 5996) || self.team != NO_TEAM && self.flag == NO_TEAM
    }
}

/// GameLogicComponent::m_battleStatus.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Battle {
    pub active: bool,
    pub name: String,
    pub teams: u8,
    pub scores: [i32; 4],
    quiet: bool,
}

/// What a message asks of the session.
#[derive(Debug, Default, PartialEq)]
pub struct Reply {
    pub line: Option<String>,
    pub sound: Option<(&'static str, [f32; 2])>,
    /// Start the music at this file, or stop it (`Some(None)`).
    pub music: Option<Option<&'static str>>,
    /// A tile or carried item changed, so its picture may have to be loaded.
    pub redraw: bool,
}

/// BattleGetTeamColor 140635d80, as red, green, blue.
pub fn team_color(team: u8) -> [u8; 4] {
    match team {
        0 => [252, 0, 0, 255],
        1 => [7, 127, 255, 255],
        2 => [252, 195, 0, 255],
        3 => [191, 0, 252, 255],
        _ => [128, 128, 128, 255],
    }
}
/// BattleTeamColorCode 140635dc0.
fn code(team: u8) -> &'static str {
    match team {
        0 => "`4",
        1 => "`1",
        2 => "`6",
        3 => "`#",
        _ => "`b",
    }
}
/// BattleTeamName 140635e40, coloured.
fn team_name(team: u8) -> &'static str {
    match team {
        0 => "`4Red Rabbits``",
        1 => "`1Blue Bombers``",
        2 => "`6Yellow Yaks``",
        3 => "`#Purple Penguins``",
        _ => "`bSpooky Skulls``",
    }
}

/// The team byte of a team tile (extra kind 16).
pub fn tile_team(tile: &Tile) -> Option<u8> {
    match &tile.extra {
        Some(TileExtra::Known { kind: 16, bytes }) => bytes.first().copied(),
        _ => None,
    }
}
/// 5.63 DrawTile 140462a10: team tiles take their team's colour, the egg ones do not.
pub fn tile_tint(tile: &Tile) -> Option<[u8; 4]> {
    let team = tile_team(tile).filter(|&team| team < 5)?;
    (!matches!(tile.foreground, 5992 | 5994 | 5996 | 5998 | 6000)).then(|| team_color(team))
}

fn points(count: i32) -> Option<String> {
    match count {
        1 => Some(" scored a point!``".into()),
        -1 => Some(" lost a point!``".into()),
        2.. => Some(format!(" scored {count} points!``")),
        ..=-2 => Some(format!(" lost {} points!``", -count)),
        0 => None,
    }
}

impl Battle {
    /// Packet 27: the avatar joins `team` with no points and empty hands.
    pub fn join(players: &mut Players, net_id: i32, team: i32) -> Reply {
        let mut reply = Reply::default();
        let Some(player) = players.actors.get_mut(&net_id) else { return reply };
        reply.redraw = player.extra.battle.team != team as u8;
        player.extra.battle = Member { team: team as u8, ..Default::default() };
        let local = players.local_id == Some(net_id);
        let name = &players.actors[&net_id].name;
        reply.line = Some(match (team < 4, local) {
            (true, true) => format!("You joined the {}!", team_name(team as u8)),
            (true, false) => format!("{name} joined the {}!", team_name(team as u8)),
            (false, true) => "You joined the game!".into(),
            (false, false) => format!("{name} joined the game!"),
        });
        reply
    }

    /// Packet 28. `value` is the int at +0x30, `extra` the one at +0x14.
    pub fn event(
        players: &mut Players,
        world: &mut World,
        (event, net_id, value, extra): (i32, i32, i32, i32),
        data: &[u8],
    ) -> Reply {
        let mut reply = Reply::default();
        let Players { battle, actors, local_id, .. } = players;
        let local = *local_id;
        match event {
            0 => {
                let Some(state) = Self::read(data) else { return reply };
                *battle = Self { quiet: value & 0x80 != 0, ..state };
                if value & 0x40 == 0 {
                    reply.music = Some(Some(MUSIC));
                }
                return reply;
            }
            7 => {
                // OnCountdownStart's score; going down sounds like a mistake.
                if local != Some(net_id) {
                    return reply;
                }
                if let Some(player) = actors.get_mut(&net_id) {
                    let old = std::mem::replace(&mut player.extra.countdown.1, value);
                    let file = if old > value { "audio/bleep_fail.wav" } else { "audio/getpoint.wav" };
                    reply.sound = Some((file, player.center_point()));
                }
                return reply;
            }
            _ if !battle.active => return reply,
            _ => {}
        }
        let loud = !battle.quiet;
        let playing = local
            .and_then(|id| actors.get(&id))
            .filter(|p| p.extra.battle.team != NO_TEAM)
            .map(Player::center_point);
        let scored = playing.filter(|_| value > 0).map(|at| ("audio/getpoint.wav", at));
        match event {
            1 => {
                for player in actors.values_mut() {
                    (player.extra.battle.team, player.extra.battle.flag) = (NO_TEAM, NO_TEAM);
                }
                battle.active = false;
                reply.music = Some(None);
                reply.redraw = true;
            }
            2 => {
                let Some(player) = actors.get_mut(&net_id) else { return reply };
                let member = &mut player.extra.battle;
                member.score = member.score.wrapping_add(value);
                reply.line = points(value)
                    .filter(|_| loud)
                    .map(|text| format!("{}{}{text}", code(member.team), player.name));
                reply.sound = scored;
            }
            3 => {
                let Some(score) = battle.scores.get_mut(extra as usize) else { return reply };
                *score = score.wrapping_add(value);
                reply.line = points(value)
                    .filter(|_| loud)
                    .map(|text| format!("{}{text}", team_name(extra as u8)));
                reply.sound = scored;
            }
            4 => {
                let Some(tile) = world.tiles.get_mut(value as usize) else { return reply };
                let (Some(team), Some(player)) = (tile_team(tile), actors.get(&net_id)) else { return reply };
                let name = &player.name;
                let line = match tile.foreground {
                    FLAG if team == 4 => format!("`b{name} got the flag!``"),
                    FLAG => {
                        let own = code(player.extra.battle.team);
                        format!("{own}{name}`` got the {} Flag!", team_name(team))
                    }
                    NEST => format!("{}{name} got an egg!``", code(team)),
                    _ => return reply,
                };
                tile.foreground = if tile.foreground == FLAG { FLAG_GONE } else { NEST_EMPTY };
                let width = world.width as usize;
                let at = [value as usize % width, value as usize / width].map(|v| v as f32 * 32. + 16.);
                reply.line = loud.then_some(line);
                reply.sound = Some(("audio/balloon.wav", at));
                reply.redraw = true;
            }
            5 if net_id == -1 => {
                reply.line = match value {
                    4 => Some("The flag was returned!``".to_owned()),
                    5 => Some("An egg was returned!``".to_owned()),
                    ..4 => Some(format!("The {} Flag was returned!", team_name(value as u8))),
                    _ => None,
                }
                .filter(|_| loud);
            }
            5 => {
                let Some(player) = actors.get_mut(&net_id) else { return reply };
                let (name, member) = (&player.name, player.extra.battle);
                let own = code(member.team);
                let flag = value as u8;
                let line = if i32::from(member.team) == value {
                    match value {
                        4 => Some(format!("`b{name} returned the flag!``")),
                        5 => Some(format!("`b{name} returned an egg!``")),
                        ..4 => Some(format!("{own}{name}`` returned the {} Flag!", team_name(flag))),
                        _ => None,
                    }
                } else {
                    player.extra.battle.flag = flag;
                    reply.redraw = true;
                    let verb = if extra == 1 { "captured" } else { "dropped" };
                    Some(match (value, member.flag) {
                        (4, _) => format!("`b{name} got the flag!``"),
                        (5, _) => format!("`b{name} got an egg!``"),
                        (..4, _) => format!("{own}{name}`` got the {} Flag!", team_name(flag)),
                        (_, 4) => format!("`b{name} {verb} the flag!``"),
                        (_, 5) => format!("`b{name} {verb} an egg!``"),
                        (_, held) => format!("{own}{name}`` {verb} the {} Flag!", team_name(held)),
                    })
                };
                reply.line = line.filter(|_| loud);
                reply.sound = (value != 0xff).then(|| ("audio/balloon.wav", player.center_point()));
            }
            6 => {
                if let Some(player) = actors.get_mut(&net_id) {
                    (player.extra.battle.team, player.extra.battle.flag) = (NO_TEAM, NO_TEAM);
                    reply.redraw = true;
                }
            }
            _ => {}
        }
        reply
    }

    /// Name (u16 length), seconds left, team count and one score per team.
    fn read(data: &[u8]) -> Option<Self> {
        let length = usize::from(u16::from_le_bytes(data.get(..2)?.try_into().ok()?));
        let name = String::from_utf8_lossy(data.get(2..2 + length)?).into_owned();
        let rest = &data[2 + length..];
        let teams = *rest.get(4)?;
        let mut scores = [0; 4];
        for (i, score) in scores.iter_mut().enumerate().take(teams.into()) {
            *score = i32::from_le_bytes(rest.get(5 + i * 4..9 + i * 4)?.try_into().ok()?);
        }
        (teams <= 4).then_some(Self { active: true, name, teams, scores, quiet: false })
    }

    /// UpdateHighScores 140637020: the best three, the later avatar first on equal points.
    fn leaders(players: &Players) -> Vec<&Player> {
        let mut list: Vec<_> =
            players.actors.values().rev().filter(|p| p.extra.battle.team != NO_TEAM).collect();
        list.sort_by_key(|p| std::cmp::Reverse(p.extra.battle.score));
        list.truncate(3);
        list
    }
}

/// White text with the native 2 px shadow.
fn text(c: &mut Canvas, res: &Resources, value: &str, at: [f32; 2], height: f32, color: [u8; 4]) {
    let (font, scale) = res.font(height);
    c.text_with_shadow(font, value, at[0], at[1], scale, color, Some(([0, 0, 0, 150], [2., 2.])));
}

/// RenderBattleScores 140636110: bottom left above the quick slots, built upwards.
/// `panel` is the top of the open inventory panel in canvas pixels.
pub fn draw_scores(c: &mut Canvas, res: &Resources, players: &Players, panel: f32) {
    let battle = &players.battle;
    let (true, Some(local)) = (battle.active, players.local()) else { return };
    let (sx, sy) = (c.width as f32 / 1024., c.height as f32 / 768.);
    let height = c.height as f32 / 15.;
    let step = height + 5. * sy;
    // Two grab bars (76) and the quick slots (150) of the 1152-high layout.
    let mut y = panel + (186. - 226.) * c.height as f32 / 1152.;
    text(c, res, &battle.name, [10. * sx, y - height * 0.5], height, [255; 4]);
    y -= step;
    if battle.teams != 0 {
        y -= step * 0.25;
        for team in (0..usize::from(battle.teams)).rev() {
            if let Some(icons) = res.textures.get(ICONS) {
                let dst = Rect { x: 20. * sx, y: y + 8. * sx, w: 32. * sx, h: 32. * sy };
                c.blit(icons, icon(team as u8), dst, [255; 4], false);
            }
            text(c, res, &battle.scores[team].to_string(), [56. * sx, y], height, [255; 4]);
            y -= step;
        }
        return;
    }
    let (font, scale) = res.font(height);
    let right = font.text_width("000", scale);
    let mut row = |player: &Player| {
        let score = player.extra.battle.score.to_string();
        let (font, scale) = res.font(height);
        let width = font.text_width(&score, scale);
        text(c, res, &score, [right - width, y - height * 0.5], height, [255; 4]);
        text(c, res, &player.name, [right + 8. * sx, y - height * 0.25], height * 0.5, [255; 4]);
        y -= step;
    };
    let leaders = Battle::leaders(players);
    if local.extra.battle.team != NO_TEAM && !leaders.iter().any(|p| p.net_id == local.net_id) {
        row(local);
    }
    for player in leaders.into_iter().rev() {
        row(player);
    }
}

/// The 16 px cell of a team icon.
pub fn icon(team: u8) -> Rect {
    Rect { x: f32::from(team) * 16., y: 0., w: 16., h: 16. }
}

/// AvatarRenderer HUD clock (5.43 140a85000): a countdown with its score, or the race time.
fn clock_text(player: &Player, now: Duration) -> Option<(String, [u8; 4])> {
    let (left, score) = player.extra.countdown;
    if left > 0. {
        let ms = (left * 1000.) as u32;
        let seconds = ms / 1000;
        let mut out = format!("{:02}.{:02}", seconds % 60, ms / 10 % 100);
        if seconds >= 60 {
            out.insert_str(0, &format!("{}:", seconds / 60));
        }
        if score >= 0 {
            out.push_str(&format!("  Score: {score}"));
        }
        let red = ms < 5000 && ms / 500 & 1 != 0 || ms < 2000 && ms / 100 & 1 != 0;
        return Some((out, if red { [255, 0, 0, 255] } else { [255; 4] }));
    }
    let ms = now.saturating_sub(player.race_start?).as_millis();
    let out = format!("{}:{:02}.{:02}", ms / 60000, ms / 1000 % 60, ms / 10 % 100);
    Some((out, [255; 4]))
}

pub fn draw_clock(c: &mut Canvas, res: &Resources, players: &Players, panel: f32) {
    let Some((value, color)) = players.local().filter(|p| !p.extra.pet_battle).and_then(|p| clock_text(p, players.visual_time)) else {
        return;
    };
    let height = c.height as f32 / 10.;
    // One grab bar (38) and the quick slots (150).
    let y = panel + (186. - 188.) * c.height as f32 / 1152. - height;
    text(c, res, &value, [c.width as f32 * 0.4, y], height, color);
}

#[cfg(test)]
#[path = "battle_tests.rs"]
mod tests;
