//! The start options, read from the command line.
use super::smoke::Script;
use crate::network::{
    ConnectionOptions, MediaConfig, TransportMode, auth::HttpAuthProvider, discovery, session_world_name,
};
use crate::protocol::{self, ProtocolVersion};
use crate::render::Page;
use std::{net::SocketAddr, path::PathBuf};

/// A folder with this file holds the original game's assets.
const TITLE_ART: &str = "interface/large/game_title.rttex";

/// The options that still leave a plain desktop launch, which opens the live menu.
const PLAIN: [&str; 8] =
    ["--screen", "--size", "--no-audio", "--assets", "--save", "--time", "--control", "--cpu-render"];

const HELP: &str = "  --benchmark-window NEW.csv  Real Bevy window with offline synthetic gameplay; frame/composition/upload timings, then exit
  --benchmark NEW.csv  Offline CPU rendering/movement benchmark using original assets and a synthetic world
  --benchmark-samples N  Measured iterations per case (default 120), with 10 warmups
  --multiplayer-probe   Three live clients directly into TEST: movement, chat, edits and departures (fresh isolated server only)
  --world-load-probe NAME  Login, validate, request and parse a world
  --movement-probe NAME    Also check local spawn, walking, jumping and landing
  --world-capture FILE.png Capture the world or movement probe
  --screen world-select  Offline selector layout preview
  --world-select-probe  Headless login/items/media/enter_game/world-select response
  --media-cache DIR     Download overlay (default LocalAppData/GrowtopiaRewrite/cache)
  --live            Interactive 5.62 Grow ID with automatic server selection
  --game-version V  Modern game_version to send (default 5.63; live mode follows server update notices)
  --server IP:PORT  Explicit ENet endpoint
  --discover HOST[:PORT]  Private server_data.php endpoint discovery
  --native-enet     Use native framing with a modern private endpoint
  --growid NAME     Account login name (2.994); needs --growid-password-file
  --growid-password-file FILE  Password bytes minus trailing CR/LF
  --protocol VERSION  2.994 (default) or 5.62
  --login-file FILE  Fresh initial modern login fields (never logged)
  --transfer-login-file FILE  Full login template after token-only authentication
  --skin-color U32  Send modern skin selection once after spawn
  --network-probe   Headless guest login and item validation; requires --server or --discover
  --items FILE      Read-only modern catalog or matching wire cache
  --check-items FILE Validate items offline (versions 1..27)
Growtopia 2.994 title menus (standalone Rust/Bevy)
  --assets DIR       Original game asset directory
  --save FILE        Read this save and never change it (default: own settings in LocalAppData/GrowtopiaRewrite/save.dat)
  --size WIDTHxHEIGHT
  --screen title|online|options|about
  --no-audio
  --cpu-render       Draw without the GPU
  --capture FILE.png Render a deterministic menu frame and exit
  --time SECONDS     Capture animation time (default 3)
  --smoke-test       Exercise Bevy rendering and menu flow, then exit
  --write-save FILE  Also export this session's settings to a NEW file on exit
The original game's save is only read, to import settings on first launch.";

pub(super) struct Options {
    /// The original game's assets.
    pub root: PathBuf,
    /// Explicit `--save`; None selects this client's own save.
    pub save: Option<PathBuf>,
    pub write_save: Option<PathBuf>,
    pub items: Option<PathBuf>,
    pub media_cache: PathBuf,
    pub page: Page,
    pub size: (u32, u32),
    pub cpu_render: bool,
    pub no_audio: bool,
    /// Leave the server's audio files out of the sign-in media check.
    pub skip_audio_media: bool,
    pub control: bool,

    pub server: Option<SocketAddr>,
    pub discover: Option<(String, u16)>,
    pub connection: ConnectionOptions,
    pub live: bool,
    pub account_mode: bool,
    pub auth_server: String,

