//! Each frame's network poll, and what the client shows of it.
use super::{
    client::{Client, field},
    login_screen::RETRIES,
    menu_check::MenuCheck,
};
use crate::network::{
    CONSOLE_HISTORY_LIMIT, Connection, Session, State,
    auth::{controller::Progress, diagnostics},
    diagnostics::SessionEvent,
    local_icon_state,
};
use crate::render::Page;
use crate::{battle, protocol, secondary, small_gaps, storage};
use bevy::prelude::*;
use std::time::Instant;

pub(super) fn poll_network(time: Res<Time>, mut client: ResMut<Client>, check: Res<MenuCheck>) {
    let client = &mut *client;
    let now = time.elapsed_secs();
    client.poll_auth(now);
    if client.connection.is_none() {
        client.poll_reconnect(now);
        client.poll_discovery();
    }
    // Taken out meanwhile: most steps change both the session and the client.
    if let Some(mut connection) = client.connection.take()
        && client.follow(&mut connection, now, time.delta_secs(), check.running())
    {
        client.connection = Some(connection);
    }
}

impl Client {
    /// Polls the server and shows what changed. False once the connection is of no more use.
    /// A menu check stores nothing and never signs in again by itself.
    fn follow(&mut self, connection: &mut Connection, now: f32, dt: f32, checking: bool) -> bool {
        let was_trading = connection.session.trading();
        let previous = diagnostics::stage(&connection.session.state);
        let icon = local_icon_state(connection.session.dialog_open(), self.hud.chat_open, &self.hud.chat_text);
        connection.session.set_icon_state(icon);
        connection.session.swear.set(self.source.integer("swearFilter", 0) != 0);
        connection.poll();
        self.sync_hud(&mut connection.session, dt);
        self.show_download(connection);
        let session = &mut connection.session;
        if self.live {
            record_admission(session, previous);
        }
        if self.reconnects(session, now) {
            return false;
        }
        if self.connection_options.profile.modern() {
            match self.auth.observe(connection, self.live, self.auth_account_mode, Instant::now()) {
                Progress::Pending => {}
                Progress::Confirmed => self.account_confirmed(checking),
                Progress::Ended(reason) => {
                    self.sign_in_ended(&connection.session, reason, now, checking);
                    return false;
                }
            }
        }
        let session = &mut connection.session;
        if !was_trading && session.trading() && !self.hud.inventory_open {
            self.hud.inventory_open = true;
            self.hud.inventory_y = 956.;
        }
        self.keep_account(session);
        if self.dialog_view.revision != session.dialog_revision {
            self.show_dialog(session, now);
        }
        match session.state {
            State::WorldSelectReady if self.awaits_account() => {
                // Do not expose world selection until the new connection confirms
                // the account identity.
                self.message = Some("Waiting for account confirmation...".into());
                return true;
            }
            State::WorldSelectReady => self.show_world_select(session, now),
            State::WorldLoaded => self.show_world(session),
            _ if !matches!(self.page, Page::WorldSelect | Page::World) => {
                let status = session.status();
                if self.message.as_ref() != Some(&status) {
                    self.message = Some(status);
                    self.dirty = true;
                }
            }
            _ => {}
        }
        self.read_console(session);
        let ended = matches!(session.state, State::Failed(_) | State::Disconnected);
        if ended {
            self.message = Some(session.status());
            self.selector.waiting = false;
            self.dirty = true;
        }
        !ended
    }

    /// Hands the session's state to the HUD, and the HUD's to the session.
    fn sync_hud(&mut self, session: &mut Session, dt: f32) {
        let hud = &mut self.hud;
        // Quick-slot work from snapshots, pickups and emptied stacks (5.63 PlayerItems).
        hud.in_ftue = session.in_ftue();
        let flags = session.avatars.local().map_or(0, |player| player.state[1]);
        hud.hides_exit = small_gaps::hides_exit(session.touch.ftue_switch, flags);
        if let Some(percent) = session.touch.inventory_percent.take() {
            small_gaps::set_inventory_height(hud, percent);
        }
        if session.avatars.effects.ui.update(hud, dt) {
            session.gem_counter.wake();
        }
        let bits = self.source.integer("Client", 0);
        hud.hide_billboards = bits & secondary::DISABLE_BILLBOARD != 0;
        hud.hide_guild = bits & secondary::DISABLE_GUILD_FLAG != 0;
        hud.hide_player_text = bits & secondary::DISABLE_PLAYER_TEXT != 0;
        hud.bubble_opacity = self.settings.bubble_opacity;
        hud.offers_security = session.offers_security();
        session.follow_guide_camera();
        session.inventory.planter = session.planter;
        session.inventory.tracked = session.magic_compass_item;
        hud.sync_quick_slots(&mut session.inventory, session.items.as_deref());
    }

