use super::{client::Client, draw::Frame, input::scroll_max};
use crate::avatar::Input;
use crate::render::{self, Action, Canvas, Page};
use bevy::{
    input::{
        keyboard::{Key, KeyboardInput},
        mouse::MouseWheel,
    },
    prelude::*,
    window::PrimaryWindow,
};
use crate::touch_controls::{self as buttons, COUNT, JUMP, LEFT, PUNCH, RIGHT, WIDE_JUMP};
use bevy::input::{
    mouse::MouseScrollUnit,
    touch::{TouchInput, TouchPhase},
};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Default, PartialEq)]
struct Metrics {
    screen: Vec2,
    scale: f32,
    // UIKit points, left/top/right/bottom
    insets: [f32; 4],
    keyboard: f32,
}

#[cfg(target_os = "ios")]
fn native_metrics(entity: Entity, metrics: &mut Metrics) {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    bevy::winit::WINIT_WINDOWS.with(|windows| {
        let windows = windows.borrow();
        let Some(window) = windows.get_window(entity) else {
            return;
        };
        let Ok(handle) = window.window_handle() else {
            return;
        };
        let RawWindowHandle::UiKit(handle) = handle.as_raw() else {
            return;
        };
        // SAFETY: touches is main-thread only. The borrowed winit window
        // owns this UIView throughout the call. Deployment minimum is iOS 16.
        unsafe {
            let view = handle.ui_view.cast::<objc2_ui_kit::UIView>().as_ref();
            let i = view.safeAreaInsets();
            metrics.insets = [i.left as f32, i.top as f32, i.right as f32, i.bottom as f32];
            let frame = view.keyboardLayoutGuide().layoutFrame();
            if frame.size.height > 0. && frame.origin.y > 0. {
                metrics.keyboard = frame.origin.y as f32;
            }
        }
    });
}

// Sprite cropping and touch inversion use the same source rectangle.
// Keyboard movement never changes the canvas or the gameplay camera.
#[derive(Resource, Default, Clone, Copy, PartialEq)]
pub(super) struct View {
    pub focused: bool,
    metrics: Metrics,
    size: Vec2,
    logical: Vec2,
    offset: Vec2,
    crop: f32,
    visible: f32,
    pointer: Option<Vec2>,
}

impl View {
    fn layout(metrics: Metrics, field_bottom: Option<f32>, focused: bool) -> Self {
        let [l, t, r, b] = metrics.insets;
        let size = (metrics.screen - Vec2::new(l + r, t + b)).max(Vec2::ONE);
        let logical = Vec2::new((576. * size.x / size.y).round().clamp(1., 3840.), 576.);
        let visible = ((metrics.keyboard - t) / size.y * logical.y).clamp(1., logical.y);
        let crop = (field_bottom.unwrap_or(0.) + 12. - visible).clamp(0., logical.y - visible);
        Self {
            focused,
            metrics,
            size,
            logical,
            offset: Vec2::new(l, t),
            crop,
            visible,
            pointer: None,
        }
    }
    pub fn with_point(mut self, point: Option<Vec2>) -> Self {
        self.pointer = point;
        self
    }
    fn map(&self, p: Vec2) -> Vec2 {
        (p - self.offset) * self.logical / self.size + Vec2::Y * self.crop
    }
    fn displayed(&self) -> Vec2 {
        Vec2::new(self.size.x, self.size.y * self.visible / self.logical.y)
    }
    pub fn present(&self, sprite: &mut Sprite, transform: &mut Transform) {
        sprite.custom_size = Some(self.displayed());
        sprite.rect = Some(bevy::math::Rect::new(
            0.,
            self.crop,
            self.logical.x,
            self.crop + self.visible,
        ));
        let delta = self.offset + (self.displayed() - self.metrics.screen) * 0.5;
        transform.translation = Vec3::new(delta.x, -delta.y, 0.);
    }
    pub fn width(&self) -> f32 {
        self.logical.x
    }
    pub fn height(&self) -> f32 {
        self.logical.y
    }
    pub fn cursor_position(&self) -> Option<Vec2> {
        self.pointer
    }
}

