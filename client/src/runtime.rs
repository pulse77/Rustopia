#[path = "login_screen.rs"]
mod login_screen;
use crate::links::launch as launch_link;
use crate::network::auth::{AuthProvider, AuthState, HttpAuthProvider};
use crate::secondary::SecondaryState;
use crate::{
    render::{self, Action, Canvas, Page, Resources, View},
    save::{self, Save, TitleSettings},
    storage,
};
use bevy::{
    asset::RenderAssetUsages,
    audio::Volume,
    image::ImageSampler,
    input::{
        keyboard::{Key, KeyboardInput},
        mouse::MouseWheel,
    },
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
    window::{PrimaryWindow, WindowResolution},
    winit::WinitSettings,
};
use std::path::PathBuf;

struct Options {
    server: Option<std::net::SocketAddr>,
    connection_options: crate::network::ConnectionOptions,
    network_probe: bool,
    world_select_probe: bool,
    world_load_probe: Option<String>,
    world_capture: Option<PathBuf>,
    movement_probe: bool,
    interaction_probe: bool,
    dialog_probe: bool,
    door_probe: bool,
    permissions_probe: bool,
    seed_probe: bool,
    hazard_probe: bool,
    multiplayer_probe: bool,
    media_cache: PathBuf,
    items: Option<PathBuf>,
    check_items: Option<PathBuf>,
    benchmark: Option<PathBuf>,
    benchmark_window: bool,
    benchmark_samples: usize,
    root: PathBuf,
    /// Explicit `--save`; None selects this client's own save.
    save: Option<PathBuf>,
    page: Page,
    capture: Option<PathBuf>,
    time: f32,
    size: (u32, u32),
    no_audio: bool,
    control: bool,
    smoke: bool,
    write_save: Option<PathBuf>,
    discover: Option<(String, u16)>,
    live: bool,
    auth_server: String,
    auth_account_mode: bool,
    auth_smoke: bool,
    auth_cancel_smoke: bool,
    auth_confirm_smoke: bool,
    auth_dismiss_smoke: bool,
    official_login_probe: Option<String>,
    official_login_connect: bool,
}

fn edit_chat_text(draft: &mut String, event: &KeyboardInput, ctrl: bool) {
    if !event.state.is_pressed() || ctrl {
        return;
    }
    if event.key_code == KeyCode::Backspace {
        draft.pop();
        return;
    }
    // Handle named/physical Space once, even if the event also supplies text.
    let text = if event.key_code == KeyCode::Space || event.logical_key == Key::Space {
        " "
    } else if let Some(text) = &event.text {
        text.as_str()
    } else if let Key::Character(text) = &event.logical_key {
        text.as_str()
    } else {
        return;
    };
    for ch in text.chars() {
        if !ch.is_control() && ch != '|' && draft.len() + ch.len_utf8() <= 256 {
            draft.push(ch);
        }
    }
}

