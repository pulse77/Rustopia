//! `--smoke-test` with a server: the world TEST of the private server.
use super::{Done, Next, Progress, Stage, Step, Wait};
use crate::network::State;
use crate::render::{self, Action, Canvas, Page};
use crate::world_view::WorldRenderer;
use bevy::input::{ButtonState, keyboard::Key};
use bevy::prelude::KeyCode;
use std::path::Path;

const DIRT: u16 = 2;
/// The row of the ground's top blocks, and the free one above it.
const GROUND: i32 = 25;
const ABOVE_GROUND: i32 = 24;

pub const STEPS: &[Step] =
    &[connect, choose_world, look_around, walked, punch, pick_up, place, placed, back_to_selector, joined_again];

fn connect(stage: &mut Stage) -> Progress {
    if !stage.run.connecting {
        stage.open(Page::Online);
        stage.client.settings.use_grow_id = false;
        stage.client.settings.name = "RewriteSmoke".into();
        stage.act(Action::Connect);
        stage.run.connecting = true;
    }
    if stage.client.connection.is_some() {
        return Next;
    }
    // Discovery runs off-thread; hold this step until it resolves.
    let locating = stage.client.discovery_job.is_some();
    assert!(locating, "network smoke could not start: {:?}", stage.client.message);
    Wait
}

fn choose_world(stage: &mut Stage) -> Progress {
    if stage.session().state != State::WorldSelectReady {
        return Wait;
    }
    let client = &stage.client;
    assert_eq!(client.page, Page::WorldSelect);
    assert!(client.message.is_none());
    println!("Bevy menu Connect reached private-server world selection");
    let mut capture = Canvas::new(1536, 1152);
    render::compose(&mut capture, &client.resources, &client.view(stage.now()), &client.secondary);
    capture.write_png(Path::new("validation/world-selector.png")).expect("selector capture");
    stage.enter_test_world();
    Next
}

/// Draws the world as it is now. The last drawn frame may be older.
fn capture_world(stage: &Stage, width: u32, height: u32, path: &str) {
    let (client, session) = (&stage.client, stage.session());
    let mut capture = Canvas::new(width, height);
    client.world_renderer.draw(
        &mut capture,
        &client.resources,
        session.world.as_ref().unwrap(),
        session.items.as_ref().unwrap(),
        &session.avatars,
        &session.inventory,
        client.inventory_page,
    );
    capture.write_png(Path::new(path)).expect("world capture");
}

/// The menu and the inventory open and close without losing the connection.
fn look_around(stage: &mut Stage) -> Progress {
    if stage.session().state != State::WorldLoaded {
        return Wait;
    }
    let Some(local) = stage.session().avatars.local() else { return Wait };
    stage.run.walk_start = local.position[0];
    assert_eq!(stage.client.page, Page::World);
    assert_eq!(stage.session().world.as_ref().unwrap().tiles.len(), 6000);
    println!("Bevy selector Enter World reached loaded TEST map");
    capture_world(stage, 1024, 768, "validation/world-loaded.png");
    stage.act(Action::WorldMenu);
    assert!(stage.client.hud.menu_open);
    stage.act(Action::WorldOptions);
    assert_eq!(stage.client.page, Page::Options);
    assert!(stage.client.connection.is_some());
    stage.act(Action::Page(Page::Title));
    assert_eq!(stage.client.page, Page::World);
    assert!(stage.client.connection.is_some());
    stage.act(Action::WorldMenuBack);
    stage.act(Action::ToggleInventory);
    assert!(!stage.client.hud.inventory_open);
    stage.act(Action::ToggleInventory);
    println!("Bevy world HUD menu, inventory toggle and Options return preserved connection");
    stage.key(KeyCode::KeyD, Key::Character("d".into()), ButtonState::Pressed);
    Next
}

fn walked(stage: &mut Stage) -> Progress {
    let x = stage.session().avatars.local().unwrap().position[0];
    assert!(x > stage.run.walk_start + 20., "held Bevy keyboard input did not move the local player");
    println!("Bevy held keyboard input moved the local avatar");
    stage.key(KeyCode::KeyD, Key::Character("d".into()), ButtonState::Released);
    Next
}

