use super::wire::{self, Message, Variant};
use crate::items::{self, ItemDatabase};
use crate::protocol::ProtocolVersion;
use std::collections::VecDeque;
use std::sync::Arc;
use std::time::Duration;
#[path = "doors.rs"]
mod doors;
#[path = "dungeon_session.rs"]
mod dungeon_session;
#[path = "item_download.rs"]
mod item_download;
#[path = "modern.rs"]
mod modern;
pub use modern::Bubble;
#[path = "modern559_ping.rs"]
mod modern559_ping;
#[path = "server_calls.rs"]
pub(crate) mod server_calls;
#[cfg(test)]
#[path = "server_calls_tests.rs"]
mod server_calls_tests;
#[path = "social.rs"]
mod social;
#[path = "trade.rs"]
mod trade;
use super::ConnectionOptions;
pub use modern::SoundEvent;
#[cfg(test)]
#[path = "login_live_tests.rs"]
mod login_live_tests;
#[cfg(test)]
#[path = "modern_capture_tests.rs"]
mod modern_capture_tests;
#[cfg(test)]
#[path = "modern_live_tests.rs"]
mod modern_live_tests;
#[cfg(test)]
#[path = "modern_tests.rs"]
mod modern_tests;
#[cfg(test)]
#[path = "reconnect_tests.rs"]
mod reconnect_tests;

pub struct OutboundPacket {
    pub bytes: Vec<u8>,
    pub reliable: bool,
}
#[derive(Default)]
struct OutgoingQueue(VecDeque<OutboundPacket>);
impl OutgoingQueue {
    fn push_back(&mut self, bytes: Vec<u8>) {
        self.push_movement(bytes, true);
    }
    fn push_movement(&mut self, bytes: Vec<u8>, reliable: bool) {
        self.0.push_back(OutboundPacket { bytes, reliable });
    }
    fn pop_front(&mut self) -> Option<Vec<u8>> {
        self.0.pop_front().map(|p| p.bytes)
    }
    fn clear(&mut self) {
        self.0.clear();
    }
    #[cfg(test)]
    fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
    #[cfg(test)]
    fn len(&self) -> usize {
        self.0.len()
    }
}