#[cfg(test)]
mod chat_input_tests {
    use super::*;
    #[test]
    fn space_variants_insert_once_and_keep_word_separators() {
        let mut event = KeyboardInput {
            key_code: KeyCode::Space,
            logical_key: Key::Space,
            state: bevy::input::ButtonState::Pressed,
            text: Some(" ".into()),
            repeat: false,
            window: Entity::PLACEHOLDER,
        };
        for logical in [
            Key::Space,
            Key::Character(" ".into()),
            Key::Unidentified(bevy::input::keyboard::NativeKey::Unidentified),
        ] {
            event.logical_key = logical;
            let mut draft = "hello".to_string();
            edit_chat_text(&mut draft, &event, false);
            assert_eq!(draft, "hello ");
            event.key_code = KeyCode::KeyW;
            event.logical_key = Key::Character("world".into());
            event.text = Some("world".into());
            edit_chat_text(&mut draft, &event, false);
            assert_eq!(draft, "hello world");
            event.state = bevy::input::ButtonState::Released;
            edit_chat_text(&mut draft, &event, false);
            assert_eq!(draft, "hello world");
            event.state = bevy::input::ButtonState::Pressed;
            event.key_code = KeyCode::Space;
            event.text = Some(" ".into());
            edit_chat_text(&mut draft, &event, true);
            assert_eq!(draft, "hello world");
        }
        let mut full = "a".repeat(256);
        edit_chat_text(&mut full, &event, false);
        assert_eq!(full.len(), 256);
    }
}
impl Options {
    fn parse(mut args: impl Iterator<Item = String>) -> Result<Self, String> {
        let mut root = None;
        let mut save = None;
        let mut page = Page::Title;
        let mut capture = None;
        let mut time = 3.;
        let mut size = (1024, 768);
        let mut no_audio = false;
        let mut smoke = false;
        let mut write_save = None;
        let mut server = None;
        let mut discover = None;
        let mut live = false;
        let mut control = false;
        let mut custom_auth = false;
        let mut auth_server = "http://127.0.0.1:17092/mock-auth".to_string();
        let mut auth_account_mode = false;
        let mut auth_smoke = false;
        let mut auth_cancel_smoke = false;
        let mut auth_confirm_smoke = false;
        let mut auth_dismiss_smoke = false;
        let mut official_login_probe = None;
        let mut official_login_connect = false;
        let mut game_version = None;
        let mut connection_options = crate::network::ConnectionOptions::default();
        let mut growid = None;
        let mut growid_password = None;
        let mut network_probe = false;
        let mut world_select_probe = false;
        let mut world_load_probe = None;
        let mut world_capture = None;
        let mut movement_probe = false;
        let mut interaction_probe = false;
        let mut dialog_probe = false;
        let mut door_probe = false;
        let mut permissions_probe = false;
        let mut seed_probe = false;
        let mut hazard_probe = false;
        let mut multiplayer_probe = false;
        let mut media_cache = crate::network::default_media_cache();
        let mut items = None;
        let mut check_items = None;
        let mut benchmark = None;
        let mut benchmark_window = false;
        let mut benchmark_samples = 120;
        let mut desktop_defaults = !cfg!(target_os = "ios");
        while let Some(arg) = args.next() {
            desktop_defaults &= matches!(arg.as_str(), "--screen" | "--size" | "--no-audio" | "--assets" | "--save" | "--time" | "--control");
            match arg.as_str() {
                "--benchmark" | "--benchmark-window" => {
                    benchmark_window = arg == "--benchmark-window";
                    benchmark = Some(PathBuf::from(
                        args.next().ok_or("--benchmark needs a new CSV path")?,
                    ));
                }
                "--benchmark-samples" => {
                    benchmark_samples = args
                        .next()
                        .ok_or("--benchmark-samples needs a count")?
                        .parse()
                        .map_err(|_| "invalid benchmark sample count")?;
                    if !(10..=10000).contains(&benchmark_samples) {
                        return Err("benchmark samples must be between 10 and 10000".into());
                    }
                }
                "--protocol" => {
                    connection_options.profile = args
                        .next()
                        .ok_or("--protocol needs 2.994 or 5.62")?
                        .parse()?;
                }
                "--skin-color" => {
                    connection_options.skin_color = Some(
                        args.next()
                            .ok_or("--skin-color needs a u32 color")?
                            .parse()
                            .map_err(|_| "invalid --skin-color u32")?,
                    );
                }
                "--login-file" | "--transfer-login-file" => {
                    let path = args.next().ok_or("login option needs a path")?;
                    let text = std::fs::read_to_string(path)
                        .map_err(|_| "unable to read login template")?
                        .replace("\r\n", "\n");
                    if arg == "--login-file" {
                        connection_options.login = Some(text);
                    } else {
                        connection_options.transfer_login = Some(text);
                    }
                }
                "--growid" => growid = Some(args.next().ok_or("--growid needs the account name")?),
                "--growid-password-file" => {
                    let path = args.next().ok_or("password file needs a path")?;
                    let text = std::fs::read_to_string(path)
                        .map_err(|_| "unable to read GrowID password file")?;
                    growid_password = Some(text.trim_end_matches(['\r', '\n']).to_string());
                }
                "--server" => {
                    server = Some(
                        args.next()
                            .ok_or("--server needs IP:PORT")?
                            .parse::<std::net::SocketAddr>()
                            .map_err(|_| "--server needs IP:PORT (IPv6: [IP]:PORT)")?,
                    )
                }
                "--discover" => {
                    discover = Some(crate::network::discovery::parse_host_port(
                        &args.next().ok_or("--discover needs HOST[:PORT]")?,
                        crate::network::discovery::DEFAULT_PORT,
                    )?)
                }
                "--live" => live = true,
                "--control" => control = true,
                "--game-version" => {
                    game_version = Some(args.next().ok_or("--game-version needs a value such as 5.63")?)
                }
                "--auth-server" => {
                    custom_auth = true;
                    auth_server = args
                        .next()
                        .ok_or("--auth-server needs a loopback URL such as http://127.0.0.1:17092/mock-auth")?;
                }
                "--auth-mode" => {
                    auth_account_mode = match args
                        .next()
                        .ok_or("--auth-mode needs guest or account")?
                        .as_str()
                    {
                        "guest" => false,
                        "account" => true,
                        _ => return Err("--auth-mode must be guest or account".into()),
                    };
                }
                "--auth-smoke" => auth_smoke = true,
                "--auth-cancel-smoke" => auth_cancel_smoke = true,
                "--auth-confirm-smoke" => auth_confirm_smoke = true,
                "--auth-dismiss-smoke" => auth_dismiss_smoke = true,
                "--official-login-probe" => {
                    official_login_probe = Some(args.next().ok_or("--official-login-probe needs a Grow ID")?)
                }
                "--official-login-connect" => official_login_connect = true,
                "--native-enet" => {
                    connection_options.transport = crate::network::TransportMode::ModernPrivate;
                }
                "--allow-public" => {
                    connection_options.transport = crate::network::TransportMode::StandardPublic;
                }
                "--network-probe" => network_probe = true,
                "--multiplayer-probe" => {
                    multiplayer_probe = true;
                    network_probe = true;
                    world_select_probe = true;
                    world_load_probe = Some("TEST".into());
                }
                "--world-select-probe" => {
                    network_probe = true;
                    world_select_probe = true;
                }
                "--world-load-probe" => {
                    let name = args.next().ok_or("--world-load-probe needs a world name")?;
                    crate::network::session_world_name(&name)?;
                    world_load_probe = Some(name);
                    network_probe = true;
                    world_select_probe = true;
                }
                "--movement-probe" => {
                    let name = args.next().ok_or("--movement-probe needs a world name")?;
                    crate::network::session_world_name(&name)?;
                    world_load_probe = Some(name);
                    network_probe = true;
                    world_select_probe = true;
                    movement_probe = true;
                }
                "--interaction-probe"
                | "--seed-probe"
                | "--hazard-probe"
                | "--dialog-probe"
                | "--door-probe" => {
                    dialog_probe = arg == "--dialog-probe";
                    door_probe = arg == "--door-probe";
                    seed_probe = arg == "--seed-probe";
                    hazard_probe = arg == "--hazard-probe";
                    let name = args
                        .next()
                        .ok_or("--interaction-probe needs a world name")?;
                    crate::network::session_world_name(&name)?;
                    world_load_probe = Some(name);
                    network_probe = true;
                    world_select_probe = true;
                    interaction_probe =
                        !seed_probe && !hazard_probe && !dialog_probe && !door_probe;
                }
                "--permissions-probe" => {
                    permissions_probe = true;
                    network_probe = true;
                    world_select_probe = true;
                }
                "--world-capture" => {
                    world_capture = Some(PathBuf::from(
                        args.next().ok_or("--world-capture needs a new PNG path")?,
                    ))
                }
                "--media-cache" => {
                    media_cache = PathBuf::from(
                        args.next()
                            .ok_or("--media-cache needs a directory outside supplied assets")?,
                    )
                }
                "--items" => {
                    items = Some(PathBuf::from(
                        args.next().ok_or("--items needs a read-only cache path")?,
                    ))
                }
                "--check-items" => {
                    check_items = Some(PathBuf::from(
                        args.next().ok_or("--check-items needs a database path")?,
                    ))
                }
                "--assets" => {
                    root = Some(PathBuf::from(
                        args.next().ok_or("--assets needs a directory")?,
                    ))
                }
                "--save" => save = Some(PathBuf::from(args.next().ok_or("--save needs a path")?)),
                "--screen" => {
                    page = Page::parse(
                        &args
                            .next()
                            .ok_or("--screen needs title, online, options, or about")?,
                    )?
                }
                "--capture" => {
                    capture = Some(PathBuf::from(
                        args.next().ok_or("--capture needs a PNG path")?,
                    ))
                }
                "--time" => {
                    time = args
                        .next()
                        .ok_or("--time needs seconds")?
                        .parse::<f32>()
                        .map_err(|e| e.to_string())?;
                    if !time.is_finite() || time < 0. {
                        return Err("--time must be finite and nonnegative".into());
                    }
                }
                "--size" => {
                    let value = args.next().ok_or("--size needs WIDTHxHEIGHT")?;
                    let (w, h) = value.split_once('x').ok_or("--size needs WIDTHxHEIGHT")?;
                    size = (
                        w.parse().map_err(|_| "invalid width")?,
                        h.parse().map_err(|_| "invalid height")?,
                    );
                    if size.0 < 320 || size.1 < 240 || size.0 > 3840 || size.1 > 2160 {
                        return Err("size must be between 320x240 and 3840x2160".into());
                    }
                }
                "--no-audio" => no_audio = true,
                "--smoke-test" => {
                    smoke = true;
                    no_audio = true;
                }
                "--smoke-audio" => {
                    smoke = true;
                    no_audio = false;
                }
                "--write-save" => {
                    write_save = Some(PathBuf::from(
                        args.next().ok_or("--write-save needs a new output path")?,
                    ))
                }
                "--help" | "-h" => {
                    println!(
                        "  --benchmark-window NEW.csv  Real Bevy window with offline synthetic gameplay; frame/composition/upload timings, then exit"
                    );
                    println!(
                        "  --benchmark NEW.csv  Offline CPU rendering/movement benchmark using original assets and a synthetic world\n  --benchmark-samples N  Measured iterations per case (default 120), with 10 warmups"
                    );
                    println!(
                        "  --multiplayer-probe   Three live clients directly into TEST: movement, chat, edits and departures (fresh isolated server only)"
                    );
                    println!(
                        "  --world-load-probe NAME  Login, validate, request and parse a world\n  --movement-probe NAME    Also check local spawn, walking, jumping and landing\n  --world-capture FILE.png Capture the world or movement probe\n  --screen world-select  Offline selector layout preview"
                    );
                    println!(
                        "  --world-select-probe  Headless login/items/media/enter_game/world-select response\n  --media-cache DIR     Download overlay (default LocalAppData/GrowtopiaRewrite/cache)"
                    );
                    println!(
                        "  --live            Interactive 5.62 Grow ID with automatic server selection\n  --game-version V  Modern game_version to send (default 5.63; live mode follows server update notices)\n  --server IP:PORT  Explicit ENet endpoint\n  --discover HOST[:PORT]  Private server_data.php endpoint discovery\n  --native-enet     Use native framing with a modern private endpoint\n  --growid NAME     Account login name (2.994); needs --growid-password-file\n  --growid-password-file FILE  Password bytes minus trailing CR/LF\n  --protocol VERSION  2.994 (default) or 5.62\n  --login-file FILE  Fresh initial modern login fields (never logged)\n  --transfer-login-file FILE  Full login template after token-only authentication\n  --skin-color U32  Send modern skin selection once after spawn\n  --network-probe   Headless guest login and item validation; requires --server or --discover\n  --items FILE      Read-only modern catalog or matching wire cache\n  --check-items FILE Validate items offline (versions 1..27)"
                    );
                    println!(
                        "Growtopia 2.994 title menus (standalone Rust/Bevy)\n  --assets DIR       Original game asset directory\n  --save FILE        Read this save and never change it (default: own settings in LocalAppData/GrowtopiaRewrite/save.dat)\n  --size WIDTHxHEIGHT\n  --screen title|online|options|about\n  --no-audio\n  --capture FILE.png Render a deterministic menu frame and exit\n  --time SECONDS     Capture animation time (default 3)\n  --smoke-test       Exercise Bevy rendering and menu flow, then exit\n  --write-save FILE  Also export this session's settings to a NEW file on exit\nThe original game's save is only read, to import settings on first launch."
                    );
                    std::process::exit(0);
                }
                _ => return Err(format!("unknown argument {arg}; use --help")),
            }
        }
        if official_login_connect && (server.is_some() || discover.is_some()) {
            return Err("Account connections require the server returned by discovery.".into());
        }
        // A plain desktop launch uses the live menu. Explicit CLI profiles,
        // fixtures and probes retain their existing defaults.
        if desktop_defaults {
            // Match the verified silent desktop path, including media selection.
            no_audio = true;
            live = true;
            connection_options.profile = crate::protocol::ProtocolVersion::Modern562;
        }
        if live {
            if !connection_options.profile.modern() || server.is_some() || discover.is_some()
                || custom_auth || network_probe || official_login_probe.is_some() || official_login_connect
                || connection_options.login.is_some() || connection_options.transfer_login.is_some()
                || smoke || auth_smoke || auth_cancel_smoke || auth_confirm_smoke || auth_dismiss_smoke
            {
                return Err("--live requires interactive --protocol 5.62 without server overrides, templates, probes or smoke tests".into());
            }
            auth_account_mode = true;

        }
        // An explicit version wins; otherwise live mode resumes the version the
        // live server last accepted after an update notice.
        if let Some(version) = &game_version {
            crate::protocol::set_modern_version(version)?;
        } else if live
            && let Some(version) = crate::storage::load_game_version()
        {
            let _ = crate::protocol::set_modern_version(&version);
        }
        if network_probe && server.is_none() {
            let (host, port) = discover
                .as_ref()
                .ok_or("--network-probe requires --server IP:PORT or --discover HOST[:PORT]")?;
            server = Some({
                let located = crate::network::discovery::locate(host, *port, connection_options.profile.version())
                    .map_err(|error| format!("discovery failed: {error}"))?;
                connection_options.server_proto = located.proto;
                connection_options.meta = located.meta;
                located.endpoint
            });
        }
        if benchmark.is_some()
            && (network_probe
                || server.is_some()
                || capture.is_some()
                || smoke
                || write_save.is_some()
                || check_items.is_some())
        {
            return Err(
                "--benchmark cannot be combined with networking, captures, smoke or save export"
                    .into(),
            );
        }
        if world_capture.is_some() && world_load_probe.is_none() {
            return Err("--world-capture requires --world-load-probe".into());
        }
        if world_capture.as_ref().is_some_and(|p| p.exists()) {
            return Err("world capture output must be a new file".into());
        }
        if network_probe && (capture.is_some() || smoke || write_save.is_some()) {
            return Err(
                "--network-probe cannot be combined with capture, smoke or save export".into(),
            );
        }
        if check_items.is_some()
            && (network_probe
                || server.is_some()
                || capture.is_some()
                || smoke
                || write_save.is_some()
                || items.is_some())
        {
            return Err("--check-items is a standalone offline check".into());
        }
        if root.is_none() && live {
            root = std::env::var_os("LOCALAPPDATA")
                .map(|base| PathBuf::from(base).join("Growtopia"))
                .filter(|p| p.join("interface/large/game_title.rttex").is_file());
        }
        let root = match root {
            Some(p) => p,
            None if (network_probe && !world_select_probe) || check_items.is_some() => {
                std::env::current_dir().map_err(|e| e.to_string())?
            }
            None => find_assets().ok_or("cannot find original assets; use --assets DIRECTORY")?,
        };
        if !network_probe
            && check_items.is_none()
            && !root.join("interface/large/game_title.rttex").is_file()
        {
            return Err(format!(
                "{} does not contain the original game assets",
                root.display()
            ));
        }
        connection_options.validate()?;
        match (growid, growid_password) {
            (None, None) => {}
            (Some(name), Some(password)) => {
                if connection_options.profile.modern() {
                    return Err(
                        "--growid requires the 2.994 protocol; 5.62 uses login templates".into(),
                    );
                }
                connection_options.grow_id = Some((name, password));
            }
            _ => return Err("--growid and --growid-password-file must be used together".into()),
        }
        if auth_smoke || auth_cancel_smoke || auth_confirm_smoke || auth_dismiss_smoke {
            if !connection_options.profile.modern() {
                return Err("auth smoke modes require --protocol 5.62".into());
            }
            auth_account_mode = true;
            smoke = true;
            crate::network::auth::HttpAuthProvider::new(&auth_server)?;
        }
        if auth_account_mode && !live {
            if !connection_options.profile.modern() {
                return Err("--auth-mode account requires --protocol 5.62".into());
            }
            crate::network::auth::HttpAuthProvider::new(&auth_server)?;
        }
        Ok(Self {
            server,
            discover,
            live,
            auth_server,
            auth_account_mode,
            auth_smoke,
            auth_cancel_smoke,
            auth_confirm_smoke,
            auth_dismiss_smoke,
            official_login_probe,
            official_login_connect,
            connection_options,
            network_probe,
            world_select_probe,
            world_load_probe,
            world_capture,
            movement_probe,
            interaction_probe,
            dialog_probe,
            door_probe,
            permissions_probe,
            seed_probe,
            hazard_probe,
            multiplayer_probe,
            media_cache,
            items,
            check_items,
            benchmark,
            benchmark_window,
            benchmark_samples,
            root: root.canonicalize().map_err(|e| e.to_string())?,
            save,
            page,
            capture,
            time,
            size,
            no_audio,
            control,
            smoke,
            write_save,
        })
    }
}
fn find_assets() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?.parent()?.to_path_buf();
    let cwd = std::env::current_dir().ok()?;
    let mut candidates = vec![exe.clone(), cwd.clone(), cwd.join("gameFiles/Growtopia v2-994")];
    for parent in exe.ancestors().chain(cwd.ancestors()).take(12) {
        candidates.push(parent.join("gameFiles/Growtopia v2-994"));
    }
    candidates
        .into_iter()
        .find(|p| p.join("interface/large/game_title.rttex").is_file())
}
#[derive(Resource)]
struct Client {
    endpoint: Option<std::net::SocketAddr>,
    server_address: String,
    target_open: bool,
    custom_options: Option<crate::network::ConnectionOptions>,
    discover: Option<(String, u16)>,
    discovery_job: Option<crate::network::discovery::Job>,
    discovered_meta: Option<String>,
    /// `proto` from the private discovery response; live routes keep 0.
    discovered_proto: u32,
    connection_options: crate::network::ConnectionOptions,
    auth: crate::network::auth::controller::Controller,
    auth_account_mode: bool,
    auth_username: String,
    auth_password: String,
    pending_live_login: Option<(String, String)>,
    /// The version this client already retried after an "update required"
    /// notice, so a second rejection stops instead of looping.
    version_retry: Option<String>,
    /// The current attempt uses the official login page, not the typed Grow ID.
    auth_web: bool,
    login_screen: Option<login_screen::Screen>,
    live: bool,
    auth_server: String,
    auth_smoke: bool,
    auth_cancel_smoke: bool,
    auth_confirm_smoke: bool,
    auth_dismiss_smoke: bool,
    auth_smoke_deadline: Option<f32>,
    connection: Option<crate::network::Connection>,
    selector: crate::world_view::Selector,
    console: crate::text_wrap::ConsoleRows,
    world_renderer: crate::world_view::WorldRenderer,
    scene_revision: u64,
    inventory_page: usize,
    hud: crate::world_hud::Hud,
    dialog_view: crate::dialog_view::View,
    shop_motion: crate::store_motion::Motion,
    shop_drag: crate::store_motion::Drag,
    shop_new_page: bool,
    /// The auction window's price field has the keyboard.
    auction_typing: bool,
    dialog_pointer_blocked: bool,
    world_options: bool,
    world_edit_time: f32,
    validated_name: String,
    menu_revision: u64,
    items_path: Option<PathBuf>,
    media_config: crate::network::MediaConfig,
    resources: Resources,
    settings: TitleSettings,
    source: Save,
    secondary: SecondaryState,
    page: Page,
    profile: String,
    scroll: f32,
    focused: Option<usize>,
    selected: bool,
    hover: Option<Action>,
    message: Option<String>,
    pending_link: Option<String>,
    dragging: Option<Action>,
    toggles: [bool; 4],
    /// The zoom last chosen by hand.
    zoom_save: f32,
    /// When the held punch key went down (NetControllerLocal m_farmTimer[4]).
    punch_since: Option<f32>,
    start: f32,
    dirty: bool,
    no_audio: bool,
    smoke: bool,
    smoke_step: usize,
    smoke_walk_start: Option<f32>,
    smoke_tile: Option<[i32; 2]>,
    smoke_connect_started: bool,
    output: Option<PathBuf>,
    output_written: bool,
    auto_save: Option<storage::AutoSave>,
    edited_fields: [bool; 3],
    /// The admin menu used this frame's mouse wheel.
    mods_wheel: bool,
    /// 5.63 `OnReconnect` time: the session asked for a reconnect (`DoReconnect`),
    /// and the whole login runs again at this time. Any navigation cancels it.
    reconnect_at: Option<f32>,
    /// The current login attempt is a reconnect; a web sign-in reuses its token.
    reconnecting: bool,
}
impl Client {
    fn view(&self, time: f32) -> View<'_> {
        View {
            login_mode: crate::render::LoginMode::from_options(&self.connection_options),
            auth: crate::render::AuthView {
                target_open: self.target_open,
                account_mode: self.auth_account_mode,
                username: &self.auth_username,
                password: &self.auth_password,
                server: (!self.live).then_some(self.auth_server.as_str()),
                state: &self.auth.state,
            },
            page: self.page,
            settings: &self.settings,
            server_address: &self.server_address,
            profile: &self.profile,
            time: time - self.start,
            scroll: self.scroll,
            focused: self.focused,
            selected: self.selected,
            hover: self.hover,
            message: self.message.as_deref(),
            pending_link: self.pending_link.as_deref(),
            toggles: self.toggles,
            selector: &self.selector,
        }
    }
    fn navigate(&mut self, page: Page, time: f32) {
        self.target_open = false;
        // Leaving or quitting by hand never reconnects.
        self.reconnect_at = None;
        self.reconnecting = false;
        if page != Page::Online {
            self.cancel_auth();
        }
        if !self.world_options {
            self.connection = None;
        }
        self.discovery_job = None;
        if page == Page::Personal {
            let privacy = self.secondary.privacy;
            self.secondary = SecondaryState::new(&self.source);
            self.secondary.privacy = privacy;
        }
        self.page = page;
        self.start = if page == Page::Title { time - 3. } else { time };
        self.scroll = 0.;
        self.focused = None;
        self.selected = false;
        self.hover = None;
        self.dragging = None;
        self.hud.panel_drag = None;
        self.hud.chat_open = false;
        self.dirty = true;
    }
    /// Resolves the clarified Connect policy: a literal IP:port connects
    /// directly, while a hostname (or --discover) runs the recovered endpoint
    /// discovery request on a worker thread first.
    fn begin_connect(&mut self, time: f32) {
        self.reconnect_at = None;
        if self.live {
            if let Some(endpoint) = self.endpoint {
                self.connect_endpoint(endpoint, time);
            } else {
                self.message = Some("Sign in to locate the live server.".into());
            }
            return;
        }
        let fallback = self
            .discover
            .as_ref()
            .map(|(host, port)| (host.as_str(), *port));
        match crate::network::discovery::target(&self.server_address, fallback) {
            Ok(crate::network::discovery::Target::Direct(endpoint)) => {
                self.discovered_meta = None;
                self.discovered_proto = 0;
                self.connect_endpoint(endpoint, time);
            }
            Ok(crate::network::discovery::Target::Discover { host, port }) => {
                self.discovery_job = Some(crate::network::discovery::Job::start(
                    host.clone(),
                    port,
                    self.connection_options.profile.version().to_string(),
                ));
                self.message = Some(format!("Locating server at {host}:{port}..."));
                self.dirty = true;
            }
            Err(error) => {
                // Smoke check expects the IP:port guidance for short typos.
                self.message = Some(error);
                return;
            }
        }
    }
    fn poll_discovery(&mut self, time: f32) {
        let Some(job) = self.discovery_job.as_mut() else {
            return;
        };
        match job.poll() {
            None => {}
            Some(Ok(located)) => {
                self.discovery_job = None;
                self.endpoint = Some(located.endpoint);
                self.discovered_proto = located.proto;
                self.discovered_meta = located.meta;
                self.selector.log = vec![
                    format!("Located server {}:{}", located.server, located.port),
                    "Connecting...".into(),
                ];
                self.connect_endpoint(located.endpoint, time);
            }
            Some(Err(error)) => {
                self.discovery_job = None;
                self.message = Some(error);
                self.dirty = true;
            }
        }
    }
    fn connect_endpoint(&mut self, endpoint: std::net::SocketAddr, _time: f32) {
        let mut options = self.connection_options.clone();
        if options.profile.modern() {
            if self.auth_account_mode {
                if let Some(message) = self.auth.expire_if_due(std::time::Instant::now()) {
                    self.message = Some(message);
                    return;
                }
                let Some(session) = self.auth.state.session() else {
                    self.message =
                        Some("Sign in with a Grow ID before connecting as an account.".into());
                    return;
                };
                self.auth.require_confirmation();
                if self.live {
                    if self.endpoint != Some(endpoint) {
                        self.message = Some("Live server changed. Sign in again.".into());
                        return;
                    }
                    options.transport = crate::network::TransportMode::ModernLive;
                } else if !crate::network::is_private_endpoint(endpoint) {
                    self.message = Some("Test accounts require a private server.".into());
                    return;
                }
                options.auth_session = Some(session);
            } else {
                options.auth_session = None;
                self.auth.state = AuthState::Guest;
            }
            options.meta = self.discovered_meta.clone();
            options.server_proto = self.discovered_proto;
        } else {
            options.grow_id = self.settings.use_grow_id.then(|| {
                (
                    self.settings.grow_id.clone(),
                    self.settings.password.clone(),
                )
            });
            // Native login forwards these local consent records and the
            // discovery meta value. Machine/executable hashes stay unported.
            options.player_age = self.source.signed("player_age");
            options.gdpr = self.source.signed("GDPR");
            options.meta = self.discovered_meta.clone();
            options.server_proto = self.discovered_proto;
        }
        if let Err(error) = options.validate() {
            self.message = Some(error);
            return;
        }
        let session_name = if options.profile.modern() && self.auth_account_mode {
            let Some(account) = self.auth.state.account() else {
                self.message = Some("Sign in before connecting as an account.".into());
                return;
            };
            // Only guest login text carries this name; a web sign-in has none yet.
            if account.name.is_empty() || !account.name.bytes().all(|b| b.is_ascii_alphanumeric()) || account.name.len() > 18 {
                "Player".to_owned()
            } else {
                account.name.clone()
            }
        } else {
            let name = self.settings.name.trim();
            if name.is_empty() {
                self.message = Some(
                    "Enter a guest name, or enable Grow ID sign-in to use an account name.".into(),
                );
                return;
            }
            name.to_string()
        };
        match crate::network::Connection::connect_with_options(
            endpoint,
            &session_name,
            self.items_path.as_deref(),
            Some(self.media_config.clone()),
            options,
        ) {
            Ok(connection) => {
                if self.live {
                    crate::network::auth::diagnostics::record("identity accepted, connecting");
                }
                self.world_renderer = crate::world_view::WorldRenderer::default();
                self.hud = Default::default();
                self.world_options = false;
                self.menu_revision = 0;
                if self.selector.log.is_empty() {
                    self.selector.log = vec!["Located server, connecting...".into()];
                }
                self.selector
                    .log
                    .push(format!("Logging on [{}]...", self.settings.name));
                self.message = Some(connection.status());
                self.connection = Some(connection);
            }
            Err(error) => {
                if self.live {
                    crate::network::auth::diagnostics::record("connection setup failed");
                }
                self.pending_live_login = None;
                self.auth.state.cancel_pending();
                self.message = Some(error);
            }
        }
    }
    fn restore_live_login(&mut self) {
        #[cfg(windows)]
        if self.live && !self.smoke {
            match crate::live_credentials::LIVE.load() {
                Ok(Some(login)) => (self.auth_username, self.auth_password) = login,
                Ok(None) => {}
                Err(_) => self.message = Some("Could not read the saved Grow ID.".into()),
            }
        }
    }
    fn begin_auth(&mut self) {
        self.pending_live_login = None;
        if self.live {
            self.endpoint = None;
            self.discovered_meta = None;
            self.discovered_proto = 0;
        }
        #[cfg(windows)]
        if self.auth_web {
            // 5.63 reconnects keep the session token: rerun server discovery and
            // reuse it rather than reopening the sign-in window unasked.
            if self.reconnecting {
                self.focused = None;
                self.dirty = true;
                match self.auth.begin_reconnect() {
                    Ok(()) => {
                        self.message = None;
                        self.login_screen.get_or_insert_with(Default::default)
                            .log("Getting `wserver address``...");
                    }
                    Err(error) => {
                        self.reconnecting = false;
                        self.login_screen = None;
                        self.message = Some(error);
                    }
                }
                return;
            }
            self.auth.begin_web();
            self.focused = None;
            self.message = None;
            self.login_screen.get_or_insert_with(Default::default)
                .log("Opening the sign-in window...");
            self.dirty = true;
            return;
        }
        self.message = Some(match self.auth.begin(
            self.live, &self.server_address, &self.auth_server,
            &self.auth_username, &self.auth_password,
        ) {
            Ok(()) => {
                if self.live {
                    self.focused = None;
                    self.login_screen.get_or_insert_with(Default::default)
                        .log("Getting `wserver address``...");
                    self.pending_live_login = Some((
                        self.auth_username.trim().to_owned(),
                        self.auth_password.clone(),
                    ));
                }
                "Signing in...".into()
            }
            Err(error) => {
                self.login_screen = None;
                error
            }
        });
        self.dirty = true;
    }
    /// 5.63 `DoReconnect`: the connection ended after logon (or its connect timed
    /// out). Drop it, show the connection screen and run the login again later.
    fn schedule_reconnect(&mut self, delay: std::time::Duration, time: f32) {
        self.connection = None;
        self.world_options = false;
        self.navigate(Page::Online, time);
        self.selector.waiting = false;
        let line = format!("Disconnected. Reconnecting in {}s...", delay.as_secs());
        if self.live {
            self.login_screen.get_or_insert_with(Default::default).log(&line);
        }
        self.message = Some(line);
        self.reconnect_at = Some(time + delay.as_secs_f32());
        self.dirty = true;
    }
    /// 5.63 `OnReconnect` → ConnectionScreenController "Reconnect requested.":
    /// the normal login sequence again (server discovery, then the account sign-in
    /// or guest connect). Never a direct re-login to the last sub-server.
    fn poll_reconnect(&mut self, time: f32) {
        if !self.reconnect_at.is_some_and(|at| time >= at) {
            return;
        }
        self.reconnect_at = None;
        self.reconnecting = true;
        if let Some(screen) = &mut self.login_screen {
            screen.log("Reconnect requested.");
        }
        if self.connection_options.profile.modern() && self.auth_account_mode {
            self.begin_auth();
        } else {
            self.begin_connect(time);
        }
        self.dirty = true;
    }
    fn poll_auth(&mut self, time: f32) {
        if self.login_screen.as_mut().is_some_and(|screen| screen.due(time)) {
            self.begin_auth();
        }
        if let Some(result) = self.auth.poll() {
            match result {
                Ok(ready) => {
                    if let Some((endpoint, meta)) = ready.route {
                        self.endpoint = Some(endpoint);
                        self.discovered_meta = (!meta.is_empty()).then_some(meta);
                        self.discovered_proto = 0; // Live discovery does not forward proto yet.
                    }
                    if let Some(screen) = &mut self.login_screen {
                        screen.log("Located server, connecting...");
                        if self.auth_web {
                            screen.log("Logging on...");
                        } else {
                            screen.log(&format!("Logging on `w{}``...", self.auth_username.trim()));
                        }
                    }
                    self.message = Some(ready.message);
                    self.begin_connect(time);
                    if self.connection.is_none() {
                        self.login_screen = None;
                    }
                }
                Err(error) => {
                    use crate::network::auth::AuthError;
                    self.pending_live_login = None;
                    if let Some(screen) = &mut self.login_screen
                        && matches!(error, AuthError::Timeout | AuthError::Unavailable(_))
                    {
                        let limit = if self.auth_web { login_screen::WEB_RETRIES } else { login_screen::RETRIES };
                        if !screen.retry(time, &error.message(), limit) {
                            self.login_screen = None;
                            self.message = Some(error.message());
                        } else {
                            self.message = None;
                        }
                    } else {
                        self.login_screen = None;
                        self.message = Some(error.message());
                    }
                }
            }
            self.dirty = true;
        }
        if let Some(message) = self.auth.expire_if_due(std::time::Instant::now()) {
            self.login_screen = None;
            self.pending_live_login = None;
            let connected = self.connection.is_some();
            self.message = Some(message);
            if connected {
                self.connection = None;
                self.navigate(Page::Online, time);
            }
            self.dirty = true;
        }
    }
    fn cancel_auth(&mut self) {
        self.login_screen = None;
        self.pending_live_login = None;
        if self.auth.cancel() {
            self.dirty = true;
        }
    }
    fn logout(&mut self, time: f32) {
        let token = self.auth.state.token().cloned();
        if !self.live && let Some(token) = token
            && let Ok(provider) = HttpAuthProvider::new(&self.auth_server)
        {
            provider.logout(&token);
        }
        self.cancel_auth();
        if let Some(connection) = &mut self.connection {
            connection.session.quit();
            connection.poll();
        }
        self.connection = None;
        self.auth.state = AuthState::LoggedOut;
        self.hud.menu_open = false;
        self.auth_username.clear();
        self.auth_password.clear();
        // App::ClearUserLoginData (5.63 1403930xx), applied to our own save only.
        self.source.clear_user_login_data();
        self.settings.grow_id.clear();
        self.settings.password.clear();
        self.settings.player_age = 0;
        self.edited_fields[1] = false;
        self.edited_fields[2] = false;
        self.message = Some("Logged out.".into());
        #[cfg(windows)]
        if self.live && crate::live_credentials::LIVE.forget().is_err() {
            self.message = Some("Logged out. Remove growtopia-rs/live/GrowID in Windows Credential Manager.".into());
        }
        // Otherwise the next person could pick the same Google account.
        #[cfg(windows)]
        if self.live && !crate::network::auth::web_login::forget_profile() {
            self.message = Some("Logged out. Windows kept the sign-in browser data; log out again to remove it.".into());
        }
        self.dirty = true;
        self.navigate(Page::Online, time);
    }
    /// Runs PreloginController (5.63 140b334c0) until a screen is needed.
    fn prelogin_step(&mut self, flow: &mut crate::prelogin::Prelogin, time: f32) {
        self.settings.player_age = self.source.signed("player_age").unwrap_or(0);
        self.dirty = true;
        match flow.advance(&self.source) {
            crate::prelogin::Step::AgeSelect => self.navigate(Page::AgeSelect, time),
            crate::prelogin::Step::Login => self.navigate(Page::Online, time),
        }
    }
    fn select_target(&mut self, live: bool) {
        self.target_open = false;
        if self.live == live || self.auth.state.is_busy() || self.auth.state.is_authenticated() {
            return;
        }
        self.cancel_auth();
        self.discovery_job = None;
        self.connection = None;
        self.endpoint = None;
        self.discovered_meta = None;
        self.discovered_proto = 0;
        self.auth_username.clear();
        self.auth_password.clear();
        self.settings.use_grow_id = false;
        self.settings.password.clear();
        self.focused = None;
        self.selected = false;
        self.message = None;
        self.live = live;
        self.restore_live_login();
        self.auth_account_mode = live;
        if live {
            let options = crate::network::ConnectionOptions {
                profile: crate::protocol::ProtocolVersion::Modern562,
                ..Default::default()
            };
            self.custom_options = Some(std::mem::replace(&mut self.connection_options, options));
            self.auth.state = AuthState::LoggedOut;
        } else {
            if let Some(options) = self.custom_options.take() {
                self.connection_options = options;
            }
            self.auth.state = AuthState::Guest;
        }
    }

    fn action(&mut self, action: Action, time: f32) -> bool {
        self.dirty = true;
        match action {
            Action::TargetMenu => {
                self.focused = None;
                self.target_open = !self.target_open;
            }
            Action::SelectTarget(live) => self.select_target(live),
            Action::DialogCancel if self.shop().is_some_and(|shop| shop.popup_open()) => {
                return self.action(Action::StoreClosePopup, time);
            }
            Action::StoreClosePopup => {
                if let Some(shop) = self.shop_mut() {
                    shop.close_popup();
                }
            }
            Action::StoreTab(index) => {
                let page = self.shop().and_then(|s| s.tab_page(index)).map(str::to_owned);
                if let (Some(page), Some(c)) = (page, &mut self.connection) {
                    self.message = c.session.browse_store(&page).err();
                }
            }
            Action::StoreItem(index) => {
                let click = self.shop_mut().map(|shop| shop.click(index));
                match click {
                    Some(crate::store::Click::Dialog(name)) => {
                        if let Some(c) = &mut self.connection {
                            self.message = c.session.store_dialog(&name).err();
                        }
                    }
                    Some(crate::store::Click::Page(page)) => {
                        if let Some(c) = &mut self.connection {
                            self.message = c.session.browse_store(&page).err();
                        }
                    }
                    // Money purchases stay outside the game: offer the page, never pay.
                    Some(crate::store::Click::Url(url)) if !url.chars().any(char::is_control) => {
                        self.message = Some(format!("Open the store purchase page?\n\n{url}"));
                        self.pending_link = Some(url);
                    }
                    _ => {}
                }
            }
            // The auction window handles its own clicks.
            Action::Auction(_) => {}
            Action::Guide(click) => {
                let link = self.connection.as_mut().and_then(|c| {
                    let todo = c.session.guide.click(click);
                    c.session.guide_do(todo)
                });
                if let Some(url) = link {
                    self.message = Some(format!("Launch your browser to open this website?\n\n{url}"));
                    self.pending_link = Some(url);
                }
            }
            Action::SecureAccount => {
                if let Some(c) = &mut self.connection {
                    let ask = crate::guide_popups::Do::Send(crate::guide_popups::SECURE_ACCOUNT.into());
                    c.session.guide_do(vec![ask]);
                }
                self.hud.menu_open = false;
            }
            Action::Storage(click) => {
                if let Some(c) = &mut self.connection {
                    c.session.storage_event(|storage, owner| storage.click(click, owner));
                }
            }
            Action::AuctionPage(click) => {
                if let Some(c) = &mut self.connection {
                    c.session.auction_page_click(click);
                }
            }
            Action::StoreExtra(index) => {
                use crate::store_records::{Click, Records};
                let click = self.shop().map(|shop| shop.extra.click(index));
                if let (Some(click), Some(c)) = (click, &mut self.connection) {
                    self.message = match click {
                        Click::Page(text) => c.session.store_action(&text).err(),
                        Click::Dialog(name) => Records::dialog_packet(&name).and_then(|text| {
                            let sent = c.session.store_action(&text);
                            let shop = c.session.dialog.as_mut().and_then(|d| d.shop.as_mut());
                            if let Some(shop) = shop.filter(|_| sent.is_ok()) {
                                shop.details.answered = true;
                            }
                            sent.err()
                        }),
                        Click::None => None,
                    };
                }
            }
            Action::StoreBuy => {
                // OnStoreBuyConfirm: `action|buy` with the product's code.
                let code = self.shop().and_then(|s| s.chosen()).map(|p| p.code.clone());
                if let (Some(code), Some(c)) = (code, &mut self.connection) {
                    self.message = c.session.browse_store(&code).err();
                }
                if let Some(shop) = self.shop_mut() {
                    shop.selected = None;
                }
            }
            Action::DialogCancel | Action::DialogSubmit => {
                if let Some(connection) = &mut self.connection {
                    connection
                        .session
                        .close_dialog(action == Action::DialogSubmit);
                }
                self.dialog_view.focus = None;
                self.dialog_view.selected = false;
            }
            Action::DialogInput(index) => {
                if self
                    .connection
                    .as_ref()
                    .and_then(|c| c.session.dialog.as_ref())
                    .is_some_and(|d| d.is_player_picker(index))
                {
                    self.dialog_view.focus = None;
                    self.dialog_view.picking = Some(index);
                } else {
                    self.dialog_view.focus = Some(index);
                }
                self.dialog_view.selected = false;
            }
            Action::DialogButton(index) => {
                if let Some(connection) = &mut self.connection {
                    let link = connection
                        .session
                        .dialog
                        .as_ref()
                        .and_then(|d| d.link_target(index))
                        .filter(|_| !connection.session.is_daily_button(index))
                        .cloned();
                    if let Some(link) = link {
                        match link.command.as_str() {
                            // 5.63 GenericDialog OnSelect link routes (session::open_dialog_link).
                            "OPENWORLD" | "OPENSTORE" | "OPENSURVEY" | "OPENCOMMUNITY" => {
                                if let Err(error) = connection
                                    .session
                                    .open_dialog_link(&link.command, &link.target)
                                {
                                    self.message = Some(error);
                                }
                            }
                            "URL"
                                if link.target.starts_with("https://")
                                    || link.target.starts_with("http://") =>
                            {
                                if !link.target.chars().any(char::is_control) {
                                    self.message = Some(format!(
                                        "{}\n\n{}",
                                        if link.confirmation.is_empty() {
                                            "Open this website?"
                                        } else {
                                            &link.confirmation
                                        },
                                        link.target
                                    ));
                                    self.pending_link = Some(link.target);
                                }
                            }
                            _ => {
                                self.message = Some(
                                    "This store or community action has not been recovered yet."
                                        .into(),
                                )
                            }
                        }
                    } else {
                        connection.session.click_dialog_button(index);
                    }
                }
                self.dialog_view.focus = None;
                self.dialog_view.selected = false;
            }
            Action::DialogCheckbox(index) => {
                if let Some(checkbox) = self
                    .connection
                    .as_mut()
                    .and_then(|c| c.session.dialog.as_mut())
                    .and_then(|d| d.checkboxes.get_mut(index))
                {
                    checkbox.checked = !checkbox.checked;
                }
                self.dialog_view.focus = None;
                self.dialog_view.selected = false;
            }
            Action::EnterWorld => {
                if self.connection_options.profile.modern()
                    && self.auth_account_mode
                    && !self.auth.state.is_authenticated()
                {
                    self.selector.hint = "Waiting for account identity confirmation.".into();
                    return false;
                }
                if let Some(connection) = self.connection.as_mut() {
                    match connection.session.join_world(&self.selector.name) {
                        Ok(()) => {
                            self.selector.waiting = true;
                            self.focused = None;
                        }
                        Err(error) => self.selector.hint = error,
                    }
                }
            }
            Action::WorldPage(page) => {
                self.selector.page = page;
                self.dirty = true;
            }
            Action::RecentWorld(i) => {
                if let Some(button) = self.selector.buttons.get(i) {
                    let target = button.target.clone();
                    if button.category {
                        if let Some(connection) = self.connection.as_mut() {
                            if let Err(error) = connection.session.world_button(&target) {
                                self.selector.hint = error;
                            }
                        }
                        return false;
                    }
                    self.selector.name = target;
                    self.world_edit_time = time - 2.;
                    self.focused = Some(5);
                    self.action(Action::EnterWorld, time);
                }
            }
            Action::TradePanel => {}
            Action::TradePartnerBox(id) => {
                let source = self.hud.selection_source.take();
                if let Some(connection) = &mut self.connection
                    && connection.session.trade_partner_box(id)
                    && let Some((anchor, _)) = source
                    && let Some(item) =
                        connection.session.items.as_ref().and_then(|db| db.records.get(id as usize))
                {
                    self.hud.show_selection(item, anchor, time);
                }
            }
            Action::TradeCheckPrice => {
                if let Some(connection) = &mut self.connection {
                    connection.session.trade_check_price();
                }
            }
            Action::RemoveOffer(id) => {
                if let Some(connection) = &mut self.connection
                    && let Err(e) = connection.session.send_chat(&format!("/remove {id}"))
                {
                    connection.session.interaction_hint = e;
                }
            }
            Action::TradeAccept | Action::TradeCancel => {
                if let Some(connection) = &mut self.connection {
                    let cmd = match action {
                        Action::TradeAccept => "/accept",
                        _ => "/cancel",
                    };
                    if let Err(e) = connection.session.send_chat(cmd) {
                        connection.session.interaction_hint = e;
                    }
                }
            }
            Action::WrenchPlayer(id) => {
                if let Some(connection) = &mut self.connection
                    && let Err(e) = connection.session.wrench_player(id)
                {
                    connection.session.interaction_hint = e;
                }
            }
            Action::BattleSlot(slot) => {
                if let Some(connection) = &mut self.connection {
                    connection.session.choose_battle_action(slot);
                }
            }
            Action::SelectItem(id) => {
                if let Some(connection) = &mut self.connection
                    && connection.session.trading()
                {
                    self.hud.selection_source = None;
                    // An item is offered by clicking an empty box of the trade window.
                    connection.session.inventory.selected = id;
                    self.hud.selected(id, connection.session.items.as_deref());
                    return false;
                }
                if let Some(connection) = &mut self.connection {
                    let id = if matches!(id, 18 | 32)
                        && self.hud.selection_source.is_some_and(|(_, quick)| quick)
                        && connection.session.inventory.selected == id
                    {
                        if id == 18 { 32 } else { 18 }
                    } else {
                        id
                    };
                    if connection.session.select_item(id).unwrap_or(false) {
                        if let Some((anchor, quick)) = self.hud.selection_source.take() {
                            if !(quick && matches!(id, 18 | 32)) {
                                if let Some(item) = connection
                                    .session
                                    .items
                                    .as_ref()
                                    .and_then(|db| db.records.get(id as usize))
                                {
                                    self.hud.show_selection(item, anchor, time);
                                }
                            }
                        }
                        self.hud.selected(id, connection.session.items.as_deref());
                    }
                }
            }
            Action::InventoryPage(delta) => {
                let Some(c) = &self.connection else {
                    return false;
                };
                let limit = self.hud.last_inventory_row(&c.session.inventory);
                self.inventory_page = self
                    .inventory_page
                    .min(limit)
                    .saturating_add_signed(delta as isize)
                    .min(limit);
                self.hud.inventory_page = self.inventory_page;
            }
            Action::WorldMenu => {
                self.hud.menu_open = true;
                self.focused = None;
            }
            Action::WorldMenuBack => self.hud.menu_open = false,
            Action::ToggleInventory | Action::ToggleConsole => self.hud.toggle_panel(action),
            Action::WorldOptions => {
                self.world_options = true;
                self.page = Page::Options;
                self.scroll = 0.;
            }
            Action::WorldRespawn
            | Action::WorldGrowId
            | Action::InventoryStore
            | Action::GemStore
            | Action::WorldSocial
            | Action::InventoryDrop
            | Action::InventoryTrash
            | Action::InventoryInfo
            | Action::InventoryFavourite => {
                let request = match action {
                    Action::WorldRespawn => "respawn",
                    Action::WorldGrowId => "growid",
                    Action::InventoryStore => "store",
                    Action::GemStore => "gem_store",
                    Action::WorldSocial => "friends",
                    Action::InventoryDrop => "drop",
                    Action::InventoryTrash => "trash",
                    Action::InventoryFavourite => "favourite",
                    _ => "info",
                };
                if let Some(connection) = &mut self.connection {
                    if let Err(error) = connection.session.hud_request(request) {
                        self.message = Some(error);
                    } else {
                        self.selector.log.push(format!("Requested {request}."));
                    }
                }
                if matches!(action, Action::WorldRespawn | Action::WorldGrowId) {
                    self.hud.menu_open = false;
                }
            }
            Action::WorldChat => {
                self.hud.chat_open = true;
                self.hud.console_open = true;
                self.focused = None;
            }
            Action::SendChat => {
                if let Some(connection) = &mut self.connection {
                    match connection.session.send_chat(&self.hud.chat_text) {
                        Ok(_) => {
                            self.hud.chat_text.clear();
                            self.hud.chat_open = false;
                        }
                        Err(error) => self.message = Some(error),
                    }
                }
            }
            Action::LeaveWorld => {
                if let Some(connection) = self.connection.as_mut() {
                    if let Err(error) = connection.session.leave_world() {
                        self.message = Some(error);
                    }
                }
            }
            Action::Quit => {
                if let Some(connection) = &mut self.connection {
                    connection.session.quit();
                    connection.poll();
                }
                return true;
            }
            Action::Page(Page::Title) if self.world_options => {
                self.world_options = false;
                self.page = Page::World;
                self.scroll = 0.;
                self.focused = None;
            }
            Action::Page(page) => self.navigate(page, time),
            Action::Field(i) => {
                self.focused = Some(i);
                self.selected = false;
            }
            Action::GrowId if self.live => return false,
            Action::GrowId => {
                if self.connection_options.profile.modern() {
                    if self.auth.state.is_busy() || self.auth.state.is_authenticated() {
                        self.message =
                            Some("Cancel sign-in or log out before changing account mode.".into());
                        return false;
                    }
                    self.auth_account_mode = !self.auth_account_mode;
                    self.auth.state = if self.auth_account_mode {
                        AuthState::LoggedOut
                    } else {
                        AuthState::Guest
                    };
                    if !self.auth_account_mode && matches!(self.focused, Some(0 | 1 | 2 | 7)) {
                        self.focused = None;
                    }
                } else {
                    self.settings.use_grow_id = !self.settings.use_grow_id;
                    if !self.settings.use_grow_id && matches!(self.focused, Some(1 | 2)) {
                        self.focused = None;
                    }
                }
            }
            Action::Toggle(99) => {
                self.focused = None;
                if self.connection.is_some() {
                    self.message = self
                        .connection
                        .as_ref()
                        .map(|connection| connection.status());
                    return false;
                }
                if self.discovery_job.is_some() {
                    self.message = Some("Still locating the server...".into());
                    return false;
                }
                if self.connection_options.profile.modern() {
                    if self.auth_account_mode {
                        let _ = self.auth.expire_if_due(std::time::Instant::now());
                        match &self.auth.state {
                            AuthState::Authenticated { .. }
                            | AuthState::AwaitingGameServer { .. } => {
                                self.begin_connect(time);
                            }
                            AuthState::Authenticating { .. } => {
                                self.message = Some("Signing in...".into());
                            }
                            _ => {
                                self.auth_web = false;
                                self.begin_auth();
                            }
                        }
                    } else {
                        self.auth.state = AuthState::Guest;
                        self.begin_connect(time);
                    }
                } else {
                    self.begin_connect(time);
                }
            }
            Action::AuthCancel => {
                let waiting = self.login_screen.is_some() || matches!(
                    self.auth.state,
                    AuthState::AwaitingGameServer { .. } | AuthState::Authenticating { .. }
                );
                self.cancel_auth();
                if self.connection.is_some() {
                    if let Some(connection) = &mut self.connection {
                        connection.session.quit();
                        connection.poll();
                    }
                    self.connection = None;
                }
                if waiting {
                    self.auth.state = AuthState::Cancelled;
                    self.navigate(Page::Online, time);
                }
                self.message = Some("Sign-in cancelled.".into());
            }
            Action::WebSignIn => {
                if self.live && !self.auth.state.is_busy() && !self.auth.state.is_authenticated() {
                    self.auth_web = true;
                    self.begin_auth();
                }
            }
            Action::Logout => {
                // 5.63 on-logout asks first (LogoutPopup, 140b39f7d).
                self.message = Some(crate::render::LOGOUT_MESSAGE.into());
                self.pending_link = Some(crate::render::CONFIRM_LOGOUT.into());
                self.dirty = true;
            }
            Action::QuitPrompt => {
                // 5.63 on-quit / Escape: ExitPopup (140b393ed).
                self.message = Some(crate::render::QUIT_MESSAGE.into());
                self.pending_link = Some(crate::render::CONFIRM_QUIT.into());
                self.dirty = true;
            }
            Action::Play => {
                let mut flow = crate::prelogin::Prelogin::start(&mut self.source);
                self.prelogin_step(&mut flow, time);
            }
            Action::AgeConfirm => {
                let mut flow = crate::prelogin::Prelogin { state: 3 };
                if flow.accept_age(&mut self.source, self.settings.player_age) {
                    self.prelogin_step(&mut flow, time);
                }
            }
            Action::Toggle(i) => {
                if i < self.toggles.len() {
                    self.toggles[i] = !self.toggles[i]
                }
            }
            Action::CloseMessage
                if self.connection.as_ref().is_some_and(|c| {
                    c.session.state == crate::network::State::WorldLoaded
                        || c.session.dialog.is_some()
                }) =>
            {
                self.message = None;
                self.pending_link = None;
            }
            Action::CloseMessage => {
                self.cancel_auth();
                self.connection = None;
                self.discovery_job = None;
                self.message = None;
                self.pending_link = None;
                if matches!(self.page, Page::World | Page::WorldSelect) {
                    self.navigate(Page::Online, time);
                }
            }
            Action::Slider(_) => {}
            Action::PersonalToggle(i) => {
                if i < self.secondary.parental_flags.len() {
                    self.secondary.parental_flags[i] = !self.secondary.parental_flags[i];
                }
            }
            Action::PrivacyToggle => self.secondary.privacy = !self.secondary.privacy,
            Action::UnlockPersonal => {
                if self.secondary.personal_password == self.secondary.saved_password {
                    self.secondary.unlocked = true;
                    self.secondary.personal_password = self.secondary.saved_password.clone();
                    self.dirty = true;
                } else {
                    self.message = Some("Incorrect Personal Settings password.".into());
                }
            }
            Action::PersonalApply => match self.secondary.apply(&mut self.source) {
                Ok(saved) => {
                    let online = self.connection.as_mut().filter(|c| c.session.state.admitted());
                    if let Some(c) = online {
                        c.session.send_personal_settings(&self.source);
                    }
                    self.navigate(Page::Options, time);
                    self.message = Some(saved.into());
                }
                Err(error) => self.message = Some(error.into()),
            },
            Action::Link(url) => {
                self.pending_link = Some(url.into());
                self.message = Some(format!(
                    "Launch your browser to open this website?\n\n{url}"
                ))
            }
            Action::LaunchLink => {
                if let Some(url) = self.pending_link.take() {
                    if url == crate::render::CONFIRM_QUIT {
                        self.message = None;
                        return self.action(Action::Quit, time);
                    } else if url == crate::render::CONFIRM_LOGOUT {
                        self.message = None;
                        self.logout(time);
                    } else {
                        self.message = launch_link(&url).err();
                    }
                }
            }
        }
        false
    }
    /// Moves the shop's animations and its gliding page by one frame.
    fn advance_shop(&mut self, now: f32, dt: f32, [w, h]: [f32; 2]) -> Option<crate::store_motion::Sound> {
        let new_page = std::mem::take(&mut self.shop_new_page);
        let session = self.connection.as_ref().map(|c| &c.session);
        let shop = session.and_then(|s| Some((s.dialog.as_ref()?.shop.as_deref()?, s.purse())));
        let mut moving = false;
        if let Some((shop, _)) = shop {
            let limit = if shop.popup_open() { 0. } else { crate::store::scroll_limit(shop, &self.resources, w, h) };
            if !shop.popup_open() {
                moving = self.shop_drag.update(&mut self.dialog_view.scroll, limit, dt);
            }
        }
        let scroll = self.dialog_view.scroll;
        let sound = self.shop_motion.update(shop.map(|(shop, purse)| (shop, purse, scroll)), new_page, now);
        moving |= self.shop_motion.moving()
            || shop.is_some_and(|(shop, _)| shop.extra.moving(self.shop_motion.view().page_ms));
        self.dirty |= moving;
        sound
    }
    fn shop(&self) -> Option<&crate::store::Store> {
        self.connection.as_ref()?.session.dialog.as_ref()?.shop.as_deref()
    }
    fn shop_mut(&mut self) -> Option<&mut crate::store::Store> {
        self.connection.as_mut()?.session.dialog.as_mut()?.shop.as_deref_mut()
    }
    /// The loaded records with this session's settings applied. A typed password
    /// is included only for an explicit export.
    fn collect(&self, with_password: bool) -> Result<Save, String> {
        let mut save = self.source.clone();
        if self.edited_fields[0] {
            save.set("name", 2, self.settings.name.as_bytes().to_vec());
        }
        if self.edited_fields[1] {
            save.set("tankid_name", 2, self.settings.grow_id.as_bytes().to_vec());
        }
        save.set(
            "tankid_checkbox",
            5,
            (self.settings.use_grow_id as u32).to_le_bytes().to_vec(),
        );
        for (key, value) in [
            ("music_vol", self.settings.music_volume),
            ("sfx_vol", self.settings.sfx_volume),
            ("graphic_detail", self.settings.graphic_detail),
            ("start_vol", self.settings.start_volume),
            ("speech_bubble_opacity", self.settings.bubble_opacity),
        ] {
            save.set(key, 1, value.to_le_bytes().to_vec());
        }
        save.set("zoomSave", 1, self.zoom_save.to_le_bytes().to_vec());
        for (key, value) in ["touch", "enter", "rememberZoom", "useSpacebarForPunch"].iter().zip(self.toggles) {
            save.set(key, 5, (value as u32).to_le_bytes().to_vec());
        }
        if with_password && self.edited_fields[2] {
            save.set_password(&self.settings.password)
                .map_err(|e| e.to_string())?;
        }
        Ok(save)
    }
    fn export(&mut self) -> Result<(), String> {
        if self.output_written {
            return Ok(());
        }
        let Some(path) = self.output.as_ref() else {
            return Ok(());
        };
        self.collect(true)?
            .write_new(path)
            .map_err(|e| format!("cannot write {}: {e}", path.display()))?;
        self.output_written = true;
        Ok(())
    }
}
#[derive(Resource)]
struct Frame {
    canvas: Canvas,
    image: Handle<Image>,
    last_time: f32,
}
#[derive(Component)]
struct Screen;
#[derive(Component)]
struct Music;
pub fn run(args: impl Iterator<Item = String>) -> Result<(), String> {
    let mut args: Vec<_> = args.collect();
    let probe = args.first().is_some_and(|arg| arg == "--check-live-menu");
    let mut check = MenuCheck::new(probe);
    if probe {
        args.remove(0);
        if !cfg!(windows) || args.chunks(2).any(|pair| pair.len()!=2 ||
            !matches!(pair[0].as_str(), "--assets" | "--items" | "--media-cache" | "--world" | "--screenshot" | "--stay")) {
            return Err("--check-live-menu supports Windows, optional asset, item and media paths, and --world NAME [--screenshot NEW.png] [--stay SECONDS]".into());
        }
        let mut rest = Vec::new();
        for pair in args.chunks(2) {
            match pair[0].as_str() {
                "--world" => {
                    crate::network::session_world_name(&pair[1])?;
                    check.world = Some(pair[1].clone());
                }
                "--screenshot" => {
                    let path = PathBuf::from(&pair[1]);
                    if path.exists() {
                        return Err("--screenshot output must be a new file".into());
                    }
                    check.screenshot = Some(path);
                }
                "--stay" => {
                    check.stay = pair[1].parse::<f32>().ok().filter(|s| (0.0..=600.0).contains(s))
                        .ok_or("--stay needs seconds between 0 and 600")?;
                }
                _ => rest.extend(pair.iter().cloned()),
            }
        }
        if check.world.is_none() && (check.screenshot.is_some() || check.stay != 3.) {
            return Err("--screenshot and --stay need --world".into());
        }
        args = rest;
        args.extend(["--live", "--protocol", "5.62", "--no-audio"].map(String::from));
    }
    let mut opts = Options::parse(args.into_iter())?;
    crate::storage::set_game(&opts.root, &opts.media_cache);
    if let Some(output) = &opts.benchmark {
        if opts.benchmark_window {
            return crate::benchmark::run_window(
                &opts.root,
                opts.items.as_deref(),
                output,
                opts.size,
                opts.benchmark_samples,
            );
        }
        return crate::benchmark::run(
            &opts.root,
            opts.items.as_deref(),
            output,
            opts.size,
            opts.benchmark_samples,
        );
    }
    if let Some(path) = &opts.check_items {
        return crate::network::check_items(path);
    }
    if let Some(account) = &opts.official_login_probe {
        let password = std::env::var("GT_OFFICIAL_PASSWORD")
            .map_err(|_| "set GT_OFFICIAL_PASSWORD for the official login probe")?;
        let login = crate::network::official_login::probe(account, &password)?;
        println!(
            "official-login: account={} endpoint={} token_length={} maintenance={:?}",
            login.account,
            login.endpoint,
            login.token.len(),
            login.maintenance
        );
        if opts.official_login_connect {
            let session = crate::network::auth::AuthSession {
                token: crate::network::auth::SessionToken::new(login.token.clone()),
                account: crate::network::auth::AccountInfo::new(
                    login.account.clone(),
                    "growtopia",
                    2,
                ),
                expires_in: std::time::Duration::from_secs(3600),
            };
            let options = crate::network::ConnectionOptions {
                profile: crate::protocol::ProtocolVersion::Modern562,
                auth_session: Some(session),
                transport: crate::network::TransportMode::ModernLive,
                ..Default::default()
            };
            let mut connection = crate::network::Connection::connect_with_options(
                login.endpoint,
                &login.account,
                opts.items.as_deref(),
                None,
                options,
            )?;
            let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
            let mut last = String::new();
            loop {
                connection.poll();
                let label = format!("{:?}", connection.session.state);
                if label != last {
                    println!("official-connect: {label}");
                    last = label;
                }
                match &connection.session.state {
                    crate::network::State::WorldSelectReady
                    | crate::network::State::WorldLoaded => break,
                    crate::network::State::Failed(error) => {
                        return Err(format!("official game connection failed: {error}"))
                    }
                    crate::network::State::Disconnected => {
                        return Err("official game connection disconnected".into())
                    }
                    _ => {}
                }
                if std::time::Instant::now() > deadline {
                    return Err("official game connection timed out".into());
                }
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
            println!(
                "official-connect: reached {:?} (no token or credentials printed)",
                connection.session.state
            );
        }
        return Ok(());
    }
    if opts.capture.is_none() {
        opts.media_cache = storage::adopt_cache(opts.media_cache);
    }
    if opts.network_probe {
        if opts.door_probe {
            if opts.world_load_probe.as_deref() != Some("TEST") {
                return Err("door probe requires the isolated TEST door fixture".into());
            }
            return crate::network::door_probe::run(
                opts.server.unwrap(),
                opts.items.as_deref(),
                crate::network::MediaConfig {
                    no_audio: opts.no_audio,
                    assets: opts.root.clone(),
                    cache: opts.media_cache.clone(),
                },
            );
        }
        if opts.permissions_probe {
            return crate::network::permissions_probe::run(
                opts.server.unwrap(),
                opts.items.as_deref(),
                crate::network::MediaConfig {
                    no_audio: opts.no_audio,
                    assets: opts.root.clone(),
                    cache: opts.media_cache.clone(),
                },
            );
        }
        if opts.dialog_probe {
            return crate::network::dialog_probe::run(
                opts.server.unwrap(),
                opts.items.as_deref(),
                crate::network::MediaConfig {
                    no_audio: opts.no_audio,
                    assets: opts.root.clone(),
                    cache: opts.media_cache.clone(),
                },
            );
        }
        if opts.multiplayer_probe {
            return crate::network::multiplayer_probe(
                opts.server.unwrap(),
                opts.items.as_deref(),
                crate::network::MediaConfig {
                    no_audio: opts.no_audio,
                    assets: opts.root.clone(),
                    cache: opts.media_cache.clone(),
                },
                opts.world_capture.as_deref(),
            );
        }
        let media = opts
            .world_select_probe
            .then(|| crate::network::MediaConfig {
                no_audio: opts.no_audio,
                assets: opts.root.clone(),
                cache: opts.media_cache.clone(),
            });
        return crate::network::probe(
            opts.server.unwrap(),
            opts.items.as_deref(),
            media,
            opts.world_load_probe.as_deref(),
            opts.world_capture.as_deref(),
            opts.movement_probe,
            opts.interaction_probe,
            opts.seed_probe,
            opts.hazard_probe,
            opts.connection_options.clone(),
        );
    }
    let resources = Resources::load(&opts.root)?;
    // Scripted runs edit settings as part of their checks; never store those.
    let scripted = probe || opts.smoke || opts.capture.is_some();
    let storage::Loaded { save: source, auto } = storage::load(opts.save, !scripted)?;
    let settings = source.settings();
    let zoom_save = source.float("zoomSave", 0.);
    let toggles = [
        source.integer("touch", 0) != 0,
        source.integer("enter", 0) != 0,
        source.integer("rememberZoom", 0) != 0,
        source.integer("useSpacebarForPunch", 0) != 0,
    ];
    if opts.write_save.as_ref().is_some_and(|p| p.exists()) {
        return Err("--write-save output already exists; choose a new path".into());
    }
    let fullscreen = settings.fullscreen;
    let mut client = Client {
        endpoint: opts.server,
        target_open: false,
        custom_options: None,
        server_address: opts
            .server
            .map(|endpoint| endpoint.to_string())
            .unwrap_or_else(|| "127.0.0.1:17091".into()),
        connection_options: opts.connection_options.clone(),
        auth: crate::network::auth::controller::Controller::new(if opts.connection_options.profile.modern() && !opts.auth_account_mode {
            crate::network::auth::AuthState::Guest
        } else {
            crate::network::auth::AuthState::LoggedOut
        }),
        auth_account_mode: opts.auth_account_mode,
        auth_username: String::new(),
        auth_password: String::new(),
        pending_live_login: None,
        version_retry: None,
        auth_web: false,
        login_screen: None,
        live: opts.live,
        auth_server: opts.auth_server,
        auth_smoke: opts.auth_smoke,
        auth_cancel_smoke: opts.auth_cancel_smoke,
        auth_confirm_smoke: opts.auth_confirm_smoke,
        auth_dismiss_smoke: opts.auth_dismiss_smoke,
        auth_smoke_deadline: None,
        connection: None,
        selector: crate::world_view::Selector::default(),
        console: Default::default(),
        world_renderer: crate::world_view::WorldRenderer::default(),
        scene_revision: u64::MAX,
        inventory_page: 0,
        hud: crate::world_hud::Hud::default(),
        dialog_view: crate::dialog_view::View::default(),
        shop_motion: Default::default(),
        shop_drag: Default::default(),
        shop_new_page: false,
        auction_typing: false,
        dialog_pointer_blocked: false,
        world_options: false,
        world_edit_time: 0.,
        validated_name: String::new(),
        menu_revision: 0,
        media_config: crate::network::MediaConfig {
            no_audio: opts.no_audio,
            assets: opts.root.clone(),
            cache: opts.media_cache,
        },
        items_path: opts.items.or_else(|| {
            // A modern client may keep the decoded wire item database under
            // cache/items.dat. Prefer it when present; private fixtures still
            // supply their own item file explicitly.
            for candidate in [opts.root.join("items.dat"), opts.root.join("cache/items.dat")] {
                if candidate.is_file() {
                    return Some(candidate);
                }
            }
            None
        }),
        resources,
        settings,
        secondary: SecondaryState::new(&source),
        source,
        page: opts.page,
        profile: save::profile_id(),
        scroll: 0.,
        focused: None,
        selected: false,
        hover: None,
        message: None,
        pending_link: None,
        dragging: None,
        toggles,
        zoom_save,
        punch_since: None,
        start: 0.,
        dirty: true,
        no_audio: opts.no_audio,
        smoke: opts.smoke,
        smoke_step: 0,
        smoke_walk_start: None,
        smoke_tile: None,
        smoke_connect_started: false,
        output: opts.write_save,
        output_written: false,
        auto_save: None,
        edited_fields: [false; 3],
        mods_wheel: false,
        reconnect_at: None,
        reconnecting: false,
        discover: opts.discover,
        discovery_job: None,
        discovered_meta: None,
        discovered_proto: 0,
    };
    client.auto_save = match auto {
        Some(path) => Some(storage::AutoSave::new(path, &client.collect(false)?)),
        None => None,
    };
    if opts.capture.is_none() {
        client.restore_live_login();
    }
    let mut canvas = Canvas::new(opts.size.0, opts.size.1);
    render::compose(
        &mut canvas,
        &client.resources,
        &client.view(opts.time),
        &client.secondary,
    );
    if let Some(path) = opts.capture {
        if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        canvas.write_png(&path)?;
        println!("Rendered {:?}: {}", opts.page, path.display());
        return Ok(());
    }
    let mut app = App::new();
    if opts.control {
        app.insert_resource(crate::control::start()?);
    }
    #[cfg(feature = "mod-menu")]
    app.insert_resource(crate::mod_menu::ModMenu::load())
        .add_systems(Update, mod_menu_input.before(input).before(move_players));
    app
        .insert_resource(check)
        .insert_resource(client)
        .insert_resource(Frame {
            canvas,
            image: Handle::default(),
            last_time: -1.,
        })
        .insert_resource(WinitSettings::game())
        .add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "Growtopia: Rust".into(),
                        resolution: WindowResolution::new(opts.size.0, opts.size.1),
                        mode: if fullscreen && !opts.smoke {
                            bevy::window::WindowMode::BorderlessFullscreen(
                                bevy::window::MonitorSelection::Current,
                            )
                        } else {
                            bevy::window::WindowMode::Windowed
                        },
                        ..default()
                    }),
                    ..default()
                })
                .set(AssetPlugin {
                    file_path: opts.root.to_string_lossy().into_owned(),
                    ..default()
                }),
        )
        .add_systems(Startup, setup)
        .add_systems(
            Update,
            (
                input.run_if(|check: Res<MenuCheck>| check.started.is_none()),
                poll_network,
                control,
                move_players,
                smoke,
                draw,
                check_live_menu,
                weather_ambience,
                music_channel,
            )
                .chain(),
        )
        // Closing the window emits AppExit in PostUpdate of the final frame.
        .add_systems(Last, persist)
        .run();
    Ok(())
}
#[derive(Resource)]
struct MenuCheck {
    started: Option<std::time::Instant>,
    step: u8,
    /// Optional world to enter after sign-in, given with --world.
    world: Option<String>,
    screenshot: Option<PathBuf>,
    /// Seconds to stay in the world before the screenshot and exit.
    stay: f32,
    entered_at: Option<f32>,
}

