//! Destructive interaction validation runs only against an isolated TEST fixture.
use super::{Connection, State};
use std::time::{Duration, Instant};

pub(super) fn wait(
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

fn captured_request_routes(connection: &mut Connection) -> Result<(), String> {
    for action in ["friends", "gem_store"] {
        connection.session.hud_request(action)?;
    }
    connection.session.inventory.select(32);
    for tile in [None, Some([49, 24])] {
        let deadline = Instant::now() + Duration::from_secs(2);
        loop {
            connection.poll();
            let queued = match tile {
                Some(tile) => connection.session.edit_tile(tile)?,
                None => connection.session.wrench_self()?,
            };
            if queued {
                break;
            }
            if Instant::now() >= deadline {
                return Err("wrench request cooldown did not elapse".into());
            }
            std::thread::sleep(Duration::from_millis(10));
        }
    }
    for id in [242, 1404] {
        connection.session.send_chat(&format!("/give {id} 1"))?;
        wait(connection, "special item inventory", |s| {
            s.inventory.quantity(id) == 1
        })?;
        connection.session.inventory.select(id);
        let revision = connection.session.scene_revision;
        let deadline = Instant::now() + Duration::from_secs(2);
        loop {
            connection.poll();
            if connection.session.edit_tile([49, 23])? {
                break;
            }
            if Instant::now() >= deadline {
                return Err("special request cooldown did not elapse".into());
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        if connection.session.inventory.quantity(id) != 1
            || connection.session.scene_revision != revision
        {
            return Err("special request predicted an inventory/world update".into());
        }
        connection.poll();
    }
    // This fixture rejects the special requests; its log verifies delivery, not a dialog.
    let settle = Instant::now() + Duration::from_millis(200);
    while Instant::now() < settle {
        connection.poll();
        std::thread::sleep(Duration::from_millis(10));
    }
    println!(
        "captured-request-routes PASS self/tile wrench, friends, gem store, World Lock and Door Mover; replies/dialogs remain pending"
    );
    Ok(())
}

/// Only run against a fresh isolated private TEST fixture with seed support.
pub fn run_seeds(connection: &mut Connection) -> Result<(), String> {
    wait(connection, "seed probe spawn", |s| {
        s.inventory.ready && s.avatars.local().is_some()
    })?;
    let duration = connection
        .session
        .items
        .as_ref()
        .ok_or("missing items")?
        .records[3]
        .grow_time;
    if duration == 0 || duration > 120 {
        return Err("seed probe requires Dirt Seed duration1..120 seconds".into());
    }
    connection.session.send_chat("/give 3 2")?;
    wait(connection, "give dirt seeds", |s| {
        s.inventory.quantity(3) == 2
    })?;
    connection.session.inventory.select(3);
    if !connection.session.edit_tile([49, 24])? {
        return Err("seed request not queued".into());
    }
    if connection
        .session
        .avatars
        .local()
        .unwrap()
        .pose
        .interaction
        .is_some()
        || !connection
            .session
            .avatars
            .effects
            .seed_flights()
            .any(|flight| flight.item == 3)
    {
        return Err("seed planting did not start its flying sprite".into());
    }
    if connection.session.inventory.quantity(3) != 2
        || connection.session.world.as_ref().unwrap().tiles[2449].foreground != 0
    {
        return Err("seed request predicted state before reply".into());
    }
    wait(connection, "confirmed seed planting", |s| {
        s.inventory.quantity(3) == 1
            && s.world.as_ref().is_some_and(|w| {
                matches!(w.tiles[2449].extra, Some(crate::world::TileExtra::Tree(_)))
            })
    })?;
    let started = Instant::now();
    while started.elapsed() < Duration::from_millis(2200) {
        connection.poll();
        connection.move_players(Default::default(), 0.01);
        std::thread::sleep(Duration::from_millis(10));
    }
    if connection
        .session
        .avatars
        .effects
        .seed_flights()
        .next()
        .is_some()
    {
        return Err("seed flying sprite did not finish".into());
    }
    println!("seed animation PASS flying sprite -> arrival fade; no extended build hand");
    connection.session.leave_world()?;
    wait(connection, "seed leave", |s| {
        s.state == State::WorldSelectReady
    })?;
    connection.session.join_world("TEST")?;
    wait(connection, "seed rejoin", |s| {
        s.state == State::WorldLoaded && s.avatars.local().is_some()
    })?;
    let Some(crate::world::TileExtra::Tree(tree)) =
        &connection.session.world.as_ref().unwrap().tiles[2449].extra
    else {
        return Err("tree lost on rejoin".into());
    };
    if tree.elapsed < 2 || tree.fruit_count != 3 {
        return Err("tree age/fruit not preserved on rejoin".into());
    }
    println!("seed planting/rejoin PASS; waiting for catalog growth duration{duration}s");
    let deadline = Instant::now() + Duration::from_secs(duration as u64 + 5);
    loop {
        connection.poll();
        if let State::Failed(error) = &connection.session.state {
            return Err(error.clone());
        }
        let ready = connection.session.world.as_ref().is_some_and(|w| {
            matches!(&w.tiles[2449].extra, Some(crate::world::TileExtra::Tree(tree)) if tree.elapsed >= duration)
        });
        if ready {
            break;
        }
        if Instant::now() >= deadline {
            return Err("seed maturity timed out".into());
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    connection.session.inventory.select(18);
    if !connection.session.edit_tile([49, 24])? {
        return Err("harvest request not queued".into());
    }
    wait(connection, "harvest removal and rewards", |s| {
        s.world.as_ref().is_some_and(|w| {
            w.tiles[2449].foreground == 0
                && w.objects.iter().any(|o| o.item == 2 && o.amount == 3)
                && w.objects.iter().any(|o| o.item == 3 && o.amount == 1)
        })
    })?;
    let pickup_deadline = Instant::now() + Duration::from_secs(6);
    while connection.session.inventory.quantity(2) != 3
        || connection.session.inventory.quantity(3) != 2
    {
        connection.poll();
        let left = connection
            .session
            .avatars
            .local()
            .ok_or("lost local player")?
            .position[0]
            > 1577.;
        connection.move_players(
            crate::avatar::Input {
                left,
                ..Default::default()
            },
            0.017,
        );
        if Instant::now() >= pickup_deadline {
            return Err("seed reward movement/pickup timed out".into());
        }
        std::thread::sleep(Duration::from_millis(17));
    }
    wait(connection, "seed rewards inventory", |s| {
        s.inventory.quantity(2) == 3
            && s.inventory.quantity(3) == 2
            && s.world.as_ref().is_some_and(|w| w.objects.is_empty())
    })?;
    println!(
        "seed-loop PASS give -> plant -> rejoin -> natural growth -> harvest -> collect; private fixture rules"
    );
    Ok(())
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
    captured_request_routes(connection)?;
    Ok(())
}