    /// Draw one menu frame, as it looks after `time` seconds, into this file.
    pub capture: Option<PathBuf>,
    pub time: f32,
    pub check_items: Option<PathBuf>,
    pub benchmark: Option<PathBuf>,
    pub benchmark_window: bool,
    pub benchmark_samples: usize,
    /// Sign in to the official server with this Grow ID, without a window.
    pub official_login: Option<String>,
    pub official_login_connect: bool,
    pub probe: Probe,
    pub smoke: Option<Script>,
}

/// Headless checks against a private server. Most options here imply the ones before them.
#[derive(Default)]
pub(super) struct Probe {
    pub network: bool,
    pub world_select: bool,
    pub world: Option<String>,
    pub capture: Option<PathBuf>,
    pub movement: bool,
    pub check: Option<WorldCheck>,
    pub permissions: bool,
    pub multiplayer: bool,
}

/// What a probe tries out in the world it entered.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum WorldCheck {
    Interactions,
    Seeds,
    Hazards,
    Dialogs,
    Doors,
}

impl Probe {
    fn select_world(&mut self) {
        self.network = true;
        self.world_select = true;
    }

    fn enter(&mut self, world: String) -> Result<(), String> {
        session_world_name(&world)?;
        self.world = Some(world);
        self.select_world();
        Ok(())
    }
}

/// The part of the command line that is still to be read.
struct Args<'a>(&'a mut dyn Iterator<Item = String>);

impl Args<'_> {
    /// The value after an option.
    fn value(&mut self, missing: &str) -> Result<String, String> {
        self.0.next().ok_or_else(|| missing.into())
    }

    fn path(&mut self, missing: &str) -> Result<PathBuf, String> {
        self.value(missing).map(PathBuf::from)
    }
}

/// What only matters until all options are read.
#[derive(Default)]
struct Given {
    root: Option<PathBuf>,
    special: bool,
    auth_server: bool,
    game_version: Option<String>,
    grow_id: Option<String>,
    grow_id_password: Option<String>,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            root: PathBuf::new(),
            save: None,
            write_save: None,
            items: None,
            media_cache: crate::network::default_media_cache(),
            page: Page::Title,
            size: (1024, 768),
            cpu_render: false,
            no_audio: false,
            skip_audio_media: false,
            control: false,
            server: None,
            discover: None,
            connection: ConnectionOptions::default(),
            live: false,
            account_mode: false,
            auth_server: "http://127.0.0.1:17092/mock-auth".into(),
            capture: None,
            time: 3.,
            check_items: None,
            benchmark: None,
            benchmark_window: false,
            benchmark_samples: 120,
            official_login: None,
            official_login_connect: false,
            probe: Probe::default(),
            smoke: None,
        }
    }
}

impl Options {
    pub fn parse(mut args: impl Iterator<Item = String>) -> Result<Self, String> {
        let mut args = Args(&mut args);
        let mut options = Self::default();
        let mut given = Given { special: cfg!(target_os = "ios"), ..Default::default() };
        while let Some(option) = args.0.next() {
            given.special |= !PLAIN.contains(&option.as_str());
            let known = options.read_setup(&option, &mut args, &mut given)?
                || options.read_connection(&option, &mut args, &mut given)?
                || options.read_check(&option, &mut args)?
                || options.read_probe(&option, &mut args)?;
            if !known {
                return Err(format!("unknown argument {option}; use --help"));
            }
        }
        options.finish(given)
    }

    /// Where the client finds the server's files.
    pub fn media(&self, no_audio: bool) -> MediaConfig {
        MediaConfig { no_audio, assets: self.root.clone(), cache: self.media_cache.clone() }
    }

