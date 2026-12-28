pub(crate) mod auth;
pub mod official_login;

/// Private-fixture policy: game and discovery endpoints must be loopback or
/// RFC1918/ULA/link-local. This prevents a discovered public host from
/// receiving credentials or an issued session token.
pub fn is_private_ip(ip: std::net::IpAddr) -> bool {
    match ip {
        std::net::IpAddr::V4(ip) => ip.is_loopback() || ip.is_private() || ip.is_link_local(),
        std::net::IpAddr::V6(ip) => {
            ip.is_loopback() || ip.is_unique_local() || ip.is_unicast_link_local()
        }
    }
}
pub fn is_private_endpoint(endpoint: std::net::SocketAddr) -> bool {
    is_private_ip(endpoint.ip())
}
pub(crate) mod dialog_probe;
pub(crate) mod discovery;
mod enet_socket;
pub(crate) mod door_probe;
mod hazard_probe;
mod interaction_probe;
mod multiplayer_probe;
pub(crate) mod permissions_probe;
pub use multiplayer_probe::run as multiplayer_probe;
#[cfg(test)]
mod interaction_tests;
mod media_job;
mod session;
#[cfg(test)]
mod splicing_live_tests;
pub(crate) mod wire;
pub use media_job::MediaConfig;
use media_job::fetch_picture;
pub use media_job::default_cache as default_media_cache;
use enet_socket::NewPacketSocket;
use rusty_enet::{Event, Host, HostSettings, Packet, PeerID, RangeCoder};
pub use session::{Bubble, CONSOLE_HISTORY_LIMIT, Session};
mod config;
pub mod diagnostics;
pub use config::{ConnectionOptions, TransportMode};
pub use session::State;
#[cfg(feature = "mod-menu")]
pub use session::mirror::Mirror;
pub(crate) use session::server_calls;
pub use session::world_name as session_world_name;
pub use session::local_icon_state;
use std::{
    io::Read,
    net::{SocketAddr, UdpSocket},
    path::Path,
    time::Instant,
};

/// Owned transport, polled on the existing Bevy update loop; no background worker.
pub struct Connection {
    host: Host<NewPacketSocket>,
    peer: PeerID,
    transport: TransportMode,
    pub session: Session,
    start: Instant,
    media_config: Option<MediaConfig>,
    media_job: Option<media_job::MediaJob>,
    next_media_log: std::time::Duration,
    pub media_report: Option<media_job::MediaReport>,
    modern_catalog: Option<std::sync::Arc<crate::items::ItemDatabase>>,
    media_template: Option<MediaConfig>,
    endpoint: SocketAddr,
    /// Packet capture in both directions; None (off) by default.
    pub traffic: Option<diagnostics::TrafficLog>,
    /// Simulated latency and loss; clear by default.
    pub conditions: diagnostics::LinkConditions,
    delayed_in: std::collections::VecDeque<(std::time::Duration, Vec<u8>)>,
    delayed_out: std::collections::VecDeque<(std::time::Duration, session::OutboundPacket)>,
    rng: u64,
    last_service: Option<std::time::Duration>,
}
/// How often the game services the network: once per frame, at most 60 times a second.
const SERVICE_INTERVAL: std::time::Duration = std::time::Duration::from_millis(15);