/// Native input expiry: arrows after 16 s, punching and world touches after 11 s.
const ARROW_LIMIT: f32 = 16.;
const PUNCH_LIMIT: f32 = 11.;
/// Canvas pixels a finger may move in a list before it scrolls instead of tapping.
const TAP_SLOP: f32 = 8.;

/// What the HUD drew under a point.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Under {
    #[default]
    World,
    /// An inventory slot: selects on contact, then leaves the finger free to slide away.
    Slot,
    /// Any other control, which keeps its finger until release.
    Control,
}

#[derive(Clone, Copy, Debug)]
struct Finger {
    p: Vec2,
    under: Under,
    bound: bool,
}

/// Tracks fingers like the native TouchHandlerArcadeComponent. The finger that is on
/// neither a button nor the second of a pinch is presented to the shared input as a mouse.
#[derive(Default, Resource)]
pub(super) struct Pad {
    pub view: View,
    diagnostics: bool,
    alpha: f32,
    playing: bool,
    fingers: BTreeMap<u64, Finger>,
    /// The finger holding each button and when it arrived.
    owners: [Option<(u64, f32)>; COUNT],
    tapped: [bool; COUNT],
    down: [bool; COUNT],
    pub held: [bool; COUNT],
    pub jump_edge: bool,
    pub mouse: ButtonInput<MouseButton>,
    pub point: Option<Vec2>,
    main: Option<(u64, f32)>,
    click: Option<Vec2>,
    second: Option<u64>,
    pinching: bool,
    anchor: f32,
    zoom: f32,
    scroll: Option<(u64, Vec2, bool)>,
}

fn playing(c: &Client) -> bool {
    c.page == Page::World
        && c.message.is_none()
        && !c.hud.menu_open
        && !c.hud.chat_open
        && c.login_screen.is_none()
        && !c.target_open
        && c.connection.as_ref().is_some_and(|x| {
            x.session.dialog.is_none() && !x.session.picking_item() && !x.session.trading()
        })
}

pub(super) fn paint(canvas: &mut Canvas, c: &Client, pad: &Pad) {
    let v = pad.view;
    let w = v.width();
    if pad.diagnostics {
        let m = v.metrics;
        let px = m.screen * m.scale;
        let d = v.displayed();
        let [l, t, r, b] = m.insets;
        canvas.rect(
            render::Rect {
                x: 0.,
                y: v.crop,
                w: w - 125.,
                h: 58.,
            },
            [0, 0, 0, 225],
        );
        canvas.label(
            &c.resources,
            &format!(
                "{:.0}x{:.0}px  {:.0}x{:.0}pt  {:.2}x  canvas {:.0}x576",
                px.x, px.y, m.screen.x, m.screen.y, m.scale, w
            ),
            6.,
            v.crop + 3.,
            18.,
            render::WHITE,
            false,
        );
        canvas.label(
            &c.resources,
            &format!(
                "view {:.0}x{:.0}  LTRB {l:.0} {t:.0} {r:.0} {b:.0}  keyboard y {:.0}",
                d.x, d.y, m.keyboard
            ),
            6.,
            v.crop + 29.,
            18.,
            render::WHITE,
            false,
        );
    }
    if editing(c) {
        canvas.rect(
            render::Rect {
                x: w - 120.,
                y: v.crop,
                w: 120.,
                h: 60.,
            },
            [10, 30, 54, 255],
        );
        canvas.label(
            &c.resources,
            "Done",
            w - 100.,
            v.crop + 13.,
            28.,
            render::WHITE,
            true,
        );
    } else if c.page == Page::Title {
        canvas.label(&c.resources, "Info", w - 68., 10., 22., render::WHITE, true);
    }
}

