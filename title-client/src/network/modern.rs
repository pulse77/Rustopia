//! Capture-driven 5.62 session extensions. Authentication templates are caller supplied,
//! never copied from historical recordings. Unrecovered rules remain explicit errors.
use super::*;
use std::net::{IpAddr, SocketAddr};

// Values observed in the working 5.62 reference transfer login. These are
// client metadata, not account or consent choices.
const TRANSFER_FZ: i32 = 47_142_936;
const TRANSFER_CBITS: i32 = 1_536;
const TRANSFER_ZF: i32 = -821_693_372;
const TRANSFER_FHASH: i32 = -716_928_004;

#[derive(Clone, Default)]
pub struct ConnectionOptions {
    pub profile: ProtocolVersion,
    pub skin_color: Option<u32>,
    /// Explicit 2.994 credentials. Kept out of Debug and status messages.
    pub grow_id: Option<(String, String)>,
    /// Fresh text for the initial login; deliberately no Debug implementation.
    pub login: Option<String>,
    /// Full game-server login template when the initial payload is token-only.
    pub transfer_login: Option<String>,
    /// Local consent/age records forwarded by the native login builder.
    pub player_age: Option<i32>,
    pub gdpr: Option<i32>,
    /// `meta` value returned by `server_data.php` for this connection.
    pub meta: Option<String>,
    /// Explicit investigation-only escape from the private endpoint policy.
    pub allow_public_endpoint: bool,
    /// Use the modern client's custom ENet client packet header.
    pub new_packet_for_client: bool,
    /// Identity-provider session for 5.62. Only the opaque token enters the
    /// game login; the password is never stored here.
    pub auth_session: Option<crate::network::auth::AuthSession>,
}
impl ConnectionOptions {
    pub fn validate(&self) -> Result<(), String> {
        if let Some((name, password)) = &self.grow_id {
            if self.profile.modern() {
                return Err("GrowID fields require the 2.994 profile; modern authentication uses a login template".into());
            }
            if name.is_empty()
                || password.is_empty()
                || name.len() > 18
                || password.len() > 18
                || [name, password]
                    .iter()
                    .any(|s| s.bytes().any(|b| b.is_ascii_control() || b == b'|'))
            {
                return Err(
                    "Enter a GrowID and password of at most 18 characters without protocol delimiters or control characters"
                        .into(),
                );
            }
        }
        for text in [&self.login, &self.transfer_login].into_iter().flatten() {
            if text.is_empty()
                || text.len() > 64 * 1024
                || text.contains(['\0', '\r'])
                || text.lines().any(|line| !line.contains('|'))
            {
                return Err(
                    "login template must contain bounded LF-separated key|value lines without NUL"
                        .into(),
                );
            }
            if text.lines().any(|line| line.starts_with("action|")) {
                return Err("login template cannot contain actions".into());
            }
        }
        if !self.profile.modern()
            && (self.login.is_some() || self.transfer_login.is_some() || self.skin_color.is_some())
        {
            return Err("login templates and --skin-color require --protocol 5.62".into());
        }
        if let Some(meta) = &self.meta {
            if meta.is_empty()
                || meta.len() > 256
                || meta
                    .bytes()
                    .any(|b| !b.is_ascii_graphic() || b == b'|' || b == b'\\')
            {
                return Err("server meta must be 1..=256 printable bytes without | or \\.".into());
            }
        }
        if let Some(session) = &self.auth_session {
            if !self.profile.modern() {
                return Err("account sessions require --protocol 5.62".into());
            }
            if session.token.is_empty() || session.token.as_str().len() > 4096 {
                return Err("account session has an invalid token".into());
            }
            if session.account.name.is_empty()
                || session.account.name.len() > 18
                || !session
                    .account
                    .name
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric())
            {
                return Err("account session name must be 1..18 ASCII letters or digits".into());
            }
            if self.login.is_some() {
                return Err("choose either --login-file or an account session, not both".into());
            }
        }
        if self.auth_session.is_some() && self.grow_id.is_some() {
            return Err("account sessions and legacy GrowID fields cannot be combined".into());
        }
        Ok(())
    }
}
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
fn int(value: &Option<Variant>) -> Result<i32, String> {
    match value {
        Some(Variant::Int(n)) => Ok(*n),
        Some(Variant::UInt(n)) => Ok(*n as i32),
        _ => Err("modern callback requires integer argument".into()),
    }
}

