//! What the keyboard, the mouse and the window did this frame.
use crate::render::{Action, Hit};
use crate::runtime::{client::Client, draw::Frame};
use bevy::{
    ecs::system::SystemParam,
    input::{keyboard::KeyboardInput, mouse::MouseWheel},
    prelude::*,
    window::PrimaryWindow,
};

#[derive(SystemParam)]
pub(in crate::runtime) struct Controls<'w, 's> {
    time: Res<'w, Time>,
    frame: Res<'w, Frame>,
    pub window: Single<'w, 's, &'static Window, With<PrimaryWindow>>,
    pub keys: Res<'w, ButtonInput<KeyCode>>,
    pub mouse: Res<'w, ButtonInput<MouseButton>>,
    /// The keys in the order they went down and up, with the text they type.
    pub typed: MessageReader<'w, 's, KeyboardInput>,
    pub wheel: MessageReader<'w, 's, MouseWheel>,
}

impl Controls<'_, '_> {
    pub fn now(&self) -> f32 {
        self.time.elapsed_secs()
    }

    /// Seconds since the last frame.
    pub fn delta(&self) -> f32 {
        self.time.delta_secs()
    }

    pub fn size(&self) -> [f32; 2] {
        [self.window.width(), self.window.height()]
    }

    /// Where the pointer is in the window.
    pub fn pointer(&self) -> Option<[f32; 2]> {
        self.window.cursor_position().map(|at| [at.x, at.y])
    }

    /// Where the pointer is in the units of the HUD.
    pub fn hud_pointer(&self) -> Option<[f32; 2]> {
        self.pointer().map(|point| self.to_hud(point))
    }

    /// The HUD is laid out for 1536 by 1152, whatever the window's size.
    pub fn to_hud(&self, [x, y]: [f32; 2]) -> [f32; 2] {
        [x * 1536. / self.window.width(), y * 1152. / self.window.height()]
    }

    /// The topmost button under the pointer.
    pub fn hit(&self) -> Option<Hit> {
        let [x, y] = self.pointer()?;
        self.frame.canvas.hits.iter().rev().find(|hit| hit.contains(x, y)).copied()
    }

    pub fn hover(&self) -> Option<Action> {
        self.hit().map(|hit| hit.action)
    }

    /// The left button went down.
    pub fn clicked(&self) -> bool {
        self.mouse.just_pressed(MouseButton::Left)
    }

    /// The left button is down.
    pub fn held(&self) -> bool {
        self.mouse.pressed(MouseButton::Left)
    }

    pub fn escape(&self) -> bool {
        self.keys.just_pressed(KeyCode::Escape)
    }

    pub fn enter(&self) -> bool {
        self.keys.any_just_pressed([KeyCode::Enter, KeyCode::NumpadEnter])
    }

    pub fn ctrl(&self) -> bool {
        self.keys.any_pressed([KeyCode::ControlLeft, KeyCode::ControlRight])
    }

    /// Drops the typed keys and the wheel's steps.
    pub fn discard(&mut self) {
        self.typed.clear();
        self.wheel.clear();
    }

    /// True while another program has the keyboard. What comes in meanwhile is dropped.
    pub fn away(&mut self) -> bool {
        if !self.window.focused {
            self.discard();
        }
        !self.window.focused
    }

    /// The button that a click in an open window hit. The world gets nothing of that click.
    pub fn window_click(&self, client: &mut Client) -> Option<Action> {
        if !self.clicked() {
            return None;
        }
        client.dialog_pointer_blocked = true;
        self.hover()
    }
}
