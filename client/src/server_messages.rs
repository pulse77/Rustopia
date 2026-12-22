// SPDX-License-Identifier: MIT
//! Things the server puts on the screen by name: the mission and boss timer, the storyline
//! figures and message, NPC lines over a tile, and tutorial hands.
//! Addresses are in the 5.63 runtime dump. "5.43" marks what was read only there.
use crate::avatar::Camera;
use crate::network::wire::Variant;
use crate::render::{Canvas, Rect, Resources};
use std::time::Duration;

const WHITE: [u8; 4] = [255; 4];
/// 5.63 `14042bdb0`: cells of 128.
pub const ARROW: &str = "interface/tutorial/tut_arrow.rttex";
const SELECT: &str = "game/inv_select.rttex";
/// TextObject::TextObject `140449b80`: fill and edge of an NPC line.
pub const NPC_COLORS: (u32, u32) = (0x9f7d27ff, 0xfbe3a5ff);
/// TextManager::UpdateObjectToTilePos `14044ad90`: the Pineapple Guzzler has its own.
const GUZZLER: u16 = 0x2aac;
const GUZZLER_COLORS: (u32, u32) = (0x7e1e84ff, 0xd733e1ff);
/// OnUpdateThanksGivingBossUI `140563360` does nothing for an older server.
const BOSS_PROTOCOL: u32 = 0xb3;
/// Rewrite resource policy, not a native limit.
const MAX_ARROWS: usize = 64;

struct Npc {
    tile: usize,
    text: String,
    born: Duration,
    end: Duration,
    /// Stays until OnClearNPCMessage.
    keep: bool,
}

struct Arrow {
    name: Vec<u8>,
    degrees: i32,
    outlined: bool,
    tile: usize,
}

#[derive(Default)]
pub struct ServerMessages {
    /// When the count reaches zero.
    timer: Option<Duration>,
    extra: String,
    /// Ship, crew and reputation.
    stats: Option<[i32; 3]>,
    npc: Option<Npc>,
    arrows: Vec<Arrow>,
    last_line: Vec<u8>,
}

/// The original reads the four stored bytes whatever the type; a missing value is zero.
fn number(value: Option<&Variant>) -> i32 {
    match value {
        Some(Variant::Int(v)) => *v,
        Some(Variant::UInt(v)) => *v as i32,
        _ => 0,
    }
}

fn bytes(value: Option<&Variant>) -> &[u8] {
    match value {
        Some(Variant::String(v)) => &v[..v.len().min(4096)],
        _ => &[],
    }
}

fn string(value: Option<&Variant>) -> String {
    String::from_utf8_lossy(bytes(value)).into_owned()
}