impl Connection {
    pub fn connect(
        endpoint: SocketAddr,
        name: &str,
        cache: Option<&Path>,
        media_config: Option<MediaConfig>,
    ) -> Result<Self, String> {
        Self::connect_with_options(
            endpoint,
            name,
            cache,
            media_config,
            ConnectionOptions::default(),
        )
    }
    pub fn connect_with_options(
        endpoint: SocketAddr,
        name: &str,
        cache: Option<&Path>,
        media_config: Option<MediaConfig>,
        options: ConnectionOptions,
    ) -> Result<Self, String> {
        if endpoint.port() == 0 || endpoint.ip().is_unspecified() || endpoint.ip().is_multicast() {
            return Err("private server requires a unicast IP address and nonzero port".into());
        }
        if !is_private_endpoint(endpoint) && !options.transport.permits_public() {
            return Err(
                "This milestone only connects to loopback or private game endpoints; public endpoints are blocked."
                    .into(),
            );
        }
        let mut wire_cache = cache.map(read_items).transpose()?;
        // Modern sessions already parse the hash-validated catalog. A stale disk
        // copy must never replace a refreshed download during media completion.
        let modern_bytes = if options.profile.modern() {
            None
        } else {
            if wire_cache.as_deref().is_some_and(|b| {
                b.len() >= 2 && u16::from_le_bytes([b[0], b[1]]) >= 12
            }) {
                // The legacy fixture adapts its wire database separately.
                wire_cache.take()
            } else {
                media_config.as_ref()
                    .map(|c| c.assets.join("items.dat"))
                    .filter(|p| p.is_file())
                    .map(|p| read_items(&p))
                    .transpose()?
            }
        };
        let modern_catalog = modern_bytes
            .as_ref()
            .map(|b| {
                crate::items::ItemDatabase::parse_offline(b)
                    .map(std::sync::Arc::new)
                    .map_err(|e| e.to_string())
            })
            .transpose()?
            .filter(|db| db.version >= 12);
        let transport = options.transport;
        let mut session = Session::with_options(name, wire_cache, options)?;
        if session.profile.modern() {
            session.updater = media_config.clone();
        }
        session.start_log();
        let (host, peer) = Self::open_transport(endpoint, transport)?;
        Ok(Self {
            host,
            peer,
            transport,
            session,
            start: Instant::now(),
            media_template: media_config.clone(),
            media_config,
            media_job: None,
            next_media_log: std::time::Duration::ZERO,
            media_report: None,
            modern_catalog,
            endpoint,
            traffic: None,
            conditions: Default::default(),
            delayed_in: Default::default(),
            delayed_out: Default::default(),
            rng: 0x9e37_79b9_7f4a_7c15,
            last_service: Some(std::time::Duration::ZERO),
        })
    }
    /// The game server this connection currently talks to.
    pub fn endpoint(&self) -> SocketAddr {
        self.endpoint
    }
    /// Time since the connection started, the clock the session uses.
    pub fn clock(&self) -> std::time::Duration {
        self.start.elapsed()
    }
    /// Runs `bytes` through the session as if the server had sent them. Errors are
    /// returned instead of failing the session.
    pub fn inject_incoming(&mut self, bytes: &[u8]) -> Result<(), String> {
        let now = self.start.elapsed();
        if let Some(log) = &mut self.traffic {
            log.push(now, false, true, bytes);
        }
        self.session.receive(bytes, now)
    }
    /// Queues an application packet for the server as is.
    pub fn send_raw(&mut self, bytes: Vec<u8>, reliable: bool) {
        self.session.queue_raw(bytes, reliable);
        if let Err(error) = self.queue_outgoing() {
            self.session.fail(error);
        }
    }
    /// Queues several application packets that leave together.
    pub fn send_raw_many(&mut self, packets: impl IntoIterator<Item = Vec<u8>>, reliable: bool) {
        for bytes in packets {
            self.session.queue_raw(bytes, reliable);
        }
        if let Err(error) = self.queue_outgoing() {
            self.session.fail(error);
        }
    }
    fn open_transport(
        endpoint: SocketAddr,
        transport: TransportMode,
    ) -> Result<(Host<NewPacketSocket>, PeerID), String> {
        let socket = UdpSocket::bind(if endpoint.is_ipv4() {
            "0.0.0.0:0"
        } else {
            "[::]:0"
        })
        .map_err(|e| e.to_string())?;
        let socket = NewPacketSocket::new(socket, transport);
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
        Ok((host, peer))
    }

    fn replace_transport(&mut self, endpoint: SocketAddr) -> Result<(), String> {
        // Build before swapping. No peer, compression or queued events cross the hop.
        // Keep the original session clock so redirecting never extends its lifetime.
        let (host, peer) = Self::open_transport(endpoint, self.transport)?;
        self.host = host;
        self.peer = peer;
        self.endpoint = endpoint;
        self.last_service = Some(self.start.elapsed());
        self.delayed_in.clear();
        self.delayed_out.clear();
        self.media_job = None;
        self.media_report = None;
        self.media_config = self.media_template.clone();
        Ok(())
    }

