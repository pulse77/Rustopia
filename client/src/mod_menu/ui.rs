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
/// Title bar height, also the height of a collapsed panel.
pub const BAR: f32 = 26.;
const TAB_ROW: f32 = 24.;
/// Tabs wrap onto another row below this width.
const TAB_MIN: f32 = 58.;
pub const MIN_SIZE: [f32; 2] = [260., 180.];
/// Narrowest useful column; a wider panel lays its sections out side by side.
const COLUMN_MIN: f32 = 380.;
const COLUMN_GAP: f32 = 18.;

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
    Collapse,
    TeleportField,
    TeleportDoor,
    TeleportPlayer(i32),
    RoutePlayer(i32),
    /// Copy a player's movement; with `true` from one block above.
    FollowPlayer(i32, bool),
    StopFollow,
    SaveWaypoint,
    GotoWaypoint(usize),
    RouteWaypoint(usize),
    DeleteWaypoint(usize),
    CyclePathMode,
    CancelRoute,
    ResetPhysics,
    CycleFarmMode,
    ClearFarmArea,
    FarmSelected,
    FarmAnySelected,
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
    LuaEditor,
    #[cfg(feature = "lua")]
    LuaFolder,
    #[cfg(feature = "lua")]
    LuaClear,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Widget {
    Title,
    Body,
    /// A border or corner: horizontal side (-1 left, 1 right, 0 none) and 1 for the bottom.
    Resize([i8; 2]),
    ScrollBar,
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
    /// Sections (counted by heading) that start a new column.
    breaks: Vec<usize>,
    /// Heights of the finished sections, for the next frame's columns.
    sections: Vec<f32>,
    section_top: f32,
    top: f32,
    bottom: f32,
}

/// How many columns fit in a body of this width.
fn column_count(width: f32) -> usize {
    (((width + COLUMN_GAP) / (COLUMN_MIN + COLUMN_GAP)) as usize).clamp(1, 3)
}

/// The sections that start a new column, so that the tallest column is as short as possible.
fn column_breaks(heights: &[f32], columns: usize) -> Vec<usize> {
    if columns < 2 {
        return Vec::new();
    }
    let fill = |limit: f32| {
        let (mut breaks, mut used) = (Vec::new(), 0.0f32);
        for (i, h) in heights.iter().enumerate() {
            if used > 0. && used + h > limit + 0.5 {
                breaks.push(i);
                used = 0.;
            }
            used += h;
        }
        breaks
    };
    let tallest = heights.iter().copied().fold(0.0f32, f32::max);
    let mut best: f32 = heights.iter().sum();
    for start in 0..heights.len() {
        let mut sum = 0.0f32;
        for h in &heights[start..] {
            sum += h;
            if sum >= tallest && sum < best && fill(sum).len() < columns {
                best = sum;
            }
        }
    }
    fill(best)
}

/// The panel after dragging a border or corner by `delta`, kept on screen and usable.
pub fn resized(from: Rect, edge: [i8; 2], delta: [f32; 2], screen: [f32; 2]) -> Rect {
    let mut r = from;
    if edge[0] > 0 {
        r.w = (from.w + delta[0]).min(screen[0] - from.x).max(MIN_SIZE[0]);
    } else if edge[0] < 0 {
        // The right border stays where it is.
        let right = from.x + from.w;
        r.x = (from.x + delta[0]).min(right - MIN_SIZE[0]).max(0.);
        r.w = right - r.x;
    }
    if edge[1] > 0 {
        r.h = (from.h + delta[1]).min(screen[1] - from.y).max(MIN_SIZE[1]);
    }
    r
}