fn punch(stage: &mut Stage) -> Progress {
    let session = stage.session_mut();
    assert!(session.inventory.ready);
    // Fixture setup: keep the collider wholly inside the broken cell.
    // Straddling an adjacent solid correctly prevents the fall/pickup.
    let local = session.avatars.local_mut().unwrap();
    let tile = [((local.position[0] + local.size[0] * 0.5) / 32.).floor() as i32, GROUND];
    let y = local.position[1];
    local.correct([tile[0] as f32 * 32. + 6., y]).unwrap();
    assert!(session.edit_tile(tile).expect("Bevy punch request"));
    stage.run.tile = tile;
    Next
}

fn foreground(stage: &Stage, [x, y]: [i32; 2]) -> u16 {
    let world = stage.session().world.as_ref().unwrap();
    world.tiles[y as usize * world.width as usize + x as usize].foreground
}

fn pick_up(stage: &mut Stage) -> Progress {
    let tile = stage.run.tile;
    let broken = foreground(stage, tile) == 0;
    if stage.session().inventory.quantity(DIRT) != 1 {
        // Dirt now takes multiple hits. Keep exercising the ordinary
        // cooldown/request path until the authoritative break arrives.
        // The old smoke sent one punch and then waited forever for pickup.
        if !broken {
            stage.session_mut().edit_tile(tile).expect("Bevy repeated punch request");
        }
        return Wait;
    }
    assert!(broken);
    assert!(stage.session().world.as_ref().unwrap().objects.is_empty());
    // Network/movement/smoke run before draw. Allow the newly awarded
    // stack to produce a real selectable HUD slot on the next frame.
    if !stage.shows(Action::SelectItem(DIRT)) {
        return Wait;
    }
    stage.act(Action::SelectItem(DIRT));
    Next
}

fn place(stage: &mut Stage) -> Progress {
    let tile = [stage.run.tile[0], ABOVE_GROUND];
    let viewport = [stage.frame.canvas.width as f32, stage.frame.canvas.height as f32];
    let session = stage.session_mut();
    assert_eq!(session.inventory.selected, DIRT);
    // Use the same camera inverse as actual mouse input before dispatching.
    let (world, items) = (session.world.as_ref().unwrap(), session.items.as_ref().unwrap());
    let camera = WorldRenderer::camera(world, items, &session.avatars, viewport);
    let point = camera.project(tile.map(|v| v as f32 * 32. + 16.));
    let target = WorldRenderer::target(world, items, &session.avatars, viewport, point).expect("Bevy mouse target");
    assert_eq!(target, tile);
    assert!(session.edit_tile(target).expect("Bevy place request"));
    Next
}

fn placed(stage: &mut Stage) -> Progress {
    if stage.session().inventory.quantity(DIRT) != 0 {
        return Wait;
    }
    assert_eq!(foreground(stage, [stage.run.tile[0], ABOVE_GROUND]), DIRT);
    let canvas = &stage.frame.canvas;
    capture_world(stage, canvas.width, canvas.height, "validation/bevy-interaction.png");
    println!("Bevy inventory selection and break/pickup/place loop passed");
    stage.act(Action::LeaveWorld);
    Next
}

fn back_to_selector(stage: &mut Stage) -> Progress {
    if stage.session().state != State::WorldSelectReady {
        return Wait;
    }
    assert_eq!(stage.client.page, Page::WorldSelect);
    assert!(stage.session().world.is_none());
    println!("Bevy loaded world returned to selector");
    let buttons = &stage.client.selector.buttons;
    assert!(!buttons.is_empty());
    let test = buttons.iter().position(|button| !button.category && button.target == "TEST");
    stage.act(Action::RecentWorld(test.expect("TEST floater")));
    Next
}

fn joined_again(stage: &mut Stage) -> Progress {
    if stage.session().state != State::WorldLoaded {
        return Wait;
    }
    assert_eq!(stage.client.page, Page::World);
    println!("Bevy world button joined TEST again");
    stage.client.connection = None;
    Done
}