    fn show_download(&mut self, connection: &Connection) {
        let Some(screen) = &mut self.login_screen else { return };
        let progress = connection.update_progress();
        if screen.progress != progress {
            screen.progress = progress;
            self.dirty = true;
        }
    }

    /// A drop after logon, `logon_fail` after a transfer, or a connect timeout:
    /// 5.63 reconnects instead of ending the session (`DoReconnect`).
    fn reconnects(&mut self, session: &mut Session, now: f32) -> bool {
        let Some(delay) = session.reconnect_delay() else { return false };
        if self.live {
            diagnostics::record("reconnect scheduled");
        }
        self.selector.log.extend(session.console.drain(..));
        self.schedule_reconnect(delay, now);
        true
    }

    /// Every game-server hop (world joins included) confirms the account again.
    fn account_confirmed(&mut self, checking: bool) {
        self.reconnecting = false;
        self.version_retry = None;
        // Announce only the sign-in itself, which still shows its login screen.
        if self.login_screen.is_some() {
            self.message = self.auth.state.status_line();
        }
        if !self.live || checking {
            return;
        }
        // Remember a version the live server accepted after an update notice.
        let version = protocol::modern_version();
        if version != protocol::DEFAULT_MODERN_VERSION && storage::load_game_version().as_deref() != Some(version) {
            let _ = storage::save_game_version(version);
        }
        #[cfg(any(windows, target_os = "linux"))]
        if let Some((name, password)) = self.pending_live_login.take()
            && crate::live_credentials::LIVE.save(&name, &password).is_err()
        {
            self.message = Some("Signed in, but the Grow ID could not be saved.".into());
        }
    }

    /// The server refused the login or left during it. Some reasons are worth another try.
    fn sign_in_ended(&mut self, session: &Session, reason: String, now: f32, checking: bool) {
        self.pending_live_login = None;
        self.selector.waiting = false;
        if let Some(required) = &session.required_version {
            return self.version_refused(required, now, checking);
        }
        let transient = !session.logon_rejected
            && match &session.state {
                State::Disconnected => true,
                State::Failed(reason) => reason.contains("timed out"),
                _ => false,
            };
        // Retrying a web sign-in would reopen its window unasked.
        if transient
            && !checking
            && !self.auth_web
            && let Some(screen) = &mut self.login_screen
            && screen.retry(now, "Game connection interrupted.", RETRIES)
        {
            self.message = None;
            self.dirty = true;
            return;
        }
        self.stop_sign_in(reason, now);
    }

    /// The server wants another game version: a newer one is tried at once.
    fn version_refused(&mut self, required: &str, now: f32, checking: bool) {
        let current = protocol::modern_version();
        let newer = protocol::version_key(required) > protocol::version_key(current);
        let retried = self.version_retry.as_deref() == Some(required);
        if self.live
            && newer
            && !retried
            && !checking
            && let Some(screen) = &mut self.login_screen
            && protocol::set_modern_version(required).is_ok()
        {
            self.version_retry = Some(required.into());
            // Reconnect at once: a version change, not a transport backoff.
            screen.log(&format!("Server requires version {required}; this client sent {current}. Updating..."));
            screen.retry_now(now);
            self.message = None;
            self.dirty = true;
            return;
        }
        let reason = format!("Update required: the server asks for version {required}; this client sent {current}.");
        self.stop_sign_in(reason, now);
    }

    fn stop_sign_in(&mut self, reason: String, now: f32) {
        self.version_retry = None;
        self.login_screen = None;
        self.navigate(Page::Online, now);
        self.message = Some(reason);
    }

    /// Takes over the Grow ID that the server created or changed.
    fn keep_account(&mut self, session: &mut Session) {
        let Some((name, password)) = session.account_update.take() else { return };
        self.settings.grow_id = name;
        self.edited_fields[field::GROW_ID] = true;
        if let Some(password) = password {
            self.settings.password = password;
            self.settings.use_grow_id = true;
            self.edited_fields[field::PASSWORD] = true;
        }
        self.dirty = true;
    }

