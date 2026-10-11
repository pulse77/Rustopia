//! Read-only generic-dialog exchange against the opt-in dialog fixture.
use super::{Connection, MediaConfig, State, interaction_probe::wait};
use std::{
    net::SocketAddr,
    path::Path,
    time::{Duration, Instant},
};
fn settle(connection: &mut Connection) -> Result<(), String> {
    let deadline = Instant::now() + Duration::from_millis(250);
    while Instant::now() < deadline {
        connection.poll();
        if let State::Failed(error) = &connection.session.state {
            return Err(error.clone());
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    Ok(())
}
pub fn run(endpoint: SocketAddr, items: Option<&Path>, config: MediaConfig) -> Result<(), String> {
    let mut connection = Connection::connect(endpoint, "DialogProbe", items, Some(config.clone()))?;
    wait(&mut connection, "dialog world selector", |s| {
        s.state == State::WorldSelectReady
    })?;
    connection.session.join_world("TEST")?;
    wait(&mut connection, "dialog spawn", |s| {
        s.state == State::WorldLoaded && s.inventory.ready && s.avatars.local().is_some()
    })?;
    connection.session.send_chat("/give 2 10")?;
    wait(&mut connection, "dialog Dirt", |s| {
        s.inventory.quantity(2) == 10
    })?;
    connection.session.inventory.select(2);
    for (action, submit, quantity) in [
        ("drop", true, "3"),
        ("trash", false, "1"),
        ("trash", true, "4"),
        ("info", true, ""),
    ] {
        connection.session.hud_request(action)?;
        wait(&mut connection, "dialog open", |s| s.dialog.is_some())?;
        let dialog = connection.session.dialog.as_mut().unwrap();
        if dialog.name != format!("probe_{action}") {
            return Err("probe requires the read-only dialog fixture".into());
        }
        if action != "info" {
            dialog.inputs[0].value = quantity.into();
        }
        if action == "drop" {
            let res = crate::render::Resources::load(&config.assets)?;
            let mut renderer = crate::world_view::WorldRenderer::default();
            let s = &connection.session;
            let db = s.items.as_ref().unwrap();
            let world = s.world.as_ref().unwrap();
            renderer.load(world, db, &config.assets, &config.cache)?;
            renderer.load_inventory(&s.inventory, db, &config.assets, &config.cache)?;
            let hud = crate::world_hud::Hud {
                inventory_open: false,
                console_open: false,
                ..Default::default()
            };
            for (w, h) in [(1024, 768), (1536, 1152), (400, 800)] {
                let mut canvas = crate::render::Canvas::new(w, h);
                renderer.draw_with_hud(
                    &mut canvas,
                    &res,
                    world,
                    db,
                    &s.avatars,
                    &s.inventory,
                    &hud,
                    &[],
                );
                crate::dialog_view::draw(
                    &mut canvas,
                    &res,
                    s.dialog.as_ref().unwrap(),
                    &Default::default(),
                    0.,
                    |canvas, id, rect| renderer.draw_item(canvas, db, id, rect),
                );
                let output = config
                    .cache
                    .parent()
                    .unwrap()
                    .join(format!("dialog-world-{w}x{h}.png"));
                canvas.write_png(&output)?;
            }
        }
        connection.session.close_dialog(submit);
        settle(&mut connection)?;
        if connection.session.inventory.quantity(2) != 10 {
            return Err("read-only dialog fixture changed inventory".into());
        }
    }
    println!(
        "dialog-probe PASS Drop/Trash/Info forms, submit/cancel and authoritative inventory; fixture wording only"
    );
    Ok(())
}