pub const ACCEPT: &[u8] = b"OnSuperMainStartAcceptLogonHrdxs47254722215a";
// Rewrite resource policy: retain the observed 94-line search burst with headroom.
pub const CONSOLE_HISTORY_LIMIT: usize = 512;
#[cfg(test)]
#[path = "dialog_tests.rs"]
mod dialog_tests;
#[cfg(test)]
#[path = "daily_reward_flow_tests.rs"]
mod daily_reward_flow_tests;
#[cfg(test)]
#[path = "dialog_link_tests.rs"]
mod dialog_link_tests;
#[cfg(test)]
#[path = "growid_tests.rs"]
mod growid_tests;
#[cfg(test)]
#[path = "player_tests.rs"]
mod player_tests;
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum State {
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

// Admission diagnostics contain no packet bytes, callback names or user data.
#[derive(Default)]
pub(crate) struct AdmissionTraffic {
    counts: std::collections::BTreeMap<&'static str, u32>,
}

impl AdmissionTraffic {
    fn note(&mut self, kind: &'static str) {
        let count = self.counts.entry(kind).or_default();
        *count = count.saturating_add(1);
    }

    pub(crate) fn summary(&self) -> String {
        self.counts.iter()
            .map(|(label, count)| format!("{label}={count}"))
            .collect::<Vec<_>>().join(", ")
    }
}

#[path = "player_stats.rs"]
mod player_stats;

#[path = "session_log.rs"]
mod session_log;
pub struct Session {
    pub(super) log: session_log::SessionLog,
    doors: doors::DoorState,
    social: social::Social,
    trade: Option<trade::Trade>,
    trade_prices: bool,
    /// A closed trade window that still fades, and when it closed.
    closing_trade: Option<(trade::Trade, Duration)>,
    pub(crate) trade_bobs: crate::trade_motion::Bobs,
    step_effects: crate::avatar_details::StepEffects,
    /// Local-avatar touch state (supermod, punch type, adventure items).
    pub(crate) touch: crate::interaction::TouchState,
    pub has_grow_id: bool,
    /// Account name explicitly confirmed by the game server. Runtime must not
    /// treat transport acceptance alone as authenticated.
    pub confirmed_account: Option<String>,
    /// Set when the game server sends logon_fail/logoff. The runtime uses this
    /// to distinguish an expired/revoked account session from a transport error.
    pub logon_rejected: bool,
    /// The game version named by a server "update required" notice. Only the
    /// validated `MAJOR.MINOR` token is kept, never the free text.
    pub required_version: Option<String>,
    /// Server-confirmed credentials awaiting application to the local settings.
    pub account_update: Option<(String, Option<String>)>,
    grow_id_deadline: Option<Duration>,
    pub profile: ProtocolVersion,
    options: ConnectionOptions,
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
    // Survives server redirects, unlike the previous selector payload.
    pending_destination: Option<String>,
    world_requested: bool,
    selector_exit_sent: bool,
    modern_item_hash: u32,
    modern_media_hash: Option<u32>,
    pub gems: u64,
    pub pearls: u64,
    /// The number on the screen, which runs after `gems`.
    pub gem_counter: crate::net_health::GemCounter,
    pub replies: crate::net_health::ReplyClock,
    pub stats: player_stats::PlayerStats,
    pub talk_bubbles: VecDeque<modern::TalkBubble>,
    pub(super) tile_texts: Vec<modern::TileText>,
    pub sounds: VecDeque<SoundEvent>,
    /// Positioned tile state-change audio queued by the timer-driven hazards.
    pub tile_sounds: VecDeque<crate::hazards::TileSound>,
    /// Game-packet audio played through 5.63 `PlayPositioned` (0x140563e90).
    pub positioned_sounds: VecDeque<crate::sound::PositionedSound>,
    /// End of the shared object spawn/modify sound gap (5.63 0x141b14b48).
    object_sound_until: Duration,
    pub parameter_blocks: std::collections::BTreeMap<i32, [f32; 5]>,
    pub state: State,
    pub server_message: Option<String>,
    pub(crate) admission: AdmissionTraffic,
    pub(crate) admission_events: VecDeque<&'static str>,
    pub admission_timeout_detail: Option<&'static str>,
    pub items: Option<Arc<ItemDatabase>>,
    pub cdn: Option<(String, String)>,
    pub world_select: Option<Vec<u8>>,
    pub world_entry_error: Option<String>,
    pub menu_revision: u64,
    pub world: Option<crate::world::World>,
    pub validation: Option<(String, i32)>,
    pub spawn_position: Option<[f32; 2]>,
    pub avatars: crate::avatar::Players,
    pub console: VecDeque<String>,
    pub inventory: crate::inventory::Inventory,
    pub scene_revision: u64,
    /// GameLogicComponent::isHaveRespawnTimeout, set by OnUpdateRespawnTimeout.
    pub respawn_timeout: bool,
    /// OnReceivedTodaysDate (5.43 140bbf270, 5.63 14055c3f0): month, day, total played time
    /// and local player level, each the variant's float field truncated.
    pub todays_date: Option<[i32; 4]>,
    pub interaction_hint: String,
    pub dialog: Option<crate::dialog::Dialog>,
    pub dialog_revision: u64,
    pub shop_memory: crate::store_details::Memory,
    /// `OnHideMenusRequest`.
    pub screen_mode: crate::daily_reward::ScreenMode,
    /// The turn clock of an open card battle dialog.
    card_countdown: Option<crate::card_battle::Countdown>,
    next_edit: Duration,
    next_consumable: Duration,
    /// CanSendAnimPacketAgain (+0xe0): 80 ms between build animations.
    next_create: Duration,
    /// 5.63 GameLogic+0xe8, set by OnMagicCompassTrackingItemIDChanged (14055b410).
    pub(crate) magic_compass_item: u32,
    /// 5.63 GameLogic+0xdc/+0xe0/+0xe4, set by OnPlanterActivated (14055c360); +0xdc is the
    /// item a planter (action 112) builds with.
    pub(crate) planter: [u32; 3],
    /// The auction block's window.
    pub auction: Option<crate::auction::Window>,
    pub auction_scroll: crate::auction_page::Scroll,
    /// The auction search and the auction world's side panel.
    pub auction_page: crate::auction_page::AuctionPage,
    /// The World Lock Bank.
    pub storage: crate::world_lock_storage::WorldLockStorage,
    pub guide: crate::guide_popups::GuidePopups,
    pub zoom_memory: crate::access_zoom::ZoomMemory,
    emoticons: crate::emoticons::Emoticons,
    pub dialog_choices: crate::dialog_choices::DialogChoices,
    /// The login rules and the captchas, which only the player may answer.
    pub login_prompts: crate::login_prompts::LoginPrompts,
    /// 5.63 LevelTouchComponent+0xc8 / +0xd8: while the press is held, OnUpdate (14057f9a2)
    /// repeats the touch for at most 11 s; the reuse-delayed actions end it.
    hold_repeat: bool,
    /// The touch being handled is a new press (native argument 3), not a held one.
    touch_pressed: bool,
    /// LevelTouchComponent::m_lastTileIndexTouched (5.63 +0xb8), None after each press.
    last_tile_touched: Option<usize>,
    hold_started: Duration,
    pickup_pending: std::collections::BTreeMap<u32, Duration>,
    validation_pending: Option<String>,
    cache: Option<Vec<u8>>,
    pub(super) updater: Option<super::MediaConfig>,
    outgoing: OutgoingQueue,
    name: String,
    deadline: Option<Duration>,
    pending: Vec<(Duration, i32, [Option<Variant>; 7])>,
    // Conservative until recalculated after dispatch, cancellation or a world change.
    pending_bytes_upper_bound: usize,
    pub(super) next_activation: Duration,
    pub(crate) clock: Duration,
    /// Client-side reach and pickup limits; defaults are native.
    pub interaction: super::diagnostics::InteractionTuning,
    /// Server reach modifiers in blocks [fist, everything else] from the local
    /// avatar's last type20 header bytes 3 and 2, each minus 0x80. Native adds
    /// them to the 2-block base (Windows 1401aa994/1401aa8f4, 5.60 0x13131f8).
    pub reach_bonus: [f32; 2],
    /// The camera's world rectangle [x0, y0, x1, y1], set by the renderer.
    pub view: Option<[f32; 4]>,
    /// When set, local game actions are recorded here.
    pub journal: Option<super::diagnostics::Journal>,
    /// When set, console lines, server calls and packets are queued here for scripts.
    pub events: Option<super::diagnostics::EventQueue>,
    /// Recent server corrections of the local avatar's position.
    pub corrections: VecDeque<super::diagnostics::Correction>,
    /// 5.63 server messages kept or handled by `server_calls` (registry, packet types
    /// 5/9/10/12, game packets 19/27-42, play_music, acceptance settings/tribute).
    pub server: server_calls::ServerState,
}
/// 5.63 `Update` DISCONNECT while logged on (0x140429946) and `Disconnect()`
/// (0x140428b62): `DoReconnect` posts `OnReconnect` after 2000 ms. Native waits
/// 15000 ms (0x14042994e) while the store menu or an ad is showing; this client has
/// neither, so it always uses 2000 ms.
pub const RECONNECT_DELAY: Duration = Duration::from_millis(2000);
/// 5.63 connect deadline expiry (0x140429809): `OnReconnect` after 30000 ms.
pub const CONNECT_TIMEOUT_RECONNECT_DELAY: Duration = Duration::from_millis(30000);
/// `ConnectOnLogonAccepted` long form (logonMode > 1). The `invitedWorld` and
/// `crossplaySetting` value sources are not recovered; these are the captured values.
const LONG_ENTER_GAME: &str = "action|enter_game\ninvitedWorld|\ncrossplaySetting|0\n";
const VERIFICATION_NOTICE: &str = "Account verification required. Check your registered email for the device verification request. After verifying, sign in again.";
const ADMISSION_TIMEOUT: &str = "Waiting for login acceptance timed out";

impl Session {
    /// Build reach in pixels: the client setting plus the server modifier.
    pub fn build_reach(&self) -> f32 {
        self.interaction.build_reach() + self.reach_bonus[1] * 32.
    }

    /// Reach for `item` in pixels (fist uses the punch range), plus the server modifier.
    pub fn reach_for(&self, item: u16) -> f32 {
        let bonus = if item == 18 { self.reach_bonus[0] } else { self.reach_bonus[1] };
        self.interaction.reach_for(item) + bonus * 32.
    }

    pub(super) fn start_log(&mut self) {
        self.log = session_log::SessionLog::open();
        self.log.event(format_args!("profile={:?}", self.profile));
        self.log.state(&self.state);
    }
    pub fn new(name: &str) -> Result<Self, String> {
        Self::with_cache(name, None)
    }
    pub fn with_cache(name: &str, cache: Option<Vec<u8>>) -> Result<Self, String> {
        if name.is_empty() || name.len() > 18 || !name.bytes().all(|c| c.is_ascii_alphanumeric()) {
            return Err("guest name must contain 1..18 ASCII letters or digits".into());
        }
        Ok(Self {
            log: Default::default(),
            doors: Default::default(),
            social: Default::default(),
            trade: None,
            trade_prices: false,
            closing_trade: None,
            trade_bobs: Default::default(),
            step_effects: Default::default(),
            touch: Default::default(),
            has_grow_id: false,
            confirmed_account: None,
            logon_rejected: false,
            required_version: None,
            account_update: None,
            grow_id_deadline: None,
            profile: ProtocolVersion::Legacy2994,
            options: ConnectionOptions::default(),
            device: modern::DeviceIdentity::generate(),
            redirect: None,
            transfer: None,
            redirect_count: 0,
            logged_on: false,
            logon_mode: 0,
            quitting: false,
            disconnect_requested: false,
            reconnect: None,
            pending_destination: None,
            world_requested: false,
            selector_exit_sent: false,
            modern_item_hash: 0,
            modern_media_hash: None,
            gems: 0,
            pearls: 0,
            gem_counter: crate::net_health::GemCounter::new(0),
            replies: Default::default(),
            stats: Default::default(),
            talk_bubbles: VecDeque::new(),
            tile_texts: Vec::new(),
            sounds: VecDeque::new(),
            tile_sounds: VecDeque::new(),
            positioned_sounds: VecDeque::new(),
            object_sound_until: Duration::ZERO,
            parameter_blocks: Default::default(),
            state: State::Connecting,
            server_message: None,
            admission: Default::default(),
            admission_events: Default::default(),
            admission_timeout_detail: None,
            items: None,
            cdn: None,
            world_select: None,
            world_entry_error: None,
            menu_revision: 0,
            world: None,
            validation: None,
            spawn_position: None,
            avatars: crate::avatar::Players::default(),
            console: VecDeque::new(),
            inventory: crate::inventory::Inventory::default(),
            scene_revision: 0,
            respawn_timeout: false,
            todays_date: None,
            interaction_hint: String::new(),
            dialog: None,
            dialog_revision: 0,
            shop_memory: Default::default(),
            screen_mode: Default::default(),
            card_countdown: None,
            next_edit: Duration::ZERO,
            next_consumable: Duration::ZERO,
            next_create: Duration::ZERO,
            magic_compass_item: 0,
            planter: [0; 3],
            auction: None,
            auction_scroll: Default::default(),
            auction_page: Default::default(),
            storage: Default::default(),
            guide: Default::default(),
            zoom_memory: Default::default(),
            emoticons: Default::default(),
            dialog_choices: Default::default(),
            login_prompts: Default::default(),
            hold_repeat: false,
            touch_pressed: false,
            last_tile_touched: None,
            hold_started: Duration::ZERO,
            pickup_pending: std::collections::BTreeMap::new(),
            validation_pending: None,
            cache,
            updater: None,
            outgoing: OutgoingQueue::default(),
            name: name.into(),
            deadline: Some(Duration::from_secs(10)),
            pending: Vec::new(),
            pending_bytes_upper_bound: 0,
            next_activation: Duration::ZERO,
            clock: Duration::ZERO,
            interaction: Default::default(),
            reach_bonus: [0.; 2],
            view: None,
            journal: None,
            events: None,
            corrections: VecDeque::new(),
            server: Default::default(),
        })
    }
    /// Queues an application packet as is.
    pub fn queue_raw(&mut self, bytes: Vec<u8>, reliable: bool) {
        self.outgoing.push_movement(bytes, reliable);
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
        if self.events.is_none() || !self.observable() || super::diagnostics::private_packet(bytes) {
            return;
        }
        if let Some(events) = &mut self.events {
            let bytes = bytes[..bytes.len().min(64 * 1024)].to_vec();
            events.push(super::diagnostics::SessionEvent::Packet { outbound, bytes });
        }
    }
    fn record(&mut self, at: Duration, action: super::diagnostics::GameAction) {
        if let Some(journal) = &mut self.journal {
            journal.push(at, action);
        }
    }
    pub fn connected(&mut self, now: Duration) {
        self.clock = now;
        self.advance_zoom();
        self.expire_notice();
        if self.state == State::Connecting {
            self.state = State::AwaitHello;
            // Application deadline is a rewrite policy; native only proves connect timeout.
            self.deadline = Some(now + Duration::from_secs(10));
        }
    }
    pub fn disconnected(&mut self) {
        self.replies = Default::default();
        // A disconnect queued after a rejection must not erase its cause.
        if matches!(self.state, State::Failed(_)) {
            return;
        }
        if self.state == State::AwaitAcceptance
            && let Some(reason) = self.server_message.as_deref().and_then(Self::known_login_notice)
        {
            self.fail(reason);
            return;
        }
        // 5.63 `Update` DISCONNECT (0x1404298e0): reconnect only when logged on and
        // not quitting. Before logon acceptance a disconnect stays final. A `logoff`
        // received before acceptance keeps `logon_rejected` for the UI.
        let reconnect = self.profile.modern() && self.logged_on && !self.quitting;
        self.login_prompts.close();
        self.logged_on = false;
        self.logon_mode = 0;
        if reconnect {
            self.request_reconnect(RECONNECT_DELAY);
        }
        self.options.auth_session = None;
        self.account_update = None;
        self.has_grow_id = false;
        self.confirmed_account = None;
        self.grow_id_deadline = None;
        self.sounds.clear();
        self.tile_sounds.clear();
        self.positioned_sounds.clear();
        self.talk_bubbles.clear();
        self.tile_texts.clear();
        self.redirect = None;
        self.transfer = None;
        self.parameter_blocks.clear();
        self.dialog = None;
        self.screen_mode = Default::default();
        self.trade = None;
        self.doors = Default::default();
        self.social = Default::default();
        self.avatars = crate::avatar::Players::default();
        self.parameter_blocks.clear();
        self.inventory = crate::inventory::Inventory::default();
        self.pickup_pending.clear();
        self.next_edit = Duration::ZERO;
        self.next_consumable = Duration::ZERO;
        self.next_create = Duration::ZERO;
        self.interaction_hint.clear();
        self.state = State::Disconnected;
        self.deadline = None;
        self.pending.clear();
        self.outgoing.clear();
    }
    pub fn fail(&mut self, error: impl Into<String>) {
        self.replies = Default::default();
        self.login_prompts.close();
        self.options.auth_session = None;
        self.account_update = None;
        self.has_grow_id = false;
        self.grow_id_deadline = None;
        self.confirmed_account = None;
        self.sounds.clear();
        self.tile_sounds.clear();
        self.positioned_sounds.clear();
        self.talk_bubbles.clear();
        self.tile_texts.clear();
        self.redirect = None;
        self.transfer = None;
        self.parameter_blocks.clear();
        self.dialog = None;
        self.screen_mode = Default::default();
        self.trade = None;
        self.doors = Default::default();
        self.social = Default::default();
        self.avatars = crate::avatar::Players::default();
        self.parameter_blocks.clear();
        self.inventory = crate::inventory::Inventory::default();
        self.pickup_pending.clear();
        self.next_edit = Duration::ZERO;
        self.next_consumable = Duration::ZERO;
        self.next_create = Duration::ZERO;
        self.interaction_hint.clear();
        self.state = State::Failed(error.into());
        self.deadline = None;
        self.pending.clear();
        self.outgoing.clear();
    }
    /// `DoReconnect` (5.63 0x140428ba0): the runtime reruns the whole login (server
    /// discovery, web token where applicable, then the token login) after this delay.
    /// A user quit suppresses it. Native has no retry cap or backoff: every drop after
    /// logon and every connect timeout schedules another attempt with the same delay.
    /// `reconnect|1` is deliberately not sent: the 5.63 check leaves unresolved
    /// whether it ever reaches a server (`OnSendToServer` clears the flag first).
    fn request_reconnect(&mut self, delay: Duration) {
        if !self.quitting && self.reconnect.is_none() {
            self.log.event(format_args!("reconnect scheduled delay_ms={}", delay.as_millis()));
            self.reconnect = Some(delay);
        }
    }
    /// The `DoReconnect` delay once this session ended and must be followed by a
    /// fresh login, or None when the end is final.
    pub fn reconnect_delay(&self) -> Option<Duration> {
        self.reconnect
            .filter(|_| matches!(self.state, State::Disconnected | State::Failed(_)))
    }
    /// 5.63 `Disconnect()` (0x140428b20): disconnect the peer, logonMode 0, loggedOn 0,
    /// then `DoReconnect` after 2000 ms.
    fn disconnect_and_reconnect(&mut self) {
        self.disconnect_requested = true;
        self.logged_on = false;
        self.logon_mode = 0;
        self.request_reconnect(RECONNECT_DELAY);
        self.disconnected();
    }
    // Connection-relative time is shared by all transports, including
    // while waiting for ENet and the application hello.
    fn expire_account(&mut self, now: Duration) -> bool {
        if self.options.auth_session.as_ref().is_some_and(|s| now >= s.expires_in) {
            self.fail("Account session expired. Sign in again.");
            return true;
        }
        false
    }
    pub fn tick(&mut self, now: Duration) -> Result<(), String> {
        if self.expire_account(now) {
            return Ok(());
        }
        self.clock = now;
        // The original waits as long as a store is open.
        let store = self.dialog.as_ref().is_some_and(|d| d.store);
        let link = self.replies.update(now, self.state == State::WorldLoaded, store);
        if link == crate::net_health::Link::Lost {
            self.log.event(format_args!("DISCONNECTED: Timeout exceeded"));
            self.disconnect_and_reconnect();
            return Ok(());
        }
        match self.login_prompts.tick() {
            Ok(false) => {}
            Ok(true) => self.scene_revision = self.scene_revision.wrapping_add(1),
            Err(e) => self.interaction_hint = e,
        }
        let (text, changed) = self.auction_page.tick(now, self.items.as_deref());
        if let Some(text) = text {
            self.outgoing.push_back(wire::text_packet(2, &text));
        }
        if changed {
            self.scene_revision = self.scene_revision.wrapping_add(1);
        }
        if let Some(dialog) = &mut self.dialog {
            let (avatars, items) = (&self.avatars, self.items.as_deref());
            let worn = || {
                let local = avatars.local().zip(items);
                local.map_or(Vec::new(), |(p, items)| crate::dialog_choices::worn_groups(&p.looks(), items))
            };
            if self.dialog_choices.update(dialog, worn) {
                self.scene_revision = self.scene_revision.wrapping_add(1);
            }
        }
        if let Some(crate::auction::Window::Bid(bid)) = &mut self.auction
            && bid.tick(now)
        {
            self.scene_revision = self.scene_revision.wrapping_add(1);
        }
        self.check_activation_timeout(now);
        self.advance_zoom();
        self.expire_notice();
        if self
            .grow_id_deadline
            .is_some_and(|deadline| now >= deadline)
        {
            self.grow_id_deadline = None;
            self.interaction_hint = "The server did not send a GrowID form. This server may not support account creation.".into();
            self.console.push_back(self.interaction_hint.clone());
            if self.console.len() > CONSOLE_HISTORY_LIMIT {
                self.console.pop_front();
            }
        }
        self.avatars.visual_time = now;
        self.tick_card_countdown(now);
        self.talk_bubbles.retain(|b| now < b.expires);
        self.tile_texts.retain(|t| now < t.expires);
        if let Some(world) = &mut self.world {
            crate::dropped_items::expire_pickups(world, now);
            let mut expired = false;
            for tile in &mut world.tiles {
                expired |= tile.damage.expire(now);
                if let Some(crate::world::TileExtra::Tree(tree) | crate::world::TileExtra::Provider(tree)) = &mut tile.extra {
                    expired |= tree.advance(now);
                }
            }
            if expired {
                self.scene_revision = self.scene_revision.wrapping_add(1);
            }
        }
        let mut i = 0;
        while i < self.pending.len() {
            if self.pending[i].0 <= now {
                let (_, net_id, slots) = self.pending.remove(i);
                self.callback_for(net_id, slots)?;
            } else {
                i += 1;
            }
        }
        if self.deadline.is_some_and(|deadline| now >= deadline) {
            if self.state == State::AwaitAcceptance {
                self.admission_timeout_detail = Some(if self.pending.iter().any(|(_, _, slots)| {
                    matches!(&slots[0], Some(Variant::String(name)) if name == ACCEPT)
                }) {
                    "Login acceptance was queued but delayed."
                } else if !self.admission.counts.is_empty() {
                    "Messages arrived without login confirmation."
                } else {
                    "No application message arrived after the greeting."
                });
            }
            // 5.63 `Update` (0x14042975c): the 10 s connect deadline from InitConnection
            // expired before the ENet CONNECT event; logonMode 0, retry after 30 s.
            // The later deadlines are rewrite policy and stay final.
            if self.profile.modern() && self.state == State::Connecting {
                self.logged_on = false;
                self.logon_mode = 0;
                self.request_reconnect(CONNECT_TIMEOUT_RECONNECT_DELAY);
            }
            self.fail(match self.state {
                State::Connecting => "ENet connection timed out before the connect event",
                State::AwaitHello => "Connected, but waiting for the server hello timed out",
                State::AwaitAcceptance => ADMISSION_TIMEOUT,
                State::AwaitItems { .. } => "Item transfer timed out",
                State::CheckingMedia | State::ItemsValidated { .. } => "Media validation timed out",
                State::AwaitWorldSelect => "Waiting for world selection timed out",
                State::JoiningWorld => "World entry timed out",
                _ => "Session timed out",
            });
        }
        Ok(())
    }
    /// Windows string 140352820 supplies this envelope; commands use the same route.
    pub fn send_chat(&mut self, text: &str) -> Result<bool, String> {
        // Local shortcut for the observed direct join, not a server chat command.
        if self.profile.modern()
            && self.state == State::WorldLoaded
            && let Some(destination) = text.strip_prefix("/go ")
        {
            self.join_world(destination)?;
            return Ok(true);
        }
        if self.state != State::WorldLoaded {
            return Err("Enter a world before sending chat.".into());
        }
        if text.len() > 256 || text.chars().any(|c| c.is_control() || c == '|') {
            return Err("Chat supports up to 256 bytes without control characters or |.".into());
        }
        if self.profile.modern() && self.trade_command(text)? {
            return Ok(true);
        }
        if text.trim().is_empty() {
            return Ok(false);
        }
        self.record(self.clock, super::diagnostics::GameAction::Chat(text.into()));
        self.outgoing
            .push_back(wire::text_packet(2, &format!("action|input\n|text|{text}")));
        Ok(true)
    }
    /// NetAvatar::SetAndBroadcastIconState (Android 4.13 `011671f0`): store the local
    /// eIconState and send game packet 18 (net ID +4, state +0x2c) only when it changes.
    pub fn set_icon_state(&mut self, state: i32) {
        if !self.profile.modern() {
            return;
        }
        let Some(id) = self.avatars.local_id else { return };
        let Some(player) = self.avatars.actors.get_mut(&id) else { return };
        if player.icon_state == state {
            return;
        }
        player.icon_state = state;
        self.outgoing.push_back(icon_state_packet(id, state));
    }
    pub fn take_outgoing(&mut self) -> Option<Vec<u8>> {
        self.outgoing.pop_front()
    }
    pub fn take_outgoing_packet(&mut self) -> Option<OutboundPacket> {
        self.outgoing.0.pop_front()
    }
    // Fixed UI labels only. Never echo arbitrary generic text or follow links.
    fn known_login_notice(message: &str) -> Option<&'static str> {
        let lower = message.to_ascii_lowercase();
        [
            ("advanced account protection", VERIFICATION_NOTICE),
            ("account verification required", VERIFICATION_NOTICE),
            ("server overloaded", "Server overloaded. Try again later."),
            ("too many people logging in", "Too many people logging in. Try again later."),
            ("undergoing maintenance", "The server is undergoing maintenance. Try again later."),
            ("update required", "Update required. Check that the client version is supported."),
            ("server requesting that you re-logon", "The server asked you to sign in again."),
            ("the server asked you to sign in again", "The server asked you to sign in again."),
        ].into_iter().find_map(|(key, label)| lower.contains(key).then_some(label))
    }

    /// Every line shows its emoticons (5.43 `ConsoleMessageCommon` 140baf360).
    fn push_console_line(&mut self, line: String) {
        self.console.push_back(self.emoticons.convert(&line));
        if self.console.len() > CONSOLE_HISTORY_LIMIT {
            self.console.pop_front();
        }
    }

    // The server supplies free text for some rejections. Keep this legacy
    // fallback isolated from UI state transitions.
    pub(super) fn rejection_reason(&self) -> Rejection {
        if self.server_message.as_deref().is_some_and(|s| s.to_ascii_lowercase().contains("expired")) {
            Rejection::Expired
        } else {
            Rejection::Rejected
        }
    }

    fn receive_notice_action(&mut self, text: &[u8], generic: bool) -> bool {
        let action = wire::field(text, b"action").map(|v| v.trim_ascii());
        let rejected = matches!(action, Some(b"logon_fail" | b"logoff"));
        if !rejected && action != Some(b"log") {
            return false;
        }
        if let Some(bytes) = wire::field(text, b"msg") {
            if !generic && !rejected && self.state == State::WorldLoaded {
                self.activation_notice(bytes);
            }
            let line = String::from_utf8_lossy(&bytes[..bytes.len().min(512)]);
            self.note_required_version(&line);
            // Generic text may contain private fields. Only use fixed labels there.
            let safe = if generic { Self::known_login_notice(&line) } else { Some(line.as_ref()) };
            if let Some(message) = safe {
                if self.state == State::AwaitAcceptance {
                    self.login_notice(message);
                } else if !generic {
                    self.server_message = Some(message.to_owned());
                }
                if !rejected {
                    self.push_console_line(message.to_owned());
                }
            }
        }
        if rejected && self.profile.modern() {
            self.receive_logoff(action == Some(b"logon_fail"));
        } else if rejected {
            self.logon_rejected = true;
            if !matches!(self.state, State::Failed(_)) {
                self.fail("server rejected login or logged off");
            }
        }
        true
    }

    /// 5.63 `OnTextGameMessage` (0x140561ba5..0x140561bf5).
    /// `logon_fail`: logonMode 0 runs `Kill` (type 3 `action|quit`, final); any other
    /// logonMode runs `Disconnect(false)`, which reconnects after 2000 ms.
    /// `logoff`: only `enet_peer_disconnect`; the DISCONNECT event that follows
    /// reconnects when logged on and is final otherwise.
    fn receive_logoff(&mut self, logon_fail: bool) {
        if logon_fail && self.logon_mode != 0 {
            self.log.event(format_args!("logon_fail after transfer lmode={}: reconnecting", self.logon_mode));
            self.disconnect_and_reconnect();
        } else if logon_fail {
            self.logon_rejected = true;
            if !matches!(self.state, State::Failed(_)) {
                self.fail("server rejected login");
            }
            self.quitting = true;
            self.outgoing.push_back(wire::text_packet(3, "action|quit"));
        } else {
            self.disconnect_requested = true;
            if !self.logged_on {
                self.logon_rejected = true;
            }
        }
    }

    fn note_required_version(&mut self, message: &str) {
        if self.state == State::AwaitAcceptance
            && let Some(version) = crate::protocol::required_version(message)
        {
            self.required_version = Some(version);
        }
    }

    fn login_notice(&mut self, message: &str) {
        if self.state != State::AwaitAcceptance || message.trim().is_empty() {
            return;
        }
        self.note_required_version(message);
        if let Some(notice) = Self::known_login_notice(message) {
            self.server_message = Some(notice.into());
            if notice == VERIFICATION_NOTICE {
                self.logon_rejected = true;
                self.fail(notice);
            }
        } else if self.server_message.as_deref().and_then(Self::known_login_notice).is_none() {
            // Keep a specific reason if an unrelated progress line follows it.
            self.server_message = Some(message.to_owned());
        }
    }

    pub fn receive(&mut self, bytes: &[u8], now: Duration) -> Result<(), String> {
        if self.expire_account(now) {
            return Ok(());
        }
        self.clock = now;
        self.advance_zoom();
        self.expire_notice();
        if matches!(self.state, State::Failed(_) | State::Disconnected) {
            return Ok(());
        }
        // 5.63 `ProcessPacket` (0x140429120) logs and drops a packet shorter than 4
        // bytes ("Bad packet length"), an unknown type and a bad tank packet ("Got bad
        // tank packet"); none of them ends the connection.
        let message = match wire::decode_for_profile(bytes, self.profile) {
            Ok(message) => message,
            Err(error) if self.profile.modern() => {
                self.log.event(format_args!("ignored bad packet len={} error={error}", bytes.len()));
                return Ok(());
            }
            Err(error) => return Err(error),
        };
        if self.state == State::AwaitAcceptance {
            match &message {
                Message::Hello => self.admission.note("greeting"),
                Message::Generic(_) => self.admission.note("generic text"),
                Message::Text(_) => self.admission.note("game text"),
                Message::Tracking(_) => self.admission.note("tracking"),
                Message::ClientLogRequest => self.admission.note("log request"),
                Message::Update(update) if update.subtype == 22 => self.admission.note("keepalive"),
                Message::Update(update) if update.subtype == 1 => {}
                Message::Update(_) => self.admission.note("update"),
                Message::Unknown(_) => self.admission.note("unknown"),
            }
        }
        if matches!(message, Message::Update(_)) {
            self.replies.answered();
        }
        match message {
            Message::Tracking(text) => {
                let previous = self.stats.level;
                if self.stats.update(text) && self.state == State::AwaitAcceptance {
                    self.admission.note("authentication warning");
                    if self.server_message.is_none() {
                        self.server_message = Some("Server reported an authentication error.".into());
                    }
                }
                if let Some(level) = self.stats.level
                    && previous.is_some_and(|old| level > old)
                {
                    self.push_console_line(format!("Level up! Level {level}"));
                }
                Ok(())
            }
            // The client never uploads local logs in response to a remote request.
            Message::ClientLogRequest => Ok(()),
            Message::Generic(text) => {
                if !self.receive_notice_action(text, true) && self.state == State::AwaitAcceptance {
                    let line = String::from_utf8_lossy(&text[..text.len().min(512)]);
                    if Self::known_login_notice(&line).is_some() {
                        self.login_notice(&line);
                    }
                }
                Ok(())
            }
            Message::Hello if self.state == State::AwaitHello => {
                self.admission = Default::default();
                self.admission_timeout_detail = None;
                self.state = State::AwaitAcceptance;
                self.deadline = Some(now + Duration::from_secs(10));
                // Protocol/version/name are recovered. Minimal guest identity is a private-fixture
                // implementation choice: machine/executable hashes and account login remain unported.
                let login = self.login_text()?;
                self.outgoing.push_back(wire::text_packet(2, &login));
                Ok(())
            }
            Message::Text(text) => {
                if self.receive_notice_action(text, false) {
                    return Ok(());
                }
                match wire::field(text, b"action") {
                    Some(b"world_validated") if self.state == State::WorldSelectReady => {
                        let name = wire::field(text, b"world_name")
                            .ok_or("world validation missing name")?;
                        let available = wire::field(text, b"available")
                            .ok_or("world validation missing availability")?;
                        let available = std::str::from_utf8(available)
                            .map_err(|_| "invalid world availability")?
                            .parse::<i32>()
                            .map_err(|_| "invalid world availability")?;
                        let name = String::from_utf8_lossy(name);
                        if self
                            .validation_pending
                            .as_ref()
                            .is_some_and(|pending| !pending.eq_ignore_ascii_case(&name))
                        {
                            return Ok(());
                        }
                        self.validation = Some((name.into_owned(), available));
                        self.validation_pending = None;
                    }
                    Some(b"play_sfx") if self.profile.modern() => self.receive_sound_text(text)?,
                    Some(b"play_music" | b"add_notification") if self.profile.modern() => {
                        self.receive_server_text_action(text, now)?;
                    }
                    _ => {}
                }
                Ok(())
            }
            Message::Update(update) if update.subtype == 1 => {
                // 5.63 0x1405659fc: "Error reading function packet, ignoring".
                let slots = match wire::variants_for_profile(update.extension, self.profile) {
                    Ok(slots) => slots,
                    Err(error) if self.profile.modern() => {
                        self.log.event(format_args!(
                            "ignored unreadable function packet bytes={} error={error}",
                            update.extension.len()
                        ));
                        return Ok(());
                    }
                    Err(error) => return Err(error),
                };
                if self.state == State::AwaitAcceptance {
                    let kind = match slots[0].as_ref() {
                        Some(Variant::String(name)) => match name.as_slice() {
                            b"OnDialogRequest" | b"OnDialogRequestRML" => "dialog",
                            b"SetHasGrowID" | b"GrowIDChanged" => "account",
                            b"OnConsoleMessage" | b"OnTextOverlay" | b"OnAddNotification" => "notice",
                            b"OnRequestWorldSelectMenu" => "world menu",
                            b"OnSendToServer" => "transfer",
                            b"OnSetNpcXMLIndexes" => "npc settings",
                            b"OnOverrideGDPRFromServer" => "privacy settings",
                            b"OnSetRoleSkinsAndTitles" => "role settings",
                            _ if name == ACCEPT => "acceptance",
                            _ => "other callback",
                        },
                        _ => "unknown",
                    };
                    self.admission.note(kind);
                    // Preserve callback arrival order even if a redirect clears the summary.
                    if self.admission_events.len() < 64 {
                        self.admission_events.push_back(kind);
                    }
                }
                // 5.63 packet 1 (0x1405659ca) calls at once only for delay -1; any other
                // delay, 0 included, goes through the message manager, which runs after
                // the received packets (here: tick after poll).
                let queued = if self.profile.modern() {
                    update.delay != -1
                } else {
                    update.delay > 0
                };
                if queued {
                    // Restored worlds can still send actor updates after quit_to_exit.
                    // Keep global callbacks (including the selector and redirects).
                    if self.profile.modern() && self.selector_exit_sent
                        && self.state == State::AwaitWorldSelect && update.net_id > 0
                        && matches!(&slots[0], Some(Variant::String(name)) if matches!(
                            name.as_slice(), b"OnSetPos" | b"OnSetClothing" | b"OnSetFreezeState"
                        ))
                    {
                        return Ok(());
                    }
                    self.queue_callback(now, update.delay.max(0), update.net_id, update.extension.len(), slots)
                } else {
                    self.callback_for(update.net_id, slots)
                }
            }
            Message::Update(update) if update.subtype == 19 && self.profile.modern() => {
                // ScheduleItemEffect (5.63 140569590): an OnItemEffect call after the delay at
                // +0x14. Mode 7 flies to a named screen element, which this client lacks.
                let p = update.payload;
                let int = |offset| crate::interaction::integer(p, offset);
                let float = |offset| int(offset).map(|v| f32::from_bits(v as u32));
                let mode = *p.get(3).ok_or("truncated item effect")?;
                if mode == 7 {
                    let slots = [
                        Some(Variant::String(b"OnItemEffect".to_vec())),
                        Some(Variant::Int(7)),
                        Some(Variant::Int(int(0x2c)?)),
                        Some(Variant::Int(int(0x30)?)),
                        Some(Variant::Vec2([float(0x18)?, float(0x1c)?])),
                        Some(Variant::String(update.extension.to_vec())),
                        Some(Variant::Int(int(8)?)),
                    ];
                    return self.queue_callback(now, int(0x14)?.max(0), -1, 0, slots);
                }
                let mut slots: [Option<Variant>; 7] = std::array::from_fn(|_| None);
                slots[0] = Some(Variant::String(b"OnItemEffect".to_vec()));
                slots[1] = Some(Variant::Int(mode.into()));
                slots[2] = Some(Variant::Int(int(0x2c)?));
                slots[3] = Some(Variant::Int(int(0x30)?));
                slots[4] = Some(Variant::Vec2([float(0x20)?, float(0x24)?]));
                let first = if mode == 3 { int(4)? as f32 } else { float(0x18)? };
                slots[5] = Some(Variant::Vec2([first, float(0x1c)?]));
                slots[6] = Some(Variant::Int(int(8)?));
                self.queue_callback(now, int(0x14)?.max(0), -1, 0, slots)
            }
            Message::Update(update) if update.subtype == 17 && self.profile.modern() => {
                // 5.63 game packet 17 (case 140567cde -> 140569a20) carries no variant
                // list: the client builds an OnParticleEffect call from header fields and
                // schedules it with the header delay (+0x14). The effect ID is the net-ID
                // field, or the float at +0x24 once server_data.php sent proto >= 44.
                let p = update.payload;
                let float = |offset| -> Result<f32, String> {
                    Ok(f32::from_bits(crate::interaction::integer(p, offset)? as u32))
                };
                let effect = if self.options.server_proto >= 44 {
                    float(0x24)? as i32 // cvttss2si
                } else {
                    update.net_id
                };
                let mut slots: [Option<Variant>; 7] = std::array::from_fn(|_| None);
                slots[0] = Some(Variant::String(b"OnParticleEffect".to_vec()));
                slots[1] = Some(Variant::UInt(effect as u32));
                slots[2] = Some(Variant::Vec2([float(0x18)?, float(0x1c)?]));
                slots[3] = Some(Variant::Float(float(0x28)?));
                slots[4] = Some(Variant::Float(float(0x20)?));
                if update.delay > 0 {
                    self.queue_callback(now, update.delay, -1, 0, slots)
                } else {
                    self.callback_for(-1, slots)
                }
            }
            Message::Update(update) if update.subtype == 16 => {
                let State::AwaitItems { hash } = self.state else {
                    return Err("unsolicited item database".into());
                };
                let bytes = item_download::decode(update.extension, update.delay as u32)?;
                let actual = items::hash(&bytes);
                if actual != hash {
                    return Err(format!("Item database mismatch ({} bytes, expected {hash:08x}, got {actual:08x})", bytes.len()));
                }
                self.install_items(bytes, hash, ItemSource::Downloaded)?;
                Ok(())
            }
            Message::Update(update) if update.subtype == 4 => {
                // A server may restore the last world before the first menu.
                // Don't decode or install its map. Wait for the real selector callback.
                if self.profile.modern()
                    && self.state == State::AwaitWorldSelect
                    && !self.world_requested
                {
                    if !self.selector_exit_sent {
                        self.request_selector();
                    }
                    return Ok(());
                }
                // 5.63 loads a map whenever one arrives in the game screen (140566b6f; 5.43
                // ProcessTankUpdatePacket case 4 only looks for "ConsoleLogParent"): a door,
                // a curse or a moderator's pull sends it without a join_request.
                let transfer = self.profile.modern() && self.state == State::WorldLoaded;
                if self.profile.modern() && self.state == State::WorldSelectReady {
                    // The game screen does not exist here, so the original skips the packet.
                    self.log.event(format_args!("map ignored: no game screen"));
                    return Ok(());
                }
                if !transfer && self.state != State::JoiningWorld
                    && !(self.profile.modern() && self.state == State::AwaitWorldSelect)
                {
                    self.log.event(format_args!("map rejected: unsolicited world data state={}",
                        super::auth::diagnostics::stage(&self.state)));
                    return Err("unsolicited world data".into());
                }
                let items = self
                    .items
                    .as_ref()
                    .ok_or("world data requires item metadata")?;
                let parsed = crate::world::World::parse_for_profile(update.extension, items, self.profile);
                // 5.63 repairs unknown items and extra flags while loading; log each repair.
                for note in crate::world::take_load_notes() {
                    self.log.event(format_args!("map load: {note}"));
                }
                let mut world = match parsed {
                    Err(error) if self.profile.modern() => {
                        // A bad destination map does not invalidate the authenticated session.
                        self.activation_reply("map rejected");
                        self.log.event(format_args!("map rejected: bytes={} error={error}", update.extension.len()));
                        save_rejected_map(update.extension);
                        self.world_entry_error = Some(error);
                        self.request_selector();
                        return Ok(());
                    }
                    result => result?,
                };
                for tile in &mut world.tiles {
                    tile.received_at = now;
                    if let Some(crate::world::TileExtra::Tree(tree) | crate::world::TileExtra::Provider(tree)) = &mut tile.extra {
                        tree.rebase(now);
                    }
                }
                if transfer {
                    self.activation_reply("map");
                    self.reset_for_world_entry();
                    self.doors.awaiting_transfer_spawn = true;
                }
                self.scene_revision = self.scene_revision.wrapping_add(1);
                self.avatars.clear_passages();
                self.pending_destination = None;
                let mut world = world;
                world.respawn_timeout = self.respawn_timeout;
                self.world = Some(world);
                self.avatars.dungeon = self.avatars.dungeon.carry();
                self.state = State::WorldLoaded;
                self.gem_counter = crate::net_health::GemCounter::new(self.gems);
                self.step_effects.clear();
                let best = self.best_zoom();
                if let Some(to) = self.guide.camera.enter_world(best) {
                    self.start_zoom(to, &Some(Variant::UInt(crate::guide_popups::ENTRY_ZOOM_MS)))?;
                } else {
                    self.start_zoom(10000., &Some(Variant::UInt(1000)))?;
                }
                self.deadline = None;
                Ok(())
            }
            Message::Update(update) if update.subtype == 34 && self.profile.modern() => {
                self.npc_event(update.payload, update.extension, now)
            }
            Message::Update(update) if update.subtype == 20 && self.profile.modern() => {
                let mut values = [0.; 5];
                for (index, offset) in [16, 24, 28, 32, 36].into_iter().enumerate() {
                    let value =
                        f32::from_bits(crate::interaction::integer(update.payload, offset)? as u32);
                    if !value.is_finite() || value.abs() > 1_000_000. {
                        return Err("invalid player parameter block".into());
                    }
                    values[index] = value;
                }
                if self.parameter_blocks.len() >= 256
                    && !self.parameter_blocks.contains_key(&update.net_id)
                {
                    return Err("player parameter limit".into());
                }
                if self.avatars.local_id == Some(update.net_id) {
                    // Header byte 3 is the fist modifier, byte 2 the build modifier.
                    let modifier = |byte: u8| f32::from(byte) - 128.;
                    self.reach_bonus = [modifier(update.payload[3]), modifier(update.payload[2])];
                    // 5.63 SetCharacterState 140521904: header byte 1 is the punch type.
                    self.touch.punch_type = update.payload[1];
                }
                if let Some(actor) = self.avatars.actors.get_mut(&update.net_id) {
                    let primary = crate::interaction::integer(update.payload, 20)? as u32;
                    let secondary = crate::interaction::integer(update.payload, 12)? as u32;
                    actor.apply_character_state([primary, secondary], values);
                    actor.extra.punch_type = update.payload[1];
                    // 5.63 140521954: hair dye +0x2c, eye colour +0x30, pupil colour +0x08.
                    // A short packet keeps the previous colours.
                    let colour = |at| crate::interaction::integer(update.payload, at).ok().map(|v| v as u32);
                    if let (Some(hair_dye), Some(eyes), Some(pupils)) = (colour(0x2c), colour(0x30), colour(8)) {
                        actor.pose.appearance = crate::avatar_animation::Appearance { hair_dye, eyes, pupils };
                    }
                }
                self.parameter_blocks.insert(update.net_id, values);
                Ok(())
            }
            // 5.63 game packet 35 -> HandleSpecialEvent 140550e30 (adventure items).
            Message::Update(update) if update.subtype == 35 && self.state == State::WorldLoaded => {
                match self.world.as_mut().map(|world| crate::interaction::Adventure::special_event(world, update.payload)) {
                    Some(Ok(show)) => self.show_adventure(show),
                    Some(Err(error)) => self.log.event(format_args!("special event ignored: {error}")),
                    None => {}
                }
                Ok(())
            }
            Message::Update(update) if update.subtype == 18 && self.profile.modern() => {
                // 5.63 game packet 18 (140565fe1 -> 140511e40, Android
                // NetAvatar::OnSetIconState): the int at +0x2c becomes avatar +0x18c.
                let state = crate::interaction::integer(update.payload, 0x2c)?;
                if let Some(actor) = self.avatars.actors.get_mut(&update.net_id) {
                    actor.icon_state = state;
                }
                Ok(())
            }
            Message::Update(update)
                if update.subtype == 29 && self.profile.modern() && self.state == State::WorldLoaded =>
            {
                // 5.63 game packet 29 (140564636; 5.43 ProcessTankUpdatePacket case 0x1d): OnSetPos
                // to the packet position, the local avatar zooms to the best zoom (10000) over
                // 1000 ms, OnSetFreezeState 0, then parm1 0 plays door_open.wav and 1 teleport.wav.
                if !self.avatars.actors.contains_key(&update.net_id) {
                    return Ok(());
                }
                let pos = [
                    f32::from_bits(crate::interaction::integer(update.payload, 24)? as u32),
                    f32::from_bits(crate::interaction::integer(update.payload, 28)? as u32),
                ];
                if !pos.iter().all(|v| v.is_finite()) {
                    return Err("invalid set-position packet".into());
                }
                let id = update.net_id;
                self.callback_for(id, [Some(Variant::String(b"OnSetPos".to_vec())), Some(Variant::Vec2(pos))])?;
                if self.avatars.local_id == Some(id) {
                    self.start_zoom(10000., &Some(Variant::UInt(1000)))?;
                }
                self.callback_for(id, [Some(Variant::String(b"OnSetFreezeState".to_vec())), Some(Variant::UInt(0))])?;
                match crate::interaction::integer(update.payload, 20)? {
                    0 => queue_at(&mut self.positioned_sounds, "audio/door_open.wav", pos),
                    1 => queue_at(&mut self.positioned_sounds, "audio/teleport.wav", pos),
                    _ => {}
                }
                Ok(())
            }
            Message::Update(update) if update.subtype == 45 && self.profile.modern() => {
                // 5.63 game packet 45 (140565953): the first extra byte holds jump flags.
                if let (Some(&flags), Some(actor)) =
                    (update.extension.first(), self.avatars.actors.get_mut(&update.net_id))
                {
                    actor.apply_jump_flags(flags);
                }
                Ok(())
            }
            Message::Update(update) if update.subtype == 22 && self.profile.modern() => {
                let challenge = crate::interaction::integer(update.payload, 20)?;
                let physics = self
                    .avatars
                    .local_id
                    .and_then(|id| self.parameter_blocks.get(&id))
                    // 140567613 reports the avatar's stored values, so +0x20 is clamped.
                    .map(|p| [p[4], p[3].clamp(0.01, 1000.)]);
                // Native reports its own server-given values, not client settings.
                let state = modern559_ping::PingState {
                    punch_reach: (self.reach_bonus[0] + 2.) * 32.,
                    build_reach: (self.reach_bonus[1] + 2.) * 32.,
                    avatar: self.avatars.local().map(|player| modern559_ping::PingAvatar {
                        state_bits: player.state[0],
                        max_air_jumps: player.air_jump_record,
                        integrity_code: 0,
                        physics,
                    }),
                };
                self.outgoing.push_back(modern559_ping::reply(
                    challenge,
                    now.as_millis() as u32,
                    state,
                ));
                Ok(())
            }
            Message::Update(update)
                if update.subtype == 9 && self.profile.modern() && self.items.is_some() =>
            {
                // 5.63 140688050: the u16 count needs acceptance `bigBackpack=1`.
                let big_backpack = self.server.settings.as_ref()
                    .is_some_and(|s| s.get("bigBackpack") == Some("1"));
                let (mut inventory, warnings) = crate::inventory::Inventory::read_snapshot(
                    update.extension,
                    self.items.as_ref().unwrap(),
                    big_backpack,
                )?;
                for warning in warnings {
                    self.log.event(format_args!("{warning}"));
                }
                inventory.select(self.inventory.selected);
                // Favourites live in a separate PlayerItems map (+0x78) that the server
                // fills by callback. Assumed to survive a list snapshot (not yet checked
                // against PlayerItems::Serialize).
                inventory.favourites = std::mem::take(&mut self.inventory.favourites);
                inventory.favourite_limit = self.inventory.favourite_limit;
                inventory.favourite_pending = std::mem::take(&mut self.inventory.favourite_pending);
                if let Some(player) = self.avatars.local().filter(|p| p.clothing_received) {
                    inventory.sync_clothing(&player.clothing, self.items.as_ref().unwrap());
                }
                self.inventory = inventory;
                self.scene_revision = self.scene_revision.wrapping_add(1);
                Ok(())
            }
            Message::Update(update)
                if self.state == State::WorldLoaded
                    && matches!(update.subtype, 3 | 5 | 6 | 8 | 9 | 12 | 13 | 14 | 15) =>
            {
                let items = self
                    .items
                    .as_ref()
                    .ok_or("interaction requires item metadata")?;
                match update.subtype {
                    5 => {
                        let world = self.world.as_mut().ok_or("tile update requires world")?;
                        let tile = [
                            crate::interaction::integer(update.payload, 44)?,
                            crate::interaction::integer(update.payload, 48)?,
                        ];
                        let index = crate::interaction::index(world, tile)?;
                        let replaced = world.replace_tile_for_profile(
                            index,
                            update.extension,
                            items,
                            now,
                            self.profile,
                        );
                        for note in crate::world::take_load_notes() {
                            self.log.event(format_args!("tile update {tile:?}: {note}"));
                        }
                        if let Err(error) = replaced {
                            if self.profile.modern() && error.starts_with("unsupported modern tile extra ") {
                                self.log.event(format_args!("tile update {tile:?}: {error}"));
                                self.world_entry_error = Some(error);
                                self.request_selector();
                                return Ok(());
                            }
                            return Err(error);
                        }
                        let updated = &world.tiles[index];
                        if items
                            .records
                            .get(updated.foreground as usize)
                            .is_some_and(|fg| crate::interaction::special_foreground(fg.action))
                        {
                            self.log.event(format_args!(
                                "tile update tile={tile:?} foreground={} action={} extra={:?} flags={:#x}",
                                updated.foreground, items.records[updated.foreground as usize].action,
                                updated.extra.as_ref().map(crate::world::TileExtra::kind), updated.flags
                            ));
                        }
                    }
                    6 => {
                        let world = self.world.as_mut().ok_or("tile update requires world")?;
                        let replaced = world.replace_tiles_for_profile(update.extension, items, now, self.profile);
                        for note in crate::world::take_load_notes() {
                            self.log.event(format_args!("tile list: {note}"));
                        }
                        match replaced {
                            Ok(indices) => self
                                .log
                                .event(format_args!("tile list updated {} tiles", indices.len())),
                            Err(error) => {
                                if self.profile.modern() && error.starts_with("unsupported modern tile extra ") {
                                    self.log.event(format_args!("tile list: {error}"));
                                    self.world_entry_error = Some(error);
                                    self.request_selector();
                                    return Ok(());
                                }
                                return Err(error);
                            }
                        }
                    }
                    15 => {
                        let world = self.world.as_mut().ok_or("lock update requires world")?;
                        let tile = [
                            crate::interaction::integer(update.payload, 44)?,
                            crate::interaction::integer(update.payload, 48)?,
                        ];
                        let index = crate::interaction::index(world, tile)?;
                        let item = u16::try_from(crate::interaction::integer(update.payload, 20)?)
                            .map_err(|_| "lock item outside u16")?;
                        let count = usize::try_from(crate::interaction::integer(update.payload, 8)?)
                            .map_err(|_| "negative lock area count")?;
                        let area: Vec<usize> = update
                            .extension
                            .get(..count.checked_mul(2).ok_or("lock area overflow")?)
                            .ok_or("truncated lock area")?
                            .chunks_exact(2)
                            .map(|w| usize::from(u16::from_le_bytes([w[0], w[1]])))
                            .collect();
                        world.apply_lock_for_profile(index, item, update.net_id, &area, items, self.profile)?;
                        self.log.event(format_args!(
                            "lock placed tile={tile:?} item={item} owner={} area={}",
                            update.net_id,
                            area.len()
                        ));
                    }
                    12 => {
                        // 5.63 0x1405660d2: the sound comes before the tree update applies.
                        let tile = [
                            crate::interaction::integer(update.payload, 44)?,
                            crate::interaction::integer(update.payload, 48)?,
                        ];
                        match crate::sound::tree(crate::interaction::integer(update.payload, 8)?) {
                            Some(crate::sound::TreeSound::Hit) => self
                                .play_at("audio/wood_damage.wav", [tile[0] as f32 * 32., tile[1] as f32 * 32.]),
                            Some(crate::sound::TreeSound::Harvest) => {
                                if let Some(player) = self.avatars.actors.get_mut(&update.net_id) {
                                    player.sound("audio/tree_harvest.wav");
                                }
                                let struck = self.world.as_ref().zip(self.items.as_ref()).and_then(|(world, items)| {
                                    let index = crate::interaction::index(world, tile).ok()?;
                                    Some(struck(items, &world.tiles[index], tile))
                                });
                                if let Some(struck) = struck {
                                    self.hit_effects(update.net_id, &struck, true, now);
                                }
                            }
                            None => {}
                        }
                        crate::interaction::tree_change(
                            self.world.as_mut().ok_or("tree update requires world")?,
                            update.payload,
                            now,
                        )?
                    }
                    8 => {
                        let world = self.world.as_mut().ok_or("tile damage requires world")?;
                        let hit = crate::interaction::tile_damage(world, items, update.payload, now)?;
                        let x = crate::interaction::integer(update.payload, 44)?;
                        let y = crate::interaction::integer(update.payload, 48)?;
                        if let Some(i) = hit {
                            let t = &world.tiles[i];
                            // 5.63 0x140564a35: no sound unless the punching avatar is known.
                            if self.avatars.actors.contains_key(&update.net_id) {
                                let id = if t.foreground != 0 { t.foreground } else { t.background };
                                for file in crate::sound::tile_hit(&items.records[id as usize], t.flags, t.damage.amount) {
                                    queue_at(&mut self.positioned_sounds, file, [x as f32 * 32., y as f32 * 32.]);
                                }
                            }
                            if !crate::interaction::ordinary(items.records[t.foreground as usize].action) {
                                self.log.event(format_args!(
                                    "tile hit tile=[{x}, {y}] foreground={} flags={:#x} damage={}",
                                    t.foreground, t.flags, t.damage.amount
                                ));
                            }
                        }
                        if let Ok(index) = crate::interaction::index(world, [x, y]) {
                            let struck = struck(items, &world.tiles[index], [x, y]);
                            self.hit_effects(update.net_id, &struck, false, now);
                        }
                    }
                    9 => {
                        let selected = self.inventory.selected;
                        let mut inventory = crate::inventory::Inventory::read_for_profile(
                            update.extension,
                            items,
                            self.profile,
                        )?;
                        inventory.select(selected);
                        self.inventory = inventory;
                    }
                    13 => {
                        self.inventory.apply_delta(update.payload, items)?;
                        if let Some(id) = crate::magplant::received(update.payload, items) {
                            self.inventory.select(id);
                            self.inventory.quick_event(crate::inventory::QuickSlotEvent::First(id));
                        }
                        if self.profile.modern()
                            && let Some(player) = self.avatars.local().filter(|p| p.clothing_received)
                        {
                            self.inventory.sync_clothing(&player.clothing, items);
                        }
                    }
                    3 => {
                        let world = self.world.as_mut().ok_or("tile change requires world")?;
                        let tile = [
                            crate::interaction::integer(update.payload, 44)?,
                            crate::interaction::integer(update.payload, 48)?,
                        ];
                        let old = &world.tiles[crate::interaction::index(world, tile)?];
                        let before = [old.foreground, old.background];
                        let struck = struck(items, old, tile);
                        let id = crate::interaction::integer(update.payload, 20)?;
                        let destroyed = (old.foreground != 0 || old.background != 0)
                            && items
                                .records
                                .get(id as usize)
                                .is_some_and(|item| item.action == 0);
                        // 5.63 0x140565235: the local player's echo spends one of a non-fist
                        // item before the change applies, whether or not the change takes.
                        if self.avatars.local_id == Some(update.net_id)
                            && items
                                .records
                                .get(id as usize)
                                .is_some_and(|item| item.action != 0 && item.max_amount != 0)
                            && f32::from_bits(
                                crate::interaction::integer(update.payload, 40)? as u32
                            ) == 0.
                        {
                            self.inventory.remove(id as u16, 1)?;
                        }
                        let world = self.world.as_mut().ok_or("tile change requires world")?;
                        crate::interaction::tile_change_at(world, items, update.payload, now)?;
                        let now_tile = &world.tiles[crate::interaction::index(world, tile)?];
                        let after = [now_tile.foreground, now_tile.background];
                        if let Some(file) = u16::try_from(id)
                            .ok()
                            .and_then(|id| items.records.get(id as usize))
                            .and_then(|item| {
                                // 5.63 0x1405529d0: a remote that holds a seed plants.
                                let plants = item.action == 112
                                    && crate::magplant::build_action(item, self.planter, items) == 19;
                                let plants = plants.then_some("audio/tree_plant.wav");
                                plants.or_else(|| crate::sound::tile_change(items, item, before, after))
                            })
                        {
                            queue_at(&mut self.positioned_sounds, file, [tile[0] as f32 * 32., tile[1] as f32 * 32.]);
                        }
                        if destroyed {
                            self.hit_effects(update.net_id, &struck, true, now);
                        }
                        self.interaction_hint.clear();
                    }
                    14 => {
                        // 5.63 0x140567401: spawns (-1) and changes (-3) share a 150 ms gap.
                        if matches!(update.net_id, -1 | -3) && self.object_sound_until < self.clock {
                            let at = [24, 28].map(|offset| {
                                crate::interaction::integer(update.payload, offset)
                                    .map(|bits| f32::from_bits(bits as u32))
                            });
                            if let [Ok(x), Ok(y)] = at {
                                queue_at(&mut self.positioned_sounds, "audio/object_spawn2.wav", [x, y]);
                                self.object_sound_until = self.clock
                                    + Duration::from_millis(crate::sound::OBJECT_SPAWN_GAP_MS);
                            }
                        }
                        let world = self.world.as_mut().ok_or("object change requires world")?;
                        if let Some(object) =
                            crate::interaction::object_change(world, items, update.payload, now)?
                        {
                            self.pickup_pending.remove(&object.uid);
                            let (from, count) = ([object.x, object.y], object.amount.into());
                            if let Some(item) = items.records.get(object.item as usize) {
                                if self.avatars.local_id == Some(update.net_id) {
                                    if let Some(view) = self.view {
                                        self.avatars.effects.pick_up_local(item, count, from, view);
                                    }
                                } else if let Some(player) = self.avatars.actors.get(&update.net_id) {
                                    let to = player.center_point();
                                    self.avatars.effects.pick_up_remote(item, count, from, update.net_id, to);
                                }
                            }
                            if self.avatars.local_id == Some(update.net_id) {
                                // OnSetBux gives the whole balance later, so nothing is counted twice.
                                let count = object.amount;
                                if crate::net_health::collected(object.item, count, &mut self.gems, &mut self.pearls) {
                                    if object.item == crate::net_health::GEMS && self.view.is_none() {
                                        self.gem_counter.wake();
                                    }
                                } else {
                                    self.inventory.pick_up(object.item, object.amount, items)?;
                                }
                            }
                        }
                        // A dropped item flies from the player who dropped it.
                        let dropper = crate::interaction::integer(update.payload, 8)?;
                        if update.net_id != -3
                            && dropper != -1
                            && let Some(player) = self.avatars.actors.get(&dropper)
                            && let Some(item) = usize::try_from(crate::interaction::integer(update.payload, 20)?)
                                .ok()
                                .and_then(|id| items.records.get(id))
                        {
                            let float = |offset| {
                                crate::interaction::integer(update.payload, offset).map(|v| f32::from_bits(v as u32))
                            };
                            let (from, to) = (player.center_point(), [float(24)?, float(28)?]);
                            self.avatars.effects.fly_to(item, float(16)? as i32, from, to);
                        }
                    }
                    _ => unreachable!(),
                }
                self.scene_revision = self.scene_revision.wrapping_add(1);
                Ok(())
            }
            Message::Update(update) if update.subtype == 0 && self.state == State::WorldLoaded => {
                if let Some(player) = self.avatars.actors.get_mut(&update.net_id) {
                    let movement = crate::avatar::Movement::read(update.payload)?;
                    player.receive(movement, now);
                    // 5.63 SetVisualState 0x140522b17: a remote jump runs OnJump, sound included.
                    // Ground contact comes from bit 0x20 (written to +0xe0 just before).
                    if !player.local
                        && movement.flags & 0x80 != 0
                        && let (Some(world), Some(items)) = (&self.world, &self.items)
                    {
                        let wet = crate::avatar::swimming::center_tile(world, player)
                            .is_some_and(|t| t.flags & crate::tile_visuals::WATER != 0);
                        let grounded = std::mem::replace(&mut player.grounded, movement.flags & 0x20 != 0);
                        player.jump_sound(items, wet);
                        player.grounded = grounded;
                        crate::special_deaths::jumped(player, movement.flags);
                    }
                    if !player.local && movement.flags & crate::jammers::GOT_PUNCHED != 0 {
                        let jammed = self.world.as_ref().is_some_and(crate::world::punch_jammer_on);
                        crate::jammers::got_punched(player, jammed);
                    }
                    if !player.local && !player.dead && movement.flags & 0x600 != 0 {
                        let tile = [
                            crate::interaction::integer(update.payload, 44)?,
                            crate::interaction::integer(update.payload, 48)?,
                        ];
                        if self
                            .world
                            .as_ref()
                            .is_some_and(|world| crate::interaction::index(world, tile).is_ok())
                        {
                            if movement.flags & 0x400 != 0 {
                                let id = crate::interaction::integer(update.payload, 20)?;
                                if let Ok(id) = u16::try_from(id) {
                                    let action = self
                                        .items
                                        .as_ref()
                                        .and_then(|db| db.records.get(id as usize))
                                        .map(|item| item.action);
                                    if let Some(action) = action {
                                        player.begin_build_with_action(
                                            tile,
                                            id,
                                            action,
                                            &mut self.avatars.effects,
                                        );
                                    }
                                }
                            } else {
                                player.begin_hand(tile, false);
                            }
                        }
                    }
                }
                self.remote_punch(update.net_id, update.payload)?;
                Ok(())
            }
            Message::Update(update)
                if self.profile.modern() && server_calls::GAME_PACKETS.contains(&update.subtype) =>
            {
                self.receive_game_packet(&update, now)
            }
            Message::Unknown(kind) if self.receive_other_packet(kind, bytes) => Ok(()),
            Message::Unknown(kind) => {
                // 5.63 0x1404295e2: "Got unknown packet type: %d", then ignored.
                self.log.event(format_args!("ignored unknown packet type {kind}"));
                Ok(())
            }
            _ => Ok(()),
        }
    }
    /// 5.63 SetVisualState punch branch (0x14051c830, 5.43 140b8d020): a remote punch (0x200)
    /// whose tile overlaps the local avatar's rect calls OnPunched and reports the hit with
    /// packet 0x17 (puncher net id at 8, tile index at 20). Music (18) and neutron beam (69)
    /// punches never hit. The punch-power release path (0x800000) is not modelled.
    fn remote_punch(&mut self, net_id: i32, payload: &[u8]) -> Result<(), String> {
        let flags = crate::interaction::integer(payload, 12)? as u32;
        let (Some(world), Some(local_id)) = (&self.world, self.avatars.local_id) else {
            return Ok(());
        };
        if flags & 0x200 == 0 || net_id == local_id {
            return Ok(());
        }
        let Some(puncher) = self.avatars.actors.get(&net_id) else {
            return Ok(());
        };
        if matches!(puncher.extra.punch_type, 18 | 69) {
            return Ok(());
        }
        let (from, power, kind) = (puncher.position, puncher.extra.knockback_power, puncher.extra.punch_type);
        let tile = [crate::interaction::integer(payload, 44)?, crate::interaction::integer(payload, 48)?];
        let Ok(index) = crate::interaction::index(world, tile) else {
            return Ok(());
        };
        let jammed = crate::world::punch_jammer_on(world);
        let Some(local) = self.avatars.actors.get_mut(&local_id) else {
            return Ok(());
        };
        if local.state[0] & 1 != 0
            || local.freeze_state != 0
            || !crate::hazards::overlaps_tile(local.position, local.size, tile)
        {
            return Ok(());
        }
        local.on_punched(from, power, kind, jammed);
        let mut packet = crate::interaction::request(0x17, index as u32, [0.; 2], [0; 2]);
        packet[12..16].copy_from_slice(&net_id.to_le_bytes());
        self.outgoing.push_back(packet);
        Ok(())
    }
    /// Schedule a callback `delay` ms from now. Multiple delayed events per player can
    /// arrive in one poll, so queue depth and retained strings are bounded independently.
    fn queue_callback<const N: usize>(
        &mut self,
        now: Duration,
        delay: i32,
        net_id: i32,
        size: usize,
        slots: [Option<Variant>; N],
    ) -> Result<(), String> {
        let limit = if self.profile.modern() { 4096 } else { 64 };
        if self.pending_bytes_upper_bound + size > wire::MAX_PACKET {
            self.pending_bytes_upper_bound = self.pending.iter()
                .flat_map(|(_, _, values)| values.iter().flatten())
                .map(|v| match v {
                    Variant::String(bytes) => bytes.capacity(),
                    _ => 0,
                }).sum();
        }
        let depth = self.pending.len();
        if depth >= limit || self.pending_bytes_upper_bound + size > wire::MAX_PACKET {
            self.log.event(format_args!("delayed callback limit depth={depth} incoming={size}"));
            return Err("delayed callback queue exceeded its resource limit".into());
        }
        if depth >= 64 && depth.is_power_of_two() {
            self.log.event(format_args!(
                "delayed callback burst depth={depth} delay_ms={delay} actor={}",
                net_id > 0
            ));
        }
        self.pending_bytes_upper_bound += size;
        let slots = std::array::from_fn(|i| slots.get(i).cloned().flatten());
        self.pending.push((now + Duration::from_millis(delay as u64), net_id, slots));
        Ok(())
    }
    #[cfg(test)]
    fn callback(&mut self, slots: [Option<Variant>; 6]) -> Result<(), String> {
        self.callback_for(-1, slots)
    }
    fn callback_for<const N: usize>(
        &mut self,
        net_id: i32,
        slots: [Option<Variant>; N],
    ) -> Result<(), String> {
        let slots: [Option<Variant>; 7] = std::array::from_fn(|i| slots.get(i).cloned().flatten());
        let Some(Variant::String(name)) = &slots[0] else {
            return Err("callback name must be a string in slot zero".into());
        };
        if self.events.is_some() && self.observable() && !super::diagnostics::private_callback(name) {
            let last = slots.iter().rposition(Option::is_some).map_or(0, |i| i + 1);
            let slots = slots[..last].iter().map(|s| s.clone().unwrap_or(Variant::Int(0))).collect();
            if let Some(events) = &mut self.events {
                events.push(super::diagnostics::SessionEvent::Callback { net_id, slots });
            }
        }
        if self.state == State::AwaitAcceptance
            && matches!(name.as_slice(), b"OnTextOverlay" | b"OnAddNotification")
        {
            // Only show recognized fixed labels. Never display arbitrary callback data.
            for value in slots[1..].iter().flatten() {
                if let Variant::String(bytes) = value {
                    let text = String::from_utf8_lossy(&bytes[..bytes.len().min(512)]);
                    if Self::known_login_notice(&text).is_some() {
                        self.login_notice(&text);
                        break;
                    }
                }
            }
            return Ok(());
        }
        if name.as_slice() == b"OnReceivedTodaysDate" {
            let field = |i: usize| match &slots[i] {
                Some(Variant::Float(v)) => *v as i32,
                Some(Variant::UInt(v)) => f32::from_bits(*v) as i32,
                Some(Variant::Int(v)) => f32::from_bits(*v as u32) as i32,
                _ => 0,
            };
            // totalPlayedTime is stored as uint32 natively; the i32 keeps the same truncation
            // for the values the server sends.
            self.todays_date = Some([field(1), field(2), field(3), field(4)]);
            return Ok(());
        }
        if name.as_slice() == b"OnUpdateRespawnTimeout" {
            // 5.43 GameLogicComponent::OnUpdateRespawnTimeout 140bc59e0 (5.63 140563320?):
            // a positive int32 sets isHaveRespawnTimeout, which Tile::IsCollidable reads.
            self.respawn_timeout = variant_u32(&slots[1]) as i32 > 0;
            if let Some(world) = &mut self.world {
                world.respawn_timeout = self.respawn_timeout;
            }
            self.scene_revision = self.scene_revision.wrapping_add(1);
            return Ok(());
        }
        if self.state == State::WorldLoaded {
            match name.as_slice() {
                b"OnSetCurrentWeather" | b"OnSetBaseWeather" => {
                    let value = match slots[1] {
                        Some(Variant::Int(v)) => u16::try_from(v).ok(),
                        Some(Variant::UInt(v)) => u16::try_from(v).ok(),
                        _ => None,
                    };
                    let mut sound = false;
                    if let (Some(value), Some(map)) = (value, self.world.as_mut()
                        .and_then(|world| world.serialization.as_mut()))
                    {
                        // Windows 1401b1350 (current) and 1401b11dc (base).
                        let current = name == b"OnSetCurrentWeather";
                        let previous = map.active_weather();
                        if current {
                            map.current_weather = value;
                        } else {
                            map.base_weather = value;
                        }
                        let active = map.active_weather();
                        let refreshed = previous == active
                            && current
                            && crate::weather::refreshes(active);
                        // 0 and 4 share one background when the base is ordinary.
                        let silent = !current
                            || map.base_weather == 0 && matches!((previous, active), (0, 4) | (4, 0));
                        if previous != active || refreshed {
                            self.scene_revision = self.scene_revision.wrapping_add(1);
                            sound = !silent;
                        }
                    }
                    if sound {
                        // A full queue only loses the effect, never the weather change.
                        let _ = self.queue_sound(b"audio/terraform.wav", self.clock);
                    }
                    return Ok(());
                }
                b"OnSendToServer" => self.activation_reply("redirect"),
                b"OnRequestWorldSelectMenu" => self.activation_reply("selector"),
                b"OnFailedToEnterWorld" => self.activation_reply("entry denied"),
                b"OnDialogRequest" => self.activation_reply("dialog"),
                b"OnConsoleMessage" | b"OnTextOverlay" => {
                    if let Some(Variant::String(text)) = &slots[1] {
                        self.activation_notice(text);
                    }
                }
                _ => {}
            }
        }
        if name == b"SetHasGrowID" || name == b"GrowIDChanged" {
            // Windows1401adbec /1401ade94, NetGame+0x1f4. Read all arguments
            // before changing state so malformed callbacks cannot partially commit.
            let enabled = match slots[1] {
                Some(Variant::Int(v)) => v != 0,
                Some(Variant::UInt(v)) => v != 0,
                _ => return Err("GrowID callback needs an integer flag".into()),
            };
            let update = if enabled {
                let Some(Variant::String(id)) = &slots[2] else {
                    return Err("GrowID callback needs an account name".into());
                };
                let id = String::from_utf8(id.clone()).map_err(|_| "invalid GrowID encoding")?;
                let password = if name == b"SetHasGrowID" {
                    match &slots[3] {
                        Some(Variant::String(password)) => Some(
                            String::from_utf8(password.clone())
                                .map_err(|_| "invalid password encoding")?,
                        ),
                        // Modern 5.62 authenticates through the identity provider;
                        // the game callback may confirm only the name and must not
                        // overwrite the issued session with a legacy password field.
                        None if self.profile.modern() => None,
                        _ => return Err("SetHasGrowID needs a password string".into()),
                    }
                } else {
                    None
                };
                Some((id, password))
            } else {
                None
            };
            self.has_grow_id = enabled;
            if let Some((id, password)) = update {
                self.confirmed_account = Some(id.clone());
                // A web sign-in learns its name here; transfers then send it.
                if let Some(session) = &mut self.options.auth_session {
                    session.account.adopt_name(&id);
                }
                // A following rename in the same network poll must not discard
                // the password supplied by SetHasGrowID just before it.
                let password = password.or_else(|| self.account_update.take().and_then(|(_, p)| p));
                self.account_update = Some((id, password));
            } else {
                self.confirmed_account = None;
            }
            self.grow_id_deadline = None;
            return Ok(());
        }
        if name == b"OnItemEffect" {
            return self.item_effect(&slots);
        }
        // The call itself stays stored.
        if name == b"OnParticleEffectV2"
            && self.state == State::WorldLoaded
            && let Some(Variant::Vec2(at)) = slots[2]
        {
            let float = |i: usize| if let Some(Variant::Float(v)) = slots[i] { v } else { 0. };
            let (kind, angle, loud) = (variant_u32(&slots[1]) as i32, float(3), float(4) != 0.);
            if kind > 0 {
                self.avatars.v2.add(crate::particle_v2::Emit { angle, sound: loud, ..crate::particle_v2::Emit::new(kind as u32, at) });
            }
        }
        if name == b"OnParticleEffect" {
            // Windows1401af6a4. Type1 uses slot4 as scale and chooses its own
            // random rotation; composite36 also chooses its own directions.
            let effect = match slots[1] {
                Some(Variant::Int(id)) => id,
                Some(Variant::UInt(id)) => id as i32,
                _ => return Err("particle effect needs an integer selector".into()),
            };
            let Some(Variant::Vec2(position)) = slots[2] else {
                return Err("particle effect needs a vec2 position".into());
            };
            let float = |slot: &Option<Variant>| match slot {
                Some(Variant::Float(value)) => Ok(*value),
                None => Ok(0.),
                _ => Err("particle effect scale needs a float"),
            };
            let (angle, scale) = (float(&slots[3])?, float(&slots[4])?);
            // The original ignores types past its last one, as `add` does.
            if effect < 0
                || position
                    .iter()
                    .any(|v| !v.is_finite() || v.abs() > 1_000_000.)
                || !angle.is_finite()
                || !scale.is_finite()
                // Type 0xa7/0xa8 carries a packed colour, 0x61 an item ID.
                || effect == 1 && scale.abs() > 1024.
            {
                return Err("invalid particle effect parameters".into());
            }
            if self.state == State::WorldLoaded
                && !self
                    .avatars
                    .effects
                    .emit_native_particle_scaled(effect, position, angle, scale)
            {
                self.interaction_hint = format!("Particle effect {effect} is not implemented yet.");
            }
            return Ok(());
        }
        if self.profile.modern() && self.social_callback(net_id, name, &slots)? {
            return Ok(());
        }
        if self.profile.modern() && self.trade_callback(name, &slots)? {
            return Ok(());
        }
        if self.modern_callback(net_id, &slots)? {
            return Ok(());
        }
        if name.as_slice() == b"OnRequestPlasmaGlobeHeartLocalHour" {
            // 5.43 NetAvatar::OnRequestPlasmaGlobeHeartLocalHour 140b7d390 (5.63 140510f20 ->
            // 14056aa30): reply with the local hour from GetDateAndTime.
            self.outgoing.push_back(wire::text_packet(
                2,
                &format!("action|PlasmaGlobeHeartLocalHour\nlocalHour|{}\n", local_hour()),
            ));
            return Ok(());
        }
        if name.as_slice() == b"BombDetonated" {
            // 5.43 NetAvatar::CheckBombDetonation 140b71850 (5.63 1405047d0), bound to the
            // "BombDetonated" callback name (the binding itself is not in the analysed code; the
            // name sits with the NetAvatar callbacks and nothing else calls the handler). Only
            // the local avatar reacts: within one tile of the bomb (x, y in slots 1-2, as ints)
            // OnTouchedDeadly runs for the tile underfoot, and explode.wav plays at an in-world
            // bomb tile.
            let Some(player) = self.avatars.actors.get_mut(&net_id) else { return Ok(()) };
            if !player.local {
                return Ok(());
            }
            let (bx, by) = (variant_u32(&slots[1]) as i32, variant_u32(&slots[2]) as i32);
            let Some(world) = &self.world else { return Ok(()) };
            if let Some(index) = crate::hazards::center_tile(world, player.position, player.size) {
                let (tx, ty) = ((index % world.width as usize) as i32, (index / world.width as usize) as i32);
                if (bx - tx).abs() < 2 && (by - ty).abs() < 2 {
                    player.touched_deadly([tx, ty]);
                }
            }
            if bx >= 0 && by >= 0 && (bx as u32) < world.width && (by as u32) < world.height {
                let at = [bx as f32 * 32. + 16., by as f32 * 32. + 16.];
                queue_at(&mut self.positioned_sounds, "audio/explode.wav", at);
            }
            return Ok(());
        }
        if name.as_slice() == b"OnAvatarBePaintBalled" {
            // 5.43 NetAvatar::OnAvatarBePaintBalled 140b78e90 (5.63 14050c4c0): the shooter
            // (slot 2) must exist. The skin takes GetPaintballColor(item) for 60 s, the thwoop
            // shares the avatar audio gate, and a Paintball Marker shooter (punch type 115)
            // swings at the target (PaintBallMarkerFakePunch 140a4f520).
            let shooter = variant_u32(&slots[2]) as i32;
            if !self.avatars.actors.contains_key(&shooter) {
                return Ok(());
            }
            let Some(player) = self.avatars.actors.get_mut(&net_id) else { return Ok(()) };
            let now = player.pose.clock;
            player.extra.painted_color = crate::avatar::paintball_color(variant_u32(&slots[1]));
            player.extra.paint_removal = now + 60_000;
            if player.can_play_audio_again(now) {
                player.sound("audio/thwoop.wav");
            }
            let target = player.center_point();
            let shooter = self.avatars.actors.get_mut(&shooter).unwrap();
            if shooter.extra.punch_type == 115 {
                shooter.pose.interact(target, false);
            }
            let ball = crate::hand_emitters::paintball(shooter.center_point(), target, variant_u32(&slots[1]));
            self.avatars.v2.add(ball);
            return Ok(());
        }
        if self.profile.modern() {
            let proto = self.server.settings.as_ref().map_or(15, |s| s.proto);
            let now = self.avatars.visual_time;
            let touch = cfg!(any(target_os = "ios", target_os = "android"));
            let called = String::from_utf8_lossy(&name).into_owned();
            match self.login_prompts.receive(&name, &slots[1..], super::fetch_picture) {
                Ok(Some(text)) => {
                    let dialog = Variant::String(b"OnDialogRequest".to_vec());
                    return self.callback_for(-1, [Some(dialog), Some(Variant::String(text))]);
                }
                Ok(None) => {}
                Err(e) => self.interaction_hint = e,
            }
            let user = self.avatars.local().and_then(|p| p.user_id);
            if let Err(e) =
                self.auction_page.receive(&called, &slots[1..], self.clock, self.world.as_ref(), user)
            {
                self.log.event(format_args!("auction call ignored: {e}"));
            }
            if crate::guide_popups::GuidePopups::CALLS.contains(&called.as_str()) {
                match self.guide.receive(&called, &slots[1..], self.dialog.is_some()) {
                    Ok(todo) => {
                        self.guide_do(todo);
                    }
                    Err(e) => self.log.event(format_args!("guide call ignored: {e}")),
                }
            }
            if let Err(e) = self.storage.receive(&called, &slots[1..]) {
                self.log.event(format_args!("bank call ignored: {e}"));
            }
            if called == "OnEmoticonDataChanged"
                && let Some(Variant::String(table)) = &slots[2]
            {
                self.emoticons.set(&String::from_utf8_lossy(table));
            }
            // What a tile's figure says shows its emoticons too (5.43 `SetNPCMessage`).
            let mut spoken = slots[1..].to_vec();
            if called.contains("NPCMessage") {
                for slot in spoken.iter_mut().flatten() {
                    if let Variant::String(text) = slot {
                        *text = self.emoticons.convert(&String::from_utf8_lossy(text)).into_bytes();
                    }
                }
            }
            if let Some(line) = self.avatars.messages.receive(&called, &spoken, now, proto, touch) {
                self.push_console_line(line);
            }
        }
        if self.profile.modern() && self.server_call(net_id, &slots)? {
            return Ok(());
        }
        if net_id != -1 {
            if let Some(player) = self.avatars.actors.get_mut(&net_id) {
                match name.as_slice() {
                    // 5.63 NetAvatar::OnDataConfig 14050d630: variant 0 = mod, 1 = supermod.
                    b"OnDataConfig" => {
                        player.extra.is_mod = variant_u32(&slots[1]) != 0;
                        player.extra.is_super_mod = variant_u32(&slots[2]) != 0;
                        if player.local {
                            self.touch.supermod = player.extra.is_super_mod;
                        }
                    }
                    b"OnNameChanged" => {
                        let Some(Variant::String(name)) = &slots[1] else {
                            return Err("OnNameChanged needs a string".into());
                        };
                        // Windows 14024c878 -> 1401b59a8 copies the avatar name.
                        player.name = String::from_utf8_lossy(name).into_owned();
                        // 5.43 OnNameChanged 140b7ba40: the legend suffix shows "lg"; losing it
                        // turns a shown "lg" back to "us" (both through SetCountry).
                        if player.name.len() >= 14 && player.name.ends_with(" of Legend``") {
                            player.set_country(b"lg");
                        } else if player.country.as_deref() == Some("lg") {
                            player.set_country(b"us");
                        }
                        let title = match &slots[2] {
                            Some(Variant::String(text)) => text.as_slice(),
                            _ => &[],
                        };
                        let proto = self.server.settings.as_ref().map_or(15, |s| s.proto);
                        self.avatars.titles.set(net_id, title, proto, self.items.as_deref());
                    }
                    b"OnInvis" => {
                        let value = match slots[1] {
                            Some(Variant::UInt(v)) => v != 0,
                            Some(Variant::Int(v)) => v != 0,
                            _ => return Err("OnInvis needs an integer".into()),
                        };
                        // Windows 140251398 writes avatar+0x220.
                        player.invisible = value;
                    }
                    b"OnSetPos" => {
                        let Some(Variant::Vec2(pos)) = slots[1] else {
                            return Err("OnSetPos needs vec2".into());
                        };
                        if self.profile.modern() && player.dead && player.freeze_state == 2 {
                            player.set_freeze_state(0);
                        }
                        let from = player.position;
                        player.correct_for_profile(pos, self.profile)?;
                        if player.local {
                            if self.corrections.len() >= 256 {
                                self.corrections.pop_front();
                            }
                            self.corrections.push_back(super::diagnostics::Correction { at: self.clock, from, to: pos });
                            self.arrived_at(pos);
                        }
                    }
                    b"OnSetFreezeState" => {
                        // 5.43 OnSetFreezeState 140b7e010 stores any value; only 0 and 2 act.
                        let value = match slots[1] {
                            Some(Variant::Int(v)) if (0..=255).contains(&v) => v as u8,
                            Some(Variant::UInt(v)) if v <= 255 => v as u8,
                            _ => return Err("invalid freeze state".into()),
                        };
                        player.set_freeze_state(value);
                        if player.local && value == 0 {
                            self.doors.using.end(self.clock);
                        }
                    }
                    b"OnKilled" => {
                        if player.local && let Some(world) = &mut self.world {
                            world.adventure.died();
                        }
                        player.killed()
                    }
                    // 5.43 OnRaceStart 140b7d290 stores the app time, OnRaceEnd 140b7d280 zero.
                    b"OnRaceStart" => player.race_start = Some(self.avatars.visual_time),
                    b"OnRaceEnd" => player.race_start = None,
                    // 5.43 OnSuperSupportState 140b7ea60: state bit 0x1000000.
                    b"OnSuperSupportState" => {
                        if variant_u32(&slots[1]) != 0 {
                            player.state[0] |= 0x1000000;
                        } else {
                            player.state[0] &= !0x1000000;
                        }
                    }
                    b"OnWepSfx" => {
                        for i in 0..3 {
                            player.extra.weapon_sfx[i] = match &slots[i + 1] {
                                Some(Variant::String(s)) => String::from_utf8_lossy(s).into_owned(),
                                _ => String::new(),
                            };
                        }
                    }
                    b"OnChangeDeathAnim" => player.extra.death_anim = variant_u32(&slots[1]),
                    b"OnChangeRespawnAnim" => player.extra.respawn_anim = variant_u32(&slots[1]),
                    // 5.43 UpdateOwnedDeathAnim 140b91640 / UpdateOwnedRespawnAnim 140b91800:
                    // keep the owned mask; a chosen animation whose bit (id - 1, as a byte, & 31)
                    // is not owned falls back to none (0).
                    b"UpdateOwnedDeathAnim" | b"UpdateOwnedRespawnAnim" => {
                        let mask = variant_u32(&slots[1]) as i32;
                        let respawn = name.as_slice() == b"UpdateOwnedRespawnAnim";
                        player.extra.owned_anims[respawn as usize] = mask;
                        let anim = if respawn { &mut player.extra.respawn_anim } else { &mut player.extra.death_anim };
                        let bit = (*anim as u8).wrapping_sub(1) as u32 & 31;
                        if (mask >> bit) & 1 == 0 {
                            *anim = 0;
                        }
                    }
                    b"OnDisguiseChanged" => {
                        player.extra.disguise = variant_u32(&slots[1]);
                        self.scene_revision = self.scene_revision.wrapping_add(1);
                    }
                    b"OnSetSpikeCheck" => player.extra.spike_check = variant_u32(&slots[1]) as i32,
                    b"OnChallengeFlags" => {
                        player.extra.challenge_flags =
                            [variant_u32(&slots[1]) as i32, variant_u32(&slots[2]) as i32];
                    }
                    b"OnCountdownStart" => {
                        let seconds = variant_u32(&slots[1]) as f32;
                        let score = match slots[2] {
                            Some(Variant::Float(v)) => v as i32,
                            _ => variant_u32(&slots[2]) as i32,
                        };
                        player.extra.countdown = (seconds, score);
                    }
                    b"OnCountdownEnd" => {
                        player.extra.countdown.0 = 0.;
                        player.extra.challenge_flags = [0; 2];
                    }
                    b"OnChangePureBeingMode" => player.extra.pure_being = variant_u32(&slots[1]) as u8,
                    b"OnHitVFX" => {
                        let by = variant_u32(&slots[1]) as i32;
                        let item = self.items.as_ref().and_then(|db| db.records.get(usize::try_from(by).ok()?));
                        let other = item.map_or(0, |item| item.modern_fields().other_player_hit_particle);
                        player.extra.hit_effect_item = by;
                        player.extra.hit_mark = crate::hit_marks::HitMark::new(by, other);
                    }
                    // The paint animation of items with a render file is not drawn; the sound
                    // gate is native.
                    b"OnPaintTile" | b"OnTileBePaintballed" => {
                        let slot = if name.as_slice() == b"OnPaintTile" { 3 } else { 2 };
                        let index = variant_u32(&slots[slot]) as usize;
                        let on_map = self.world.as_ref().is_some_and(|w| index < w.tiles.len());
                        let now = player.pose.clock;
                        if on_map && player.can_play_audio_again(now) {
                            player.sound("audio/thwoop.wav");
                        }
                        if on_map && slot == 2 {
                            let width = self.world.as_ref().map_or(0, |w| w.width as usize);
                            crate::weapon_feedback::paint_punch(player, index, width);
                            if width > 0 {
                                let tile = [index % width, index / width].map(|v| v as f32 * 32. + 16.);
                                let item = variant_u32(&slots[1]);
                                let ball = crate::hand_emitters::paintball(player.center_point(), tile, item);
                                player.v2.emit(ball);
                            }
                        }
                    }
                    b"OnSetClothing" => {
                        let mut clothing = [0; 9];
                        for i in 0..3 {
                            let Some(Variant::Vec3(ids)) = slots[i + 1] else {
                                return Err("clothing needs three vec3 slots".into());
                            };
                            for j in 0..3 {
                                if !ids[j].is_finite()
                                    || ids[j].fract() != 0.
                                    || ids[j] < 0.
                                    || ids[j] > u16::MAX as f32
                                {
                                    return Err("invalid clothing ID".into());
                                }
                                clothing[i * 3 + j] = ids[j] as u16;
                            }
                        }
                        match slots[4] {
                            Some(Variant::UInt(color)) => player.skin = color,
                            Some(Variant::Int(color)) if self.profile.modern() => {
                                player.skin = color as u32
                            }
                            _ => {}
                        }
                        if let Some(Variant::Vec3(v)) = slots[5]
                            && crate::avatar_details::clothes_sound(v)
                        {
                            player.sound(crate::avatar_details::CLOTHES_SOUND);
                        }
                        // The tenth item, an aura, comes in a vector of its own.
                        let other = match slots[5] {
                            Some(Variant::Vec3([id, ..])) if (0. ..=f32::from(u16::MAX)).contains(&id) => id as u16,
                            _ => 0,
                        };
                        if player.custom.other != other {
                            player.custom.other = other;
                            self.scene_revision = self.scene_revision.wrapping_add(1);
                        }
                        player.clothing_received = true;
                        if self.profile.modern()
                            && player.local
                            && let Some(items) = &self.items
                        {
                            self.inventory.sync_clothing(&clothing, items);
                        }
                        if player.clothing != clothing {
                            player.clothing = clothing;
                            player.styles.clothing_changed();
                            self.scene_revision = self.scene_revision.wrapping_add(1);
                        }
                    }
                    _ => {}
                }
            }
            return Ok(());
        }
        if name == ACCEPT && self.state == State::AwaitAcceptance {
            // Explicit private feature negotiation. PAW feature 10 is not a protocol number.
            self.trade_prices = matches!(&slots[5], Some(Variant::String(settings))
                if settings.split(|&b| b == b'|').any(|field| field == b"trade_price=1"));
            self.server_message = None;
            let Some(Variant::UInt(hash)) = slots[1] else {
                return Err("acceptance item hash must be uint32 in slot one".into());
            };
            if self.profile.modern() {
                self.logged_on = true;
                // Slots 5 and 6 (settings string, player-tribute hash).
                self.accept_server_settings(&slots);
                // 5.63 `ConnectOnLogonAccepted` (0x140b04aa0): `cmp logonMode,1; jle`
                // selects the item/media check; logonMode > 1 sends the long enter_game
                // at once. `OnInitialLogonAccepted` then sends packet 24.
                // This client needs a parsed item database for maps, so without one it
                // still runs the item check (native always has items.dat on disk).
                if self.logon_mode > 1 && self.items.is_some() {
                    self.state = State::AwaitWorldSelect;
                    self.outgoing.push_back(wire::text_packet(2, LONG_ENTER_GAME));
                    self.send_app_check(&slots);
                    self.deadline = Some(self.clock + Duration::from_secs(10));
                    return Ok(());
                }
                // The item/media branch defers enter_game, so packet 24 leaves first
                // (5.59 capture: TX 24 seq 16, then enter_game seq 17).
                self.send_app_check(&slots);
            }
            if self.profile.modern()
                && self.items.is_some()
                && self.modern_item_hash == hash
                && self.modern_media_hash == Some(hash)
            {
                self.state = State::CheckingMedia;
                self.check_player_tribute();
                self.media_ready(self.clock)?;
                return Ok(());
            }
            if let (Some(Variant::String(host)), Some(Variant::String(prefix))) =
                (&slots[2], &slots[3])
            {
                self.cdn = Some((
                    String::from_utf8(host.clone()).map_err(|_| "CDN host is not UTF-8")?,
                    String::from_utf8(prefix.clone()).map_err(|_| "CDN prefix is not UTF-8")?,
                ));
            }
            if let Some(bytes) = self.cache.take().filter(|bytes| items::hash(bytes) == hash)
                .or_else(||self.updater.as_ref().and_then(|cfg| super::media_job::catalog(cfg,hash))) {
                self.install_items(bytes.into(), hash, ItemSource::Cached)?;
            } else {
                self.state = State::AwaitItems { hash };
                self.outgoing
                    .push_back(wire::text_packet(2, "action|refresh_item_data\n"));
                // Transfer deadline is a rewrite policy; measured from the most recent poll/tick.
                self.deadline = Some(self.clock + Duration::from_secs(30));
            }
            if self.profile.modern() {
                self.check_player_tribute();
            }
        } else if name == b"OnRequestWorldSelectMenu"
            && matches!(
                self.state,
                State::AwaitWorldSelect
                    | State::JoiningWorld
                    | State::WorldLoaded
                    | State::WorldSelectReady
            )
        {
            let Some(Variant::String(payload)) = &slots[1] else {
                return Err("world-select callback needs a string in slot one".into());
            };
            // A new host may return its selector instead of the requested map.
            // Consume the explicit destination once, never during a fresh login.
            let resume = self.profile.modern() && self.state == State::AwaitWorldSelect
                && self.world_requested && !self.selector_exit_sent;
            let destination = self.pending_destination.take();
            self.world_select = Some(payload.clone());
            self.validation = None;
            self.dialog = None;
            self.menu_revision = self.menu_revision.wrapping_add(1);
            self.world = None;
        self.auction = None;
            self.spawn_position = None;
            self.trade = None;
            self.doors = Default::default();
            self.social = Default::default();
            self.avatars = crate::avatar::Players::default();
            self.parameter_blocks.clear();
            if !self.profile.modern() {
                self.inventory = crate::inventory::Inventory::default();
            }
            self.pickup_pending.clear();
            self.next_edit = Duration::ZERO;
            self.next_consumable = Duration::ZERO;
            self.next_create = Duration::ZERO;
            self.interaction_hint.clear();
            self.pending.clear(); // Do not apply delayed actor callbacks to a later world.
            self.validation_pending = None;
            self.world_requested = false;
            self.selector_exit_sent = false;
            self.state = State::WorldSelectReady;
            self.deadline = None;
            if resume && let Some(name) = destination {
                self.log.event(format_args!("resuming explicit world join after transfer selector"));
                self.join_world(&name)?;
                self.pending_destination = None;
            }
        } else if name == b"OnFailedToEnterWorld"
            && (self.state == State::JoiningWorld
                || (self.profile.modern() && self.state == State::AwaitWorldSelect))
        {
            self.pending_destination = None;
            self.world_requested = false;
            self.selector_exit_sent = false;
            self.state = State::WorldSelectReady;
            self.validation_pending = None;
            if self.world_select.is_none() {
                self.world_select = Some(b"add_filter|\n".to_vec());
            }
            self.deadline = None;
        } else if name == b"OnDialogRequest" || name == b"OnCardBattleDialogRequest" {
            let card = name == b"OnCardBattleDialogRequest";
            self.card_countdown = None;
            self.grow_id_deadline = None;
            let Some(Variant::String(payload)) = &slots[1] else {
                return Err("OnDialogRequest needs a string in slot one".into());
            };
            self.dialog = None;
            self.dialog_revision = self.dialog_revision.wrapping_add(1);
            // Item names for label-button and searchable lists come from the catalog.
            let items = self.items.as_ref();
            let item_name = |id: u16| {
                items
                    .and_then(|db| db.records.get(id as usize))
                    .filter(|item| !item.name.is_empty())
                    .map(|item| String::from_utf8_lossy(&item.name).into_owned())
            };
            let parse = |b: &[u8]| crate::dialog::Dialog::parse_with_items(b, self.profile, &item_name);
            let parsed = if card {
                crate::card_battle::Countdown::open(payload, self.clock, parse)
            } else {
                parse(payload).map(|dialog| (dialog, None))
            };
            match parsed {
                Ok((mut dialog, countdown)) => {
                    dialog.show_emoticons(&self.emoticons);
                    self.dialog = Some(dialog);
                    self.card_countdown = countdown;
                    self.dialog_state(2);
                }
                Err(error) => {
                    self.interaction_hint = format!("Dialog not implemented: {error}");
                    self.console.push_back(self.interaction_hint.clone());
                    if self.console.len() > CONSOLE_HISTORY_LIMIT {
                        self.console.pop_front();
                    }
                }
            }
        } else if name == b"OnConsoleMessage" {
            if let Some(Variant::String(message)) = &slots[1] {
                let message = if self.profile.modern() {
                    if let Some(world) = &mut self.world {
                        if let Some(info) = &mut world.serialization {
                            if let Some(flags) = social::entry_flags(message, &world.name) {
                                info.modifiers = flags;
                            }
                        }
                    }
                    social::chat_text(message)
                } else {
                    message.as_slice()
                };
                let line = String::from_utf8_lossy(&message[..message.len().min(512)]).into_owned();
                self.login_notice(&line);
                self.push_console_line(line);
            }
        } else if name == b"OnSpawn" && self.state == State::WorldLoaded {
            let Some(Variant::String(data)) = &slots[1] else {
                return Err("OnSpawn needs a string".into());
            };
            let previous_local = self.avatars.local_id;
            // All 38 remote spawns in pid1240 omit type. Only local has a marker.
            let remote;
            let data = if self.profile.modern() && wire::field(data, b"type").is_none() {
                remote = [data.as_slice(), b"\ntype|remote\n"].concat();
                &remote
            } else {
                data
            };
            let id = self.avatars.spawn(data)?;
            let proto = self.server.settings.as_ref().map_or(15, |s| s.proto);
            let title = wire::field(data, b"titleIcon").unwrap_or_default();
            self.avatars.titles.set(id, title, proto, self.items.as_deref());
            // Replacement spawns must not inherit callbacks queued for an old actor.
            self.pending.retain(|(_, target, _)| {
                *target != id
                    && !(previous_local != self.avatars.local_id && Some(*target) == previous_local)
            });
            self.spawn_position = self.avatars.local().map(|p| p.position);
            if self.avatars.local_id == Some(id) {
                self.touch.local_spawn(data);
            }
            if self.profile.modern() && self.avatars.local_id == Some(id) {
                if std::mem::take(&mut self.doors.awaiting_transfer_spawn) {
                    // Landing on a portal must not immediately send us back.
                    if let Some(pos) = self.spawn_position {
                        self.arrived_at(pos);
                    }
                }
                if let Some(color) = self.options.skin_color.take() {
                    self.set_skin(color)?;
                }
            }
        } else if name == b"OnRemove" && self.state == State::WorldLoaded {
            let Some(Variant::String(data)) = &slots[1] else {
                return Err("OnRemove needs a string".into());
            };
            let id = wire::field(data, b"netID").ok_or("remove missing netID")?;
            let id = std::str::from_utf8(id)
                .map_err(|_| "invalid remove ID")?
                .parse()
                .map_err(|_| "invalid remove ID")?;
            self.avatars.remove(id);
            self.social.details.remove(&id);
            self.talk_bubbles.retain(|b| b.actor != id);
            self.parameter_blocks.remove(&id);
            self.pending.retain(|(_, target, _)| *target != id);
            self.spawn_position = self.avatars.local().map(|p| p.position);
        } else if name == b"FTUESetInventoryUIHeightPercent" {
            self.touch.inventory_percent = Some(match slots[1] {
                Some(Variant::Float(v)) => v,
                _ => 0.,
            });
        } else if name == b"OnFTUEWorldSwitchSetActive" {
            // 5.63 14055a130 (registered at 1405557f4): GameLogic +0x3d4 = variant 0 != 0.
            self.touch.ftue_switch = match slots[1] {
                Some(Variant::UInt(v)) => v != 0,
                Some(Variant::Int(v)) => v != 0,
                _ => false,
            };
        } else if name == b"OnZoomCamera"
            && (self.state == State::WorldLoaded || self.profile.modern())
        {
            if let Some(Variant::Float(scale)) = slots[1] {
                if !scale.is_finite() || scale <= 0. {
                    return Err("invalid zoom scale".into());
                }
                // Native sentinel chooses device-dependent best zoom; current logical viewport default.
                self.avatars.zoom = if scale == 10000. {
                    2.
                } else {
                    scale.clamp(0.01, 64.)
                };
            }
        } else if name == b"OnSendToServer" {
            self.fail("server redirect requires an unimplemented transfer flow");
        }
        Ok(())
    }
    pub fn close_dialog(&mut self, submit: bool) {
        if let Some(crate::auction::Window::Setup(setup)) = self.auction.as_mut().filter(|w| w.picking()) {
            setup.picking = false;
            self.dialog_revision = self.dialog_revision.wrapping_add(1);
            return;
        }
        if submit && let Some(dialog) = &self.dialog {
            if !self.login_prompts.may_answer(&dialog.name) {
                return;
            }
            self.login_prompts.answered(&dialog.name);
        }
        // Confirmation-picker popup: Yes! (submit) / No! both submit the dialog.
        if let Some(reply) = self.dialog.as_mut().and_then(|d| d.confirm_response(submit)) {
            self.dialog_state(0);
            self.outgoing.push_back(wire::text_packet(2, &reply));
            self.dialog = None;
            self.dialog_revision = self.dialog_revision.wrapping_add(1);
            return;
        }
        if self.dialog.as_mut().is_some_and(|d| d.back_from_picker()) {
            self.dialog_revision = self.dialog_revision.wrapping_add(1);
            return;
        }
        if let Some(dialog) = self.dialog.take() {
            if matches!(dialog.name.as_str(), "door_edit" | "portal_edit") {
                let destination = dialog
                    .inputs
                    .iter()
                    .find(|v| matches!(v.name.as_str(), "door_target" | "destination" | "target"));
                self.log.event(format_args!(
                    "door dialog submit={submit} destination_set={} has_separator={}",
                    destination.is_some_and(|i| !i.value.is_empty()),
                    destination.is_some_and(|i| i.value.contains(':'))
                ));
            }
            if self.profile.modern() && dialog.name == "seed_diary_tutorial" {
                if submit {
                    self.outgoing
                        .push_back(wire::text_packet(2, "action|complete_seeddiary_tutorial\n"));
                }
                return;
            }
            if self.profile.modern() && dialog.name == "trade_confirm" {
                self.dialog_state(0);
                self.outgoing.push_back(wire::text_packet(
                    2,
                    "action|dialog_return\ndialog_name|trade_confirm\nbuttonClicked|back\n\n",
                ));
                return;
            }
            if dialog.store {
                let details = dialog.shop.as_ref().map(|shop| shop.details.clone()).unwrap_or_default();
                if let Some(text) = details.back_packet() {
                    // The shop stays open until the server sends the other page.
                    self.outgoing.push_back(wire::text_packet(2, &text));
                    self.dialog = Some(dialog);
                    return;
                }
                self.outgoing.push_back(wire::text_packet(2, &details.close_packet()));
                self.dialog_state(0);
                return;
            }
            self.dialog_state(0);
            if submit && !dialog.ok.is_empty() {
                self.outgoing
                    .push_back(wire::text_packet(2, &dialog.response()));
            } else if let Some(response) = dialog.cancel_response() {
                self.outgoing.push_back(wire::text_packet(2, &response));
            }
        }
    }
    pub fn picking_item(&self) -> bool {
        self.dialog.as_ref().is_some_and(|d| d.picking_item())
            || self.auction.as_ref().is_some_and(|window| window.picking())
    }
    pub fn dialog_open(&self) -> bool {
        self.dialog.is_some() || self.auction.is_some() || self.auction_page.open() || self.login_prompts.open()
            || self.storage.is_open()
            || self.guide.is_open()
    }
    /// The player's own mouse, for the windows only they may answer.
    pub fn login_pointer(&mut self, pointer: Option<&crate::login_prompts::PlayerPointer>) {
        use crate::login_prompts::{Release, TOO_LATE};
        let Some(pointer) = pointer else { return self.login_prompts.let_go() };
        let connected = !matches!(self.state, State::Failed(_) | State::Disconnected);
        match self.login_prompts.pointer(pointer, connected) {
            Some(Release::Send(text)) => self.outgoing.push_back(wire::text_packet(2, &text)),
            Some(Release::TooLate) => self.interaction_hint = TOO_LATE.into(),
            None => {}
        }
    }
    /// After OK in Personal Settings.
    pub fn send_personal_settings(&mut self, save: &crate::save::Save) {
        for text in crate::dialog_choices::personal_settings(save) {
            self.outgoing.push_back(wire::text_packet(2, &text));
        }
    }
    /// Carries out what the guide windows ask for. Returns a website to offer.
    pub fn guide_do(&mut self, todo: Vec<crate::guide_popups::Do>) -> Option<String> {
        use crate::guide_popups::Do;
        let mut link = None;
        for one in todo {
            let done = match one {
                Do::Send(text) => {
                    self.outgoing.push_back(wire::text_packet(2, &text));
                    Ok(())
                }
                Do::Join(name) => self.join_world(&name).map(|_| ()),
                Do::Link(url) => {
                    link = Some(url);
                    Ok(())
                }
                Do::Dialog(text) => {
                    let name = Variant::String(b"OnDialogRequest".to_vec());
                    self.callback_for(-1, [Some(name), Some(Variant::String(text.into_bytes()))])
                }
                Do::Sound(file) => self.queue_sound(file.as_bytes(), self.clock),
            };
            if let Err(e) = done {
                self.interaction_hint = e;
            }
        }
        self.scene_revision = self.scene_revision.wrapping_add(1);
        link
    }
    /// The server's camera lock, every frame.
    pub fn follow_guide_camera(&mut self) {
        self.avatars.locked_focus = self.guide.camera.focus();
        if let Some(zoom) = self.guide.camera.zoom(self.best_zoom()) {
            self.avatars.zoom = zoom;
        }
    }
    pub fn offers_security(&self) -> bool {
        let proto = self.server.settings.as_ref().map_or(15, |s| s.proto);
        self.guide.offers_security(self.has_grow_id, proto as u32)
    }
    /// Something the player did in the World Lock Bank.
    pub fn storage_event(
        &mut self,
        event: impl FnOnce(
            &mut crate::world_lock_storage::WorldLockStorage,
            &crate::world_lock_storage::Owner,
        ) -> Vec<crate::auction_page::Do>,
    ) {
        let Some(items) = self.items.as_deref() else { return self.storage.close() };
        let owner = crate::world_lock_storage::Owner {
            inventory: &self.inventory,
            items,
            world: self.world.as_ref(),
            net_id: self.avatars.local().map(|p| p.net_id),
        };
        let todo = event(&mut self.storage, &owner);
        self.storage_do(todo);
    }
    pub(super) fn storage_do(&mut self, todo: impl IntoIterator<Item = crate::auction_page::Do>) {
        use crate::auction_page::Do;
        for one in todo {
            match one {
                Do::Send(text) => self.outgoing.push_back(wire::text_packet(2, &text)),
                Do::Join(name) => {
                    if let Err(e) = self.join_world(&name) {
                        self.interaction_hint = e;
                    }
                }
            }
        }
        self.scene_revision = self.scene_revision.wrapping_add(1);
    }
    /// A click in the auction search or on the auction buttons.
    pub fn auction_page_click(&mut self, click: crate::auction_page::Click) {
        use crate::auction_page::Do;
        match self.auction_page.click(click, self.clock, self.world.as_ref()) {
            Some(Do::Send(text)) => self.outgoing.push_back(wire::text_packet(2, &text)),
            Some(Do::Join(name)) => {
                if let Err(e) = self.join_world(&name) {
                    self.interaction_hint = e;
                }
            }
            None => {}
        }
        self.dialog_revision = self.dialog_revision.wrapping_add(1);
    }
    /// A click in the auction block's window. The price field's keyboard belongs to the caller.
    pub fn auction_click(&mut self, click: crate::auction_view::Click) {
        use crate::{auction::Window, auction_view::Click};
        let Some(window) = &mut self.auction else { return };
        let mut close = false;
        let text = match (click, window) {
            (Click::Close, window) => {
                close = true;
                window.close(self.world.as_ref())
            }
            (Click::Start, Window::Setup(setup)) => {
                let text = self.world.as_ref().and_then(|world| setup.start(world));
                close = text.is_some();
                text
            }
            (Click::Hours(hours), Window::Setup(setup)) if setup.enabled => {
                setup.hours = hours;
                None
            }
            (Click::PickItem, Window::Setup(setup)) if setup.enabled => {
                setup.picking = true;
                None
            }
            (Click::Bid(amount), Window::Bid(bid)) => bid.place(amount, self.clock),
            _ => None,
        };
        if let Some(text) = text {
            self.outgoing.push_back(wire::text_packet(2, &text));
        }
        if close {
            self.auction = None;
        }
        self.dialog_revision = self.dialog_revision.wrapping_add(1);
    }

    // InventoryComponent::SetChosenItemID routes OnItemClicked to the picker.
    pub fn pick_inventory_item(&mut self, id: u16) -> bool {
        let Some(item) = self.items.as_ref().and_then(|db| db.records.get(id as usize)) else {
            return false;
        };
        let owned = self.inventory.quantity(id);
        if let (Some(crate::auction::Window::Setup(setup)), Some(items)) = (&mut self.auction, &self.items)
            && setup.picking
        {
            let linked = self.avatars.local().is_some_and(|p| p.extra.links.iter().any(|l| l.0 == id));
            setup.picked(id, owned.into(), linked, items);
            self.dialog_revision = self.dialog_revision.wrapping_add(1);
            return true;
        }
        if matches!(item.action, 0 | 1) || owned == 0 {
            return false;
        }
        if !self.picking_item() {
            return false;
        }
        let Some(reply) = self.dialog.as_mut().and_then(|d| d.pick_item(id)) else {
            // A confirmation picker now shows its Yes!/No! popup.
            self.dialog_revision = self.dialog_revision.wrapping_add(1);
            return true;
        };
        self.dialog_state(0);
        self.outgoing.push_back(wire::text_packet(2, &reply));
        self.dialog = None;
        self.dialog_revision = self.dialog_revision.wrapping_add(1);
        true
    }

    /// Rating icon click: local selection only, no revision bump (the view keeps its
    /// scroll position). Returns true when the record was a rating icon.
    pub fn select_dialog_rating(&mut self, record: usize) -> bool {
        self.dialog.as_mut().is_some_and(|d| d.select_rating(record))
    }

    /// Dialog link routes of the 5.63 GenericDialog OnSelect (`url` variable set by
    /// add_url_button/add_image_button, `urlPrompt` = target): 140744b57 OPENWORLD joins the
    /// world, 140744bd6 OPENSTORE sends storenavigate, 140744dee OPENSURVEY sends
    /// `action|survey`, 140744ea0 OPENCOMMUNITY sends communitytabs; each then kills the dialog
    /// (140746e50). Returns Ok(false) for other commands (URL prompts and the rest).
    pub fn open_dialog_link(&mut self, command: &str, target: &str) -> Result<bool, String> {
        let packet = match command {
            "OPENWORLD" => None,
            "OPENSTORE" | "OPENCOMMUNITY" | "OPENSURVEY" => {
                Some(crate::dialog::link_packet(command, target))
            }
            _ => return Ok(false),
        };
        if self.dialog.is_none() {
            return Ok(false);
        }
        self.dialog_state(0);
        self.dialog = None;
        self.dialog_revision = self.dialog_revision.wrapping_add(1);
        match packet {
            Some(Some(text)) => self.outgoing.push_back(wire::text_packet(2, &text)),
            Some(None) => {}
            None => {
                // 5.63 140744b77 logs "Opening world %s", then RequestJoinWorld(urlPrompt).
                self.log.event(format_args!("dialog link opening world"));
                self.join_world(target)?;
            }
        }
        Ok(true)
    }

    /// The buttons of the Daily Reward screen, whose names mean the same in every dialog.
    fn dialog_click(&mut self, record: usize) -> crate::daily_reward::Click {
        let Some(dialog) = &mut self.dialog else { return crate::daily_reward::Click::Ordinary };
        let mut daily = dialog.daily.take();
        let click = daily.as_deref_mut().unwrap_or(&mut Default::default()).click(dialog, record);
        dialog.daily = daily;
        click
    }
    /// Whether the Daily Reward screen answers this button, before any link it carries.
    pub fn is_daily_button(&self, record: usize) -> bool {
        self.dialog.as_ref().is_some_and(|dialog| {
            let mut daily = dialog.daily.as_deref().cloned().unwrap_or_default();
            daily.click(dialog, record) != crate::daily_reward::Click::Ordinary
        })
    }
    pub fn click_dialog_button(&mut self, record: usize) -> bool {
        if self.dialog.as_ref().is_some_and(|d| !self.login_prompts.may_answer(&d.name)) {
            return false;
        }
        match self.dialog_click(record) {
            crate::daily_reward::Click::Ordinary => {}
            crate::daily_reward::Click::Nothing => return true,
            crate::daily_reward::Click::Send(text) => {
                self.dialog_state(0);
                self.outgoing.push_back(wire::text_packet(2, text));
                self.dialog = None;
                self.dialog_revision = self.dialog_revision.wrapping_add(1);
                return true;
            }
        }
        if self.select_dialog_rating(record) {
            return true;
        }
        if self.dialog.as_mut().is_some_and(|d| d.open_picker(record))
        {
            self.dialog_revision = self.dialog_revision.wrapping_add(1);
            return true;
        }
        let Some(response) = self
            .dialog
            .as_ref()
            .and_then(|dialog| dialog.button_response(record))
        else {
            return false;
        };
        self.dialog_state(0);
        self.outgoing.push_back(wire::text_packet(2, &response));
        self.dialog = None;
        true
    }
    pub fn take_tile_sounds(&mut self) -> Vec<crate::hazards::TileSound> {
        self.tile_sounds.drain(..).collect()
    }
    pub fn take_positioned_sounds(&mut self) -> Vec<crate::sound::PositionedSound> {
        self.positioned_sounds.drain(..).collect()
    }
    /// The particles and sound of a block that a player hit or broke.
    fn hit_effects(&mut self, net_id: i32, struck: &crate::weapon_feedback::Struck, broken: bool, now: Duration) {
        let Some(items) = &self.items else { return };
        if !hit_with_clothes(&mut self.avatars, items, net_id, struck, broken, now) {
            return;
        }
        let Some(player) = self.avatars.actors.get(&net_id) else { return };
        let own = crate::item_hits::shown(player, items, struck, broken, &mut crate::emotes::Rand::default());
        for (recipe, emit) in own.emits {
            self.avatars.v2.add_recipe(&recipe, emit);
        }
        for s in own.older {
            self.avatars.effects.show_older(s);
        }
        if own.alone {
            if broken {
                // What an earlier punch left on the tile ends with it all the same.
                let nothing = crate::tile_hit_effects::Shown::default();
                self.avatars.effects.stamps.show(&mut self.avatars.v2, &nothing, struck.at, broken);
            }
            return;
        }
        let (by, from) = (crate::weapon_feedback::Hitter::of(player), player.position);
        if !broken {
            for emit in crate::hand_emitters::hit(player, struck.at) {
                self.avatars.v2.add(emit);
            }
            if crate::hand_emitters::hits_alone(player) {
                return;
            }
        }
        let puncher = crate::tile_hit_effects::By::of(player);
        let stamps = &mut self.avatars.effects.stamps;
        let shown = if broken {
            let colour = crate::tile_hit_effects::colour_of(items, struck);
            let sign = self.todays_date.map_or(0, |[month, day, ..]| {
                crate::tile_hit_effects::zodiac(month.max(0) as u32, day.max(0) as u32)
            });
            crate::tile_hit_effects::destroyed(&puncher, struck, colour, sign, &mut stamps.rand)
        } else {
            let heals = crate::tile_hit_effects::heals(items, struck);
            crate::tile_hit_effects::damaged(&puncher, struck, heals, &mut stamps.rand)
        };
        stamps.show(&mut self.avatars.v2, &shown, struck.at, broken);
        if let Some(file) = self.avatars.effects.emit_hit(&by, struck, broken, shown.older) {
            self.play_at(file, from);
        }
    }
    fn play_at(&mut self, file: impl Into<std::borrow::Cow<'static, str>>, at: [f32; 2]) {
        queue_at(&mut self.positioned_sounds, file, at);
    }
    pub fn step_players(
        &mut self,
        input: crate::avatar::Input,
        dt: f32,
        now: Duration,
    ) -> Result<(), String> {
        if self.state != State::WorldLoaded {
            return Ok(());
        }
        if let Some(journal) = &mut self.journal {
            journal.push(now, super::diagnostics::GameAction::Input(input));
        }
        let Some(world) = &mut self.world else { return Ok(()) };
        crate::dropped_items::expire_pickups(world, now);
        let landing = |effects: &crate::interaction_effects::InteractionEffects| {
            effects.seed_flights().filter(|f| f.item == crate::net_health::GEMS).count()
        };
        let in_flight = landing(&self.avatars.effects);
        self.avatars.visual_time = now;
        self.avatars.server_clock = self.server.clock;
        self.avatars.selected_tile = self.server.selected_tile.clone();
        let actors = &self.avatars.actors;
        self.avatars.effects.aim_flights(|id| actors.get(&id).map(|p| p.center_point()));
        self.avatars.effects.tick(dt);
        if landing(&self.avatars.effects) < in_flight {
            self.gem_counter.wake();
        }
        let counter_ticks = self.gem_counter.update(now, dt, self.gems).sound;
        self.avatars.effects.trails.tick(dt);
        self.avatars.effects.sparks.tick(dt, |id| actors.get(&id).map(|p| p.center_point()));
        let effects = &mut self.avatars.effects;
        effects.bits.tick(dt, self.view.map_or(1024., |v| v[2] - v[0]));
        effects.stamps.tick(&mut self.avatars.v2, dt);
        for s in effects.bits.take_children() {
            effects.native.add(s.kind, s.at, s.add);
        }
        for (file, at) in effects.bits.take_sounds() {
            queue_at(&mut self.positioned_sounds, file, at);
        }
        self.steam(None, now);
        for player in self.avatars.actors.values_mut() {
            player.extra.countdown.0 = (player.extra.countdown.0 - dt).max(0.);
            // UpdateRender: a carried egg is held up with both arms.
            if player.extra.battle.flag == 5 {
                player.pose.angles = [270., 280.];
            }
        }
        self.tick_npcs_and_particles(dt);
        // In a dungeon the server's steps move everyone; see `dungeon_session.rs`.
        let dungeon = self.step_dungeon(input, now);
        let (Some(world), Some(items)) = (&mut self.world, &self.items) else {
            return Ok(());
        };
        if let Some(p) = self.avatars.local() {
            let detail = self.social.details.get(&p.net_id);
            world.adventure.access = crate::access_zoom::LocalAccess::new(
                p.user_id,
                detail.map_or([0; 4], |d| d.guild),
                detail.is_some_and(|d| d.owner_friend),
                &p.extra.balloon,
            );
        }
        // Avatars step once per frame with the native whole-millisecond delta.
        let tick = self.avatars.game_timer.update(dt);
        for player in self.avatars.actors.values_mut() {
            // 5.63 0x140516196 tests the avatar rectangle against the camera view.
            player.on_screen = self.view.is_none_or(|v| {
                v[2] > player.position[0]
                    && player.position[0] + player.size[0] > v[0]
                    && v[3] > player.position[1]
                    && player.position[1] + player.size[1] > v[1]
            });
            if let Some(moved) = dungeon.as_ref().and_then(|moves| moves.get(&player.net_id)) {
                player.step_dungeon(*moved, tick, now);
            } else {
                player.step(
                    if player.local {
                        input
                    } else {
                        crate::avatar::Input::default()
                    },
                    world,
                    items,
                    tick,
                    now,
                )?;
            }
            crate::furniture::update(player, world, items, tick);
            crate::seat_details::ride(player, world);
            let before = player.extra.disguise_tile;
            crate::disguise::update(player, world);
            if player.extra.disguise_tile != before {
                self.scene_revision = self.scene_revision.wrapping_add(1);
            }
            if self.profile.modern() && dungeon.is_none() {
                player.idle_resend_check(world, items, now);
            }
            if let Some((point, angle)) = player.splash.take().filter(|_| !player.invisible) {
                self.avatars.effects.emit_splash(point, angle);
            }
            if let Some(point) = player.ouch.take().filter(|_| !player.invisible) {
                self.avatars.effects.emit_ouch(point);
            }
            for bounce in std::mem::take(&mut player.springs) {
                let effects = &mut self.avatars.effects;
                if crate::hazards::spring(world, items, player, bounce, now, &mut self.tile_sounds, effects) {
                    self.outgoing.push_back(crate::interaction::request(7, 0, [0.; 2], bounce.0));
                }
            }
            if let Some(at) = player.ghost_block.take()
                && player.ghost_block_at <= now
            {
                // 5.62 140b57120 asks on every update while the avatar stands there. The server
                // decides whether the Ectoplasm Sample (3728) opens the block.
                player.ghost_block_at = now + Duration::from_millis(16);
                // 5.63 140517a8e: OnFlagMay2019 bit 9 stops the request.
                let blocked = self
                    .avatars
                    .local_id
                    .and_then(|id| self.social.details.get(&id))
                    .is_some_and(|detail| detail.flags_may_2019 & (1 << 9) != 0);
                if !blocked {
                    self.outgoing.push_back(crate::interaction::request(46, 3728, [0.; 2], at));
                }
            }
            let center = player.position[0] + player.size[0] * 0.5;
            let bottom = player.position[1] + player.size[1];
            for effect in std::mem::take(&mut player.pose.effects) {
                use crate::emotes::EmoteEffect;
                match effect {
                    EmoteEffect::Sound(name) => player.sound(name),
                    EmoteEffect::Splash(at) => self.avatars.effects.emit_splash(at, 270.),
                    EmoteEffect::Particle { kind, point: [x, y], angle, scale } if !player.invisible => {
                        let at = [center + x, bottom + y];
                        if matches!(kind, 0xce | 0xdb | 0x16 | 0x17 | 0xa3 | 0x172 | 0x173) {
                            let add = crate::particles::Add { angle, value: scale, ..Default::default() };
                            self.avatars.effects.native.add(kind, at, add);
                        } else {
                            self.avatars.effects.emit_emote(kind, at, angle, scale);
                        }
                    }
                    _ => {}
                }
            }
            let respawned = player.extra.just_respawned;
            if std::mem::take(&mut player.extra.just_respawned)
                && let Some(i) = player.extra.respawn_index
                && world.tiles.get(i).is_some_and(|t| t.foreground == 0x18f8)
            {
                // CheckAddTransporterSpawnEffect 140b71680.
                let width = world.width as usize;
                let at = [(i % width) as f32 * 32. + 16., (i / width) as f32 * 32. + 32.];
                self.avatars.effects.native.add(0xfe, at, Default::default());
            }
            let now_ms = now.as_millis() as u64;
            let effects = &mut self.avatars.effects;
            let mut shots = Vec::new();
            if player.pose.interaction.as_mut().is_some_and(|a| !a.build && !std::mem::replace(&mut a.begun, true)) {
                shots = crate::weapon_punch::begin(player, items, &mut effects.native.rand, now_ms);
                crate::area_items::punched(player);
                crate::seat_details::punched(player, now_ms);
            }
            crate::area_items::resize(player, world, tick);
            shots.extend(crate::weapon_punch::update(player, &mut effects.native.rand, dt));
            for crate::weapon_punch::Shot { kind, at, add } in shots {
                let puff = crate::pets::Puff { kind, at, angle: add.angle, value: add.value, value2: add.value2 };
                show_puff(effects, puff, add.hit);
            }
            let jitter = self.avatars.effects.jitter();
            let bob = self
                .avatars
                .effects
                .jitter()
                .map(|v| (v + 16.) * 3. / 32. - 2.);
            for point in player.pose.update_hand(
                center,
                bottom,
                player.facing_left,
                dt,
                [jitter[0], jitter[1], bob[0], bob[1]],
            ) {
                self.avatars.effects.emit_build(point);
            }
            let mut wardrobe = std::mem::take(&mut player.wardrobe);
            let respawn = player.extra.respawn_index.map_or([0; 2], |i| [i % world.width as usize, i / world.width as usize]);
            let aimed = player.pose.interaction.as_ref().and_then(|a| {
                let tile = a.target.map(|v| (v / 32.).floor() as i32);
                let tile = &world.tiles[crate::interaction::index(world, tile).ok()?];
                Some(if tile.foreground != 0 { tile.foreground } else { tile.background })
            });
            let scene = crate::clothing_render::Scene {
                ms: now.as_millis() as u64,
                dt: tick,
                jump_key: player.local && input.jump,
                respawn: respawn.map(|v| v as f32 * 32. + 16.),
                respawned,
                aimed: aimed.unwrap_or_default(),
                ..Default::default()
            };
            wardrobe.update(player, items, &scene);
            if let Some(detail) = self.social.details.get(&player.net_id) {
                for (id, text) in &detail.item_variables {
                    wardrobe.set_variables(*id as u16, text);
                }
            }
            for (kind, at) in wardrobe.take_particles() {
                self.avatars.effects.native.add(kind, at, Default::default());
            }
            player.v2.append(wardrobe.take_effects());
            player.wardrobe = wardrobe;
            let left_behind = player.deaths.take();
            for spawn in
                player.effects.take().into_iter().chain(player.gear.take()).chain(player.body.take()).chain(left_behind)
            {
                if spawn.kind == 0x10c && !self.avatars.effects.trails.has(0x10c) {
                    player.sound("audio/burn.wav");
                }
                let effects = &mut self.avatars.effects;
                if !effects.sparks.spawn(spawn) {
                    effects.trails.spawn(spawn, &mut effects.native);
                }
            }
            let flags = self.social.details.get(&player.net_id).map_or(0, |d| d.flags_may_2019);
            player.body.may_2019 = flags;
            player.styles.pve = self.options.server_proto > 999_999;
            let no_fist_pet = flags & (1 << 4) != 0;
            let owner = crate::pets::Owner::of(player, no_fist_pet);
            for puff in player.pet.update(&owner, items, tick) {
                // A shadow pet's trail follows its owner's pet.
                let hit = if puff.kind == 0x7f { player.net_id } else { 0 };
                show_puff(&mut self.avatars.effects, puff, hit);
            }
            if dungeon.is_none() {
                crate::hazards::process_center_tile(world, items, player, now, &mut self.tile_sounds);
            }
            self.step_effects.update(world, items, player, now, &mut self.avatars.effects.native);
            for emit in self.step_effects.emitters.update(world, player) {
                self.avatars.v2.add(emit);
            }
            if let Some([x, y]) = player.contact_death.take() {
                if let Ok(index) = crate::interaction::index(world, [x, y]) {
                    crate::body_effects::touched_deadly(player, [x, y], world.tiles[index].foreground);
                }
                self.avatars.effects.deadly_tiles.push([x, y]);
                self.replies.sent(now);
                self.outgoing.push_back(wire::text_packet(
                    2,
                    &format!("action|respawn_spike\ntileX|{x}\ntileY|{y}\n"),
                ));
            }
            if std::mem::take(&mut player.npc_death) {
                self.replies.sent(now);
                self.outgoing.push_back(wire::text_packet(2, "action|respawn_spike\n"));
            }
            // A dungeon sends inputs in place of movement packets.
            if dungeon.is_none()
                && !(player.local && self.doors.using.holds_movement(player.freeze_state))
                && let Some(packet) = player.packet_for_profile(now, self.profile)
            {
                self.outgoing
                    .push_movement(packet, player.last_packet_reliable());
            }
        }
        crate::body_effects::update_dances(&mut self.avatars.actors, items, tick);
        crate::area_items::update(&mut self.avatars.actors, items, tick);
        self.avatars.update_passages(world, items, now);
        if counter_ticks {
            let _ = self.queue_sound(crate::net_health::COUNTER_SOUND, now);
        }
        let reply = self.avatars.update_pet_battles(dt, now);
        self.pet_battle_reply(reply, now);
        let reply = self.avatars.card_battles.update(dt, &self.avatars.actors, self.avatars.local_id);
        self.card_battle_reply(reply, now);
        self.spawn_position = self.avatars.local().map(|p| p.position);
        // Neither tiles nor objects are touched by the ordinary avatar in a dungeon.
        if dungeon.is_none() {
            self.activation_contact();
        }
        self.pickup_pending.retain(|_, deadline| now < *deadline);
        // 5.43 NetAvatar::OnUpdate 140b807b0 touches world objects only without state bit 0
        // (ghost), as ProcessMapObjectsWeAreTouching (5.63 1405181e0) does.
        if let Some(player) = self.avatars.local().filter(|p| p.state[0] & 1 == 0 && dungeon.is_none()) {
            let margin = self.interaction.pickup_margin;
            let p = [player.position[0] - margin, player.position[1] - margin];
            let size = [player.size[0] + margin * 2., player.size[1] + margin * 2.];
            let nearby = self
                .world
                .as_ref()
                .map(|world| {
                    world
                        .objects
                        .iter()
                        .filter(|o| {
                            o.x + 16. > p[0]
                                && o.x < p[0] + size[0]
                                && o.y + 16. > p[1]
                                && o.y < p[1] + size[1]
                        })
                        .take(16)
                        .map(|o| o.uid)
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default();
            for uid in nearby {
                self.collect_object(uid)?;
            }
        }
        Ok(())
    }
    /// OnItemEffect (5.43 140bbd740, 5.63 14055a930).
    fn item_effect(&mut self, slots: &[Option<Variant>]) -> Result<(), String> {
        let int = |i: usize| match slots.get(i) {
            Some(Some(Variant::Int(v))) => Ok(*v),
            Some(Some(Variant::UInt(v))) => Ok(*v as i32),
            Some(None) => Ok(0),
            _ => Err("item effect needs an integer"),
        };
        let point = |i: usize| match slots.get(i) {
            Some(Some(Variant::Vec2(v))) if v.iter().all(|v| v.is_finite() && v.abs() < 1_000_000.) => Ok(*v),
            Some(None) => Ok([0.; 2]),
            _ => Err("item effect needs a position"),
        };
        let (mode, mut item, mut count, from, player) = (int(1)?, int(2)?, int(3)?, point(4)?, int(6)?);
        if mode == 7 {
            if let (Some(Some(Variant::String(name))), Some(view), Ok(id)) =
                (slots.get(5), self.view, u16::try_from(item))
            {
                self.avatars.effects.ui.add(id, count, from, name, view);
                self.scene_revision = self.scene_revision.wrapping_add(1);
            }
            return Ok(());
        }
        let to = point(5)?;
        let (Some(world), Some(items)) = (&mut self.world, &self.items) else { return Ok(()) };
        if mode == 2 {
            // Moves a drop and shows its growth again; the "item" is the drop's ID.
            let Some(object) = world.objects.iter_mut().find(|o| o.uid == item as u32) else { return Ok(()) };
            [object.x, object.y] = to;
            object.picked_at = None;
            object.spawned_at = Some(self.clock);
            (item, count) = (object.item.into(), object.amount.into());
        }
        let Some(info) = usize::try_from(item).ok().and_then(|id| items.records.get(id)) else { return Ok(()) };
        // Loads the item's picture.
        self.scene_revision = self.scene_revision.wrapping_add(1);
        let center = |id: i32| self.avatars.actors.get(&id).map(|p| p.center_point());
        let id = info.id as u16;
        match mode {
            3 => {
                let target = to[0] as i32;
                if let (Some(from), Some(to)) = (center(player), center(target)) {
                    self.avatars.effects.throw_to_player(id, count, from, target, to);
                }
            }
            5 => {
                if let Some(target) = center(player) {
                    self.avatars.effects.throw_to_player(id, count, to, player, target);
                }
            }
            _ if mode == 6 || mode != 4 && player == -1 => self.avatars.effects.fly_to(info, count, from, to),
            _ => {
                if let Some(from) = center(player) {
                    self.avatars.effects.fly_to(info, count, from, to);
                }
            }
        }
        Ok(())
    }

    /// HandleNPCEvent (5.43 140bb3600, 5.63 140550390).
    fn npc_event(&mut self, header: &[u8], extension: &[u8], now: Duration) -> Result<(), String> {
        let event = crate::npcs::Event::read(header)?;
        if event.event == 5 {
            let target = event.npc.a;
            if event.npc.kind == 1
                && let Some(player) = self.avatars.actors.get(&target)
            {
                let at = player.center_point();
                self.avatars.effects.native.add(0xcc, at, Default::default());
            }
            let local = self.avatars.local_id == Some(target);
            if let Some(player) = self.avatars.actors.get_mut(&target)
                && crate::npc_effects::receive(&mut player.pose, event.npc.kind, event.npc.id)
                && local
            {
                player.killed_by_npc();
            }
            return Ok(());
        }
        // CheckServerProtocol: the thanksgiving types (16-18) need protocol 179.
        if event.event == 2 && self.options.server_proto < 179 && matches!(event.npc.kind, 16..=18) {
            return Ok(());
        }
        let (Some(world), Some(items)) = (&mut self.world, &self.items) else { return Ok(()) };
        let Some(info) = &mut world.serialization else { return Ok(()) };
        // OnSetNpcXMLIndexes 140b0d6a0 hands its string to StringIndexMap::SortIndexFromServer.
        let names = match self.server.last("OnSetNpcXMLIndexes") {
            Some([Variant::String(names), ..]) => names.as_slice(),
            _ => &[],
        };
        let proto = self.options.server_proto;
        if event.event == 0 {
            info.npcs.load(extension)?;
            if info.npcs.name(names, proto) {
                self.scene_revision = self.scene_revision.wrapping_add(1);
            }
            return Ok(());
        }
        for emit in crate::npc_effects::emitters(&event, &info.npcs, self.avatars.local()) {
            self.avatars.v2.add(emit);
        }
        let (width, height, tiles) = (world.width as f32, world.height as f32, &mut world.tiles);
        info.npcs.receive(event, &mut self.avatars.effects.native, |at| {
            let [x, y] = at.map(|v| (v / 32.).floor());
            if x < 0. || y < 0. || x >= width || y >= height {
                return false;
            }
            let tile = &mut tiles[(y * width + x) as usize];
            let blaster = items.records.get(tile.foreground as usize).is_some_and(|i| i.action == 93);
            if blaster {
                crate::hazards::set_effect_timer(tile, 1000, now);
            }
            blaster
        });
        if info.npcs.name(names, proto) {
            self.scene_revision = self.scene_revision.wrapping_add(1);
        }
        Ok(())
    }

    /// Game packet 33.
    pub(super) fn pet_battle_event(
        &mut self,
        event: crate::pet_battle::Event,
        data: &[u8],
        now: Duration,
    ) -> Result<(), String> {
        let Some(items) = self.items.clone() else { return Ok(()) };
        let reply = self.avatars.pet_battle_event(event, data, &items, now)?;
        self.pet_battle_reply(reply, now);
        Ok(())
    }
    fn pet_battle_reply(&mut self, reply: crate::pet_battle::Reply, now: Duration) {
        for puff in reply.puffs {
            show_puff(&mut self.avatars.effects, puff, 0);
        }
        for emit in reply.emits {
            self.avatars.v2.add(emit);
        }
        for (file, at) in reply.sounds {
            self.play_at(file, at);
        }
        if let Some(file) = reply.music {
            self.server.queue_music(file.map(str::to_owned), now);
        }
        if reply.scene {
            if let Some(world) = &mut self.world {
                world.battle_weather = self.avatars.battle_weather();
            }
            self.scene_revision = self.scene_revision.wrapping_add(1);
        }
    }
    /// Game packet 42.
    pub(super) fn card_battle_event(
        &mut self,
        event: crate::card_battle::Event,
        data: &[u8],
        now: Duration,
    ) -> Result<(), String> {
        let avatars = &mut self.avatars;
        let reply = avatars.card_battles.event(event, data, &avatars.actors, avatars.local_id)?;
        self.card_battle_reply(reply, now);
        Ok(())
    }
    fn card_battle_reply(&mut self, reply: crate::card_battle::Reply, now: Duration) {
        for emitter in &reply.emitters {
            if let Some(items) = &self.items {
                emitter.show(&mut self.avatars.v2, items);
            }
        }
        for (file, at) in reply.sounds {
            self.play_at(file, at);
        }
        if let Some(file) = reply.music {
            self.server.queue_music(file.map(str::to_owned), now);
        }
        if let Some((id, item)) = reply.battle_pet
            && let Ok(item) = u16::try_from(item)
            && let Some(player) = self.avatars.actors.get_mut(&id)
        {
            player.extra.leash_pet = item;
        }
        if reply.redraw {
            self.scene_revision = self.scene_revision.wrapping_add(1);
        }
    }
    /// Counts a card battle turn down and presses "do nothing" when it runs out.
    fn tick_card_countdown(&mut self, now: Duration) {
        let Some(countdown) = &mut self.card_countdown else { return };
        let Some(dialog) = &mut self.dialog else {
            self.card_countdown = None;
            return;
        };
        let tick = countdown.update(now, dialog);
        if tick.redraw {
            self.scene_revision = self.scene_revision.wrapping_add(1);
        }
        if let Some(button) = tick.press {
            self.card_countdown = None;
            if self.click_dialog_button(button) {
                self.dialog_revision = self.dialog_revision.wrapping_add(1);
            }
        }
    }
    /// A tap on one of the four battle slots. False when it changes nothing.
    pub fn choose_battle_action(&mut self, slot: u8) -> bool {
        let Some((battle, action)) = self.avatars.choose_battle_action(slot) else { return false };
        let mut packet = crate::interaction::request(33, 0, [0.; 2], [battle, action]);
        packet[7] = 10;
        packet[8..12].copy_from_slice(&self.avatars.local_id.unwrap_or(-1).to_le_bytes());
        self.outgoing.push_back(packet);
        true
    }
    pub(super) fn battle_reply(&mut self, reply: crate::battle::Reply, now: Duration) {
        if let Some(line) = reply.line {
            self.push_console_line(line);
        }
        if let Some((file, at)) = reply.sound {
            self.play_at(file, at);
        }
        if let Some(file) = reply.music {
            self.server.queue_music(file.map(str::to_owned), now);
        }
        if reply.redraw {
            self.scene_revision = self.scene_revision.wrapping_add(1);
        }
    }
    /// The sound, particles and item flight of an adventure event.
    fn show_adventure(&mut self, show: crate::interaction::AdventureShow) {
        self.scene_revision = self.scene_revision.wrapping_add(1);
        let Some(player) = self.avatars.local() else { return };
        let (id, center) = (player.net_id, player.center());
        if let Some(file) = show.sound {
            queue_at(&mut self.positioned_sounds, file, center);
        }
        let native = &mut self.avatars.effects.native;
        for (kind, mut at, angle, value) in show.particles {
            if kind == 0x12 {
                let dy = native.rand().float(-32., 32.);
                at = [at[0] + native.rand().float(-32., 32.), at[1] + dy];
            }
            native.add(kind, at, crate::particles::Add { angle, value, ..Default::default() });
        }
        if let Some((item, at)) = show.item {
            self.avatars.effects.throw_to_player(item, 1, at, id, center);
        }
    }
    /// Game update 32 for a tile, or the puffs' own movement.
    pub(super) fn steam(&mut self, event: Option<(u8, [i32; 2])>, now: Duration) {
        let (Some(world), Some(items)) = (&mut self.world, &self.items) else { return };
        let Some(info) = &mut world.serialization else { return };
        let mut steam = std::mem::take(&mut info.steam);
        let particles = &mut self.avatars.effects.native;
        let sounds = match event {
            Some((event, at)) => steam.receive(event, at, world, items, particles, now),
            None => steam.update(world, items, particles, now),
        };
        if let Some(info) = &mut world.serialization {
            info.steam = steam;
        }
        // Organ notes play at full volume, so they are put at the centre of the view.
        let ear = self.view.map_or([0.; 2], |v| [(v[0] + v[2]) * 0.5, (v[1] + v[3]) * 0.5]);
        for (file, at) in sounds {
            queue_at(&mut self.positioned_sounds, file, at.unwrap_or(ear));
        }
    }

    fn tick_npcs_and_particles(&mut self, dt: f32) {
        let (Some(world), Some(items)) = (&mut self.world, &self.items) else { return };
        let victim = self.avatars.local().map(|p| {
            let tile = crate::hazards::center_tile(world, p.position, p.size)
                .and_then(|i| items.records.get(world.tiles[i].foreground as usize));
            let invisible_mod = (p.extra.is_mod || p.extra.is_super_mod) && p.state[0] & 1 != 0;
            crate::npcs::Victim {
                center: p.center_point(),
                position: p.position,
                size: p.size,
                vulnerable: !invisible_mod && !p.dead && tile.is_some_and(|t| t.id != 6),
            }
        });
        let particles = &mut self.avatars.effects.native;
        let (touches, emits) = world
            .serialization
            .as_mut()
            .map(|info| (info.npcs.tick(dt, victim, particles), std::mem::take(&mut info.npcs.1)))
            .unwrap_or_default();
        let camera = self.view.map_or([1024., 768.], |v| [v[2] - v[0], v[3] - v[1]]);
        let actors = &self.avatars.actors;
        let world = &*world;
        let solid = |at: [f32; 2]| {
            let [x, y] = at.map(|v| (v / 32.).floor());
            if x < 0. || y < 0. || x >= world.width as f32 || y >= world.height as f32 {
                return true;
            }
            let index = y as usize * world.width as usize + x as usize;
            let kind = world.tiles.get(index).and_then(|t| items.records.get(t.foreground as usize));
            kind.is_none_or(|item| {
                crate::avatar::collides_ignoring_one_way(world, index, item.collision_type, None).unwrap_or(true)
            })
        };
        particles.tick(
            dt,
            &crate::particles::Scene {
                player: &|id| actors.get(&id).map(|p| (p.center_point(), p.facing_left)),
                hold: &|id| actors.get(&id).map(crate::weapon_punch::hold),
                offset: &|id| actors.get(&id).map_or([0.; 2], |p| [0., p.pose.lift]),
                solid: &solid,
                camera,
            },
        );
        for (file, at) in std::mem::take(&mut particles.sounds) {
            queue_at(&mut self.positioned_sounds, file, at);
        }
        // Notes play at full volume, so they are put at the centre of the view.
        let ear = self.view.map_or([0.; 2], |v| [(v[0] + v[2]) * 0.5, (v[1] + v[3]) * 0.5]);
        for file in std::mem::take(&mut particles.music) {
            queue_at(&mut self.positioned_sounds, file, ear);
        }
        let flash = std::mem::take(&mut particles.flash);
        let good_smells = std::mem::take(&mut particles.good_smells);
        if flash {
            self.avatars.pet_battles.flash = Some(self.clock);
        }
        for [x, y] in good_smells {
            for p in self.avatars.actors.values_mut() {
                let inside = (p.position[0]..p.position[0] + p.size[0]).contains(&x)
                    && (p.position[1]..p.position[1] + p.size[1]).contains(&y);
                // 14050dd10: two items keep their own face.
                if inside && p.looks()[4] != 0xbea && p.looks()[0] != 0x122c {
                    p.pose.mood = crate::emotes::Mood { kind: 1, left: 0.5 };
                }
            }
        }
        let details = &self.social.details;
        let wearers: Vec<_> = self
            .avatars
            .actors
            .values()
            .filter(|p| !p.invisible && !p.dead)
            .map(|p| {
                let tea = details.get(&p.net_id).is_some_and(|d| d.tea_soaked);
                crate::balloon_warz::Wearer::new(p, tea)
            })
            .collect();
        self.avatars.balloon_warz.advance(&mut self.avatars.v2, &wearers);
        let effects = &mut self.avatars.v2;
        for (id, player) in &mut self.avatars.actors {
            effects.collect(*id, &mut player.v2);
        }
        for emit in emits {
            effects.add(emit);
        }
        effects.advance(dt);
        for (file, at) in std::mem::take(&mut effects.sounds) {
            queue_at(&mut self.positioned_sounds, file, at);
        }
        if let Some(player) = self.avatars.local_mut() {
            for touch in touches {
                match touch {
                    crate::npcs::Touch::Deadly => player.killed_by_npc(),
                    crate::npcs::Touch::Bump(from) => player.growga_bump(from),
                }
            }
        }
    }

    /// ClientNPCList::HandlePlayerPunch: the packet to send when an NPC takes the punch.
    fn punch_npc(&self, at: [f32; 2]) -> Option<Vec<u8>> {
        let npcs = &self.world.as_ref()?.serialization.as_ref()?.npcs;
        let p = self.avatars.local()?;
        npcs.punch(at, [p.position, p.center_point()], [p.clothing[5], p.clothing[6]], p.extra.punch_type.into())
    }

    pub fn remote_at(&self, point: [f32; 2]) -> Option<i32> {
        self.avatars
            .actors
            .values()
            .filter(|p| {
                !p.local
                    && !p.invisible
                    && (0..2).all(|axis| {
                        point[axis] >= p.position[axis]
                            && point[axis] < p.position[axis] + p.size[axis]
                    })
            })
            .map(|p| p.net_id)
            .min()
    }
    /// Primary pointer input repeats while held for ordinary edits. Enter the
    /// door underfoot only on the press, never falling through to a punch.
    pub fn primary_pointer(&mut self, point: [f32; 2], pressed: bool) -> Result<bool, String> {
        // 5.63 14057c3c8: any FIST-type active item (the fist, or no item at all) taps the door.
        if self.active_item_type() == 0
            && let Some(tile) = self.standing_door()
            && point.iter().all(|v| v.is_finite())
            && point.map(|v| (v / 32.).floor() as i32) == tile
        {
            return if pressed { self.activate_tile(tile) } else { Ok(false) };
        }
        if self.dungeon_punch(Some(point)) {
            return Ok(true);
        }
        self.touch_pressed = pressed;
        if pressed {
            self.hold_repeat = true;
            self.last_tile_touched = None; // OnTouchStart 14057ee57
            self.hold_started = self.clock;
        } else if !self.hold_repeat {
            return Ok(false);
        } else if self.clock.saturating_sub(self.hold_started) >= Duration::from_millis(11_000) {
            // 5.63 14057fa23: the held touch stops repeating after 0x2af8 ms.
            self.hold_repeat = false;
            return Ok(false);
        }
        self.interact_at(point)
    }

    /// The pointer went up over the world. A Rayman's Fist charge ends with one fist request
    /// for the tile it started on (5.43 OnPowerUpPunchEnd 140b7bf70 -> RequestTileChange 18).
    pub fn pointer_released(&mut self) -> Result<bool, String> {
        if self.state != State::WorldLoaded {
            return Ok(false);
        }
        let Some(player) = self.avatars.local_mut() else {
            return Ok(false);
        };
        let Some(tile) = player.release_punch() else {
            return Ok(false);
        };
        let position = player.position;
        let center = player.position[0] + player.size[0] * 0.5;
        let world = self.world.as_ref().ok_or("no loaded world")?;
        // UpdatePunchRayman sends only when a tile exists at the target.
        if crate::interaction::index(world, tile).is_err() {
            return Ok(false);
        }
        let mut packet = crate::interaction::request(3, 18, position, tile);
        if tile[0] as f32 * 32. + 16. < center {
            packet[16] |= 0x10;
        }
        self.outgoing.push_back(packet);
        Ok(true)
    }

    pub fn interact_at(&mut self, point: [f32; 2]) -> Result<bool, String> {
        if point
            .iter()
            .any(|value| !value.is_finite() || value.abs() > 1_000_000.)
        {
            return Err("invalid interaction point".into());
        }
        // Nameplate wrench hits are consumed in screen space. Body clicks
        // target the underlying world, including wrenchable foreground tiles.
        self.edit_tile_at(
            [(point[0] / 32.).floor() as i32, (point[1] / 32.).floor() as i32],
            point,
        )
    }
    pub fn wrench_self(&mut self) -> Result<bool, String> {
        let Some(id) = self.avatars.local_id else {
            return Ok(false);
        };
        self.wrench_player(id)
    }
    pub(crate) fn wrench_player(&mut self, id: i32) -> Result<bool, String> {
        // The clicked marker came from the previous frame. The actor may
        // already have left, become hidden or entered a death animation.
        if !self.avatars.actors.get(&id).is_some_and(|p| {
            (p.local || !p.invisible) && !p.dead
        }) {
            return Ok(false);
        }
        if self.state != State::WorldLoaded
            || !self.inventory.ready
            || self.inventory.selected != 32
            || self.clock < self.next_edit
        {
            return Ok(false);
        }
        let player = self.avatars.local().ok_or("no local avatar")?;
        if player.frozen || player.dead {
            return Ok(false);
        }
        self.outgoing.push_back(wire::text_packet(
            2,
            &format!("action|wrench\n|netid|{id}\n"),
        ));
        self.next_edit = self.clock + Duration::from_millis(200);
        self.interaction_hint.clear();
        Ok(true)
    }
    /// Touches `tile` at its centre; see [`Self::edit_tile_at`].
    pub fn edit_tile(&mut self, tile: [i32; 2]) -> Result<bool, String> {
        self.last_tile_touched = None;
        self.touch_pressed = true;
        let charging = |s: &Self| s.avatars.local().is_some_and(|p| p.punch_power.charging);
        let before = charging(self);
        let sent = self.edit_tile_at(tile, [tile[0] as f32 * 32. + 16., tile[1] as f32 * 32. + 16.])?;
        // This is a whole click. Nobody else would let go of a Rayman's Fist charged by it, and
        // a charging player can do nothing else.
        if !before && charging(self) { self.pointer_released() } else { Ok(sent) }
    }
    /// 5.63 IsInFTUE (1405522f0): GameLogic +0x3d4 (OnFTUEWorldSwitchSetActive) or the local
    /// avatar's packet-20 secondary flags (+0x194) bit 0x8000.
    pub fn in_ftue(&self) -> bool {
        self.touch.ftue_switch
            || self.avatars.local().is_some_and(|player| player.state[1] & 0x8000 != 0)
    }
    /// The touch handler for `tile`, touched at world `point` (native
    /// HandleTouchAtWorldCoordinates takes the world point).
    pub fn edit_tile_at(&mut self, tile: [i32; 2], point: [f32; 2]) -> Result<bool, String> {
        if self.state != State::WorldLoaded || !self.inventory.ready {
            return Ok(false);
        }
        let player = self.avatars.local().ok_or("no local avatar")?;
        // 5.63 14057c1d6: a running pet battle (+0x36e4 >= 0) ignores touches.
        if player.extra.pet_battle {
            return Ok(false);
        }
        // 5.63 touch handler 14057c170 gates: open dialog, face item 4260, CanPunchOrBuildNow
        // (reload, actions 7 damaged / 10 killed); a Rayman's Fist charge bypasses the reload.
        let action_state =
            crate::interaction::avatar_action(player.dead, player.hurt_flash, player.grounded);
        if !crate::interaction::touch_gates_pass(
            self.dialog.is_some(),
            self.clock < self.next_edit,
            player.punch_power.charging,
            action_state,
            &player.clothing,
        ) {
            return Ok(false);
        }
        // 5.63 14057c2a5: a freeze state (+0x140) or the frozen state bit 11 refuses the
        // touch; the bit also says so in the avatar's bubble.
        let iced = player.state[0] & (1 << 11) != 0;
        if player.frozen || iced {
            if iced && let Some(id) = self.avatars.local_id {
                self.push_bubble(id, "`!(Can't, you are frozen!)``".into(), [0, 1]);
            }
            return Ok(false);
        }
        let world = self.world.as_ref().ok_or("no loaded world")?;
        let i = crate::interaction::index(world, tile)?;
        // 5.63 HandleTouchAtWorldCoordinates (5.43 m_lastTileIndexTouched against
        // Tile::m_mapIndex): any item but a FIST type acts once per tile, so a held touch
        // builds or wrenches again only after moving to another tile.
        if self.active_item_type() != 0 && self.last_tile_touched == Some(i) {
            return Ok(false);
        }
        if crate::interaction::needs_oven(self.active_item_type())
            && let Some(db) = self.items.as_ref()
        {
            let fg = world.tiles[i].foreground;
            let action = db.records.get(fg as usize).map_or(0, |item| item.action);
            if !crate::interaction::oven_target(fg, action) {
                return Ok(false);
            }
        }
        self.last_tile_touched = Some(i);
        // Type of the original active item (0 for none), before the no-item fallback.
        let fist_type = self.active_item_type() == 0;
        if self.touch_pressed
            && fist_type
            && crate::interaction::adventure_activation(world, i) {
            // RequestTileActivate 140568f20; the touch continues afterwards.
            self.outgoing.push_back(crate::interaction::request(7, 0, [0.; 2], tile));
        }
        // 5.63 14057c4c1: with no active item, the wrench on an editable tile, else the fist.
        let active = self.active_item();
        let id = match self.items.as_ref() {
            Some(db) if active == 0 => crate::interaction::touch_item(
                0,
                crate::interaction::tile_editable(&world.tiles[i], db),
                self.inventory.quantity(18) > 0,
            ),
            _ => active,
        };
        if id == 0 {
            return Ok(false);
        }
        // 5.63 14057c4f9: a FIST-type touch with PUNCH_TYPE_MUSIC only starts the punch
        // (OnPunchStart 140510650: reload and animation); no tile packet is sent.
        if fist_type && self.touch.punch_type == crate::interaction::PUNCH_TYPE_MUSIC {
            if let Some(local) = self.avatars.local_id.and_then(|id| self.avatars.actors.get_mut(&id)) {
                local.begin_hand(tile, false);
            }
            self.next_edit = self.clock + Duration::from_millis(200);
            return Ok(false);
        }
        self.record(self.clock, super::diagnostics::GameAction::Edit { tile, item: id });
        let player = self.avatars.local().ok_or("no local avatar")?;
        let world = self.world.as_ref().ok_or("no loaded world")?;
        let item = self
            .items
            .as_ref()
            .and_then(|db| db.records.get(id as usize))
            .ok_or("selected item missing metadata")?;
        let wrench = id == 32;
        let consumable = crate::interaction::consumable(item.action);
        let reuse_delayed = crate::interaction::reuse_delayed(item.action);
        // 5.63 IsBackgroundOrSuckerBuildingBackground (140552250) and IsSeedOrSuckerPlantingSeed
        // (1405529d0): a planter (action 112) builds and plants as the item OnPlanterActivated
        // stored at GameLogic+0xdc.
        let build_action = self
            .items
            .as_ref()
            .map_or(item.action, |db| crate::magplant::build_action(item, self.planter, db));
        // Native consumables send use attempts even in another player's world.
        // The separate no-consumables predicate14029a7e4 returns false in2.994
        // (verified XOR AL,AL). The server still decides permissions and success.
        // Neither the 5.63 touch handler nor RequestTileChange (140568fa0) checks access: the
        // server refuses the request.
        if !self.profile.modern()
            && id != 18
            && !wrench
            && !consumable
            && !world.can_edit(i, player.user_id)? {
            return Err("This tile is locked: you do not have access.".into());
        }
        // World Lock uses its separate action3 route; action8 shares consumable use.
        let special_request = matches!((id, item.action), (242, 3));
        if !self.profile.modern()
            && id != 18
            && !wrench
            && !special_request
            && !reuse_delayed
            && !crate::interaction::placeable(item.action, self.profile.modern())
        {
            return Err(
                "This item needs a special interaction that is not implemented yet.".into(),
            );
        }
        // Windows1401bb140 expands the collider by the fist's punch range or the build
        // range (both 2 blocks = 64px without modifiers).
        let x = tile[0] as f32 * 32.;
        let y = tile[1] as f32 * 32.;
        let reach = if self.touch.supermod {
            // 5.63 14057c685: a supermod (+0x182) is always in range.
            None
        } else if consumable {
            crate::interaction::consumable_reach(id, &player.clothing, self.build_reach())
        } else {
            Some(self.reach_for(id))
        };
        if let Some(reach) = reach {
            if x + 32. <= player.position[0] - reach
                || x >= player.position[0] + player.size[0] + reach
                || y + 32. <= player.position[1] - reach
                || y >= player.position[1] + player.size[1] + reach
            {
                return Err("Move closer to this tile.".into());
            }
        }
        // 5.43 HandleTouchAtWorldCoordinates 140bdcab0 calls OnPunchStart for a fist in
        // reach, then sends nothing while a Rayman's Fist charge runs.
        if id == 18 {
            let player = self
                .avatars
                .actors
                .get_mut(&self.avatars.local_id.unwrap())
                .unwrap();
            if let Some(text) = crate::interaction::missing_pack(&player.clothing) {
                // OnPunchStart sets the reload, then DoPunchFuelCheck stops the punch. The
                // request is dropped too (14057d3dd), except for hand item 8056.
                let sends = player.clothing[5] == 0x1f78;
                let position = player.position;
                self.next_edit = self.clock + Duration::from_millis(200);
                if sends && (world.tiles[i].foreground != 0 || world.tiles[i].background != 0) {
                    self.replies.sent(self.clock);
                    self.outgoing.push_back(crate::interaction::request(3, 18, position, tile));
                }
                let local = self.avatars.local_id.unwrap();
                self.push_bubble(local, text.into(), [0, 1]);
                return Ok(sends);
            }
            match player.start_punch(tile) {
                crate::avatar::PunchStart::Plain => {}
                crate::avatar::PunchStart::Started => {
                    self.hold_repeat = false; // the charge clears +0xc8 as well
                    self.next_edit = self.clock + Duration::from_millis(200);
                    return Ok(true);
                }
                crate::avatar::PunchStart::Charging => return Ok(false),
            }
            // The NPC list comes next (5.43 140bdcab0): a hit NPC takes the punch from the tile.
            if let Some(packet) = self.punch_npc(point) {
                self.outgoing.push_back(packet);
                let player = self.avatars.local_mut().unwrap();
                player.begin_hand(tile, false);
                self.next_edit = self.clock + Duration::from_millis(200);
                return Ok(true);
            }
            // 5.63 HandleTouchAtWorldCoordinates 14057d49b: a fist (item action 0) on a tile
            // with no foreground or background, unless hand item 3716 is worn, is sent only
            // when NetObjectManager::GetObjectByWorldPos (140533570) finds a net object not
            // flagged for deletion (+0x4c, NetAvatar::SetDeleteFlag) whose collision rect
            // (NetMoving::GetCollisionRectWorld: position to position + size, edges
            // inclusive) holds the touch point. The punch animation has already started.
            let existing = &world.tiles[i];
            let local = self.avatars.local().ok_or("no local avatar")?;
            if item.action == 0
                && existing.foreground == 0
                && existing.background == 0
                && local.clothing[5] != 3716
                && !self.avatars.actors.values().any(|a| {
                    (a.position[0]..=a.position[0] + a.size[0]).contains(&point[0])
                        && (a.position[1]..=a.position[1] + a.size[1]).contains(&point[1])
                })
            {
                self.next_edit = self.clock + Duration::from_millis(200);
                return Ok(false);
            }
        }
        let mut create = false;
        if id != 18 {
            let existing = &world.tiles[i];
            let target = crate::interaction::TouchTile {
                foreground: existing.foreground,
                background: existing.background,
                editable: self
                    .items
                    .as_ref()
                    .is_some_and(|db| crate::interaction::tile_editable(existing, db)),
                tree: matches!(existing.extra, Some(crate::world::TileExtra::Tree(_))),
                grows: crate::interaction::can_tree_grow_here(world, self.items.as_deref(), tile),
            };
            let mut touch =
                crate::interaction::touch(id, item.action, build_action, &target, self.touch_pressed);
            // 5.63 14057d39d: a crystal (action 56) on a tile whose extra is kind 20
            // (140699e10) also plays NetAvatar::OnTileCreate.
            if touch == crate::interaction::Touch::Use
                && item.action == 56
                && existing.extra.as_ref().is_some_and(|e| e.kind() == 20)
            {
                touch = crate::interaction::Touch::Create;
            }
            let placing = crate::interaction::takes_placement_route(existing.foreground, id);
            match touch {
                crate::interaction::Touch::Ignore => return Ok(false),
                crate::interaction::Touch::CantPlace => {
                    self.queue_sound(b"audio/cant_place_tile.wav", self.clock)?;
                    return Ok(false);
                }
                crate::interaction::Touch::InTheAir => {
                    if self.touch_pressed {
                        self.add_tile_text(tile, "(Can't plant a tree in the air!)");
                    }
                    return Ok(false);
                }
                crate::interaction::Touch::Create => create = true,
                crate::interaction::Touch::Use => {}
            }
            // 5.63 14057d0b1 / 14057d493: the reuse-delayed actions, and a lock (3) on an empty
            // tile, clear the hold-repeat flag (+0xc8).
            if reuse_delayed || item.action == 3 && placing {
                self.hold_repeat = false;
            }
            // CanSendAnimPacketAgain (14057c0f0) paces OnTileCreate and a reuse-delayed item
            // on an editable tile; CanUseItemAgain (14057c130) every reuse-delayed item. A
            // refused touch still counts as this tile's touch.
            let paced = create || reuse_delayed && target.editable;
            if paced && self.clock < self.next_create
                || reuse_delayed && self.clock < self.next_consumable
            {
                return Ok(false);
            }
            if paced {
                self.next_create = self.clock + Duration::from_millis(80);
            }
            if reuse_delayed {
                // Windows1401bc6c8 / 5.63 14057c130: shared deadline = tick + 0x14d.
                self.next_consumable = self.clock + Duration::from_millis(333);
            }
        }
        if crate::interaction::special_foreground(item.action)
            || matches!(id, 18 | 32)
                && self
                    .items
                    .as_ref()
                    .and_then(|db| db.records.get(world.tiles[i].foreground as usize))
                    .is_some_and(|fg| crate::interaction::special_foreground(fg.action))
        {
            self.log.event(format_args!(
                "tile edit queued tile={tile:?} item={id} action={} foreground={}",
                item.action, world.tiles[i].foreground
            ));
        }
        let player = self.avatars.local().ok_or("no local avatar")?;
        let mut packet = crate::interaction::request(3, id as u32, player.position, tile);
        if x + 16. < player.position[0] + player.size[0] * 0.5 {
            packet[16] |= 0x10;
        }
        let filled = world.tiles[i].foreground != 0 || world.tiles[i].background != 0;
        if item.action == 0 && (filled || player.clothing[5] == 3716) {
            self.replies.sent(self.clock);
        }
        self.outgoing.push_back(packet);
        // The request goes out even when an empty magplant has nothing to show.
        let shown = self
            .items
            .as_ref()
            .and_then(|db| crate::magplant::shown_build(item, self.planter, world, db));
        let player = self
            .avatars
            .actors
            .get_mut(&self.avatars.local_id.unwrap())
            .unwrap();
        if id == 18 {
            player.begin_hand(tile, false);
            // Only a punch sets NetAvatar::m_punchReload (C_PUNCH_RELOAD_TIME, 0.2 s).
            self.next_edit = self.clock + Duration::from_millis(200);
        } else if create {
            if let Some((id, action)) = shown {
                player.begin_build_with_action(tile, id, action, &mut self.avatars.effects);
            }
        }
        self.interaction_hint.clear();
        Ok(true)
    }
    /// The punch key (Space with the `useSpacebarForPunch` option), called every update while
    /// held: 5.43 NetControllerLocal::OnPunch 140b9a6f0 -> NetAvatar::OnPressedPunchButton
    /// 140b7bff0 (5.63 14050f9b0). It needs a Fist in the inventory and the punch reload
    /// (CanPunchOrBuildNow). Standing in a door (door tile extra) uses it; the music punch
    /// type punches the tile underfoot; otherwise the tiles 32 and 64 px ahead of the
    /// avatar's x at its top edge are scanned: the first with a foreground or background
    /// gets a fist request, else the first holding another avatar, else the farthest tile is
    /// punched without a request. Not modelled: the Rayman's Fist button
    /// charge bits and avatar flag 0x800.
    pub fn punch_button(&mut self) -> Result<bool, String> {
        if self.dungeon_punch(None) {
            return Ok(true);
        }
        let charging = |s: &Self| s.avatars.local().is_some_and(|p| p.punch_power.charging);
        let before = charging(self);
        let sent = self.punch_ahead()?;
        if !before
            && charging(self)
            && let Some(player) = self.avatars.local_mut()
        {
            player.punch_power.button = true;
        }
        Ok(sent)
    }
    /// The punch key, once per frame. A Rayman's Fist charged with it aims at what is ahead of the
    /// avatar (UpdatePunchedTile) and strikes when the key is let go.
    pub fn punch_held(&mut self, held: bool) -> Result<bool, String> {
        let Some(id) = self.avatars.local_id else { return Ok(false) };
        if !self.avatars.local().is_some_and(|p| p.punch_power.charging && p.punch_power.button) {
            return if held { self.punch_button() } else { Ok(false) };
        }
        let world = self.world.as_ref();
        let target = world.and_then(|w| crate::world_details::charge_target(w, &self.avatars.actors, id));
        if let (Some(tile), Some(player)) = (target, self.avatars.local_mut()) {
            player.punch_power.target = tile;
        }
        if held { Ok(false) } else { self.pointer_released() }
    }
    fn punch_ahead(&mut self) -> Result<bool, String> {
        if self.state != State::WorldLoaded || !self.inventory.ready || self.inventory.quantity(18) == 0 {
            return Ok(false);
        }
        let Some(local) = self.avatars.local_id else { return Ok(false) };
        let Some(player) = self.avatars.actors.get(&local) else { return Ok(false) };
        let action_state = if player.dead { crate::interaction::AVATAR_ACTION_KILLED } else { 0 };
        if !crate::interaction::touch_gates_pass(
            false,
            self.clock < self.next_edit,
            player.punch_power.charging,
            action_state,
            &player.clothing,
        ) || player.frozen
            || player.freeze_state != 0
        {
            return Ok(false);
        }
        let world = self.world.as_ref().ok_or("no loaded world")?;
        let tile_of = |p: [f32; 2]| [(p[0] / 32.).floor() as i32, (p[1] / 32.).floor() as i32];
        let center = [player.position[0] + player.size[0] * 0.5, player.position[1] + player.size[1] * 0.5];
        let over = tile_of(center);
        let over_index = crate::interaction::index(world, over).ok();
        if over_index.is_some_and(|i| matches!(world.tiles[i].extra, Some(crate::world::TileExtra::Door { .. })))
            && self
                .items
                .as_ref()
                .and_then(|db| db.records.get(world.tiles[over_index.unwrap()].foreground as usize))
                .is_none_or(|item| item.action != 43)
        {
            return self.activate_tile(over);
        }
        let mut request = None;
        let mut target = None;
        let mut avatar_tile = None;
        let mut scanned = None;
        if player.extra.punch_type == 18 {
            target = over_index.map(|_| over);
        } else {
            for offset in [32., 64.] {
                let x = player.position[0] + if player.facing_left { -offset } else { offset };
                let tile = tile_of([x, player.position[1]]);
                let Ok(i) = crate::interaction::index(world, tile) else { continue };
                target = Some(tile);
                scanned = target;
                if world.tiles[i].foreground != 0 || world.tiles[i].background != 0 {
                    request = Some(tile);
                    break;
                }
                if avatar_tile.is_none()
                    && self.avatars.actors.iter().any(|(id, p)| {
                        *id != local && crate::hazards::overlaps_tile(p.position, p.size, tile)
                    })
                {
                    avatar_tile = Some(tile);
                }
            }
            target = request.or(avatar_tile).or(target);
        }
        let Some(tile) = target else { return Ok(false) };
        let player = self.avatars.actors.get_mut(&local).unwrap();
        // OnPunchStart -> DoPunchFuelCheck, as for a touch.
        if let Some(text) = crate::interaction::missing_pack(&player.clothing) {
            self.next_edit = self.clock + Duration::from_millis(200);
            self.push_bubble(local, text.into(), [0, 1]);
            return Ok(false);
        }
        match player.start_punch(tile) {
            crate::avatar::PunchStart::Plain => {}
            crate::avatar::PunchStart::Started => {
                self.next_edit = self.clock + Duration::from_millis(200);
                return Ok(true);
            }
            crate::avatar::PunchStart::Charging => return Ok(false),
        }
        player.begin_hand(tile, false);
        if request == Some(tile) {
            let mut packet = crate::interaction::request(3, 18, player.position, tile);
            if tile[0] as f32 * 32. + 16. < player.position[0] + player.size[0] * 0.5 {
                packet[16] |= 0x10;
            }
            self.outgoing.push_back(packet);
            self.record(self.clock, super::diagnostics::GameAction::Edit { tile, item: 18 });
        }
        // With no filled tile ahead, the NPCs get the centre of the last one scanned.
        if request.is_none()
            && let Some(packet) = scanned.and_then(|t| self.punch_npc(t.map(|v| v as f32 * 32. + 16.)))
        {
            self.outgoing.push_back(packet);
        }
        self.next_edit = self.clock + Duration::from_millis(200);
        self.interaction_hint.clear();
        Ok(true)
    }
    /// The selected item while the inventory still holds it, else 0 (no active item).
    fn active_item(&self) -> u16 {
        let id = self.inventory.selected;
        if self.inventory.quantity(id) > 0 { id } else { 0 }
    }
    /// Item type of the active item; item 0 (no item) has type 0 like the fist.
    fn active_item_type(&self) -> u8 {
        let id = self.active_item();
        self.items
            .as_ref()
            .and_then(|db| db.records.get(id as usize))
            .map_or(0, |item| item.action)
    }
    pub fn collect_object(&mut self, uid: u32) -> Result<bool, String> {
        if self.state != State::WorldLoaded || !self.inventory.ready {
            return Ok(false);
        }
        if self
            .pickup_pending
            .get(&uid)
            .is_some_and(|deadline| self.clock < *deadline)
        {
            return Ok(false);
        }
        let player = self.avatars.local().ok_or("no local avatar")?;
        if player.frozen || player.dead {
            return Ok(false);
        }
        let world = self.world.as_ref().ok_or("no loaded world")?;
        let object = world
            .objects
            .iter()
            .find(|o| o.uid == uid)
            .ok_or("unknown object UID")?;
        let object_at = [object.x + 8., object.y + 8.];
        if object.item == 112 && !self.profile.modern() {
            return Ok(false);
        } // Separate gem balance is pending.
        if crate::dropped_items::scale(object, self.clock) != 1. {
            return Ok(false);
        }
        if object.x + 16. <= player.position[0]
            || object.x >= player.position[0] + player.size[0]
            || object.y + 16. <= player.position[1]
            || object.y >= player.position[1] + player.size[1]
        {
            return Ok(false);
        }
        if !player.extra.battle.may_take(object.item) {
            return Ok(false);
        }
        let db = self.items.as_ref().ok_or("pickup needs metadata")?;
        // Ordinary noncolliding object-center path; display-box behavior remains pending.
        let tile = [
            ((object.x + 8.) / 32.) as i32,
            ((object.y + 8.) / 32.) as i32,
        ];
        let tile_index = crate::interaction::index(world, tile)?;
        // 5.63 OnActivateObject 0x140553300, in order: nothing while face item 4260 is worn
        // (clothing slot 4, native +8); nothing on a tile Tile::IsCollidable(.., netID, world, true) calls
        // solid for this player (jump-through, one-way and jump-down excluded); pants 7138 in
        // slot 2 collects only gems; the Magic Compass (8304) in hand slot 5 collects gems,
        // 9186 and, once a tracked item is set (GameLogic+0xe8), only that item.
        if player.clothing[4] == 4260 {
            return Ok(false);
        }
        let collision = db.records[world.tiles[tile_index].foreground as usize].collision_type;
        if crate::avatar::collides_ignoring_one_way(world, tile_index, collision, player.user_id)? {
            return Ok(false);
        }
        if player.clothing[2] == 7138 && object.item != 112 {
            return Ok(false);
        }
        if player.clothing[5] == 8304
            && !matches!(object.item, 112 | 9186)
            && self.magic_compass_item != 0
            && self.magic_compass_item != u32::from(object.item)
        {
            return Ok(false);
        }
        // Then Tile::IsDisplayBox (5.63 14069a000: item 1422 Display Box or 2488 Transmatter
        // Field) needs Tile::PlayerHasAccessToEdit (14069b290, the lock rule of can_edit)
        // unless the local avatar is a super mod (+0x182, set by OnDataConfig). A disguised
        // tile's shadow item is not modelled.
        if matches!(world.tiles[tile_index].foreground, 1422 | 2488)
            && !player.extra.is_super_mod
            && !world.can_edit(tile_index, player.user_id)?
        {
            return Ok(false);
        }
        // 5.63 OnActivateObject 1405534a9: WorldObject::m_timeTouched is stamped, then
        // PlayerItems::CanFitItem decides. WorldObject::GetScaleEffect (5.43 140d16e10)
        // clears the stamp after 3 s; until then the object is not tried again.
        let again = self.clock + Duration::from_secs(3);
        if !self.inventory.can_fit(object.item, db) {
            let text = if self.inventory.quantity(object.item) == 0 {
                "`4(Backpack full)``"
            } else {
                "`!(item maxed)``"
            };
            self.pickup_pending.insert(uid, again);
            self.add_tile_text(tile, text);
            return Ok(false);
        }
        let position = player.position;
        let checksum = position[0].trunc() as i32 + position[1].trunc() as i32 + 4;
        self.outgoing.push_back(crate::interaction::request(
            11,
            uid,
            position,
            [checksum, 0],
        ));
        if let Some(player) = self.avatars.actors.get_mut(&self.avatars.local_id.unwrap()) {
            player.mark_pickup();
        }
        // 5.63 GameLogicComponent::OnActivateObject 0x140553300, once the backpack accepts it.
        self.play_at("audio/object_collect.wav", object_at);
        self.pickup_pending.insert(uid, again);
        if let Some(object) = self
            .world
            .as_mut()
            .unwrap()
            .objects
            .iter_mut()
            .find(|object| object.uid == uid)
        {
            object.picked_at = Some(self.clock);
        }
        Ok(true)
    }
    pub fn validate_world(&mut self, name: &str) -> Result<bool, String> {
        let name = world_name(name)?;
        if self.state != State::WorldSelectReady || self.validation_pending.is_some() {
            return Ok(false);
        }
        self.outgoing.push_back(wire::text_packet(
            3,
            &format!("action|validate_world\nname|{name}\n"),
        ));
        self.validation_pending = Some(name.to_owned());
        self.validation = None;
        Ok(true)
    }
    pub fn join_world(&mut self, name: &str) -> Result<(), String> {
        let name = world_name(name)?;
        // December TX2432 joins a destination directly from a loaded world.
        if self.state != State::WorldSelectReady
            && !(self.profile.modern() && self.state == State::WorldLoaded)
        {
            return Err("world join requires a selector or loaded modern world".into());
        }
        self.reset_for_world_entry();
        self.outgoing.push_back(wire::text_packet(
            3,
            &format!(
                "action|join_request\nname|{name}\n{}",
                if self.profile.modern() {
                    "invitedWorld|0\n"
                } else {
                    ""
                }
            ),
        ));
        self.pending_destination = Some(name.to_owned());
        self.state = State::JoiningWorld;
        self.deadline = Some(self.clock + Duration::from_secs(30));
        Ok(())
    }
    fn reset_for_world_entry(&mut self) {
        self.next_activation = Duration::ZERO;
        self.validation_pending = None;
        self.validation = None;
        self.sounds.clear();
        self.tile_sounds.clear();
        self.positioned_sounds.clear();
        self.talk_bubbles.clear();
        self.tile_texts.clear();
        self.dialog = None;
        self.world = None;
        self.auction = None;
        self.login_prompts.close();
        self.auction_page.enter_world(self.clock);
        self.storage.close();
        self.guide.close();
        self.spawn_position = None;
        self.trade = None;
        self.doors = Default::default();
        self.social = Default::default();
        let dungeon = self.avatars.dungeon.carry();
        self.avatars = crate::avatar::Players::default();
        self.avatars.dungeon = dungeon;
        self.parameter_blocks.clear();
        if !self.profile.modern() {
            self.inventory = crate::inventory::Inventory::default();
        }
        self.pickup_pending.clear();
        self.next_edit = Duration::ZERO;
        self.next_consumable = Duration::ZERO;
        self.next_create = Duration::ZERO;
        self.interaction_hint.clear();
        self.pending.clear();
        self.pending_bytes_upper_bound = 0;
        self.world_entry_error = None;
        self.world_requested = true;
        self.selector_exit_sent = false;
    }
    pub fn world_button(&mut self, target: &str) -> Result<(), String> {
        if self.state != State::WorldSelectReady {
            return Err("world button requires selector".into());
        }
        if target.is_empty()
            || target.len() > 128
            || target.bytes().any(|b| b.is_ascii_control() || b == b'|')
        {
            return Err("invalid world button target".into());
        }
        self.outgoing.push_back(wire::text_packet(
            3,
            &format!("action|world_button\nname|{target}\n"),
        ));
        Ok(())
    }
    /// Windows pause14021df00 and inventory1401ff7ac request callbacks.
    pub fn hud_request(&mut self, action: &str) -> Result<(), String> {
        if self.state != State::WorldLoaded {
            return Err("No world is loaded.".into());
        }
        let id = self.inventory.selected;
        let count = self.inventory.quantity(id);
        let text = match action {
            "respawn" => {
                if self.avatars.local().is_none() {
                    return Ok(());
                }
                "action|respawn\n".into()
            }
            "growid" => {
                if self.has_grow_id {
                    return Err("This player already has a GrowID.".into());
                }
                if self.grow_id_deadline.is_some() {
                    return Ok(());
                }
                // Rewrite feedback policy; the native client waits silently.
                self.grow_id_deadline = Some(self.clock + Duration::from_secs(10));
                "action|growid\n".into()
            }
            "friends" if self.profile.modern() => "action|friends\ndelay|0\n".into(),
            "friends" => "action|friends\n".into(),
            "store" => "action|store\nlocation|bottommenu\n".into(),
            "featured_gems" if self.profile.modern() => {
                "action|storenavigate\nitem|main\nselection|gems_bundle06\n".into()
            }
            "gem_store" => "action|store\nlocation|gem\n".into(),
            "favourite" => {
                let Some(items) = self.items.clone() else {
                    return Ok(());
                };
                match self.inventory.request_favourite(self.clock, &items) {
                    Some(text) => text,
                    None => {
                        // 140769110 plays this when the request is refused.
                        self.queue_sound(b"audio/cant_place_tile.wav", self.clock)?;
                        return Ok(());
                    }
                }
            }
            "drop" | "trash" | "info" => {
                if count == 0 {
                    return Err("Select an item first.".into());
                }
                if action != "info" && matches!(id, 18 | 32) {
                    return Err("This tool cannot be dropped or trashed.".into());
                }
                // 14076db97: a card in play stays in the hand.
                let fighting = self.avatars.local_id.is_some_and(|id| self.avatars.card_battles.contains(id));
                if action == "drop" && fighting && crate::card_battle::is_card(id) {
                    self.queue_sound(b"audio/cant_place_tile.wav", self.clock)?;
                    return Ok(());
                }
                if action == "info" {
                    format!("action|info\n|itemID|{id}\n|count|{count}\n")
                } else {
                    format!("action|{action}\n|itemID|{id}\n")
                }
            }
            _ => return Err("Unknown world action".into()),
        };
        self.outgoing.push_back(wire::text_packet(2, &text));
        Ok(())
    }
    pub fn leave_world(&mut self) -> Result<(), String> {
        if self.state != State::WorldLoaded {
            return Err("no loaded world to leave".into());
        }
        self.request_selector();
        Ok(())
    }
    fn request_selector(&mut self) {
        self.pending_destination = None;
        self.world_requested = false;
        self.selector_exit_sent = true;
        self.outgoing.push_back(wire::text_packet(
            3,
            if self.profile.modern() {
                "action|quit_to_exit"
            } else {
                "action|quit_to_exit\n"
            },
        ));
        self.state = State::AwaitWorldSelect;
        self.world = None;
        self.auction = None;
        self.login_prompts.close();
        self.auction_page.enter_world(self.clock);
        self.storage.close();
        self.guide.close();
        self.spawn_position = None;
        self.trade = None;
        self.doors = Default::default();
        self.social = Default::default();
        self.avatars = crate::avatar::Players::default();
        self.parameter_blocks.clear();
        if !self.profile.modern() {
            self.inventory = crate::inventory::Inventory::default();
        }
        self.pickup_pending.clear();
        self.next_edit = Duration::ZERO;
        self.next_consumable = Duration::ZERO;
        self.next_create = Duration::ZERO;
        self.interaction_hint.clear();
        self.pending.clear();
        self.deadline = Some(self.clock + Duration::from_secs(10));
    }
    // Both sources have already matched the acceptance hash. Move owned
    // storage back into the cache after parsing instead of copying it.
    fn install_items(
        &mut self,
        bytes: std::borrow::Cow<'_, [u8]>,
        expected_hash: u32,
        source: ItemSource,
    ) -> Result<(), String> {
        let database = ItemDatabase::parse_for_profile(&bytes, self.profile)
            .map_err(|error| format!("invalid item database: {error}"))?;
        let info = format!("items validated source={source:?} version={} count={} bytes={}",
            database.version, database.records.len(), bytes.len());
        self.log.event(format_args!("{info}"));
        super::auth::diagnostics::update(&info);
        if source == ItemSource::Downloaded && let Some(config) = &self.updater
            && super::media_job::save_catalog(config,expected_hash,&bytes).is_err() {
            super::auth::diagnostics::record("catalog cache write failed");
        }
        self.state = State::ItemsValidated {
            hash: expected_hash,
            version: database.version,
            count: database.records.len(),
            source,
        };
        self.items = Some(Arc::new(database));
        self.modern_item_hash = expected_hash;
        if self.profile.modern() {
            self.cache = Some(bytes.into_owned());
        }
        self.deadline = None;
        Ok(())
    }
    pub fn begin_media(&mut self, now: Duration) -> Result<(), String> {
        if !matches!(self.state, State::ItemsValidated { .. }) {
            return Err("media validation requires validated items".into());
        }
        self.state = State::CheckingMedia;
        // A separate worker watchdog handles no-progress stalls.
        self.deadline = Some(now + Duration::from_secs(900));
        Ok(())
    }
    pub fn media_ready(&mut self, now: Duration) -> Result<(), String> {
        if self.state != State::CheckingMedia {
            return Err("media completion arrived outside the media gate".into());
        }
        if self.profile.modern() {
            self.modern_media_hash = Some(self.modern_item_hash);
        }
        self.state = State::AwaitWorldSelect;
        // Packet 24 already went out at acceptance (`OnInitialLogonAccepted`).
        self.outgoing.push_back(wire::text_packet(
            2,
            if self.profile.modern() && self.logon_mode > 1 {
                LONG_ENTER_GAME
            } else {
                "action|enter_game\n"
            },
        ));
        self.deadline = Some(now + Duration::from_secs(10));
        Ok(())
    }
    pub fn status(&self) -> String {
        match &self.state {
            State::Connecting => "Connecting to game server...".into(),
            State::AwaitHello => "Connected; waiting for application hello...".into(),
            State::AwaitAcceptance => self
                .server_message
                .clone()
                .unwrap_or("Login sent; waiting for acceptance...".into()),
            State::AwaitItems { .. } => "Login accepted; downloading item database...".into(),
            State::ItemsValidated {
                count,
                version,
                source,
                ..
            } => format!(
                "Item database validated: {count} items, version {version} ({source:?}). Media validation and world entry are next."
            ),
            State::CheckingMedia => "Checking and updating required game files...".into(),
            State::AwaitWorldSelect => {
                "Required files verified; requesting world selection...".into()
            }
            State::WorldSelectReady => "World selection received.".into(),
            State::JoiningWorld => "Requesting world...".into(),
            State::WorldLoaded => "World loaded.".into(),
            State::Disconnected => "Disconnected from game server.".into(),
            State::Failed(error) if self.logon_rejected => {
                self.server_message.clone().unwrap_or_else(|| error.clone())
            }
            State::Failed(error) if error == ADMISSION_TIMEOUT => {
                match self.server_message.as_deref() {
                    Some(message) => format!("{error}. Last server message: {message}"),
                    None => {
                        let phase = if self.redirect_count > 0 { " after transfer" } else { "" };
                        format!("{error}{phase}. {}", self.admission_timeout_detail.unwrap_or(""))
                    }
                }
            }
            State::Failed(error) => error.clone(),
        }
    }
}

/// Game packet 18 as SetAndBroadcastIconState builds it: a 0x38-byte header with type
/// 0x12, the net ID at +4 and the state at +0x2c, sent with SendPacketRaw(4, ...).
pub fn icon_state_packet(net_id: i32, state: i32) -> Vec<u8> {
    let mut b = vec![0; 61];
    b[0] = 4;
    b[4] = 18;
    b[8..12].copy_from_slice(&net_id.to_le_bytes());
    b[48..52].copy_from_slice(&state.to_le_bytes());
    b
}

/// eIconState the local player shows. Native callers (Android 4.13): GenericDialogMenuCreate,
/// StoreMenuCreate and HelpMenuCreate set 2 and their Kill functions 0; OnChatTextChanged sets
/// 1 for text that does not start with '/' or ':', otherwise 0; KillInputChatBar sets 0.
/// The local wall-clock hour (0-23), as Proton GetDateAndTime gives it.
pub fn local_hour() -> u32 {
    #[cfg(windows)]
    {
        // SAFETY: SYSTEMTIME is plain data; GetLocalTime only writes the struct it is given.
        let mut time: windows_sys::Win32::Foundation::SYSTEMTIME = unsafe { std::mem::zeroed() };
        unsafe { windows_sys::Win32::System::SystemInformation::GetLocalTime(&mut time) };
        u32::from(time.wHour)
    }
    #[cfg(not(windows))]
    {
        // No time-zone database here: fall back to UTC.
        let secs = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_secs());
        ((secs / 3600) % 24) as u32
    }
}

pub fn local_icon_state(dialog_open: bool, chat_open: bool, chat_text: &str) -> i32 {
    if dialog_open {
        2
    } else if chat_open && !chat_text.is_empty() && !chat_text.starts_with(['/', ':']) {
        1
    } else {
        0
    }
}

pub fn world_name(name: &str) -> Result<&str, String> {
    let name = name.trim_matches([' ', '\t', '\r', '\n']);
    if name.is_empty()
        || name.len() > 32
        || !name
            .bytes()
            .all(|b| b.is_ascii() && !b.is_ascii_control() && b != b'|')
    {
        return Err("World names need 1..32 printable characters without pipe separators.".into());
    }
    Ok(name)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn avatar_rpc_targeting_corrections_removal_and_delayed_lifecycle() {
        let (world, items, player) = crate::avatar::tests::scene();
        let mut session = Session::new("Probe").unwrap();
        session.state = State::WorldLoaded;
        session.world = Some(world);
        session.items = Some(Arc::new(items));
        session.avatars.local_id = Some(1);
        session.avatars.actors.insert(1, player);
        let mut correction = std::array::from_fn(|_| None);
        correction[0] = Some(Variant::String(b"OnSetPos".to_vec()));
        correction[1] = Some(Variant::Vec2([64., 98.]));
        session
            .pending
            .push((Duration::from_millis(50), 1, correction));
        session.tick(Duration::from_millis(49)).unwrap();
        assert_eq!(session.avatars.local().unwrap().position, [32., 98.]);
        session.tick(Duration::from_millis(50)).unwrap();
        assert_eq!(session.avatars.local().unwrap().position, [64., 98.]);
        let mut remove = std::array::from_fn(|_| None);
        remove[0] = Some(Variant::String(b"OnRemove".to_vec()));
        remove[1] = Some(Variant::String(b"netID|1".to_vec()));
        session.callback(remove).unwrap();
        assert!(session.avatars.local().is_none());
        assert!(session.avatars.actors.is_empty());
        session.state = State::AwaitWorldSelect;
        menu(&mut session);
        assert!(session.pending.is_empty());
    }
    fn menu(s: &mut Session) {
        let mut slots = std::array::from_fn(|_| None);
        slots[0] = Some(Variant::String(b"OnRequestWorldSelectMenu".to_vec()));
        slots[1] = Some(Variant::String(b"default|TEST\n".to_vec()));
        s.callback(slots).unwrap();
    }
    #[test]
    fn validation_is_text_join_is_independent_and_disconnect_clears_requests() {
        let mut s = Session::new("Probe").unwrap();
        assert!(!s.validate_world("TEST").unwrap());
        assert!(s.join_world("TEST").is_err());
        s.state = State::AwaitWorldSelect;
        menu(&mut s);
        assert!(s.validate_world(" TESTs ").unwrap());
        assert_eq!(
            s.take_outgoing().unwrap(),
            wire::text_packet(3, "action|validate_world\nname|TESTs\n")
        );
        assert!(!s.validate_world("NEW").unwrap());
        s.receive(
            &wire::text_packet(3, "action|world_validated\navailable|1\nworld_name|TESTs\n"),
            Duration::ZERO,
        )
        .unwrap();
        assert_eq!(s.validation, Some(("TESTs".into(), 1)));
        assert!(s.validate_world("NEW").unwrap());
        s.take_outgoing();
        s.join_world("NEW").unwrap();
        assert_eq!(
            s.take_outgoing().unwrap(),
            wire::text_packet(3, "action|join_request\nname|NEW\n")
        );
        assert!(s.join_world("NEW").is_err());
        let mut failed = std::array::from_fn(|_| None);
        failed[0] = Some(Variant::String(b"OnFailedToEnterWorld".to_vec()));
        s.callback(failed).unwrap();
        assert_eq!(s.state, State::WorldSelectReady);
        assert!(s.take_outgoing().is_none());
        s.world_button("MENU_TOP").unwrap();
        assert_eq!(
            s.take_outgoing().unwrap(),
            wire::text_packet(3, "action|world_button\nname|MENU_TOP\n")
        );
        assert!(world_name("X|action|quit").is_err());
        assert!(world_name("X\nname|OTHER").is_err());
        assert!(world_name(&"X".repeat(33)).is_err());
        s.disconnected();
        assert!(s.take_outgoing().is_none());
    }
    #[test]
    fn world_commit_requires_join_and_failed_parse_preserves_no_partial_map() {
        let mut s = Session::new("Probe").unwrap();
        s.items = Some(Arc::new(ItemDatabase::parse_network(&fixture()).unwrap()));
        s.state = State::AwaitWorldSelect;
        menu(&mut s);
        let mut extension = 1u16.to_le_bytes().to_vec();
        extension.extend([0; 4]);
        extension.extend(4u16.to_le_bytes());
        extension.extend(b"TEST");
        for _ in 0..3 {
            extension.extend(1u32.to_le_bytes());
        }
        extension.extend([0; 16]);
        let mut packet = vec![0; 60];
        packet[0] = 4;
        packet[4] = 4;
        packet[16] = 8;
        packet[56..60].copy_from_slice(&(extension.len() as u32).to_le_bytes());
        packet.extend(&extension);
        assert!(s.receive(&packet, Duration::ZERO).is_err());
        s.join_world("TEST").unwrap();
        s.take_outgoing();
        let mut bad = packet.clone();
        bad[60] = 255;
        assert!(s.receive(&bad, Duration::ZERO).is_err());
        assert!(s.world.is_none());
        s.receive(&packet, Duration::ZERO).unwrap();
        assert_eq!(s.state, State::WorldLoaded);
        assert_eq!(s.world.as_ref().unwrap().tiles.len(), 1);
        assert!(s.take_outgoing().is_none()); // No unconditional map acknowledgment.
        s.leave_world().unwrap();
        assert_eq!(
            s.take_outgoing().unwrap(),
            wire::text_packet(3, "action|quit_to_exit\n")
        );
        menu(&mut s);
        assert_eq!(s.state, State::WorldSelectReady);
        assert!(s.world.is_none());
    }
    pub fn acceptance(delay: i32) -> Vec<u8> {
        let mut extension = vec![2, 0, 2];
        extension.extend((ACCEPT.len() as u32).to_le_bytes());
        extension.extend(ACCEPT);
        extension.extend([1, 5]);
        extension.extend(123u32.to_le_bytes());
        let mut packet = vec![0; 60];
        packet[0] = 4;
        packet[4] = 1;
        packet[8..12].copy_from_slice(&(-1i32).to_le_bytes());
        packet[16] = 8;
        packet[24..28].copy_from_slice(&delay.to_le_bytes());
        packet[56..60].copy_from_slice(&(extension.len() as u32).to_le_bytes());
        packet.extend(extension);
        packet
    }
    #[test]
    fn login_is_gated_by_transport_then_application_hello() {
        let mut s = Session::new("Probe").unwrap();
        let now = Duration::ZERO;
        s.receive(&[1, 0, 0, 0], now).unwrap();
        assert!(s.take_outgoing().is_none());
        s.connected(now);
        assert_eq!(s.state, State::AwaitHello);
        s.receive(&[1, 0, 0, 0, 0], now).unwrap();
        let login = s.take_outgoing().unwrap();
        assert_eq!(&login[..4], &[2, 0, 0, 0]);
        assert_eq!(wire::field(&login[4..], b"protocol"), Some(&b"63"[..]));
        s.receive(&[1, 0, 0, 0], now).unwrap();
        assert!(s.take_outgoing().is_none());
        s.receive(&acceptance(-1), now).unwrap();
        assert_eq!(s.state, State::AwaitItems { hash: 123 });
        assert_eq!(
            s.take_outgoing().unwrap(),
            wire::text_packet(2, "action|refresh_item_data\n")
        );
        s.tick(Duration::from_secs(100)).unwrap();
        assert!(matches!(s.state, State::Failed(_)));
    }
    #[test]
    fn loopback_enet_connect_without_hello() {
        use crate::network::Connection;
        use rusty_enet::{Host, HostSettings, RangeCoder};
        let socket = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
        let endpoint = socket.local_addr().unwrap();
        let mut server = Host::new(socket, HostSettings {
            checksum: Some(Box::new(rusty_enet::crc32)),
            compressor: Some(Box::new(RangeCoder::new())),
            ..Default::default()
        }).unwrap();
        let mut client = Connection::connect(endpoint, "Probe", None, None).unwrap();
        let start = std::time::Instant::now();
        while client.session.state == State::Connecting && start.elapsed() < Duration::from_secs(3) {
            server.service().unwrap();
            client.poll();
            std::thread::sleep(Duration::from_millis(1));
        }
        assert_eq!(client.session.state, State::AwaitHello);
        client.session.tick(Duration::from_secs(15)).unwrap();
        assert!(matches!(client.session.state, State::Failed(ref e) if e.contains("server hello")));
    }

    #[test]
    fn modern_loopback_hello_reaches_login() {
        use crate::network::{Connection, ConnectionOptions};
        use rusty_enet::{Event, Host, HostSettings, Packet, RangeCoder};
        let socket = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
        let endpoint = socket.local_addr().unwrap();
        let mut server = Host::new(socket, HostSettings {
            checksum: Some(Box::new(rusty_enet::crc32)),
            compressor: Some(Box::new(RangeCoder::new())),
            ..Default::default()
        }).unwrap();
        let options = ConnectionOptions {
            profile: crate::protocol::ProtocolVersion::Modern562,
            ..Default::default()
        };
        let mut client = Connection::connect_with_options(endpoint, "Probe", None, None, options).unwrap();
        let start = std::time::Instant::now();
        let mut sent = false;
        while start.elapsed() < Duration::from_secs(3) {
            match server.service().unwrap() {
                Some(Event::Connect { peer, .. }) => {
                    peer.send(0, &Packet::reliable(vec![1, 0, 0, 0])).unwrap();
                    sent = true;
                }
                Some(Event::Receive { packet, .. }) => {
                    assert!(sent);
                    assert!(packet.data().starts_with(&[2, 0, 0, 0]));
                    assert_eq!(client.session.state, State::AwaitAcceptance);
                    return;
                }
                _ => {}
            }
            client.poll();
            std::thread::sleep(Duration::from_millis(1));
        }
        panic!("local hello sent={sent}, client state={:?}", client.session.state);
    }

    #[test]
    fn delayed_acceptance_disconnect_rejection_and_timeouts() {
        let mut s = Session::new("Probe").unwrap();
        s.connected(Duration::ZERO);
        s.receive(&[1, 0, 0, 0], Duration::ZERO).unwrap();
        s.receive(&acceptance(500), Duration::ZERO).unwrap();
        s.tick(Duration::from_millis(499)).unwrap();
        assert_eq!(s.state, State::AwaitAcceptance);
        s.tick(Duration::from_millis(500)).unwrap();
        assert_eq!(s.state, State::AwaitItems { hash: 123 });
        s.disconnected();
        assert_eq!(s.state, State::Disconnected);
        let mut s = Session::new("Probe").unwrap();
        s.tick(Duration::from_secs(10)).unwrap();
        assert!(matches!(s.state, State::Failed(ref e) if e.contains("ENet connection")));
        let mut s = Session::new("Probe").unwrap();
        s.receive(&wire::text_packet(3, "action|logon_fail\n"), Duration::ZERO)
            .unwrap();
        assert!(matches!(s.state, State::Failed(_)));
        assert!(Session::new("bad\nprotocol|99").is_err());
    }
    fn fixture() -> Vec<u8> {
        let mut bytes = vec![3, 0, 1, 0, 0, 0];
        bytes.extend([0; 65]); // One minimal v3 network record, id zero, empty strings.
        bytes
    }
    fn login(cache: Option<Vec<u8>>, expected: u32) -> Session {
        let mut s = Session::with_cache("Probe", cache).unwrap();
        s.connected(Duration::ZERO);
        s.receive(&[1, 0, 0, 0], Duration::ZERO).unwrap();
        s.take_outgoing().unwrap();
        let mut accepted = acceptance(-1);
        let end = accepted.len();
        accepted[end - 4..].copy_from_slice(&expected.to_le_bytes());
        s.receive(&accepted, Duration::ZERO).unwrap();
        s
    }
    fn update(bytes: &[u8]) -> Vec<u8> {
        let mut packet = vec![0; 60];
        packet[0] = 4;
        packet[4] = 16;
        packet[16] = 8;
        packet[56..60].copy_from_slice(&(bytes.len() as u32).to_le_bytes());
        packet.extend(bytes);
        packet
    }
    #[test]
    fn matching_cache_validates_without_refresh_or_enter_game() {
        let bytes = fixture();
        let hash = items::hash(&bytes);
        let mut s = login(Some(bytes), hash);
        assert!(matches!(
            s.state,
            State::ItemsValidated {
                count: 1,
                version: 3,
                source: ItemSource::Cached,
                ..
            }
        ));
        assert_eq!(s.items.as_ref().unwrap().records.len(), 1);
        assert!(s.take_outgoing().is_none());
        s.tick(Duration::from_secs(100)).unwrap();
        assert!(matches!(s.state, State::ItemsValidated { .. }));
    }
    #[test]
    fn stale_cache_refreshes_once_and_download_is_atomic() {
        let bytes = fixture();
        let hash = items::hash(&bytes);
        let mut s = login(Some(vec![99]), hash);
        assert_eq!(
            s.take_outgoing().unwrap(),
            wire::text_packet(2, "action|refresh_item_data\n")
        );
        assert!(s.take_outgoing().is_none());
        let mut corrupt = bytes.clone();
        corrupt[10] ^= 1;
        assert!(s.receive(&update(&corrupt), Duration::ZERO).is_err());
        assert!(s.items.is_none());
        assert!(matches!(s.state, State::AwaitItems { .. }));
        s.receive(&update(&bytes), Duration::ZERO).unwrap();
        assert!(matches!(
            s.state,
            State::ItemsValidated {
                count: 1,
                version: 3,
                source: ItemSource::Downloaded,
                ..
            }
        ));
        assert!(s.take_outgoing().is_none()); // Media completion is separate.
        assert!(s.receive(&update(&bytes), Duration::ZERO).is_err());
    }
    #[test]
    fn matching_hash_does_not_make_malformed_database_valid() {
        let bytes = vec![3, 0, 1, 0, 0, 0]; // Missing advertised record.
        let mut s = login(None, items::hash(&bytes));
        s.take_outgoing();
        assert!(s.receive(&update(&bytes), Duration::ZERO).is_err());
        assert!(s.items.is_none());
        let mut s = Session::with_cache("Probe", Some(bytes.clone())).unwrap();
        s.state = State::AwaitAcceptance;
        let mut accepted = acceptance(-1);
        let end = accepted.len();
        accepted[end - 4..].copy_from_slice(&items::hash(&bytes).to_le_bytes());
        assert!(s.receive(&accepted, Duration::ZERO).is_err());
        assert!(s.items.is_none());
    }
    #[test]
    fn media_gate_sends_enter_once_then_accepts_world_select_callback() {
        let bytes = fixture();
        let mut s = login(Some(bytes.clone()), items::hash(&bytes));
        assert!(s.media_ready(Duration::ZERO).is_err());
        s.begin_media(Duration::ZERO).unwrap();
        assert!(s.take_outgoing().is_none());
        // Premature server callbacks cannot skip validation.
        let mut slots = std::array::from_fn(|_| None);
        slots[0] = Some(Variant::String(b"OnRequestWorldSelectMenu".to_vec()));
        slots[1] = Some(Variant::String(b"default|TEST\n".to_vec()));
        s.callback(slots.clone()).unwrap();
        assert_eq!(s.state, State::CheckingMedia);
        assert!(s.world_select.is_none());
        s.media_ready(Duration::from_secs(1)).unwrap();
        assert_eq!(
            s.take_outgoing().unwrap(),
            wire::text_packet(2, "action|enter_game\n")
        );
        assert!(s.take_outgoing().is_none());
        assert!(s.media_ready(Duration::from_secs(2)).is_err());
        s.callback(slots).unwrap();
        assert_eq!(s.state, State::WorldSelectReady);
        assert_eq!(s.world_select.as_deref(), Some(&b"default|TEST\n"[..]));
        s.tick(Duration::from_secs(1000)).unwrap();
        assert_eq!(s.state, State::WorldSelectReady);
    }
    #[test]
    fn media_gate_has_a_hard_limit_independent_of_confirmation() {
        let bytes = fixture();
        let mut s = login(Some(bytes.clone()), items::hash(&bytes));
        s.begin_media(Duration::ZERO).unwrap();
        s.tick(Duration::from_secs(121)).unwrap();
        assert_eq!(s.state,State::CheckingMedia);
        s.tick(Duration::from_secs(900)).unwrap();
        assert!(matches!(s.state,State::Failed(_)));
        assert!(s.media_ready(Duration::from_secs(901)).is_err());
    }
    #[test]
    fn cancelled_or_failed_media_never_enters_game() {
        let bytes = fixture();
        for disconnected in [true, false] {
            let mut s = login(Some(bytes.clone()), items::hash(&bytes));
            s.begin_media(Duration::ZERO).unwrap();
            if disconnected {
                s.disconnected();
            } else {
                s.fail("bad media hash");
            }
            assert!(s.media_ready(Duration::ZERO).is_err());
            assert!(s.take_outgoing().is_none());
        }
    }
}

pub(super) enum Rejection { Expired, Rejected }

/// Keeps a rejected world map in this user's own LocalAppData for offline
/// diagnosis. Maps can contain world and player names, so the files stay
/// private and are never uploaded or committed.
fn save_rejected_map(bytes: &[u8]) {
    if cfg!(test) {
        return;
    }
    let dir = crate::storage::root().join("logs/rejected-maps");
    let ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis();
    if std::fs::create_dir_all(&dir).is_ok() {
        let _ = std::fs::write(dir.join(format!("map-{ms}.bin")), bytes);
    }
}

/// Shows a particle a pet or a pet battle made.
fn show_puff(effects: &mut crate::interaction_effects::InteractionEffects, puff: crate::pets::Puff, hit: i32) {
    let (angle, value, value2) = (puff.angle, puff.value, puff.value2);
    match puff.kind {
        1 => _ = effects.emit_native_particle_scaled(1, puff.at, 0., value),
        5 | 6 => effects.emit_emote(puff.kind, puff.at, angle, value),
        kind => _ = effects.native.add(kind, puff.at, crate::particles::Add { angle, value, value2, hit }),
    }
}

/// Losing an effect is preferable to unbounded growth while audio is off.
fn queue_at(
    queue: &mut VecDeque<crate::sound::PositionedSound>,
    file: impl Into<std::borrow::Cow<'static, str>>,
    at: [f32; 2],
) {
    if queue.len() < 64 {
        queue.push_back(crate::sound::PositionedSound { file: file.into(), at });
    }
}

/// A numeric callback argument as the native `m_as_uint32s[0]` read; a missing slot is 0
/// (Variant::Set(0) on TYPE_UNUSED). Floats convert by value.
fn variant_u32(slot: &Option<Variant>) -> u32 {
    match slot {
        Some(Variant::UInt(v)) => *v,
        Some(Variant::Int(v)) => *v as u32,
        Some(Variant::Float(v)) => *v as i64 as u32,
        Some(Variant::UInt64(v)) => *v as u32,
        _ => 0,
    }
}

/// The block at `at` as the hit effects need it.
fn struck(
    items: &crate::items::ItemDatabase,
    tile: &crate::world::Tile,
    at: [i32; 2],
) -> crate::weapon_feedback::Struck {
    crate::weapon_feedback::Struck {
        foreground: tile.foreground,
        background: tile.background,
        flags: tile.flags,
        pinata: items
            .records
            .get(tile.foreground as usize)
            .is_some_and(|item| item.action == crate::weapon_feedback::PINATA),
        at: at.map(|v| v as f32 * 32. + 16.),
    }
}

/// Plays what a worn item's file does when its owner damages or destroys this tile.
/// Returns whether the ordinary puff of a known avatar follows.
fn hit_with_clothes(
    avatars: &mut crate::avatar::Players,
    items: &crate::items::ItemDatabase,
    net_id: i32,
    struck: &crate::weapon_feedback::Struck,
    destroyed: bool,
    now: Duration,
) -> bool {
    let Some(player) = avatars.actors.get_mut(&net_id) else { return false };
    let mut wardrobe = std::mem::take(&mut player.wardrobe);
    let aimed = if struck.foreground != 0 { struck.foreground } else { struck.background };
    let scene = crate::clothing_render::Scene { ms: now.as_millis() as u64, aimed, ..Default::default() };
    let ordinary = wardrobe.hit_tile(player, items, &scene, struck.at, destroyed);
    for (kind, at) in wardrobe.take_particles() {
        avatars.effects.native.add(kind, at, Default::default());
    }
    player.v2.append(wardrobe.take_effects());
    player.wardrobe = wardrobe;
    ordinary
}
