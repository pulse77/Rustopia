// SPDX-License-Identifier: MIT
//! The windows only the player may answer: the login rules, and the captchas `onShowCaptcha`
//! (`140573090`) opens. A captcha is either an ordinary server dialog with a typed answer or the
//! slider puzzle (`140731a80`, `1407145d0`, window `140c64ae0`, release `140c60270`, reply
//! `140749720`).
//!
//! This module shows a captcha and passes on what the player did. It must never work out,
//! suggest, prefill or log an answer. A reply needs a [`PlayerPointer`], which can be made only
//! from the game window's own mouse, so `control.rs` and `mcp.rs` have no way to send one.
//! Addresses are in the 5.63 runtime dump. "5.43" marks what was read only there.
use crate::{
    assets::{TextureData, decode_texture},
    dialog_view::wrap,
    network::wire::Variant,
    render::{Canvas, Rect, Resources, WHITE},
};
use bevy::prelude::{ButtonInput, MouseButton, Window};
use std::sync::{Mutex, mpsc};

/// The dialog whose OK stores `user_accepted_rules` (`1407433a1`).
pub const RULES: &str = "login_page_rules_ui";
const COMMAND: &str = "add_puzzle_captcha";
const TRACK: &str = "interface/gui_puzzle_scroll_track.rttex";
const HANDLE: &str = "interface/gui_puzzle_scroll_bar.rttex";
/// Sheets the window needs besides the two downloaded pictures.
pub const ART: [&str; 2] = [TRACK, HANDLE];
const TITLE: &str = "Solve the Puzzle!";
const HELP: &str = "Slide to position the `2Puzzle Piece`` in the missing space! Release to submit your answer.";
/// `140c604bc`, shown when the connection is gone at the release.
pub const TOO_LATE: &str =
    "`4You are too late, you have to answer quickly``,\n          Please go back and try again.";
/// Where the handle stands when the window opens (`140714c81`), whatever the pictures show.
const START: f32 = 0.1;
/// `140c6668a` and `140c66719`: how far the handle goes, in parts of the track.
const RANGE: (f32, f32) = (0.075, 0.9);
const FILL: [u8; 4] = [0x27, 0x7d, 0x9f, 0xa0];
const BORDER: [u8; 4] = [0x87, 0xb8, 0xcc, 0xff];
const FADE: f32 = 0.3;

/// The player's mouse in this frame. The fields are private and [`PlayerPointer::read`] is the
/// only constructor: code without the game window cannot make one.
pub struct PlayerPointer {
    at: Option<[f32; 2]>,
    pressed: bool,
    released: bool,
}

impl PlayerPointer {
    /// `None` while another window has the focus.
    pub fn read(focused: bool, cursor: Option<bevy::math::Vec2>, mouse: &ButtonInput<MouseButton>) -> Option<Self> {
        focused.then(|| Self {
            at: cursor.map(|p| [p.x, p.y]),
            pressed: mouse.just_pressed(MouseButton::Left),
            released: !mouse.pressed(MouseButton::Left),
        })
    }
}

/// One picture of the puzzle: `http://host/path`, port 80 (`140545620`).
pub struct Picture {
    pub host: String,
    pub path: String,
}

type Pictures = Result<[TextureData; 2], String>;

struct Puzzle {
    id: String,
    stage: Stage,
}

enum Stage {
    Loading(Mutex<mpsc::Receiver<Pictures>>),
    Shown(Box<Shown>),
}

struct Shown {
    picture: TextureData,
    piece: TextureData,
    progress: f32,
    /// Pointer x at the last move, while the player holds the handle.
    grab: Option<f32>,
    opened: Option<f32>,
    /// Where the last frame put things. Nothing can be grabbed before the window was drawn.
    layout: Option<Layout>,
}

/// Whether the open server dialog is a captcha.
#[derive(Default, PartialEq)]
enum Asked {
    #[default]
    No,
    Coming,
    Open,
}

#[derive(Default)]
pub struct LoginPrompts {
    puzzle: Option<Puzzle>,
    captcha_dialog: Asked,
    /// The player pressed the mouse in this frame.
    clicked: bool,
    /// `user_accepted_rules`. No 5.63 code was found that reads it.
    pub rules_accepted: bool,
}

/// What the player's release of the handle leads to.
pub enum Release {
    /// The dialog reply, for a type 2 packet.
    Send(String),
    /// Not connected any more: show [`TOO_LATE`].
    TooLate,
}

