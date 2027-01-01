//! Capture-driven 5.62 session extensions. Authentication templates are caller supplied,
//! never copied from historical recordings. Unrecovered rules remain explicit errors.
use super::*;
use std::net::{IpAddr, SocketAddr};

// Values observed in the working 5.62 reference transfer login. These are
// client metadata, not account or consent choices.
// fz/zf rule (confirmed for 5.63, 0x140814040 / 0x14081628d): fz is the size of
// Growtopia.exe and zf the no-NUL HashString (`official_login::hash_bytes`) of its
// bytes, computed by docs/evidence/5.43-audit-5.63-check/networking/fz-zf.py. They
// change with every client build and MUST be recomputed after each client update.
// Still the 5.62 values: the 5.63 check computed fz 21217272 / zf -1139911950 from
// the installed executable at the dump's module path, but could not tie that file to
// a proven 5.63 build (the packed EXE cannot be byte-matched to the dump).
const TRANSFER_FZ: i32 = 47_142_936;
const TRANSFER_CBITS: i32 = 1_536;
const TRANSFER_ZF: i32 = -821_693_372;
const TRANSFER_FHASH: i32 = -716_928_004;

pub struct Redirect {
    pub endpoint: SocketAddr,
    token: Option<u32>,
    user: i32,
    lmode: i32,
    uuid: Option<String>,
    door: String,
    name: Option<String>,
}
/// Stable per-session device values used by the modern transfer login.
/// The reference client keeps these across a server redirect; a new session
/// creates a new identity, matching a fresh client launch.
#[derive(Default)]
pub(super) struct DeviceIdentity {
    pub mac: String,
    pub hash: i32,
    pub hash2: i32,
    pub wk: String,
    pub rid: String,
}
impl DeviceIdentity {
    pub(super) fn generate() -> Self {
        let mac = random_mac();
        let hash = crate::network::official_login::hash_string(&format!("{mac}RT"));
        let hash2 = crate::network::official_login::hash_string(&format!("{}RT", random_hex(16)));
        Self {
            wk: random_hex(32),
            rid: crate::network::official_login::make_rid(),
            mac,
            hash,
            hash2,
        }
    }
}
fn random_bytes(count: usize) -> Vec<u8> {
    let mut state = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos() as u64
        ^ (std::process::id() as u64).rotate_left(23);
    (0..count)
        .map(|_| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            (state >> 32) as u8
        })
        .collect()
}
fn random_hex(count: usize) -> String {
    random_bytes(count)
        .iter()
        .map(|byte| format!("{:X}", byte & 0xf))
        .collect()
}
fn random_mac() -> String {
    let bytes = random_bytes(5);
    format!(
        "02:{:02X}:{:02X}:{:02X}:{:02X}:{:02X}",
        bytes[0], bytes[1], bytes[2], bytes[3], bytes[4]
    )
}
#[derive(Debug, Clone)]
pub struct SoundEvent {
    pub file: String,
    pub at: Duration,
}
#[derive(Debug, Clone)]
pub struct TalkBubble {
    pub actor: i32,
    pub text: String,
    pub started: Duration,
    pub expires: Duration,
    pub flags: [u32; 2],
    /// Sent as "player_chat=": somebody's own words.
    pub chat: bool,
}
/// What `Canvas::talk_bubble` draws: the messages of one speaker, oldest first.
#[derive(Debug, Clone, PartialEq)]
pub struct Bubble {
    pub items: Vec<String>,
    pub chat: bool,
    pub style: u32,
    pub alpha: f32,
}

fn set_field(text: &str, key: &str, value: &str) -> String {
    let mut found = false;
    let mut output = String::new();
    for line in text.lines() {
        if line.split_once('|').is_some_and(|(k, _)| k == key) {
            if !found {
                output.push_str(&format!("{key}|{value}\n"));
                found = true;
            }
        } else {
            output.push_str(line);
            output.push('\n');
        }
    }
    if !found {
        output.push_str(&format!("{key}|{value}\n"));
    }
    output
}
/// Packet-24 parm1: the space-separated app names of acceptance slot 4, summed as
/// `HashString(name, 0)` without the NUL step, mod 2^32. An empty token ends the list.
pub(super) fn app_check_sum(list: &[u8]) -> u32 {
    list.split(|&b| b == b' ')
        .take_while(|name| !name.is_empty())
        .fold(0u32, |sum, name| {
            sum.wrapping_add(crate::network::official_login::hash_bytes(name))
        })
}
/// The 0x38-byte packet: type 0x18, destNetID (+4) -1 because `IsAppInstalled`
/// (0x1405ba9d0) always returns false on Windows, parm1 (+0x14) the slot-4 sum.
pub(super) fn app_check_packet(list: &[u8]) -> Vec<u8> {
    let mut packet = crate::interaction::request(24, app_check_sum(list), [0., 0.], [0, 0]);
    packet[8..12].copy_from_slice(&(-1i32).to_le_bytes());
    packet
}
fn remove_field(text: &str, key: &str) -> String {
    text.lines()
        .filter(|line| line.split_once('|').is_none_or(|(k, _)| k != key))
        .map(|line| format!("{line}\n"))
        .collect()
}
fn int(value: &Option<Variant>) -> Result<i32, String> {
    match value {
        Some(Variant::Int(n)) => Ok(*n),
        Some(Variant::UInt(n)) => Ok(*n as i32),
        _ => Err("modern callback requires integer argument".into()),
    }
}

