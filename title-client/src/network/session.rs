use super::wire::{self, Message, Variant};
use crate::items::{self, ItemDatabase};
use std::collections::VecDeque;
use std::sync::Arc;
use std::time::Duration;

pub const ACCEPT: &[u8] = b"OnSuperMainStartAcceptLogonHrdxs47254722215a";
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
    Disconnected,
    Failed(String),
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ItemSource {
    Cached,
    Downloaded,
}

pub struct Session {
    pub state: State,
    pub server_message: Option<String>,
    pub items: Option<Arc<ItemDatabase>>,
    pub cdn: Option<(String, String)>,
    pub world_select: Option<Vec<u8>>,
    cache: Option<Vec<u8>>,
    outgoing: VecDeque<Vec<u8>>,
    name: String,
    deadline: Option<Duration>,
    pending: Vec<(Duration, [Option<Variant>; 6])>,
    clock: Duration,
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
            state: State::Connecting,
            server_message: None,
            items: None,
            cdn: None,
            world_select: None,
            cache,
            outgoing: VecDeque::new(),
            name: name.into(),
            deadline: Some(Duration::from_secs(10)),
            pending: Vec::new(),
            clock: Duration::ZERO,
        })
    }
    pub fn connected(&mut self, now: Duration) {
        self.clock = now;
        if self.state == State::Connecting {
            self.state = State::AwaitHello;
            // Application deadline is a rewrite policy; native only proves connect timeout.
            self.deadline = Some(now + Duration::from_secs(10));
        }
    }
    pub fn disconnected(&mut self) {
        self.state = State::Disconnected;
        self.deadline = None;
        self.pending.clear();
        self.outgoing.clear();
    }
    pub fn fail(&mut self, error: impl Into<String>) {
        self.state = State::Failed(error.into());
        self.deadline = None;
        self.pending.clear();
        self.outgoing.clear();
    }
    pub fn tick(&mut self, now: Duration) -> Result<(), String> {
        self.clock = now;
        let mut i = 0;
        while i < self.pending.len() {
            if self.pending[i].0 <= now {
                let (_, slots) = self.pending.remove(i);
                self.callback(slots)?;
            } else {
                i += 1;
            }
        }
        if self.deadline.is_some_and(|deadline| now >= deadline) {
            self.fail("connection, login, item/media transfer or world selection timed out");
        }
        Ok(())
    }
    pub fn take_outgoing(&mut self) -> Option<Vec<u8>> {
        self.outgoing.pop_front()
    }
    pub fn receive(&mut self, bytes: &[u8], now: Duration) -> Result<(), String> {
        self.clock = now;
        if matches!(self.state, State::Failed(_) | State::Disconnected) {
            return Ok(());
        }
        match wire::decode(bytes)? {
            Message::Hello if self.state == State::AwaitHello => {
                self.state = State::AwaitAcceptance;
                self.deadline = Some(now + Duration::from_secs(10));
                // Protocol/version/name are recovered. Minimal guest identity is a private-fixture
                // implementation choice: machine/executable hashes and account login remain unported.
                self.outgoing.push_back(wire::text_packet(
                    2,
                    &format!(
                        "requestedName|{}\nprotocol|63\ngame_version|2.994\ncountry|us\n",
                        self.name
                    ),
                ));
                Ok(())
            }
            Message::Text(text) => {
                match wire::field(text, b"action") {
                    Some(b"logon_fail" | b"logoff") => {
                        self.fail("server rejected login or logged off")
                    }
                    Some(b"log") => {
                        if let Some(message) = wire::field(text, b"msg") {
                            self.server_message = Some(
                                String::from_utf8_lossy(&message[..message.len().min(512)])
                                    .into_owned(),
                            );
                        }
                    }
                    _ => {}
                }
                Ok(())
            }
            Message::Update(update) if update.subtype == 1 && update.net_id == -1 => {
                let slots = wire::variants(update.extension)?;
                if update.delay > 0 {
                    if self.pending.len() >= 64 {
                        return Err("too many delayed callbacks".into());
                    }
                    self.pending
                        .push((now + Duration::from_millis(update.delay as u64), slots));
                } else {
                    self.callback(slots)?;
                }
                Ok(())
            }
            Message::Update(update) if update.subtype == 16 => {
                let State::AwaitItems { hash } = self.state else {
                    return Err("unsolicited item database".into());
                };
                self.validate_items(update.extension, hash, ItemSource::Downloaded)?;
                Ok(())
            }
            _ => Ok(()),
        }
    }
    fn callback(&mut self, slots: [Option<Variant>; 6]) -> Result<(), String> {
        let Some(Variant::String(name)) = &slots[0] else {
            return Err("callback name must be a string in slot zero".into());
        };
        if name == ACCEPT && self.state == State::AwaitAcceptance {
            let Some(Variant::UInt(hash)) = slots[1] else {
                return Err("acceptance item hash must be uint32 in slot one".into());
            };
            if let (Some(Variant::String(host)), Some(Variant::String(prefix))) =
                (&slots[2], &slots[3])
            {
                self.cdn = Some((
                    String::from_utf8(host.clone()).map_err(|_| "CDN host is not UTF-8")?,
                    String::from_utf8(prefix.clone()).map_err(|_| "CDN prefix is not UTF-8")?,
                ));
            }
            if self
                .cache
                .as_deref()
                .is_some_and(|bytes| items::hash(bytes) == hash)
            {
                let bytes = self.cache.take().unwrap();
                self.validate_items(&bytes, hash, ItemSource::Cached)?;
            } else {
                self.cache = None;
                self.state = State::AwaitItems { hash };
                self.outgoing
                    .push_back(wire::text_packet(2, "action|refresh_item_data\n"));
                // Transfer deadline is a rewrite policy; measured from the most recent poll/tick.
                self.deadline = Some(self.clock + Duration::from_secs(30));
            }
        } else if name == b"OnRequestWorldSelectMenu" && self.state == State::AwaitWorldSelect {
            let Some(Variant::String(payload)) = &slots[1] else {
                return Err("world-select callback needs a string in slot one".into());
            };
            self.world_select = Some(payload.clone());
            self.state = State::WorldSelectReady;
            self.deadline = None;
        } else if name == b"OnSendToServer" {
            self.fail("server redirect requires an unimplemented transfer flow");
        }
        Ok(())
    }
    fn validate_items(
        &mut self,
        bytes: &[u8],
        expected_hash: u32,
        source: ItemSource,
    ) -> Result<(), String> {
        if items::hash(bytes) != expected_hash {
            return Err("downloaded item database hash does not match server acceptance".into());
        }
        let database = ItemDatabase::parse_network(bytes)
            .map_err(|error| format!("invalid item database: {error}"))?;
        self.state = State::ItemsValidated {
            hash: expected_hash,
            version: database.version,
            count: database.records.len(),
            source,
        };
        self.items = Some(Arc::new(database));
        self.deadline = None;
        Ok(())
    }
    pub fn begin_media(&mut self, now: Duration) -> Result<(), String> {
        if !matches!(self.state, State::ItemsValidated { .. }) {
            return Err("media validation requires validated items".into());
        }
        self.state = State::CheckingMedia;
        self.deadline = Some(now + Duration::from_secs(120));
        Ok(())
    }
    pub fn media_ready(&mut self, now: Duration) -> Result<(), String> {
        if self.state != State::CheckingMedia {
            return Err("media completion arrived outside the media gate".into());
        }
        self.state = State::AwaitWorldSelect;
        self.outgoing
            .push_back(wire::text_packet(2, "action|enter_game\n"));
        self.deadline = Some(now + Duration::from_secs(10));
        Ok(())
    }
    pub fn status(&self) -> String {
        match &self.state {
            State::Connecting => "Connecting to private server...".into(),
            State::AwaitHello => "Connected; waiting for application hello...".into(),
            State::AwaitAcceptance => self
                .server_message
                .clone()
                .unwrap_or("Guest login sent; waiting for acceptance...".into()),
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
            State::WorldSelectReady => {
                "World selection received. World loading is the next milestone.".into()
            }
            State::Disconnected => "Disconnected from private server.".into(),
            State::Failed(error) => error.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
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
        assert!(matches!(s.state, State::Failed(_)));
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
