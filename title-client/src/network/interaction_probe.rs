//! Destructive interaction validation runs only against an isolated TEST fixture.
use super::{Connection, State};
use std::time::{Duration, Instant};

fn wait(
    connection: &mut Connection,
    label: &str,
    predicate: impl Fn(&super::session::Session) -> bool,
) -> Result<(), String> {
    let deadline = Instant::now() + Duration::from_secs(8);
    loop {
        connection.poll();
        if let State::Failed(error) = &connection.session.state {
            return Err(error.clone());
        }
        if connection.session.state == State::Disconnected {
            return Err(format!("disconnected during {label}"));
        }
        if predicate(&connection.session) {
            return Ok(());
        }
        if Instant::now() >= deadline {
            return Err(format!("interaction probe timed out: {label}"));
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}

pub fn run(connection: &mut Connection) -> Result<(), String> {
    wait(connection, "inventory and local spawn", |s| {
        s.inventory.ready && s.avatars.local().is_some()
    })?;
    let s = &connection.session;
    let world = s.world.as_ref().ok_or("missing interaction world")?;
    if world.name != b"TEST"
        || world.width != 100
        || world.height != 60
        || world.tiles[2549].foreground != 2
        || world.tiles[2449].foreground != 0
        || s.inventory.quantity(2) != 0
        || s.inventory.quantity(18) != 1
    {
        return Err("interaction probe requires a fresh isolated TEST fixture".into());
    }
    if !connection.session.edit_tile([49, 25])? {
        return Err("punch request was not queued".into());
    }
    // No client prediction: the old solid remains until the server replies.
    if connection.session.world.as_ref().unwrap().tiles[2549].foreground != 2 {
        return Err("punch request changed world before reply".into());
    }
    wait(connection, "server break and dropped object", |s| {
        s.world
            .as_ref()
            .is_some_and(|w| w.tiles[2549].foreground == 0 && w.objects.iter().any(|o| o.item == 2))
    })?;
    let deadline = Instant::now() + Duration::from_secs(6);
    while connection.session.inventory.quantity(2) == 0 {
        connection.poll();
        let player = connection
            .session
            .avatars
            .local()
            .ok_or("local avatar lost")?;
        // Walk into the broken cell; native pickup requires collider overlap.
        let left = player.position[0] > 1577.;
        connection.move_players(
            crate::avatar::Input {
                left,
                ..Default::default()
            },
            0.017,
        );
        if let State::Failed(error) = &connection.session.state {
            return Err(error.clone());
        }
        if Instant::now() >= deadline {
            return Err("interaction probe failed movement/pickup".into());
        }
        std::thread::sleep(Duration::from_millis(17));
    }
    wait(connection, "pickup object removal", |s| {
        s.world.as_ref().is_some_and(|w| w.objects.is_empty())
    })?;
    if connection.session.inventory.quantity(2) != 1 {
        return Err("pickup amount was not exactly one".into());
    }
    for _ in 0..20 {
        connection.poll();
        connection.move_players(Default::default(), 0.017);
        std::thread::sleep(Duration::from_millis(17));
    }
    if !connection.session.inventory.select(2) {
        return Err("collected dirt was not selectable".into());
    }
    if !connection.session.edit_tile([49, 24])? {
        return Err("place request was not queued".into());
    }
    if connection.session.inventory.quantity(2) != 1 {
        return Err("placement predicted inventory debit".into());
    }
    wait(
        connection,
        "authoritative placement and inventory debit",
        |s| {
            s.inventory.quantity(2) == 0
                && s.world
                    .as_ref()
                    .is_some_and(|w| w.tiles[2449].foreground == 2)
        },
    )?;
    println!(
        "interaction-loop PASS break -> walk -> pickup -> select -> place; server-authoritative tile/inventory, no duplicate pickup count (reconstruction-only fixture validation)"
    );
    Ok(())
}
