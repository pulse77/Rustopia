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
    connection.session.send_chat("/help")?;
    wait(connection, "chat help command reply", |s| {
        s.console
            .iter()
            .any(|line| line.contains("Commands:") && line.contains("/help"))
    })?;
    connection.session.send_chat("ChatProbe hello")?;
    wait(connection, "chat broadcast reply", |s| {
        s.console
            .iter()
            .any(|line| line.contains(": ChatProbe hello"))
    })?;
    println!("chat: /help reply and message broadcast PASS");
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
    wait(connection, "first damage stage", |s| {
        s.world
            .as_ref()
            .is_some_and(|w| w.tiles[2549].damage.amount == 6)
    })?;
    if connection.session.world.as_ref().unwrap().tiles[2549].foreground != 2
        || !connection
            .session
            .world
            .as_ref()
            .unwrap()
            .objects
            .is_empty()
    {
        return Err("partial damage removed the block or created a drop".into());
    }
    for hit in 2..=3 {
        let deadline = Instant::now() + Duration::from_secs(2);
        loop {
            connection.poll();
            if connection.session.edit_tile([49, 25])? {
                break;
            }
            if Instant::now() >= deadline {
                return Err("punch cooldown did not elapse".into());
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        if hit == 2 {
            wait(connection, "second damage stage", |s| {
                s.world
                    .as_ref()
                    .is_some_and(|w| w.tiles[2549].damage.amount == 12)
            })?;
        }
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
        "interaction-loop PASS damage6 -> damage12 -> third-hit break -> walk -> pickup -> select -> place; server-authoritative tile/inventory, no duplicate pickup count (reconstruction-only fixture validation)"
    );
    Ok(())
}
