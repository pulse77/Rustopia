//! Disposable private TEST world: two real peers exercise ownership and forged requests.
use super::{Connection, MediaConfig, State, interaction_probe::wait};
use std::{net::SocketAddr, path::Path, time::Duration};

fn peer(
    endpoint: SocketAddr,
    items: Option<&Path>,
    config: MediaConfig,
    name: &str,
) -> Result<Connection, String> {
    let mut c = Connection::connect(endpoint, name, items, Some(config))?;
    wait(&mut c, "permissions selector", |s| {
        s.state == State::WorldSelectReady
    })?;
    c.session.join_world("TEST")?;
    wait(&mut c, "permissions spawn", |s| {
        s.state == State::WorldLoaded && s.inventory.ready && s.avatars.local().is_some()
    })?;
    Ok(c)
}
fn give(c: &mut Connection, id: u16, amount: u8) -> Result<(), String> {
    let before = c.session.inventory.quantity(id);
    c.session.send_chat(&format!("/give {id} {amount}"))?;
    wait(c, "permissions inventory", |s| {
        s.inventory.quantity(id) == before + amount
    })
}
fn settle(c: &mut Connection) {
    for _ in 0..25 {
        c.poll();
        std::thread::sleep(Duration::from_millis(10));
    }
}
fn raw(
    c: &mut Connection,
    subtype: u8,
    value: u32,
    tile: [i32; 2],
    actor: i32,
) -> Result<(), String> {
    let mut packet = crate::interaction::request(subtype, value, [1600., 768.], tile);
    packet[8..12].copy_from_slice(&actor.to_le_bytes());
    c.host
        .peer_mut(c.peer)
        .send(0, &rusty_enet::Packet::reliable(packet))
        .map_err(|error| error.to_string())?;
    Ok(())
}
fn change_access(owner: &mut Connection, access: &str, public: bool) -> Result<(), String> {
    settle(owner);
    owner.session.inventory.select(32);
    if !owner.session.edit_tile([49, 23])? {
        return Err("lock wrench not queued".into());
    }
    wait(owner, "lock access dialog", |s| {
        s.dialog
            .as_ref()
            .is_some_and(|d| d.name == "world_lock_edit")
    })?;
    let dialog = owner.session.dialog.as_mut().unwrap();
    dialog.inputs[0].value = access.into();
    dialog.checkboxes[0].checked = public;
    owner.session.server_message = None;
    owner.session.close_dialog(true);
    wait(owner, "lock permissions saved", |s| {
        s.server_message.as_deref() == Some("World permissions updated.")
    })
}
pub fn run(endpoint: SocketAddr, items: Option<&Path>, config: MediaConfig) -> Result<(), String> {
    let mut owner = peer(endpoint, items, config.clone(), "LockOwner")?;
    let mut guest = peer(endpoint, items, config, "LockGuest")?;
    if owner.session.world.as_ref().unwrap().world_lock.is_some() {
        return Err("permissions probe needs a fresh disposable unlocked TEST".into());
    }
    let owner_id = owner.session.avatars.local().unwrap().user_id.unwrap();
    let guest_id = guest.session.avatars.local().unwrap().user_id.unwrap();
    give(&mut owner, 242, 1)?;
    owner.session.inventory.select(242);
    if !owner.session.edit_tile([49, 23])? {
        return Err("world lock placement not queued".into());
    }
    wait(&mut owner, "owner lock confirmation", |s| {
        s.world.as_ref().unwrap().world_lock == Some(2349) && s.inventory.quantity(242) == 0
    })?;
    wait(&mut guest, "guest receives world lock", |s| {
        s.world.as_ref().unwrap().world_lock == Some(2349)
    })?;
    give(&mut guest, 2, 3)?;
    guest.session.server_message = None;
    guest.host.peer_mut(guest.peer).send(0, &rusty_enet::Packet::reliable(super::wire::text_packet(
        2, &format!("action|dialog_return\ndialog_name|world_lock_edit\ntilex|49|\ntiley|23|\naccess|{guest_id}\npublic|1\n"),
    ))).map_err(|e| e.to_string())?;
    wait(&mut guest, "forged access dialog rejected", |s| {
        s.server_message.as_deref() == Some("Lock change rejected.")
    })?;
    guest.session.inventory.select(2);
    if !guest
        .session
        .edit_tile([49, 24])
        .is_err_and(|e| e.contains("do not have access"))
    {
        return Err("guest client allowed protected placement".into());
    }
    for (id, tile) in [
        (2, [49, 24]),
        (18, [49, 25]),
        (3, [49, 24]),
        (14, [49, 24]),
        (1404, [49, 24]),
    ] {
        guest.session.server_message = None;
        raw(&mut guest, 3, id, tile, owner_id)?;
        wait(&mut guest, "server denies forged owner edit", |s| {
            s.server_message
                .as_ref()
                .is_some_and(|m| m.contains("do not have access"))
        })?;
        if guest.session.inventory.quantity(2) != 3
            || guest.session.world.as_ref().unwrap().tiles[2449].foreground != 0
        {
            return Err("forged request mutated protected state".into());
        }
    }
    give(&mut owner, 2, 1)?;
    owner.session.send_chat("/drop 2 1")?;
    wait(&mut owner, "owner drop", |s| {
        !s.world.as_ref().unwrap().objects.is_empty()
    })?;
    wait(&mut guest, "guest sees drop", |s| {
        !s.world.as_ref().unwrap().objects.is_empty()
    })?;
    let uid = guest.session.world.as_ref().unwrap().objects[0].uid;
    guest.session.server_message = None;
    raw(&mut guest, 11, uid, [0, 0], owner_id)?;
    wait(&mut guest, "server denies forged pickup", |s| {
        s.server_message
            .as_ref()
            .is_some_and(|m| m.contains("do not have access"))
    })?;
    if guest
        .session
        .world
        .as_ref()
        .unwrap()
        .objects
        .iter()
        .all(|o| o.uid != uid)
        || guest.session.inventory.quantity(2) != 3
    {
        return Err("denied pickup changed state".into());
    }
    change_access(&mut owner, &guest_id.to_string(), false)?;
    wait(&mut guest, "access grant broadcast", |s| {
        s.world
            .as_ref()
            .unwrap()
            .can_edit(2449, Some(guest_id))
            .unwrap_or(false)
    })?;
    guest.session.inventory.select(2);
    if !guest.session.edit_tile([49, 24])? {
        return Err("access user placement not queued".into());
    }
    wait(&mut guest, "access user placement confirmed", |s| {
        s.world.as_ref().unwrap().tiles[2449].foreground == 2 && s.inventory.quantity(2) == 2
    })?;
    settle(&mut guest);
    guest.session.inventory.select(18);
    if !guest.session.edit_tile([49, 24])? {
        return Err("access user punch not queued".into());
    }
    wait(&mut guest, "access user damage confirmed", |s| {
        s.world.as_ref().unwrap().tiles[2449].damage.amount > 0
    })?;
    settle(&mut guest);
    if !guest
        .session
        .edit_tile([49, 23])
        .is_err_and(|e| e.contains("Only the owner"))
    {
        return Err("access user could remove lock".into());
    }
    guest.session.server_message = None;
    raw(&mut guest, 3, 18, [49, 23], owner_id)?;
    wait(&mut guest, "server protects lock owner", |s| {
        s.server_message
            .as_ref()
            .is_some_and(|m| m.contains("do not have access"))
    })?;
    change_access(&mut owner, "", false)?;
    wait(&mut guest, "access revocation broadcast", |s| {
        !s.world
            .as_ref()
            .unwrap()
            .can_edit(2449, Some(guest_id))
            .unwrap_or(true)
    })?;
    change_access(&mut owner, "", true)?;
    wait(&mut guest, "public lock broadcast", |s| {
        s.world
            .as_ref()
            .unwrap()
            .can_edit(2449, Some(guest_id))
            .unwrap_or(false)
    })?;
    raw(&mut guest, 11, uid, [0, 0], owner_id)?;
    wait(&mut guest, "public pickup confirmed", |s| {
        s.world
            .as_ref()
            .unwrap()
            .objects
            .iter()
            .all(|o| o.uid != uid)
            && s.inventory.quantity(2) == 3
    })?;
    settle(&mut owner);
    owner.session.inventory.select(18);
    if !owner.session.edit_tile([49, 23])? {
        return Err("owner lock removal not queued".into());
    }
    wait(&mut owner, "owner unlock", |s| {
        s.world.as_ref().unwrap().world_lock.is_none()
    })?;
    wait(&mut guest, "unlock broadcast", |s| {
        s.world.as_ref().unwrap().world_lock.is_none()
    })?;
    println!(
        "world-permissions-network PASS two peers, world-lock placement, forged edits/pickup, owner access dialog, grant/revoke/public, owner-only removal and unlock broadcasts"
    );
    owner.session.leave_world()?;
    owner.poll();
    guest.session.leave_world()?;
    guest.poll();
    Ok(())
}
