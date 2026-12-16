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
        "--media-cache".into(), path(support.join("cache")),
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

unsafe extern "C" {
    fn rustopia_browser_test();
    fn rustopia_link_ready(attempt: u64, url: *const std::ffi::c_char, error: i32);
}

pub fn browser_test() {
    // The bridge dispatches UIKit operations to the main queue.
    unsafe { rustopia_browser_test() }
}

#[unsafe(no_mangle)]
pub extern "C" fn rustopia_prepare_provider(attempt: u64, apple: i32) {
    let start = std::thread::Builder::new().spawn(move || {
        let result = crate::network::official_login::diagnostic_link(apple != 0)
            .and_then(|url| std::ffi::CString::new(url).map_err(|_| 3));
        // Objective-C copies the URL before returning. No credentials or
        // callback data cross this interface.
        unsafe {
            match result {
                Ok(url) => rustopia_link_ready(attempt, url.as_ptr(), 0),
                Err(code) => rustopia_link_ready(attempt, std::ptr::null(), code),
            }
        }
    });
    if start.is_err() {
        unsafe { rustopia_link_ready(attempt, std::ptr::null(), 7) }
    }
}

/// Writes a value-free description of the sign-in callback as a C string.
///
/// # Safety
/// `url` must be null or a C string; `out` must be writable for `capacity`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rustopia_describe_callback(
    url: *const std::ffi::c_char,
    out: *mut std::ffi::c_char,
    capacity: usize,
) {
    if url.is_null() || out.is_null() || capacity == 0 {
        return;
    }
    let url = unsafe { std::ffi::CStr::from_ptr(url) }.to_string_lossy();
    // The description is ASCII, so truncation cannot split a character.
    let text = crate::network::official_login::callback_shape(&url);
    let length = text.len().min(capacity - 1);
    unsafe {
        std::ptr::copy_nonoverlapping(text.as_ptr(), out.cast::<u8>(), length);
        *out.add(length) = 0;
    }
}