impl<'a> Painter<'a> {
    /// `sections` are the section heights of the previous frame.
    pub fn new(
        c: &'a mut Canvas,
        res: &'a Resources,
        hits: &'a mut Vec<Hit>,
        body: Rect,
        scroll: f32,
        hover: Option<Widget>,
        sections: &[f32],
    ) -> Self {
        let columns = column_count(body.w);
        let top = body.y - scroll;
        Self {
            c,
            res,
            hits,
            x: body.x,
            y: top,
            w: (body.w - COLUMN_GAP * (columns - 1) as f32) / columns as f32,
            clip: body,
            hover,
            breaks: column_breaks(sections, columns),
            sections: Vec::new(),
            section_top: top,
            top,
            bottom: top,
        }
    }
    /// Ends the last section. Returns the section heights and the content height.
    pub fn finish(mut self) -> (Vec<f32>, f32) {
        self.end_section();
        let height = self.bottom - self.top;
        (self.sections, height)
    }
    fn end_section(&mut self) {
        self.sections.push(self.y - self.section_top);
        self.section_top = self.y;
        self.bottom = self.bottom.max(self.y);
    }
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
        self.end_section();
        if self.breaks.contains(&self.sections.len()) {
            self.x += self.w + COLUMN_GAP;
            self.y = self.top;
            self.section_top = self.top;
        }
        self.y += 6.;
        let (x, y) = (self.x, self.y);
        let fitted = self.fit(text, self.w);
        self.print(&fitted, x, y, ACCENT);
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
        let label_w = (self.w * 0.43).clamp(80., 260.);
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
        if used + 90. > self.w {
            // Too narrow for both: the buttons go below the text.
            self.line(text, color);
        } else if self.visible(Rect { x: self.x, y: self.y, w: self.w, h: ROW }) {
            let fitted = self.fit(text, self.w - used - 4.);
            let (x, y) = (self.x, self.y + 1.);
            self.print(&fitted, x, y, color);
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
        let w = self.text_width(&label, FONT) + 14.;
        if self.visible(r) {
            let fitted = self.fit(&bind.label(), self.w - w - 6.);
            self.print(&fitted, r.x, r.y + 1., TEXT);
        }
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

/// Panel frame: background, title bar and tabs. Returns the body rectangle, or `None` when
/// the panel is collapsed to its title bar.
pub fn frame(c: &mut Canvas, res: &Resources, hits: &mut Vec<Hit>, panel: Rect, collapsed: bool, tab: Tab, hover: Option<Widget>, title: &str) -> Option<Rect> {
    c.rect(panel, PANEL);
    c.outline(panel, [80, 130, 210, 255], 1.5);
    let bar = Rect { h: BAR, ..panel };
    c.rect(bar, [34, 52, 84, 255]);
    c.label(res, title, bar.x + 8., bar.y + 4., FONT, TEXT, true);
    let close = Rect { x: bar.x + bar.w - 26., y: bar.y + 3., w: 20., h: 20. };
    c.rect(close, if hover == Some(Widget::Cmd(Cmd::Close)) { [160, 60, 60, 255] } else { [90, 40, 40, 255] });
    c.label(res, "x", close.x + 6., close.y + 1., FONT, TEXT, true);
    hits.push(Hit { rect: bar, widget: Widget::Title });
    hits.push(Hit { rect: close, widget: Widget::Cmd(Cmd::Close) });
    let fold = Rect { x: close.x - 24., ..close };
    c.rect(fold, if hover == Some(Widget::Cmd(Cmd::Collapse)) { BUTTON_HOVER } else { BUTTON });
    c.label(res, if collapsed { "+" } else { "-" }, fold.x + 6., fold.y + 1., FONT, TEXT, true);
    hits.push(Hit { rect: fold, widget: Widget::Cmd(Cmd::Collapse) });
    if collapsed {
        return None;
    }
    let per_row = ((panel.w / TAB_MIN) as usize).clamp(1, Tab::COUNT);
    let tab_w = panel.w / per_row as f32;
    let tabs_h = Tab::COUNT.div_ceil(per_row) as f32 * TAB_ROW;
    for (i, t) in Tab::ALL.iter().enumerate() {
        let r = Rect {
            x: panel.x + (i % per_row) as f32 * tab_w,
            y: bar.y + bar.h + (i / per_row) as f32 * TAB_ROW,
            w: tab_w,
            h: TAB_ROW,
        };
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
    let body = Rect { x: panel.x + 10., y: bar.y + bar.h + tabs_h + 6., w: panel.w - 20., h: panel.h - bar.h - tabs_h - 12. };
    hits.push(Hit { rect: panel, widget: Widget::Body });
    Some(body)
}

/// The borders and corners that resize the panel. Drawn last, so they win over the content.
pub fn resize_handles(c: &mut Canvas, hits: &mut Vec<Hit>, panel: Rect, hover: Option<Widget>) {
    let (right, bottom) = (panel.x + panel.w, panel.y + panel.h);
    let sides = Rect { x: 0., y: panel.y + BAR, w: 8., h: panel.h - BAR };
    let mut add = |rect: Rect, edge: [i8; 2]| hits.push(Hit { rect, widget: Widget::Resize(edge) });
    add(Rect { x: panel.x - 5., ..sides }, [-1, 0]);
    add(Rect { x: right - 3., ..sides }, [1, 0]);
    add(Rect { x: panel.x, y: bottom - 4., w: panel.w, h: 9. }, [0, 1]);
    // The corners come later than the borders they overlap.
    add(Rect { x: panel.x - 5., y: bottom - 14., w: 19., h: 19. }, [-1, 1]);
    add(Rect { x: right - 14., y: bottom - 14., w: 19., h: 19. }, [1, 1]);
    // Grip dots in the right corner.
    for (dx, dy) in [(5., 5.), (9., 5.), (5., 9.), (13., 5.), (9., 9.), (5., 13.)] {
        c.rect(Rect { x: right - dx, y: bottom - dy, w: 2., h: 2. }, DIM);
    }
    if let Some(Widget::Resize([side, down])) = hover {
        if side != 0 {
            let x = if side < 0 { panel.x } else { right - 2. };
            c.rect(Rect { x, y: panel.y, w: 2., h: panel.h }, ACCENT);
        }
        if down != 0 {
            c.rect(Rect { x: panel.x, y: bottom - 2., w: panel.w, h: 2. }, ACCENT);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resizing_keeps_the_panel_usable_and_on_screen() {
        let from = Rect { x: 100., y: 50., w: 480., h: 600. };
        let screen = [1280., 900.];
        let at = |edge, delta| {
            let r = resized(from, edge, delta, screen);
            [r.x, r.y, r.w, r.h]
        };
        assert_eq!(at([1, 1], [50., -20.]), [100., 50., 530., 580.]);
        assert_eq!(at([1, 0], [50., -20.]), [100., 50., 530., 600.]);
        assert_eq!(at([-1, 0], [-40., 0.]), [60., 50., 520., 600.]);
        assert_eq!(at([-1, 0], [-900., 0.]), [0., 50., 580., 600.]);
        assert_eq!(at([-1, 0], [900., 0.]), [320., 50., MIN_SIZE[0], 600.]);
        assert_eq!(at([1, 1], [9000., 9000.]), [100., 50., 1180., 850.]);
        assert_eq!(at([1, 1], [-9000., -9000.]), [100., 50., MIN_SIZE[0], MIN_SIZE[1]]);
    }

    #[test]
    fn sections_split_into_even_columns() {
        assert!(column_breaks(&[0., 300., 300.], 1).is_empty());
        assert_eq!(column_breaks(&[0., 300., 300.], 2), [2]);
        // A long log gets a column of its own.
        assert_eq!(column_breaks(&[0., 300., 60., 1000.], 2), [3]);
        assert_eq!(column_breaks(&[0., 100., 100., 100.], 3), [2, 3]);
        assert!(column_breaks(&[0., 900.], 3).is_empty());
        assert!(column_breaks(&[], 2).is_empty());
        assert_eq!((column_count(240.), column_count(460.), column_count(800.), column_count(3000.)), (1, 1, 2, 3));
    }
}