impl Session {
    pub fn visible_bubbles(&self) -> impl Iterator<Item = (i32, String, u32, f32)> + '_ {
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
                let mut text = String::new();
                for b in self.talk_bubbles.iter().filter(|b| b.actor == last.actor) {
                    start = start.min(b.started);
                    end = end.max(b.expires);
                    if !text.is_empty() {
                        text.push('\n');
                    }
                    text.push_str(&b.text);
                }
                // 1402a4e2c -> 14009186c, discard below 10 percent.
                let remaining = end.saturating_sub(self.clock).as_secs_f32();
                let alpha = if remaining < 1.0 {
                    remaining
                } else {
                    (self.clock.saturating_sub(start).as_secs_f32() / 0.3).min(1.0)
                };
                (alpha >= 0.1).then_some((last.actor, text, last.flags[0], alpha))
            })
    }

    // Captured subtype-24 validation word; independent of the accepted item hash.
    // Its native producer is not yet recovered.
    pub(super) fn send_modern_validation(&mut self) {
        if self.modern_validation_sent {
            return;
        }
        let mut packet = crate::interaction::request(24, 1125432991, [0., 0.], [0, 0]);
        packet[8..12].copy_from_slice(&(-1i32).to_le_bytes());
        self.outgoing.push_back(packet);
        self.modern_validation_sent = true;
    }
    pub fn has_redirect(&self) -> bool {
        self.redirect.is_some()
    }
    pub fn with_options(
        name: &str,
        cache: Option<Vec<u8>>,
        options: ConnectionOptions,
    ) -> Result<Self, String> {
        options.validate()?;
        let mut session = Self::with_cache(name, cache)?;
        session.profile = options.profile;
        session.options = options;
        Ok(session)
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
                return Ok(format!(
                    "protocol|{}\nltoken|{}\nplatformID|0\nadc|0\n",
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
        let template = self
            .options
            .transfer_login
            .as_ref()
            .or(self.options.login.as_ref());
        if template.is_some_and(|s| s.lines().any(|l| l.starts_with("ltoken|")))
            && self.options.transfer_login.is_none()
        {
            return Err("redirect needs a fresh full game login template (--transfer-login-file); token-only login cannot supply device/account fields".into());
        }
        let account_transfer = self.options.auth_session.is_some()
            && self.options.transfer_login.is_none();
        let native_transfer = self.options.transfer_login.is_none()
            && (self.options.auth_session.is_some() || self.options.login.is_none());
        let mut text = if account_transfer {
            let session = self.options.auth_session.as_ref().unwrap();
            let account_name = route
                .name
                .as_deref()
                .filter(|name| !name.is_empty())
                .unwrap_or(&session.account.name);
            let token = route
                .token
                .map(|token| token.to_string())
                .unwrap_or_else(|| "-1".into());
            let uuid = route.uuid.as_deref().unwrap_or("-1");
            let door = if route.door.is_empty() { "0" } else { &route.door };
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
            format!(
                "tankIDName|{account_name}\ntankIDPass|\nrequestedName|\nf|1\nprotocol|{protocol}\ngame_version|{version}\nfz|{TRANSFER_FZ}\ncbits|{TRANSFER_CBITS}\nplayer_age|{age}\nGDPR|{gdpr}\nFCMToken|\ncategory|_-5100\ntotalPlaytime|0\nklv|{klv}\nhash2|{}\nmeta|{meta}\nfhash|{TRANSFER_FHASH}\nrid|{}\nplatformID|0,1,1\ndeviceVersion|0\ncountry|ma\nhash|{}\nmac|{}\nwk|{}\nzf|{TRANSFER_ZF}\nlmode|{}\nuser|{}\ntoken|{token}\nUUIDToken|{uuid}\ndoorID|{door}\naat|2\n",
                self.device.hash2,
                self.device.rid,
                self.device.hash,
                self.device.mac,
                self.device.wk,
                route.lmode,
                route.user
            )
        } else if native_transfer {
            format!(
                "requestedName|{}\nprotocol|{}\ngame_version|{}\nuser|{}\nf|1\n",
                self.name,
                self.profile.number(),
                self.profile.version(),
                route.user
            )
        } else {
            template.cloned().unwrap_or(default)
        };
        if account_transfer {
            return Ok(text);
        }
        text = set_field(&text, "protocol", &self.profile.number().to_string());
        text = set_field(&text, "game_version", self.profile.version());
        text = set_field(&text, "user", &route.user.to_string());
        text = set_field(&text, "f", "1");
        text = set_field(&text, "requestedName", "");
        text = set_field(&text, "tankIDPass", "");
        if let Some(token) = route.token {
            text = set_field(&text, "token", &token.to_string());
        }
        if let Some(uuid) = &route.uuid {
            text = set_field(&text, "UUIDToken", uuid);
        }
        text = set_field(&text, "tankIDName", route.name.as_deref().unwrap_or(""));
        if !route.door.is_empty() {
            text = set_field(&text, "doorID", &route.door);
        } else {
            text = text
                .lines()
                .filter(|l| !l.starts_with("doorID|"))
                .map(|l| format!("{l}\n"))
                .collect();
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
        self.modern_validation_sent = false;
        self.trade = None;
        self.world = None;
        self.spawn_position = None;
        self.doors = Default::default();
        self.social = Default::default();
        self.avatars = crate::avatar::Players::default();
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
                    || (!crate::network::is_private_ip(ip) && !self.options.allow_public_endpoint)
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
            b"OnSetBux" => {
                self.gems = match slots[1] {
                    Some(Variant::UInt64(v)) => v,
                    Some(Variant::UInt(v)) => v as u64,
                    _ => return Err("modern balance requires unsigned integer projection".into()),
                };
                self.scene_revision = self.scene_revision.wrapping_add(1);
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
                let text = if self.profile.modern() {
                    social::chat_text(text)
                } else {
                    text.as_slice()
                };
                let text: String = String::from_utf8_lossy(text).chars().take(2048).collect();
                if text.is_empty() {
                    return Ok(true);
                }
                // Windows 1402a4cfc appends up to four entries. 1402a4c88 replaces.
                let mut started = self.clock;
                if flags[1] != 0 {
                    if let Some(prev) = self
                        .talk_bubbles
                        .iter()
                        .rev()
                        .find(|b| b.actor == actor && b.expires > self.clock)
                    {
                        started = prev.started;
                    }
                    self.talk_bubbles.retain(|b| b.actor != actor);
                } else if self
                    .talk_bubbles
                    .iter()
                    .filter(|b| b.actor == actor)
                    .count()
                    >= 4
                {
                    if let Some(i) = self.talk_bubbles.iter().position(|b| b.actor == actor) {
                        self.talk_bubbles.remove(i);
                    }
                }
                let lifetime = Duration::from_millis(4000.max(90 * text.chars().count() as u64));
                if self.talk_bubbles.len() >= 32 {
                    self.talk_bubbles.pop_front();
                }
                self.talk_bubbles.push_back(TalkBubble {
                    actor,
                    text,
                    started,
                    expires: self.clock + lifetime,
                    flags,
                });
            }
            b"OnPlayPositioned" => {
                let Some(Variant::String(file)) = &slots[1] else {
                    return Err("positioned sound needs filename".into());
                };
                self.queue_sound(file, self.clock)?;
            }
            b"OnDialogRequestRML" if matches!(&slots[1],Some(Variant::String(route)) if route==b"show_seed_diary_ui") =>
            {
                // RX885 supplies a route only. Use local controls until the layout is known.
                self.dialog=Some(crate::dialog::Dialog::parse_for_profile(
                    b"add_label|big|Seed Diary|left|\nadd_textbox|Plant seeds and try splicing two different seeds to discover new items.|left|\nend_dialog|seed_diary_tutorial|Close|Done|\n",
                    self.profile)?);
                self.dialog_revision = self.dialog_revision.wrapping_add(1);
            }
            b"OnStorePurchaseResult" => {
                let Some(Variant::String(receipt)) = &slots[1] else {
                    return Err("store receipt needs text".into());
                };
                self.interaction_hint =
                    String::from_utf8_lossy(receipt).chars().take(512).collect();
                self.console.push_back(self.interaction_hint.clone());
                if self.console.len() > CONSOLE_HISTORY_LIMIT {
                    self.console.pop_front();
                }
            }
            b"OnStoreRequest" => {
                let Some(Variant::String(script)) = &slots[1] else {
                    return Err("store needs script".into());
                };
                let was_open = self.dialog.as_ref().is_some_and(|d| d.store);
                let dialog = crate::dialog::Dialog::parse_store_for_profile(script, self.profile)?;
                self.dialog = Some(dialog);
                self.dialog_revision = self.dialog_revision.wrapping_add(1);
                if !was_open {
                    self.dialog_state(2);
                }
            }
            _ => return Ok(false),
        }
        Ok(true)
    }
    pub(super) fn queue_sound(&mut self, bytes: &[u8], at: Duration) -> Result<(), String> {
        let file = std::str::from_utf8(bytes)
            .map_err(|_| "invalid audio path")?
            .trim_end_matches('\0');
        if !file.starts_with("audio/")
            || file.len() > 240
            || file.contains("..")
            || file.contains(['\\', ':', '|', '\n'])
        {
            return Err("unsupported server audio path".into());
        }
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
    pub(super) fn dialog_state(&mut self, state: i32) {
        if !self.profile.modern() {
            return;
        }
        let Some(id) = self.avatars.local_id else {
            return;
        };
        let mut packet = crate::interaction::request(18, 0, [0., 0.], [state, 0]);
        packet[8..12].copy_from_slice(&id.to_le_bytes());
        self.outgoing.push_back(packet);
    }
    pub fn set_skin(&mut self, color: u32) -> Result<(), String> {
        if !self.profile.modern() || self.state != State::WorldLoaded {
            return Err("skin selection requires modern world session".into());
        }
        self.outgoing.push_back(wire::text_packet(
            2,
            &format!("action|setSkin\ncolor|{color}\n"),
        ));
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
        self.outgoing
            .push_back(wire::text_packet(2, &format!("action|buy\nitem|{item}\n")));
        Ok(())
    }
    pub fn select_item(&mut self, id: u16) -> Result<bool, String> {
        if self.profile.modern()
            && self
                .items
                .as_ref()
                .and_then(|db| db.records.get(id as usize))
                .is_some_and(|item| item.action == 20)
        {
            if self.state != State::WorldLoaded || self.inventory.quantity(id) == 0 {
                return Ok(false);
            }
            self.outgoing
                .push_back(crate::interaction::request(10, id as u32, [0., 0.], [0, 0]));
            return Ok(true);
        }
        Ok(self.inventory.select(id))
    }
    pub fn quit(&mut self) {
        if !matches!(self.state, State::Disconnected | State::Failed(_)) {
            self.outgoing.push_back(wire::text_packet(3, "action|quit"));
        }
    }
}
