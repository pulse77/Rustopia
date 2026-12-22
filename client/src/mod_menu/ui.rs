//! Immediate-mode widgets for the panel, drawn on the frame canvas. Each frame records
//! where its widgets are; the next frame's pointer handling uses those rectangles.
use super::settings::{Bind, Flag, Knob};
use crate::render::{Canvas, Rect, Resources};

pub const TEXT: [u8; 4] = [235, 240, 248, 255];
pub const DIM: [u8; 4] = [150, 160, 178, 255];
pub const ACCENT: [u8; 4] = [90, 170, 255, 255];
pub const ON: [u8; 4] = [95, 205, 120, 255];
pub const WARN: [u8; 4] = [255, 175, 70, 255];
pub const BAD: [u8; 4] = [255, 95, 95, 255];
const PANEL: [u8; 4] = [16, 20, 28, 232];
const ROW_HOVER: [u8; 4] = [255, 255, 255, 18];
const BUTTON: [u8; 4] = [48, 62, 86, 255];
const BUTTON_HOVER: [u8; 4] = [70, 92, 128, 255];
pub const FONT: f32 = 15.;
pub const ROW: f32 = 22.;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tab {
    Movement,
    Combat,
    Physics,
    Vision,
    Auto,
    Network,
    Debug,
    #[cfg(feature = "lua")]
    Lua,
}

