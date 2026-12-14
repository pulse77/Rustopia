//! Deterministic movement over server-delivered, opt-in door fixture maps.
use super::{Connection, MediaConfig, State, interaction_probe::wait};
use crate::avatar::Input;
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
fn mode(connection: &mut Connection, name: &str) -> Result<(), String> {
    connection.session.send_chat(&format!("/doors {name}"))?;
    wait(connection, "door mode selector", |s| {
        s.state == State::WorldSelectReady
    })?;
    connection.session.join_world("TEST")?;
    wait(connection, "door mode spawn", |s| {
        s.state == State::WorldLoaded && s.inventory.ready && s.avatars.local().is_some()
    })
}
fn near_vent(connection: &mut Connection) -> Result<(), String> {
    // Real elapsed polling delivers movement before the fixture's reach check.
    for _ in 0..40 {
        connection.move_players(
            Input {
                right: true,
                ..Default::default()
            },
            1. / 60.,
        );
        connection.poll();
        std::thread::sleep(Duration::from_millis(17));
    }
    connection.move_players(Default::default(), 0.);
    settle(connection)
}
fn outsider_stop(connection: &Connection, expected: f32) -> Result<(), String> {
    let s = &connection.session;
    let mut actor = s.avatars.local().unwrap().clone();
    actor.user_id = Some(90001);
    actor.position = [1600., 770.];
    actor.velocity = [0., 0.];
    for frame in 0..300 {
        actor.step(
            Input {
                right: true,
                ..Default::default()
            },
            s.world.as_ref().unwrap(),
            s.items.as_ref().unwrap(),
            1. / 60.,
            Duration::from_secs_f32(frame as f32 / 60.),
        )?;
    }
    if (actor.position[0] - expected).abs() > 1. {
        return Err(format!(
            "outsider expected {expected}, got {:?}",
            actor.position
        ));
    }
    Ok(())
}
fn capture(connection: &Connection, config: &MediaConfig) -> Result<(), String> {
    let res = crate::render::Resources::load(&config.assets)?;
    let s = &connection.session;
    let db = s.items.as_ref().unwrap();
    let dialog = s.dialog.as_ref().unwrap();
    let mut renderer = crate::world_view::WorldRenderer::default();
    for record in &dialog.records {
        if let crate::dialog::Record::Label { icon: Some(id), .. } = record {
            renderer.load_item(*id, db, &config.assets, &config.cache)?;
        }
    }
    for (w, h) in [(1024, 768), (1536, 1152), (400, 800), (800, 400)] {
        let mut canvas = crate::render::Canvas::new(w, h);
        canvas.fill([88, 208, 230, 255]);
        crate::dialog_view::draw(
            &mut canvas,
            &res,
            dialog,
            &Default::default(),
            0.,
            |c, id, r| renderer.draw_item(c, db, id, r),
        );
        let output = config
            .cache
            .parent()
            .ok_or("door probe cache needs parent")?
            .join(format!("door-wrench-{w}x{h}.png"));
        canvas.write_png(&output)?;
    }
    Ok(())
}
fn permissions(connection: &mut Connection, mode: &str) -> Result<(), String> {
    let quantity = connection.session.inventory.quantity(2);
    connection.session.send_chat("/give 2 2")?;
    wait(connection, "permission probe inventory", |s| {
        s.inventory.quantity(2) == quantity + 2
    })?;
    connection.session.inventory.select(2);
    let allowed = matches!(mode, "owner" | "access" | "unowned");
    if allowed {
        if !connection.session.edit_tile([49, 24])? {
            return Err("authorized placement not queued".into());
        }
        wait(connection, "authorized placement", |s| {
            s.world.as_ref().unwrap().tiles[2449].foreground == 2
                && s.inventory.quantity(2) == quantity + 1
        })?;
        settle(connection)?;
        connection.session.inventory.select(18);
        if !connection.session.edit_tile([49, 24])? {
            return Err("authorized punch not queued".into());
        }
        wait(connection, "authorized tile damage", |s| {
            s.world.as_ref().unwrap().tiles[2449].damage.amount > 0
        })?;
    } else {
        // Public door tiles grant passage, not permission to build under a private lock.
        for id in [2, 18] {
            connection.session.inventory.select(id);
            let result = connection.session.edit_tile([49, 24]);
            if !result.is_err_and(|error| error.contains("do not have access"))
                || connection.session.take_outgoing().is_some()
                || connection
                    .session
                    .avatars
                    .local()
                    .unwrap()
                    .pose
                    .interaction
                    .is_some()
            {
                return Err(format!("unauthorized {mode} item {id} queued an action"));
            }
        }
        settle(connection)?;
        let s = &connection.session;
        if s.inventory.quantity(2) != quantity + 2
            || s.world.as_ref().unwrap().tiles[2449].foreground != 0
        {
            return Err("denied action changed map or inventory".into());
        }
        // Deliberately bypass the client permission guard. The server must bind authority
        // to the connection, even when the packet impersonates lock owner999.
        for id in [2, 18, 3, 1404] {
            connection.session.server_message = None;
            let mut packet = crate::interaction::request(3, id, [1600., 768.], [49, 24]);
            packet[8..12].copy_from_slice(&999i32.to_le_bytes());
            connection
                .host
                .peer_mut(connection.peer)
                .send(0, &rusty_enet::Packet::reliable(packet))
                .map_err(|error| format!("forged permission probe send: {error}"))?;
            wait(connection, "server rejection of forged edit", |s| {
                s.server_message
                    .as_ref()
                    .is_some_and(|message| message.contains("do not have access"))
            })?;
            let world = connection.session.world.as_ref().unwrap();
            if world.tiles[2449].foreground != 0
                || world.tiles[2449].damage.amount != 0
                || connection.session.inventory.quantity(2) != quantity + 2
            {
                return Err("forged edit changed protected state".into());
            }
        }
        println!("world-permissions {mode} PASS server rejects forged owner packets");
    }
    println!("world-permissions {mode} PASS build/break allowed={allowed}");
    Ok(())
}
fn wrench(connection: &mut Connection, config: &MediaConfig) -> Result<(), String> {
    mode(connection, "owner")?;
    near_vent(connection)?;
    connection.session.inventory.select(32);
    outsider_stop(connection, 1708.)?;
    for (submit, checked) in [(false, true), (true, true), (true, false)] {
        if !connection.session.edit_tile([54, 24])? {
            return Err("wrench request not queued".into());
        }
        wait(connection, "door checkbox", |s| s.dialog.is_some())?;
        let before = connection.session.world.as_ref().unwrap().tiles[2454].flags;
        let dialog = connection.session.dialog.as_mut().unwrap();
        if dialog.name != "door_edit"
            || dialog.checkboxes.len() != 1
            || dialog.checkboxes[0].name != "public"
            || dialog.checkboxes[0].checked != (before & 0x80 != 0)
        {
            return Err("unexpected door dialog".into());
        }
        dialog.checkboxes[0].checked = checked;
        if !submit {
            capture(connection, config)?;
        }
        connection.session.close_dialog(submit);
        if connection.session.world.as_ref().unwrap().tiles[2454].flags != before {
            return Err("door public state predicted before server reply".into());
        }
        if submit {
            wait(connection, "confirmed door public update", |s| {
                (s.world.as_ref().unwrap().tiles[2454].flags & 0x80 != 0) == checked
            })?;
        }
        settle(connection)?;
        outsider_stop(connection, if submit && checked { 1836. } else { 1708. })?;
    }
    mode(connection, "denied")?;
    near_vent(connection)?;
    connection.session.inventory.select(32);
    connection.session.server_message = None;
    if !connection.session.edit_tile([54, 24])? {
        return Err("denied wrench request not queued".into());
    }
    wait(connection, "locked wrench refusal", |s| {
        s.server_message
            .as_ref()
            .is_some_and(|text| text.contains("do not have access"))
    })?;
    if connection.session.dialog.is_some() {
        return Err("unauthorized wrench opened editable dialog".into());
    }
    println!(
        "door-wrench PASS checkbox/Save/Cancel, subtype5 confirmation, outsider blocks/pass-through and unauthorized wrench refusal"
    );
    Ok(())
}

