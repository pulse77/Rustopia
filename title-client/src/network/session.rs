use super::wire::{self, Message, Variant};
use std::time::Duration;

pub const ACCEPT: &[u8] = b"OnSuperMainStartAcceptLogonHrdxs47254722215a";
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum State {
    Connecting,
    AwaitHello,
    AwaitAcceptance,
    ItemGate { hash: u32 },
    Disconnected,
    Failed(String),
}

pub struct Session {
    pub state: State,
    pub server_message: Option<String>,
    name: String,
    deadline: Option<Duration>,
    pending: Vec<(Duration, [Option<Variant>; 6])>,
}
impl Session {
    pub fn new(name: &str) -> Result<Self, String> {
        if name.is_empty() || name.len() > 18 || !name.bytes().all(|c| c.is_ascii_alphanumeric()) {
            return Err("guest name must contain 1..18 ASCII letters or digits".into());
        }
        Ok(Self {
            state: State::Connecting,
            server_message: None,
            name: name.into(),
            deadline: Some(Duration::from_secs(10)),
            pending: Vec::new(),
        })
    }
    pub fn connected(&mut self, now: Duration) {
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
    }
    pub fn fail(&mut self, error: impl Into<String>) {
        self.state = State::Failed(error.into());
        self.deadline = None;
        self.pending.clear();
    }
    pub fn tick(&mut self, now: Duration) -> Result<(), String> {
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
            self.fail("connection or application handshake timed out");
        }
        Ok(())
    }
    pub fn receive(&mut self, bytes: &[u8], now: Duration) -> Result<Option<Vec<u8>>, String> {
        if matches!(self.state, State::Failed(_) | State::Disconnected) {
            return Ok(None);
        }
        match wire::decode(bytes)? {
            Message::Hello if self.state == State::AwaitHello => {
                self.state = State::AwaitAcceptance;
                self.deadline = Some(now + Duration::from_secs(10));
                // Protocol/version/name are recovered. Minimal guest identity is a private-fixture
                // implementation choice: machine/executable hashes and account login remain unported.
                Ok(Some(wire::text_packet(
                    2,
                    &format!(
                        "requestedName|{}\nprotocol|63\ngame_version|2.994\ncountry|us\n",
                        self.name
                    ),
                )))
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
                Ok(None)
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
                Ok(None)
            }
            _ => Ok(None),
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
            self.state = State::ItemGate { hash };
            self.deadline = None;
        } else if name == b"OnSendToServer" {
            self.fail("server redirect requires an unimplemented transfer flow");
        }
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
            State::ItemGate { .. } => {
                "Guest login accepted. Item database validation is the next milestone.".into()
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
        assert!(s.receive(&[1, 0, 0, 0], now).unwrap().is_none());
        s.connected(now);
        assert_eq!(s.state, State::AwaitHello);
        let login = s.receive(&[1, 0, 0, 0, 0], now).unwrap().unwrap();
        assert_eq!(&login[..4], &[2, 0, 0, 0]);
        assert_eq!(wire::field(&login[4..], b"protocol"), Some(&b"63"[..]));
        assert!(s.receive(&[1, 0, 0, 0], now).unwrap().is_none());
        s.receive(&acceptance(-1), now).unwrap();
        assert_eq!(s.state, State::ItemGate { hash: 123 });
        s.tick(Duration::from_secs(100)).unwrap();
        assert_eq!(s.state, State::ItemGate { hash: 123 });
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
        assert_eq!(s.state, State::ItemGate { hash: 123 });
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
}