    /// Files, window and sound. False if the option is none of these.
    fn read_setup(&mut self, option: &str, args: &mut Args, given: &mut Given) -> Result<bool, String> {
        match option {
            "--assets" => given.root = Some(args.path("--assets needs a directory")?),
            "--save" => self.save = Some(args.path("--save needs a path")?),
            "--write-save" => self.write_save = Some(args.path("--write-save needs a new output path")?),
            "--items" => self.items = Some(args.path("--items needs a read-only cache path")?),
            "--media-cache" => {
                self.media_cache = args.path("--media-cache needs a directory outside supplied assets")?;
            }
            "--screen" => {
                self.page = Page::parse(&args.value("--screen needs title, online, options, or about")?)?;
            }
            "--size" => self.size = window_size(&args.value("--size needs WIDTHxHEIGHT")?)?,
            "--cpu-render" => self.cpu_render = true,
            "--no-audio" => self.no_audio = true,
            "--control" => self.control = true,
            "--help" | "-h" => {
                println!("{HELP}");
                std::process::exit(0);
            }
            _ => return Ok(false),
        }
        Ok(true)
    }

    /// The server and how to sign in to it.
    fn read_connection(&mut self, option: &str, args: &mut Args, given: &mut Given) -> Result<bool, String> {
        match option {
            "--server" => {
                let address = args.value("--server needs IP:PORT")?;
                let address = address.parse().map_err(|_| "--server needs IP:PORT (IPv6: [IP]:PORT)")?;
                self.server = Some(address);
            }
            "--discover" => {
                let host = args.value("--discover needs HOST[:PORT]")?;
                self.discover = Some(discovery::parse_host_port(&host, discovery::DEFAULT_PORT)?);
            }
            "--live" => self.live = true,
            "--protocol" => self.connection.profile = args.value("--protocol needs 2.994 or 5.62")?.parse()?,
            "--game-version" => {
                given.game_version = Some(args.value("--game-version needs a value such as 5.63")?);
            }
            "--skin-color" => {
                let color = args.value("--skin-color needs a u32 color")?;
                self.connection.skin_color = Some(color.parse().map_err(|_| "invalid --skin-color u32")?);
            }
            "--login-file" | "--transfer-login-file" => {
                let path = args.value("login option needs a path")?;
                let text = std::fs::read_to_string(path).map_err(|_| "unable to read login template")?;
                let text = Some(text.replace("\r\n", "\n"));
                if option == "--login-file" {
                    self.connection.login = text;
                } else {
                    self.connection.transfer_login = text;
                }
            }
            "--growid" => given.grow_id = Some(args.value("--growid needs the account name")?),
            "--growid-password-file" => {
                let path = args.value("password file needs a path")?;
                let text = std::fs::read_to_string(path).map_err(|_| "unable to read GrowID password file")?;
                given.grow_id_password = Some(text.trim_end_matches(['\r', '\n']).to_string());
            }
            "--auth-server" => {
                given.auth_server = true;
                self.auth_server =
                    args.value("--auth-server needs a loopback URL such as http://127.0.0.1:17092/mock-auth")?;
            }
            "--auth-mode" => {
                self.account_mode = match args.value("--auth-mode needs guest or account")?.as_str() {
                    "guest" => false,
                    "account" => true,
                    _ => return Err("--auth-mode must be guest or account".into()),
                };
            }
            "--native-enet" => self.connection.transport = TransportMode::ModernPrivate,
            "--allow-public" => self.connection.transport = TransportMode::StandardPublic,
            _ => return Ok(false),
        }
        Ok(true)
    }

