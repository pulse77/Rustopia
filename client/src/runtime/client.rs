//! The client's state, which every part of the runtime shares.
use super::{login_screen, options::Options, saving};
use crate::avatar::Camera;
use crate::network::{
    Connection, ConnectionOptions, MediaConfig, Session,
    auth::{AuthState, controller::Controller},
    discovery,
};
use crate::render::{Action, AuthView, LoginMode, Page, Resources, View};
use crate::save::{self, Save, TitleSettings};
use crate::secondary::SecondaryState;
use crate::storage;
use crate::world_hud::Hud;
use crate::world_view::{Selector, WorldRenderer};
use bevy::prelude::Resource;
use std::{net::SocketAddr, path::PathBuf};

/// The text fields of the menus, by their number in `Action::Field`.
pub(super) mod field {
    pub const NAME: usize = 0;
    pub const GROW_ID: usize = 1;
    pub const PASSWORD: usize = 2;
    pub const PERSONAL_PASSWORD: usize = 3;
    pub const WORLD: usize = 5;
    pub const SERVER: usize = 6;
    pub const AUTH_SERVER: usize = 7;
}

/// `Client::camera` for code that already borrows the session.
pub(super) fn camera(session: &Session, hud: &Hud, size: [f32; 2]) -> Option<Camera> {
    let (world, items) = (session.world.as_ref()?, session.items.as_ref()?);
    Some(WorldRenderer::camera_with_hud(world, items, &session.avatars, size, hud))
}

#[derive(Resource)]
pub(super) struct Client {
    // The server and how to reach it.
    pub live: bool,
    pub endpoint: Option<SocketAddr>,
    /// What the player typed as the custom server.
    pub server_address: String,
    /// The menu that chooses between the live and the custom server.
    pub target_open: bool,
    pub connection_options: ConnectionOptions,
    /// The custom server's options while the live one is chosen.
    pub custom_options: Option<ConnectionOptions>,
    pub discover: Option<(String, u16)>,
    pub discovery_job: Option<discovery::Job>,
    pub discovered_meta: Option<String>,
    /// `proto` from the private discovery response; live routes keep 0.
    pub discovered_proto: u32,
    pub connection: Option<Connection>,
    /// 5.63 `OnReconnect` time: the session asked for a reconnect (`DoReconnect`),
    /// and the whole login runs again at this time. Any navigation cancels it.
    pub reconnect_at: Option<f32>,
    /// The current login attempt is a reconnect; a web sign-in reuses its token.
    pub reconnecting: bool,

    // Signing in.
    pub auth: Controller,
    pub auth_account_mode: bool,
    pub auth_username: String,
    pub auth_password: String,
    pub auth_server: String,
    /// The current attempt uses the official login page, not the typed Grow ID.
    pub auth_web: bool,
    /// Saved once the server accepts it.
    pub pending_live_login: Option<(String, String)>,
    /// The version this client already retried after an "update required"
    /// notice, so a second rejection stops instead of looping.
    pub version_retry: Option<String>,
    pub login_screen: Option<login_screen::Screen>,

    // The menus.
    pub page: Page,
    /// When the page opened.
    pub start: f32,
    pub scroll: f32,
    pub focused: Option<usize>,
    /// The focused field's whole text is selected.
    pub selected: bool,
    pub hover: Option<Action>,
    pub dragging: Option<Action>,
    pub message: Option<String>,
    /// What the message asks about: a website, or one of the `render::CONFIRM_…` answers.
    pub pending_link: Option<String>,
    /// Something changed, so the next frame is drawn.
    pub dirty: bool,
    /// The game ends after this frame.
    pub quitting: bool,

    // Choosing a world.
    pub selector: Selector,
    /// The name the server was last asked about.
    pub validated_name: String,
    pub world_edit_time: f32,
    pub menu_revision: u64,

    // In a world.
    pub hud: Hud,
    pub console: crate::text_wrap::ConsoleRows,
    pub world_renderer: WorldRenderer,
    pub scene_revision: u64,
    pub inventory_page: usize,
    /// The Options page is open over the world.
    pub world_options: bool,
    /// The zoom last chosen by hand.
    pub zoom_save: f32,
    /// When the held punch key went down (NetControllerLocal m_farmTimer[4]).
    pub punch_since: Option<f32>,
    /// The `--control` input script, see `parity_script.rs`.
    pub parity: crate::parity_script::ParityScript,
    /// The admin menu used this frame's mouse wheel.
    pub mods_wheel: bool,

    // Windows over the world.
    pub dialog_view: crate::dialog_view::View,
    /// A window took this press, so the world gets nothing until the button is up.
    pub dialog_pointer_blocked: bool,
    pub shop_motion: crate::store_motion::Motion,
    pub shop_drag: crate::store_motion::Drag,
    pub shop_new_page: bool,
    /// The auction window's price field has the keyboard.
    pub auction_typing: bool,

    // Files and settings.
    pub items_path: Option<PathBuf>,
    pub media_config: MediaConfig,
    pub resources: Resources,
    pub settings: TitleSettings,
    pub toggles: [bool; 4],
    pub secondary: SecondaryState,
    pub profile: String,
    /// The save as it was loaded, with all its unknown records.
    pub source: Save,
    /// Name, Grow ID and password typed in this session.
    pub edited_fields: [bool; 3],
    pub auto_save: Option<storage::AutoSave>,
    pub output: Option<PathBuf>,
    pub output_written: bool,
    pub no_audio: bool,
    /// An automated check is playing.
    pub smoke: bool,
}

