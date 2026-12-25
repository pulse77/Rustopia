//! `--smoke-test`: the menus, without a server.
use super::{Next, Progress, Stage, Step};
use crate::render::{self, Action, Canvas, Hit, Page};
use crate::runtime::client::field;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use std::net::SocketAddr;

const TYPED_ADDRESS: &str = "[::1]:17091";

pub const STEPS: &[Step] =
    &[title, online, servers, addresses, typed_address, options, personal, privacy, about, back_to_title];

fn title(stage: &mut Stage) -> Progress {
    assert!(stage.shows(Action::Page(Page::Online)));
    std::fs::create_dir_all("validation").unwrap();
    stage.commands.spawn(Screenshot::primary_window()).observe(save_to_disk("validation/bevy-window.png"));
    Next
}

fn online(stage: &mut Stage) -> Progress {
    stage.open(Page::Online);
    Next
}

/// What the current menu page would show.
fn menu_hits(stage: &Stage) -> Vec<Hit> {
    let client = &stage.client;
    let mut canvas = Canvas::new(1024, 768);
    render::compose(&mut canvas, &client.resources, &client.view(stage.now()), &client.secondary);
    canvas.hits
}

/// Goes to the live server and back: the custom server's settings must survive.
fn servers(stage: &mut Stage) -> Progress {
    assert!(stage.shows(Action::Field(field::NAME)));
    let endpoint = stage.client.endpoint;
    let profile = stage.client.connection_options.profile;
    let address = stage.client.server_address.clone();
    let offers = |stage: &Stage, action| menu_hits(stage).iter().any(|hit| hit.action == action);
    assert!(offers(stage, Action::TargetMenu));
    stage.act(Action::TargetMenu);
    assert!(offers(stage, Action::SelectTarget(true)));
    stage.act(Action::SelectTarget(true));
    assert!(stage.client.live && stage.client.connection_options.profile.modern());
    let addresses = [Action::Field(field::SERVER), Action::Field(field::AUTH_SERVER)];
    assert!(!menu_hits(stage).iter().any(|hit| addresses.contains(&hit.action)));
    stage.client.auth_password = "smoke-only".into();
    stage.act(Action::TargetMenu);
    stage.act(Action::SelectTarget(false));
    assert!(!stage.client.live && stage.client.auth_password.is_empty());
    assert_eq!(stage.client.connection_options.profile, profile);
    assert_eq!(stage.client.server_address, address);
    stage.client.endpoint = endpoint;
    assert!(offers(stage, Action::Field(field::SERVER)));
    stage.type_into(field::NAME, "TestUser");
    Next
}

/// A wrong server address explains itself.
fn addresses(stage: &mut Stage) -> Progress {
    assert!(stage.client.settings.name == "TestUser", "keyboard text event was not applied");
    stage.client.settings.use_grow_id = false;
    let original = std::mem::replace(&mut stage.client.server_address, "invalid".into());
    stage.act(Action::Connect);
    assert!(stage.client.connection.is_none());
    assert!(stage.client.message.as_deref().is_some_and(|message| message.contains("IP:port")));
    stage.client.message = None;
    stage.client.server_address = original;
    stage.act(Action::GrowId);
    assert!(stage.shows(Action::Field(field::SERVER)));
    stage.type_into(field::SERVER, TYPED_ADDRESS);
    Next
}

fn typed_address(stage: &mut Stage) -> Progress {
    assert_eq!(stage.client.server_address, TYPED_ADDRESS);
    assert!(stage.client.server_address.parse::<SocketAddr>().is_ok());
    let original = stage.client.endpoint.map(|endpoint| endpoint.to_string());
    stage.client.server_address = original.unwrap_or_default();
    assert!(stage.shows(Action::Field(field::PASSWORD)));
    stage.open(Page::Options);
    Next
}

fn options(stage: &mut Stage) -> Progress {
    assert!(stage.shows(Action::Slider(1)));
    if !stage.client.no_audio {
        assert!(stage.music.single().is_ok(), "original theme audio failed to load");
    }
    stage.client.settings.music_volume = 0.5;
    stage.client.scroll = 300.;
    stage.client.dirty = true;
    Next
}

/// Changes a preference without touching the original save.
fn personal(stage: &mut Stage) -> Progress {
    stage.open(Page::Personal);
    let secondary = &mut stage.client.secondary;
    secondary.unlocked = true;
    secondary.personal_password.clear();
    secondary.confirmation.clear();
    stage.act(Action::PersonalToggle(0));
    stage.act(Action::PersonalApply);
    assert!(stage.client.page == Page::Options);
    Next
}

fn privacy(stage: &mut Stage) -> Progress {
    stage.open(Page::Privacy);
    let prior = stage.client.secondary.privacy;
    stage.act(Action::PrivacyToggle);
    assert!(stage.client.secondary.privacy != prior);
    Next
}

fn about(stage: &mut Stage) -> Progress {
    stage.open(Page::About);
    stage.client.scroll = 900.;
    stage.client.dirty = true;
    Next
}

fn back_to_title(stage: &mut Stage) -> Progress {
    stage.open(Page::Title);
    Next
}

pub fn passed(_: &mut Stage) -> Progress {
    println!("Bevy render, keyboard, settings and menu flow smoke test passed");
    super::Done
}