/// UpdateTimer `1407714e0`.
pub fn clock(left: Duration) -> String {
    let s = left.as_secs();
    format!("{:02}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60)
}

/// The table built at `1400213d0`: the last entry the health does not exceed.
pub fn boss_text(health: u32) -> String {
    let color = match health {
        0..=40 => "`4",
        41..=60 => "`8",
        61..=80 => "`9",
        _ => "`2",
    };
    format!("{color}Boss Health:{health}%``")
}

/// StorylineUI::AddColorCodeToStats `1407bcf90`.
pub fn stat_text(value: i32) -> String {
    let color = match value {
        i32::MIN..=24 => "`4",
        25..=49 => "`8",
        50..=99 => "`2",
        _ => "`6",
    };
    format!("{color}{value}%``")
}

/// World position an NPC line hangs from: some rows under its tile, by zoom.
pub fn npc_anchor(tile: [usize; 2], height: usize, foreground: u16, zoom: f32) -> [f32; 2] {
    let x = tile[0] as f32 * 32. + 16.;
    if foreground == GUZZLER {
        // The centre of the tile less 16.
        return [x, tile[1] as f32 * 32.];
    }
    let zoom = if zoom == 0. { 0.1 } else { zoom };
    let rows = 2 - (-3. / zoom) as i64;
    let drop = if zoom <= 3. {
        32.
    } else if zoom <= 6. {
        16.
    } else {
        0.
    };
    let y = tile[1] as i64;
    let y = if y < height as i64 - rows { y + rows } else { y };
    [x, y as f32 * 32. + drop]
}

/// HudIndicatorObject::OnRender `140433b40`: how far the hand has backed off, 1 at rest.
/// It nods for two of every six half seconds.
pub fn nod(now: Duration) -> f32 {
    let ms = now.as_millis();
    if ms / 500 % 6 > 1 {
        return 1.;
    }
    let turn = (ms % 500) as f32 / 500. * std::f32::consts::TAU;
    turn.cos() * 0.5 + 0.5
}

/// Centre of the hand from the centre of its tile, in world pixels.
pub fn arrow_offset(degrees: i32, now: Duration) -> [f32; 2] {
    let (sin, cos) = (degrees as f32).to_radians().sin_cos();
    // 16 of nod and half a 128 cell, both at scale 0.3, along (0, 1) turned.
    let away = (16. * nod(now) + 64.) * 0.3;
    [-sin * away, cos * away]
}

impl ServerMessages {
    /// Applies one named call; `args` are its values without the name. Returns a line for
    /// the console if the call writes one. Other names change nothing.
    pub fn receive(
        &mut self,
        name: &str,
        args: &[Option<Variant>],
        now: Duration,
        protocol: u32,
        touch: bool,
    ) -> Option<String> {
        let arg = |i: usize| args.get(i).and_then(Option::as_ref);
        match name {
            // `14055f190`: a second value of zero hides the count but still sets the text.
            "OnSetMissionTimer" => {
                if arg(1).is_some() && number(arg(1)) == 0 {
                    self.timer = None;
                } else {
                    self.start(number(arg(0)) as u32, now);
                }
                self.extra = if arg(1).is_some() { string(arg(2)) } else { String::new() };
            }
            // `14055a8d0`: only the count; the text over it stays.
            "HideTimer" => self.timer = None,
            "OnUpdateThanksGivingBossUI" if protocol >= BOSS_PROTOCOL => {
                let (seconds, health) = (number(arg(0)) as u32, number(arg(1)) as u32);
                if seconds == 0 || health == 0 {
                    self.timer = None;
                    self.extra.clear();
                } else {
                    self.start(seconds, now);
                    self.extra = boss_text(health);
                }
            }
            "OnStorylineStatsUpdate" => {
                self.stats = Some([number(arg(0)), number(arg(1)), number(arg(2))]);
            }
            // StorylineUI::RemoveStorylineUI `1407bdce0`.
            "OnHideDialogMessage" | "OnEndMission" => {
                self.stats = None;
                self.timer = None;
            }
            // `14055f560` -> `140acaa10`: 5.63 no longer draws the 5.43 box with a picture.
            // The text joins the console, unless empty or the same as the last one.
            "OnShowDialogMessage" => {
                let text = bytes(arg(1));
                if !text.is_empty() && text != self.last_line {
                    self.last_line = text.to_vec();
                    return Some(string(arg(1)));
                }
            }
            "OnPersistentNPCMessage" => {
                self.say(number(arg(0)), string(arg(1)), number(arg(2)) == 1, now);
            }
            // `14055bf20`: always stays.
            "OnPersistentNPCMessageInputDependent" => {
                self.say(number(arg(0)), string(arg(if touch { 2 } else { 1 })), true, now);
            }
            "OnClearNPCMessage" => {
                if let Some(npc) = self.npc.as_mut().filter(|n| n.keep) {
                    npc.keep = false;
                    npc.end = now + Duration::from_secs(1);
                }
            }
            // `140562300`: name, angle, outline, target kind, target, error text. A seventh
            // value (an offset) does not fit in a server call.
            "OnTutorialArrow" => {
                let name = bytes(arg(0));
                self.arrows.retain(|a| a.name != name);
                // Only kind 0, a tile index, is followed. The other kinds follow interface
                // parts, items or trees and show no hand here.
                let tile = usize::try_from(number(arg(4)));
                if let (0, Ok(tile), true) = (number(arg(3)), tile, self.arrows.len() < MAX_ARROWS) {
                    self.arrows.push(Arrow {
                        name: name.to_vec(),
                        degrees: number(arg(1)),
                        outlined: number(arg(2)) != 0,
                        tile,
                    });
                }
            }
            "OnClearTutorialArrow" => {
                let name = bytes(arg(0));
                self.arrows.retain(|a| a.name != name);
            }
            "OnClearAllTutorialArrows" => self.arrows.clear(),
            _ => {}
        }
        None
    }

    /// ShowTimer `14076f520` counts from one second more than it was given.
    fn start(&mut self, seconds: u32, now: Duration) {
        self.timer = Some(now + Duration::from_secs(u64::from(seconds) + 1));
    }

    /// TextManager::SetNPCMessage `14044aa60`: there is one NPC line in all.
    fn say(&mut self, tile: i32, text: String, keep: bool, now: Duration) {
        let Ok(tile) = usize::try_from(tile) else {
            self.npc = None;
            return;
        };
        let old = self.npc.take().filter(|n| n.keep || now <= n.end);
        self.npc = Some(Npc {
            tile,
            text,
            born: old.as_ref().map_or(now, |n| n.born),
            end: now + Duration::from_secs(1),
            keep: keep || old.is_some_and(|n| n.keep),
        });
    }

    /// Time left; it stops at zero and stays on screen until hidden (`140771fc0`).
    pub fn time_left(&self, now: Duration) -> Option<Duration> {
        self.timer.map(|end| end.saturating_sub(now))
    }

    pub fn extra_text(&self) -> &str {
        &self.extra
    }

    /// The NPC line: tile, text and alpha. Under a tenth nothing is drawn.
    pub fn npc_line(&self, now: Duration) -> Option<(usize, &str, f32)> {
        let npc = self.npc.as_ref()?;
        let age = now.saturating_sub(npc.born).as_secs_f32();
        let alpha = if age < 0.3 {
            age / 0.3
        } else if npc.keep {
            1.
        } else {
            npc.end.saturating_sub(now).as_secs_f32().min(1.)
        };
        (alpha >= 0.1 && !npc.text.is_empty()).then_some((npc.tile, npc.text.as_str(), alpha))
    }

    /// The hands on tiles of the world.
    pub fn draw_arrows(
        &self,
        c: &mut Canvas,
        res: &Resources,
        camera: &Camera,
        [width, height]: [usize; 2],
        now: Duration,
    ) {
        for arrow in self.arrows.iter().filter(|a| width > 0 && a.tile < width * height) {
            let center = [
                (arrow.tile % width) as f32 * 32. + 16.,
                (arrow.tile / width) as f32 * 32. + 16.,
            ];
            let flipped = arrow.degrees == 270;
            let mut sprite = |name: &str, cell: Option<f32>, at: [f32; 2], scale: f32| {
                let Some(texture) = res.textures.get(name) else { return };
                let w = cell.unwrap_or(texture.original_width as f32);
                let h = cell.unwrap_or(texture.original_height as f32);
                let size = [w * scale * camera.zoom, h * scale * camera.zoom];
                let at = [0, 1].map(|i| (at[i] - camera.origin[i]) * camera.zoom);
                c.blit_rotated(
                    texture,
                    Rect { x: 0., y: 0., w, h },
                    Rect { x: at[0] - size[0] * 0.5, y: at[1] - size[1] * 0.5, w: size[0], h: size[1] },
                    WHITE,
                    flipped,
                    arrow.degrees as f32,
                    at,
                );
            };
            if arrow.outlined {
                let beat = ((now.as_millis() % 300) as f32 / 2000. * std::f32::consts::PI).cos();
                sprite(SELECT, None, [center[0] - 1.6, center[1] - 1.28], 0.3 * 2.5 * beat);
            }
            let off = arrow_offset(arrow.degrees, now);
            sprite(ARROW, Some(128.), [center[0] + off[0], center[1] + off[1]], 0.3);
        }
    }

    /// The count over the quick slots, whose top is `panel`, and the storyline figures.
    pub fn draw_hud(&self, c: &mut Canvas, res: &Resources, panel: f32, now: Duration) {
        let (w, h) = (c.width as f32, c.height as f32);
        // CreateTimerLabel `140768670` and CreateExtraTextOverTimer `140768410`: 20 lines a
        // screen, centred, the text one line higher.
        let line = h / 20.;
        let (font, scale) = res.font(line);
        let mut centred = |text: &str, y: f32| {
            let x = (w - font.text_width(text, scale)) * 0.5;
            c.text(font, text, x.round(), y.round(), scale, WHITE, false);
        };
        if let Some(left) = self.time_left(now) {
            centred(&clock(left), panel - line);
        }
        if !self.extra.is_empty() {
            centred(&self.extra, panel - 2. * line);
        }
        // StorylineUI::ShowStorylinePanel `1407bde20`: 30 lines a screen, 10 between.
        if let Some(stats) = self.stats {
            let line = h / 30.;
            let (font, scale) = res.font(line);
            for (i, (label, value)) in ["Ship", "Crew", "Reputation"].iter().zip(stats).enumerate() {
                let y = h * 0.1 + i as f32 * (line + 10.);
                let text = format!("{label}: {}", stat_text(value));
                c.text(font, &text, 10., y.round(), scale, WHITE, false);
            }
        }
    }
}

/// Box colours of an NPC line over this block.
pub fn npc_colors(foreground: u16) -> (u32, u32) {
    if foreground == GUZZLER { GUZZLER_COLORS } else { NPC_COLORS }
}

#[cfg(test)]
#[path = "server_messages_tests.rs"]
mod tests;
