use super::*;
use bevy::input::touch::{TouchInput, TouchPhase};
use std::collections::BTreeMap;

// Keep the canvas in landscape design units, independent of Retina density.
pub(super) struct View {
    pub focused: bool,
    pub size: Vec2,
    logical: Vec2,
    offset: Vec2,
    pointer: Option<Vec2>,
}

impl View {
    pub fn new(window: &Window, pointer: Option<Vec2>) -> Self {
        let physical = window.size().max(Vec2::ONE);
        // Conservative symmetric margins for either notch orientation and home indicator.
        let pad = if physical.x > physical.y * 2.0 {
            64.
        } else {
            8.
        };
        let height = (physical.y - 44.).max(1.);
        let width = (physical.x - pad * 2.).clamp(1., height * 1.8);
        let size = Vec2::new(width, height);
        Self {
            focused: window.focused,
            size,
            logical: Vec2::new((576. * width / height).round().max(1.), 576.),
            offset: (physical - size) / 2.,
            pointer,
        }
    }
    fn map(&self, p: Vec2) -> Vec2 {
        (p - self.offset) * self.logical / self.size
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
    // Keep the active value visible even if UIKit covers the original field.
    if c.message.is_none() && c.login_screen.is_none() {
        let text = match c.focused {
            Some(1) => Some(c.auth_username.clone()),
            Some(2) => Some("*".repeat(c.auth_password.chars().count())),
            Some(5) => Some(c.selector.name.clone()),
            _ if c.hud.chat_open => Some(c.hud.chat_text.clone()),
            _ => None,
        };
        if let Some(value) = text {
            let w = canvas.width as f32;
            let start = value.chars().count().saturating_sub((w / 30.) as usize);
            let tail: String = value.chars().skip(start).collect();
            canvas.rect(
                render::Rect {
                    x: 0.,
                    y: 0.,
                    w,
                    h: 64.,
                },
                [10, 30, 54, 255],
            );
            canvas.label(&c.resources, &tail, 12., 14., 28., render::WHITE, true);
            canvas.label(
                &c.resources,
                "Done",
                w - 104.,
                14.,
                28.,
                render::WHITE,
                true,
            );
        }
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

pub(super) fn touches(
    mut pad: ResMut<Pad>,
    mut events: MessageReader<TouchInput>,
    window: Single<&Window, With<PrimaryWindow>>,
    mut c: ResMut<Client>,
    time: Res<Time>,
) {
    if !window.focused {
        *pad = Pad::default();
        events.clear();
        return;
    }
    let view = View::new(&window, None);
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
            if p.min_element() < 0. || p.x >= view.width() || p.y >= view.height() {
                continue;
            }
            if p.y < 64.
                && c.message.is_none()
                && c.login_screen.is_none()
                && (matches!(c.focused, Some(1 | 2 | 5)) || c.hud.chat_open)
            {
                if p.x >= view.width() - 120. {
                    c.focused = None;
                    c.hud.chat_open = false;
                    c.dirty = true;
                }
                continue;
            }
            if b.is_none() {
                pad.point = Some(p);
                // Delay tile contact until the second finger has a chance to land.
                pad.pending = true;
                pad.deadline = time.elapsed_secs() + if game { 0.09 } else { 0. };
            }
        }
        if e.phase == TouchPhase::Canceled {
            *pad = Pad::default();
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
    let enabled = window.focused
        && c.message.is_none()
        && c.login_screen.is_none()
        && (c.focused.is_some()
            || c.hud.chat_open
            || (c.dialog_view.focus.is_some()
                && c.connection
                    .as_ref()
                    .is_some_and(|x| x.session.dialog.is_some())));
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
    fn centered_canvas_round_trip() {
        for (w, h) in [(852, 393), (1024, 768), (667, 375)] {
            let window = Window {
                resolution: WindowResolution::new(w, h),
                ..default()
            };
            let v = View::new(&window, None);
            for f in [Vec2::ZERO, Vec2::splat(0.5), Vec2::ONE] {
                assert!(v.map(v.offset + f * v.size).distance(f * v.logical) < 0.001);
            }
            assert!(v.offset.y >= 21.);
            if w == 852 {
                assert!(v.offset.x >= 64.);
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