impl Pad {
    /// Forget every finger. Those still down do nothing until they touch again.
    fn release_all(&mut self) {
        self.fingers.clear();
        self.owners = default();
        self.tapped = default();
        self.main = None;
        self.click = None;
        self.second = None;
        self.pinching = false;
        self.zoom = 0.;
        self.scroll = None;
    }

    /// What the arrows and jump buttons ask of the avatar.
    pub fn input(&self) -> Input {
        let jump = self.jumping();
        Input { left: self.held[LEFT], right: self.held[RIGHT], jump, jump_pressed: jump && self.jump_edge }
    }

    pub fn jumping(&self) -> bool {
        self.held[JUMP] || self.held[WIDE_JUMP]
    }

    pub fn punching(&self) -> bool {
        self.held[PUNCH]
    }

    fn arcade(&self, id: u64) -> Option<usize> {
        (0..WIDE_JUMP).find(|&i| self.owners[i].is_some_and(|(f, _)| f == id))
    }

    /// Offer the finger to each button in native order. The right arrow comes before the
    /// left, so it gets the shared edge, and a slide onto it waits for the left to let go.
    /// The arrows, round jump and punch claim a finger exclusively. The wide bar does not,
    /// so it can be held along with an arrow.
    fn press(&mut self, id: u64, hits: [bool; COUNT], now: f32) -> bool {
        for i in [PUNCH, JUMP, RIGHT, LEFT, WIDE_JUMP] {
            if self.owners[i].is_some_and(|(f, _)| f == id) {
                if !hits[i] {
                    self.owners[i] = None;
                }
            } else if hits[i]
                && self.owners[i].is_none()
                && (i == WIDE_JUMP || self.arcade(id).is_none())
            {
                self.owners[i] = Some((id, now));
                self.tapped[i] = true;
            }
        }
        hits.contains(&true)
    }

    fn main_is_bound(&self) -> bool {
        self.main
            .and_then(|(id, _)| self.fingers.get(&id))
            .is_some_and(|f| f.bound)
    }

    fn distance(&self) -> Option<f32> {
        let a = self.fingers.get(&self.main?.0)?;
        Some(a.p.distance(self.fingers.get(&self.second?)?.p))
    }

    fn end_pinch(&mut self) {
        self.second = None;
        self.pinching = false;
    }

    fn update(
        &mut self,
        id: u64,
        phase: TouchPhase,
        p: Vec2,
        hits: [bool; COUNT],
        under: Under,
        now: f32,
    ) {
        match phase {
            TouchPhase::Started => {
                self.fingers.insert(
                    id,
                    Finger {
                        p,
                        under,
                        bound: under == Under::Control,
                    },
                );
                if under == Under::World && self.press(id, hits, now) {
                    return;
                }
                let main = self.main.and_then(|(id, _)| self.fingers.get(&id).copied());
                match main {
                    // A tap on the HUD takes over from a finger that is holding the world.
                    Some(f) if under == Under::World || f.bound => {
                        if self.playing
                            && !f.bound
                            && under == Under::World
                            && f.under == Under::World
                            && self.second.is_none()
                        {
                            self.second = Some(id);
                            self.anchor = self.distance().unwrap_or(0.);
                        }
                    }
                    _ => {
                        self.end_pinch();
                        self.main = Some((id, now));
                        self.click = Some(p);
                    }
                }
            }
            TouchPhase::Moved => {
                let Some(finger) = self.fingers.get_mut(&id) else {
                    return;
                };
                finger.p = p;
                finger.under = under;
                if finger.bound || !self.playing {
                    return;
                }
                let main = self.main.is_some_and(|(f, _)| f == id);
                if self.press(id, hits, now) {
                    if main {
                        self.main = None;
                        self.end_pinch();
                    } else if self.second == Some(id) {
                        self.end_pinch();
                    }
                } else if self.main.is_none() && under == Under::World {
                    self.main = Some((id, now));
                    self.click = Some(p);
                } else if self.second == Some(id)
                    && let Some(distance) = self.distance()
                {
                    // Only the second finger drives the zoom, from a twentieth of the diagonal.
                    let delta = (distance - self.anchor) / self.view.logical.length().max(1.);
                    if self.pinching || delta.abs() > 0.05 {
                        self.pinching = true;
                        self.anchor = distance;
                        self.zoom = (1. + self.zoom) * (1. + delta * 3.) - 1.;
                    }
                }
            }
            TouchPhase::Ended | TouchPhase::Canceled => {
                self.fingers.remove(&id);
                for owner in &mut self.owners {
                    if owner.is_some_and(|(f, _)| f == id) {
                        *owner = None;
                    }
                }
                // A remaining pinch finger takes the world over once it moves.
                if self.main.is_some_and(|(f, _)| f == id) {
                    self.main = None;
                    self.end_pinch();
                } else if self.second == Some(id) {
                    self.end_pinch();
                }
            }
        }
    }

