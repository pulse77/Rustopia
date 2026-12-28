//! Runs that never open the game window: benchmarks, and checks against a server.
use super::options::{Options, WorldCheck};
use crate::network::{
    self, Connection, ConnectionOptions, State, TransportMode,
    auth::{AccountInfo, AuthSession, SessionToken},
    official_login::{self, OfficialLogin},
};
use crate::protocol::ProtocolVersion;
use std::{
    path::Path,
    time::{Duration, Instant},
};

pub(super) fn benchmark(options: &Options, output: &Path) -> Result<(), String> {
    let (root, items) = (&options.root, options.items.as_deref());
    let (size, samples) = (options.size, options.benchmark_samples);
    if options.benchmark_window {
        crate::benchmark::run_window(root, items, output, size, samples, options.cpu_render)
    } else {
        crate::benchmark::run(root, items, output, size, samples)
    }
}

/// Signs in to the official server with a password from the environment.
pub(super) fn official_login(options: &Options, account: &str) -> Result<(), String> {
    let password =
        std::env::var("GT_OFFICIAL_PASSWORD").map_err(|_| "set GT_OFFICIAL_PASSWORD for the official login probe")?;
    let login = official_login::probe(account, &password)?;
    println!(
        "official-login: account={} endpoint={} token_length={} maintenance={:?}",
        login.account,
        login.endpoint,
        login.token.len(),
        login.maintenance
    );
    if options.official_login_connect {
        official_connect(&login, options.items.as_deref())?;
    }
    Ok(())
}

fn official_connect(login: &OfficialLogin, items: Option<&Path>) -> Result<(), String> {
    let session = AuthSession {
        token: SessionToken::new(login.token.clone()),
        account: AccountInfo::new(login.account.clone(), "growtopia", 2),
        expires_in: Duration::from_secs(3600),
    };
    let options = ConnectionOptions {
        profile: ProtocolVersion::Modern562,
        auth_session: Some(session),
        transport: TransportMode::ModernLive,
        ..Default::default()
    };
    let mut connection = Connection::connect_with_options(login.endpoint, &login.account, items, None, options)?;
    let deadline = Instant::now() + Duration::from_secs(30);
    let mut last = String::new();
    loop {
        connection.poll();
        let label = format!("{:?}", connection.session.state);
        if label != last {
            println!("official-connect: {label}");
            last = label;
        }
        match &connection.session.state {
            State::WorldSelectReady | State::WorldLoaded => break,
            State::Failed(error) => return Err(format!("official game connection failed: {error}")),
            State::Disconnected => return Err("official game connection disconnected".into()),
            _ => {}
        }
        if Instant::now() > deadline {
            return Err("official game connection timed out".into());
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    println!("official-connect: reached {:?} (no token or credentials printed)", connection.session.state);
    Ok(())
}

/// Plays one of the scripted checks against a private server.
pub(super) fn network(options: &Options) -> Result<(), String> {
    let server = options.server.unwrap();
    let items = options.items.as_deref();
    let media = options.media(options.no_audio);
    let probe = &options.probe;
    let world = probe.world.as_deref();
    if probe.check == Some(WorldCheck::Doors) {
        if world != Some("TEST") {
            return Err("door probe requires the isolated TEST door fixture".into());
        }
        return network::door_probe::run(server, items, media);
    }
    if probe.permissions {
        return network::permissions_probe::run(server, items, media);
    }
    if probe.check == Some(WorldCheck::Dialogs) {
        return network::dialog_probe::run(server, items, media);
    }
    if probe.multiplayer {
        return network::multiplayer_probe(server, items, media, probe.capture.as_deref());
    }
    network::probe(
        server,
        items,
        probe.world_select.then_some(media),
        world,
        probe.capture.as_deref(),
        probe.movement,
        probe.check == Some(WorldCheck::Interactions),
        probe.check == Some(WorldCheck::Seeds),
        probe.check == Some(WorldCheck::Hazards),
        options.connection.clone(),
    )
}
