//! `--check-live-menu`: drives the visible Live menu and reports what happened.
use super::{client::Client, draw::Frame};
use crate::render::{Action, Page};
use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use std::{path::PathBuf, time::Instant};

const USAGE: &str = "--check-live-menu supports Windows, optional asset, item and media paths, and --world NAME [--screenshot NEW.png] [--stay SECONDS]";

#[derive(Resource)]
pub(super) struct MenuCheck {
    started: Option<Instant>,
    step: Step,
    /// Optional world to enter after sign-in, given with --world.
    world: Option<String>,
    screenshot: Option<PathBuf>,
    /// Seconds to stay in the world before the screenshot and exit.
    stay: f32,
    entered_at: Option<f32>,
}

/// What the check does next.
#[derive(Clone, Copy, PartialEq)]
enum Step {
    OpenOnline,
    Connect,
    ChooseWorld,
    Stay,
}

impl MenuCheck {
    /// Takes the check's own options out of the command line.
    pub fn from_args(args: &mut Vec<String>) -> Result<Self, String> {
        let mut check =
            Self { started: None, step: Step::OpenOnline, world: None, screenshot: None, stay: 3., entered_at: None };
        if args.first().is_none_or(|arg| arg != "--check-live-menu") {
            return Ok(check);
        }
        check.started = Some(Instant::now());
        args.remove(0);
        if !cfg!(windows) || args.len() % 2 != 0 {
            return Err(USAGE.into());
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
                    let seconds = pair[1].parse::<f32>().ok().filter(|s| (0.0..=600.0).contains(s));
                    check.stay = seconds.ok_or("--stay needs seconds between 0 and 600")?;
                }
                "--assets" | "--items" | "--media-cache" => rest.extend_from_slice(pair),
                _ => return Err(USAGE.into()),
            }
        }
        if check.world.is_none() && (check.screenshot.is_some() || check.stay != 3.) {
            return Err("--screenshot and --stay need --world".into());
        }
        rest.extend(["--live", "--protocol", "5.62", "--no-audio"].map(String::from));
        *args = rest;
        Ok(check)
    }

    pub fn running(&self) -> bool {
        self.started.is_some()
    }

    /// Saves the world's picture, then waits another second for the file.
    fn take_screenshot(&mut self, path: PathBuf, now: f32, commands: &mut Commands) {
        println!("menu-check: screenshot {}", path.display());
        commands.spawn(Screenshot::primary_window()).observe(save_to_disk(path));
        self.entered_at = Some(now - self.stay + 1.);
    }
}

/// Drives the same visible actions as `input`. Never reads account fields, submits an
/// external prompt, or prints free-form messages. A world is entered only when --world
/// names it.
pub(super) fn check_live_menu(
    mut check: ResMut<MenuCheck>,
    mut client: ResMut<Client>,
    frame: Res<Frame>,
    time: Res<Time>,
    mut exit: MessageWriter<AppExit>,
    mut commands: Commands,
) {
    let Some(started) = check.started else { return };
    let now = time.elapsed_secs();
    let visible = |action| frame.canvas.hits.iter().any(|hit| hit.action == action);
    let ready = client.page == Page::WorldSelect && client.auth.state.is_authenticated();
    let idle = client.login_screen.is_none() && client.connection.is_none();
    let waited = started.elapsed().as_secs();
    let connecting = matches!(check.step, Step::ChooseWorld | Step::Stay);
    let result = if ready
        && check.step == Step::ChooseWorld
        && let Some(name) = check.world.clone()
    {
        println!("menu-check: world selection ready, entering {name}");
        client.selector.name = name;
        client.action(Action::EnterWorld, now);
        check.step = Step::Stay;
        return;
    } else if check.step == Step::Stay && client.page == Page::World {
        let entered = *check.entered_at.get_or_insert(now);
        if now - entered < check.stay {
            return;
        }
        if let Some(path) = check.screenshot.take() {
            check.take_screenshot(path, now, &mut commands);
            return;
        }
        "world entered"
    } else if check.step == Step::Stay && client.connection.is_none() {
        "connection ended"
    } else if ready && check.world.is_none() {
        "world selection ready"
    } else if waited >= 1000 || (!connecting && waited >= 25) {
        "deadline exceeded"
    } else if client.message.is_some() && idle {
        "login stopped"
    } else if check.step == Step::OpenOnline && now >= 1.7 && visible(Action::Page(Page::Online)) {
        println!("menu-check: Play Online");
        client.action(Action::Page(Page::Online), now);
        check.step = Step::Connect;
        return;
    } else if check.step == Step::Connect && client.page == Page::Online && visible(Action::Connect) {
        println!("menu-check: Connect");
        client.action(Action::Connect, now);
        check.step = Step::ChooseWorld;
        return;
    } else if check.step == Step::ChooseWorld && idle {
        "connection ended"
    } else {
        return;
    };
    println!("menu-check: {result} after {}ms", started.elapsed().as_millis());
    check.started = None;
    exit.write(AppExit::Success);
}
