//! Runs destructive hazard checks only against a fresh isolated TEST fixture.
use super::{Connection, State};
use std::time::{Duration, Instant};
fn wait(
    c: &mut Connection,
    label: &str,
    predicate: impl Fn(&super::session::Session) -> bool,
) -> Result<(), String> {
    let deadline = Instant::now() + Duration::from_secs(8);
    loop {
        c.poll();
        if let State::Failed(error) = &c.session.state {
            return Err(error.clone());
        }
        if predicate(&c.session) {
            return Ok(());
        }
        if Instant::now() >= deadline {
            return Err(format!("hazard probe timed out: {label}"));
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}
fn walk_until(
    c: &mut Connection,
    left: bool,
    label: &str,
    predicate: impl Fn(&super::session::Session) -> bool,
) -> Result<(), String> {
    let deadline = Instant::now() + Duration::from_secs(6);
    loop {
        c.poll();
        c.move_players(
            crate::avatar::Input {
                left,
                right: !left,
                ..Default::default()
            },
            0.017,
        );
        if let State::Failed(error) = &c.session.state {
            return Err(error.clone());
        }
        if predicate(&c.session) {
            return Ok(());
        }
        if Instant::now() >= deadline {
            return Err(format!("hazard walk timed out: {label}"));
        }
        std::thread::sleep(Duration::from_millis(17));
    }
}
fn respawn_wait(c: &mut Connection) -> Result<(), String> {
    let before = c.session.avatars.local().ok_or("missing player")?.position;
    let deadline = Instant::now() + Duration::from_secs(6);
    loop {
        c.poll();
        let p = c.session.avatars.local().ok_or("lost player")?;
        if !p.dead && !p.frozen {
            if (p.position[0] - 1600.).abs() > 1. || (p.position[1] - 768.).abs() > 1. {
                return Err("wrong server respawn position".into());
            }
            return Ok(());
        }
        if p.position != before {
            return Err("dead player moved before server correction/unfreeze".into());
        }
        c.move_players(
            crate::avatar::Input {
                right: true,
                jump: true,
                ..Default::default()
            },
            0.017,
        );
        if Instant::now() >= deadline {
            return Err("server respawn timed out".into());
        }
        std::thread::sleep(Duration::from_millis(17));
    }
}
pub fn run(c: &mut Connection) -> Result<(), String> {
    wait(c, "spawn", |s| {
        s.inventory.ready && s.avatars.local().is_some()
    })?;
    if c.session.world.as_ref().ok_or("missing world")?.tiles[2449].foreground != 0 {
        return Err("hazard probe requires fresh TEST".into());
    }
    c.session.send_chat("/give 4 1")?;
    wait(c, "lava inventory", |s| s.inventory.quantity(4) == 1)?;
    c.session.inventory.select(4);
    if !c.session.edit_tile([49, 24])? {
        return Err("lava placement not queued".into());
    }
    wait(c, "lava tile", |s| {
        s.world
            .as_ref()
            .is_some_and(|w| w.tiles[2449].foreground == 4)
    })?;
    walk_until(c, true, "lava contact", |s| {
        s.avatars.local().is_some_and(|p| p.hurt_flash > 0.)
    })?;
    let p = c.session.avatars.local().unwrap();
    if p.dead || p.velocity[0] <= 0. || !p.pending_sounds.iter().any(|s| s == "audio/burn.wav") {
        return Err("lava did not reflect/burn without local death".into());
    }
    println!("lava contact PASS knockback, hurt tint, burn event; no invented local health");
    c.session.send_chat("/give 162 1")?;
    wait(c, "death spikes inventory", |s| {
        s.inventory.quantity(162) == 1
    })?;
    c.session.inventory.select(162);
    let deadline = Instant::now() + Duration::from_secs(2);
    while !c.session.edit_tile([51, 24])? {
        if Instant::now() >= deadline {
            return Err("death spikes placement not queued".into());
        }
        std::thread::sleep(Duration::from_millis(10));
        c.poll();
    }
    wait(c, "spikes tile", |s| {
        s.world
            .as_ref()
            .is_some_and(|w| w.tiles[2451].foreground == 162)
    })?;
    walk_until(c, false, "lethal contact", |s| {
        s.avatars
            .local()
            .is_some_and(|p| p.dead && p.freeze_state == 2)
    })?;
    respawn_wait(c)?;
    println!(
        "lethal contact PASS death request -> freeze2/killed -> position correction -> unfreeze0"
    );
    c.session.hud_request("respawn")?;
    wait(c, "manual respawn death", |s| {
        s.avatars
            .local()
            .is_some_and(|p| p.dead && p.freeze_state == 2)
    })?;
    respawn_wait(c)?;
    println!(
        "hazard-loop PASS lava hurt, spikes death, server respawn and menu respawn; reconstruction/private fixture only"
    );
    Ok(())
}
