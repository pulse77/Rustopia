//! Clicks on drawn buttons, as the window reports them.
use super::*;
use crate::render::{self, Canvas, Resources};
use crate::runtime::{draw::Frame, options::Options};
use bevy::{
    app::TaskPoolPlugin,
    audio::AudioSource,
    input::{keyboard::KeyboardInput, mouse::MouseWheel},
    math::DVec2,
    window::{PrimaryWindow, WindowResolution},
};

/// The client in a window that nobody sees. None without the original assets.
fn app(page: Page) -> Option<App> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../gameFiles/Growtopia v2-994");
    if !root.join("items.dat").is_file() {
        return None;
    }
    let options = Options { page, ..Default::default() };
    let window = Window { resolution: WindowResolution::new(1024, 768), focused: true, ..default() };
    let mut app = App::new();
    app.add_plugins((TaskPoolPlugin::default(), AssetPlugin::default()))
        .init_asset::<AudioSource>()
        .init_resource::<Time>()
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<ButtonInput<MouseButton>>()
        .add_message::<KeyboardInput>()
        .add_message::<MouseWheel>()
        .insert_resource(Client::new(&options, Resources::load(&root).unwrap(), Default::default()))
        .insert_resource(Frame::new(Canvas::new(1024, 768), false))
        .add_systems(Update, input);
    app.world_mut().spawn((window, PrimaryWindow));
    Some(app)
}

/// Draws the menu and clicks on one of its buttons.
fn click(app: &mut App, action: Action) {
    let world = app.world_mut();
    let client = world.resource::<Client>();
    let mut canvas = Canvas::new(1024, 768);
    render::compose(&mut canvas, &client.resources, &client.view(10.), &client.secondary);
    let rect = canvas.hits.iter().find(|hit| hit.action == action).expect("no such button").rect;
    let middle = DVec2::new((rect.x + rect.w / 2.).into(), (rect.y + rect.h / 2.).into());
    world.resource_mut::<Frame>().canvas = canvas;
    world.query::<&mut Window>().single_mut(world).unwrap().set_physical_cursor_position(Some(middle));
    world.resource_mut::<ButtonInput<MouseButton>>().press(MouseButton::Left);
    app.update();
    let mut mouse = app.world_mut().resource_mut::<ButtonInput<MouseButton>>();
    mouse.clear();
    mouse.release(MouseButton::Left);
    app.update();
    app.world_mut().resource_mut::<ButtonInput<MouseButton>>().clear();
}

#[test]
fn only_a_confirmed_quit_ends_the_game() {
    let Some(mut app) = app(Page::Title) else { return };
    let quitting = |app: &App| app.world().resource::<Client>().quitting;
    click(&mut app, Action::QuitPrompt);
    click(&mut app, Action::CloseMessage);
    assert!(!quitting(&app));
    click(&mut app, Action::QuitPrompt);
    assert!(!quitting(&app));
    click(&mut app, Action::LaunchLink);
    assert!(quitting(&app));
}