    pub fn poll(&mut self) {
        if matches!(self.session.state, State::Failed(_) | State::Disconnected) {
            return;
        }
        if let Err(error) = self.poll_inner() {
            self.session.fail(error);
        }
        self.session.log.state(&self.session.state);
        if matches!(self.session.state, State::Failed(_)) {
            self.host.peer_mut(self.peer).reset();
        }
        if matches!(self.session.state, State::Failed(_) | State::Disconnected) {
            self.media_job = None;
        }
    }
    fn poll_inner(&mut self) -> Result<(), String> {
        // ENet judges the link for five seconds by its first round trip. Opening a connection
        // makes a slow frame, and the next few then run a few milliseconds apart. Measured
        // there on a near server, the round trip is so short that every later one looks like
        // congestion, and ENet drops movement packets.
        let now = self.start.elapsed();
        let joining = matches!(self.session.state, State::Connecting | State::AwaitHello | State::AwaitAcceptance);
        if joining && self.last_service.is_some_and(|last| now < last + SERVICE_INTERVAL) {
            return Ok(());
        }
        self.last_service = Some(now);
        // Bound event work per frame so a noisy peer cannot starve title input/rendering.
        for _ in 0..64 {
            let now = self.start.elapsed();
            match self.host.service().map_err(|e| e.to_string())? {
                Some(Event::Connect { .. }) => self.session.connected(now),
                Some(Event::Disconnect { .. }) => {
                    self.session.disconnected();
                    break;
                }
                Some(Event::Receive { packet, .. }) => {
                    if let Some(log) = &mut self.traffic {
                        log.push(now, false, false, packet.data());
                    }
                    self.session.observe_packet(false, packet.data());
                    if self.conditions.is_clear() && self.delayed_in.is_empty() {
                        self.session.receive(packet.data(), now)?;
                    } else {
                        // Delivery order is kept: a packet never overtakes an earlier one.
                        let due = (now + self.conditions.delay(&mut self.rng))
                            .max(self.delayed_in.back().map_or(now, |d| d.0));
                        self.delayed_in.push_back((due, packet.data().to_vec()));
                    }
                    // ProcessPacket queues its replies at once: the next service call sends them.
                    self.queue_outgoing()?;
                    if self.session.has_redirect()
                        || matches!(self.session.state, State::Failed(_) | State::Disconnected)
                    {
                        break;
                    }
                }
                None => break,
            }
        }
        while let Some((due, _)) = self.delayed_in.front() {
            let now = self.start.elapsed();
            if *due > now || self.session.has_redirect() || matches!(self.session.state, State::Failed(_)) {
                break;
            }
            let (_, bytes) = self.delayed_in.pop_front().unwrap();
            self.session.receive(&bytes, now)?;
        }
        self.session.tick(self.start.elapsed())?;
        if matches!(self.session.state, State::ItemsValidated { .. })
            && let Some(config) = self.media_config.take()
        {
            let items = self
                .session
                .items
                .clone()
                .ok_or("validated item database missing")?;
            self.session.begin_media(self.start.elapsed())?;
            self.next_media_log = std::time::Duration::ZERO;
            self.media_job = Some(media_job::MediaJob::start(
                items,
                config,
                self.session.cdn.clone(),
            ));
        }
        if let Some(job) = &self.media_job && self.start.elapsed() >= self.next_media_log {
            self.next_media_log = self.start.elapsed() + std::time::Duration::from_secs(3);
            let summary = job.summary();
            self.session.log.event(format_args!("{summary}"));
            auth::diagnostics::update(&summary);
        }
        if let Some(job) = &self.media_job
            && let Some(result) = job.poll()
        {
            let report = result.map_err(|error| {
                let summary = format!("media failed {}", job.summary());
                self.session.log.event(format_args!("{summary}"));
                auth::diagnostics::update(&summary);
                error
            })?;
            let summary = format!("media ready files={} downloaded={} {}",report.files,report.downloaded,job.summary());
            self.session.log.event(format_args!("{summary}"));
            auth::diagnostics::update(&summary);
            if let Some(modern) = self.modern_catalog.take() {
                let wire = self
                    .session
                    .items
                    .as_ref()
                    .ok_or("validated wire items missing")?;
                if modern.records.len() != wire.records.len()
                    || modern.records.iter().zip(&wire.records).any(|(a, b)| {
                        a.id != b.id
                            || a.name != b.name
                            || a.action != b.action
                            || a.collision_type != b.collision_type
                    })
                {
                    return Err(format!(
                        "Local item catalog v{} ({} items) differs from the server catalog v{} ({} items). Select the item file used by this server.",
                        modern.version,
                        modern.records.len(),
                        wire.version,
                        wire.records.len()
                    ));
                }
                println!(
                    "Modern gameplay catalog: version={} records={} (server wire validation retained)",
                    modern.version,
                    modern.records.len()
                );
                self.session.items = Some(modern);
            }
            self.session.media_ready(self.start.elapsed())?;
            self.media_report = Some(report);
            self.media_job = None;
        }
        self.queue_outgoing()?;
        // `logoff` and `Disconnect()` call enet_peer_disconnect after the queued
        // packets; the DISCONNECT event then decides whether to reconnect.
        if std::mem::take(&mut self.session.disconnect_requested) {
            self.host.peer_mut(self.peer).disconnect(0);
            self.host.flush();
        }
        if let Some(endpoint) = self.session.take_redirect() {
            self.host.flush();
            self.replace_transport(endpoint)?;
        }
        Ok(())
    }
    /// Hands the session's packets to ENet. As in the game (5.43 ENetClient.c around the
    /// enet_host_service loop; 5.63 140d452c0), the next service call sends them. Only
    /// connecting and leaving flush.
    fn queue_outgoing(&mut self) -> Result<(), String> {
        let now = self.start.elapsed();
        while let Some(outgoing) = self.session.take_outgoing_packet() {
            if let Some(log) = &mut self.traffic {
                log.push(now, true, false, &outgoing.bytes);
            }
            self.session.observe_packet(true, &outgoing.bytes);
            if !outgoing.reliable && self.conditions.drops(&mut self.rng) {
                continue;
            }
            if !self.conditions.is_clear() || !self.delayed_out.is_empty() {
                let due = (now + self.conditions.delay(&mut self.rng))
                    .max(self.delayed_out.back().map_or(now, |d| d.0));
                self.delayed_out.push_back((due, outgoing));
                continue;
            }
            self.send(outgoing)?;
        }
        while self.delayed_out.front().is_some_and(|d| d.0 <= now) {
            let (_, outgoing) = self.delayed_out.pop_front().unwrap();
            self.send(outgoing)?;
        }
        Ok(())
    }
    fn send(&mut self, outgoing: session::OutboundPacket) -> Result<(), String> {
        let activation = outgoing.bytes.starts_with(&[4, 0, 0, 0, 7]);
        let packet = if outgoing.reliable {
            Packet::reliable(outgoing.bytes)
        } else {
            Packet::unreliable(outgoing.bytes)
        };
        self.host
            .peer_mut(self.peer)
            .send(0, &packet)
            .map_err(|e| e.to_string())?;
        if activation {
            self.session.log.event(format_args!(
                "activation submitted subtype=7 reliable={}",
                outgoing.reliable
            ));
        }
        Ok(())
    }
    pub fn update_progress(&self) -> Option<String> {
        match self.session.state {
            State::AwaitItems { .. } => Some("Downloading item catalog...".into()),
            State::CheckingMedia => self.media_job.as_ref().map(|job|job.status()),
            State::AwaitWorldSelect => Some("Media ready. Waiting for world selection...".into()),
            _ => None,
        }
    }
    pub fn status(&self) -> String {
        self.session.status()
    }
    pub fn move_players(&mut self, input: crate::avatar::Input, dt: f32) {
        if let Err(error) = self.session.step_players(input, dt, self.start.elapsed()) {
            self.session.fail(error);
            return;
        }
        if let Err(error) = self.queue_outgoing() {
            self.session.fail(error);
        }
    }
}
impl Drop for Connection {
    fn drop(&mut self) {
        // disconnect_now discards what is still queued, such as the quit packet.
        self.host.flush();
        self.host.peer_mut(self.peer).disconnect_now(0);
    }
}

