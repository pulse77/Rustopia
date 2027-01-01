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

/// The original picks an item when the pointer lets go, unless it moved more than 25 pixels.
#[test]
fn a_tap_picks_a_bag_item_and_a_swipe_only_scrolls() {
    let Some(mut app) = app(Page::World) else { return };
    let mut canvas = Canvas::new(1024, 768);
    let slot = render::Rect { x: 200., y: 520., w: 80., h: 80. };
    canvas.hits.push(Hit { rect: slot, action: Action::SelectItem(2) });
    app.world_mut().resource_mut::<Frame>().canvas = canvas;
    let mut gesture = |to: f64| {
        let world = app.world_mut();
        world.resource_mut::<Client>().hud.selection_source = None;
        let mut picked = Vec::new();
        for (y, down) in [(550., true), (to, true), (to, false)] {
            let world = app.world_mut();
            world.query::<&mut Window>().single_mut(world).unwrap().set_physical_cursor_position(Some(DVec2::new(240., y)));
            let mut mouse = world.resource_mut::<ButtonInput<MouseButton>>();
            mouse.clear();
            if down { mouse.press(MouseButton::Left) } else { mouse.release(MouseButton::Left) }
            app.update();
            picked.push(app.world().resource::<Client>().hud.selection_source.is_some());
        }
        picked
    };
    assert_eq!(gesture(560.), [false, false, true]);
    assert_eq!(gesture(590.), [false; 3]);
    let mut hud = app.world().resource::<Client>().hud.clone();
    let bag = crate::inventory::Inventory { capacity: 200, ..Default::default() };
    // Up to this point the pointer went down, which holds the list at its top.
    assert!(!hud.advance_bag(&bag, 0.02, 768.));
    hud.bag_drag.stop();
    hud.glide_bag(1);
    for _ in 0..400 {
        hud.advance_bag(&bag, 0.02, 768.);
    }
    assert!((hud.bag_row - 1.).abs() < 0.01, "Next moves one row: {}", hud.bag_row);
}

/// The wheel and a swipe over the bag, through the systems of a running frame.
#[test]
fn the_wheel_and_a_swipe_glide_the_bag_between_rows() {
    let Some(mut app) = app(Page::World) else { return };
    app.insert_resource(crate::control::Held::default())
        .add_systems(Update, crate::runtime::movement::move_players.after(input));
    #[cfg(feature = "mod-menu")]
    app.insert_resource(crate::mod_menu::ModMenu::load());
    // Nobody answers there; the bag needs only the session.
    let nobody = std::net::SocketAddr::from(([127, 0, 0, 1], 9));
    let mut connection = crate::network::Connection::connect(nobody, "Bag", None, None).unwrap();
    connection.session.inventory.capacity = 200;
    app.world_mut().resource_mut::<Client>().connection = Some(connection);
    let frame = |app: &mut App, y: f64, wheel: f32, down: bool| {
        let world = app.world_mut();
        world.resource_mut::<Time>().advance_by(std::time::Duration::from_millis(17));
        let (window, mut state) = world.query::<(Entity, &mut Window)>().single_mut(world).unwrap();
        state.set_physical_cursor_position(Some(DVec2::new(240., y)));
        let mut mouse = world.resource_mut::<ButtonInput<MouseButton>>();
        mouse.clear();
        if down { mouse.press(MouseButton::Left) } else { mouse.release(MouseButton::Left) }
        if wheel != 0. {
            let unit = bevy::input::mouse::MouseScrollUnit::Line;
            world.write_message(MouseWheel { unit, x: 0., y: wheel, window });
        }
        app.update();
        app.world().resource::<Client>().hud.bag_row
    };
    // Rows are 80 pixels high in this window. The first frame is worth 8.5 pixels, all of it 100.
    let first = frame(&mut app, 600., -1., false);
    assert!((first - 8.5 / 80.).abs() < 0.001, "{first}");
    let mut last = first;
    for _ in 0..200 {
        let row = frame(&mut app, 600., 0., false);
        assert!(row >= last && row - last < 0.12, "{last} to {row}");
        last = row;
    }
    assert!((last - 1.25).abs() < 0.01, "{last}");
    frame(&mut app, 600., 0., true);
    for i in 1..=8 {
        frame(&mut app, 600. - 5. * f64::from(i), 0., true);
    }
    for _ in 0..200 {
        last = frame(&mut app, 560., 0., false);
    }
    assert!((last - 2.).abs() < 0.01, "a swipe of 40 pixels glides 60: {last}");
}

#[test]
fn holding_f3_zooms_in_and_f4_zooms_out() {
    let Some(mut app) = app(Page::World) else { return };
    let nobody = std::net::SocketAddr::from(([127, 0, 0, 1], 9));
    let connection = crate::network::Connection::connect(nobody, "Zoom", None, None).unwrap();
    app.world_mut().resource_mut::<Client>().connection = Some(connection);
    let mut frame = |key: KeyCode| {
        let world = app.world_mut();
        world.resource_mut::<Time>().advance_by(std::time::Duration::from_millis(20));
        let mut keys = world.resource_mut::<ButtonInput<KeyCode>>();
        keys.reset_all();
        keys.press(key);
        app.update();
        let client = app.world().resource::<Client>();
        let zoom = client.connection.as_ref().unwrap().session.avatars.zoom;
        assert!(key == KeyCode::F2 || client.zoom_save == zoom);
        zoom
    };
    let start = frame(KeyCode::F2);
    let near = frame(KeyCode::F3);
    assert!((near / start - 1.05).abs() < 0.001, "{start} to {near}");
    let far = frame(KeyCode::F4);
    assert!((far / near - 0.95).abs() < 0.001, "{near} to {far}");
}