impl LoginPrompts {
    /// Handles `onShowCaptcha`. Returns the text of a captcha that is an ordinary dialog, for the
    /// caller to open like `OnDialogRequest`. `fetch` downloads one picture and runs on a thread.
    pub fn receive(
        &mut self,
        name: &[u8],
        args: &[Option<Variant>],
        fetch: impl Fn(&Picture) -> Result<Vec<u8>, String> + Send + 'static,
    ) -> Result<Option<Vec<u8>>, String> {
        if matches!(name, b"OnDialogRequest" | b"OnCardBattleDialogRequest") {
            let captcha = self.captcha_dialog == Asked::Coming;
            self.captcha_dialog = if captcha { Asked::Open } else { Asked::No };
        }
        if name != b"onShowCaptcha" {
            return Ok(None);
        }
        let Some(Some(Variant::String(text))) = args.first() else { return Ok(None) };
        if text.is_empty() {
            return Ok(None);
        }
        let line = String::from_utf8_lossy(text.split(|&b| b == b'\n').next().unwrap_or_default());
        let fields: Vec<&str> = line.trim_end_matches('\r').split('|').collect();
        if fields[0] != COMMAND {
            self.captcha_dialog = Asked::Coming;
            return Ok(Some(text.clone()));
        }
        // The original does not check the count.
        let [_, picture, piece, host, id, ..] = fields[..] else {
            return Err("the puzzle captcha lacks a field".into());
        };
        let wanted = [picture, piece].map(|path| Picture { host: host.into(), path: path.into() });
        let (sender, pictures) = mpsc::channel();
        std::thread::spawn(move || {
            // The original starts the second download when the first is done.
            let load = |picture: &Picture| decode_texture(&fetch(picture)?);
            let both = load(&wanted[0]).and_then(|first| Ok([first, load(&wanted[1])?]));
            let _ = sender.send(both);
        });
        // A new puzzle replaces the old one.
        self.puzzle = Some(Puzzle { id: id.into(), stage: Stage::Loading(Mutex::new(pictures)) });
        Ok(None)
    }

    /// The puzzle covers the game from the server's call on, also while its pictures load.
    pub fn open(&self) -> bool {
        self.puzzle.is_some()
    }

    /// Disconnect, world change and pause menu (`140c75aa0`). Sends nothing.
    pub fn close(&mut self) {
        self.puzzle = None;
        self.captcha_dialog = Asked::No;
        self.clicked = false;
    }

    /// Takes finished downloads. True when the window changed.
    pub fn tick(&mut self) -> Result<bool, String> {
        let Some(puzzle) = &mut self.puzzle else { return Ok(false) };
        let Stage::Loading(pictures) = &puzzle.stage else { return Ok(false) };
        let received = pictures.lock().ok().map(|receiver| receiver.try_recv());
        let [picture, piece] = match received {
            Some(Err(mpsc::TryRecvError::Empty)) => return Ok(false),
            Some(Ok(Ok(pictures))) => pictures,
            // The cause can hold the server's path, so it is left out.
            _ => {
                self.puzzle = None;
                return Err("The puzzle's pictures could not be loaded.".into());
            }
        };
        let shown = Shown { picture, piece, progress: START, grab: None, opened: None, layout: None };
        puzzle.stage = Stage::Shown(Box::new(shown));
        Ok(true)
    }

    /// The player's mouse, once a frame while [`Self::open`] or a server dialog is open. A
    /// release of the handle submits its position, as in the original (`140cb1a00`).
    pub fn pointer(&mut self, pointer: &PlayerPointer, connected: bool) -> Option<Release> {
        self.clicked = pointer.pressed;
        let puzzle = self.puzzle.as_mut()?;
        let Stage::Shown(shown) = &mut puzzle.stage else { return None };
        let layout = shown.layout?;
        if let (true, Some([x, y])) = (pointer.pressed, pointer.at) {
            shown.grab = layout.grip(shown.progress).contains(x, y).then_some(x);
        }
        if let (Some(last), Some([x, _])) = (shown.grab, pointer.at) {
            // `140cb2550`
            let moved = shown.progress + (x - last) / layout.track.w;
            shown.progress = moved.clamp(RANGE.0, RANGE.1);
            shown.grab = Some(x);
        }
        if shown.grab.is_none() || !pointer.released {
            return None;
        }
        // The piece's left edge in parts of the picture's width.
        let place = (layout.piece(shown.progress).x - layout.picture.x) / layout.picture.w;
        let id = std::mem::take(&mut puzzle.id);
        self.puzzle = None;
        Some(if connected { Release::Send(reply(place, &id)) } else { Release::TooLate })
    }

