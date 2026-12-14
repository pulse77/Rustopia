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
    connect_at(name, "127.0.0.1:17342")
}

fn connect_at(name: &str, endpoint: &str) -> Connection {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let mut c = Connection::connect(
        endpoint.parse().unwrap(),
        name,
        Some(&root.join("gameFiles/Growtopia v2-994/items.dat")),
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

#[test]
#[ignore = "requires fresh isolated fertilizer listener on127.0.0.1:17362; changes TEST"]
fn fertilizer_live_matures_broadcasts_rejoins_and_harvests() {
    let mut actor = connect_at("FertilizerActor", "127.0.0.1:17362");
    let mut observer = connect_at("FertilizerObserver", "127.0.0.1:17362");
    actor.session.send_chat("/give 3 1").unwrap();
    actor.session.send_chat("/give 228 2").unwrap();
    observer.session.send_chat("/give 228 2").unwrap();
    wait(&mut actor, "fertilizer and seed", |s| {
        s.inventory.quantity(3) == 1 && s.inventory.quantity(228) == 2
    });
    wait(&mut observer, "observer fertilizer", |s| {
        s.inventory.quantity(228) == 2
    });
    edit(&mut actor, 3);
    wait(&mut actor, "planted tree", |s| {
        s.world.as_ref().unwrap().tiles[2449].foreground == 3 && s.inventory.quantity(3) == 0
    });
    edit(&mut actor, 228);
    let mature = |s: &session::Session| {
        matches!(&s.world.as_ref().unwrap().tiles[2449].extra,
            Some(crate::world::TileExtra::Tree(tree)) if tree.elapsed >= s.items.as_ref().unwrap().records[3].grow_time)
    };
    wait(&mut actor, "mature and consumed", |s| {
        mature(s) && s.inventory.quantity(228) == 1
    });
    wait(&mut observer, "broadcast maturity", mature);
    assert_eq!(observer.session.inventory.quantity(228), 2);
    actor.session.leave_world().unwrap();
    wait(&mut actor, "leave", |s| s.state == State::WorldSelectReady);
    actor.session.join_world("TEST").unwrap();
    wait(&mut actor, "rejoin", |s| {
        s.state == State::WorldLoaded && s.inventory.ready && s.avatars.local().is_some()
    });
    assert!(mature(&actor.session));
    assert_eq!(actor.session.inventory.quantity(228), 1);
    edit(&mut actor, 18);
    wait(&mut actor, "harvest", |s| {
        s.world.as_ref().unwrap().tiles[2449].foreground == 0
            && s.world.as_ref().unwrap().objects.len() == 2
    });
    wait(&mut observer, "broadcast harvest", |s| {
        s.world.as_ref().unwrap().tiles[2449].foreground == 0
    });
}

fn edit(c: &mut Connection, seed: u16) {
    edit_at(c, seed, [49, 24]);
}

fn edit_at(c: &mut Connection, seed: u16, tile: [i32; 2]) {
    assert!(c.session.inventory.select(seed));
    let deadline = Instant::now() + Duration::from_secs(3);
    while !c.session.edit_tile(tile).unwrap() {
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
    actor.session.send_chat("/give 5 2").unwrap();
    actor.session.send_chat("/give 15 1").unwrap();
    observer.session.send_chat("/give 15 2").unwrap();
    wait(&mut actor, "actor seeds", |s| {
        s.inventory.quantity(5) == 2 && s.inventory.quantity(15) == 1
    });
    wait(&mut observer, "observer seeds", |s| {
        s.inventory.quantity(15) == 2
    });
    edit(&mut actor, 5);
    wait(&mut actor, "plant", |s| {
        s.world.as_ref().unwrap().tiles[2449].foreground == 5 && s.inventory.quantity(5) == 1
    });
    edit(&mut actor, 5);
    wait(&mut actor, "unsupported recipe feedback", |s| {
        s.console
            .iter()
            .any(|line| line.contains("supported splice recipe"))
    });
    assert_eq!(actor.session.inventory.quantity(5), 1);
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
    // Exercise newly imported basic/reversed/high-tier recipes over the actual
    // server transport, not only against the generated server table in memory.
    for (a, b, result, tile) in [
        (3, 11, 17, [48, 24]),        // Dirt + Rock -> Grass
        (15, 3, 13, [51, 24]),        // Cave Background + Dirt -> Door (reverse order)
        (1347, 1349, 1351, [52, 24]), // Tier17 Mini Mammoth Leash
    ] {
        actor.session.send_chat(&format!("/give {a} 1")).unwrap();
        actor.session.send_chat(&format!("/give {b} 1")).unwrap();
        wait(&mut actor, "wiki input seeds", |s| {
            s.inventory.quantity(a) == 1 && s.inventory.quantity(b) == 1
        });
        edit_at(&mut actor, a, tile);
        let index = tile[1] as usize * 100 + tile[0] as usize;
        wait(&mut actor, "wiki first seed planted", |s| {
            s.world.as_ref().unwrap().tiles[index].foreground == a && s.inventory.quantity(a) == 0
        });
        edit_at(&mut actor, b, tile);
        wait(&mut actor, "wiki splice accepted", |s| {
            s.world.as_ref().unwrap().tiles[index].foreground == result
                && s.inventory.quantity(b) == 0
        });
        wait(&mut observer, "wiki splice broadcast", |s| {
            s.world.as_ref().unwrap().tiles[index].foreground == result
        });
    }
    eprintln!(
        "live splice passed: plant, rejected recipe, seed consumption, two-client tree broadcast, private inventory delta, growth and rejoin"
    );
}