impl Client {
    pub fn new(options: &Options, resources: Resources, source: Save) -> Self {
        let guest = options.connection.profile.modern() && !options.account_mode;
        Self {
            live: options.live,
            endpoint: options.server,
            server_address: options.server.map_or_else(|| "127.0.0.1:17091".into(), |server| server.to_string()),
            target_open: false,
            connection_options: options.connection.clone(),
            custom_options: None,
            discover: options.discover.clone(),
            discovery_job: None,
            discovered_meta: None,
            discovered_proto: 0,
            connection: None,
            reconnect_at: None,
            reconnecting: false,
            auth: Controller::new(if guest { AuthState::Guest } else { AuthState::LoggedOut }),
            auth_account_mode: options.account_mode,
            auth_username: String::new(),
            auth_password: String::new(),
            auth_server: options.auth_server.clone(),
            auth_web: false,
            pending_live_login: None,
            version_retry: None,
            login_screen: None,
            page: options.page,
            start: 0.,
            scroll: 0.,
            focused: None,
            selected: false,
            hover: None,
            dragging: None,
            message: None,
            pending_link: None,
            dirty: true,
            quitting: false,
            selector: Default::default(),
            validated_name: String::new(),
            world_edit_time: 0.,
            menu_revision: 0,
            hud: Default::default(),
            console: Default::default(),
            world_renderer: Default::default(),
            scene_revision: u64::MAX,
            inventory_page: 0,
            world_options: false,
            zoom_save: source.float("zoomSave", 0.),
            punch_since: None,
            parity: Default::default(),
            mods_wheel: false,
            dialog_view: Default::default(),
            dialog_pointer_blocked: false,
            shop_motion: Default::default(),
            shop_drag: Default::default(),
            shop_new_page: false,
            auction_typing: false,
            // A modern client may keep the decoded wire item database under
            // cache/items.dat. Prefer it when present; private fixtures still
            // supply their own item file explicitly.
            items_path: options.items.clone().or_else(|| {
                let installed = [options.root.join("items.dat"), options.root.join("cache/items.dat")];
                installed.into_iter().find(|path| path.is_file())
            }),
            media_config: options.media(options.skip_audio_media),
            resources,
            settings: source.settings(),
            toggles: saving::TOGGLES.map(|key| source.integer(key, 0) != 0),
            secondary: SecondaryState::new(&source),
            profile: save::profile_id(),
            source,
            edited_fields: [false; 3],
            auto_save: None,
            output: options.write_save.clone(),
            output_written: false,
            no_audio: options.no_audio,
            smoke: options.smoke.is_some(),
        }
    }

    pub fn session(&self) -> Option<&Session> {
        self.connection.as_ref().map(|connection| &connection.session)
    }

    pub fn session_mut(&mut self) -> Option<&mut Session> {
        self.connection.as_mut().map(|connection| &mut connection.session)
    }

    /// The view of the world in a window of `size`, once a world is loaded.
    pub fn camera(&self, size: [f32; 2]) -> Option<Camera> {
        camera(self.session()?, &self.hud, size)
    }

    /// What the menus show `now`.
    pub fn view(&self, now: f32) -> View<'_> {
        View {
            login_mode: LoginMode::from_options(&self.connection_options),
            auth: AuthView {
                target_open: self.target_open,
                account_mode: self.auth_account_mode,
                username: &self.auth_username,
                password: &self.auth_password,
                server: (!self.live).then_some(self.auth_server.as_str()),
                state: &self.auth.state,
            },
            page: self.page,
            settings: &self.settings,
            server_address: &self.server_address,
            profile: &self.profile,
            time: now - self.start,
            scroll: self.scroll,
            focused: self.focused,
            selected: self.selected,
            hover: self.hover,
            message: self.message.as_deref(),
            pending_link: self.pending_link.as_deref(),
            toggles: self.toggles,
            selector: &self.selector,
        }
    }

    /// Opens a menu page. Outside a world this also ends the connection.
    pub fn navigate(&mut self, page: Page, now: f32) {
        self.target_open = false;
        // Leaving or quitting by hand never reconnects.
        self.reconnect_at = None;
        self.reconnecting = false;
        if page != Page::Online {
            self.cancel_auth();
        }
        if !self.world_options {
            self.connection = None;
        }
        self.discovery_job = None;
        if page == Page::Personal {
            let privacy = self.secondary.privacy;
            self.secondary = SecondaryState::new(&self.source);
            self.secondary.privacy = privacy;
        }
        self.page = page;
        self.start = if page == Page::Title { now - 3. } else { now };
        self.scroll = 0.;
        self.focused = None;
        self.selected = false;
        self.hover = None;
        self.dragging = None;
        self.hud.panel_drag = None;
        self.hud.chat_open = false;
        self.dirty = true;
    }

    /// Closes the Options page that was opened over the world.
    pub fn return_to_world(&mut self) {
        self.world_options = false;
        self.page = Page::World;
        self.scroll = 0.;
        self.focused = None;
    }
}