    /// The window lost the focus: the handle stays where it is and nothing is sent.
    pub fn let_go(&mut self) {
        self.clicked = false;
        if let Some(Puzzle { stage: Stage::Shown(shown), .. }) = &mut self.puzzle {
            shown.grab = None;
        }
    }

    /// Whether the open dialog `name` may be answered now. The rules and a captcha need a mouse
    /// press by the player in this frame; it counts once.
    pub fn may_answer(&mut self, name: &str) -> bool {
        let clicked = std::mem::take(&mut self.clicked);
        clicked || name != RULES && self.captcha_dialog != Asked::Open
    }

    /// The dialog `name` was answered with OK. Cancel must not call this.
    pub fn answered(&mut self, name: &str) {
        self.rules_accepted |= name == RULES;
    }

    pub fn draw(&mut self, c: &mut Canvas, res: &Resources, now: f32) {
        let Some(puzzle) = &mut self.puzzle else { return };
        let (w, h) = (c.width as f32, c.height as f32);
        let Stage::Shown(shown) = &mut puzzle.stage else {
            c.rect(Rect { x: 0., y: 0., w, h }, [0, 0, 0, 178]);
            return;
        };
        let alpha = ((now - *shown.opened.get_or_insert(now)) / FADE).clamp(0., 1.);
        let fade = |colour: [u8; 4]| {
            let [r, g, b, a] = colour;
            [r, g, b, (f32::from(a) * alpha) as u8]
        };
        c.rect(Rect { x: 0., y: 0., w, h }, fade([0, 0, 0, 178]));

        let panel_w = w * 0.6;
        let (title_font, mut title_scale) = res.font(50.);
        let title_w = title_font.text_width(TITLE, title_scale);
        let title_h = f32::from(title_font.line_height) * title_scale;
        let (help_font, help_scale) = res.font(30.);
        // `wrap` measures with the big font.
        let measure = 30. / res.big.line_height as f32;
        let help = wrap(res, HELP, measure, (panel_w - map_x(20., w)) * 0.94);
        let help_h = 30. * help.lines().count() as f32;
        let bar = res.textures.get(HANDLE).map_or([1., 1.], size);
        let layout = Layout::new([w, h], size(&shown.picture), size(&shown.piece), bar, title_h, help_h);
        if title_w > layout.picture.w {
            title_scale *= (panel_w * 0.9 / title_w).min(1.);
        }

        let Rect { x, y, w, h } = layout.panel;
        c.rect(Rect { x: x + 3., y: y + 3., w: w - 10., h: h - 10. }, fade(FILL));
        if let Some(edge) = res.textures.get("game/gui_box_white.rttex") {
            crate::world_hud::frame(c, edge, layout.panel, fade(BORDER), 1.);
        }
        let [x, y] = layout.title;
        c.text(title_font, TITLE, x, y, title_scale, fade(WHITE), true);
        c.texture(&shown.picture, layout.picture, fade(WHITE));
        if let Some(track) = res.textures.get(TRACK) {
            c.texture(track, layout.track, fade(WHITE));
        }
        if let Some(handle) = res.textures.get(HANDLE) {
            c.texture(handle, layout.handle(shown.progress), fade(WHITE));
        }
        c.texture(&shown.piece, layout.piece(shown.progress), fade(WHITE));
        let [x, y] = layout.help;
        for (row, line) in help.lines().enumerate() {
            c.text(help_font, line, x, y + 30. * row as f32, help_scale, fade(WHITE), true);
        }
        shown.layout = Some(layout);
    }
}

fn size(texture: &TextureData) -> [f32; 2] {
    [texture.original_width.max(1) as f32, texture.original_height.max(1) as f32]
}
fn map_x(v: f32, w: f32) -> f32 {
    (v * w).trunc() / 480.
}
fn map_y(v: f32, h: f32) -> f32 {
    (v * h).trunc() / 320.
}

/// EntitySetScaleBySize with both flags set: a wide picture keeps the width, a tall one the height.
fn fit([w, h]: [f32; 2], to: [f32; 2]) -> [f32; 2] {
    let aspect = w / h;
    if aspect <= 1. { [aspect * to[1], to[1]] } else { [to[0], to[0] / aspect] }
}

