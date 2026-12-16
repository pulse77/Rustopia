use bevy::prelude::*;
use std::path::PathBuf;

// Windowed mode passes a desktop inner size to UIKit. Borderless lets
// winit construct the UIWindow and its view from the main screen bounds.
pub fn window() -> Window {
    Window {
        title: "Growtopia: Rust".into(),
        mode: bevy::window::WindowMode::BorderlessFullscreen(
            bevy::window::MonitorSelection::Primary,
        ),
        ..default()
    }
}

pub fn launch() {
    let Some(home) = std::env::home_dir() else {
        show_setup("Could not locate the app's Documents folder.");
        return;
    };
    let assets = home.join("Documents").join("GrowtopiaAssets");
    if let Err(error) = std::fs::create_dir_all(&assets) {
        eprintln!("Cannot create asset import folder: {error}");
        show_setup("Could not create the asset import folder.");
        return;
    }

    if !assets.join("interface/large/game_title.rttex").is_file() {
        show_setup(
            "iPhone preview\n\nCopy your own game assets into\nFiles > On My iPhone > Growtopia Rewrite\n> GrowtopiaAssets, then reopen the app.",
        );
        return;
    }

    let support = home.join("Library").join("Application Support").join("GrowtopiaRewrite");
    if let Err(error) = std::fs::create_dir_all(&support) {
        eprintln!("Cannot create the app's save folder: {error}");
        show_setup("Could not create the app's save folder.");
        return;
    }

    let path = |p: PathBuf| p.to_string_lossy().into_owned();
    let args = [
        "--assets".into(), path(assets),
        "--save".into(), path(support.join("save.dat")),
        "--media-cache".into(), path(support.join("media")),
        "--protocol".into(), "5.62".into(),
        "--live".into(),
        "--no-audio".into(),
    ];
    if let Err(error) = crate::runtime::run(args.into_iter()) {
        eprintln!("Could not start iPhone preview: {error}");
        show_setup("Could not load the game assets.\nCheck the imported folder and reopen the app.");
    }
}

fn show_setup(message: &'static str) {
    let mut app = App::new();
    app.insert_resource(ClearColor(Color::srgb(0.07, 0.11, 0.17)))
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(window()),
            ..default()
        }))
        .add_systems(Startup, move |mut commands: Commands| {
            commands.spawn(Camera2d);
            commands.spawn((
                Text2d::new(message),
                TextFont { font_size: 16.0, ..default() },
                TextLayout::new_with_justify(Justify::Center),
            ));
        })
        .run();
}