pub fn read_items(path: &Path) -> Result<Vec<u8>, String> {
    let file = std::fs::File::open(path)
        .map_err(|error| format!("cannot read item cache {}: {error}", path.display()))?;
    let mut bytes = Vec::new();
    file.take((crate::items::MAX_DATABASE_BYTES + 1) as u64)
        .read_to_end(&mut bytes)
        .map_err(|error| error.to_string())?;
    if bytes.len() > crate::items::MAX_DATABASE_BYTES {
        return Err("item cache exceeds 64 MiB limit".into());
    }
    Ok(bytes)
}
pub fn check_items(path: &Path) -> Result<(), String> {
    let bytes = read_items(path)?;
    let database =
        crate::items::ItemDatabase::parse_offline(&bytes).map_err(|error| error.to_string())?;
    println!(
        "items: validated version={} count={} hash={}",
        database.version,
        database.records.len(),
        crate::items::hash(&bytes)
    );
    Ok(())
}
pub fn probe(
    endpoint: SocketAddr,
    cache: Option<&Path>,
    media_config: Option<MediaConfig>,
    world_name: Option<&str>,
    capture: Option<&Path>,
    movement_probe: bool,
    interactions: bool,
    seeds: bool,
    hazards: bool,
    options: ConnectionOptions,
) -> Result<(), String> {
    let world_goal = media_config.is_some();
    let render_config = media_config.clone();
    let mut connection =
        Connection::connect_with_options(endpoint, "RewriteProbe", cache, media_config, options)?;
    let mut validation_sent = false;
    let mut validation_started = None;
    let mut previous = String::new();
    let mut spawn_wait = None;
    let mut account_confirmed = false;
    loop {
        connection.poll();
        if !account_confirmed && connection.session.account_update.is_some() {
            // No name or credential bytes are printed; only server confirmation.
            println!("login: server confirmed GrowID identity");
            account_confirmed = true;
        }
        // Local state/item metadata only: no raw server messages, tokens or login payloads.
        let label = match &connection.session.state {
            State::Connecting => "connecting",
            State::AwaitHello => "await-hello",
            State::AwaitAcceptance => "await-acceptance",
            State::AwaitItems { .. } => "await-items",
            State::ItemsValidated { .. } => "items-validated",
            State::CheckingMedia => "checking-media",
            State::AwaitWorldSelect => "await-world-select",
            State::WorldSelectReady => "world-select-ready",
            State::JoiningWorld => "joining-world",
            State::WorldLoaded => "world-loaded",
            State::Disconnected => "disconnected",
            State::Failed(_) => "failed",
        };
        if label != previous {
            println!("network: {label}");
            previous = label.into();
        }
        match &connection.session.state {
            State::ItemsValidated {
                version,
                count,
                source,
                hash,
            } if !world_goal => {
                println!(
                    "items: validated version={version} count={count} hash={hash} source={source:?}"
                );
                return Ok(());
            }
            State::WorldSelectReady => {
                if let Some(name) = world_name {
                    if !validation_sent {
                        connection.session.validate_world(name)?;
                        validation_sent = true;
                        validation_started = Some(Instant::now());
                    } else if connection.session.validation.is_some()
                        || validation_started.is_some_and(|t| t.elapsed().as_secs() >= 2)
                    {
                        if let Some((_, available)) = &connection.session.validation {
                            println!("world-validated available={available}");
                        }
                        // Probe's 2s fallback accommodates fixtures ignoring validation; the GUI has no such timeout.
                        connection.session.join_world(name)?;
                    }
                    std::thread::sleep(std::time::Duration::from_millis(5));
                    continue;
                }
                let report = connection
                    .media_report
                    .as_ref()
                    .ok_or("media completion report missing")?;
                println!(
                    "media: validated files={} downloaded={}",
                    report.files, report.downloaded
                );
                let payload = connection
                    .session
                    .world_select
                    .as_ref()
                    .ok_or("world selection payload missing")?;
                println!("world-select: received bytes={}", payload.len());
                return Ok(());
            }
            State::WorldLoaded => {
                if hazards {
                    hazard_probe::run(&mut connection)?;
                }
                if seeds {
                    interaction_probe::run_seeds(&mut connection)?;
                }
                if interactions {
                    interaction_probe::run(&mut connection)?;
                }
                if movement_probe {
                    if connection.session.avatars.local().is_none() {
                        if spawn_wait.get_or_insert(Instant::now()).elapsed()
                            > std::time::Duration::from_secs(10)
                        {
                            return Err("movement probe did not receive local OnSpawn".into());
                        }
                        std::thread::sleep(std::time::Duration::from_millis(5));
                        continue;
                    }
                    let start = connection.session.avatars.local().unwrap().position;
                    let mut highest = start[1];
                    for frame in 0..150 {
                        connection.poll();
                        connection.move_players(
                            crate::avatar::Input {
                                right: (10..75).contains(&frame),
                                jump: (55..75).contains(&frame),
                                jump_pressed: frame == 55,
                                left: false,
                            },
                            0.017,
                        );
                        if let State::Failed(error) = &connection.session.state {
                            return Err(error.clone());
                        }
                        let player = connection
                            .session
                            .avatars
                            .local()
                            .ok_or("avatar lost during movement probe")?;
                        highest = highest.min(player.position[1]);
                        std::thread::sleep(std::time::Duration::from_millis(17));
                    }
                    let player = connection.session.avatars.local().unwrap();
                    if player.position[0] < start[0] + 20.
                        || highest > start[1] - 5.
                        || !player.grounded
                    {
                        return Err("movement probe failed walk/jump/landing checks".into());
                    }
                    println!(
                        "avatar-movement PASS local={} x={:.1}->{:.1} minimum-y={:.1} final-y={:.1} grounded={} (reconstruction-only fixture validation)",
                        player.net_id,
                        start[0],
                        player.position[0],
                        highest,
                        player.position[1],
                        player.grounded
                    );
                }
                let world = connection
                    .session
                    .world
                    .as_ref()
                    .ok_or("loaded world missing")?;
                println!(
                    "world-loaded name={} width={} height={} tiles={} objects={}",
                    String::from_utf8_lossy(&world.name),
                    world.width,
                    world.height,
                    world.tiles.len(),
                    world.objects.len()
                );
                if let Some(path) = capture {
                    let config = render_config.as_ref().ok_or("capture requires assets")?;
                    let resources = crate::render::Resources::load(&config.assets)?;
                    let items = connection.session.items.as_ref().ok_or("missing items")?;
                    let mut renderer = crate::world_view::WorldRenderer::default();
                    renderer.load(world, items, &config.assets, &config.cache)?;
                    renderer.load_inventory(
                        &connection.session.inventory,
                        items,
                        &config.assets,
                        &config.cache,
                    )?;
                    let mut canvas = crate::render::Canvas::new(1024, 768);
                    renderer.draw(
                        &mut canvas,
                        &resources,
                        world,
                        items,
                        &connection.session.avatars,
                        &connection.session.inventory,
                        0,
                    );
                    canvas.write_png(path)?;
                }
                return Ok(());
            }
            State::Failed(error) => {
                // The listener's rejection arrives as an `action|log` notice, not
                // a terminal packet; surface it with the timeout/diagnostic.
                return Err(match connection.session.server_message.as_deref() {
                    Some(message) => format!("{error} (server: {message})"),
                    None => error.clone(),
                });
            }
            State::Disconnected => {
                return Err("server disconnected before item validation completed".into());
            }
            _ => std::thread::sleep(std::time::Duration::from_millis(5)),
        }
    }
}

#[test]
fn transport_replacement_uses_a_new_socket_and_keeps_the_session_clock() {
    let sink = UdpSocket::bind("127.0.0.1:0").unwrap();
    sink.set_read_timeout(Some(std::time::Duration::from_secs(2))).unwrap();
    let address = sink.local_addr().unwrap();
    let mut client = Connection::connect(address, "Fixture", None, None).unwrap();
    let started = client.start;
    let mut buffer = [0u8; 2048];
    let (_, first) = sink.recv_from(&mut buffer).unwrap();
    client.replace_transport(address).unwrap();
    let (_, second) = sink.recv_from(&mut buffer).unwrap();
    assert_ne!(first.port(), second.port());
    assert_eq!(client.start, started);
    assert_eq!(client.transport, TransportMode::Private);
}