/// Canvas positions of the window's parts (`140c64ae0`).
#[derive(Clone, Copy)]
struct Layout {
    panel: Rect,
    title: [f32; 2],
    picture: Rect,
    track: Rect,
    handle: [f32; 2],
    piece: [f32; 2],
    help: [f32; 2],
    /// The handle can also be grabbed this far to its left and right.
    reach: f32,
}

impl Layout {
    fn new(
        [w, h]: [f32; 2],
        picture: [f32; 2],
        piece: [f32; 2],
        bar: [f32; 2],
        title_h: f32,
        help_h: f32,
    ) -> Self {
        let wide = w > 1400.;
        let (full_w, full_h) = (w * 0.6, h * if wide { 0.4 } else { 0.47 });
        let inner = full_w - map_x(20., w);
        let mut shown = fit(picture, [inner * 0.99, full_h * 0.63]);
        // Our addition: where the original's size would leave the screen, the picture shrinks.
        let parts = 1.2 + 0.35 * piece[1] / picture[1];
        let most = (h - 20. - title_h - help_h) / parts;
        let shrunk = shown[1] > most;
        if shrunk {
            shown = [shown[0] * most / shown[1], most];
        }
        let wide_part = if shrunk { inner } else { shown[0] };
        let scale = [shown[0] / picture[0], shown[1] / picture[1]];
        let piece = [piece[0] * scale[0], piece[1] * scale[1]];
        let handle = fit(bar, [shown[1] * 0.2; 2]);
        let x = (w - full_w) * 0.5;
        let y = h * 0.5 - full_h * if wide { 0.5 } else { 0.25 } - piece[1] * 0.6;
        let tall = piece[1] * 0.35 + shown[1] + title_h + handle[1] + help_h;
        let y = y.min(h - tall - 10.).max(10.);
        let (left, top) = (x + map_x(10., w), y + map_y(10., h));
        let picture = Rect {
            x: left,
            y: y + map_y(10., h) * 1.6 + title_h,
            w: shown[0],
            h: shown[1],
        };
        let track = Rect {
            x: left,
            y: picture.y + shown[1] * 1.05,
            w: if shrunk { shown[0] } else { inner * 0.99 },
            h: full_h * 0.15,
        };
        Self {
            panel: Rect {
                x,
                y,
                w: wide_part * 1.08,
                h: tall,
            },
            title: [left, top],
            picture,
            track,
            handle,
            piece,
            help: [x + map_x(10., w) * 0.9, track.y + handle[1] + shown[1] * 0.05],
            reach: inner * 0.45,
        }
    }
    fn handle(&self, progress: f32) -> Rect {
        let [w, h] = self.handle;
        let x = self.track.x + progress * self.track.w - w * 0.5;
        Rect { x, y: self.track.y + (self.track.h - h) * 0.5, w, h }
    }
    fn grip(&self, progress: f32) -> Rect {
        let r = self.handle(progress);
        Rect { x: r.x - self.reach, w: r.w + self.reach * 2., ..r }
    }
    /// The piece hangs on the handle, level with the picture.
    fn piece(&self, progress: f32) -> Rect {
        let [w, h] = self.piece;
        let x = self.handle(progress).x - self.picture.h * 0.1;
        Rect { x, y: self.picture.y, w, h }
    }
}

/// `140749e77`..`14074a339`: both values share one line of the ordinary dialog reply.
fn reply(place: f32, id: &str) -> String {
    format!(
        "action|dialog_return\ndialog_name|puzzle_captcha_submit\ncaptcha_answer|{}|CaptchaID|{id}\n",
        general(place)
    )
}

/// A float as a C++ stream writes it (`140712dc0`): six significant digits, no trailing zeros.
fn general(value: f32) -> String {
    let short = |text: String| match text.contains('.') {
        true => text.trim_end_matches('0').trim_end_matches('.').to_string(),
        false => text,
    };
    let scientific = format!("{value:.5e}");
    let Some((digits, power)) = scientific.split_once('e') else { return scientific };
    match power.parse::<i32>() {
        Ok(power @ -4..=5) => short(format!("{value:.*}", (5 - power) as usize)),
        Ok(power) => {
            let sign = if power < 0 { '-' } else { '+' };
            format!("{}e{sign}{:02}", short(digits.into()), power.abs())
        }
        Err(_) => scientific,
    }
}

#[cfg(test)]
#[path = "login_prompts_tests.rs"]
mod tests;