impl MenuCheck {
    fn new(enabled: bool) -> Self {
        Self {
            started: enabled.then(std::time::Instant::now),
            step: 0,
            world: None,
            screenshot: None,
            stay: 3.,
            entered_at: None,
        }
    }
}

// Drive the same visible actions as input(). Never read account fields, submit
// an external prompt, or include free-form messages in output. A world is entered
// only when --world names it.
fn check_live_menu(
    mut check: ResMut<MenuCheck>, mut client: ResMut<Client>, frame: Res<Frame>,
    time: Res<Time>, mut exit: MessageWriter<AppExit>, mut commands: Commands,
) {
    let Some(started) = check.started else { return };
    let now = time.elapsed_secs();
    let visible = |action| frame.canvas.hits.iter().any(|h| h.action == action);
    let ready = client.page == Page::WorldSelect && client.auth.state.is_authenticated();
    let result = if ready && check.world.is_some() && check.step == 2 {
        let name = check.world.clone().unwrap();
        println!("menu-check: world selection ready, entering {name}");
        client.selector.name = name;
        client.action(Action::EnterWorld, now);
        check.step = 3;
        return;
    } else if check.step == 3 && client.page == Page::World {
        let entered = *check.entered_at.get_or_insert(now);
        if now - entered < check.stay {
            return;
        }
        if let Some(path) = check.screenshot.take() {
            println!("menu-check: screenshot {}", path.display());
            commands
                .spawn(bevy::render::view::screenshot::Screenshot::primary_window())
                .observe(bevy::render::view::screenshot::save_to_disk(path));
            check.entered_at = Some(now - check.stay + 1.);
            return;
        }
        "world entered"
    } else if check.step == 3 && client.connection.is_none() {
        "connection ended"
    } else if ready && check.world.is_none() {
        "world selection ready"
    } else if started.elapsed().as_secs() >= 1000 || (check.step < 2 && started.elapsed().as_secs() >= 25) {
        "deadline exceeded"
    } else if client.message.is_some() && client.login_screen.is_none() && client.connection.is_none() {
        "login stopped"
    } else if check.step == 0 && now >= 1.7 && visible(Action::Page(Page::Online)) {
        println!("menu-check: Play Online");
        client.action(Action::Page(Page::Online), now);
        check.step = 1;
        return;
    } else if check.step == 1 && client.page == Page::Online && visible(Action::Toggle(99)) {
        println!("menu-check: Connect");
        client.action(Action::Toggle(99), now);
        check.step = 2;
        return;
    } else if check.step == 2 && client.login_screen.is_none() && client.connection.is_none() {
        "connection ended"
    } else { return };
    println!("menu-check: {result} after {}ms", started.elapsed().as_millis());
    check.started = None;
    exit.write(AppExit::Success);
}