    /// Publish this frame's state. Returns the relative zoom change.
    fn sample(&mut self, now: f32) -> f32 {
        let tapped = std::mem::take(&mut self.tapped);
        let down = std::array::from_fn(|i| tapped[i] || self.owners[i].is_some());
        let pressed = |i: usize| tapped[i] || down[i] && !self.down[i];
        self.jump_edge = pressed(JUMP) || pressed(WIDE_JUMP);
        self.down = down;
        self.held = down;
        for (i, limit) in [
            (LEFT, ARROW_LIMIT),
            (RIGHT, ARROW_LIMIT),
            (PUNCH, PUNCH_LIMIT),
        ] {
            if self.owners[i].is_some_and(|(_, since)| now - since >= limit) {
                self.held[i] = false;
            }
        }

        self.mouse.clear();
        if let Some(p) = self.click {
            // Separate a new contact from the previous one by a released frame.
            if self.mouse.pressed(MouseButton::Left) {
                self.mouse.release(MouseButton::Left);
            } else {
                self.mouse.press(MouseButton::Left);
                self.point = Some(p);
                self.click = None;
            }
        } else if let Some((finger, since)) = self
            .main
            .and_then(|(id, since)| Some((self.fingers.get(&id)?, since)))
        {
            let expired = self.playing && !finger.bound && now - since >= PUNCH_LIMIT;
            self.point = (!self.pinching && !expired).then_some(finger.p);
        } else {
            self.mouse.release(MouseButton::Left);
            if !self.mouse.just_released(MouseButton::Left) {
                self.point = None;
            }
        }
        std::mem::take(&mut self.zoom)
    }
}

fn editing(c: &Client) -> bool {
    c.message.is_none()
        && c.login_screen.is_none()
        && (c.focused.is_some()
            || c.hud.chat_open
            || (c.dialog_view.focus.is_some()
                && c.connection
                    .as_ref()
                    .is_some_and(|x| x.session.dialog.is_some())))
}

