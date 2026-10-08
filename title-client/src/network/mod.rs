mod session;
mod wire;
use rusty_enet::{Event, Host, HostSettings, Packet, PeerID, RangeCoder};
pub use session::State;
use std::{
    net::{SocketAddr, UdpSocket},
    time::Instant,
};

/// Owned transport, polled on the existing Bevy update loop; no background worker.
pub struct Connection {
    host: Host<UdpSocket>,
    peer: PeerID,
    pub session: session::Session,
    start: Instant,
}
impl Connection {
    pub fn connect(endpoint: SocketAddr, name: &str) -> Result<Self, String> {
        if endpoint.port() == 0 || endpoint.ip().is_unspecified() || endpoint.ip().is_multicast() {
            return Err("private server requires a unicast IP address and nonzero port".into());
        }
        let session = session::Session::new(name)?;
        let socket = UdpSocket::bind(if endpoint.is_ipv4() {
            "0.0.0.0:0"
        } else {
            "[::]:0"
        })
        .map_err(|e| e.to_string())?;
        let mut host = Host::new(
            socket,
            HostSettings {
                peer_limit: 1,
                channel_limit: 2,
                checksum: Some(Box::new(rusty_enet::crc32)),
                compressor: Some(Box::new(RangeCoder::new())),
                ..Default::default()
            },
        )
        .map_err(|e| e.to_string())?;
        let peer = host
            .connect(endpoint, 2, 0)
            .map_err(|e| e.to_string())?
            .id();
        host.flush();
        Ok(Self {
            host,
            peer,
            session,
            start: Instant::now(),
        })
    }
    pub fn poll(&mut self) {
        if matches!(self.session.state, State::Failed(_) | State::Disconnected) {
            return;
        }
        if let Err(error) = self.poll_inner() {
            self.session.fail(error);
        }
        if matches!(self.session.state, State::Failed(_)) {
            self.host.peer_mut(self.peer).reset();
        }
    }
    fn poll_inner(&mut self) -> Result<(), String> {
        // Bound event work per frame so a noisy peer cannot starve title input/rendering.
        for _ in 0..64 {
            let now = self.start.elapsed();
            match self.host.service().map_err(|e| e.to_string())? {
                Some(Event::Connect { .. }) => self.session.connected(now),
                Some(Event::Disconnect { .. }) => {
                    self.session.disconnected();
                    break;
                }
                Some(Event::Receive { peer, packet, .. }) => {
                    if let Some(bytes) = self.session.receive(packet.data(), now)? {
                        peer.send(0, &Packet::reliable(bytes))
                            .map_err(|e| e.to_string())?;
                    }
                }
                None => break,
            }
        }
        self.session.tick(self.start.elapsed())?;
        self.host.flush();
        Ok(())
    }
    pub fn status(&self) -> String {
        self.session.status()
    }
}
impl Drop for Connection {
    fn drop(&mut self) {
        self.host.peer_mut(self.peer).disconnect_now(0);
    }
}

pub fn probe(endpoint: SocketAddr) -> Result<(), String> {
    let mut connection = Connection::connect(endpoint, "RewriteProbe")?;
    let mut previous = String::new();
    loop {
        connection.poll();
        // Only local state labels: no raw server messages, tokens or login payloads in logs.
        let label = match &connection.session.state {
            State::Connecting => "connecting",
            State::AwaitHello => "await-hello",
            State::AwaitAcceptance => "await-acceptance",
            State::ItemGate { .. } => "accepted-item-gate",
            State::Disconnected => "disconnected",
            State::Failed(_) => "failed",
        };
        if label != previous {
            println!("network: {label}");
            previous = label.into();
        }
        match &connection.session.state {
            State::ItemGate { .. } => return Ok(()),
            State::Failed(error) => return Err(error.clone()),
            State::Disconnected => return Err("server disconnected before login acceptance".into()),
            _ => std::thread::sleep(std::time::Duration::from_millis(5)),
        }
    }
}