    /// Runs that check, measure or capture something instead of playing.
    fn read_check(&mut self, option: &str, args: &mut Args) -> Result<bool, String> {
        match option {
            "--capture" => self.capture = Some(args.path("--capture needs a PNG path")?),
            "--time" => {
                self.time = args.value("--time needs seconds")?.parse::<f32>().map_err(|e| e.to_string())?;
                if !self.time.is_finite() || self.time < 0. {
                    return Err("--time must be finite and nonnegative".into());
                }
            }
            "--check-items" => self.check_items = Some(args.path("--check-items needs a database path")?),
            "--benchmark" | "--benchmark-window" => {
                self.benchmark_window = option == "--benchmark-window";
                self.benchmark = Some(args.path("--benchmark needs a new CSV path")?);
            }
            "--benchmark-samples" => {
                let count = args.value("--benchmark-samples needs a count")?;
                self.benchmark_samples = count.parse().map_err(|_| "invalid benchmark sample count")?;
                if !(10..=10000).contains(&self.benchmark_samples) {
                    return Err("benchmark samples must be between 10 and 10000".into());
                }
            }
            "--official-login-probe" => {
                self.official_login = Some(args.value("--official-login-probe needs a Grow ID")?);
            }
            "--official-login-connect" => self.official_login_connect = true,
            "--smoke-test" | "--smoke-audio" => {
                self.add_script(Script::Menus);
                self.no_audio = option == "--smoke-test";
            }
            "--auth-smoke" => self.add_script(Script::SignIn),
            "--auth-cancel-smoke" => self.add_script(Script::Cancel),
            "--auth-confirm-smoke" => self.add_script(Script::Unconfirmed),
            "--auth-dismiss-smoke" => self.add_script(Script::Dismiss),
            _ => return Ok(false),
        }
        Ok(true)
    }

    fn add_script(&mut self, script: Script) {
        self.smoke = self.smoke.max(Some(script));
    }

    /// Headless checks against a private server.
    fn read_probe(&mut self, option: &str, args: &mut Args) -> Result<bool, String> {
        let probe = &mut self.probe;
        let check = match option {
            "--interaction-probe" => Some(WorldCheck::Interactions),
            "--seed-probe" => Some(WorldCheck::Seeds),
            "--hazard-probe" => Some(WorldCheck::Hazards),
            "--dialog-probe" => Some(WorldCheck::Dialogs),
            "--door-probe" => Some(WorldCheck::Doors),
            _ => None,
        };
        if check.is_some() {
            probe.enter(args.value("--interaction-probe needs a world name")?)?;
            probe.check = check;
            return Ok(true);
        }
        match option {
            "--network-probe" => probe.network = true,
            "--world-select-probe" => probe.select_world(),
            "--world-load-probe" => probe.enter(args.value("--world-load-probe needs a world name")?)?,
            "--movement-probe" => {
                probe.enter(args.value("--movement-probe needs a world name")?)?;
                probe.movement = true;
            }
            "--permissions-probe" => {
                probe.select_world();
                probe.permissions = true;
            }
            "--multiplayer-probe" => {
                probe.enter("TEST".into())?;
                probe.multiplayer = true;
            }
            "--world-capture" => probe.capture = Some(args.path("--world-capture needs a new PNG path")?),
            _ => return Ok(false),
        }
        Ok(true)
    }

    /// Applies defaults and refuses options that do not fit together.
    fn finish(mut self, given: Given) -> Result<Self, String> {
        if self.official_login_connect && (self.server.is_some() || self.discover.is_some()) {
            return Err("Account connections require the server returned by discovery.".into());
        }
        // A plain desktop launch uses the live menu. Explicit CLI profiles,
        // fixtures and probes retain their existing defaults.
        if !given.special {
            // Sound plays, but sign-in does not wait for the server's audio files: a failed
            // download would stop it, and playback reads only the installed files.
            self.skip_audio_media = true;
            self.live = true;
            self.connection.profile = ProtocolVersion::Modern562;
        }
        self.skip_audio_media |= self.no_audio;
        if self.live {
            self.check_live(&given)?;
            self.account_mode = true;
        }
        self.pick_game_version(given.game_version.as_deref())?;
        if self.probe.network && self.server.is_none() {
            self.locate_probe_server()?;
        }
        self.check_combinations()?;
        self.root = self.find_root(given.root)?;
        self.connection.validate()?;
        self.apply_grow_id(given.grow_id, given.grow_id_password)?;
        self.check_accounts()?;
        self.root = self.root.canonicalize().map_err(|e| e.to_string())?;
        Ok(self)
    }

