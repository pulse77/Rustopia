//! The running client: menus, input, the network poll, movement, sound and drawing.
//!
//! `run` reads the start options and either plays one of the checks or opens the game.
//! `Client` holds the state. Every other file adds one group of actions or systems to it.
mod actions;
mod client;
pub(crate) mod commands;
mod connect;
mod dialogs;
mod draw;
mod hud;
mod input;
mod login_screen;
mod menu_check;
#[cfg(any(target_os = "ios", test))]
#[cfg_attr(not(target_os = "ios"), allow(dead_code))]
mod mobile;
#[cfg(feature = "mod-menu")]
mod mods_input;
mod movement;
mod options;
mod poll;
mod probes;
mod saving;
mod shop;
mod sign_in;
mod smoke;
mod sounds;
mod world_select;

use crate::render::{self, Canvas, Resources};
use crate::storage;
use bevy::{
    prelude::*,
    window::{MonitorSelection, PrimaryWindow, WindowMode, WindowResolution},
    winit::WinitSettings,
};
use client::Client;
use draw::Frame;
use menu_check::MenuCheck;
use options::Options;
use smoke::Smoke;
use std::path::Path;

/// What the game is laid out in: the window, or on iPhone its safe area.
#[cfg(not(target_os = "ios"))]
type Surface<'w, 's> = Single<'w, 's, &'static Window, With<PrimaryWindow>>;
#[cfg(target_os = "ios")]
type Surface<'w, 's> = Res<'w, mobile::View>;

/// The Return key, which the iPhone's keyboard reports only as text.
fn is_return(event: &bevy::input::keyboard::KeyboardInput) -> bool {
    #[cfg(target_os = "ios")]
    if mobile::enter(event) {
        return true;
    }
    event.key_code == KeyCode::Enter
}

pub fn run(args: impl Iterator<Item = String>) -> Result<(), String> {
    let mut args = args.collect();
    let check = MenuCheck::from_args(&mut args)?;
    let mut options = Options::parse(args.into_iter())?;
    storage::set_game(&options.root, &options.media_cache);
    if let Some(output) = &options.benchmark {
        return probes::benchmark(&options, output);
    }
    if let Some(path) = &options.check_items {
        return crate::network::check_items(path);
    }
    if let Some(account) = &options.official_login {
        return probes::official_login(&options, account);
    }
    if options.capture.is_none() {
        options.media_cache = storage::adopt_cache(options.media_cache);
    }
    if options.probe.network {
        return probes::network(&options);
    }
    let client = load_client(&options, check.running())?;
    let mut canvas = Canvas::new(options.size.0, options.size.1);
    render::compose(&mut canvas, &client.resources, &client.view(options.time), &client.secondary);
    match &options.capture {
        Some(path) => save_capture(&canvas, &options, path),
        None => play(&options, client, canvas, check),
    }
}

/// The client as it starts, with its assets and save.
fn load_client(options: &Options, checking: bool) -> Result<Client, String> {
    let resources = Resources::load(&options.root)?;
    // Scripted runs edit settings as part of their checks; never store those.
    let scripted = checking || options.smoke.is_some() || options.capture.is_some();
    let loaded = storage::load(options.save.clone(), !scripted)?;
    if options.write_save.as_ref().is_some_and(|path| path.exists()) {
        return Err("--write-save output already exists; choose a new path".into());
    }
    let mut client = Client::new(options, resources, loaded.save);
    if let Some(path) = loaded.auto {
        client.auto_save = Some(storage::AutoSave::new(path, &client.collect(false)?));
    }
    if options.capture.is_none() {
        client.restore_live_login();
    }
    Ok(client)
}

fn save_capture(canvas: &Canvas, options: &Options, path: &Path) -> Result<(), String> {
    if let Some(parent) = path.parent().filter(|parent| !parent.as_os_str().is_empty()) {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    canvas.write_png(path)?;
    println!("Rendered {:?}: {}", options.page, path.display());
    Ok(())
}

/// Opens the window and plays until it closes.
fn play(options: &Options, client: Client, canvas: Canvas, check: MenuCheck) -> Result<(), String> {
    let mut app = App::new();
    if options.control {
        app.insert_resource(crate::control::start()?);
    }
    if let Some(script) = options.smoke {
        app.insert_resource(Smoke::new(script, options.server.is_some() || options.discover.is_some()));
    }
    #[cfg(feature = "mod-menu")]
    app.insert_resource(crate::mod_menu::ModMenu::load())
        .add_systems(Update, mods_input::mod_menu_input.before(input::input).before(movement::move_players));
    #[cfg(feature = "lua")]
    app.insert_non_send_resource(crate::mod_menu::lua::Scripts::new(storage::root().join("scripts")))
        .add_systems(Update, commands::run_scripts.after(commands::control).before(movement::move_players));
    let fullscreen = client.settings.fullscreen && options.smoke.is_none();
    #[cfg(not(target_os = "ios"))]
    let window = Window {
        title: "Growtopia: Rust".into(),
        resolution: WindowResolution::new(options.size.0, options.size.1),
        mode: if fullscreen {
            WindowMode::BorderlessFullscreen(MonitorSelection::Current)
        } else {
            WindowMode::Windowed
        },
        ..default()
    };
    #[cfg(target_os = "ios")]
    let window = {
        let _ = fullscreen;
        app.init_resource::<mobile::Pad>().init_resource::<mobile::View>().add_systems(
            Update,
            (
                (mobile::touches, mobile::publish).chain().before(input::input),
                mobile::keyboard.after(input::input).before(movement::move_players),
            ),
        );
        crate::ios::window()
    };
    let assets = AssetPlugin { file_path: options.root.to_string_lossy().into_owned(), ..default() };
    app.insert_resource(check)
        .insert_resource(crate::control::Held::default())
        .insert_resource(client)
        .insert_resource(Frame::new(canvas, !options.cpu_render))
        .insert_resource(WinitSettings::game())
        .add_plugins(DefaultPlugins.set(WindowPlugin { primary_window: Some(window), ..default() }).set(assets))
        .add_plugins(crate::gpu_present::plugin)
        .add_systems(Startup, draw::setup)
        .add_systems(
            Update,
            (
                input::input.run_if(|check: Res<MenuCheck>| !check.running()),
                poll::poll_network,
                commands::control,
                quit,
                movement::move_players,
                smoke::smoke.run_if(resource_exists::<Smoke>),
                draw::draw,
                menu_check::check_live_menu,
                sounds::weather_ambience,
                sounds::music_channel,
            )
                .chain(),
        )
        // Closing the window emits AppExit in PostUpdate of the final frame.
        .add_systems(Last, saving::persist);
    // After the default plugins, which the editor's renderer builds on.
    #[cfg(feature = "lua")]
    app.add_plugins(crate::mod_menu::lua::editor_view::plugin).add_systems(
        Update,
        mods_input::editor_input
            .before(mods_input::mod_menu_input)
            .before(input::input)
            .before(movement::move_players),
    );
    #[cfg(target_os = "linux")]
    app.add_systems(Update, draw::unlock_hidden_frames);
    app.run();
    Ok(())
}

/// Ends the game once the player chose to.
fn quit(client: Res<Client>, mut exit: MessageWriter<AppExit>) {
    if client.quitting {
        exit.write(AppExit::Success);
    }
}
