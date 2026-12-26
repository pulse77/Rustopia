use crate::network::auth::ios_login::Browser;
use bevy::prelude::*;
use std::ffi::{CStr, CString};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};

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
    fn rustopia_browser_open(
        attempt: u64,
        google: *const std::ffi::c_char,
        apple: *const std::ffi::c_char,
    );
    fn rustopia_browser_cancel(attempt: u64);
}

type BrowserReply = std::sync::mpsc::Sender<Browser>;
static BROWSER: std::sync::Mutex<(u64, Option<BrowserReply>)> = std::sync::Mutex::new((0, None));

fn browser_slot() -> std::sync::MutexGuard<'static, (u64, Option<BrowserReply>)> {
    BROWSER.lock().unwrap_or_else(|error| error.into_inner())
}

/// Show the provider chooser and sign-in sheet. Blocks the sign-in worker, not
/// the game, until the sheet ends or the attempt is cancelled.
pub fn browse(google: Option<&str>, apple: Option<&str>, cancel: &AtomicBool) -> Browser {
    let text = |link: Option<&str>| link.and_then(|link| CString::new(link).ok());
    let (google, apple) = (text(google), text(apple));
    let pointer = |link: &Option<CString>| link.as_ref().map_or(std::ptr::null(), |link| link.as_ptr());
    let (sender, receiver) = std::sync::mpsc::channel();
    let attempt = {
        let mut slot = browser_slot();
        slot.0 += 1;
        slot.1 = Some(sender);
        slot.0
    };
    // Objective-C copies both links before returning.
    unsafe { rustopia_browser_open(attempt, pointer(&google), pointer(&apple)) };
    loop {
        match receiver.recv_timeout(std::time::Duration::from_millis(100)) {
            Ok(result) => return result,
            Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => return Browser::Failed,
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {}
        }
        if cancel.load(Ordering::Relaxed) {
            unsafe { rustopia_browser_cancel(attempt) };
            return Browser::Cancelled;
        }
    }
}

/// Status 0 carries the returned address, 1 is a cancel, anything else failed.
///
/// # Safety
/// `url` must be null or a C string valid for this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rustopia_browser_result(
    attempt: u64,
    status: i32,
    url: *const std::ffi::c_char,
) {
    let result = match status {
        0 if !url.is_null() => {
            Browser::Returned(unsafe { CStr::from_ptr(url) }.to_string_lossy().into_owned())
        }
        1 => Browser::Cancelled,
        _ => Browser::Failed,
    };
    let mut slot = browser_slot();
    // A late answer from an abandoned sheet belongs to nobody.
    if slot.0 == attempt
        && let Some(sender) = slot.1.take()
    {
        let _ = sender.send(result);
    }
}