    fn check_live(&self, given: &Given) -> Result<(), String> {
        let connection = &self.connection;
        if !connection.profile.modern()
            || self.server.is_some()
            || self.discover.is_some()
            || given.auth_server
            || self.probe.network
            || self.official_login.is_some()
            || self.official_login_connect
            || connection.login.is_some()
            || connection.transfer_login.is_some()
            || self.smoke.is_some()
        {
            return Err("--live requires interactive --protocol 5.62 without server overrides, templates, probes or smoke tests".into());
        }
        Ok(())
    }

    /// An explicit version wins; otherwise live mode resumes the version the
    /// live server last accepted after an update notice.
    fn pick_game_version(&self, given: Option<&str>) -> Result<(), String> {
        if let Some(version) = given {
            protocol::set_modern_version(version)?;
        } else if self.live
            && let Some(version) = crate::storage::load_game_version()
        {
            let _ = protocol::set_modern_version(&version);
        }
        Ok(())
    }

    fn locate_probe_server(&mut self) -> Result<(), String> {
        let (host, port) =
            self.discover.as_ref().ok_or("--network-probe requires --server IP:PORT or --discover HOST[:PORT]")?;
        let located = discovery::locate(host, *port, self.connection.profile.version())
            .map_err(|error| format!("discovery failed: {error}"))?;
        self.connection.server_proto = located.proto;
        self.connection.meta = located.meta;
        self.server = Some(located.endpoint);
        Ok(())
    }

    fn check_combinations(&self) -> Result<(), String> {
        let exports = self.capture.is_some() || self.smoke.is_some() || self.write_save.is_some();
        let busy = self.probe.network || self.server.is_some() || exports;
        if self.benchmark.is_some() && (busy || self.check_items.is_some()) {
            return Err("--benchmark cannot be combined with networking, captures, smoke or save export".into());
        }
        if self.probe.capture.is_some() && self.probe.world.is_none() {
            return Err("--world-capture requires --world-load-probe".into());
        }
        if self.probe.capture.as_ref().is_some_and(|path| path.exists()) {
            return Err("world capture output must be a new file".into());
        }
        if self.probe.network && exports {
            return Err("--network-probe cannot be combined with capture, smoke or save export".into());
        }
        if self.check_items.is_some() && (busy || self.items.is_some()) {
            return Err("--check-items is a standalone offline check".into());
        }
        Ok(())
    }

    /// The asset folder: the given one, the installed game's for live play, or one nearby.
    fn find_root(&self, given: Option<PathBuf>) -> Result<PathBuf, String> {
        let installed = || {
            let base = std::env::var_os("LOCALAPPDATA").filter(|_| self.live)?;
            Some(PathBuf::from(base).join("Growtopia")).filter(|path| path.join(TITLE_ART).is_file())
        };
        let needs_art = !self.probe.network && self.check_items.is_none();
        let root = match given.or_else(installed) {
            Some(path) => path,
            None if (self.probe.network && !self.probe.world_select) || self.check_items.is_some() => {
                std::env::current_dir().map_err(|e| e.to_string())?
            }
            None => find_assets().ok_or("cannot find original assets; use --assets DIRECTORY")?,
        };
        if needs_art && !root.join(TITLE_ART).is_file() {
            return Err(format!("{} does not contain the original game assets", root.display()));
        }
        Ok(root)
    }

    fn apply_grow_id(&mut self, name: Option<String>, password: Option<String>) -> Result<(), String> {
        match (name, password) {
            (None, None) => Ok(()),
            (Some(_), Some(_)) if self.connection.profile.modern() => {
                Err("--growid requires the 2.994 protocol; 5.62 uses login templates".into())
            }
            (Some(name), Some(password)) => {
                self.connection.grow_id = Some((name, password));
                Ok(())
            }
            _ => Err("--growid and --growid-password-file must be used together".into()),
        }
    }

