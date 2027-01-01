//! The keys that move the local player, and the step they lead to.
use super::{
    client::{Client, camera},
    sounds::Sounds,
};
use crate::avatar::Input;
use crate::inventory::FIST;
use crate::network::Session;
use crate::parity_script::{self, Scene, Touch};
use crate::render::{Action, Page};
use bevy::{prelude::*, window::PrimaryWindow};

/// How long a held punch key keeps punching, in seconds.
const PUNCH_KEY_TIME: f32 = 11.;

pub(super) fn move_players(
    mut sounds: Sounds,
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    window: Single<&Window, With<PrimaryWindow>>,
    mut client: ResMut<Client>,
    mut scripted: ResMut<crate::control::Held>,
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
    client.advance_bag(dt, size[1]);
    if client.parity.running() {
        let scene = client.script_scene();
        client.parity.check_scene(scene);
    }
    if client.page != Page::World {
        return;
    }
    client.dirty = true;
    // A `script` replaces every key and the mod menu until it ends.
    let parity = client.begin_script_update(now);
    // --control and script movement ignores window focus, so an automated client keeps moving
    // in the background. Menus, chat and dialogs still block it.
    let scripted = scripted.input(now);
    let free = client.moves_freely();
    let active = window.focused && free && parity.is_none();
    let door = client.session().and_then(|session| session.standing_door());
    let pressed = if active { walk_keys(&keys, !client.space_punches(), door.is_some()) } else { Input::default() };
    let input = either(pressed, if free { scripted } else { Input::default() });
    let punching = client.punch_key(active && keys.pressed(KeyCode::Space), now);

    let Some(connection) = &mut client.connection else { return };
    let session = &mut connection.session;
    // Refusals (reload, no Fist) are silent, as with the native button.
    let _ = session.punch_held(punching && !session.trading());
    if active {
        trade_keys(session, &keys);
        door_keys(session, &keys, door);
    }
    #[cfg(feature = "mod-menu")]
    let step = match parity {
        Some(input) => Some((input, dt)),
        None => mods.before_step(connection, input, dt),
    };
    #[cfg(not(feature = "mod-menu"))]
    let step = Some((parity.unwrap_or(input), dt));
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
    if parity.is_some() {
        client.end_script_update();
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

    /// Where a `script` can run now: the loaded world and the local avatar in it.
    pub(super) fn script_scene(&self) -> Option<Scene> {
        let session = self.session().filter(|_| self.page == Page::World)?;
        Some((session.world.as_ref()?.name.clone(), session.avatars.local()?.net_id))
    }

    /// Does what the running script wants before the next update, and returns its keys.
    fn begin_script_update(&mut self, now: f32) -> Option<Input> {
        let (input, touches) = self.parity.begin_update()?;
        if let Some(session) = self.session_mut() {
            // Nothing the mod menu left behind may move the avatar or lengthen its reach.
            session.mirror = None;
            session.interaction = Default::default();
            if let Some(player) = session.avatars.local_mut() {
                player.controls = Default::default();
                player.script = None;
            }
        }
        for touch in touches {
            if let Err(reason) = self.script_touch(touch, now) {
                self.parity.refuse(&reason);
            }
        }
        let Self { connection, parity, .. } = self;
        if let Some(connection) = connection {
            let avatars = &mut connection.session.avatars;
            avatars.stepped = None;
            if let Some(player) = avatars.local() {
                parity.before_update(parity_script::state(player));
            }
        }
        Some(input)
    }

    /// Selects the item and clicks the middle of the tile, as the player would.
    fn script_touch(&mut self, touch: Touch, now: f32) -> Result<(), String> {
        let (item, tile) = match touch {
            Touch::Select(item) => (item, None),
            Touch::Punch(tile) => (FIST, Some(tile)),
            Touch::Place(item, tile) => (item, Some(tile)),
        };
        let holds = |client: &Self| client.session().is_some_and(|session| session.inventory.selected == item);
        // A second click on the held item can use it, so only `select` asks for that.
        if tile.is_none() || !holds(self) {
            self.hud.selection_source = None;
            self.action(Action::SelectItem(item), now);
        }
        if !holds(self) {
            return Err(format!("item {item} is not selected"));
        }
        let Some(tile) = tile else { return Ok(()) };
        let session = self.session_mut().ok_or("not connected")?;
        let clicked = session.primary_pointer(tile.map(|v| v as f32 * 32. + 16.), true)?;
        let released = session.pointer_released()?;
        if clicked || released { Ok(()) } else { Err(format!("the click on {tile:?} did nothing")) }
    }

    /// Records the update that just ran for the script.
    fn end_script_update(&mut self) {
        let Self { connection, parity, .. } = self;
        let avatars = connection.as_ref().map(|connection| &connection.session.avatars);
        if let Some((avatars, player)) = avatars.and_then(|avatars| Some((avatars, avatars.local()?))) {
            let feet = crate::punch_effects::Body::of(player).at(0., 0.);
            let old = avatars.effects.native.alive().map(|p| (format!("old {}", p.kind), p.pos));
            // These lists hold kinds of both pools of the original.
            let effects = &avatars.effects;
            let own = effects.sparks.alive().chain(effects.trails.alive()).chain(effects.bits.alive());
            let old = old.chain(own.map(|(kind, at)| (format!("own {kind}"), at)));
            let new = avatars.v2.alive().map(|(kind, at)| (format!("v2 {kind}"), at));
            parity.count_particles(feet, old.chain(new));
        }
        match avatars.and_then(|avatars| avatars.stepped.zip(avatars.local())) {
            Some((dt, player)) => parity.end_update(dt, parity_script::state(player)),
            None => parity.fail("the avatar did not run an ordinary update"),
        }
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