/// Answers `--control` requests on the game thread. See control.rs and mcp.rs.
fn control(
    channel: Option<ResMut<crate::control::Channel>>,
    mut client: ResMut<Client>,
    time: Res<Time>,
    mut commands: Commands,
    mut exit: MessageWriter<AppExit>,
) {
    let Some(mut channel) = channel else { return };
    let pending: Vec<_> = channel.requests.lock().unwrap().try_iter().collect();
    for crate::control::Pending { request, reply } in pending {
        let now = time.elapsed_secs();
        let answer = match control_command(&mut client, &mut channel.held, &request, now, &mut commands) {
            Ok(Some(value)) => value,
            Ok(None) => {
                let _ = reply.send(serde_json::json!({ "ok": true, "quitting": true }));
                exit.write(AppExit::Success);
                continue;
            }
            Err(error) => serde_json::json!({ "ok": false, "error": error }),
        };
        let _ = reply.send(answer);
    }
}

fn control_command(
    client: &mut Client,
    held: &mut crate::control::Held,
    request: &serde_json::Value,
    now: f32,
    commands: &mut Commands,
) -> Result<Option<serde_json::Value>, String> {
    use serde_json::json;
    let int = |key: &str| request[key].as_i64().ok_or(format!("{key} is required"));
    let tile = || -> Result<[i32; 2], String> { Ok([int("x")? as i32, int("y")? as i32]) };
    let seconds = request["seconds"].as_f64().unwrap_or(0.5).clamp(0.05, 10.) as f32;
    let cmd = request["cmd"].as_str().ok_or("cmd is required")?;
    client.dirty = true;
    if cmd == "quit" {
        client.action(Action::Quit, now);
        return Ok(None);
    }
    if cmd == "screenshot" {
        let path = std::path::PathBuf::from(request["path"].as_str().ok_or("path is required")?);
        if path.extension().and_then(|e| e.to_str()) != Some("png") {
            return Err("screenshot path must end in .png".into());
        }
        if path.exists() {
            return Err("screenshot output must be a new file".into());
        }
        commands
            .spawn(bevy::render::view::screenshot::Screenshot::primary_window())
            .observe(bevy::render::view::screenshot::save_to_disk(path.clone()));
        return Ok(Some(json!({ "ok": true, "path": path })));
    }
    if cmd == "connect" {
        if client.connection.is_some() {
            return Err("already connected".into());
        }
        if client.page != Page::Online {
            client.action(Action::Page(Page::Online), now);
        }
        client.action(Action::Toggle(99), now);
        return Ok(Some(json!({ "ok": true, "note": "signing in with the saved login; poll status" })));
    }
    if cmd == "status" {
        let mut out = json!({
            "ok": true,
            "page": format!("{:?}", client.page),
            "message": client.message,
            "authenticated": client.auth.state.is_authenticated(),
            "signing_in": client.auth.state.is_busy() || client.login_screen.is_some(),
            "connected": client.connection.is_some(),
        });
        if let Some(c) = &client.connection {
            let s = &c.session;
            out["state"] = json!(format!("{:?}", s.state));
            out["hint"] = json!(s.interaction_hint);
            if let Some(w) = &s.world {
                out["world"] = json!({
                    "name": String::from_utf8_lossy(&w.name),
                    "width": w.width,
                    "height": w.height,
                });
            }
            if let Some(p) = s.avatars.local() {
                out["player"] = json!({
                    "name": p.name,
                    "position": p.position,
                    "tile": [((p.position[0] + p.size[0] / 2.) / 32.).floor(), ((p.position[1] + p.size[1] / 2.) / 32.).floor()],
                    "dead": p.dead,
                });
            }
            out["selected_item"] = json!(s.inventory.selected);
        }
        return Ok(Some(out));
    }
    if cmd == "console" {
        let n = request["lines"].as_u64().unwrap_or(20).min(200) as usize;
        let log = &client.selector.log;
        return Ok(Some(json!({ "ok": true, "lines": log[log.len().saturating_sub(n)..] })));
    }
    match cmd {
        "move" => {
            let (left, right) = match request["direction"].as_str() {
                Some("left") => (true, false),
                Some("right") => (false, true),
                _ => return Err("direction must be left or right".into()),
            };
            let jump = request["jump"].as_bool().unwrap_or(false);
            *held = crate::control::Held {
                input: crate::avatar::Input { left, right, jump, jump_pressed: jump },
                until: now + seconds,
            };
            return Ok(Some(json!({ "ok": true, "seconds": seconds })));
        }
        "jump" => {
            *held = crate::control::Held {
                input: crate::avatar::Input { jump: true, jump_pressed: true, ..Default::default() },
                until: now + seconds,
            };
            return Ok(Some(json!({ "ok": true, "seconds": seconds })));
        }
        "stop" => {
            *held = Default::default();
            return Ok(Some(json!({ "ok": true })));
        }
        "join" => {
            let name = request["world"].as_str().ok_or("world is required")?;
            crate::network::session_world_name(name)?;
            if client.page != Page::WorldSelect {
                return Err(format!("join needs the world selector, page is {:?}", client.page));
            }
            client.selector.name = name.to_string();
            client.action(Action::EnterWorld, now);
            return Ok(Some(json!({ "ok": true, "note": "joining; poll status" })));
        }
        "leave" => {
            client.action(Action::LeaveWorld, now);
            return Ok(Some(json!({ "ok": true })));
        }
        "select" => {
            let id = int("item")? as u16;
            client.action(Action::SelectItem(id), now);
            let selected = client.connection.as_ref().map(|c| c.session.inventory.selected);
            return Ok(Some(json!({ "ok": selected == Some(id), "selected_item": selected })));
        }
        _ => {}
    }
    let connection = client.connection.as_mut().ok_or("not connected")?;
    let session = &mut connection.session;
    match cmd {
        "use_tile" => {
            if let Some(id) = request["item"].as_u64() {
                session.inventory.selected = id as u16;
            }
            let at = tile()?;
            let sent = session.edit_tile(at)?;
            Ok(Some(json!({ "ok": true, "sent": sent, "item": session.inventory.selected, "hint": session.interaction_hint })))
        }
        "activate" => {
            let sent = session.activate_tile(tile()?)?;
            Ok(Some(json!({ "ok": true, "sent": sent })))
        }
        "respawn" => {
            session.hud_request("respawn")?;
            Ok(Some(json!({ "ok": true })))
        }
        "chat" => {
            let text = request["text"].as_str().ok_or("text is required")?;
            let sent = session.send_chat(text)?;
            Ok(Some(json!({ "ok": true, "sent": sent })))
        }
        "inventory" => {
            let items = session.items.clone();
            let name = |id: u16| {
                items.as_ref().and_then(|db| db.records.get(id as usize))
                    .map(|r| String::from_utf8_lossy(&r.name).into_owned())
            };
            let stacks: Vec<_> = session.inventory.stacks.iter()
                .map(|(id, s)| json!({ "item": id, "name": name(*id), "amount": s.amount }))
                .collect();
            Ok(Some(json!({ "ok": true, "selected_item": session.inventory.selected, "items": stacks })))
        }
        "tile" => {
            let world = session.world.as_ref().ok_or("no loaded world")?;
            let index = crate::interaction::index(world, tile()?)?;
            let t = &world.tiles[index];
            let name = |id: u16| {
                session.items.as_ref().and_then(|db| db.records.get(id as usize))
                    .map(|r| String::from_utf8_lossy(&r.name).into_owned())
            };
            let mut extra = t.extra.as_ref().map(|e| format!("{e:?}")).unwrap_or_default();
            extra.truncate(400);
            Ok(Some(json!({
                "ok": true,
                "index": index,
                "foreground": t.foreground, "foreground_name": name(t.foreground),
                "background": t.background, "background_name": name(t.background),
                "parent": t.parent,
                "flags": format!("0x{:04x}", t.flags),
                "extra": extra,
            })))
        }
        other => Err(format!("unknown command {other}")),
    }
}