    fn check_accounts(&mut self) -> Result<(), String> {
        let modern = self.connection.profile.modern();
        if self.smoke.is_some_and(Script::signs_in) {
            if !modern {
                return Err("auth smoke modes require --protocol 5.62".into());
            }
            self.account_mode = true;
        }
        if self.account_mode && !self.live {
            if !modern {
                return Err("--auth-mode account requires --protocol 5.62".into());
            }
            HttpAuthProvider::new(&self.auth_server)?;
        }
        Ok(())
    }
}

fn window_size(text: &str) -> Result<(u32, u32), String> {
    let (width, height) = text.split_once('x').ok_or("--size needs WIDTHxHEIGHT")?;
    let width = width.parse().map_err(|_| "invalid width")?;
    let height = height.parse().map_err(|_| "invalid height")?;
    if !(320..=3840).contains(&width) || !(240..=2160).contains(&height) {
        return Err("size must be between 320x240 and 3840x2160".into());
    }
    Ok((width, height))
}

fn find_assets() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?.parent()?.to_path_buf();
    let cwd = std::env::current_dir().ok()?;
    let mut candidates = vec![exe.clone(), cwd.clone(), cwd.join("gameFiles/Growtopia v2-994")];
    for parent in exe.ancestors().chain(cwd.ancestors()).take(12) {
        candidates.push(parent.join("gameFiles/Growtopia v2-994"));
    }
    candidates.into_iter().find(|path| path.join(TITLE_ART).is_file())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Runs a check with an asset folder that passes for the original's.
    fn with_assets(name: &str, check: impl FnOnce(&dyn Fn(&[&str]) -> Result<Options, String>)) {
        let root = std::env::temp_dir().join(format!("growtopia-rs-{name}-{}", std::process::id()));
        std::fs::create_dir_all(root.join("interface/large")).unwrap();
        std::fs::write(root.join(TITLE_ART), b"").unwrap();
        check(&|extra: &[&str]| {
            let args = ["--assets".into(), root.to_string_lossy().into_owned()];
            Options::parse(args.into_iter().chain(extra.iter().map(|a| a.to_string())))
        });
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn a_plain_launch_has_sound_but_skips_server_audio_files() {
        with_assets("launch", |parse| {
            let plain = parse(&[]).unwrap();
            let silent = parse(&["--no-audio"]).unwrap();
            assert!(!plain.no_audio && plain.skip_audio_media);
            assert!(silent.no_audio && silent.skip_audio_media);
        });
    }

    #[test]
    fn a_probe_option_turns_on_what_it_needs() {
        with_assets("probe", |parse| {
            let server = ["--server", "127.0.0.1:17091"];
            let probe = |extra: &[&str]| parse(&[&server[..], extra].concat()).unwrap().probe;
            let select = probe(&["--world-select-probe"]);
            assert!(select.network && select.world_select && select.world.is_none());
            let doors = probe(&["--seed-probe", "ONE", "--door-probe", "TWO"]);
            assert!(doors.network && doors.world_select && doors.check == Some(WorldCheck::Doors));
            assert_eq!(doors.world.as_deref(), Some("TWO"));
            let players = probe(&["--multiplayer-probe"]);
            assert!(players.multiplayer && players.world.as_deref() == Some("TEST"));
        });
    }

    #[test]
    fn options_that_do_not_fit_together_are_refused() {
        with_assets("refused", |parse| {
            let error = |extra: &[&str]| parse(extra).err().unwrap_or_default();
            assert!(error(&["--live", "--protocol", "5.62", "--smoke-test"]).starts_with("--live requires"));
            assert!(error(&["--benchmark", "x.csv", "--smoke-test"]).starts_with("--benchmark cannot"));
            assert!(error(&["--auth-smoke"]).contains("--protocol 5.62"));
            assert!(error(&["--growid", "Name"]).contains("must be used together"));
            assert!(error(&["--size", "100x100"]).starts_with("size must be"));
            assert_eq!(error(&["--nonsense"]), "unknown argument --nonsense; use --help");
        });
    }
}