/// Text over a tile: TextManager::AddTextByTile (5.43 140ab15b0, 5.63 14044a1a0).
#[derive(Debug, Clone)]
pub struct TileText {
    pub tile: [i32; 2],
    pub text: &'static str,
    pub started: Duration,
    pub expires: Duration,
}

/// TextObject::OnRender (5.43 140ab2b70, 1402a4e2c -> 14009186c): 300 ms in, 1 s out.
/// Nothing is drawn below 10 percent.
fn fade(now: Duration, start: Duration, end: Duration) -> Option<f32> {
    let remaining = end.saturating_sub(now).as_secs_f32();
    let alpha = if remaining < 1.0 {
        remaining
    } else {
        (now.saturating_sub(start).as_secs_f32() / 0.3).min(1.0)
    };
    (alpha >= 0.1).then_some(alpha)
}

impl Session {
    /// The touch, seed and pickup messages (5.63 14057d03b, 14055358a, 140553649) leave an
    /// existing text on the tile alone and use timing 2: 2000 ms (TextItem::GetTiming
    /// 14044b430). They are not billboards, so they hang from the tile's top centre.
    pub(super) fn add_tile_text(&mut self, tile: [i32; 2], text: &'static str) {
        if self.tile_texts.iter().all(|t| t.tile != tile) {
            self.tile_texts.push(TileText {
                tile,
                text,
                started: self.clock,
                expires: self.clock + Duration::from_millis(2000),
            });
        }
    }
    pub fn visible_tile_texts(&self) -> impl Iterator<Item = ([i32; 2], Bubble)> + '_ {
        self.tile_texts.iter().filter_map(|t| {
            let alpha = fade(self.clock, t.started, t.expires)?;
            Some((t.tile, Bubble { items: vec![t.text.into()], chat: false, style: 0, alpha }))
        })
    }
    /// TextManager::AddText (5.43 140ab13d0) with [render style, replace].
    pub(super) fn push_bubble(&mut self, actor: i32, text: String, flags: [u32; 2]) {
        self.push_talk(actor, text, flags, false);
    }
    pub(super) fn push_talk(&mut self, actor: i32, text: String, flags: [u32; 2], chat: bool) {
        // 5.43 `TalkBubbleCommon` 140bcfaa0.
        let text = self.emoticons.convert(&text);
        // Windows 1402a4cfc appends up to four entries. 1402a4c88 replaces.
        let mut started = self.clock;
        if flags[1] != 0 {
            if let Some(prev) =
                self.talk_bubbles.iter().rev().find(|b| b.actor == actor && b.expires > self.clock)
            {
                started = prev.started;
            }
            self.talk_bubbles.retain(|b| b.actor != actor);
        } else if self.talk_bubbles.iter().filter(|b| b.actor == actor).count() >= 4
            && let Some(i) = self.talk_bubbles.iter().position(|b| b.actor == actor)
        {
            self.talk_bubbles.remove(i);
        }
        // `TextItem::GetTiming` 14044b430 counts the text without its colour codes, but with
        // the "player_chat=" in front of chat.
        let mut length = if chat { 12 } else { 0 };
        let mut bytes = text.bytes();
        while let Some(b) = bytes.next() {
            if b == b'`' {
                bytes.next();
            } else {
                length += 1;
            }
        }
        let lifetime = Duration::from_millis(4000.max(90 * length));
        if self.talk_bubbles.len() >= 32 {
            self.talk_bubbles.pop_front();
        }
        self.talk_bubbles.push_back(TalkBubble {
            actor,
            text,
            started,
            expires: self.clock + lifetime,
            flags,
            chat,
        });
    }
    pub fn visible_bubbles(&self) -> impl Iterator<Item = (i32, Bubble)> + '_ {
        self.talk_bubbles
            .iter()
            .enumerate()
            .filter_map(move |(i, last)| {
                if self
                    .talk_bubbles
                    .iter()
                    .skip(i + 1)
                    .any(|b| b.actor == last.actor)
                {
                    return None;
                }
                let mut start = last.started;
                let mut end = last.expires;
                let (mut items, mut chat) = (Vec::new(), false);
                for b in self.talk_bubbles.iter().filter(|b| b.actor == last.actor) {
                    start = start.min(b.started);
                    end = end.max(b.expires);
                    chat |= b.chat;
                    items.push(b.text.clone());
                }
                let alpha = fade(self.clock, start, end)?;
                Some((last.actor, Bubble { items, chat, style: last.flags[0], alpha }))
            })
    }

    /// Game packet 24 (app check) from 5.63 `OnInitialLogonAccepted` (0x140b08360),
    /// sent on every accept right after `ConnectOnLogonAccepted`. Nothing is sent
    /// unless acceptance slot 4 is a string (0x140b085b9).
    pub(super) fn send_app_check(&mut self, slots: &[Option<Variant>; 7]) {
        if let Some(Variant::String(list)) = &slots[4] {
            self.outgoing.push_back(app_check_packet(list));
        }
    }
    pub fn has_redirect(&self) -> bool {
        self.redirect.is_some()
    }
    pub(super) fn login_text(&self) -> Result<String, String> {
        let default = format!(
            "requestedName|{}\nprotocol|{}\ngame_version|{}\ncountry|us\n",
            self.name,
            self.profile.number(),
            self.profile.version()
        );
        if !self.profile.modern() {
            let mut text = match &self.options.grow_id {
                Some((name, password)) => {
                    format!("tankIDName|{name}\ntankIDPass|{password}\n{default}")
                }
                None => default,
            };
            // Observed native guest login also carries the local consent records
            // and the endpoint meta value. Machine/executable hashes stay unported.
            if let Some(age) = self.options.player_age {
                text.push_str(&format!("player_age|{age}\n"));
            }
            if let Some(gdpr) = self.options.gdpr {
                text.push_str(&format!("GDPR|{gdpr}\n"));
            }
            if let Some(meta) = &self.options.meta {
                text.push_str(&format!("meta|{meta}\n"));
            }
            return Ok(text);
        }
        let Some(route) = &self.transfer else {
            if let Some(session) = &self.options.auth_session {
                // Captured 5.62 initial token packet: protocol, ltoken,
                // platformID and adc, with no game_version or requestedName.
                // platformID is `GetEmulatedPlatformID`,`Is64BitWindows`,"1": 5.63 token
                // builder 0x140811990 and dump data give 0,1,1 (5.59 native capture agrees).
                return Ok(format!(
                    "protocol|{}\nltoken|{}\nplatformID|0,1,1\nadc|0\n",
                    self.profile.number(),
                    session.token.as_str()
                ));
            }
            let Some(initial) = &self.options.login else {
                return Ok(default);
            };
            let mut text = set_field(initial, "protocol", &self.profile.number().to_string());
            // Initial token-only packets omit game_version.
            if wire::field(initial.as_bytes(), b"game_version").is_some() {
                text = set_field(&text, "game_version", self.profile.version());
            }
            return Ok(text);
        };
        use crate::network::config::TransferSource;
        let source = self.options.transfer_source()?;
        if let TransferSource::Account(session) = source {
            let account_name = route
                .name
                .as_deref()
                .filter(|name| !name.is_empty())
                .unwrap_or(&session.account.name);
            // 5.63 transfer builder 0x140812790 writes user and token only when
            // nonzero (0x140812ada, 0x140812cfb) and UUIDToken and doorID only when
            // non-empty (0x140812f1e, 0x1408130d8). No -1/0 placeholders.
            let mut ids = String::new();
            if route.user != 0 {
                ids.push_str(&format!("user|{}\n", route.user));
            }
            if let Some(token) = route.token.filter(|&token| token != 0) {
                ids.push_str(&format!("token|{token}\n"));
            }
            if let Some(uuid) = route.uuid.as_deref().filter(|uuid| !uuid.is_empty()) {
                ids.push_str(&format!("UUIDToken|{uuid}\n"));
            }
            if !route.door.is_empty() {
                ids.push_str(&format!("doorID|{}\n", route.door));
            }
            let meta = self.options.meta.as_deref().unwrap_or("");
            let age = self.options.player_age.unwrap_or(22);
            let gdpr = self.options.gdpr.unwrap_or(1);
            let protocol = self.profile.number().to_string();
            let version = self.profile.version();
            let klv = crate::network::official_login::klv(
                version,
                &protocol,
                &self.device.rid,
                self.device.hash,
            );
            // Field order and shape follow the working reference RedirectPacket.
            return Ok(format!(
                "tankIDName|{account_name}\ntankIDPass|\nrequestedName|\nf|1\nprotocol|{protocol}\ngame_version|{version}\nfz|{TRANSFER_FZ}\ncbits|{TRANSFER_CBITS}\nplayer_age|{age}\nGDPR|{gdpr}\nFCMToken|\ncategory|_-5100\ntotalPlaytime|0\nklv|{klv}\nhash2|{}\nmeta|{meta}\nfhash|{TRANSFER_FHASH}\nrid|{}\nplatformID|0,1,1\ndeviceVersion|0\ncountry|ma\nhash|{}\nmac|{}\nwk|{}\nzf|{TRANSFER_ZF}\nlmode|{}\n{ids}aat|2\n",
                self.device.hash2,
                self.device.rid,
                self.device.hash,
                self.device.mac,
                self.device.wk,
                route.lmode,
            ));
        }
        let mut text = if let TransferSource::Template(template) = source {
            template.to_owned()
        } else {
            format!(
                "requestedName|{}\nprotocol|{}\ngame_version|{}\nuser|{}\nf|1\n",
                self.name,
                self.profile.number(),
                self.profile.version(),
                route.user
            )
        };
        text = set_field(&text, "protocol", &self.profile.number().to_string());
        text = set_field(&text, "game_version", self.profile.version());
        text = if route.user != 0 {
            set_field(&text, "user", &route.user.to_string())
        } else {
            remove_field(&text, "user")
        };
        text = set_field(&text, "f", "1");
        text = set_field(&text, "requestedName", "");
        text = set_field(&text, "tankIDPass", "");
        if let Some(token) = route.token.filter(|&token| token != 0) {
            text = set_field(&text, "token", &token.to_string());
        }
        if let Some(uuid) = &route.uuid {
            text = set_field(&text, "UUIDToken", uuid);
        }
        text = set_field(&text, "tankIDName", route.name.as_deref().unwrap_or(""));
        if !route.door.is_empty() {
            text = set_field(&text, "doorID", &route.door);
        } else {
            text = remove_field(&text, "doorID");
        }
        Ok(text)
    }
    pub fn take_redirect(&mut self) -> Option<SocketAddr> {
        let route = self.redirect.take()?;
        let endpoint = route.endpoint;
        if self.transfer.is_some() {
            // -1 means retain the previous authentication token/UUID, as all three
            // subsequent captured transfers do. No historical secrets are embedded.
            let old = self.transfer.as_ref().unwrap();
            let token = route.token.or(old.token);
            let uuid = route.uuid.clone().or_else(|| old.uuid.clone());
            self.transfer = Some(Redirect {
                token,
                uuid,
                ..route
            });
        } else {
            self.transfer = Some(route);
        }
        self.redirect_count += 1;
        // Login notices belong to the server that sent them.
        self.server_message = None;
        self.logon_rejected = false;
        self.confirmed_account = None;
        self.account_update = None;
        self.has_grow_id = false;
        self.grow_id_deadline = None;
        self.world_select = None;
        self.cdn = None;
        self.interaction_hint.clear();
        self.admission_timeout_detail = None;
        self.admission = Default::default();
        // 5.63 `OnSendToServer` writes slot 5 to logonMode (+0xf0, 0x140b0bb09).
        // The new connection is not logged on until its own acceptance.
        self.logon_mode = self.transfer.as_ref().map_or(0, |route| route.lmode);
        self.logged_on = false;
        self.trade = None;
        self.world = None;
        self.auction = None;
        self.spawn_position = None;
        self.doors = Default::default();
        self.social = Default::default();
        let wotd_coin = self.avatars.wotd_coin;
        self.avatars = crate::avatar::Players::default();
        self.avatars.wotd_coin = wotd_coin;
        self.pending.clear();
        self.dialog = None;
        self.pickup_pending.clear();
        self.next_edit = Duration::ZERO;
        self.next_consumable = Duration::ZERO;
        self.validation_pending = None;
        self.validation = None;
        self.talk_bubbles.clear();
        self.sounds.clear();
        self.parameter_blocks.clear();
        self.state = State::Connecting;
        self.deadline = Some(self.clock + Duration::from_secs(10));
        Some(endpoint)
    }
    pub(super) fn modern_callback(
        &mut self,
        net_id: i32,
        slots: &[Option<Variant>; 7],
    ) -> Result<bool, String> {
        let Some(Variant::String(name)) = &slots[0] else {
            return Ok(false);
        };
        // Windows2.994 also registers OnTalkBubble at1401ad2ec.
        if !self.profile.modern() && name != b"OnTalkBubble" {
            return Ok(false);
        }
        match name.as_slice() {
            b"OnSendToServer" => {
                if self.redirect_count >= 32 {
                    return Err("too many server transfers in one session".into());
                }
                let port = u16::try_from(int(&slots[1])?).map_err(|_| "invalid transfer port")?;
                let token = int(&slots[2])?;
                let user = int(&slots[3])?;
                let Some(Variant::String(route)) = &slots[4] else {
                    return Err("transfer route missing".into());
                };
                let route =
                    std::str::from_utf8(route).map_err(|_| "invalid transfer route encoding")?;
                let parts: Vec<_> = route.split('|').collect();
                if !(1..=3).contains(&parts.len())
                    || route.len() > 2048
                    || route.chars().any(char::is_control)
                {
                    return Err("invalid transfer route".into());
                }
                let ip: IpAddr = parts[0]
                    .parse()
                    .map_err(|_| "transfer host must be a literal IP address")?;
                if port == 0
                    || ip.is_unspecified()
                    || ip.is_multicast()
                    || (!crate::network::is_private_ip(ip) && !self.options.transport.permits_public())
                {
                    return Err("invalid or non-private transfer endpoint".into());
                }
                let uuid = parts
                    .get(2)
                    .filter(|v| **v != "-1" && !v.is_empty())
                    .map(|s| s.to_string());
                let name = match &slots[6] {
                    Some(Variant::String(n)) => Some(
                        String::from_utf8(n.clone()).map_err(|_| "invalid transfer player name")?,
                    ),
                    None => None,
                    _ => return Err("invalid transfer player name argument".into()),
                };
                let lmode = if slots[5].is_none() { 0 } else { int(&slots[5])? };
                self.redirect = Some(Redirect {
                    endpoint: SocketAddr::new(ip, port),
                    token: (token != -1).then_some(token as u32),
                    user,
                    lmode,
                    uuid,
                    door: parts.get(1).unwrap_or(&"").to_string(),
                    name,
                });
                self.outgoing
                    .push_back(crate::interaction::request(26, 0, [0., 0.], [0, 0]));
            }
            // `OnlineGameController`, 5.63 140b0d2c0, 140b0d490 and 140b0dad0.
            b"OnSetPearl" => {
                self.pearls = match slots[1] {
                    Some(Variant::UInt(v)) => v.into(),
                    Some(Variant::Int(v)) => v.max(0) as u64,
                    Some(Variant::UInt64(v)) => v,
                    _ => 0,
                };
            }
            b"ShowPearlCurrency" => self.shows_pearls = true,
            b"HidePearlCurrency" => self.shows_pearls = false,
            b"OnSetBux" => {
                self.gems = match slots[1] {
                    Some(Variant::UInt64(v)) => v,
                    Some(Variant::UInt(v)) => v as u64,
                    _ => return Err("modern balance requires unsigned integer projection".into()),
                };
                let jump = match slots[2] {
                    Some(Variant::Int(v)) => v != 0,
                    Some(Variant::UInt(v)) => v != 0,
                    _ => false,
                };
                self.gem_counter.balance_set(self.gems, jump);
                // 5.63 14055eaa0: a game supporter, whose inventory recycles instead of trashing.
                self.inventory.supporter = match slots[3] {
                    Some(Variant::Int(v)) => v != 0,
                    Some(Variant::UInt(v)) => v != 0,
                    _ => false,
                };
                // Seconds since midnight on the server; a missing value counts as 0.
                let seconds = match slots[4] {
                    Some(Variant::Vec3([seconds, ..])) => seconds,
                    _ => 0.,
                };
                self.server.clock.set(seconds, self.clock);
                bump(&mut self.scene_revision);
            }
            b"OnPlanterActivated" => {
                // 5.63 14055c360: list elements 0..=2 -> GameLogic+0xdc, +0xe0, +0xe4.
                for (slot, value) in self.planter.iter_mut().enumerate() {
                    *value = match slots[slot + 1] {
                        Some(Variant::UInt(v)) => v,
                        Some(Variant::Int(v)) => v as u32,
                        _ => 0,
                    };
                }
            }
            b"OnMagicCompassTrackingItemIDChanged" => {
                // 5.63 14055b410: list element 0 (an unset variant reads as 0) -> GameLogic+0xe8.
                self.magic_compass_item = match slots[1] {
                    Some(Variant::UInt(v)) => v,
                    Some(Variant::Int(v)) => v as u32,
                    _ => 0,
                };
            }
            b"OnChangeSkin" => {
                let color = match slots[1] {
                    Some(Variant::UInt(v)) => v,
                    Some(Variant::Int(v)) => v as u32,
                    _ => return Err("skin color needs uint32".into()),
                };
                if let Some(player) = self.avatars.actors.get_mut(&net_id) {
                    player.skin = color;
                }
            }
            b"OnTalkBubble" => {
                let actor = int(&slots[1])?;
                if !self.avatars.actors.contains_key(&actor) {
                    return Ok(true);
                }
                let Some(Variant::String(text)) = &slots[2] else {
                    return Err("talk bubble needs text".into());
                };
                let flag = |value: &Option<Variant>| {
                    if value.is_none() && !self.profile.modern() {
                        Ok(0)
                    } else {
                        int(value).map(|v| v as u32)
                    }
                };
                // December RX81 and RX2516 omit the queue flag.
                let flags = [
                    flag(&slots[3])?,
                    if slots[4].is_none() {
                        0
                    } else {
                        flag(&slots[4])?
                    },
                ];
                let chat = text.windows(12).any(|w| w == b"player_chat=");
                let system = crate::swear_filter::is_system(text);
                let text = if self.profile.modern() {
                    social::chat_text(text)
                } else {
                    text.as_slice()
                };
                // 1401ad2ec reads the smiley before it adds the bubble.
                if let Some(player) = self.avatars.actors.get_mut(&actor) {
                    player.pose.speak_for(text, self.profile.number());
                }
                let text: String = String::from_utf8_lossy(text).chars().take(2048).collect();
                if text.is_empty() {
                    return Ok(true);
                }
                // 5.63 TalkBubbleCommon 14056d660: first the emoticons, then the swear filter.
                let text = self.filtered(&self.emoticons.convert(&text), system);
                self.push_talk(actor, text, flags, chat);
            }
            b"OnPlayPositioned" => {
                let Some(Variant::String(file)) = &slots[1] else {
                    return Err("positioned sound needs filename".into());
                };
                // 5.63 plays it where that avatar stands.
                let at = self.avatars.actors.get(&net_id).map(|p| p.position);
                if let Some(at) = at {
                    let file = audio_path(file)?.to_owned();
                    self.play_at(file, at);
                } else {
                    self.queue_sound(file, self.clock)?;
                }
            }
            b"OnDialogRequestRML" if matches!(&slots[1],Some(Variant::String(route)) if route==b"show_seed_diary_ui") =>
            {
                // RX885 supplies a route only. Use local controls until the layout is known.
                self.dialog=Some(crate::dialog::Dialog::parse_for_profile(
                    b"add_label|big|Seed Diary|left|\nadd_textbox|Plant seeds and try splicing two different seeds to discover new items.|left|\nend_dialog|seed_diary_tutorial|Close|Done|\n",
                    self.profile)?);
                bump(&mut self.dialog_revision);
            }
            // DialogController::OnDialogRequestRML 5.63 `140b4b2f0`.
            b"OnDialogRequestRML" => {
                use crate::auction::{Route, Window, route, unknown_reply};
                let Some(Variant::String(name)) = &slots[1] else {
                    return Err("window request needs a name".into());
                };
                match route(name) {
                    _ if self.dialog_open() => {}
                    Route::Setup | Route::Bid => {
                        let user = self.avatars.local().and_then(|p| p.user_id);
                        self.auction_scroll = Default::default();
                        self.auction = self.world.as_ref().and_then(|world| Window::open(name, world, user));
                        bump(&mut self.dialog_revision);
                    }
                    Route::Unknown => {
                        self.outgoing.text(&unknown_reply(name));
                    }
                    Route::Other if name.starts_with(b"show_world_lock_storage") => {
                        let todo = self.storage.open(name);
                        self.storage_do(todo);
                    }
                    Route::Other => self.log.event(format_args!(
                        "window {:?} is not available",
                        String::from_utf8_lossy(name)
                    )),
                }
            }
            b"OnActiveAuctionUpdate" => {
                if let (Some(crate::auction::Window::Bid(bid)), Some(Variant::String(text))) =
                    (&mut self.auction, &slots[1])
                {
                    if let Err(error) = bid.update(text, self.world.as_ref()) {
                        self.log.event(format_args!("auction update ignored: {error}"));
                    }
                    bump(&mut self.scene_revision);
                }
                // Also kept with the other server calls.
                return Ok(false);
            }
            // Registered at 5.63 `1405587eb` with handler `14055c3e0`, which is a bare RET:
            // the Windows client draws no level-up banner.
            b"OnPlayerLeveledUp" => {}
            // Registered at 5.63 `1405588xx`; both refresh the inventory and FAV label.
            b"OnSendFavItemsList" => {
                let Some(Variant::String(list)) = &slots[1] else {
                    return Err("favourites list needs text".into());
                };
                let limit = match &slots[2] {
                    Some(Variant::UInt(n)) => *n,
                    Some(Variant::Int(n)) => *n as u32,
                    _ => 0,
                };
                if let Some(items) = self.items.clone() {
                    self.inventory
                        .set_favourites(&String::from_utf8_lossy(list), limit, &items);
                }
                bump(&mut self.scene_revision);
            }
            b"OnFavItemUpdated" => {
                let int = |slot: &Option<Variant>| match slot {
                    Some(Variant::Int(n)) => Some(*n),
                    Some(Variant::UInt(n)) => Some(*n as i32),
                    _ => None,
                };
                let (Some(id), flag) = (int(&slots[1]), int(&slots[2])) else {
                    return Err("favourite update needs an item".into());
                };
                if let Ok(id) = u16::try_from(id) {
                    self.inventory.set_favourite(id, flag == Some(1));
                }
                bump(&mut self.scene_revision);
            }
            b"OnStorePurchaseResult" => {
                let Some(Variant::String(receipt)) = &slots[1] else {
                    return Err("store receipt needs text".into());
                };
                // OnStoreGotResultFromServer ignores the reply once the shop is closed.
                if let Some(shop) = self.dialog.as_mut().and_then(|d| d.shop.as_mut()) {
                    shop.selected = None;
                    shop.result = Some(String::from_utf8_lossy(receipt).chars().take(2048).collect());
                }
            }
            b"OnStoreRequest" => {
                let Some(Variant::String(script)) = &slots[1] else {
                    return Err("store needs script".into());
                };
                let was_open = self.dialog.as_ref().is_some_and(|d| d.store);
                let mut dialog =
                    crate::dialog::Dialog::parse_store_for_profile(script, self.profile)?;
                if let Some(shop) = &mut dialog.shop {
                    shop.switched = was_open;
                    self.shop_memory.apply(&String::from_utf8_lossy(script), &mut shop.details);
                }
                self.dialog = Some(dialog);
                bump(&mut self.dialog_revision);
                if !was_open {
                    self.dialog_state(2);
                }
            }
            _ => return Ok(false),
        }
        Ok(true)
    }
    pub(super) fn queue_sound(&mut self, bytes: &[u8], at: Duration) -> Result<(), String> {
        let file = audio_path(bytes)?;
        if self.sounds.len() >= 64 {
            return Err("too many pending server sounds".into());
        }
        self.sounds.push_back(SoundEvent {
            file: file.to_string(),
            at,
        });
        Ok(())
    }
    pub(super) fn receive_sound_text(&mut self, text: &[u8]) -> Result<(), String> {
        let file = wire::field(text, b"file").ok_or("sound instruction missing file")?;
        let ms = wire::field(text, b"delayMS").unwrap_or(b"0");
        let ms = std::str::from_utf8(ms)
            .map_err(|_| "invalid sound delay")?
            .parse::<u32>()
            .map_err(|_| "invalid sound delay")?;
        if ms > 120_000 {
            return Err("sound delay exceeds limit".into());
        }
        self.queue_sound(file, self.clock + Duration::from_millis(ms as u64))
    }
    pub fn take_sound(&mut self) -> Option<SoundEvent> {
        let index = self.sounds.iter().position(|s| s.at <= self.clock)?;
        self.sounds.remove(index)
    }
    /// Dialog open (2) and close (0) icon states: GenericDialogMenuCreate and
    /// KillGenericDialogMenu call SetAndBroadcastIconState (Android 4.13).
    pub(super) fn dialog_state(&mut self, state: i32) {
        self.set_icon_state(state);
    }
    pub fn set_skin(&mut self, color: u32) -> Result<(), String> {
        if !self.profile.modern() || self.state != State::WorldLoaded {
            return Err("skin selection requires modern world session".into());
        }
        self.outgoing.text(&format!("action|setSkin\ncolor|{color}\n"));
        Ok(())
    }
    /// StoreMenu_RefreshHeader's balances (OnSetVouchers 14055f480): a mega token is worth 100.
    pub fn purse(&self) -> crate::store::Purse {
        let count = |id| i64::from(self.inventory.quantity(id));
        crate::store::Purse {
            gems: i64::try_from(self.gems).unwrap_or(i64::MAX),
            growtokens: count(crate::store::MEGA_GROWTOKEN) * 100 + count(crate::store::GROWTOKEN),
            vouchers: match self.server.last("OnSetVouchers").and_then(|args| args.first()) {
                Some(Variant::Int(n)) => i64::from(*n),
                Some(Variant::UInt(n)) => i64::from(*n),
                _ => 0,
            },
        }
    }
    /// Shop pictures that open a server dialog: StoreMenuOnSelect 1407b68b0 sends the name as
    /// an action, then closes the shop.
    pub fn store_dialog(&mut self, name: &str) -> Result<(), String> {
        if name.is_empty() || name.len() > 128 || name.contains(['|', '\n', '\r', '\0']) {
            return Err("invalid store dialog".into());
        }
        if !self.dialog.as_ref().is_some_and(|d| d.store) {
            return Err("the shop is closed".into());
        }
        self.outgoing.text(&format!("action|{name}\n"));
        // This closes the shop even when its page names one to go back to.
        let shop = self.dialog.take().and_then(|dialog| dialog.shop);
        let details = shop.map(|shop| shop.details).unwrap_or_default();
        self.outgoing.text(&details.close_packet());
        self.dialog_state(0);
        Ok(())
    }
    /// A finished `action|` text of a shop button (`store_records`).
    pub fn store_action(&mut self, text: &str) -> Result<(), String> {
        if !self.dialog.as_ref().is_some_and(|d| d.store) {
            return Err("the shop is closed".into());
        }
        if !text.starts_with("action|") || text.len() > 512 || text.contains(['\r', '\0']) {
            return Err("invalid shop action".into());
        }
        self.outgoing.text(text);
        Ok(())
    }
    pub fn browse_store(&mut self, item: &str) -> Result<(), String> {
        if !self.profile.modern()
            || self.state != State::WorldLoaded
            || item.is_empty()
            || item.len() > 128
            || item.contains(['|', '\n', '\r', '\0'])
        {
            return Err("invalid store target or state".into());
        }
        self.outgoing.text(&format!("action|buy\nitem|{item}\n"));
        Ok(())
    }
    pub fn select_item(&mut self, id: u16) -> Result<bool, String> {
        if !self.profile.modern() { return Ok(self.inventory.select(id)); }
        if self.state != State::WorldLoaded || self.inventory.quantity(id) == 0 {
            return Ok(false);
        }
        let Some(item) = self.items.as_ref().and_then(|db| db.records.get(id as usize)) else {
            return Ok(false);
        };
        let now = self.avatars.visual_time;
        // InventoryComponent::OnTouchEnd, Android 2.994, call at 009945a8.
        // Activation is a second selection. The timer limits sends, not click spacing.
        let repeat_use = item.action == 107 || matches!(id,
            242 | 980 | 1796 | 7188 | 0x5ce | 0x18c0 | 0x1912 | 0x1a92 | 0x1a4e
            | 0x10ca | 0x10cc | 0x1102 | 0x1104 | 0x1162 | 0x1164 | 0x1204 | 0x1206
            | 0x12ec | 0x12ee | 0x12f0 | 0x12f2 | 0x12f4 | 0x12f6);
        if (item.action == 20 || repeat_use) && self.inventory.selected == id {
            if repeat_use && now < self.next_activation {
                return Ok(false);
            }
            self.outgoing
                .push_back(crate::interaction::request(10, id as u32, [0., 0.], [0, 0]));
            if repeat_use {
                self.next_activation = now + Duration::from_millis(333);
                self.inventory.select(18);
            }
            return Ok(true);
        }
        Ok(self.inventory.select(id))
    }
    /// User quit (`Kill`): sends `action|quit`. A later disconnect never reconnects.
    pub fn quit(&mut self) {
        self.quitting = true;
        self.reconnect = None;
        if !matches!(self.state, State::Disconnected | State::Failed(_)) {
            self.outgoing.game_message("action|quit");
        }
    }
}

/// A sound file named by the server, if it is one of the game's own.
fn audio_path(bytes: &[u8]) -> Result<&str, String> {
    let file = std::str::from_utf8(bytes).map_err(|_| "invalid audio path")?.trim_end_matches('\0');
    if !file.starts_with("audio/")
        || file.len() > 240
        || file.contains("..")
        || file.contains(['\\', ':', '|', '\n'])
    {
        return Err("unsupported server audio path".into());
    }
    Ok(file)
}
