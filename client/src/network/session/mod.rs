//! One connection to a game server: what the server told us, and what the player does there.
//! `network/mod.rs` moves the packets and calls `tick` and `step_players`; the files here know
//! what the packets mean.
use super::ConnectionOptions;
use super::diagnostics::{self, GameAction};
use super::wire::{self, Message, Update, Variant};
use crate::interaction;
use crate::inventory::{FIST, WRENCH};
use crate::items::{self, ItemDatabase};
use crate::protocol::ProtocolVersion;
use std::collections::{BTreeMap, VecDeque};
use std::sync::Arc;
use std::time::Duration;

mod account;
mod admission;
mod avatar_calls;
mod avatar_updates;
mod battles;
mod calls;
mod chat;
mod connection;
mod dialogs;
mod doors;
mod dungeon_session;
mod effects;
mod item_download;
mod login_notices;
pub mod mirror;
mod modern;
mod modern559_ping;
mod npcs;
mod outgoing;
mod pickup;
mod player_stats;
mod punch;
mod receive;
pub(crate) mod server_calls;
mod session_log;
mod social;
mod steps;
mod tile_updates;
mod touch;
mod trade;
mod windows;
mod worlds;

#[cfg(test)]
mod daily_reward_flow_tests;
#[cfg(test)]
mod dialog_link_tests;
#[cfg(test)]
mod dialog_tests;
#[cfg(test)]
mod growid_tests;
#[cfg(test)]
mod login_live_tests;
#[cfg(test)]
mod modern_capture_tests;
#[cfg(test)]
mod modern_live_tests;
#[cfg(test)]
mod modern_tests;
#[cfg(test)]
mod player_tests;
#[cfg(test)]
mod other_players_563_tests;
#[cfg(test)]
mod reconnect_tests;
#[cfg(test)]
mod server_calls_tests;
#[cfg(test)]
mod tests;

pub use chat::{CONSOLE_HISTORY_LIMIT, local_icon_state};
pub(crate) use login_notices::AdmissionTraffic;
pub(super) use login_notices::Rejection;
pub use modern::{Bubble, SoundEvent};
pub use outgoing::OutboundPacket;
pub use worlds::world_name;

/// The call that accepts a login.
pub const ACCEPT: &[u8] = b"OnSuperMainStartAcceptLogonHrdxs47254722215a";

/// A server call: its name, then its arguments.
type Slots = [Option<Variant>; 7];

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum State {
    #[default]
    Connecting,
    AwaitHello,
    AwaitAcceptance,
    AwaitItems {
        hash: u32,
    },
    ItemsValidated {
        hash: u32,
        version: u16,
        count: usize,
        source: ItemSource,
    },
    CheckingMedia,
    AwaitWorldSelect,
    WorldSelectReady,
    JoiningWorld,
    WorldLoaded,
    Disconnected,
    Failed(String),
}

