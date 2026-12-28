//! The scripted checks behind `--smoke-test` and the `--auth-…-smoke` options.
//!
//! A check is a list of steps. Every 1.5 seconds the next one looks at the game and acts as
//! a player would; a step can also hold the check until the game is ready. What is wrong
//! panics.
mod menus;
mod sign_in;
mod world;

use super::{client::Client, draw::Frame, sounds::Music};
use crate::network::{Session, State};
use crate::render::{Action, Page};
use bevy::{
    ecs::system::SystemParam,
    input::{
        ButtonState,
        keyboard::{Key, KeyboardInput},
    },
    prelude::*,
    window::PrimaryWindow,
};

const STEP_TIME: f32 = 1.5;

/// Which check to play. Of several, the last one here counts.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Script {
    Menus,
    SignIn,
    /// Cancels a sign-in with the Cancel action.
    Cancel,
    /// The game server does not confirm the account.
    Unconfirmed,
    /// Ends sign-ins with Escape, the message box and the Cancel button.
    Dismiss,
}

impl Script {
    pub fn signs_in(self) -> bool {
        self != Self::Menus
    }
}

type Step = fn(&mut Stage) -> Progress;

enum Progress {
    /// Look again in the next frame.
    Wait,
    Next,
    /// The check is over.
    Done,
}
use Progress::{Done, Next, Wait};

#[derive(Resource)]
pub(super) struct Smoke {
    steps: Vec<Step>,
    step: usize,
    /// Some steps note something here for the later ones.
    connecting: bool,
    deadline: f32,
    walk_start: f32,
    tile: [i32; 2],
}

impl Smoke {
    /// `online` adds a visit to the private server's world TEST to the menus.
    pub fn new(script: Script, online: bool) -> Self {
        let steps = match script {
            Script::Menus if online => [menus::STEPS, world::STEPS].concat(),
            Script::Menus => [menus::STEPS, &[menus::passed]].concat(),
            Script::SignIn => sign_in::STEPS.to_vec(),
            Script::Cancel => sign_in::CANCEL.to_vec(),
            Script::Unconfirmed => sign_in::UNCONFIRMED.to_vec(),
            Script::Dismiss => sign_in::DISMISS.to_vec(),
        };
        Self { steps, step: 0, connecting: false, deadline: 0., walk_start: 0., tile: [0; 2] }
    }
}

pub(super) fn smoke(mut stage: Stage, mut exit: MessageWriter<AppExit>) {
    let index = stage.run.step;
    if stage.now() < (index as f32 + 1.) * STEP_TIME {
        return;
    }
    let step = stage.run.steps[index];
    match step(&mut stage) {
        Wait => {}
        Next => stage.run.step += 1,
        Done => {
            exit.write(AppExit::Success);
        }
    }
}

/// The game, as a step sees and plays it.
#[derive(SystemParam)]
pub(super) struct Stage<'w, 's> {
    run: ResMut<'w, Smoke>,
    client: ResMut<'w, Client>,
    frame: Res<'w, Frame>,
    time: Res<'w, Time>,
    window: Single<'w, 's, Entity, With<PrimaryWindow>>,
    keyboard: MessageWriter<'w, KeyboardInput>,
    music: Query<'w, 's, &'static AudioSink, With<Music>>,
    commands: Commands<'w, 's>,
}

impl Stage<'_, '_> {
    fn now(&self) -> f32 {
        self.time.elapsed_secs()
    }

    fn act(&mut self, action: Action) {
        let now = self.now();
        self.client.action(action, now);
    }

    fn open(&mut self, page: Page) {
        let now = self.now();
        self.client.navigate(page, now);
    }

    /// The last drawn frame has a button for this.
    fn shows(&self, action: Action) -> bool {
        self.frame.canvas.hits.iter().any(|hit| hit.action == action)
    }

    fn is_in(&self, state: State) -> bool {
        self.client.session().is_some_and(|session| session.state == state)
    }

    fn session(&self) -> &Session {
        self.client.session().expect("smoke check disconnected")
    }

    fn session_mut(&mut self) -> &mut Session {
        self.client.session_mut().expect("smoke check disconnected")
    }

    fn enter_test_world(&mut self) {
        self.client.selector.name = "TEST".into();
        self.act(Action::EnterWorld);
    }

    fn key(&mut self, key_code: KeyCode, logical_key: Key, state: ButtonState) {
        let text = match &logical_key {
            Key::Character(text) => Some(text.clone()),
            _ => None,
        };
        self.keyboard.write(KeyboardInput { key_code, logical_key, state, text, repeat: false, window: *self.window });
    }

    /// Replaces the text of a field.
    fn type_into(&mut self, field: usize, text: &str) {
        self.act(Action::Field(field));
        self.client.selected = true;
        self.key(KeyCode::KeyT, Key::Character(text.into()), ButtonState::Pressed);
    }
}
