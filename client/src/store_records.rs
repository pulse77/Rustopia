//! The shop page's less common records: progress bars, custom buttons, labels and movements.
//!
//! Follows 5.43 `StoreMenuAddScrollContent` and `GenericDialogMenu.c`. Checked in 5.63:
//! the page builder 1407b3110, AddTexturedProgressBar 1407373a0, AddTexturedProgressBarWithIcon
//! 1407379d0, AddCustomButton 14071a130, AddLabel 1407ac540, AddEntityAnimation 14071f890 and
//! MoveContentOrigin 140747ef0. No captured page contains these records yet.

use crate::render::{Action, Canvas, Hit, Rect, Resources, WHITE};
use crate::store_details::{Border, DISABLED_AFTER_MS, Icon, dialog_reply, draw_team, pivot, pressable};
use crate::store_motion::Ease;

/// Records kept per page; the rest is ignored.
const MAX_RECORDS: usize = 512;
/// Left edge of the page and of a line a custom button starts (`s_startX`, 140747ff4).
const PAGE_START: f32 = 10.;
const LINE_START: f32 = 5.;
/// Anchor of a progress bar that names none.
const DEFAULT_ANCHOR: &str = "_button_image_button";
const BOX: &str = "game/gui_box_upwhite.rttex";

/// `atof`, but never infinite.
fn float(text: &str) -> f32 {
    let text = text.trim_start();
    let mut end = 0;
    let mut dot = false;
    for (i, c) in text.char_indices() {
        match c {
            '0'..='9' => {}
            '-' | '+' if i == 0 => {}
            '.' if !dot => dot = true,
            _ => break,
        }
        end = i + 1;
    }
    text[..end].parse::<f32>().unwrap_or(0.).clamp(-1e6, 1e6)
}
fn int(text: &str) -> i32 {
    float(text) as i32
}
fn pair(text: &str) -> Option<[f32; 2]> {
    let (x, y) = text.split_once(',')?;
    Some([float(x), float(y.split(',').next().unwrap_or(y))])
}
fn art_path(text: &str) -> String {
    text.trim_start_matches('/').into()
}
fn text(raw: &str) -> String {
    raw.replace("<CR>", "\n")
}
/// Offsets the server writes for a 1024x768 screen (iPadMapX and iPadMapY).
fn ipad([x, y]: [f32; 2], screen: [f32; 2]) -> [f32; 2] {
    [(x * screen[0]).trunc() / 1024., (y * screen[1]).trunc() / 768.]
}