fn poll_network(time: Res<Time>, mut client: ResMut<Client>, check: Res<MenuCheck>) {
    client.poll_auth(time.elapsed_secs());
    if client.connection.is_none() {
        client.poll_reconnect(time.elapsed_secs());
        client.poll_discovery(time.elapsed_secs());
    }
    let Some(mut connection) = client.connection.take() else {
        return;
    };
    let was_trading = connection.session.trading();
    let previous = crate::network::auth::diagnostics::stage(&connection.session.state);
    let icon = crate::network::local_icon_state(
        connection.session.dialog_open(),
        client.hud.chat_open,
        &client.hud.chat_text,
    );
    connection.session.set_icon_state(icon);
    connection.poll();
    // Quick-slot work from snapshots, pickups and emptied stacks (5.63 PlayerItems).
    client.hud.in_ftue = connection.session.in_ftue();
    let flags = connection.session.avatars.local().map_or(0, |p| p.state[1]);
    client.hud.hides_exit = crate::small_gaps::hides_exit(connection.session.touch.ftue_switch, flags);
    if let Some(percent) = connection.session.touch.inventory_percent.take() {
        crate::small_gaps::set_inventory_height(&mut client.hud, percent);
    }
    if connection.session.avatars.effects.ui.update(&client.hud, time.delta_secs()) {
        connection.session.gem_counter.wake();
    }
    client.hud.hide_billboards = client.source.integer("Client", 0) & crate::secondary::DISABLE_BILLBOARD != 0;
    client.hud.offers_security = connection.session.offers_security();
    connection.session.follow_guide_camera();
    connection.session.inventory.planter = connection.session.planter;
    client.hud.sync_quick_slots(&mut connection.session.inventory, connection.session.items.as_deref());
    if let Some(screen) = &mut client.login_screen {
        let progress = connection.update_progress();
        if screen.progress != progress {
            screen.progress = progress;
            client.dirty = true;
        }
    }
    if client.live {
        for label in connection.session.admission_events.drain(..) {
            crate::network::auth::diagnostics::record(label);
        }
        crate::network::auth::diagnostics::transition(previous, &connection.session.state);
        if let Some(detail) = connection.session.admission_timeout_detail {
            crate::network::auth::diagnostics::record(detail);
            crate::network::auth::diagnostics::admission_summary(&connection.session.admission);
        }
    }
    // A drop after logon, `logon_fail` after a transfer, or a connect timeout:
    // 5.63 reconnects instead of ending the session (`DoReconnect`).
    if let Some(delay) = connection.session.reconnect_delay() {
        if client.live {
            crate::network::auth::diagnostics::record("reconnect scheduled");
        }
        while let Some(line) = connection.session.console.pop_front() {
            client.selector.log.push(line);
        }
        drop(connection);
        client.schedule_reconnect(delay, time.elapsed_secs());
        return;
    }
    if client.connection_options.profile.modern() {
        use crate::network::auth::controller::Progress;
        let live = client.live;
        let account = client.auth_account_mode;
        match client.auth.observe(&mut connection, live, account, std::time::Instant::now()) {
            Progress::Pending => {}
            Progress::Confirmed => {
                client.reconnecting = false;
                // Every game-server hop (world joins included) confirms the
                // account again. Announce only the sign-in itself, which still
                // shows its login screen.
                if client.login_screen.is_some() {
                    client.message = client.auth.state.status_line();
                }
                // Remember a version the live server accepted after an update notice.
                let version = crate::protocol::modern_version();
                if live && check.started.is_none() && version != crate::protocol::DEFAULT_MODERN_VERSION
                    && crate::storage::load_game_version().as_deref() != Some(version)
                {
                    let _ = crate::storage::save_game_version(version);
                }
                client.version_retry = None;
                #[cfg(windows)]
                if live && let Some((name, password)) = client.pending_live_login.take()
                    && check.started.is_none()
                    && crate::live_credentials::LIVE.save(&name, &password).is_err()
                {
                    client.message = Some("Signed in, but Windows could not save the Grow ID.".into());
                }
            }
            Progress::Ended(message) => {
                client.pending_live_login = None;
                client.selector.waiting = false;
                let current = crate::protocol::modern_version();
                if let Some(required) = connection.session.required_version.clone() {
                    let newer = crate::protocol::version_key(&required) > crate::protocol::version_key(current);
                    let retried = client.version_retry.as_deref() == Some(required.as_str());
                    if live && newer && !retried && check.started.is_none()
                        && client.login_screen.is_some()
                        && crate::protocol::set_modern_version(&required).is_ok()
                    {
                        client.version_retry = Some(required.clone());
                        if let Some(screen) = &mut client.login_screen {
                            // Reconnect at once: a version change, not a transport backoff.
                            screen.log(&format!("Server requires version {required}; this client sent {current}. Updating..."));
                            screen.retry_now(time.elapsed_secs());
                        }
                        client.message = None;
                        client.dirty = true;
                        return;
                    }
                    client.version_retry = None;
                    client.login_screen = None;
                    client.navigate(Page::Online, time.elapsed_secs());
                    client.message = Some(format!(
                        "Update required: the server asks for version {required}; this client sent {current}."
                    ));
                    return;
                }
                let transient = !connection.session.logon_rejected
                    && match &connection.session.state {
                        crate::network::State::Disconnected => true,
                        crate::network::State::Failed(reason) => reason.contains("timed out"),
                        _ => false,
                    };
                // Retrying a web sign-in would reopen its window unasked.
                if transient && check.started.is_none() && !client.auth_web
                    && let Some(screen) = &mut client.login_screen
                    && screen.retry(time.elapsed_secs(), "Game connection interrupted.", login_screen::RETRIES) {
                    client.message = None;
                    client.dirty = true;
                    return;
                }
                client.version_retry = None;
                client.login_screen = None;
                client.navigate(Page::Online, time.elapsed_secs());
                client.message = Some(message);
                return;
            }
        }
    }
    if !was_trading && connection.session.trading() && !client.hud.inventory_open {
        client.hud.inventory_open = true;
        client.hud.inventory_y = 956.;
    }
    if let Some((name, password)) = connection.session.account_update.take() {
        client.settings.grow_id = name;
        client.edited_fields[1] = true;
        if let Some(password) = password {
            client.settings.password = password;
            client.settings.use_grow_id = true;
            client.edited_fields[2] = true;
        }
        client.dirty = true;
    }
    if client.dialog_view.revision != connection.session.dialog_revision {
        let icons = connection
            .session
            .dialog
            .as_ref()
            // Labels, icon buttons, check-icons and rating icons all need their sheets.
            .map(crate::dialog::Dialog::icon_ids)
            .unwrap_or_default();
        if let Some(items) = &connection.session.items {
            let config = client.media_config.clone();
            for id in icons {
                if let Err(error) =
                    client
                        .world_renderer
                        .load_item(id, items, &config.assets, &config.cache)
                {
                    connection.session.interaction_hint = error;
                }
            }
        }
        if let Some(shop) = connection.session.dialog.as_ref().and_then(|d| d.shop.as_ref()) {
            let config = client.media_config.clone();
            for path in shop.textures() {
                client.resources.load_art(path, &config.assets, &config.cache);
            }
            if let Some(items) = &connection.session.items {
                for id in shop.extra.item_ids() {
                    if let Err(error) =
                        client.world_renderer.load_item(id, items, &config.assets, &config.cache)
                    {
                        connection.session.interaction_hint = error;
                        break;
                    }
                }
            }
            client.shop_new_page = true;
        }
        client.shop_drag.stop();
        client.dialog_view = crate::dialog_view::View {
            revision: connection.session.dialog_revision,
            opened_at: Some(time.elapsed_secs()),
            focus: connection
                .session
                .dialog
                .as_ref()
                .and_then(|dialog| dialog.initial_focus()),
            ..Default::default()
        };
        client.focused = None;
        client.hud.menu_open = false;
        client.hud.chat_open = false;
        if connection.session.picking_item() {
            client.hud.inventory_open = true;
            client.hud.inventory_y = 452.;
            client.hud.selection_source = None;
            client.hud.inventory_page = 0;
            client.inventory_page = 0;
        } else if !connection.session.trading() {
            client.hud.inventory_open = false;
        }
        client.hud.console_open = false;
        client.hud.panel_drag = None;
        client.hud.stop_scroll();
        client.dirty = true;
    }
    let finished = matches!(
        connection.session.state,
        crate::network::State::Failed(_) | crate::network::State::Disconnected
    );
    if connection.session.state == crate::network::State::WorldSelectReady {
        if client.connection_options.profile.modern()
            && client.auth_account_mode
            && !client.auth.state.is_authenticated()
        {
            // Do not expose world selection until the new connection confirms
            // the account identity.
            client.message = Some("Waiting for account confirmation...".into());
            client.connection = Some(connection);
            return;
        }
        client.world_options = false;
        client.login_screen = None;
        client.hud.menu_open = false;
        if client.page != Page::WorldSelect {
            client.page = Page::WorldSelect;
            client.message = None;
            client.focused = Some(5);
            client.selected = true;
            client.selector.waiting = false;
            client.world_edit_time = time.elapsed_secs() - 2.;
            client.validated_name.clear();
            client.dirty = true;
        }
        if client.menu_revision != connection.session.menu_revision {
            if let Some(payload) = &connection.session.world_select {
                client.selector.apply(payload);
            }
            client.menu_revision = connection.session.menu_revision;
            client.validated_name.clear();
            client.world_edit_time = time.elapsed_secs() - 2.;
            client.dirty = true;
        }
        if client.selector.waiting {
            client.selector.waiting = false;
            client.dirty = true;
        }
        if let Some((name, available)) = connection.session.validation.take()
            && name.eq_ignore_ascii_case(&client.selector.name)
        {
            client.validated_name = client.selector.name.clone();
            client.selector.create = available == 1;
            client.selector.hint = match available {
                -1 => "Invalid world name - please try again!".into(),
                1 => "Hit Enter or tap 'Create World' to make this world!".into(),
                _ => "Hit Enter or tap 'Enter World' to join this world!".into(),
            };
            client.dirty = true;
        }
        if let Some(error) = connection.session.world_entry_error.take() {
            client.selector.hint = format!("Cannot load world: {error}");
            client.validated_name = client.selector.name.clone();
            client.dirty = true;
        }
        if time.elapsed_secs() - client.world_edit_time >= 2.
            && client.validated_name != client.selector.name
            && !client.selector.name.is_empty()
            && !client.selector.name.eq_ignore_ascii_case("START")
        {
            if let Ok(true) = connection.session.validate_world(&client.selector.name) {
                client.validated_name = client.selector.name.clone();
            }
        }
    } else if connection.session.state == crate::network::State::WorldLoaded {
        if (client.page != Page::World && !client.world_options)
            || client.scene_revision != connection.session.scene_revision
        {
            client.login_screen = None;
            let entering = client.page != Page::World && !client.world_options;
            let config = client.media_config.clone();
            if let Some(items) = &connection.session.items {
                for id in connection.session.partner_items().chain(
                    connection
                        .session
                        .avatars
                        .actors
                        .values()
                        .flat_map(|p| p.clothing.into_iter().chain(p.custom.shown_items()).chain(p.styles.shown_items()))
                        .filter(|&id| id != 0),
                )
                .chain(connection.session.avatars.effects.seed_flights().map(|f| f.item))
                .chain(connection.session.avatars.battle_items())
                .chain(crate::battle::CARRIED_SHEETS.into_iter().filter(|_| connection.session.avatars.battle.active))
                {
                    let _ =
                        client
                            .world_renderer
                            .load_item(id, items, &config.assets, &config.cache);
                }
            }
            let load = client.world_renderer.load(
                connection.session.world.as_ref().unwrap(),
                connection.session.items.as_ref().unwrap(),
                &config.assets,
                &config.cache,
            );
            let load = load.and_then(|_| {
                client.world_renderer.load_inventory(
                    &connection.session.inventory,
                    connection.session.items.as_ref().unwrap(),
                    &config.assets,
                    &config.cache,
                )
            });
            if let Err(error) = load {
                connection.session.fail(error);
            } else {
                client.scene_revision = connection.session.scene_revision;
                if entering {
                    client.world_renderer.fish.clear();
                    client.world_renderer.darkness = Default::default();
                    client.world_renderer.machines = Default::default();
                    client.world_renderer.extras = Default::default();
                    client.world_renderer.clear_captions();
                    client.inventory_page = 0;
                    client.hud = Default::default();
                }
                if !client.world_options {
                    client.page = Page::World;
                }
                if entering {
                    client.message = None;
                    client.focused = None;
                }
                client.dirty = true;
            }
        }
        client.dirty = true;
    } else if !matches!(client.page, Page::WorldSelect | Page::World) {
        let status = connection.status();
        if client.message.as_deref() != Some(&status) {
            client.message = Some(status);
            client.dirty = true;
        }
    }
    while let Some(line) = connection.session.console.pop_front() {
        if let Some(screen) = &mut client.login_screen {
            screen.log(&line);
        }
        client.selector.log.push(line);
        if client.selector.log.len() > crate::network::CONSOLE_HISTORY_LIMIT {
            client.selector.log.remove(0);
        }
        let state = &mut *client;
        let added = state.console.added(&state.resources, &state.selector.log);
        state.hud.history_changed(state.console.rows.len(), added);
        client.dirty = true;
    }
    if finished || matches!(connection.session.state, crate::network::State::Failed(_)) {
        client.message = Some(connection.status());
        client.selector.waiting = false;
        client.dirty = true;
    } else {
        client.connection = Some(connection);
    }
}
fn move_players(
    mut commands: Commands,
    server: Res<AssetServer>,
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    window: Single<&Window, With<PrimaryWindow>>,
    mut client: ResMut<Client>,
    control: Option<ResMut<crate::control::Channel>>,
    #[cfg(feature = "mod-menu")] mut mods: ResMut<crate::mod_menu::ModMenu>,
) {
    let no_audio = client.no_audio;
    let sfx_volume = client.settings.sfx_volume;
    if let Some(connection) = &mut client.connection {
        while let Some(sound) = connection.session.take_sound() {
            if !no_audio {
                commands.spawn((
                    AudioPlayer::new(server.load(sound.file)),
                    PlaybackSettings {
                        volume: Volume::Linear(sfx_volume),
                        ..PlaybackSettings::DESPAWN
                    },
                ));
            }
        }
    }
    if let Some(sound) = client.advance_shop(time.elapsed_secs(), time.delta_secs(), [window.width(), window.height()])
        && !no_audio
    {
        commands.spawn((
            AudioPlayer::new(server.load(sound.file())),
            PlaybackSettings { volume: Volume::Linear(sfx_volume), ..PlaybackSettings::DESPAWN },
        ));
    }
    if client.page != Page::World {
        return;
    }
    // Touch controls are off while the local player's pets fight.
    let blocked = client.connection.as_ref().is_some_and(|c| {
        c.session.dialog_open() || c.session.avatars.pet_battle().is_some()
    });
    let active = window.focused
        && client.message.is_none()
        && !client.hud.menu_open
        && !client.hud.chat_open
        && !blocked;
    let door = client
        .connection
        .as_ref()
        .and_then(|c| c.session.standing_door());
    // --control movement ignores window focus, so an automated client keeps moving
    // in the background. Menus, chat and dialogs still block it.
    let held = control.map_or_else(Default::default, |mut c| c.held.input(time.elapsed_secs()));
    let held_ok = client.message.is_none()
        && !client.hud.menu_open
        && !client.hud.chat_open
        && !blocked;
    let up_pressed = keys.just_pressed(KeyCode::ArrowUp);
    // The save's `useSpacebarForPunch`.
    let space_jump = !client.toggles[3];
    let jump = active
        && (space_jump && keys.pressed(KeyCode::Space)
            || keys.pressed(KeyCode::KeyW)
            || (door.is_none() && keys.pressed(KeyCode::ArrowUp)));
    let input = crate::avatar::Input {
        left: active && (keys.pressed(KeyCode::KeyA) || keys.pressed(KeyCode::ArrowLeft))
            || held_ok && held.left,
        right: active && (keys.pressed(KeyCode::KeyD) || keys.pressed(KeyCode::ArrowRight))
            || held_ok && held.right,
        jump: jump || held_ok && held.jump,
        jump_pressed: jump
            && (keys.just_pressed(KeyCode::KeyW)
                || keys.just_pressed(KeyCode::ArrowUp)
                || space_jump && keys.just_pressed(KeyCode::Space))
            || held_ok && held.jump_pressed,
    };
    // 5.43 NetControllerLocal::OnPunch 140b9a6f0: while the punch key is held the button
    // punch repeats each update (paced by the punch reload) for up to 10 s of holding.
    let punch_key = active && client.toggles[3] && keys.pressed(KeyCode::Space);
    let now_s = time.elapsed_secs();
    if !punch_key {
        client.punch_since = None;
    } else if client.punch_since.is_none() {
        client.punch_since = Some(now_s);
    }
    let punch_now = punch_key && client.punch_since.is_some_and(|t| now_s - t < 11.);
    let client = &mut *client;
    let no_audio = client.no_audio;
    let sfx_volume = client.settings.sfx_volume;
    if let Some(connection) = &mut client.connection {
        // Refusals (reload, no Fist) are silent, as with the native button.
        let held = punch_now && !connection.session.trading();
        let _ = connection.session.punch_held(held);
        if active && connection.session.trading() {
            let request = if keys.just_pressed(KeyCode::F6) {
                Some(format!("/offer {}", connection.session.inventory.selected))
            } else if keys.just_pressed(KeyCode::F7) {
                Some("/accept".into())
            } else if keys.just_pressed(KeyCode::F8) {
                Some("/cancel".into())
            } else {
                None
            };
            if let Some(cmd) = request
                && let Err(e) = connection.session.send_chat(&cmd)
            {
                connection.session.interaction_hint = e;
            }
        }
        if active
            && up_pressed
            && let Some(tile) = door
        {
            if let Err(e) = connection.session.activate_tile(tile) {
                connection.session.interaction_hint = e;
            }
        } else if active && keys.just_pressed(KeyCode::KeyE) {
            if let Err(e) = connection.session.activate_nearby() {
                connection.session.interaction_hint = e;
            }
        }
        #[cfg(feature = "mod-menu")]
        let step = mods.before_step(connection, input, time.delta_secs());
        #[cfg(not(feature = "mod-menu"))]
        let step = Some((input, time.delta_secs()));
        if let Some((input, dt)) = step {
            if let (Some(world), Some(items)) =
                (&connection.session.world, &connection.session.items)
            {
                let viewport = [window.width(), window.height()];
                let camera = crate::world_view::WorldRenderer::camera_with_hud(
                    world, items, &connection.session.avatars, viewport, &client.hud,
                );
                let span = [viewport[0] / camera.zoom, viewport[1] / camera.zoom];
                connection.session.view = Some([
                    camera.origin[0],
                    camera.origin[1],
                    camera.origin[0] + span[0],
                    camera.origin[1] + span[1],
                ]);
            }
            // Down key (5.43 SetDownKeyState): a ghost sinks through floors while it is held.
            if let Some(player) = connection.session.avatars.local_mut() {
                player.down_key = active && (keys.pressed(KeyCode::ArrowDown) || keys.pressed(KeyCode::KeyS));
            }
            connection.move_players(input, dt);
        }
        // Timer-driven tile state changes play the item's own audio. The native
        // draw pass only reaches tiles inside the viewport, so gate on the same
        // camera projection the renderer uses.
        let tile_sounds = connection.session.take_tile_sounds();
        if !tile_sounds.is_empty()
            && !no_audio
            && let (Some(world), Some(items)) =
                (&connection.session.world, &connection.session.items)
        {
            let viewport = [window.width(), window.height()];
            let camera =
                crate::world_view::WorldRenderer::camera_with_hud(
                    world, items, &connection.session.avatars, viewport, &client.hud,
                );
            for sound in tile_sounds {
                let at = camera.project([sound.at[0] + 16., sound.at[1] + 16.]);
                if at[0] >= 0.
                    && at[1] >= 0.
                    && at[0] <= viewport[0]
                    && at[1] <= viewport[1]
                {
                    commands.spawn((
                        AudioPlayer::new(server.load(sound.file)),
                        PlaybackSettings {
                            volume: Volume::Linear(sfx_volume),
                            ..PlaybackSettings::DESPAWN
                        },
                    ));
                }
            }
        }
        // Avatar sounds (5.63 NetAvatar::PlayPositioned 0x140516a70) and packet sounds
        // fade with distance from the view centre (0x140563e90).
        let view = match (&connection.session.world, &connection.session.items) {
            (Some(world), Some(items)) => {
                let viewport = [window.width(), window.height()];
                let camera = crate::world_view::WorldRenderer::camera_with_hud(
                    world, items, &connection.session.avatars, viewport, &client.hud,
                );
                let zoom = camera.zoom.max(0.01);
                Some((camera.origin, [viewport[0] / zoom, viewport[1] / zoom]))
            }
            _ => None,
        };
        let mut positioned: Vec<(std::borrow::Cow<'static, str>, [f32; 2])> = connection
            .session
            .take_positioned_sounds()
            .into_iter()
            .map(|sound| (sound.file, sound.at))
            .collect();
        for player in connection.session.avatars.actors.values_mut() {
            while let Some(sound) = player.pending_sounds.pop_front() {
                positioned.push((sound, player.position));
            }
        }
        if !no_audio && let Some((origin, size)) = view {
            for (file, at) in positioned {
                let volume = crate::sound::positioned_volume(origin, size, at);
                if volume > 0. {
                    commands.spawn((
                        AudioPlayer::new(server.load(file.into_owned())),
                        PlaybackSettings {
                            volume: Volume::Linear(sfx_volume * volume),
                            ..PlaybackSettings::DESPAWN
                        },
                    ));
                }
            }
        }
    }
    client.dirty = true;
}
/// Hands this frame's pointer, keys and text to the admin menu before the game sees them.
#[cfg(feature = "mod-menu")]
#[allow(clippy::too_many_arguments)]
fn mod_menu_input(
    time: Res<Time>,
    window: Single<&Window, With<PrimaryWindow>>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut mouse: ResMut<ButtonInput<MouseButton>>,
    mut events: MessageReader<KeyboardInput>,
    mut wheel: MessageReader<MouseWheel>,
    mut client: ResMut<Client>,
    mut mods: ResMut<crate::mod_menu::ModMenu>,
) {
    use crate::mod_menu::{FrameInput, TextEvent};
    let ctrl = keys.pressed(KeyCode::ControlLeft) || keys.pressed(KeyCode::ControlRight);
    let text: Vec<TextEvent> = events
        .read()
        .filter(|e| e.state.is_pressed())
        .filter_map(|e| match (&e.logical_key, e.key_code) {
            (_, KeyCode::Backspace) => Some(TextEvent::Backspace),
            (_, KeyCode::Enter | KeyCode::NumpadEnter) => Some(TextEvent::Enter),
            (_, KeyCode::Escape) => Some(TextEvent::Escape),
            (Key::Space, _) | (_, KeyCode::Space) => Some(TextEvent::Char(" ".into())),
            (Key::Character(t), _) if !ctrl => Some(TextEvent::Char(t.to_string())),
            _ => None,
        })
        .collect();
    let wheel_y: f32 = wheel.read().map(|e| e.y.signum()).sum();
    let dialog = client.connection.as_ref().is_some_and(|c| c.session.dialog_open());
    let in_world = window.focused
        && client.page == Page::World
        && client.login_screen.is_none()
        && client.message.is_none()
        && !client.hud.menu_open
        && !dialog;
    let typing = client.hud.chat_open;
    let camera = (client.page == Page::World)
        .then_some(client.connection.as_ref())
        .flatten()
        .and_then(|c| {
            let (world, items) = (c.session.world.as_ref()?, c.session.items.as_ref()?);
            Some(crate::world_view::WorldRenderer::camera_with_hud(
                world,
                items,
                &c.session.avatars,
                [window.width(), window.height()],
                &client.hud,
            ))
        });
    let free = in_world && !typing;
    let held = |codes: &[KeyCode]| free && codes.iter().any(|k| keys.pressed(*k));
    let frame = FrameInput {
        cursor: window.cursor_position().map(|p| [p.x, p.y]),
        left_down: mouse.pressed(MouseButton::Left),
        left_pressed: mouse.just_pressed(MouseButton::Left),
        left_released: mouse.just_released(MouseButton::Left),
        right_pressed: mouse.just_pressed(MouseButton::Right),
        wheel: wheel_y,
        ctrl,
        shift: keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight),
        alt: keys.pressed(KeyCode::AltLeft) || keys.pressed(KeyCode::AltRight),
        keys: if window.focused { keys.get_just_pressed().copied().collect() } else { Vec::new() },
        held: [
            held(&[KeyCode::ArrowLeft, KeyCode::KeyA]),
            held(&[KeyCode::ArrowRight, KeyCode::KeyD]),
            held(&[KeyCode::ArrowUp, KeyCode::KeyW, KeyCode::Space]),
            held(&[KeyCode::ArrowDown, KeyCode::KeyS]),
        ],
        text,
        in_world,
        typing_elsewhere: typing,
        camera,
        dt: time.delta_secs(),
        time: time.elapsed_secs(),
    };
    let was_open = mods.is_open();
    let client = &mut *client;
    let consumed = mods.handle_input(&frame, client.connection.as_mut());
    if consumed.pointer {
        mouse.clear_just_pressed(MouseButton::Left);
        mouse.clear_just_pressed(MouseButton::Right);
        client.dialog_pointer_blocked = true;
    }
    if consumed.keyboard {
        keys.reset_all();
    }
    client.mods_wheel = consumed.wheel;
    if mods.is_open() || was_open {
        client.dirty = true;
    }
    if was_open && !mods.is_open() {
        mods.save();
    }
}
fn setup(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut frame: ResMut<Frame>,
) {
    commands.spawn((Camera2d, Msaa::Off));
    let mut image = Image::new(
        Extent3d {
            width: frame.canvas.width,
            height: frame.canvas.height,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        frame.canvas.pixels.clone(),
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );
    image.sampler = ImageSampler::linear();
    frame.image = images.add(image);
    commands.spawn((Sprite::from_image(frame.image.clone()), Screen));
    // The title theme now starts through the music channel (`music_channel`).
}
#[allow(clippy::too_many_arguments)]
fn input(
    mut commands: Commands,
    time: Res<Time>,
    mut client: ResMut<Client>,
    frame: Res<Frame>,
    window: Single<&Window, With<PrimaryWindow>>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut chars: MessageReader<KeyboardInput>,
    mut wheel: MessageReader<MouseWheel>,
    mut exit: MessageWriter<AppExit>,
    server: Res<AssetServer>,
) {
    let now = time.elapsed_secs();
    if !window.focused || !mouse.pressed(MouseButton::Left) || client.hud.menu_open {
        client.hud.stop_scroll();
    }
    if !mouse.pressed(MouseButton::Left) {
        client.dialog_pointer_blocked = false;
    }
    if client.login_screen.is_some() {
        chars.clear();
        if !window.focused {
            wheel.clear();
            return;
        }
        let cancel = keys.just_pressed(KeyCode::Escape)
            || mouse.just_pressed(MouseButton::Left) && window.cursor_position().is_some_and(|p| {
                frame.canvas.hits.iter().any(|hit| {
                    hit.action == Action::AuthCancel && hit.rect.contains(p.x, p.y)
                })
            });
        if cancel {
            client.action(Action::AuthCancel, now);
            client.message = None;
        } else if !wheel.is_empty() {
            client.dirty = true;
            let screen = client.login_screen.as_mut().unwrap();
            for ev in wheel.read() {
                screen.scroll = (screen.scroll as i32 + ev.y.signum() as i32 * 3).clamp(0, 64) as usize;
            }
        }
        return;
    }
    // The rendered message is above a server dialog and must own its input too.
    if client.message.is_some() {
        chars.clear();
        wheel.clear();
        if !window.focused {
            return;
        }
        if keys.just_pressed(KeyCode::Escape) {
            client.action(Action::CloseMessage, now);
        } else if mouse.just_pressed(MouseButton::Left) {
            client.dialog_pointer_blocked = true;
            let action = window.cursor_position().and_then(|p| {
                frame
                    .canvas
                    .hits
                    .iter()
                    .rev()
                    .find(|hit| hit.rect.contains(p.x, p.y))
                    .map(|hit| hit.action)
            });
            if let Some(action @ (Action::CloseMessage | Action::LaunchLink)) = action {
                client.action(action, now);
            }
        }
        client.dirty = true;
        return;
    }
    let pointer = window.cursor_position().map(|p| {
        [p.x * 1536. / window.width(), p.y * 1152. / window.height()]
    });
    let rows = client.console.rows.len();
    let interactive = client.page == Page::World && window.focused && !client.hud.menu_open && client.message.is_none()
        && !client.target_open && client.hud.panel_drag.is_none();
    if interactive && mouse.pressed(MouseButton::Left) && let Some(point) = pointer {
        let state = &mut *client;
        if let Some(connection) = &state.connection
            && (!connection.session.dialog_open() || connection.session.picking_item())
            && state.hud.scroll_pointer(
                &connection.session.inventory, rows, point, mouse.just_pressed(MouseButton::Left),
            )
        {
            state.inventory_page = state.hud.inventory_page;
            state.dialog_pointer_blocked = true;
            state.dirty = true;
            wheel.clear();
            return;
        }
    }
    if client.connection.as_ref().is_some_and(|c| c.session.picking_item()) {
        chars.clear();
        if !window.focused {
            wheel.clear();
            return;
        }
        let hover = window.cursor_position().and_then(|p| {
            frame.canvas.hits.iter().rev().find(|hit| hit.rect.contains(p.x, p.y))
                .map(|hit| hit.action)
        });
        let clicked = mouse.just_pressed(MouseButton::Left);
        if keys.just_pressed(KeyCode::Escape) || clicked && hover == Some(Action::ToggleInventory) {
            client.connection.as_mut().unwrap().session.close_dialog(false);
        } else if clicked {
            match hover {
                Some(Action::SelectItem(id)) => {
                    client.connection.as_mut().unwrap().session.pick_inventory_item(id);
                }
                Some(action @ Action::InventoryPage(_)) => { client.action(action, now); }
                _ => {}
            }
        }
        for event in wheel.read() {
            if event.y != 0. {
                client.action(Action::InventoryPage(if event.y < 0. { 1 } else { -1 }), now);
            }
        }
        client.dialog_pointer_blocked |= clicked;
        client.dirty = true;
        return;
    }
    if let Some(connection) = &mut client.connection {
        let prompts = connection.session.login_prompts.open();
        let pointer = crate::login_prompts::PlayerPointer::read(&window, &mouse);
        connection.session.login_pointer(pointer.as_ref());
        if prompts {
            if keys.just_pressed(KeyCode::Escape) {
                connection.session.login_prompts.close();
            }
            chars.clear();
            wheel.clear();
            client.dialog_pointer_blocked = true;
            client.dirty = true;
            return;
        }
    }
    if client.connection.as_ref().is_some_and(|c| c.session.auction_page.open()) {
        if !window.focused {
            wheel.clear();
            chars.clear();
            return;
        }
        let hit = window.cursor_position().filter(|_| mouse.just_pressed(MouseButton::Left)).and_then(|p| {
            client.dialog_pointer_blocked = true;
            frame.canvas.hits.iter().rev().find(|h| h.rect.contains(p.x, p.y)).map(|h| h.action)
        });
        let session = &mut client.connection.as_mut().unwrap().session;
        if let Some(Action::AuctionPage(click)) = hit {
            session.auction_page_click(click);
        }
        if keys.just_pressed(KeyCode::Escape) {
            session.auction_page.escape();
        }
        let now = session.clock;
        for event in wheel.read() {
            session.auction_page.wheel(event.y);
        }
        for event in chars.read().filter(|event| event.state.is_pressed()) {
            match &event.logical_key {
                _ if event.key_code == KeyCode::Backspace => session.auction_page.erase(now),
                Key::Character(text) => session.auction_page.type_text(text, now),
                Key::Space => session.auction_page.type_text(" ", now),
                _ => {}
            }
        }
        client.dirty = true;
        return;
    }
    if client.message.is_none() && client.connection.as_ref().is_some_and(|c| c.session.guide.is_open()) {
        if !window.focused {
            wheel.clear();
            chars.clear();
            return;
        }
        let hit = window.cursor_position().filter(|_| mouse.just_pressed(MouseButton::Left)).and_then(|p| {
            client.dialog_pointer_blocked = true;
            frame.canvas.hits.iter().rev().find(|h| h.rect.contains(p.x, p.y)).map(|h| h.action)
        });
        if let Some(action @ Action::Guide(_)) = hit {
            client.action(action, now);
        }
        let session = &mut client.connection.as_mut().unwrap().session;
        if keys.just_pressed(KeyCode::Escape) {
            let todo = session.guide.escape();
            session.guide_do(todo);
        }
        for event in wheel.read() {
            session.guide.wheel(event.y);
        }
        chars.clear();
        client.dirty = true;
        return;
    }
    if client.connection.as_ref().is_some_and(|c| c.session.storage.is_open()) {
        if !window.focused {
            wheel.clear();
            chars.clear();
            return;
        }
        let hit = window.cursor_position().filter(|_| mouse.just_pressed(MouseButton::Left)).and_then(|p| {
            client.dialog_pointer_blocked = true;
            frame.canvas.hits.iter().rev().find(|h| h.rect.contains(p.x, p.y)).map(|h| h.action)
        });
        let session = &mut client.connection.as_mut().unwrap().session;
        if let Some(Action::Storage(click)) = hit {
            session.storage_event(|storage, owner| storage.click(click, owner));
        }
        if keys.just_pressed(KeyCode::Escape) {
            session.storage_event(|storage, owner| storage.escape(owner));
        }
        for event in wheel.read() {
            session.storage.wheel(event.y);
        }
        for event in chars.read().filter(|event| event.state.is_pressed()) {
            session.storage_event(|storage, owner| {
                match &event.logical_key {
                    _ if event.key_code == KeyCode::Backspace => storage.erase(owner),
                    Key::Character(text) => storage.type_text(text, owner),
                    _ => {}
                }
                Vec::new()
            });
        }
        client.dirty = true;
        return;
    }
    if client.connection.as_ref().is_some_and(|c| c.session.auction.is_some()) {
        use crate::{auction::Window, auction_view::Click};
        for event in wheel.read() {
            client.connection.as_mut().unwrap().session.auction_scroll.wheel(event.y, 1.);
        }
        if !window.focused {
            chars.clear();
            return;
        }
        let click = window.cursor_position().filter(|_| mouse.just_pressed(MouseButton::Left)).map(|p| {
            client.dialog_pointer_blocked = true;
            let hit = frame.canvas.hits.iter().rev().find(|hit| hit.rect.contains(p.x, p.y));
            match hit.map(|hit| hit.action) {
                Some(Action::Auction(click)) => click,
                _ => Click::Nothing,
            }
        });
        let click = if keys.just_pressed(KeyCode::Escape) { Some(Click::Close) } else { click };
        let typing = click.map_or(client.auction_typing, |click| click == Click::Price);
        client.auction_typing = typing;
        let session = &mut client.connection.as_mut().unwrap().session;
        if let Some(click) = click {
            session.auction_click(click);
        }
        for event in chars.read().filter(|event| typing && event.state.is_pressed()) {
            let Some(Window::Setup(setup)) = &mut session.auction else { break };
            match &event.logical_key {
                _ if event.key_code == KeyCode::Backspace => setup.erase_price(),
                Key::Character(text) => text.chars().for_each(|c| setup.type_price(c)),
                _ => {}
            }
        }
        // The countdown, the caret and the spinner move.
        client.dirty = true;
        return;
    }
    if client
        .connection
        .as_ref()
        .is_some_and(|c| c.session.dialog.is_some())
    {
        if !window.focused {
            chars.clear();
            wheel.clear();
            return;
        }
        let point = window.cursor_position();
        let hover = point
            .and_then(|p| {
                frame
                    .canvas
                    .hits
                    .iter()
                    .rev()
                    .find(|h| h.rect.contains(p.x, p.y))
            })
            .map(|h| h.action);
        if mouse.just_pressed(MouseButton::Left) {
            client.dialog_pointer_blocked = true;
            if let Some(index) = client.dialog_view.picking {
                if hover == Some(Action::DialogCancel) {
                    client.dialog_view.picking = None;
                } else if let (Some(p), Some(c)) = (point, client.connection.as_ref())
                    && let (Some(world), Some(items)) = (&c.session.world, &c.session.items)
                {
                    let camera = crate::world_view::WorldRenderer::camera_with_hud(
                        world,
                        items,
                        &c.session.avatars,
                        [window.width(), window.height()],
                        &client.hud,
                    );
                    let pos = [
                        p.x / camera.zoom + camera.origin[0],
                        p.y / camera.zoom + camera.origin[1],
                    ];
                    if let Some(id) = c.session.remote_at(pos)
                        && let Some(input) = client
                            .connection
                            .as_mut()
                            .and_then(|c| c.session.dialog.as_mut())
                            .and_then(|d| d.inputs.get_mut(index))
                    {
                        input.value = id.to_string();
                        client.dialog_view.picking = None;
                    }
                }
                client.dirty = true;
                return;
            }
            // A press on the page may become a scroll, so its buttons wait for the release.
            let page = client.shop().is_some_and(|shop| !shop.popup_open());
            if let Some(p) = point.filter(|_| page) {
                client.shop_drag.press(p.y);
            }
            if let Some(action) = hover.filter(|a| {
                matches!(
                    a,
                    Action::DialogInput(_)
                        | Action::DialogCheckbox(_)
                        | Action::DialogButton(_)
                        | Action::StoreTab(_)
                        | Action::StoreBuy
                        | Action::StoreClosePopup
                        | Action::DialogSubmit
                        | Action::DialogCancel
                )
            }) {
                client.action(action, now);
            } else {
                client.dialog_view.focus = None;
            }
        }
        if client.shop_drag.held() {
            if let Some(p) = point {
                client.shop_drag.moved(p.y);
            }
            if !mouse.pressed(MouseButton::Left)
                && client.shop_drag.release()
                && let Some(action @ (Action::StoreItem(_) | Action::StoreExtra(_))) = hover
            {
                client.action(action, now);
            }
        }
        if client.dialog_view.picking.is_some() {
            if keys.just_pressed(KeyCode::Escape) {
                client.dialog_view.picking = None;
                client.dirty = true;
            }
            chars.clear();
            wheel.clear();
            return;
        }
        if keys.just_pressed(KeyCode::Escape) {
            client.action(Action::DialogCancel, now);
        }
        for event in wheel.read() {
            if client.shop().is_some() {
                client.shop_drag.wheel(event.y);
                continue;
            }
            let limit = client
                .connection
                .as_ref()
                .and_then(|c| c.session.dialog.as_ref())
                .map(|dialog| crate::dialog_view::scroll_limit(dialog, &client.resources))
                .unwrap_or(0.);
            client.dialog_view.scroll =
                (client.dialog_view.scroll - event.y * 40.).clamp(0., limit);
        }
        let mut ctrl = keys.pressed(KeyCode::ControlLeft) || keys.pressed(KeyCode::ControlRight);
        for event in chars.read() {
            // A complete injected/native chord can arrive within one frame.
            // Follow modifier events in order; ButtonInput may already show the
            // released state by the time Character('a') is handled.
            if matches!(event.key_code, KeyCode::ControlLeft | KeyCode::ControlRight) {
                ctrl = event.state.is_pressed();
                continue;
            }
            if !event.state.is_pressed() {
                continue;
            }
            let Some(index) = client.dialog_view.focus else {
                continue;
            };
            if ctrl && event.key_code == KeyCode::KeyA {
                client.dialog_view.selected = true;
                continue;
            }
            if event.key_code == KeyCode::Enter {
                client.dialog_view.focus = None;
                continue;
            }
            let selected = client.dialog_view.selected;
            if let Some(input) = client
                .connection
                .as_mut()
                .and_then(|c| c.session.dialog.as_mut())
                .and_then(|d| d.inputs.get_mut(index))
            {
                match &event.logical_key {
                    Key::Backspace | Key::Delete => {
                        if selected {
                            input.value.clear();
                        } else {
                            input.value.pop();
                        }
                    }
                    Key::Character(text) if !ctrl => {
                        if selected {
                            input.value.clear();
                        }
                        input.append(text);
                    }
                    _ => continue,
                }
                client.dialog_view.selected = false;
            }
        }
        client.dirty = true;
        return;
    }
    let zoom_memory =
        crate::access_zoom::ZoomMemory { remember: client.toggles[2], saved: client.zoom_save };
    if let Some(c) = &mut client.connection {
        c.session.camera_viewport(window.width(), false);
        c.session.zoom_memory = zoom_memory;
    }
    client.hud.advance_selection(now);
    if window.focused
        && client.page == Page::World
        && !client.hud.chat_open
        && !client.hud.menu_open
        && keys.just_pressed(KeyCode::Tab)
        && client.connection.as_ref().is_some_and(|c| !c.session.trading())
        && let Some(id) = crate::inventory::toggle_fist_or_wrench(&mut client.hud.quick)
    {
        // InventoryComponent::OnInput (5.43 140bd87a0, 5.63 140b87840) on TAB_CLICKED:
        // PlayerItems::ToggleFistOrWrench (5.63 140688a30) swaps quick slot 0 between the fist
        // and the wrench (9638 in a dungeon world, which no server here opens; 9638 goes back
        // to the fist; any other item stays), then SetActiveItem picks whatever slot 0 holds.
        client.hud.selection_source = None;
        client.action(Action::SelectItem(id), now);
        client.dirty = true;
    }
    if client.mods_wheel {
        wheel.clear();
    }
    if client.page == Page::World {
        for event in wheel.read() {
            if event.y == 0. {
                continue;
            }
            if interactive && pointer.is_some_and(|[x, y]| x < 1401. && y < client.hud.console_bottom()) {
                client.hud.scroll_history(rows, if event.y > 0. { 1 } else { -1 });
                client.dirty = true;
                continue;
            }
            if client.hud.inventory_open
                && !client.hud.menu_open
                && window
                    .cursor_position()
                    .is_some_and(|p| p.y * 1152. / window.height() >= client.hud.inventory_y + 186.)
            {
                client.action(
                    Action::InventoryPage(if event.y < 0. { 1 } else { -1 }),
                    now,
                );
                client.dirty = true;
                continue;
            }
            if let Some(connection) = &mut client.connection {
                connection.session.camera_viewport(window.width(), true);
                connection
                    .session
                    .avatars
                    .zoom_by(event.y.signum() * 0.1);
                let zoom = connection.session.avatars.zoom;
                client.zoom_save = zoom;
                client.dirty = true;
            }
        }
    }
    let point = window.cursor_position();
    let hover_hit = point.and_then(|p| {
        frame
            .canvas
            .hits
            .iter()
            .rev()
            .find(|hit| hit.contains(p.x, p.y))
    });
    let hover = hover_hit.map(|hit| hit.action);
    if client.hover != hover {
        client.hover = hover;
        client.dirty = true;
    }
    if client.target_open {
        if keys.just_pressed(KeyCode::Escape) {
            client.target_open = false;
            client.dirty = true;
        } else if mouse.just_pressed(MouseButton::Left) {
            match hover {
                Some(Action::SelectTarget(live)) => client.select_target(live),
                _ => client.target_open = false,
            }
            client.dirty = true;
        }
        return;
    }
    if keys.just_pressed(KeyCode::Escape) {
        if client.page == Page::Online
            && (client.auth.state.is_busy()
                || matches!(
                    client.auth.state,
                    crate::network::auth::AuthState::AwaitingGameServer { .. }
                ))
        {
            client.action(Action::AuthCancel, now);
            client.message = None;
            client.dirty = true;
            return;
        }
        if client.world_options {
            client.world_options = false;
            client.page = Page::World;
            client.focused = None;
            client.scroll = 0.;
            client.dirty = true;
        } else if client.page == Page::World && client.connection.is_some() {
            if client.message.is_some() {
                client.message = None;
            } else if client.hud.chat_open {
                client.hud.chat_open = false;
            } else {
                client.hud.menu_open = !client.hud.menu_open;
            }
            client.dirty = true;
        } else {
            client.connection = None;
            if client.message.is_some() {
                client.message = None;
                client.pending_link = None;
                client.dirty = true;
                if matches!(client.page, Page::World | Page::WorldSelect) {
                    client.navigate(Page::Online, now);
                }
            } else if client.page == Page::Title {
                // StartScreen quit_button has actionkey="back": Escape opens ExitPopup.
                client.action(Action::QuitPrompt, now);
            } else {
                let page = if matches!(client.page, Page::Personal | Page::Privacy) {
                    Page::Options
                } else if matches!(client.page, Page::World | Page::WorldSelect) {
                    Page::Online
                } else {
                    Page::Title
                };
                client.navigate(page, now);
            }
        }
    }
    let scroll_max = match client.page {
        Page::Options => crate::render::OPTIONS_SCROLL,
        Page::About => 2100.,
        Page::Personal => 650.,
        Page::Privacy => 400.,
        _ => 0.,
    };
    if scroll_max > 0. {
        for ev in wheel.read() {
            client.scroll = (client.scroll - ev.y * 40.).clamp(0., scroll_max);
            client.dirty = true;
        }
    } else {
        wheel.clear();
    }
    if mouse.just_pressed(MouseButton::Left) {
        client.hud.selection_source = hover_hit
            .filter(|hit| matches!(hit.action, Action::SelectItem(_) | Action::TradePartnerBox(_)))
            .map(|hit| {
                (
                    [
                        (hit.rect.x + hit.rect.w * 0.5) * 1536. / window.width(),
                        // Native GUIItem stores the icon's top, inset4px in its40px frame.
                        (hit.rect.y + hit.rect.h * 0.1) * 1152. / window.height(),
                    ],
                    hit.rect.y * 1152. / window.height() < client.hud.inventory_top() + 186.,
                )
            });
        let mut clicks = true;
        if let Some(hit) = hover_hit
            && let Action::RemoveOffer(item) | Action::TradePartnerBox(item) = hit.action
            && let Some((mine, slot)) = crate::trade_motion::box_of(hit.rect, [window.width(), window.height()])
            && let Some(connection) = &mut client.connection
        {
            clicks = crate::trade_motion::box_clicks(mine, item);
            let clock = connection.session.clock;
            connection.session.trade_bobs.press(mine, slot, clock);
        }
        client.dragging = hover.filter(|action| matches!(action, Action::Slider(_)));
        if let Some(action) = hover {
            if matches!(action, Action::WrenchPlayer(_)) {
                // Consume the gesture even if the pointer subsequently leaves
                // the icon before release or the dialog reply arrives late.
                client.dialog_pointer_blocked = true;
            }
            if client.page == Page::World
                && client.message.is_none()
                && !client.hud.menu_open
                && window.focused
                && matches!(action, Action::ToggleInventory | Action::ToggleConsole)
            {
                if let Some(p) = point {
                    client.hud.begin_panel_drag(
                        action,
                        [p.x * 1536. / window.width(), p.y * 1152. / window.height()],
                        now,
                    );
                }
            } else if client.action(action, now) {
                exit.write(AppExit::Success);
            }
            if clicks && !client.no_audio {
                commands.spawn((
                    AudioPlayer::new(server.load("audio/click.wav")),
                    PlaybackSettings {
                        volume: Volume::Linear(client.settings.sfx_volume),
                        ..PlaybackSettings::DESPAWN
                    },
                ));
            }
        } else {
            client.focused = None;
            client.dirty = true;
        }
    }
    if !window.focused
        || client.page != Page::World
        || client.message.is_some()
        || client.hud.menu_open
    {
        client.hud.panel_drag = None;
    } else if client.hud.panel_drag.is_some() {
        if let Some(p) = point {
            client
                .hud
                .move_panel_drag([p.x * 1536. / window.width(), p.y * 1152. / window.height()]);
        }
        if mouse.just_released(MouseButton::Left) {
            client.hud.end_panel_drag(now);
        } else if !mouse.pressed(MouseButton::Left) {
            client.hud.panel_drag = None;
        }
        client.dirty = true;
    }
    if client.page == Page::World
        && client.message.is_none()
        && !client.hud.menu_open
        && !client.hud.chat_open
        && window.focused
    {
        if !client.dialog_pointer_blocked
            && (mouse.pressed(MouseButton::Left) || mouse.just_pressed(MouseButton::Right))
            && hover.is_none()
            && client.hud.panel_drag.is_none()
        {
            let hud = client.hud.clone();
            if let (Some(p), Some(connection)) = (point, &mut client.connection) {
                if let (Some(world), Some(items)) =
                    (&connection.session.world, &connection.session.items)
                {
                    if crate::world_view::WorldRenderer::target_with_hud(
                        world,
                        items,
                        &connection.session.avatars,
                        [window.width(), window.height()],
                        [p.x, p.y],
                        &hud,
                    )
                    .is_some()
                    {
                        let camera = crate::world_view::WorldRenderer::camera_with_hud(
                            world,
                            items,
                            &connection.session.avatars,
                            [window.width(), window.height()],
                            &hud,
                        );
                        let position = [
                            p.x / camera.zoom + camera.origin[0],
                            p.y / camera.zoom + camera.origin[1],
                        ];
                        let result = if mouse.just_pressed(MouseButton::Right) {
                            connection
                                .session
                                .activate_tile(position.map(|v| (v / 32.).floor() as i32))
                        } else {
                            connection.session.primary_pointer(
                                position,
                                mouse.just_pressed(MouseButton::Left),
                            )
                        };
                        if let Err(error) = result {
                            connection.session.interaction_hint = error;
                        }
                    }
                }
            }
        }
    }
    if mouse.pressed(MouseButton::Left) {
        if let (Some(Action::Slider(i)), Some(p)) = (client.dragging, point) {
            let value = ((p.x - window.width() * (16. + 43. * 0.25) / 1024.)
                / (window.width() * (768. - 43. * 0.5) / 1024.))
                .clamp(0., 1.);
            match i {
                0 => client.settings.sfx_volume = value,
                1 => client.settings.music_volume = value,
                2 => client.settings.graphic_detail = value,
                3 => client.settings.start_volume = value,
                4 => client.settings.bubble_opacity = value,
                5 => {
                    client.settings.player_age =
                        (value * crate::prelogin::MAX_AGE as f32).round() as i32
                }
                _ => {}
            }
            client.dirty = true;
        }
    }
    if mouse.just_released(MouseButton::Left) {
        client.dragging = None;
        // 5.43 LevelTouchComponent::OnTouchEnd 140bdf230 ends a Rayman's Fist charge on any release.
        if client.page == Page::World
            && let Some(connection) = &mut client.connection
            && let Err(error) = connection.session.pointer_released()
        {
            connection.session.interaction_hint = error;
        }
    }
    if keys.just_pressed(KeyCode::Tab) && client.page == Page::Online
        && !(client.live && (client.auth.state.is_busy() || client.auth.state.is_authenticated()))
    {
        let modern_account = client.connection_options.profile.modern()
            && client.auth_account_mode
            && !client.auth.state.is_authenticated()
            && !client.auth.state.is_busy();
        let legacy_account =
            !client.connection_options.profile.modern() && client.settings.use_grow_id;
        let fields: &[usize] = if client.live {
            &[1, 2]
        } else if modern_account {
            &[6, 1, 2, 7]
        } else if legacy_account {
            &[0, 6, 1, 2]
        } else {
            &[0, 6]
        };
        let next = client
            .focused
            .and_then(|field| fields.iter().position(|&i| i == field))
            .map_or(0, |index| (index + 1) % fields.len());
        client.focused = Some(fields[next]);
        client.selected = true;
        client.dirty = true;
    }
    if keys.just_pressed(KeyCode::Enter)
        && client.page == Page::WorldSelect
        && client.message.is_none()
    {
        client.action(Action::EnterWorld, now);
    }
    if client.page == Page::World
        && window.focused
        && client.message.is_none()
        && !client.hud.menu_open
    {
        // Consume logical events in order, so a draft preceding Enter is sent intact.
        for event in chars.read() {
            if !event.state.is_pressed() {
                continue;
            }
            if event.key_code == KeyCode::Escape {
                continue;
            }
            if event.key_code == KeyCode::Enter {
                if event.repeat {
                    continue;
                }
                if client.hud.chat_open {
                    client.action(Action::SendChat, now);
                } else {
                    client.action(Action::WorldChat, now);
                }
            } else if client.hud.chat_open {
                let ctrl =
                    keys.pressed(KeyCode::ControlLeft) || keys.pressed(KeyCode::ControlRight);
                edit_chat_text(&mut client.hud.chat_text, event, ctrl);
            } else if matches!(&event.logical_key, Key::Character(text) if text == "/") {
                client.action(Action::WorldChat, now);
                client.hud.chat_text.push('/');
            }
            client.dirty = true;
        }
    }
    if let Some(i) = client.focused.filter(|_| client.message.is_none()) {
        if (keys.pressed(KeyCode::ControlLeft) || keys.pressed(KeyCode::ControlRight))
            && keys.just_pressed(KeyCode::KeyA)
        {
            client.selected = true;
            client.dirty = true;
        }
        for ev in chars.read() {
            if !ev.state.is_pressed() {
                continue;
            }
            let ctrl = keys.pressed(KeyCode::ControlLeft) || keys.pressed(KeyCode::ControlRight);
            let selected = client.selected;
            let modern_account =
                client.connection_options.profile.modern() && client.auth_account_mode;
            let value = match i {
                0 => &mut client.settings.name,
                1 if modern_account => &mut client.auth_username,
                2 if modern_account => &mut client.auth_password,
                7 if modern_account => &mut client.auth_server,
                1 => &mut client.settings.grow_id,
                2 => &mut client.settings.password,
                3 => &mut client.secondary.personal_password,
                5 => &mut client.selector.name,
                6 => &mut client.server_address,
                _ => &mut client.secondary.confirmation,
            };
            if matches!(ev.logical_key, Key::Backspace | Key::Delete) {
                if selected {
                    value.clear();
                } else {
                    value.pop();
                }
                if i < 3 && !modern_account {
                    client.edited_fields[i] = true;
                }
                client.selected = false;
                client.dirty = true;
            } else if let Key::Character(text) = &ev.logical_key {
                if !ctrl {
                    let max = if i == 7 {
                        160
                    } else if i == 6 {
                        64
                    } else if i == 5 {
                        32
                    } else if i == 0 {
                        10
                    } else if modern_account && i == 1 {
                        64
                    } else if modern_account && i == 2 {
                        128
                    } else {
                        18
                    };
                    if selected {
                        value.clear();
                    }
                    for c in text.chars() {
                        let accepted = if i == 7 {
                            c.is_ascii_alphanumeric() || ":/[]-._~%?&=".contains(c)
                        } else if modern_account && i == 1 {
                            c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.')
                        } else if modern_account && i == 2 {
                            c.is_ascii() && !c.is_ascii_control() && c != '|'
                        } else {
                            c.is_ascii()
                                && !c.is_ascii_control()
                                && ((i >= 2 && i != 5)
                                    || (i == 5 && c != '|')
                                    || c.is_ascii_alphanumeric())
                        };
                        if value.chars().count() < max && accepted {
                            value.push(c);
                        }
                    }
                    if i < 3 && !modern_account {
                        client.edited_fields[i] = true;
                    }
                    client.selected = false;
                    client.dirty = true;
                }
            }
            if i == 5 {
                client.selector.name = client
                    .selector
                    .name
                    .trim_matches([' ', '\t', '\r', '\n'])
                    .to_owned();
                client.world_edit_time = now;
                client.validated_name.clear();
                client.selector.create = false;
                client.selector.hint = if client.selector.name.is_empty() {
                    "Enter a unique name to create a new world!".into()
                } else if client.selector.name.eq_ignore_ascii_case("START") {
                    "Enter a world name to join friends or create your own!".into()
                } else {
                    "Checking.....".into()
                };
            }
        }
    } else {
        chars.clear();
    }
}
fn draw(
    time: Res<Time>,
    window: Single<&Window, With<PrimaryWindow>>,
    mut client: ResMut<Client>,
    mut frame: ResMut<Frame>,
    mut images: ResMut<Assets<Image>>,
    mut sprite: Single<&mut Sprite, With<Screen>>,
    #[cfg(feature = "mod-menu")] mut mods: ResMut<crate::mod_menu::ModMenu>,
) {
    let now = time.elapsed_secs();
    let w = window.width().round().clamp(1., 3840.) as u32;
    let h = window.height().round().clamp(1., 2160.) as u32;
    let resized = w != frame.canvas.width || h != frame.canvas.height;
    let animated = client.page == Page::Title || client.focused.is_some();
    if !resized && !client.dirty && (!animated || now - frame.last_time < 1. / 30.) {
        return;
    }
    if resized {
        frame.canvas = Canvas::new(w, h);
    } else {
        frame.canvas.hits.clear();
        frame.canvas.clip = None;
    }
    if let Some(screen) = &client.login_screen {
        screen.draw(&mut frame.canvas, &client.resources);
    } else {
        render::compose(
            &mut frame.canvas,
            &client.resources,
            &client.view(now),
            &client.secondary,
        );
    }
    if client.page == Page::World {
        let detail = client.settings.graphic_detail;
        let dt = (now - frame.last_time).clamp(0., 0.1);
        client.hud.gems = client.connection.as_ref().map_or(0, |c| c.session.gem_counter.shown());
        client.hud.slow = client.connection.as_ref().is_some_and(|c| c.session.replies.icon_visible(c.clock()));
        let mode = client.connection.as_ref().map(|c| c.session.screen_mode).unwrap_or_default();
        if mode != client.hud.mode {
            client.hud.mode = mode;
            if mode.resets_panels() {
                client.hud.chat_open = false;
                client.hud.inventory_y = crate::world_hud::Hud::default().inventory_y;
            }
        }
        client.hud.level = client.connection.as_ref().and_then(|c| c.session.stats.level);
        client.hud.has_grow_id = client
            .connection
            .as_ref()
            .is_some_and(|c| c.session.has_grow_id);
        client.hud.authenticated = client.auth_account_mode && client.auth.state.is_authenticated();
        // Split the resource borrow so weather can step beside the session.
        let client = &mut *client;
        if let Some(connection) = &mut client.connection {
            if let (Some(world), Some(items)) =
                (&connection.session.world, &connection.session.items)
            {
                #[cfg(feature = "mod-menu")]
                let shown = mods.view_world(world);
                #[cfg(feature = "mod-menu")]
                let world = &*shown;
                let size = [frame.canvas.width as f32, frame.canvas.height as f32];
                let camera = crate::world_view::WorldRenderer::camera_with_hud(
                    world,
                    items,
                    &connection.session.avatars,
                    size,
                    &client.hud,
                );
                client.world_renderer.advance_sky(dt, detail, world, &camera, size);
                client.world_renderer.fish.advance(dt, world, items);
                let avatars = &connection.session.avatars;
                client.world_renderer.advance_captions(world, items, avatars);
                client.world_renderer.darkness.advance(&crate::darkness::Input {
                    dt,
                    detail,
                    ms: avatars.visual_time.as_millis() as u64,
                    world,
                    db: items,
                    player: avatars.local(),
                    inventory: &connection.session.inventory,
                    camera,
                    size,
                });
                let scents = client.world_renderer.machines.advance(&crate::tile_machines::Input {
                    dt,
                    ms: avatars.visual_time.as_millis() as u32,
                    world,
                    db: items,
                    darkness: &client.world_renderer.darkness,
                    camera,
                    size,
                });
                for at in scents {
                    let particle = crate::tile_machines::INCENSE_PARTICLE;
                    connection.session.avatars.effects.native.add(particle, at, Default::default());
                }
                let deaths = std::mem::take(&mut connection.session.avatars.effects.deadly_tiles);
                let avatars = &connection.session.avatars;
                let ms = avatars.visual_time.as_millis() as u32;
                for (kind, at, add) in client.world_renderer.extras.advance(dt, ms, world, avatars, &deaths) {
                    connection.session.avatars.effects.native.add(kind, at, add);
                }
                for at in client.world_renderer.fish.take_level_ups() {
                    connection.session.avatars.effects.native.add(0x2e, at, Default::default());
                }
                let media = &client.media_config;
                let titles = connection.session.avatars.titles.files();
                let fixed = std::iter::once(crate::server_messages::ARROW).chain(crate::auction_page::ART);
                for name in fixed.chain(titles.iter().map(String::as_str)) {
                    client.resources.load_art(name, &media.assets, &media.cache);
                }
                let size = [frame.canvas.width, frame.canvas.height];
                client.console.resize(&client.resources, &client.selector.log, size);
                let camera = client.world_renderer.draw_with_hud(
                    &mut frame.canvas,
                    &client.resources,
                    world,
                    items,
                    &connection.session.avatars,
                    &connection.session.inventory,
                    &client.hud,
                    &client.console.rows,
                );
                #[cfg(feature = "mod-menu")]
                mods.draw_world(&mut frame.canvas, &client.resources, connection, camera);
                // Tile texts join the front of the list, so bubbles draw over them.
                let opacity = client.settings.bubble_opacity;
                for ([x, y], bubble) in connection.session.visible_tile_texts() {
                    let anchor = camera.project([x as f32 * 32. + 16., y as f32 * 32.]);
                    frame.canvas.talk_bubble(&client.resources, anchor, &bubble, opacity);
                }
                for (actor, bubble) in connection.session.visible_bubbles() {
                    if let Some(player) = connection.session.avatars.actors.get(&actor) {
                        let anchor = camera.project([
                            player.position[0] + player.size[0] / 2.,
                            player.position[1],
                        ]);
                        frame
                            .canvas
                            .talk_bubble(&client.resources, anchor, &bubble, opacity);
                    }
                }
                connection.session.draw_door_message(&mut frame.canvas, &client.resources);
                let trade = connection.session.trading() || connection.session.trade_closing();
                if trade && !client.hud.menu_open {
                    connection.session.draw_trade(
                        &mut frame.canvas,
                        &client.resources,
                        &client.hud,
                        &client.world_renderer,
                    );
                }
                if !connection.session.interaction_hint.is_empty()
                    && !(connection.session.trading()
                        && connection.session.trade_banner().is_some())
                {
                    frame.canvas.label(
                        &client.resources,
                        &connection.session.interaction_hint,
                        16.,
                        62.,
                        16.,
                        render::WHITE,
                        true,
                    );
                }
            }
        }
    }
    let client = &mut *client;
    if client.login_screen.is_none()
        && let Some(connection) = &mut client.connection
        && let Some(items) = &connection.session.items
    {
        let unix = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
        let scene = crate::auction_page::Scene {
            items,
            world: connection.session.world.as_ref(),
            unix: unix.map_or(0, |time| time.as_secs() as i64),
            time: now,
            device: 1.,
        };
        let renderer = &client.world_renderer;
        let mut icon = |c: &mut render::Canvas, id, rect| renderer.draw_item(c, items, id, rect);
        let page = &mut connection.session.auction_page;
        let canvas = &mut frame.canvas;
        let clicks = if page.open() {
            canvas.hits.clear();
            page.draw_window(canvas, &client.resources, &scene, &mut icon)
        } else if scene.world.is_some() && !client.hud.menu_open && !client.hud.chat_open
            && client.hud.mode.shows(crate::daily_reward::Part::EventButtons)
        {
            page.draw_buttons(canvas, &client.resources, &scene, &mut icon)
        } else {
            Vec::new()
        };
        canvas.hits.extend(
            clicks.into_iter().map(|(rect, click)| render::Hit { rect, action: Action::AuctionPage(click) }),
        );
        // The question about a website replaces the window until it is answered.
        if connection.session.guide.is_open() && client.message.is_none() {
            for name in connection.session.guide.art() {
                client.resources.load_art(&name, &client.media_config.assets, &client.media_config.cache);
            }
            canvas.hits.clear();
            let clicks = connection.session.guide.draw(canvas, &client.resources, now);
            canvas
                .hits
                .extend(clicks.into_iter().map(|(rect, click)| render::Hit { rect, action: Action::Guide(click) }));
        }
        if connection.session.storage.is_open() {
            let locks = crate::world_lock_storage::backpack_locks(&connection.session.inventory, items);
            canvas.hits.clear();
            let clicks = connection.session.storage.draw(canvas, &client.resources, &scene, locks, &mut icon);
            canvas
                .hits
                .extend(clicks.into_iter().map(|(rect, click)| render::Hit { rect, action: Action::Storage(click) }));
        }
    }
    if client.login_screen.is_none() && let Some(connection) = &mut client.connection {
        if connection.session.picking_item() {
            frame.canvas.label(
                &client.resources, "Select an item from your inventory  -  Esc to go back",
                16., 92., 20., render::WHITE, true,
            );
        } else if let (Some(auction), Some(items)) = (&connection.session.auction, &connection.session.items) {
            let unix = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
            let scene = crate::auction_view::Scene {
                items,
                config: crate::auction::Config::get(),
                texts: crate::auction::Texts::get(),
                unix: unix.map_or(0, |time| time.as_secs() as i64),
                time: now,
                typing: client.auction_typing,
            };
            let canvas = &mut frame.canvas;
            canvas.hits.clear();
            let clicks = crate::auction_view::draw(canvas, &client.resources, auction, &scene, 1., &mut connection.session.auction_scroll, |c, id, rect| {
                client.world_renderer.draw_item(c, items, id, rect);
            });
            canvas.hits.extend(
                clicks.into_iter().map(|(rect, click)| render::Hit { rect, action: Action::Auction(click) }),
            );
        } else if let Some(shop) =
            connection.session.dialog.as_ref().and_then(|d| d.shop.as_ref())
        {
            let purse = connection.session.purse();
            let canvas = &mut frame.canvas;
            let view = client.shop_motion.view();
            let scroll = client.dialog_view.scroll;
            let icons = crate::store::draw(canvas, &client.resources, shop, purse, scroll, &view);
            if let Some(items) = &connection.session.items {
                for icon in icons.iter().filter(|_| !shop.popup_open()) {
                    canvas.clip = Some(icon.clip);
                    let kind = items.records.get(usize::from(icon.id)).map(|item| item.action);
                    let rect = icon.border.map_or(icon.rect, |border| {
                        crate::store_details::draw_box(canvas, &client.resources, border, kind, icon.rect)
                    });
                    client.world_renderer.draw_item(canvas, items, icon.id, rect);
                }
                canvas.clip = None;
            }
            if let Some((ghost, popup)) = client.shop_motion.popup_closing() {
                // What is fading out can no longer be clicked.
                let hits = std::mem::take(&mut canvas.hits);
                crate::store::draw_popup(canvas, &client.resources, &ghost.store, ghost.purse, popup);
                canvas.hits = hits;
            }
        } else if let Some(dialog) = &connection.session.dialog {
            crate::dialog_view::draw(
                &mut frame.canvas,
                &client.resources,
                dialog,
                &client.dialog_view,
                now,
                |canvas, id, rect| {
                    if let Some(items) = &connection.session.items {
                        client.world_renderer.draw_item(canvas, items, id, rect);
                    }
                },
            );
        } else if let Some((ghost, view)) = client.shop_motion.closing() {
            let canvas = &mut frame.canvas;
            let hits = std::mem::take(&mut canvas.hits);
            crate::store::draw(canvas, &client.resources, &ghost.store, ghost.purse, ghost.scroll, &view);
            canvas.hits = hits;
        }
    }
    if client.connection.as_ref().is_some_and(|c| c.session.login_prompts.open()) {
        let client = &mut *client;
        for name in crate::login_prompts::ART {
            client.resources.load_art(name, &client.media_config.assets, &client.media_config.cache);
        }
        if let Some(connection) = &mut client.connection {
            frame.canvas.hits.clear();
            connection.session.login_prompts.draw(&mut frame.canvas, &client.resources, now);
        }
    }
    if client.page == Page::World {
        render::message_overlay(&mut frame.canvas, &client.resources, &client.view(now));
    }
    #[cfg(feature = "mod-menu")]
    mods.draw_panel(
        &mut frame.canvas,
        &client.resources,
        client.connection.as_ref(),
        client.page == Page::World && client.login_screen.is_none(),
    );
    if let Some(image) = images.get_mut(&frame.image) {
        if resized {
            *image = Image::new(
                Extent3d {
                    width: w,
                    height: h,
                    depth_or_array_layers: 1,
                },
                TextureDimension::D2,
                frame.canvas.pixels.clone(),
                TextureFormat::Rgba8UnormSrgb,
                RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
            );
            image.sampler = ImageSampler::linear();
        } else {
            frame.canvas.copy_pixels_to(&mut image.data);
        }
    }
    sprite.custom_size = Some(Vec2::new(window.width(), window.height()));
    frame.last_time = now;
    // Request the final settled frame even when the world is idle.
    client.dirty = client.dialog_view.entry_offset(now) > 0.;
}
/// Stores changed settings shortly after the edit, because iOS can end the app
/// without notice. `--write-save` still exports on exit.
fn persist(
    mut exit: MessageReader<AppExit>,
    mut client: ResMut<Client>,
    time: Res<Time<Real>>,
    mut next: Local<f32>,
    #[cfg(feature = "mod-menu")] mods: Res<crate::mod_menu::ModMenu>,
) {
    let exiting = exit.read().next().is_some();
    #[cfg(feature = "mod-menu")]
    if exiting {
        mods.save();
    }
    if !exiting && time.elapsed_secs() < *next {
        return;
    }
    *next = time.elapsed_secs() + 0.5;
    if let Some(mut auto) = client.auto_save.take() {
        match client.collect(false) {
            Ok(save) => auto.tick(&save, exiting),
            Err(error) => eprintln!("{error}"),
        }
        client.auto_save = Some(auto);
    }
    if exiting && let Err(error) = client.export() {
        eprintln!("{error}");
    }
}
/// Rain, wind and the optional machine music follow the weather shown in the world.
/// The single music channel (5.43 `AudioManagerFMOD` music flag). Requests come
/// from `sound::play_music` / `sound::stop_music` (server `action|play_music`)
/// and from the title flow below.
fn music_channel(
    mut commands: Commands,
    time: Res<Time<Real>>,
    mut client: ResMut<Client>,
    server: Res<AssetServer>,
    mut channel: Local<crate::sound::MusicChannel>,
    mut last_page: Local<Option<Page>>,
    mut playing: Local<Option<Entity>>,
    mut sinks: Query<&mut AudioSink, With<Music>>,
) {
    let now = time.elapsed_secs_f64();
    let mut changes = Vec::new();
    if *last_page != Some(client.page) {
        let previous = last_page.replace(client.page);
        let in_world = |page: Option<Page>| matches!(page, Some(Page::World));
        if client.page == Page::World {
            // Entering a world ends the title theme; world music comes from the server.
            if channel.current.as_deref().is_some_and(crate::sound::is_main_menu_music) {
                changes.extend(channel.request(crate::sound::MusicCommand::Stop, now));
            }
        } else if client.page == Page::Title || in_world(previous) {
            // StartScreenController::OnShow (5.63 140b39ac5) and, after a world,
            // OnlineGameController::OnDeactivate (5.43) request the theme, 200 ms late.
            changes.extend(channel.request(
                crate::sound::MusicCommand::Play {
                    file: crate::sound::THEME.into(),
                    delay_ms: crate::sound::THEME_DELAY_MS,
                },
                now,
            ));
        }
    }
    // Server `action|play_music`, queued by the session when due (server_calls.rs).
    if let Some(connection) = client.bypass_change_detection().connection.as_mut() {
        let clock = connection.clock();
        while let Some(event) = connection.session.server.take_music(clock) {
            match event {
                crate::network::server_calls::MusicEvent::Play { file, .. } => {
                    crate::sound::play_music(&file, 0)
                }
                crate::network::server_calls::MusicEvent::Stop => crate::sound::stop_music(),
            }
        }
    }
    for command in crate::sound::take_music_commands() {
        changes.extend(channel.request(command, now));
    }
    changes.extend(channel.update(now));
    for change in changes {
        if let Some(entity) = playing.take() {
            commands.entity(entity).despawn();
        }
        if let crate::sound::MusicChange::Start(path) = change
            && !client.no_audio
        {
            let volume = crate::sound::music_volume(
                &path,
                client.settings.music_volume,
                client.settings.start_volume,
            );
            *playing = Some(
                commands
                    .spawn((
                        AudioPlayer::new(server.load(path)),
                        PlaybackSettings { volume: Volume::Linear(volume), ..PlaybackSettings::LOOP },
                        Music,
                    ))
                    .id(),
            );
        }
    }
    if let (Some(path), Some(mut sink)) = (
        channel.current.as_deref(),
        playing.and_then(|entity| sinks.get_mut(entity).ok()),
    ) {
        sink.set_volume(Volume::Linear(crate::sound::music_volume(
            path,
            client.settings.music_volume,
            client.settings.start_volume,
        )));
    }
}
fn weather_ambience(
    mut commands: Commands,
    server: Res<AssetServer>,
    client: Res<Client>,
    mut playing: Local<Option<(&'static str, Entity)>>,
    mut sinks: Query<&mut AudioSink>,
) {
    let wanted = (!client.no_audio && client.page == Page::World)
        .then_some(())
        .and(client.connection.as_ref())
        .and_then(|c| c.session.world.as_ref())
        .and_then(|w| crate::weather::ambience(w, crate::world_view::active_weather(w)));
    let volume = Volume::Linear(client.settings.sfx_volume);
    if playing.map(|p| p.0) != wanted {
        if let Some((_, entity)) = playing.take() {
            commands.entity(entity).despawn();
        }
        *playing = wanted.map(|file| {
            let sound = AudioPlayer::new(server.load(file));
            let settings = PlaybackSettings { volume, ..PlaybackSettings::LOOP };
            (file, commands.spawn((sound, settings)).id())
        });
    } else if let Some(mut sink) = playing.and_then(|(_, entity)| sinks.get_mut(entity).ok()) {
        sink.set_volume(volume);
    }
}
fn smoke(
    mut commands: Commands,
    time: Res<Time>,
    mut client: ResMut<Client>,
    frame: Res<Frame>,
    window: Single<Entity, With<PrimaryWindow>>,
    mut keyboard: MessageWriter<KeyboardInput>,
    sinks: Query<&AudioSink, With<Music>>,
    mut exit: MessageWriter<AppExit>,
) {
    if !client.smoke {
        return;
    }
    let t = time.elapsed_secs();
    let step = client.smoke_step;
    if t < (step as f32 + 1.) * 1.5 {
        return;
    }
    if client.auth_dismiss_smoke {
        let start_attempt = |client: &mut Client, t: f32| {
            client.auth_account_mode = true;
            client.auth_username = "test1".into();
            client.auth_password = "testpass".into();
            client.settings.name.clear();
            client.action(Action::Toggle(99), t);
        };
        match step {
            0 => {
                client.navigate(Page::Online, t);
                start_attempt(&mut client, t);
            }
            1 => {
                if matches!(
                    client.auth.state,
                    crate::network::auth::AuthState::Authenticating { .. }
                ) {
                    keyboard.write(KeyboardInput {
                        key_code: KeyCode::Escape,
                        logical_key: Key::Escape,
                        state: bevy::input::ButtonState::Pressed,
                        text: None,
                        repeat: false,
                        window: *window,
                    });
                    return;
                }
                assert!(
                    matches!(client.auth.state, crate::network::auth::AuthState::Cancelled),
                    "Escape did not cancel authentication: {:?}",
                    client.auth.state
                );
                assert!(client.connection.is_none());
                println!("Bevy auth dismiss smoke: Escape cancelled authentication");
                start_attempt(&mut client, t);
            }
            2 => {
                if matches!(
                    client.auth.state,
                    crate::network::auth::AuthState::Authenticating { .. }
                ) {
                    client.action(Action::CloseMessage, t);
                    return;
                }
                assert!(
                    matches!(client.auth.state, crate::network::auth::AuthState::Cancelled),
                    "closing the progress message did not cancel authentication: {:?}",
                    client.auth.state
                );
                assert!(client.connection.is_none());
                println!(
                    "Bevy auth dismiss smoke: progress message close cancelled authentication"
                );
                start_attempt(&mut client, t);
            }
            3 => {
                if matches!(
                    client.auth.state,
                    crate::network::auth::AuthState::Authenticating { .. }
                        | crate::network::auth::AuthState::AwaitingGameServer { .. }
                ) {
                    client.action(Action::AuthCancel, t);
                    return;
                }
                assert!(
                    matches!(client.auth.state, crate::network::auth::AuthState::Cancelled),
                    "Cancel button did not cancel authentication: {:?}",
                    client.auth.state
                );
                assert!(client.connection.is_none());
                println!("Bevy auth dismiss smoke: Cancel action cancelled authentication");
                exit.write(AppExit::Success);
            }
            _ => {
                exit.write(AppExit::Success);
            }
        }
        client.smoke_step += 1;
        return;
    }
    if client.auth_confirm_smoke {
        match step {
            0 => {
                client.navigate(Page::Online, t);
                client.auth_account_mode = true;
                client.auth_username = "test1".into();
                client.auth_password = "testpass".into();
                client.settings.name.clear();
                client.auth_smoke_deadline = Some(t + 16.);
                client.action(Action::Toggle(99), t);
            }
            1..=11 => {
                if client
                    .auth_smoke_deadline
                    .is_some_and(|deadline| t >= deadline)
                {
                    panic!("auth confirm smoke timed out: {:?}", client.auth.state);
                }
                let rejected = matches!(
                    client.auth.state,
                    crate::network::auth::AuthState::Rejected { .. }
                        | crate::network::auth::AuthState::Expired { .. }
                );
                if rejected {
                    assert!(client.connection.is_none());
                    assert_eq!(client.page, Page::Online);
                    assert!(!client.auth.state.is_authenticated());
                    println!(
                        "Bevy auth confirm smoke: unconfirmed/mismatched identity rejected ({:?})",
                        client.auth.state
                    );
                    exit.write(AppExit::Success);
                    client.smoke_step += 1;
                    return;
                }
                if client.auth.state.is_authenticated()
                    || client.page == Page::WorldSelect
                    || client.page == Page::World
                {
                    panic!(
                        "account advanced without valid identity confirmation: auth={:?} page={:?}",
                        client.auth.state, client.page
                    );
                }
                return;
            }
            _ => panic!("auth confirm smoke timed out: {:?}", client.auth.state),
        }
        client.smoke_step += 1;
        return;
    }
    if client.auth_cancel_smoke {
        match step {
            0 => {
                client.navigate(Page::Online, t);
                client.auth_account_mode = true;
                client.auth_username = "test1".into();
                client.auth_password = "testpass".into();
                client.settings.name.clear();
                client.action(Action::Toggle(99), t);
            }
            1 => {
                if matches!(
                    client.auth.state,
                    crate::network::auth::AuthState::Rejected { .. }
                        | crate::network::auth::AuthState::Expired { .. }
                ) {
                    panic!("cancel smoke authentication failed: {:?}", client.auth.state);
                }
                if matches!(
                    client.auth.state,
                    crate::network::auth::AuthState::Authenticating { .. }
                ) {
                    client.action(Action::AuthCancel, t);
                    assert!(client.connection.is_none());
                    assert_eq!(client.page, Page::Online);
                    assert_eq!(client.auth.state, crate::network::auth::AuthState::Cancelled);
                    println!("Bevy auth cancel smoke: in-flight authentication cancelled");
                    exit.write(AppExit::Success);
                } else if client.connection.is_none() && !client.auth.state.is_authenticated() {
                    return;
                } else {
                    assert!(
                        client.connection.is_some(),
                        "expected an in-flight game connection to cancel"
                    );
                    client.action(Action::AuthCancel, t);
                    assert!(client.connection.is_none());
                    assert_eq!(client.page, Page::Online);
                    assert_eq!(client.auth.state, crate::network::auth::AuthState::Cancelled);
                    println!("Bevy auth cancel smoke: pending game connection cancelled");
                    exit.write(AppExit::Success);
                }
            }
            _ => {
                exit.write(AppExit::Success);
            }
        }
        client.smoke_step += 1;
        return;
    }
    if client.auth_smoke {
        match step {
            0 => {
                client.navigate(Page::Online, t);
                client.auth_account_mode = true;
                client.auth_username = "test1".into();
                client.auth_password = "testpass".into();
                client.settings.name.clear();
                assert_eq!(client.auth.state, crate::network::auth::AuthState::LoggedOut);
            }
            1 => {
                assert!(
                    frame
                        .canvas
                        .hits
                        .iter()
                        .any(|h| h.action == Action::Field(1))
                );
                assert!(
                    frame
                        .canvas
                        .hits
                        .iter()
                        .any(|h| h.action == Action::Field(2))
                );
                assert!(
                    frame
                        .canvas
                        .hits
                        .iter()
                        .any(|h| h.action == Action::Field(7))
                );
                client.action(Action::Toggle(99), t);
                assert!(
                    client.auth.state.is_busy() || client.auth.state.is_authenticated(),
                    "auth did not start: {:?}",
                    client.auth.state
                );
            }
            2 => {
                if !client.auth.state.is_authenticated() {
                    assert!(
                        !matches!(
                            client.auth.state,
                            crate::network::auth::AuthState::Rejected { .. }
                                | crate::network::auth::AuthState::Expired { .. }
                        ),
                        "auth failed: {:?}",
                        client.auth.state
                    );
                    return;
                }
                println!("Bevy auth smoke: test1 authenticated");
            }
            3 => {
                let ready = client
                    .connection
                    .as_ref()
                    .is_some_and(|c| c.session.state == crate::network::State::WorldSelectReady);
                if !ready {
                    return;
                }
                assert!(client.auth.state.is_authenticated());
                client.selector.name = "TEST".into();
                client.action(Action::EnterWorld, t);
            }
            4 => {
                let loaded = client
                    .connection
                    .as_ref()
                    .is_some_and(|c| c.session.state == crate::network::State::WorldLoaded);
                if !loaded {
                    return;
                }
                assert_eq!(client.page, Page::World);
                assert!(client.auth_password.is_empty());
                client.hud.menu_open = true;
                client.dirty = true;
                println!("Bevy auth smoke: test1 entered TEST");
            }
            5 => {
                assert!(
                    frame.canvas.hits.iter().any(|h| h.action == Action::Logout),
                    "authenticated pause menu has no Logout control"
                );
                client.action(Action::Logout, t);
                assert_eq!(client.pending_link.as_deref(), Some(crate::render::CONFIRM_LOGOUT));
                client.action(Action::LaunchLink, t);
                assert!(client.connection.is_none());
                assert_eq!(client.page, Page::Online);
                assert_eq!(client.auth.state, crate::network::auth::AuthState::LoggedOut);
                assert!(client.auth_username.is_empty() && client.auth_password.is_empty());
                client.auth_username = "test2".into();
                client.auth_password = "testpass".into();
                client.action(Action::Toggle(99), t);
            }
            6 => {
                if !client.auth.state.is_authenticated() {
                    assert!(
                        !matches!(
                            client.auth.state,
                            crate::network::auth::AuthState::Rejected { .. }
                                | crate::network::auth::AuthState::Expired { .. }
                        ),
                        "second auth failed: {:?}",
                        client.auth.state
                    );
                    return;
                }
                assert_eq!(
                    client.auth.state.account().map(|a| a.name.as_str()),
                    Some("TestTwo")
                );
                println!("Bevy auth smoke: test2 authenticated after logout");
            }
            7 => {
                let ready = client
                    .connection
                    .as_ref()
                    .is_some_and(|c| c.session.state == crate::network::State::WorldSelectReady);
                if !ready {
                    return;
                }
                client.selector.name = "TEST".into();
                client.action(Action::EnterWorld, t);
            }
            8 => {
                let loaded = client
                    .connection
                    .as_ref()
                    .is_some_and(|c| c.session.state == crate::network::State::WorldLoaded);
                if !loaded {
                    return;
                }
                // Reconnect with the retained issued session (not a guest).
                client.connection = None;
                client.navigate(Page::Online, t);
                assert_eq!(
                    client.auth.state.account().map(|a| a.name.as_str()),
                    Some("TestTwo")
                );
                client.action(Action::Toggle(99), t);
            }
            9 => {
                let ready = client
                    .connection
                    .as_ref()
                    .is_some_and(|c| c.session.state == crate::network::State::WorldSelectReady);
                if !ready {
                    return;
                }
                assert!(client.auth.state.is_authenticated());
                let confirmed = client
                    .connection
                    .as_ref()
                    .and_then(|c| c.session.confirmed_account.as_deref());
                assert_eq!(confirmed, Some("TestTwo"));
                println!("Bevy auth smoke: reconnected with fresh identity confirmation");
                exit.write(AppExit::Success);
            }
            _ => {
                println!("Bevy auth smoke passed");
                exit.write(AppExit::Success);
            }
        }
        client.smoke_step += 1;
        return;
    }
    match step {
        0 => {
            assert!(
                frame
                    .canvas
                    .hits
                    .iter()
                    .any(|h| h.action == Action::Page(Page::Online))
            );
            std::fs::create_dir_all("validation").unwrap();
            commands
                .spawn(bevy::render::view::screenshot::Screenshot::primary_window())
                .observe(bevy::render::view::screenshot::save_to_disk(
                    "validation/bevy-window.png",
                ));
        }
        1 => {
            client.navigate(Page::Online, t);
        }
        2 => {
            assert!(
                frame
                    .canvas
                    .hits
                    .iter()
                    .any(|h| h.action == Action::Field(0))
            );
            let fixture_endpoint = client.endpoint;
            let profile = client.connection_options.profile;
            let address = client.server_address.clone();
            let menu_hits = |client: &Client| {
                let mut canvas = Canvas::new(1024, 768);
                render::compose(&mut canvas, &client.resources, &client.view(t), &client.secondary);
                canvas.hits
            };
            assert!(menu_hits(&client).iter().any(|hit| hit.action == Action::TargetMenu));
            client.action(Action::TargetMenu, t);
            assert!(menu_hits(&client).iter().any(|hit| hit.action == Action::SelectTarget(true)));
            client.action(Action::SelectTarget(true), t);
            assert!(client.live && client.connection_options.profile.modern());
            assert!(!menu_hits(&client).iter().any(|hit| matches!(hit.action, Action::Field(6 | 7))));
            client.auth_password = "smoke-only".into();
            client.action(Action::TargetMenu, t);
            client.action(Action::SelectTarget(false), t);
            assert!(!client.live && client.auth_password.is_empty());
            assert_eq!(client.connection_options.profile, profile);
            assert_eq!(client.server_address, address);
            client.endpoint = fixture_endpoint;
            assert!(menu_hits(&client).iter().any(|hit| hit.action == Action::Field(6)));
            client.action(Action::Field(0), t);
            client.selected = true;
            keyboard.write(KeyboardInput {
                key_code: KeyCode::KeyT,
                logical_key: Key::Character("TestUser".into()),
                state: bevy::input::ButtonState::Pressed,
                text: Some("TestUser".into()),
                repeat: false,
                window: *window,
            });
        }
        3 => {
            assert!(
                client.settings.name == "TestUser",
                "keyboard text event was not applied"
            );
            client.settings.use_grow_id = false;
            let original = client.server_address.clone();
            client.server_address = "invalid".into();
            client.action(Action::Toggle(99), t);
            assert!(client.connection.is_none());
            assert!(
                client
                    .message
                    .as_deref()
                    .is_some_and(|message| message.contains("IP:port"))
            );
            client.message = None;
            client.server_address = original;
            client.action(Action::GrowId, t);
            assert!(
                frame
                    .canvas
                    .hits
                    .iter()
                    .any(|h| h.action == Action::Field(6))
            );
            client.action(Action::Field(6), t);
            client.selected = true;
            keyboard.write(KeyboardInput {
                key_code: KeyCode::Digit1,
                logical_key: Key::Character("[::1]:17091".into()),
                state: bevy::input::ButtonState::Pressed,
                text: Some("[::1]:17091".into()),
                repeat: false,
                window: *window,
            });
        }
        4 => {
            assert_eq!(client.server_address, "[::1]:17091");
            assert!(
                client
                    .server_address
                    .parse::<std::net::SocketAddr>()
                    .is_ok()
            );
            client.server_address = client
                .endpoint
                .map(|endpoint| endpoint.to_string())
                .unwrap_or_default();
            assert!(
                frame
                    .canvas
                    .hits
                    .iter()
                    .any(|h| h.action == Action::Field(2))
            );
            client.navigate(Page::Options, t);
        }
        5 => {
            assert!(
                frame
                    .canvas
                    .hits
                    .iter()
                    .any(|h| h.action == Action::Slider(1))
            );
            if !client.no_audio {
                assert!(
                    sinks.single().is_ok(),
                    "original theme audio failed to load"
                );
            }
            client.settings.music_volume = 0.5;
            client.scroll = 300.;
            client.dirty = true;
        }
        6 => {
            client.navigate(Page::Personal, t);
            // Exercise offline preferences without modifying the original file.
            client.secondary.unlocked = true;
            client.secondary.personal_password.clear();
            client.secondary.confirmation.clear();
            client.action(Action::PersonalToggle(0), t);
            client.action(Action::PersonalApply, t);
            assert!(client.page == Page::Options);
        }
        7 => {
            client.navigate(Page::Privacy, t);
            let prior = client.secondary.privacy;
            client.action(Action::PrivacyToggle, t);
            assert!(client.secondary.privacy != prior);
        }
        8 => {
            client.navigate(Page::About, t);
            client.scroll = 900.;
            client.dirty = true;
        }
        9 => {
            client.navigate(Page::Title, t);
        }
        10 if client.endpoint.is_some() || client.discover.is_some() => {
            if !client.smoke_connect_started {
                client.navigate(Page::Online, t);
                client.settings.use_grow_id = false;
                client.settings.name = "RewriteSmoke".into();
                client.action(Action::Toggle(99), t);
                client.smoke_connect_started = true;
            }
            if client.connection.is_none() {
                // Discovery runs off-thread; hold this step until it resolves.
                assert!(
                    client.discovery_job.is_some(),
                    "network smoke could not start: {:?}",
                    client.message
                );
                return;
            }
        }
        11 if client.endpoint.is_some() => {
            let connection = client
                .connection
                .as_ref()
                .expect("network smoke failed or disconnected");
            if !matches!(
                connection.session.state,
                crate::network::State::WorldSelectReady
            ) {
                return;
            }
            assert_eq!(client.page, Page::WorldSelect);
            assert!(client.message.is_none());
            println!("Bevy menu Connect reached private-server world selection");
            let mut capture = Canvas::new(1536, 1152);
            render::compose(
                &mut capture,
                &client.resources,
                &client.view(t),
                &client.secondary,
            );
            capture
                .write_png(std::path::Path::new("validation/world-selector.png"))
                .expect("selector capture");
            client.selector.name = "TEST".into();
            client.action(Action::EnterWorld, t);
        }
        12 if client.endpoint.is_some() => {
            let connection = client
                .connection
                .as_ref()
                .expect("world smoke disconnected");
            if connection.session.state != crate::network::State::WorldLoaded {
                return;
            }
            let Some(local) = connection.session.avatars.local() else {
                return;
            };
            let walk_start = local.position[0];
            assert_eq!(client.page, Page::World);
            assert_eq!(connection.session.world.as_ref().unwrap().tiles.len(), 6000);
            println!("Bevy selector Enter World reached loaded TEST map");
            let mut capture = Canvas::new(1024, 768);
            client.world_renderer.draw(
                &mut capture,
                &client.resources,
                connection.session.world.as_ref().unwrap(),
                connection.session.items.as_ref().unwrap(),
                &connection.session.avatars,
                &connection.session.inventory,
                client.inventory_page,
            );
            capture
                .write_png(std::path::Path::new("validation/world-loaded.png"))
                .expect("world capture");
            client.action(Action::WorldMenu, t);
            assert!(client.hud.menu_open);
            client.action(Action::WorldOptions, t);
            assert_eq!(client.page, Page::Options);
            assert!(client.connection.is_some());
            client.action(Action::Page(Page::Title), t);
            assert_eq!(client.page, Page::World);
            assert!(client.connection.is_some());
            client.action(Action::WorldMenuBack, t);
            client.action(Action::ToggleInventory, t);
            assert!(!client.hud.inventory_open);
            client.action(Action::ToggleInventory, t);
            println!(
                "Bevy world HUD menu, inventory toggle and Options return preserved connection"
            );
            client.smoke_walk_start = Some(walk_start);
            keyboard.write(KeyboardInput {
                key_code: KeyCode::KeyD,
                logical_key: Key::Character("d".into()),
                state: bevy::input::ButtonState::Pressed,
                text: None,
                repeat: false,
                window: *window,
            });
        }
        13 if client.endpoint.is_some() => {
            let local = client
                .connection
                .as_ref()
                .unwrap()
                .session
                .avatars
                .local()
                .unwrap();
            assert!(
                local.position[0] > client.smoke_walk_start.unwrap() + 20.,
                "held Bevy keyboard input did not move the local player"
            );
            println!("Bevy held keyboard input moved the local avatar");
            keyboard.write(KeyboardInput {
                key_code: KeyCode::KeyD,
                logical_key: Key::Character("d".into()),
                state: bevy::input::ButtonState::Released,
                text: None,
                repeat: false,
                window: *window,
            });
        }
        14 if client.endpoint.is_some() => {
            let connection = client
                .connection
                .as_mut()
                .expect("interaction smoke disconnected");
            let local = connection.session.avatars.local().unwrap();
            let tile = [
                ((local.position[0] + local.size[0] * 0.5) / 32.).floor() as i32,
                25,
            ];
            assert!(connection.session.inventory.ready);
            // Fixture setup: keep the collider wholly inside the broken cell.
            // Straddling an adjacent solid correctly prevents the fall/pickup.
            let y = local.position[1];
            let id = local.net_id;
            connection
                .session
                .avatars
                .actors
                .get_mut(&id)
                .unwrap()
                .correct([tile[0] as f32 * 32. + 6., y])
                .unwrap();
            assert!(
                connection
                    .session
                    .edit_tile(tile)
                    .expect("Bevy punch request")
            );
            client.smoke_tile = Some(tile);
        }
        15 if client.endpoint.is_some() => {
            let tile = client.smoke_tile.unwrap();
            let connection = client
                .connection
                .as_mut()
                .expect("pickup smoke disconnected");
            if connection.session.inventory.quantity(2) != 1 {
                // Dirt now takes multiple hits. Keep exercising the ordinary
                // cooldown/request path until the authoritative break arrives.
                // The old smoke sent one punch and then waited forever for pickup.
                let world = connection.session.world.as_ref().unwrap();
                if world.tiles[tile[1] as usize * world.width as usize + tile[0] as usize]
                    .foreground
                    != 0
                {
                    connection
                        .session
                        .edit_tile(tile)
                        .expect("Bevy repeated punch request");
                }
                return;
            }
            let world = connection.session.world.as_ref().unwrap();
            assert_eq!(
                world.tiles[tile[1] as usize * world.width as usize + tile[0] as usize].foreground,
                0
            );
            assert!(world.objects.is_empty());
            // Network/movement/smoke run before draw. Allow the newly awarded
            // stack to produce a real selectable HUD slot on the next frame.
            if !frame
                .canvas
                .hits
                .iter()
                .any(|hit| hit.action == Action::SelectItem(2))
            {
                return;
            }
            client.action(Action::SelectItem(2), t);
        }
        16 if client.endpoint.is_some() => {
            let tile = [client.smoke_tile.unwrap()[0], 24];
            let connection = client
                .connection
                .as_mut()
                .expect("placement smoke disconnected");
            assert_eq!(connection.session.inventory.selected, 2);
            // Use the same camera inverse as actual mouse input before dispatching.
            let world = connection.session.world.as_ref().unwrap();
            let items = connection.session.items.as_ref().unwrap();
            let viewport = [frame.canvas.width as f32, frame.canvas.height as f32];
            let camera = crate::world_view::WorldRenderer::camera(
                world,
                items,
                &connection.session.avatars,
                viewport,
            );
            let point = camera.project([tile[0] as f32 * 32. + 16., tile[1] as f32 * 32. + 16.]);
            let target = crate::world_view::WorldRenderer::target(
                world,
                items,
                &connection.session.avatars,
                viewport,
                point,
            )
            .expect("Bevy mouse target");
            assert_eq!(target, tile);
            assert!(
                connection
                    .session
                    .edit_tile(target)
                    .expect("Bevy place request")
            );
        }
        17 if client.endpoint.is_some() => {
            let connection = client
                .connection
                .as_ref()
                .expect("placement reply smoke disconnected");
            if connection.session.inventory.quantity(2) != 0 {
                return;
            }
            let world = connection.session.world.as_ref().unwrap();
            let tile = [client.smoke_tile.unwrap()[0], 24];
            assert_eq!(
                world.tiles[tile[1] as usize * world.width as usize + tile[0] as usize].foreground,
                2
            );
            // Smoke runs before draw; render the acknowledged state rather than
            // capturing the previous frame when a reply arrives this update.
            let mut capture = Canvas::new(frame.canvas.width, frame.canvas.height);
            client.world_renderer.draw(
                &mut capture,
                &client.resources,
                world,
                connection.session.items.as_ref().unwrap(),
                &connection.session.avatars,
                &connection.session.inventory,
                client.inventory_page,
            );
            capture
                .write_png(std::path::Path::new("validation/bevy-interaction.png"))
                .expect("Bevy interaction capture");
            println!("Bevy inventory selection and break/pickup/place loop passed");
            client.action(Action::LeaveWorld, t);
        }
        18 if client.endpoint.is_some() => {
            let connection = client
                .connection
                .as_ref()
                .expect("leave smoke disconnected");
            if connection.session.state != crate::network::State::WorldSelectReady {
                return;
            }
            assert_eq!(client.page, Page::WorldSelect);
            assert!(connection.session.world.is_none());
            println!("Bevy loaded world returned to selector");
            assert!(!client.selector.buttons.is_empty());
            let index = client
                .selector
                .buttons
                .iter()
                .position(|b| !b.category && b.target == "TEST")
                .expect("TEST floater");
            client.action(Action::RecentWorld(index), t);
        }
        19 if client.endpoint.is_some() => {
            let connection = client
                .connection
                .as_ref()
                .expect("floater join disconnected");
            if connection.session.state != crate::network::State::WorldLoaded {
                return;
            }
            assert_eq!(client.page, Page::World);
            println!("Bevy world button joined TEST again");
            client.connection = None;
            exit.write(AppExit::Success);
        }
        _ => {
            println!("Bevy render, keyboard, settings and menu flow smoke test passed");
            exit.write(AppExit::Success);
        }
    }
    client.smoke_step += 1;
}