impl State {
    /// Admission is distinct from transport readiness and account confirmation.
    pub fn admitted(&self) -> bool {
        matches!(
            self,
            Self::AwaitItems { .. }
                | Self::ItemsValidated { .. }
                | Self::CheckingMedia
                | Self::AwaitWorldSelect
                | Self::WorldSelectReady
                | Self::JoiningWorld
                | Self::WorldLoaded
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ItemSource {
    Cached,
    Downloaded,
}

/// `Session::with_options` makes one that can connect.
#[derive(Default)]
pub struct Session {
    // The connection.
    name: String,
    pub profile: ProtocolVersion,
    options: ConnectionOptions,
    pub state: State,
    pub(crate) clock: Duration,
    /// When the state must have changed.
    deadline: Option<Duration>,
    outgoing: outgoing::OutgoingQueue,
    pub replies: crate::net_health::ReplyClock,
    pub(super) log: session_log::SessionLog,
    device: modern::DeviceIdentity,
    redirect: Option<modern::Redirect>,
    transfer: Option<modern::Redirect>,
    redirect_count: usize,
    /// 5.63 ENetClient isLoggedOn (+0xcd): a login acceptance was processed on
    /// this connection. Only then does a dropped connection reconnect.
    logged_on: bool,
    /// 5.63 ENetClient logonMode (+0xf0): 0 for a fresh login, otherwise the
    /// `OnSendToServer` slot-5 value of the transfer that opened this connection.
    logon_mode: i32,
    /// A user quit (`Kill`, `action|quit`) was sent; a later disconnect is final.
    quitting: bool,
    /// The transport should disconnect the peer (`logoff`, `Disconnect()`).
    pub(super) disconnect_requested: bool,
    /// `DoReconnect` delay. Set once; the runtime reruns the whole login after it.
    reconnect: Option<Duration>,

    // The login.
    pub server_message: Option<String>,
    /// Set when the game server sends logon_fail/logoff. The runtime uses this
    /// to distinguish an expired/revoked account session from a transport error.
    pub logon_rejected: bool,
    /// The game version named by a server "update required" notice. Only the
    /// validated `MAJOR.MINOR` token is kept, never the free text.
    pub required_version: Option<String>,
    pub(crate) admission: AdmissionTraffic,
    pub(crate) admission_events: VecDeque<&'static str>,
    pub admission_timeout_detail: Option<&'static str>,
    pub has_grow_id: bool,
    /// Account name explicitly confirmed by the game server. Runtime must not
    /// treat transport acceptance alone as authenticated.
    pub confirmed_account: Option<String>,
    /// Server-confirmed credentials awaiting application to the local settings.
    pub account_update: Option<(String, Option<String>)>,
    grow_id_deadline: Option<Duration>,
    /// The login rules and the captchas, which only the player may answer.
    pub login_prompts: crate::login_prompts::LoginPrompts,

    // The game's files.
    pub items: Option<Arc<ItemDatabase>>,
    cache: Option<Vec<u8>>,
    pub(super) updater: Option<super::MediaConfig>,
    pub cdn: Option<(String, String)>,
    modern_item_hash: u32,
    modern_media_hash: Option<u32>,

    // Choosing a world.
    pub world_select: Option<Vec<u8>>,
    pub menu_revision: u64,
    pub validation: Option<(String, i32)>,
    validation_pending: Option<String>,
    // Survives server redirects, unlike the previous selector payload.
    pending_destination: Option<String>,
    world_requested: bool,
    selector_exit_sent: bool,
    pub world_entry_error: Option<String>,

    // The world and everybody in it.
    pub world: Option<crate::world::World>,
    pub avatars: crate::avatar::Players,
    pub scene_revision: u64,
    /// The player whose movement we copy.
    pub mirror: Option<mirror::Mirror>,
    /// The camera's world rectangle [x0, y0, x1, y1], set by the renderer.
    pub view: Option<[f32; 4]>,
    pub zoom_memory: crate::access_zoom::ZoomMemory,
    pub spawn_position: Option<[f32; 2]>,
    doors: doors::DoorState,
    social: social::Social,
    pub parameter_blocks: BTreeMap<i32, [f32; 5]>,
    step_effects: crate::avatar_details::StepEffects,
    /// GameLogicComponent::isHaveRespawnTimeout, set by OnUpdateRespawnTimeout.
    pub respawn_timeout: bool,
    /// OnReceivedTodaysDate (5.43 140bbf270, 5.63 14055c3f0): month, day, total played time
    /// and local player level, each the variant's float field truncated.
    pub todays_date: Option<[i32; 4]>,

    // What the player owns.
    pub inventory: crate::inventory::Inventory,
    pickup_pending: BTreeMap<u32, Duration>,
    pub gems: u64,
    pub pearls: u64,
    /// The server asked for the row with the pearls.
    pub shows_pearls: bool,
    /// The number on the screen, which runs after `gems`.
    pub gem_counter: crate::net_health::GemCounter,
    pub stats: player_stats::PlayerStats,

    // Touching tiles.
    /// Local-avatar touch state (supermod, punch type, adventure items).
    pub(crate) touch: interaction::TouchState,
    /// Client-side reach and pickup limits; defaults are native.
    pub interaction: diagnostics::InteractionTuning,
    /// Server reach modifiers in blocks [fist, everything else] from the local
    /// avatar's last type20 header bytes 3 and 2, each minus 0x80. Native adds
    /// them to the 2-block base (Windows 1401aa994/1401aa8f4, 5.60 0x13131f8).
    pub reach_bonus: [f32; 2],
    next_edit: Duration,
    next_consumable: Duration,
    /// CanSendAnimPacketAgain (+0xe0): 80 ms between build animations.
    next_create: Duration,
    pub(super) next_activation: Duration,
    /// 5.63 LevelTouchComponent+0xc8 / +0xd8: while the press is held, OnUpdate (14057f9a2)
    /// repeats the touch for at most 11 s; the reuse-delayed actions end it.
    hold_repeat: bool,
    hold_started: Duration,
    /// The touch being handled is a new press (native argument 3), not a held one.
    touch_pressed: bool,
    /// LevelTouchComponent::m_lastTileIndexTouched (5.63 +0xb8), None after each press.
    last_tile_touched: Option<usize>,
    /// 5.63 GameLogic+0xe8, set by OnMagicCompassTrackingItemIDChanged (14055b410).
    pub(crate) magic_compass_item: u32,
    /// 5.63 GameLogic+0xdc/+0xe0/+0xe4, set by OnPlanterActivated (14055c360); +0xdc is the
    /// item a planter (action 112) builds with.
    pub(crate) planter: [u32; 3],

    // Windows.
    pub dialog: Option<crate::dialog::Dialog>,
    pub dialog_revision: u64,
    pub dialog_choices: crate::dialog_choices::DialogChoices,
    pub shop_memory: crate::store_details::Memory,
    /// `OnHideMenusRequest`.
    pub screen_mode: crate::daily_reward::ScreenMode,
    /// The turn clock of an open card battle dialog.
    card_countdown: Option<crate::card_battle::Countdown>,
    trade: Option<trade::Trade>,
    trade_prices: bool,
    /// A closed trade window that still fades, and when it closed.
    closing_trade: Option<(trade::Trade, Duration)>,
    pub(crate) trade_bobs: crate::trade_motion::Bobs,
    /// The auction block's window.
    pub auction: Option<crate::auction::Window>,
    pub auction_scroll: crate::auction_page::Scroll,
    /// The auction search and the auction world's side panel.
    pub auction_page: crate::auction_page::AuctionPage,
    /// The World Lock Bank.
    pub storage: crate::world_lock_storage::WorldLockStorage,
    pub guide: crate::guide_popups::GuidePopups,

    // Text and sounds.
    pub console: VecDeque<String>,
    pub interaction_hint: String,
    pub talk_bubbles: VecDeque<modern::TalkBubble>,
    pub(super) tile_texts: Vec<modern::TileText>,
    pub emoticons: crate::emoticons::Emoticons,
    pub swear: crate::swear_filter::SwearFilter,
    pub sounds: VecDeque<SoundEvent>,
    /// Positioned tile state-change audio queued by the timer-driven hazards.
    pub tile_sounds: VecDeque<crate::hazards::TileSound>,
    /// Game-packet audio played through 5.63 `PlayPositioned` (0x140563e90).
    pub positioned_sounds: VecDeque<crate::sound::PositionedSound>,
    /// Notes to play at the music volume.
    pub notes: Vec<crate::world_music::Note>,
    /// End of the shared object spawn/modify sound gap (5.63 0x141b14b48).
    object_sound_until: Duration,

    // Server calls.
    /// Calls waiting for their time: when, for whom, and the call.
    pending: Vec<(Duration, i32, Slots)>,
    // Conservative until recalculated after dispatch, cancellation or a world change.
    pending_bytes_upper_bound: usize,
    /// 5.63 server messages kept or handled by `server_calls` (registry, packet types
    /// 5/9/10/12, game packets 19/27-42, play_music, acceptance settings/tribute).
    pub server: server_calls::ServerState,

    // For scripts and the mod menu.
    /// When set, local game actions are recorded here.
    pub journal: Option<diagnostics::Journal>,
    /// When set, console lines, server calls and packets are queued here for scripts.
    pub events: Option<diagnostics::EventQueue>,
    /// Recent server corrections of the local avatar's position.
    pub corrections: VecDeque<diagnostics::Correction>,
}

impl Session {
    pub fn new(name: &str) -> Result<Self, String> {
        Self::with_cache(name, None)
    }

    pub fn with_cache(name: &str, cache: Option<Vec<u8>>) -> Result<Self, String> {
        if name.is_empty() || name.len() > 18 || !name.bytes().all(|c| c.is_ascii_alphanumeric()) {
            return Err("guest name must contain 1..18 ASCII letters or digits".into());
        }
        Ok(Self {
            name: name.into(),
            device: modern::DeviceIdentity::generate(),
            deadline: Some(Duration::from_secs(10)),
            cache,
            ..Default::default()
        })
    }

    pub fn with_options(name: &str, cache: Option<Vec<u8>>, options: ConnectionOptions) -> Result<Self, String> {
        options.validate()?;
        let mut session = Self::with_cache(name, cache)?;
        session.profile = options.profile;
        session.options = options;
        Ok(session)
    }

    /// Adds a line to the session log.
    #[cfg_attr(not(feature = "mod-menu"), allow(dead_code))]
    pub(crate) fn note(&mut self, message: std::fmt::Arguments<'_>) {
        self.log.event(message);
    }

    pub(super) fn start_log(&mut self) {
        self.log = session_log::SessionLog::open();
        self.log.event(format_args!("profile={:?}", self.profile));
        self.log.state(&self.state);
    }

    /// What the item database says about an item.
    pub fn item(&self, id: u16) -> Option<&items::ItemInfo> {
        self.items.as_ref()?.records.get(usize::from(id))
    }

    /// The protocol named by the acceptance settings (`proto`).
    fn proto(&self) -> u32 {
        self.server.settings.as_ref().map_or(15, |settings| settings.proto)
    }

    /// Does something for the player. A refusal is shown as the hint.
    pub fn attempt<T>(&mut self, what: impl FnOnce(&mut Self) -> Result<T, String>) {
        if let Err(error) = what(self) {
            self.interaction_hint = error;
        }
    }

    fn record(&mut self, at: Duration, action: GameAction) {
        if let Some(journal) = &mut self.journal {
            journal.push(at, action);
        }
    }

    /// Past the login, so nothing exchanged from here on is part of the sign-in.
    fn observable(&self) -> bool {
        matches!(
            self.state,
            State::AwaitWorldSelect | State::WorldSelectReady | State::JoiningWorld | State::WorldLoaded
        )
    }

    /// Shows a packet to scripts, unless it could carry credentials.
    pub(super) fn observe_packet(&mut self, outbound: bool, bytes: &[u8]) {
        if self.events.is_none() || !self.observable() || diagnostics::private_packet(bytes) {
            return;
        }
        if let Some(events) = &mut self.events {
            let bytes = bytes[..bytes.len().min(64 * 1024)].to_vec();
            events.push(diagnostics::SessionEvent::Packet { outbound, bytes });
        }
    }
}

/// Marks something as changed for whoever shows it.
fn bump(revision: &mut u64) {
    *revision = revision.wrapping_add(1);
}

/// The tile a point of the world lies on.
fn tile_at(point: [f32; 2]) -> [i32; 2] {
    point.map(|v| (v / 32.).floor() as i32)
}

fn tile_corner(tile: [i32; 2]) -> [f32; 2] {
    tile.map(|v| v as f32 * 32.)
}

fn tile_center(tile: [i32; 2]) -> [f32; 2] {
    tile.map(|v| v as f32 * 32. + 16.)
}
