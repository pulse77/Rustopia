use super::*;
use bevy::input::touch::{TouchInput, TouchPhase};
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
#[derive(Default, Clone, Copy, PartialEq)]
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

#[derive(Default, Resource)]
pub(super) struct Pad {
    pub view: View,
    diagnostics: bool,
    fingers: BTreeMap<u64, (Vec2, Option<usize>)>,
    pub held: [bool; 4],
    pub jump_edge: bool,
    pub mouse: ButtonInput<MouseButton>,
    pub point: Option<Vec2>,
    pinch: bool,
    previous: Option<f32>,
    pending: bool,
    deadline: f32,
    tapped: [bool; 4],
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

fn buttons(c: &Client, w: f32) -> [render::Rect; 4] {
    let y = c.hud.inventory_top() * 0.5 - 104.;
    [10., 106., w - 194., w - 98.].map(|x| render::Rect {
        x,
        y,
        w: 88.,
        h: 82.,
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
    if !playing(c) {
        return;
    }
    for (i, r) in buttons(c, canvas.width as f32).into_iter().enumerate() {
        canvas.rect(
            r,
            if pad.held[i] {
                [25, 146, 177, 220]
            } else {
                [10, 30, 54, 175]
            },
        );
        let label = ["<", ">", "Punch", "Jump"][i];
        canvas.label(
            &c.resources,
            label,
            r.x + if i < 2 { 32. } else { 9. },
            r.y + 26.,
            if i < 2 { 30. } else { 21. },
            render::WHITE,
            true,
        );
    }
}

impl Pad {
    fn update(&mut self, id: u64, phase: TouchPhase, p: Vec2, button: Option<usize>) {
        match phase {
            TouchPhase::Started => {
                if let Some(i) = button {
                    self.tapped[i] = true;
                }
                if button.is_none() && self.fingers.values().any(|(_, b)| b.is_none()) {
                    // Preserve gesture ownership even if both touches end before sample().
                    self.pinch = true;
                    self.pending = false;
                    self.point = None;
                }
                self.fingers.insert(id, (p, button));
            }
            TouchPhase::Moved => {
                if let Some(f) = self.fingers.get_mut(&id) {
                    f.0 = p;
                }
            }
            TouchPhase::Ended | TouchPhase::Canceled => {
                self.fingers.remove(&id);
            }
        }
    }

    fn sample(&mut self, now: f32) -> Option<f32> {
        let jump = self.held[3];
        self.held = std::mem::take(&mut self.tapped);
        let mut free = Vec::new();
        for &(p, b) in self.fingers.values() {
            if let Some(i) = b {
                self.held[i] = true;
            } else {
                free.push(p);
            }
        }
        self.jump_edge = self.held[3] && !jump;
        self.mouse.clear();
        self.pinch = free.len() >= 2 || (self.pinch && !free.is_empty());
        let distance = (free.len() >= 2).then(|| free[0].distance(free[1]).max(8.));
        let zoom = distance
            .zip(self.previous)
            .map(|(d, old)| (d / old - 1.).clamp(-0.3, 0.3));
        self.previous = distance;
        if self.pinch {
            self.pending = false;
            self.point = None;
            self.mouse.release(MouseButton::Left);
        } else if let Some(&p) = free.first() {
            self.point = Some(p);
            if !self.pending || now >= self.deadline {
                self.mouse.press(MouseButton::Left);
                self.pending = false;
            }
        } else if self.pending {
            self.mouse.press(MouseButton::Left);
            self.pending = false;
        } else {
            self.mouse.release(MouseButton::Left);
            if !self.mouse.just_released(MouseButton::Left) {
                self.point = None;
            }
        }
        zoom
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
    #[cfg(target_os = "ios")] entity: Single<Entity, With<PrimaryWindow>>,
    mut pad: ResMut<Pad>,
    mut events: MessageReader<TouchInput>,
    window: Single<&Window, With<PrimaryWindow>>,
    mut c: ResMut<Client>,
    time: Res<Time>,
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
        *pad = Pad {
            view,
            diagnostics: pad.diagnostics,
            ..default()
        };
        c.hud.panel_drag = None;
        c.dirty = true;
    }
    if !window.focused {
        events.clear();
        return;
    }
    let game = playing(&c);
    for e in events.read() {
        let p = view.map(e.position);
        let b = game
            .then(|| {
                buttons(&c, view.width())
                    .iter()
                    .position(|r| r.contains(p.x, p.y))
            })
            .flatten();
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
            if b.is_none() {
                pad.point = Some(p);
                // Delay tile contact until the second finger has a chance to land.
                pad.pending = true;
                pad.deadline = time.elapsed_secs() + if game { 0.09 } else { 0. };
            }
        }
        if e.phase == TouchPhase::Canceled {
            *pad = Pad {
                view,
                diagnostics: pad.diagnostics,
                ..default()
            };
            c.hud.panel_drag = None;
            continue;
        }
        pad.update(e.id, e.phase, p, b);
    }
    let old = pad.held;
    let zoom = pad.sample(time.elapsed_secs());
    if old != pad.held {
        c.dirty = true;
    }
    if pad.pinch {
        c.hud.panel_drag = None;
    }
    if game
        && let Some(delta) = zoom
        && let Some(conn) = &mut c.connection
    {
        conn.session.camera_viewport(view.width(), true);
        conn.session.avatars.zoom_by(delta);
        c.dirty = true;
    }
    if game
        && pad.held[2]
        && let Some(conn) = &mut c.connection
        && let Some(a) = conn.session.avatars.local()
    {
        let target = [
            a.position[0] + a.size[0] * 0.5 + if a.facing_left { -32. } else { 32. },
            a.position[1] + a.size[1] * 0.5,
        ];
        let saved = conn.session.inventory.selected;
        conn.session.inventory.selected = 18;
        let result = conn.session.interact_at(target);
        conn.session.inventory.selected = saved;
        if let Err(error) = result {
            conn.session.interaction_hint = error;
        }
    }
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
    #[test]
    fn independent_holds_and_pinch_release() {
        let mut p = Pad::default();
        for i in [0, 2, 3] {
            p.update(i, TouchPhase::Started, Vec2::ZERO, Some(i as usize));
        }
        p.sample(0.);
        assert_eq!(p.held, [true, false, true, true]);
        assert!(p.jump_edge);
        p.update(4, TouchPhase::Started, Vec2::ZERO, None);
        p.update(5, TouchPhase::Started, Vec2::X * 100., None);
        p.sample(0.);
        assert!(!p.jump_edge);
        p.update(5, TouchPhase::Moved, Vec2::X * 120., None);
        assert!((p.sample(0.).unwrap() - 0.2).abs() < 1e-5);
        p.update(4, TouchPhase::Ended, Vec2::ZERO, None);
        p.sample(0.);
        assert!(!p.mouse.pressed(MouseButton::Left));
        assert!(p.held[0]);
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
    fn completed_pinch_never_becomes_a_tap() {
        let mut pad = Pad::default();
        for i in [0, 1] {
            pad.pending = true;
            pad.update(i, TouchPhase::Started, Vec2::X * i as f32, None);
        }
        for i in [0, 1] {
            pad.update(i, TouchPhase::Ended, Vec2::ZERO, None);
        }
        pad.sample(1.);
        assert!(!pad.mouse.pressed(MouseButton::Left));
        assert!(!pad.pinch);
    }
    #[test]
    fn quick_jump_between_frames_has_one_edge() {
        let mut p = Pad::default();
        p.update(1, TouchPhase::Started, Vec2::ZERO, Some(3));
        p.update(1, TouchPhase::Ended, Vec2::ZERO, None);
        p.sample(0.);
        assert!(p.jump_edge && p.held[3]);
        p.sample(0.);
        assert!(!p.jump_edge && !p.held[3]);
    }
    #[test]
    fn short_tap_survives_one_frame() {
        let mut p = Pad {
            pending: true,
            point: Some(Vec2::X),
            ..default()
        };
        p.sample(0.);
        assert!(p.mouse.just_pressed(MouseButton::Left));
        p.sample(0.);
        assert!(p.mouse.just_released(MouseButton::Left));
    }
}