    /// The server opened, replaced or closed a dialog.
    fn show_dialog(&mut self, session: &mut Session, now: f32) {
        self.load_dialog_art(session);
        self.shop_drag.stop();
        let dialog = session.dialog.as_ref();
        self.dialog_view = crate::dialog_view::View {
            revision: session.dialog_revision,
            opened_at: Some(now),
            focus: dialog.and_then(|dialog| dialog.initial_focus()),
            ..Default::default()
        };
        self.focused = None;
        self.hud.menu_open = false;
        self.hud.chat_open = false;
        if session.picking_item() {
            self.hud.inventory_open = true;
            self.hud.inventory_y = 452.;
            self.hud.selection_source = None;
            self.hud.bag_row = 0.;
            self.hud.bag_drag.stop();
        } else if !session.trading() {
            self.hud.inventory_open = false;
        }
        self.hud.console_open = false;
        self.hud.panel_drag = None;
        self.hud.stop_scroll();
        self.dirty = true;
    }

    fn load_dialog_art(&mut self, session: &mut Session) {
        let Some(dialog) = &session.dialog else { return };
        let (assets, cache) = (&self.media_config.assets, &self.media_config.cache);
        let mut failed = None;
        if let Some(items) = &session.items {
            // Labels, icon buttons, check-icons and rating icons all need their sheets.
            for id in dialog.icon_ids() {
                if let Err(error) = self.world_renderer.load_item(id, items, assets, cache) {
                    failed = Some(error);
                }
            }
        }
        if let Some(shop) = &dialog.shop {
            for path in shop.textures() {
                self.resources.load_art(path, assets, cache);
            }
            if let Some(items) = &session.items {
                let mut ids = shop.extra.item_ids().into_iter();
                if let Some(error) = ids.find_map(|id| self.world_renderer.load_item(id, items, assets, cache).err()) {
                    failed = Some(error);
                }
            }
            self.shop_new_page = true;
        }
        if let Some(error) = failed {
            session.interaction_hint = error;
        }
    }

    /// Opens the world page, and loads what a changed world shows.
    fn show_world(&mut self, session: &mut Session) {
        self.dirty = true;
        let entering = self.page != Page::World && !self.world_options;
        if !entering && self.scene_revision == session.scene_revision {
            return;
        }
        self.login_screen = None;
        if let Err(error) = self.load_world_art(session) {
            session.fail(error);
            return;
        }
        self.scene_revision = session.scene_revision;
        if entering {
            self.world_renderer.forget_world();
            self.hud = Default::default();
            self.page = Page::World;
            self.message = None;
            self.focused = None;
        }
    }

    fn load_world_art(&mut self, session: &Session) -> Result<(), String> {
        let (assets, cache) = (&self.media_config.assets, &self.media_config.cache);
        let (world, items) = (session.world.as_ref().unwrap(), session.items.as_ref().unwrap());
        let avatars = &session.avatars;
        let worn = avatars.actors.values().flat_map(|player| {
            player.clothing.into_iter().chain(player.custom.shown_items()).chain(player.styles.shown_items())
        });
        let carried = battle::CARRIED_SHEETS.into_iter().filter(|_| avatars.battle.active);
        let shown = session
            .partner_items()
            .chain(worn.filter(|&id| id != 0))
            .chain(avatars.effects.seed_flights().map(|flight| flight.item))
            .chain(avatars.battle_items())
            .chain(carried);
        for id in shown {
            let _ = self.world_renderer.load_item(id, items, assets, cache);
        }
        self.world_renderer.load(world, items, assets, cache)?;
        self.world_renderer.load_inventory(&session.inventory, items, assets, cache)
    }

    /// Moves new console lines to the log that the client shows.
    fn read_console(&mut self, session: &mut Session) {
        while let Some(line) = session.console.pop_front() {
            if let Some(screen) = &mut self.login_screen {
                screen.log(&line);
            }
            if let Some(events) = &mut session.events {
                events.push(SessionEvent::Console(line.clone()));
            }
            self.selector.log.push(line);
            if self.selector.log.len() > CONSOLE_HISTORY_LIMIT {
                self.selector.log.remove(0);
            }
            let added = self.console.added(&self.resources, &self.selector.log);
            self.hud.history_changed(self.console.rows.len(), added);
            self.dirty = true;
        }
    }
}

/// Writes the live login's progress to its diagnostics log.
fn record_admission(session: &mut Session, previous: &'static str) {
    for label in session.admission_events.drain(..) {
        diagnostics::record(label);
    }
    diagnostics::transition(previous, &session.state);
    if let Some(detail) = session.admission_timeout_detail {
        diagnostics::record(detail);
        diagnostics::admission_summary(&session.admission);
    }
}