/// `key:value;key:value`. The first of two equal keys counts, and a value ends at the next ':'.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Params(Vec<(String, String)>);
impl Params {
    pub fn parse(text: &str) -> Self {
        let pairs = text.split(';').take(64).filter_map(|pair| {
            let mut parts = pair.split(':');
            Some((parts.next()?.to_string(), parts.next()?.to_string()))
        });
        Self(pairs.collect())
    }
    pub fn get(&self, key: &str) -> Option<&str> {
        self.0.iter().find(|(k, _)| k == key).map(|(_, v)| v.as_str())
    }
    fn float(&self, key: &str, default: f32) -> f32 {
        self.get(key).map_or(default, float)
    }
    fn pair(&self, key: &str, default: [f32; 2]) -> [f32; 2] {
        self.get(key).and_then(pair).unwrap_or(default)
    }
    /// `color:r,g,b,a`; anything shorter leaves the default.
    fn color(&self) -> [u8; 4] {
        let parts: Vec<u8> = self
            .get("color")
            .map(|v| v.split(',').map(|n| int(n).clamp(0, 255) as u8).collect())
            .unwrap_or_default();
        match parts[..] {
            [r, g, b, a, ..] => [r, g, b, a],
            _ => WHITE,
        }
    }
    /// A colour written as one decimal number, 0xBBGGRRAA.
    fn packed(&self, key: &str, default: u32) -> [u8; 4] {
        let [b, g, r, a] =
            self.get(key).and_then(|v| v.trim().parse().ok()).unwrap_or(default).to_be_bytes();
        [r, g, b, a]
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Bar {
    path: String,
    frame: [f32; 2],
    text: String,
    /// Filled part, 0 to 1.
    ratio: f32,
    mode: String,
    size: [String; 2],
    offset: f32,
    cell: [f32; 2],
    fill: f32,
    name: String,
    icon: Option<String>,
    anchor: String,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Button {
    name: String,
    params: Params,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Label {
    text: String,
    params: Params,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Moves {
    Position,
    Scale,
    Size,
}
#[derive(Clone, Copy, Debug, PartialEq)]
enum Finish {
    /// The movement is over and the entity is back where it started. ON_FINISH_DIE and
    /// ON_FINISH_STOP both end that way, because the builder stores the starting value as
    /// `set_value_on_finish` (1407202d9).
    Reset,
    Bounce,
    Repeat,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Animation {
    target: String,
    moves: Moves,
    multiply: [f32; 2],
    add: [f32; 2],
    finish: Finish,
    ease: Ease,
    delay: f32,
    duration: f32,
}
impl Animation {
    fn new(params: &Params) -> Option<Self> {
        Some(Self {
            target: params.get("target").filter(|t| !t.is_empty())?.into(),
            moves: match params.get("type") {
                Some("scale2d") => Moves::Scale,
                Some("size2d") => Moves::Size,
                _ => Moves::Position,
            },
            multiply: params.pair("multiply", [1., 1.]),
            add: params.pair("add", [0., 0.]),
            finish: match params.get("finishType") {
                Some("ON_FINISH_BOUNCE") => Finish::Bounce,
                Some("ON_FINISH_REPEAT") => Finish::Repeat,
                _ => Finish::Reset,
            },
            ease: Ease::named(params.get("interpolationType").unwrap_or("")),
            delay: params.float("startDelay", 0.).max(0.),
            duration: params.float("duration", 1000.),
        })
    }
    /// The value `ms` after the page was filled (InterpolateComponent::OnUpdate 140c91f70).
    fn value(&self, start: [f32; 2], ms: f32) -> [f32; 2] {
        let t = (ms - self.delay) / self.duration;
        // A duration of 0 never starts.
        if self.duration < 1. || t < 0. || (t >= 1. && self.finish == Finish::Reset) {
            return start;
        }
        let mut part = self.ease.at(t.fract());
        if self.finish == Finish::Bounce && t as u64 % 2 == 1 {
            part = 1. - part;
        }
        [0, 1].map(|i| {
            let end = start[i] * self.multiply[i] + self.add[i];
            start[i] + (end - start[i]) * part
        })
    }
    fn endless(&self) -> bool {
        self.finish != Finish::Reset
    }
}

#[derive(Clone, Debug, PartialEq)]
enum Record {
    /// `reset_placement_x`.
    LineStart,
    Bar(Box<Bar>),
    Button(Button),
    Label(Label),
    Animation(Animation),
}

/// Unscaled size of a shop entry, for `scale2d`.
#[derive(Clone, Debug, PartialEq)]
enum Native {
    Size([f32; 2]),
    Sheet { path: String, frames: [f32; 2] },
}
#[derive(Clone, Debug, PartialEq)]
struct Named {
    name: String,
    entry: usize,
    native: Native,
}

/// What a click on a custom button does.
#[derive(Clone, Debug, PartialEq)]
pub enum Click {
    /// A dialog button with this name (OnClickGenericDialogButton).
    Dialog(String),
    /// Text packet for another shop page (OnClickStoreButton).
    Page(String),
    None,
}

/// The records of one page, each with the number of ordinary entries before it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Records {
    list: Vec<(usize, Record)>,
    names: Vec<Named>,
}
impl Records {
    /// Reads one record. `entries` is the number of shop entries read before this one. Call it
    /// for every record: it also remembers what the ordinary entries are called.
    pub fn read(&mut self, f: &[&str], entries: usize) {
        let at = |i: usize| f.get(i).copied().unwrap_or("");
        let record = match at(0) {
            "add_button" if f.len() >= 8 => {
                return self.name(at(1).into(), entries, Native::Size([256., 160.]));
            }
            "add_image_button" if f.len() >= 5 => {
                let name = if at(1).is_empty() {
                    "_image_".into()
                } else {
                    format!("_button_{}", at(1))
                };
                let frames = at(3)
                    .strip_prefix("flag_frames,")
                    .and_then(pair)
                    .filter(|n| n.iter().all(|n| *n >= 1.))
                    .unwrap_or([1., 1.]);
                return self.name(name, entries, Native::Sheet { path: art_path(at(2)), frames });
            }
            "reset_placement_x" => Record::LineStart,
            "add_textured_progress_bar" if f.len() >= 13 => {
                Record::Bar(Box::new(Bar::new(&at, at(7), None, at(15))))
            }
            "add_textured_progress_bar_with_icon" if f.len() >= 15 => {
                Record::Bar(Box::new(Bar::new(&at, "", Some(art_path(at(15))), at(16))))
            }
            "add_custom_button" if f.len() >= 2 => {
                Record::Button(Button { name: at(1).into(), params: Params::parse(at(2)) })
            }
            "add_label" if f.len() >= 3 => {
                Record::Label(Label { text: text(at(1)), params: Params::parse(at(2)) })
            }
            "add_entity_animation" if f.len() >= 2 => {
                match Animation::new(&Params::parse(at(1))) {
                    Some(animation) => Record::Animation(animation),
                    None => return,
                }
            }
            _ => return,
        };
        if self.list.len() < MAX_RECORDS {
            self.list.push((entries, record));
        }
    }
    fn name(&mut self, name: String, entry: usize, native: Native) {
        self.names.push(Named { name, entry, native });
    }
    /// Pictures these records draw.
    pub fn textures(&self) -> Vec<&str> {
        let mut paths = Vec::new();
        for (_, record) in &self.list {
            match record {
                Record::Bar(bar) => {
                    paths.push(bar.path.as_str());
                    paths.extend(bar.icon.as_deref());
                }
                Record::Button(button) => paths.extend(button.image()),
                _ => {}
            }
        }
        paths.retain(|path| !path.is_empty());
        paths
    }
    /// Items shown on icon buttons.
    pub fn item_ids(&self) -> Vec<u16> {
        let buttons = self.list.iter().filter_map(|(_, record)| match record {
            Record::Button(button) => button.item(),
            _ => None,
        });
        buttons.collect()
    }
    /// Whether the page keeps moving `ms` after it was filled.
    pub fn moving(&self, ms: f32) -> bool {
        self.list.iter().any(|(_, record)| match record {
            // One frame more, to draw it back in place.
            Record::Animation(a) => a.endless() || ms < a.delay + a.duration + 100.,
            Record::Button(button) => button.disabled() && ms < DISABLED_AFTER_MS + 100.,
            _ => false,
        })
    }
    /// `index` is the one given to the action in [`Layout::draw`].
    pub fn click(&self, index: usize) -> Click {
        let Some((_, Record::Button(button))) = self.list.get(index) else {
            return Click::None;
        };
        match button.params.get("action").unwrap_or("dialog") {
            "dialog" if !button.name.is_empty() => Click::Dialog(button.name.clone()),
            "store" => button
                .params
                .get("url")
                .and_then(|url| crate::dialog::link_packet("OPENSTORE", url))
                .map_or(Click::None, Click::Page),
            _ => Click::None,
        }
    }
    /// Reply for [`Click::Dialog`]. A shop page has no `end_dialog`, so there is no dialog name.
    pub fn dialog_packet(name: &str) -> Option<String> {
        let clean = !name.is_empty() && name.len() <= 128 && !name.contains(['|', '\n', '\r', '\0']);
        clean.then(|| dialog_reply(name))
    }
    /// Starts laying out a page that is `page` big on a screen of `screen` pixels.
    pub fn layout<'a>(
        &'a self,
        res: &'a Resources,
        page: [f32; 2],
        screen: [f32; 2],
    ) -> Layout<'a> {
        Layout { records: self, res, page, screen, next: 0, items: Vec::new(), animations: Vec::new(), ms: 0. }
    }
}

impl Bar {
    fn new<'a>(
        at: &dyn Fn(usize) -> &'a str,
        mode: &str,
        icon: Option<String>,
        anchor: &str,
    ) -> Self {
        let max = float(at(6));
        Self {
            path: art_path(at(1)),
            frame: [float(at(2)), float(at(3))],
            text: at(4).into(),
            ratio: if max > 0. { (float(at(5)) / max).clamp(0., 1.) } else { 0. },
            mode: mode.into(),
            size: [at(8).into(), at(9).into()],
            offset: float(at(10)),
            cell: [float(at(11)), float(at(12))],
            fill: float(at(13)),
            name: if at(14).is_empty() { "barBG" } else { at(14) }.into(),
            icon,
            anchor: if anchor.is_empty() { DEFAULT_ANCHOR } else { anchor }.into(),
        }
    }
    /// Background rectangle and where the filling starts, measured from its left edge.
    fn place(&self, cursor: [f32; 2], anchor: Rect, page: f32, screen: [f32; 2]) -> (Rect, f32) {
        let usual = 0.54 * anchor.w;
        let mut at = [cursor[0] + 0.225 * anchor.w, cursor[1] - 0.5 * anchor.h];
        let (mut offset, mut fill) = (self.offset * page, self.fill * page);
        let width = match self.mode.as_str() {
            "fixed" => {
                (offset, fill) = (self.offset, self.fill);
                float(&self.size[0])
            }
            "customSizeAndPos" => {
                let [size, place] = [0, 1].map(|i| pair(&self.size[i]).unwrap_or_default());
                at = [cursor[0] + place[0] * anchor.w, cursor[1] + place[1] * anchor.h];
                offset = 0.;
                size[0] * anchor.w
            }
            "relative" => float(&self.size[0]) * usual,
            "pre_icon" => icon_size(screen) * 1.5 * float(&self.size[0]),
            // Follows a list of icons, which shop pages do not have.
            "iconlist" => 0.,
            _ => {
                offset = 0.;
                usual
            }
        };
        let width = width.max(0.);
        let height = if self.cell[0] > 0. { width * self.cell[1] / self.cell[0] } else { 0. };
        (Rect { x: at[0] + offset, y: at[1], w: width, h: height.max(0.) }, fill)
    }
    fn draw(&self, c: &mut Canvas, res: &Resources, r: Rect, fill: f32) {
        let [w, h] = self.cell;
        if let Some(texture) = res.textures.get(&self.path) {
            let mut part = |row: f32, dst: Rect| {
                let src = Rect { x: self.frame[0] * w, y: (self.frame[1] + row) * h, w, h };
                sprite(c, texture, src, dst, WHITE);
            };
            part(0., r);
            // The filling is the next frame, squeezed rather than cut off.
            part(1., Rect { x: r.x + fill, w: r.w * self.ratio, ..r });
        }
        if let Some(icon) = self.icon.as_ref().and_then(|path| res.textures.get(path)) {
            let size = [icon.original_width as f32, icon.original_height.max(1) as f32];
            let side = 1.4 * r.h;
            let scale = side / size[0].max(size[1]).max(1.);
            let at = Rect {
                x: r.x + self.ratio * r.w - 0.2 * r.h,
                y: r.y - 0.2 * r.h,
                w: size[0] * scale,
                h: size[1] * scale,
            };
            c.texture(icon, at, WHITE);
        }
        if !self.text.is_empty() && r.h > 0. {
            let (font, scale) = res.font(r.h * 0.5);
            let x = r.x + (r.w - font.text_width(&self.text, scale)) * 0.5;
            let y = r.y + (r.h - font.line_height as f32 * scale) * 0.5;
            c.text(font, &self.text, x, y, scale, WHITE, true);
        }
    }
}

/// GetIconSize: one and a half lines of 13 to a screen.
fn icon_size(screen: [f32; 2]) -> f32 {
    screen[1] / 13. * 1.5
}
fn sprite(
    c: &mut Canvas,
    texture: &crate::assets::TextureData,
    src: Rect,
    dst: Rect,
    tint: [u8; 4],
) {
    let inside = src.x >= 0.
        && src.y >= 0.
        && src.w > 0.
        && src.h > 0.
        && src.x + src.w <= texture.width as f32
        && src.y + src.h <= texture.height as f32;
    if inside && dst.w > 0. && dst.h > 0. {
        c.blit(texture, src, dst, tint, true);
    }
}

impl Button {
    fn image(&self) -> Option<&str> {
        self.params.get("image").map(|v| v.trim_start_matches('/')).filter(|v| !v.is_empty())
    }
    fn icon(&self) -> Option<Icon> {
        self.params.get("icon").filter(|_| self.image().is_none()).map(|v| Icon::new(int(v)))
    }
    fn item(&self) -> Option<u16> {
        match self.icon() {
            Some(Icon::Item(id)) => Some(id),
            _ => None,
        }
    }
    fn label(&self) -> Option<String> {
        self.params.get("textLabel").filter(|_| self.image().is_none()).map(text)
    }
    fn disabled(&self) -> bool {
        self.params.get("state") == Some("disabled")
    }
    /// One frame of the picture, in its own pixels.
    fn cell(&self) -> [f32; 2] {
        let p = &self.params;
        p.pair("image_size", [p.float("image_size_x", 64.), p.float("image_size_y", 64.)])
    }
    fn text_height(screen: [f32; 2]) -> f32 {
        screen[1] / 15.6
    }
    /// Size before `width` is applied.
    fn native(&self, res: &Resources, screen: [f32; 2]) -> [f32; 2] {
        if self.image().is_some() {
            return self.cell().map(|v| v.max(0.));
        }
        if self.params.get("icon").is_some() {
            return [icon_size(screen); 2];
        }
        let Some(label) = self.label() else { return [0., 0.] };
        let height = Self::text_height(screen);
        let scale = height / f32::from(res.big.line_height).max(1.);
        let lines = label.lines().count().max(1) as f32;
        [res.big.text_width(&label, scale) + 20., height * lines + 20.]
    }
    fn draw(&self, c: &mut Canvas, res: &Resources, r: Rect, screen: [f32; 2]) {
        let mut tint = self.params.color();
        let opacity = self.params.float("opacity", 1.).clamp(0., 1.);
        tint[3] = (f32::from(tint[3]) * opacity) as u8;
        if let Some(path) = self.image() {
            if let Some(texture) = res.textures.get(path) {
                let [w, h] = self.cell();
                let [column, row] = self.params.pair("frame", [0., 0.]);
                sprite(c, texture, Rect { x: column * w, y: row * h, w, h }, r, tint);
            }
        } else if let Some(Icon::Team(team)) = self.icon() {
            draw_team(c, res, team, r, tint);
        } else if let Some(label) = self.label() {
            let shade = |mut color: [u8; 4]| {
                color[3] = (f32::from(color[3]) * opacity) as u8;
                color
            };
            // The border is the box itself, with the middle laid over it.
            if let Some(texture) = res.textures.get(BOX) {
                c.nine_slice(texture, r, shade(self.params.packed("border_colour", 0xccb8_87ff)), 8.);
                let middle =
                    Rect { x: r.x + 3., y: r.y + 3., w: (r.w - 6.).max(0.), h: (r.h - 6.).max(0.) };
                c.rect(middle, shade(self.params.packed("middle_colour", 0xccb8_87ff)));
            }
            let native = self.native(res, screen);
            let zoom = if native[0] > 0. { r.w / native[0] } else { 1. };
            let scale = Self::text_height(screen) / f32::from(res.big.line_height).max(1.) * zoom;
            c.text(&res.big, &label, r.x + 10. * zoom, r.y + 10. * zoom, scale, tint, true);
        }
    }
}

impl Label {
    fn height(&self, screen: [f32; 2]) -> f32 {
        let lines = match self.params.get("size") {
            Some("large") => 13.,
            Some("medium") => 20.,
            Some("tiny") => 39.,
            Some("custom") => self.params.float("lines", 1.).max(1.),
            _ => 27.,
        };
        screen[1] / lines
    }
    /// Part of the text's own size that lies left of and above its position. The original's
    /// default, "CENTER", is not one of its own names and so means the upper left corner.
    fn alignment(&self) -> [f32; 2] {
        pivot(self.params.get("alignment").unwrap_or(""))
    }
    fn place(&self, res: &Resources, target: Rect, screen: [f32; 2]) -> Rect {
        let (font, scale) = res.font(self.height(screen));
        let w = font.text_width(&self.text, scale);
        let h = font.line_height as f32 * scale * self.text.lines().count().max(1) as f32;
        let [left, up] = self.alignment();
        Rect {
            x: target.x + self.params.float("left", 0.) * target.w - left * w,
            y: target.y + self.params.float("top", 0.) * target.h - up * h,
            w,
            h,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Target {
    Entry(usize),
    Item(usize),
}
/// One placed record.
#[derive(Clone, Copy, Debug)]
struct Placed {
    rect: Rect,
    record: usize,
    /// Start of a bar's filling.
    fill: f32,
    /// The point of the rectangle its position stands for.
    pivot: [f32; 2],
}
/// An item picture to draw over the page.
#[derive(Clone, Copy, Debug)]
pub struct ItemIcon {
    pub id: u16,
    pub rect: Rect,
    pub clip: Rect,
    pub border: Option<Border>,
}

/// Page positions of the records, found while the ordinary entries are laid out.
pub struct Layout<'a> {
    records: &'a Records,
    res: &'a Resources,
    page: [f32; 2],
    screen: [f32; 2],
    next: usize,
    items: Vec<Placed>,
    animations: Vec<(Target, &'a Animation)>,
    /// Time since the page was filled.
    ms: f32,
}
impl<'a> Layout<'a> {
    /// Places the records that come before the next ordinary entry. `placed` holds the entries
    /// so far; `x` and `y` are where the next one would go.
    pub fn advance(&mut self, placed: &[Rect], x: &mut f32, y: &mut f32) {
        let records = self.records;
        while let Some((entries, record)) = records.list.get(self.next) {
            if *entries > placed.len() {
                break;
            }
            let index = self.next;
            self.next += 1;
            let item = |rect| Placed { rect, record: index, fill: 0., pivot: [0., 0.] };
            match record {
                Record::LineStart => *x = PAGE_START,
                Record::Bar(bar) => {
                    if let Some(anchor) = self.find(&bar.anchor, placed) {
                        let at = [*x, *y];
                        let (rect, fill) =
                            bar.place(at, self.rect(anchor, placed), self.page[0], self.screen);
                        self.items.push(Placed { fill, ..item(rect) });
                    }
                }
                Record::Button(button) if button.icon() == Some(Icon::Gone) => {}
                Record::Button(button) => {
                    let (rect, pivot) = self.place_button(button, placed, [*x, *y]);
                    self.items.push(Placed { pivot, ..item(rect) });
                    self.move_on(&button.params, rect, x, y);
                }
                Record::Label(label) => {
                    let target = label.params.get("target").and_then(|t| self.find(t, placed));
                    if let Some(target) = target {
                        let target = self.rect(target, placed);
                        self.items.push(item(label.place(self.res, target, self.screen)));
                    }
                }
                Record::Animation(animation) => {
                    if let Some(target) = self.find(&animation.target, placed) {
                        // An entity has one such component, so a later record replaces it.
                        self.animations.retain(|(t, _)| *t != target);
                        self.animations.push((target, animation));
                    }
                }
            }
        }
    }
    fn find(&self, name: &str, placed: &[Rect]) -> Option<Target> {
        if name.is_empty() {
            return None;
        }
        let entry = self.records.names.iter().find(|n| n.name == name && n.entry < placed.len());
        entry.map(|n| Target::Entry(n.entry)).or_else(|| {
            let named = |item: &Placed| match &self.records.list[item.record].1 {
                Record::Bar(bar) => bar.name == name,
                Record::Button(button) => button.name == name,
                _ => false,
            };
            self.items.iter().position(named).map(Target::Item)
        })
    }
    fn rect(&self, target: Target, placed: &[Rect]) -> Rect {
        match target {
            Target::Entry(i) => placed[i],
            Target::Item(i) => self.items[i].rect,
        }
    }
    fn place_button(&self, b: &Button, placed: &[Rect], cursor: [f32; 2]) -> (Rect, [f32; 2]) {
        let p = &b.params;
        let mut at = cursor;
        let mut anchor = None;
        let left = p.float("left", 0.);
        if p.get("left").is_some() || p.get("top").is_some() {
            anchor = match p.get("anchor") {
                Some(name) => self.find(name, placed).map(|t| self.rect(t, placed)),
                None => Some(Rect { x: 0., y: 0., w: self.page[0], h: self.page[1] }),
            };
            if let Some(r) = anchor {
                at = [r.x + left * r.w, r.y + p.float("top", 0.) * r.h];
            }
        }
        if let Some(margin) = p.get("margin").and_then(pair) {
            let [x, y] = ipad(margin, self.screen);
            at = [at[0] + x, at[1] + y];
        } else if b.label().is_some() {
            at[0] += 20.;
        }
        let [mut w, mut h] = b.native(self.res, self.screen);
        let mut wanted = p.float("width", 0.) * self.page[0];
        if wanted > 0. && w > 0. {
            let most = p.float("max_width", 0.);
            if most > 0. {
                wanted = wanted.min(most);
            }
            (w, h) = (wanted, h * wanted / w);
        }
        let named = p.get("iconAlignment").filter(|_| b.label().is_none());
        let mut pivot = named.map_or([0., 0.], pivot);
        if p.get("preset") == Some("listitem") {
            // Centred on its position, and kept inside the anchor at both ends.
            pivot = [0.5, 0.5];
            at[0] += w * (0.5 - left);
            at[1] += anchor.map_or(0., |r| r.h * 0.5);
        }
        let own = p.pair("margin_rself", [0., 0.]);
        let x = at[0] + (own[0] - pivot[0]) * w;
        let y = at[1] + (own[1] - pivot[1]) * h;
        (Rect { x, y, w, h }, pivot)
    }
    /// MoveContentOrigin 140747ef0. The custom spacing is 0 outside dialogs that set it.
    fn move_on(&self, params: &Params, r: Rect, x: &mut f32, y: &mut f32) {
        match params.get("display").unwrap_or("inline") {
            "inline" => {
                *x += r.w;
                // Another one of the same width must still fit.
                if *x + r.w > self.page[0] {
                    *x = LINE_START;
                    *y += r.h;
                }
            }
            "block" => {
                *x = LINE_START;
                *y += r.h;
            }
            "inline_free" => *x += r.w,
            _ => {}
        }
    }
    /// Rightmost edge of the placed records.
    pub fn right(&self) -> f32 {
        self.items.iter().fold(0., |right, item| f32::max(right, item.rect.x + item.rect.w))
    }
    /// Lowest edge of the placed records.
    pub fn bottom(&self) -> f32 {
        self.items.iter().fold(0., |bottom, item| f32::max(bottom, item.rect.y + item.rect.h))
    }
    /// Moves everything to where it is `ms` after the page was filled.
    pub fn animate(&mut self, entries: &mut [Rect], ms: f32) {
        self.ms = ms;
        for (target, animation) in &self.animations {
            let (rect, pivot, native) = match *target {
                Target::Entry(i) => {
                    let Some(rect) = entries.get_mut(i) else { continue };
                    let native = self.records.names.iter().find(|n| n.entry == i);
                    let native = native.and_then(|n| match &n.native {
                        Native::Size(size) => Some(*size),
                        Native::Sheet { path, frames } => self.res.textures.get(path).map(|t| {
                            [t.original_width as f32 / frames[0], t.original_height as f32 / frames[1]]
                        }),
                    });
                    (rect, [0., 0.], native)
                }
                Target::Item(i) => {
                    let item = &mut self.items[i];
                    let native = match &self.records.list[item.record].1 {
                        Record::Bar(bar) => Some(bar.cell),
                        Record::Button(button) => Some(button.native(self.res, self.screen)),
                        _ => None,
                    };
                    (&mut item.rect, item.pivot, native)
                }
            };
            let at = [rect.x + pivot[0] * rect.w, rect.y + pivot[1] * rect.h];
            let size = [rect.w, rect.h];
            let (at, size) = match animation.moves {
                Moves::Position => (animation.value(at, ms), size),
                Moves::Size => (at, animation.value(size, ms)),
                Moves::Scale => {
                    let Some(native) = native.filter(|n| n[0] > 0. && n[1] > 0.) else { continue };
                    let scale = animation.value([size[0] / native[0], size[1] / native[1]], ms);
                    (at, [scale[0] * native[0], scale[1] * native[1]])
                }
            };
            let [w, h] = size.map(|v| v.max(0.));
            *rect = Rect { x: at[0] - pivot[0] * w, y: at[1] - pivot[1] * h, w, h };
        }
    }
    /// Draws the records with the page's corner at `origin`, inside `clip`. The caller has set
    /// the canvas clip. `action` turns a record number into the button's action. Returned item
    /// pictures are the caller's to draw.
    pub fn draw(
        &self,
        c: &mut Canvas,
        origin: [f32; 2],
        clip: Rect,
        action: impl Fn(usize) -> Action,
    ) -> Vec<ItemIcon> {
        let mut icons = Vec::new();
        for item in &self.items {
            let r = Rect { x: item.rect.x + origin[0], y: item.rect.y + origin[1], ..item.rect };
            if r.y >= clip.y + clip.h || r.y + r.h <= clip.y - r.h {
                continue;
            }
            match &self.records.list[item.record].1 {
                Record::Bar(bar) => bar.draw(c, self.res, r, item.fill),
                Record::Label(label) => {
                    let (font, scale) = self.res.font(label.height(self.screen));
                    c.text(font, &label.text, r.x, r.y, scale, label.params.color(), true);
                }
                Record::Button(button) => {
                    button.draw(c, self.res, r, self.screen);
                    if let Some(id) = button.item() {
                        let border = button.params.get("border").and_then(Border::named);
                        icons.push(ItemIcon { id, rect: r, clip, border });
                    }
                    let (top, end) = (r.y.max(clip.y), (r.y + r.h).min(clip.y + clip.h));
                    if pressable(button.disabled(), self.ms) && end > top && r.w > 0. {
                        let rect = Rect { y: top, h: end - top, ..r };
                        c.hits.push(Hit { rect, action: action(item.record) });
                    }
                }
                Record::LineStart | Record::Animation(_) => {}
            }
        }
        icons
    }
}

#[cfg(test)]
#[path = "store_records_tests.rs"]
mod tests;
