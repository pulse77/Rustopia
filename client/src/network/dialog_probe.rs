//! Authoritative inventory dialog exchange against a disposable test-authored fixture.
use super::{Connection, MediaConfig, State, interaction_probe::wait};
use std::{
    net::SocketAddr,
    path::Path,
    time::{Duration, Instant},
};
fn settle(c: &mut Connection) -> Result<(), String> {
    let deadline = Instant::now() + Duration::from_millis(250);
    while Instant::now() < deadline {
        c.poll();
        if let State::Failed(error) = &c.session.state {
            return Err(error.clone());
        }
        if c.session.state == State::Disconnected {
            return Err("dialog probe disconnected".into());
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    Ok(())
}
fn open(c: &mut Connection, action: &str) -> Result<(), String> {
    c.session.inventory.select(2);
    c.session.hud_request(action)?;
    wait(c, "inventory fixture dialog", |s| {
        s.dialog
            .as_ref()
            .is_some_and(|d| d.name == format!("probe_{action}"))
    })
}
fn quantity(c: &Connection, expected: u8, objects: usize) -> Result<(), String> {
    if c.session.inventory.quantity(2) != expected
        || c.session.world.as_ref().unwrap().objects.len() != objects
    {
        return Err(format!(
            "inventory/object mismatch: expected {expected} and {objects}"
        ));
    }
    Ok(())
}
fn raw(c: &mut Connection, text: &str) -> Result<(), String> {
    c.host
        .peer_mut(c.peer)
        .send(
            0,
            &rusty_enet::Packet::reliable(super::wire::text_packet(2, text)),
        )
        .map_err(|e| e.to_string())
}
fn submit_count(c: &mut Connection, value: &str) {
    c.session.dialog.as_mut().unwrap().inputs[0].value = value.into();
    c.session.close_dialog(true);
}
fn rejected(c: &mut Connection) -> Result<(), String> {
    wait(c, "invalid inventory dialog rejected", |s| {
        s.server_message
            .as_ref()
            .is_some_and(|m| m.contains("fixture rejected:"))
    })
}
fn render(c: &Connection, config: &MediaConfig) -> Result<(), String> {
    let res = crate::render::Resources::load(&config.assets)?;
    let mut renderer = crate::world_view::WorldRenderer::default();
    let s = &c.session;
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
        canvas.write_png(
            &config
                .cache
                .parent()
                .unwrap()
                .join(format!("dialog-world-{w}x{h}.png")),
        )?;
    }
    Ok(())
}
pub fn run(endpoint: SocketAddr, items: Option<&Path>, config: MediaConfig) -> Result<(), String> {
    let mut c = Connection::connect(endpoint, "DialogProbe", items, Some(config.clone()))?;
    wait(&mut c, "dialog selector", |s| {
        s.state == State::WorldSelectReady
    })?;
    c.session.join_world("TEST")?;
    wait(&mut c, "dialog spawn", |s| {
        s.state == State::WorldLoaded && s.inventory.ready && s.avatars.local().is_some()
    })?;
    if !c.session.world.as_ref().unwrap().objects.is_empty()
        || c.session.world.as_ref().unwrap().world_lock.is_some()
    {
        return Err("dialog probe requires a fresh disposable unlocked TEST fixture".into());
    }
    c.session.send_chat("/give 2 10")?;
    wait(&mut c, "dialog Dirt", |s| s.inventory.quantity(2) == 10)?;
    open(&mut c, "drop")?;
    render(&c, &config)?;
    let first_response = c.session.dialog.as_ref().unwrap().response();
    submit_count(&mut c, "3");
    quantity(&c, 10, 0)?; // No prediction before server receipt.
    wait(&mut c, "authoritative drop", |s| {
        s.inventory.quantity(2) == 7 && s.world.as_ref().unwrap().objects.len() == 1
    })?;
    let object = &c.session.world.as_ref().unwrap().objects[0];
    if object.item != 2 || object.amount != 3 || object.x != 1640. || object.y != 776. {
        return Err("drop item/amount/right-facing position mismatch".into());
    }
    open(&mut c, "trash")?;
    c.session.close_dialog(false);
    settle(&mut c)?;
    quantity(&c, 7, 1)?;
    open(&mut c, "trash")?;
    submit_count(&mut c, "4");
    wait(&mut c, "trash confirmation", |s| {
        s.dialog
            .as_ref()
            .is_some_and(|d| d.name == "probe_trash_confirm")
    })?;
    quantity(&c, 7, 1)?;
    c.session.close_dialog(false);
    settle(&mut c)?;
    quantity(&c, 7, 1)?;
    open(&mut c, "trash")?;
    submit_count(&mut c, "4");
    wait(&mut c, "trash confirmation", |s| {
        s.dialog
            .as_ref()
            .is_some_and(|d| d.name == "probe_trash_confirm")
    })?;
    quantity(&c, 7, 1)?;
    c.session.close_dialog(true);
    quantity(&c, 7, 1)?;
    wait(&mut c, "authoritative trash", |s| {
        s.inventory.quantity(2) == 3
    })?;
    quantity(&c, 3, 1)?;
    open(&mut c, "info")?;
    let button = c
        .session
        .dialog
        .as_ref()
        .unwrap()
        .records
        .iter()
        .position(|r| matches!(r, crate::dialog::Record::Button { name, .. } if name == "ack_info"))
        .ok_or("fixture Info custom button missing")?;
    if !c.session.click_dialog_button(button) {
        return Err("fixture Info custom button did not submit".into());
    }
    settle(&mut c)?;
    quantity(&c, 3, 1)?;
    for value in ["0", "-1", "4", "201", "abc", "999"] {
        open(&mut c, "drop")?;
        c.session.server_message = None;
        submit_count(&mut c, value);
        rejected(&mut c)?;
        quantity(&c, 3, 1)?;
    }
    c.session.server_message = None;
    raw(&mut c, &first_response)?;
    rejected(&mut c)?;
    quantity(&c, 3, 1)?;
    // Inventory changed after the form opened: same item/count cannot authorize stale mutation.
    open(&mut c, "drop")?;
    c.session.send_chat("/give 2 1")?;
    wait(&mut c, "changed open inventory", |s| {
        s.inventory.quantity(2) == 4
    })?;
    c.session.server_message = None;
    submit_count(&mut c, "1");
    rejected(&mut c)?;
    quantity(&c, 4, 1)?;
    // Recheck at second-stage Trash confirmation too.
    open(&mut c, "trash")?;
    submit_count(&mut c, "1");
    wait(&mut c, "stale trash confirmation", |s| {
        s.dialog
            .as_ref()
            .is_some_and(|d| d.name == "probe_trash_confirm")
    })?;
    c.session.send_chat("/give 2 1")?;
    wait(&mut c, "changed confirm inventory", |s| {
        s.inventory.quantity(2) == 5
    })?;
    c.session.server_message = None;
    c.session.close_dialog(true);
    rejected(&mut c)?;
    quantity(&c, 5, 1)?;
    // Guest lock protection uses the copied listener's authoritative permission checks.
    let mut guest = Connection::connect(endpoint, "DialogGuest", items, Some(config))?;
    wait(&mut guest, "guest selector", |s| {
        s.state == State::WorldSelectReady
    })?;
    guest.session.join_world("TEST")?;
    wait(&mut guest, "guest spawn", |s| {
        s.state == State::WorldLoaded && s.inventory.ready && s.avatars.local().is_some()
    })?;
    c.session.send_chat("/give 242 1")?;
    wait(&mut c, "owner lock", |s| s.inventory.quantity(242) == 1)?;
    c.session.inventory.select(242);
    if !c.session.edit_tile([49, 23])? {
        return Err("lock placement throttled".into());
    }
    wait(&mut c, "lock placed", |s| {
        s.world.as_ref().unwrap().world_lock == Some(2349)
    })?;
    wait(&mut guest, "guest lock", |s| {
        s.world.as_ref().unwrap().world_lock == Some(2349)
    })?;
    guest.session.send_chat("/give 2 2")?;
    wait(&mut guest, "guest inventory", |s| {
        s.inventory.quantity(2) == 2
    })?;
    open(&mut guest, "drop")?;
    guest.session.server_message = None;
    submit_count(&mut guest, "1");
    wait(&mut guest, "protected drop denied", |s| {
        s.server_message
            .as_ref()
            .is_some_and(|m| m.contains("REJECT drop: locked tile"))
    })?;
    quantity(&guest, 2, 1)?;
    // Real movement wire flags select the final left-facing throw.
    let mut movement = crate::interaction::request(0, 0, [1600., 768.], [0, 0]);
    movement[16..20].copy_from_slice(&0x10u32.to_le_bytes());
    c.host
        .peer_mut(c.peer)
        .send(0, &rusty_enet::Packet::reliable(movement))
        .map_err(|e| e.to_string())?;
    // Full-stack drop removes selection only once inventory confirms it.
    open(&mut c, "drop")?;
    submit_count(&mut c, "5");
    quantity(&c, 5, 1)?;
    wait(&mut c, "full-stack drop", |s| {
        s.inventory.quantity(2) == 0 && s.world.as_ref().unwrap().objects.len() == 2
    })?;
    if !c
        .session
        .world
        .as_ref()
        .unwrap()
        .objects
        .iter()
        .any(|o| o.item == 2 && o.amount == 5 && o.x == 1576. && o.y == 776.)
    {
        return Err("left-facing drop position mismatch".into());
    }
    if c.session.inventory.selected == 2 {
        return Err("removed stack remained selected".into());
    }
    println!(
        "dialog-probe PASS authoritative Drop/Trash/Info, confirmations/cancel, invalid counts, replay, stale inventory, permissions and full-stack removal; test-authored fixture semantics, native parity unverified"
    );
    Ok(())
}