pub(super) fn touches(
    #[cfg(target_os = "ios")] _main: bevy::ecs::system::NonSendMarker,
    frame: Res<Frame>,
    entity: Single<Entity, With<PrimaryWindow>>,
    mut pad: ResMut<Pad>,
    mut events: MessageReader<TouchInput>,
    window: Single<&Window, With<PrimaryWindow>>,
    mut c: ResMut<Client>,
    time: Res<Time>,
    mut wheel: MessageWriter<MouseWheel>,
) {
    let metrics = Metrics {
        screen: window.size(),
        scale: window.scale_factor(),
        keyboard: window.height(),
        ..default()
    };
    #[cfg(target_os = "ios")]
    let metrics = {
        let mut next = metrics;
        native_metrics(*entity, &mut next);
        next
    };
    let field = if editing(&c) {
        frame
            .canvas
            .hits
            .iter()
            .filter(|hit| match hit.action {
                Action::Field(i) => c.focused == Some(i),
                Action::DialogInput(i) => c.dialog_view.focus == Some(i),
                Action::WorldChat => c.hud.chat_open,
                _ => false,
            })
            .max_by(|a, b| a.rect.w.total_cmp(&b.rect.w))
            .map(|hit| hit.rect.y + hit.rect.h)
    } else {
        None
    };
    let view = View::layout(metrics, field, window.focused);
    if view != pad.view {
        pad.view = view;
        pad.release_all();
        c.hud.panel_drag = None;
        c.dirty = true;
    }
    let game = playing(&c);
    // Opening a menu or dialog drops every held control.
    if game != pad.playing {
        pad.playing = game;
        pad.release_all();
    }
    let shown = c.toggles[0]
        && c.page == Page::World
        && !c.hud.menu_open
        && !c.hud.chat_open
        && c.login_screen.is_none()
        && !c.connection.as_ref().is_some_and(|x| x.session.trading());
    let alpha = if shown {
        (pad.alpha + time.delta_secs() * buttons::ALPHA / buttons::FADE_SECONDS).min(buttons::ALPHA)
    } else {
        0.
    };
    let controls = (alpha > 0.).then_some(buttons::Controls {
        add_jump: c.toggles[4],
        wide_screen: view.size.x * metrics.scale > 1600.,
        alpha,
    });
    if controls != c.hud.touch {
        c.hud.touch = controls;
        c.dirty = true;
    }
    pad.alpha = alpha;
    if !window.focused {
        events.clear();
        pad.release_all();
        pad.sample(time.elapsed_secs());
        return;
    }
    let now = time.elapsed_secs();
    // Lists have no scroll wheel here, so a drag scrolls and a tap acts on release.
    let list = c.message.is_none()
        && c.login_screen.is_none()
        && c.dialog_view.picking.is_none()
        && (scroll_max(c.page) > 0.
            || c.connection
                .as_ref()
                .is_some_and(|x| x.session.dialog.is_some()));
    for e in events.read() {
        let p = view.map(e.position);
        let hit = frame
            .canvas
            .hits
            .iter()
            .rev()
            .find(|hit| hit.contains(p.x, p.y))
            .map(|hit| hit.action);
        if e.phase == TouchPhase::Started {
            if p.x < 0. || p.x >= view.width() || p.y < view.crop || p.y >= view.crop + view.visible
            {
                continue;
            }
            if p.y < view.crop + 60. && p.x >= view.width() - 120. {
                if editing(&c) {
                    c.focused = None;
                    c.hud.chat_open = false;
                    c.dialog_view.focus = None;
                    c.dirty = true;
                    continue;
                } else if c.page == Page::Title {
                    pad.diagnostics = !pad.diagnostics;
                    c.dirty = true;
                    continue;
                }
            }
            if list && pad.scroll.is_none() && !matches!(hit, Some(Action::Slider(_))) {
                pad.scroll = Some((e.id, p, false));
                continue;
            }
        }
        if e.phase == TouchPhase::Canceled {
            pad.release_all();
            c.hud.panel_drag = None;
            continue;
        }
        if let Some((id, last, moved)) = pad.scroll
            && id == e.id
        {
            if e.phase == TouchPhase::Ended {
                pad.scroll = None;
                if !moved {
                    pad.click = Some(last);
                }
            } else if moved || (p.y - last.y).abs() > TAP_SLOP {
                // One wheel step scrolls 40 units of the 768-unit page.
                wheel.write(MouseWheel {
                    unit: MouseScrollUnit::Line,
                    x: 0.,
                    y: (p.y - last.y) * 768. / view.height() / 40.,
                    window: *entity,
                });
                pad.scroll = Some((id, p, true));
            }
            continue;
        }
        let under = match hit {
            None => Under::World,
            Some(Action::SelectItem(_)) => Under::Slot,
            Some(_) => Under::Control,
        };
        let hits = match c.hud.touch.filter(|_| game) {
            Some(controls) => {
                let at = [view.width(), view.height()];
                buttons::hits(&buttons::for_hud(at, &c.hud, controls), p.to_array())
            }
            None => [false; COUNT],
        };
        pad.update(e.id, e.phase, p, hits, under, now);
    }
    let zoom = pad.sample(now);
    if !game {
        return;
    }
    if pad.mouse.pressed(MouseButton::Left) && pad.main_is_bound() {
        // Sliding off a HUD button must not start punching the world.
        c.dialog_pointer_blocked = true;
    }
    if zoom != 0.
        && let Some(conn) = &mut c.connection
    {
        let session = &mut conn.session;
        session.camera_viewport(view.width(), true);
        session.avatars.zoom_by(zoom);
        c.zoom_save = session.avatars.zoom;
        c.dirty = true;
    }
}

