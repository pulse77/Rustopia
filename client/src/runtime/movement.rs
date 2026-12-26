//! The keys that move the local player, and the step they lead to.
use super::{
    Surface,
    client::{Client, camera},
    sounds::Sounds,
};
use crate::avatar::Input;
use crate::network::Session;
use crate::render::Page;
use bevy::prelude::*;

/// How long a held punch key keeps punching, in seconds.
const PUNCH_KEY_TIME: f32 = 11.;

pub(super) fn move_players(
    mut sounds: Sounds,
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    window: Surface,
    mut client: ResMut<Client>,
    mut scripted: ResMut<crate::control::Held>,
    #[cfg(target_os = "ios")] pad: Res<super::mobile::Pad>,
    #[cfg(feature = "mod-menu")] mut mods: ResMut<crate::mod_menu::ModMenu>,
) {
    let client = &mut *client;
    let (now, dt) = (time.elapsed_secs(), time.delta_secs());
    let size = [window.width(), window.height()];
    while let Some(sound) = client.session_mut().and_then(|session| session.take_sound()) {
        sounds.play(client, sound.file, 1.);
    }
    if let Some(sound) = client.advance_shop(now, dt, size) {
        sounds.play(client, sound.file(), 1.);
    }
    if client.page != Page::World {
        return;
    }
    client.dirty = true;
    // --control and script movement ignores window focus, so an automated client keeps moving
    // in the background. Menus, chat and dialogs still block it.
    let scripted = scripted.input(now);
    let free = client.moves_freely();
    let active = window.focused && free;
    let door = client.session().and_then(|session| session.standing_door());
    let pressed = if active { walk_keys(&keys, !client.space_punches(), door.is_some()) } else { Input::default() };
    #[cfg(target_os = "ios")]
    let pressed = if active { either(pressed, pad.input()) } else { pressed };
    let input = either(pressed, if free { scripted } else { Input::default() });
    let punching = client.punch_key(active && keys.pressed(KeyCode::Space), now);
    // The on-screen button punches whatever the spacebar option says.
    #[cfg(target_os = "ios")]
    let punching = punching || active && pad.punching();

    let Some(connection) = &mut client.connection else { return };
    let session = &mut connection.session;
    // Refusals (reload, no Fist) are silent, as with the native button.
    let _ = session.punch_held(punching && !session.trading());
    if active {
        trade_keys(session, &keys);
        door_keys(session, &keys, door);
    }
    #[cfg(feature = "mod-menu")]
    let step = mods.before_step(connection, input, dt);
    #[cfg(not(feature = "mod-menu"))]
    let step = Some((input, dt));
    if let Some((input, dt)) = step {
        let session = &mut connection.session;
        if let Some(camera) = camera(session, &client.hud, size) {
            let [x, y] = camera.origin;
            session.view = Some([x, y, x + size[0] / camera.zoom, y + size[1] / camera.zoom]);
        }
        // Down key (5.43 SetDownKeyState): a ghost sinks through floors while it is held.
        if let Some(player) = session.avatars.local_mut() {
            player.down_key = active && keys.any_pressed([KeyCode::ArrowDown, KeyCode::KeyS]);
        }
        connection.move_players(input, dt);
    }
    sounds.play_world(client, size);
}

impl Client {
    /// No message, menu, chat or dialog holds the player. Touch controls are also off while
    /// the player's pets fight.
    fn moves_freely(&self) -> bool {
        let held = |session: &Session| session.dialog_open() || session.avatars.pet_battle().is_some();
        self.message.is_none() && !self.hud.menu_open && !self.hud.chat_open && !self.session().is_some_and(held)
    }

    /// 5.43 NetControllerLocal::OnPunch 140b9a6f0: while the punch key is held the button
    /// punch repeats each update (paced by the punch reload) for up to 10 s of holding.
    fn punch_key(&mut self, space: bool, now: f32) -> bool {
        if !(space && self.space_punches()) {
            self.punch_since = None;
            return false;
        }
        now - *self.punch_since.get_or_insert(now) < PUNCH_KEY_TIME
    }
}

/// Where the keys send the player. In front of a door the up arrow opens it instead.
fn walk_keys(keys: &ButtonInput<KeyCode>, space_jumps: bool, at_door: bool) -> Input {
    let jump = space_jumps && keys.pressed(KeyCode::Space)
        || keys.pressed(KeyCode::KeyW)
        || !at_door && keys.pressed(KeyCode::ArrowUp);
    let now =
        space_jumps && keys.just_pressed(KeyCode::Space) || keys.any_just_pressed([KeyCode::KeyW, KeyCode::ArrowUp]);
    Input {
        left: keys.any_pressed([KeyCode::KeyA, KeyCode::ArrowLeft]),
        right: keys.any_pressed([KeyCode::KeyD, KeyCode::ArrowRight]),
        jump,
        jump_pressed: jump && now,
    }
}

fn either(a: Input, b: Input) -> Input {
    Input {
        left: a.left || b.left,
        right: a.right || b.right,
        jump: a.jump || b.jump,
        jump_pressed: a.jump_pressed || b.jump_pressed,
    }
}

/// F6 offers the held item, F7 accepts the trade and F8 cancels it.
fn trade_keys(session: &mut Session, keys: &ButtonInput<KeyCode>) {
    if !session.trading() {
        return;
    }
    let command = if keys.just_pressed(KeyCode::F6) {
        format!("/offer {}", session.inventory.selected)
    } else if keys.just_pressed(KeyCode::F7) {
        "/accept".into()
    } else if keys.just_pressed(KeyCode::F8) {
        "/cancel".into()
    } else {
        return;
    };
    session.attempt(|session| session.send_chat(&command));
}

/// The up arrow enters the door the player stands at; E uses whatever is near.
fn door_keys(session: &mut Session, keys: &ButtonInput<KeyCode>, door: Option<[i32; 2]>) {
    if let Some(tile) = door.filter(|_| keys.just_pressed(KeyCode::ArrowUp)) {
        session.attempt(|session| session.activate_tile(tile));
    } else if keys.just_pressed(KeyCode::KeyE) {
        session.attempt(|session| session.activate_nearby());
    }
}