impl Tab {
    pub const COUNT: usize = if cfg!(feature = "lua") { 8 } else { 7 };
    pub const ALL: [Tab; Tab::COUNT] = [
        Tab::Movement,
        Tab::Combat,
        Tab::Physics,
        Tab::Vision,
        Tab::Auto,
        Tab::Network,
        Tab::Debug,
        #[cfg(feature = "lua")]
        Tab::Lua,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Tab::Movement => "Move",
            Tab::Combat => "Combat",
            Tab::Physics => "Physics",
            Tab::Vision => "Vision",
            Tab::Auto => "Auto",
            Tab::Network => "Network",
            Tab::Debug => "Debug",
            #[cfg(feature = "lua")]
            Tab::Lua => "Lua",
        }
    }
    pub fn index(self) -> usize {
        Tab::ALL.iter().position(|t| *t == self).unwrap_or(0)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FieldId {
    Teleport,
    WaypointName,
    Search,
    Filter,
    Raw,
    Inject,
    TracePath,
    PasswordFrom,
    PasswordTo,
    #[cfg(feature = "lua")]
    LuaLine,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cmd {
    Close,
    TeleportField,
    TeleportDoor,
    TeleportPlayer(i32),
    RoutePlayer(i32),
    SaveWaypoint,
    GotoWaypoint(usize),
    RouteWaypoint(usize),
    DeleteWaypoint(usize),
    CyclePathMode,
    CancelRoute,
    ResetPhysics,
    CycleFarmMode,
    ClearFarmArea,
    Record,
    Play,
    SaveRecording,
    LoadRecording,
    Search,
    SearchGo(usize),
    SearchRoute(usize),
    SearchClear,
    TrafficClear,
    TrafficPause,
    TrafficExport,
    TrafficScroll(i32),
    SendRaw,
    Inject,
    PasswordToggle,
    CorrectionsClear,
    Pause,
    StepOnce,
    TraceLoad,
    TraceCycle(i32),
    TraceGhost,
    TraceDrive,
    TraceStop,
    WorldDump,
    PresetSave(u8),
    PresetLoad(u8),
    ResetAll,
    #[cfg(feature = "lua")]
    LuaToggle(usize),
    #[cfg(feature = "lua")]
    LuaAuto(usize),
    #[cfg(feature = "lua")]
    LuaLine,
    #[cfg(feature = "lua")]
    LuaStopAll,
    #[cfg(feature = "lua")]
    LuaEdit(usize),
    #[cfg(feature = "lua")]
    LuaNew,
    #[cfg(feature = "lua")]
    LuaFolder,
    #[cfg(feature = "lua")]
    LuaClear,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Widget {
    Title,
    Body,
    Tab(Tab),
    Flag(Flag),
    Knob(Knob),
    KnobReset(Knob),
    Cmd(Cmd),
    Field(FieldId),
    Bind(Bind),
}

#[derive(Clone, Copy, Debug)]
pub struct Hit {
    pub rect: Rect,
    pub widget: Widget,
}

pub fn contains(r: Rect, p: [f32; 2]) -> bool {
    r.contains(p[0], p[1])
}

pub struct Painter<'a> {
    pub c: &'a mut Canvas,
    pub res: &'a Resources,
    pub hits: &'a mut Vec<Hit>,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub clip: Rect,
    pub hover: Option<Widget>,
}

impl Painter<'_> {
    pub fn text_width(&self, text: &str, height: f32) -> f32 {
        let (f, s) = self.res.font(height);
        f.text_width(text, s)
    }
    pub fn print(&mut self, text: &str, x: f32, y: f32, color: [u8; 4]) {
        self.c.label(self.res, text, x, y, FONT, color, true);
    }
    /// Text shortened with an ellipsis to fit `width`.
    pub fn fit(&self, text: &str, width: f32) -> String {
        if self.text_width(text, FONT) <= width {
            return text.to_string();
        }
        let mut out: String = text.chars().collect();
        while !out.is_empty() && self.text_width(&format!("{out}..."), FONT) > width {
            out.pop();
        }
        format!("{out}...")
    }
    fn visible(&self, r: Rect) -> bool {
        r.y + r.h > self.clip.y && r.y < self.clip.y + self.clip.h
    }
    pub fn hit(&mut self, r: Rect, widget: Widget) {
        if self.visible(r) {
            // Only the part inside the scrolled body is clickable.
            let top = r.y.max(self.clip.y);
            let bottom = (r.y + r.h).min(self.clip.y + self.clip.h);
            self.hits.push(Hit { rect: Rect { y: top, h: bottom - top, ..r }, widget });
        }
    }
    fn hovered(&self, widget: Widget) -> bool {
        self.hover == Some(widget)
    }
    pub fn gap(&mut self, h: f32) {
        self.y += h;
    }
    pub fn heading(&mut self, text: &str) {
        self.y += 6.;
        let (x, y) = (self.x, self.y);
        self.print(text, x, y, ACCENT);
        self.c.rect(Rect { x, y: y + ROW - 3., w: self.w, h: 1. }, [90, 140, 220, 120]);
        self.y += ROW + 2.;
    }
    pub fn line(&mut self, text: &str, color: [u8; 4]) {
        let fitted = self.fit(text, self.w);
        let (x, y) = (self.x, self.y);
        if self.visible(Rect { x, y, w: self.w, h: ROW }) {
            self.print(&fitted, x, y, color);
        }
        self.y += ROW - 2.;
    }
    pub fn toggle(&mut self, flag: Flag, on: bool) {
        let r = Rect { x: self.x, y: self.y, w: self.w, h: ROW };
        if self.visible(r) {
            if self.hovered(Widget::Flag(flag)) {
                self.c.rect(r, ROW_HOVER);
            }
            let bx = Rect { x: r.x + 2., y: r.y + 4., w: 14., h: 14. };
            self.c.outline(bx, ACCENT, 1.);
            if on {
                self.c.rect(Rect { x: bx.x + 3., y: bx.y + 3., w: 8., h: 8. }, ON);
            }
            let fitted = self.fit(flag.label(), self.w - 26.);
            self.print(&fitted, r.x + 24., r.y + 1., TEXT);
        }
        self.hit(r, Widget::Flag(flag));
        self.y += ROW;
    }
    pub fn slider(&mut self, knob: Knob, value: f32, default: f32) {
        let spec = knob.spec();
        let r = Rect { x: self.x, y: self.y, w: self.w, h: ROW };
        let label_w = 200.;
        let track = Rect { x: r.x + label_w, y: r.y + 3., w: self.w - label_w - 26., h: ROW - 6. };
        if self.visible(r) {
            let fitted = self.fit(spec.label, label_w - 6.);
            self.print(&fitted, r.x, r.y + 1., TEXT);
            self.c.rect(track, [36, 44, 60, 255]);
            let f = ((value - spec.min) / (spec.max - spec.min)).clamp(0., 1.);
            self.c.rect(Rect { w: track.w * f, ..track }, [60, 110, 180, 255]);
            let d = ((default - spec.min) / (spec.max - spec.min)).clamp(0., 1.);
            self.c.rect(Rect { x: track.x + track.w * d - 1., w: 2., ..track }, [255, 255, 255, 110]);
            if self.hovered(Widget::Knob(knob)) {
                self.c.outline(track, ACCENT, 1.);
            }
            let text = format!("{value:.*}", spec.decimals);
            let tw = self.text_width(&text, FONT);
            self.print(&text, track.x + (track.w - tw) * 0.5, r.y + 1., TEXT);
            if value != default {
                let reset = Rect { x: track.x + track.w + 4., y: r.y + 2., w: 20., h: ROW - 4. };
                self.c.rect(reset, if self.hovered(Widget::KnobReset(knob)) { BUTTON_HOVER } else { BUTTON });
                self.print("R", reset.x + 5., r.y + 1., WARN);
                self.hit(reset, Widget::KnobReset(knob));
            }
        }
        self.hit(track, Widget::Knob(knob));
        self.y += ROW;
    }
    /// A row of buttons; returns nothing, clicks arrive as `Widget::Cmd`.
    pub fn buttons(&mut self, buttons: &[(Cmd, &str)]) {
        let mut x = self.x;
        for (cmd, label) in buttons {
            let w = self.text_width(label, FONT) + 14.;
            if x + w > self.x + self.w && x > self.x {
                x = self.x;
                self.y += ROW + 2.;
            }
            self.button_at(*cmd, label, x, self.y, w);
            x += w + 6.;
        }
        self.y += ROW + 4.;
    }
    fn button_at(&mut self, cmd: Cmd, label: &str, x: f32, y: f32, w: f32) {
        let r = Rect { x, y, w, h: ROW };
        if self.visible(r) {
            let hover = self.hovered(Widget::Cmd(cmd));
            self.c.rect(r, if hover { BUTTON_HOVER } else { BUTTON });
            self.print(label, x + 7., y + 1., TEXT);
        }
        self.hit(r, Widget::Cmd(cmd));
    }
    /// A list row: text on the left, small buttons on the right.
    pub fn item(&mut self, text: &str, color: [u8; 4], buttons: &[(Cmd, &str)]) {
        let widths: Vec<f32> = buttons.iter().map(|(_, l)| self.text_width(l, FONT) + 10.).collect();
        let used: f32 = widths.iter().map(|w| w + 4.).sum();
        let r = Rect { x: self.x, y: self.y, w: self.w, h: ROW };
        if self.visible(r) {
            let fitted = self.fit(text, self.w - used - 4.);
            self.print(&fitted, r.x, r.y + 1., color);
        }
        let mut x = self.x + self.w - used;
        for ((cmd, label), w) in buttons.iter().zip(widths) {
            self.button_at(*cmd, label, x, self.y + 1., w);
            x += w + 4.;
        }
        self.y += ROW + 1.;
    }
    pub fn field(&mut self, id: FieldId, value: &str, placeholder: &str, focused: bool, blink: bool) {
        let r = Rect { x: self.x, y: self.y, w: self.w, h: ROW };
        if self.visible(r) {
            self.c.rect(r, [8, 10, 14, 255]);
            self.c.outline(r, if focused { ACCENT } else { [70, 80, 100, 255] }, 1.);
            let (text, color) = if value.is_empty() && !focused { (placeholder, DIM) } else { (value, TEXT) };
            // Keep the end of long text visible while typing.
            let mut shown: String = text.to_string();
            while !shown.is_empty() && self.text_width(&shown, FONT) > self.w - 16. {
                shown.remove(0);
            }
            self.print(&shown, r.x + 4., r.y + 1., color);
            if focused && blink {
                let cx = r.x + 5. + if value.is_empty() { 0. } else { self.text_width(&shown, FONT) };
                self.c.rect(Rect { x: cx, y: r.y + 4., w: 1.5, h: ROW - 8. }, TEXT);
            }
        }
        self.hit(r, Widget::Field(id));
        self.y += ROW + 4.;
    }
    pub fn bind_row(&mut self, bind: Bind, key: Option<&str>, capturing: bool) {
        let label = if capturing { "press a key, Esc clears".to_string() } else { key.unwrap_or("-").to_string() };
        let r = Rect { x: self.x, y: self.y, w: self.w, h: ROW };
        if self.visible(r) {
            self.print(&bind.label(), r.x, r.y + 1., TEXT);
        }
        let w = self.text_width(&label, FONT) + 14.;
        let b = Rect { x: self.x + self.w - w, y: self.y + 1., w, h: ROW - 2. };
        if self.visible(b) {
            let hover = self.hovered(Widget::Bind(bind));
            self.c.rect(b, if capturing { [120, 80, 30, 255] } else if hover { BUTTON_HOVER } else { BUTTON });
            self.print(&label, b.x + 7., b.y, TEXT);
        }
        self.hit(b, Widget::Bind(bind));
        self.y += ROW + 1.;
    }
}

/// Panel frame: background, title bar and tabs. Returns the body rectangle.
pub fn frame(c: &mut Canvas, res: &Resources, hits: &mut Vec<Hit>, at: [f32; 2], size: [f32; 2], tab: Tab, hover: Option<Widget>, title: &str) -> Rect {
    let panel = Rect { x: at[0], y: at[1], w: size[0], h: size[1] };
    c.rect(panel, PANEL);
    c.outline(panel, [80, 130, 210, 255], 1.5);
    let bar = Rect { h: 26., ..panel };
    c.rect(bar, [34, 52, 84, 255]);
    c.label(res, title, bar.x + 8., bar.y + 4., FONT, TEXT, true);
    let close = Rect { x: bar.x + bar.w - 26., y: bar.y + 3., w: 20., h: 20. };
    c.rect(close, if hover == Some(Widget::Cmd(Cmd::Close)) { [160, 60, 60, 255] } else { [90, 40, 40, 255] });
    c.label(res, "x", close.x + 6., close.y + 1., FONT, TEXT, true);
    hits.push(Hit { rect: bar, widget: Widget::Title });
    hits.push(Hit { rect: close, widget: Widget::Cmd(Cmd::Close) });
    let tab_w = panel.w / Tab::ALL.len() as f32;
    for (i, t) in Tab::ALL.iter().enumerate() {
        let r = Rect { x: panel.x + i as f32 * tab_w, y: bar.y + bar.h, w: tab_w, h: 24. };
        let color = if *t == tab {
            [60, 96, 150, 255]
        } else if hover == Some(Widget::Tab(*t)) {
            [44, 56, 78, 255]
        } else {
            [28, 34, 46, 255]
        };
        c.rect(r, color);
        let (f, s) = res.font(FONT);
        let w = f.text_width(t.label(), s);
        c.label(res, t.label(), r.x + (r.w - w) * 0.5, r.y + 3., FONT, TEXT, true);
        hits.push(Hit { rect: r, widget: Widget::Tab(*t) });
    }
    let body = Rect { x: panel.x + 10., y: bar.y + bar.h + 30., w: panel.w - 20., h: panel.h - bar.h - 36. };
    hits.push(Hit { rect: panel, widget: Widget::Body });
    body
}
