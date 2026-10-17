//! Explicit local-only integration; never run on a populated or shared world.
use super::*;
use std::time::{Duration, Instant};

fn wait(c: &mut Connection, label: &str, ready: impl Fn(&session::Session) -> bool) {
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        c.poll();
        assert!(
            !matches!(c.session.state, State::Failed(_) | State::Disconnected),
            "{label}: {:?}",
            c.session.state
        );
        if ready(&c.session) {
            return;
        }
        assert!(Instant::now() < deadline, "timeout: {label}");
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn connect(name: &str) -> Connection {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let mut c = Connection::connect(
        "127.0.0.1:17342".parse().unwrap(),
        name,
        Some(&root.join("Growtopia v2-994/items.dat")),
        None,
    )
    .unwrap();
    wait(&mut c, "items", |s| {
        matches!(s.state, State::ItemsValidated { .. })
    });
    let now = c.start.elapsed();
    // Protocol-only probe. Production launcher still performs media validation.
    c.session.begin_media(now).unwrap();
    c.session.media_ready(now).unwrap();
    wait(&mut c, "selector", |s| s.state == State::WorldSelectReady);
    c.session.join_world("TEST").unwrap();
    wait(&mut c, "spawn", |s| {
        s.state == State::WorldLoaded && s.inventory.ready && s.avatars.local().is_some()
    });
    c
}

fn edit(c: &mut Connection, seed: u16) {
    assert!(c.session.inventory.select(seed));
    let deadline = Instant::now() + Duration::from_secs(3);
    while !c.session.edit_tile([49, 24]).unwrap() {
        assert!(Instant::now() < deadline, "edit cooldown");
        c.poll();
        std::thread::sleep(Duration::from_millis(20));
    }
}

#[test]
#[ignore = "requires fresh isolated splicing listener on127.0.0.1:17342; changes TEST"]
fn splicing_live_two_clients_and_rejoin() {
    let mut actor = connect("SpliceActor");
    let mut observer = connect("SpliceObserver");
    actor.session.send_chat("/give 5 1").unwrap();
    actor.session.send_chat("/give 15 1").unwrap();
    actor.session.send_chat("/give 3 1").unwrap();
    observer.session.send_chat("/give 15 2").unwrap();
    wait(&mut actor, "actor seeds", |s| {
        s.inventory.quantity(5) == 1
            && s.inventory.quantity(15) == 1
            && s.inventory.quantity(3) == 1
    });
    wait(&mut observer, "observer seeds", |s| {
        s.inventory.quantity(15) == 2
    });
    edit(&mut actor, 5);
    wait(&mut actor, "plant", |s| {
        s.world.as_ref().unwrap().tiles[2449].foreground == 5 && s.inventory.quantity(5) == 0
    });
    edit(&mut actor, 3);
    wait(&mut actor, "unsupported recipe feedback", |s| {
        s.console
            .iter()
            .any(|line| line.contains("supported splice recipe"))
    });
    assert_eq!(actor.session.inventory.quantity(3), 1);
    assert_eq!(
        actor.session.world.as_ref().unwrap().tiles[2449].foreground,
        5
    );
    edit(&mut actor, 15);
    wait(&mut actor, "splice", |s| {
        s.world.as_ref().unwrap().tiles[2449].foreground == 381 && s.inventory.quantity(15) == 0
    });
    wait(&mut observer, "broadcast splice", |s| {
        s.world.as_ref().unwrap().tiles[2449].foreground == 381
    });
    assert_eq!(
        observer.session.inventory.quantity(15),
        2,
        "actor delta must not remove observer seeds"
    );
    let tile = &actor.session.world.as_ref().unwrap().tiles[2449];
    let Some(crate::world::TileExtra::Tree(tree)) = &tile.extra else {
        panic!("tree");
    };
    assert_eq!(tree.fruit_count, 4);
    assert!(tree.elapsed < 2);
    let deadline = Instant::now() + Duration::from_millis(2100);
    while Instant::now() < deadline {
        actor.poll();
        observer.poll();
        std::thread::sleep(Duration::from_millis(10));
    }
    actor.session.leave_world().unwrap();
    wait(&mut actor, "leave", |s| s.state == State::WorldSelectReady);
    actor.session.join_world("TEST").unwrap();
    wait(&mut actor, "rejoin", |s| {
        s.state == State::WorldLoaded && s.inventory.ready && s.avatars.local().is_some()
    });
    let tile = &actor.session.world.as_ref().unwrap().tiles[2449];
    assert_eq!(tile.foreground, 381);
    let Some(crate::world::TileExtra::Tree(tree)) = &tile.extra else {
        panic!("rejoined tree");
    };
    assert!(tree.elapsed >= 2);
    assert_eq!(tree.fruit_count, 4);
    assert_eq!(actor.session.inventory.quantity(15), 0);
    eprintln!(
        "live splice passed: plant, rejected recipe, seed consumption, two-client tree broadcast, private inventory delta, growth and rejoin"
    );
}