pub fn run(endpoint: SocketAddr, items: Option<&Path>, config: MediaConfig) -> Result<(), String> {
    let mut connection = Connection::connect(endpoint, "DoorProbe", items, Some(config.clone()))?;
    wait(&mut connection, "door selector", |s| {
        s.state == State::WorldSelectReady
    })?;
    connection.session.join_world("TEST")?;
    wait(&mut connection, "initial door spawn", |s| {
        s.state == State::WorldLoaded && s.inventory.ready && s.avatars.local().is_some()
    })?;
    for (mode, stop) in [
        ("denied", 1708.),
        ("unowned", 2092.),
        ("access", 2092.),
        ("owner", 2348.),
        ("public", 2348.),
    ] {
        // Mode switching changes only the copied server's in-memory fixture.
        connection.session.send_chat(&format!("/doors {mode}"))?;
        wait(&mut connection, "door mode selector", |s| {
            s.state == State::WorldSelectReady
        })?;
        connection.session.join_world("TEST")?;
        wait(&mut connection, "door spawn", |s| {
            s.state == State::WorldLoaded && s.inventory.ready && s.avatars.local().is_some()
        })?;
        let s = &connection.session;
        let p = s.avatars.local().unwrap();
        let world = s.world.as_ref().unwrap();
        if p.user_id != Some(p.net_id + 700)
            || world.tiles[2454].foreground != 2810
            || world.tiles[2466].foreground != 3798
            || (world.world_lock.is_some() != (mode != "unowned"))
            || world.tiles[2454].parent != 0
        {
            return Err(
                "door probe requires the isolated door fixture, not a normal server".into(),
            );
        }
        permissions(&mut connection, mode)?;
        for _ in 0..300 {
            connection.move_players(
                Input {
                    right: true,
                    ..Default::default()
                },
                1. / 60.,
            );
            connection.poll();
            if let State::Failed(error) = &connection.session.state {
                return Err(error.clone());
            }
        }
        let p = connection
            .session
            .avatars
            .local()
            .ok_or("door avatar lost")?;
        if (p.position[0] - stop).abs() > 6. || (p.position[1] - 770.).abs() > 1. {
            return Err(format!(
                "door {mode}: expected wall near {stop},770; got {:?}",
                p.position
            ));
        }
        println!(
            "door-probe {mode} PASS userID={:?} netID={} position={:?}",
            p.user_id, p.net_id, p.position
        );
    }
    wrench(&mut connection, &config)?;
    connection.session.leave_world()?;
    wait(&mut connection, "door leave", |s| {
        s.state == State::WorldSelectReady
    })?;
    println!(
        "door-probe PASS denied/owner/access/public/unowned maps, VIP own permissions and closed Steam Door"
    );
    Ok(())
}