/// Gives the shared input the view and the finger that acts as the mouse.
pub(super) fn publish(pad: Res<Pad>, mut view: ResMut<View>, mut mouse: ResMut<ButtonInput<MouseButton>>) {
    *view = pad.view.with_point(pad.point);
    *mouse = pad.mouse.clone();
}

pub(super) fn keyboard(mut window: Single<&mut Window, With<PrimaryWindow>>, c: Res<Client>) {
    let enabled = window.focused && editing(&c);
    if window.ime_enabled != enabled {
        window.ime_enabled = enabled;
    }
}

pub(super) fn enter(e: &KeyboardInput) -> bool {
    matches!(&e.logical_key,Key::Character(s) if s.as_str()=="\n" || s.as_str()=="\r")
        || e.logical_key == Key::Enter
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn safe_canvas_round_trip() {
        for (w, h, l, r, b) in [
            (926., 428., 47., 47., 21.),
            (852., 393., 59., 59., 21.),
            (1024., 768., 0., 0., 20.),
            (667., 375., 0., 0., 0.),
            (926., 428., 47., 0., 21.),
        ] {
            for keyboard in [h, 180.] {
                let m = Metrics {
                    screen: Vec2::new(w, h),
                    scale: 3.,
                    insets: [l, 0., r, b],
                    keyboard,
                };
                let v = View::layout(m, Some(370.), true);
                let mut sprite = Sprite::default();
                let mut transform = Transform::default();
                v.present(&mut sprite, &mut transform);
                let d = sprite.custom_size.unwrap();
                let origin =
                    (m.screen - d) * 0.5 + transform.translation.truncate() * Vec2::new(1., -1.);
                assert!(origin.distance(Vec2::new(l, 0.)) < 0.001);
                assert!((d.x - (w - l - r)).abs() < 0.001);
                assert!((d.y - keyboard.min(h - b)).abs() < 0.001);
                let rect = sprite.rect.unwrap();
                assert!(rect.min.y <= 330. && rect.max.y >= 370.);
                for f in [Vec2::ZERO, Vec2::splat(0.5), Vec2::ONE] {
                    assert!(v.map(origin + f * d).distance(rect.min + rect.size() * f) < 0.001);
                }
            }
        }
    }
    const NONE: [bool; COUNT] = [false; COUNT];
    fn on(i: usize) -> [bool; COUNT] {
        std::array::from_fn(|b| b == i)
    }
    fn pad() -> Pad {
        Pad {
            playing: true,
            view: View {
                logical: Vec2::new(1024., 768.),
                ..default()
            },
            ..default()
        }
    }
    use TouchPhase::{Ended, Moved, Started};

    /// Replays finger paths recorded against the running 2.994 client. Every key change
    /// has to land on the same frame, and every zoom step has to match.
    #[test]
    fn native_touch_paths_replay_exactly() {
        let data: serde_json::Value = serde_json::from_str(include_str!(
            "../../../docs/evidence/touch-controls/native-touch.json"
        ))
        .unwrap();
        let bar = render::Rect { x: 342., y: 668., w: 340., h: 100. };
        let mut transitions = 0;
        for case in data["cases"].as_array().unwrap() {
            let name = case["name"].as_str().unwrap();
            let controls = buttons::Controls {
                add_jump: true,
                wide_screen: false,
                alpha: buttons::ALPHA,
            };
            let mut layout = buttons::layout([1024., 768.], bar, controls);
            layout[WIDE_JUMP].enabled = case["wideDisabled"].is_null();
            let events = case["events"].as_array().unwrap();
            let n = |v: &serde_json::Value| v.as_f64().unwrap() as f32;
            let last = events.last().unwrap()[0].as_u64().unwrap();
            let mut pad = pad();
            let mut held = [false; 4];
            let mut ours = Vec::new();
            let expected_zoom: Vec<f32> = case["zoom"]
                .as_array()
                .map_or(Vec::new(), |z| z.iter().map(n).collect());
            let mut zoom = expected_zoom.first().copied().unwrap_or(2.);
            let mut zooms = vec![zoom];
            for frame in 1..=last + 1 {
                for e in events.iter().filter(|e| e[0].as_u64() == Some(frame)) {
                    let p = Vec2::new(n(&e[2]), n(&e[3]));
                    let under = if p.x >= 342. && p.x < 682. && p.y >= 668. {
                        Under::Slot
                    } else if p.x >= 940. && p.y < 310. {
                        Under::Control
                    } else {
                        Under::World
                    };
                    let phase = match e[1].as_str().unwrap() {
                        "down" => Started,
                        "move" => Moved,
                        _ => Ended,
                    };
                    let hits = buttons::hits(&layout, p.to_array());
                    pad.update(e[4].as_u64().unwrap(), phase, p, hits, under, 0.);
                }
                let change = pad.sample(0.);
                if change != 0. {
                    zoom *= 1. + change;
                    zooms.push(zoom);
                }
                let now = [pad.held[LEFT], pad.held[RIGHT], pad.held[PUNCH], pad.jumping()];
                for i in 0..4 {
                    if now[i] != held[i] {
                        ours.push((frame, i, now[i]));
                    }
                }
                held = now;
            }
            let mut state = [false; 4];
            let mut native = Vec::new();
            for k in case["keys"].as_array().unwrap() {
                let i = ["left", "right", "punch", "jump"]
                    .iter()
                    .position(|v| Some(*v) == k[1].as_str())
                    .unwrap();
                let down = n(&k[2]) != 0.;
                if state[i] != down {
                    native.push((k[0].as_u64().unwrap(), i, down));
                    state[i] = down;
                }
            }
            native.sort();
            ours.sort();
            assert_eq!(ours, native, "{name}");
            transitions += native.len();
            assert_eq!(zooms.len(), expected_zoom.len().max(1), "{name}");
            for (a, b) in zooms.iter().zip(&expected_zoom) {
                assert!((a - b).abs() < 0.002, "{name}: {a} != {b}");
            }
        }
        assert!(transitions > 60, "{transitions}");
    }

    #[test]
    fn world_touch_is_immediate_and_pauses_only_while_pinching() {
        let mut p = pad();
        let at = Vec2::new(588., 538.);
        p.update(0, Started, at, NONE, Under::World, 0.);
        p.sample(0.);
        assert!(p.mouse.just_pressed(MouseButton::Left) && p.point == Some(at));
        p.update(1, Started, Vec2::new(400., 538.), NONE, Under::World, 0.);
        p.sample(0.);
        assert_eq!(p.point, Some(at));
        p.update(1, Moved, Vec2::new(300., 538.), NONE, Under::World, 0.);
        assert!(p.sample(0.) > 0.);
        assert!(p.point.is_none());
        p.update(1, Ended, Vec2::new(300., 538.), NONE, Under::World, 0.);
        p.sample(0.);
        assert!(p.mouse.pressed(MouseButton::Left) && p.point == Some(at));
        assert!(!p.mouse.just_pressed(MouseButton::Left));
    }
    #[test]
    fn finger_leaving_a_button_becomes_the_world_touch_but_a_hud_press_does_not_roam() {
        let mut p = pad();
        p.update(0, Started, Vec2::ONE, on(RIGHT), Under::World, 0.);
        p.sample(0.);
        assert!(p.held[RIGHT] && !p.mouse.pressed(MouseButton::Left));
        // Over a slot it neither clicks nor punches.
        p.update(0, Moved, Vec2::ONE, NONE, Under::Slot, 0.);
        p.sample(0.);
        assert!(!p.held[RIGHT] && !p.mouse.pressed(MouseButton::Left));
        p.update(0, Moved, Vec2::ONE, NONE, Under::World, 0.);
        p.sample(0.);
        assert!(p.mouse.just_pressed(MouseButton::Left));
        p.update(0, Ended, Vec2::ONE, NONE, Under::World, 0.);
        p.sample(0.);
        p.update(1, Started, Vec2::ONE, NONE, Under::Control, 0.);
        p.sample(0.);
        p.update(1, Moved, Vec2::ONE, on(JUMP), Under::World, 0.);
        p.sample(0.);
        assert!(!p.jumping() && p.main_is_bound());
    }
    #[test]
    fn hud_tap_takes_over_while_another_finger_holds_the_world() {
        let mut p = pad();
        p.update(0, Started, Vec2::ONE, NONE, Under::World, 0.);
        p.sample(0.);
        p.update(1, Started, Vec2::X, NONE, Under::Slot, 0.);
        p.sample(0.);
        assert!(p.mouse.just_released(MouseButton::Left));
        p.sample(0.);
        assert!(p.mouse.just_pressed(MouseButton::Left) && p.point == Some(Vec2::X));
    }
    #[test]
    fn long_holds_expire_like_native() {
        let mut p = pad();
        p.update(0, Started, Vec2::ZERO, on(LEFT), Under::World, 0.);
        p.update(1, Started, Vec2::ZERO, on(PUNCH), Under::World, 0.);
        p.update(2, Started, Vec2::ONE, NONE, Under::World, 0.);
        p.sample(10.9);
        assert!(p.held[LEFT] && p.held[PUNCH] && p.point.is_some());
        p.sample(11.1);
        assert!(p.held[LEFT] && !p.held[PUNCH] && p.point.is_none());
        p.sample(16.1);
        assert!(!p.held[LEFT]);
    }
    #[test]
    fn keyboard_and_rotation_leave_camera_units_stable() {
        let m = Metrics {
            screen: Vec2::new(926., 428.),
            scale: 3.,
            insets: [47., 0., 47., 21.],
            keyboard: 428.,
        };
        let full = View::layout(m, None, true);
        assert_eq!(full.logical, Vec2::new(1177., 576.));
        for y in [350., 240., 156., 428.] {
            let v = View::layout(Metrics { keyboard: y, ..m }, Some(540.), true);
            assert_eq!(v.logical, full.logical);
            assert!(v.crop + v.visible >= 540.);
            if y == 428. {
                assert_eq!(v.crop, 0.);
            }
        }
        for insets in [[47., 0., 0., 21.], [0., 0., 47., 21.]] {
            let v = View::layout(Metrics { insets, ..m }, None, true);
            assert_eq!(v.map(Vec2::new(insets[0], 0.)), Vec2::ZERO);
        }
    }
    #[test]
    fn quick_jump_between_frames_has_one_edge() {
        let mut p = pad();
        p.update(1, Started, Vec2::ZERO, on(JUMP), Under::World, 0.);
        p.update(1, Ended, Vec2::ZERO, on(JUMP), Under::World, 0.);
        p.sample(0.);
        assert!(p.jump_edge && p.jumping());
        p.sample(0.);
        assert!(!p.jump_edge && !p.jumping());
    }
    #[test]
    fn short_tap_survives_one_frame() {
        let mut p = pad();
        p.update(1, Started, Vec2::X, NONE, Under::World, 0.);
        p.update(1, Ended, Vec2::X, NONE, Under::World, 0.);
        p.sample(0.);
        assert!(p.mouse.just_pressed(MouseButton::Left) && p.point == Some(Vec2::X));
        p.sample(0.);
        assert!(p.mouse.just_released(MouseButton::Left));
        p.sample(0.);
        assert!(p.point.is_none());
    }
}
