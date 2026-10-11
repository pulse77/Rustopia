//! Deterministic movement over server-delivered, opt-in door fixture maps.
use super::{Connection, MediaConfig, State, interaction_probe::wait};
use crate::avatar::Input;
use std::{net::SocketAddr, path::Path};

pub fn run(endpoint: SocketAddr, items: Option<&Path>, config: MediaConfig) -> Result<(), String> {
    let mut connection = Connection::connect(endpoint, "DoorProbe", items, Some(config))?;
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
        {
            return Err(
                "door probe requires the isolated door fixture, not a normal server".into(),
            );
        }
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
    connection.session.leave_world()?;
    wait(&mut connection, "door leave", |s| {
        s.state == State::WorldSelectReady
    })?;
    println!(
        "door-probe PASS denied/owner/access/public/unowned maps, VIP own permissions and closed Steam Door"
    );
    Ok(())
}
