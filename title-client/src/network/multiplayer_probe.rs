//! Real ENet connections, straight to TEST. Run against a fresh isolated server.
use super::{Connection, MediaConfig, State};
use std::{
    net::SocketAddr,
    path::Path,
    time::{Duration, Instant},
};

fn wait(
    clients: &mut [&mut Connection],
    label: &str,
    ready: impl Fn(&[&mut Connection]) -> bool,
) -> Result<(), String> {
    let deadline = Instant::now() + Duration::from_secs(25);
    loop {
        for c in clients.iter_mut() {
            c.poll();
            // The normal client advances receiver interpolation after draining transport.
            c.move_players(Default::default(), 0.);
            match &c.session.state {
                State::Failed(e) => return Err(format!("{label}: {e}")),
                State::Disconnected => return Err(format!("{label}: disconnected")),
                _ => {}
            }
        }
        if ready(clients) {
            return Ok(());
        }
        if Instant::now() >= deadline {
            return Err(format!("multiplayer timeout: {label}"));
        }
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn enter(c: &mut Connection, others: &mut [&mut Connection]) -> Result<(), String> {
    let deadline = Instant::now() + Duration::from_secs(25);
    loop {
        for other in others.iter_mut() {
            other.poll();
        }
        c.poll();
        match &c.session.state {
            State::WorldSelectReady => c.session.join_world("TEST")?,
            State::WorldLoaded
                if c.session.avatars.local().is_some() && c.session.inventory.ready =>
            {
                return Ok(());
            }
            State::Failed(e) => return Err(e.clone()),
            State::Disconnected => return Err("disconnected entering TEST".into()),
            _ => {}
        }
        if Instant::now() >= deadline {
            return Err("multiplayer timeout entering TEST".into());
        }
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn tile(c: &Connection, index: usize) -> u16 {
    c.session.world.as_ref().unwrap().tiles[index].foreground
}

fn edit(c: &mut Connection, other: &mut Connection, target: [i32; 2]) -> Result<(), String> {
    let deadline = Instant::now() + Duration::from_secs(3);
    loop {
        c.poll();
        other.poll();
        if c.session.edit_tile(target)? {
            return Ok(());
        }
        if Instant::now() >= deadline {
            return Err("edit cooldown did not elapse".into());
        }
        std::thread::sleep(Duration::from_millis(5));
    }
}

pub fn run(
    endpoint: SocketAddr,
    cache: Option<&Path>,
    media: MediaConfig,
    capture: Option<&Path>,
) -> Result<(), String> {
    let connect = |name| Connection::connect(endpoint, name, cache, Some(media.clone()));
    let mut a = connect("MultiAlpha")?;
    enter(&mut a, &mut [])?;
    let a_id = a.session.avatars.local_id.unwrap();
    let start = a.session.avatars.local().unwrap().position[0];
    for frame in 0..35 {
        a.poll();
        a.move_players(
            crate::avatar::Input {
                right: frame < 20,
                ..Default::default()
            },
            0.017,
        );
        std::thread::sleep(Duration::from_millis(17));
    }
    let moved = a.session.avatars.local().unwrap().position;
    if moved[0] <= start + 20. {
        return Err("first player did not walk".into());
    }
    // Force the settled location onto the wire before the late join.
    a.session
        .avatars
        .actors
        .get_mut(&a_id)
        .unwrap()
        .correct(moved)?;
    a.move_players(Default::default(), 0.);
    let mut b = connect("MultiBeta")?;
    enter(&mut b, &mut [&mut a])?;
    let b_id = b.session.avatars.local_id.unwrap();
    if a_id == b_id {
        return Err("server assigned duplicate player IDs".into());
    }
    wait(
        &mut [&mut a, &mut b],
        "mutual roster and current late-join position",
        |c| {
            c[0].session.avatars.actors.len() == 2
                && c[1].session.avatars.actors.len() == 2
                && c[1]
                    .session
                    .avatars
                    .actors
                    .get(&a_id)
                    .is_some_and(|p| (p.position[0] - moved[0].round()).abs() < 2.)
        },
    )?;
    for frame in 0..35 {
        a.poll();
        b.poll();
        b.move_players(
            crate::avatar::Input {
                left: frame < 20,
                ..Default::default()
            },
            0.017,
        );
        a.move_players(Default::default(), 0.);
        std::thread::sleep(Duration::from_millis(17));
    }
    let b_position = b.session.avatars.local().unwrap().position;
    wait(&mut [&mut a, &mut b], "relayed walking and facing", |c| {
        let p = &c[0].session.avatars.actors[&b_id];
        p.facing_left && (p.position[0] - b_position[0].round()).abs() < 2.
    })?;
    a.session.send_chat("Multiplayer hello")?;
    wait(&mut [&mut a, &mut b], "shared chat", |c| {
        c.iter().all(|c| {
            c.session
                .console
                .iter()
                .any(|s| s.contains("MultiAlpha: Multiplayer hello"))
                && c.session
                    .talk_bubbles
                    .iter()
                    .any(|b| b.actor == a_id && b.text == "Multiplayer hello")
        })
    })?;
    println!("multiplayer roster/movement/chat PASS ids={a_id},{b_id}");

    // Test setup corrections keep interaction targets deterministic; these are not native measurements.
    b.session
        .avatars
        .actors
        .get_mut(&b_id)
        .unwrap()
        .correct([1600., 770.])?;
    b.move_players(Default::default(), 0.);
    if tile(&a, 2549) != 2 || tile(&b, 2549) != 2 {
        return Err("requires fresh TEST dirt fixture".into());
    }
    for hit in 1..=3 {
        edit(&mut b, &mut a, [49, 25])?;
        wait(&mut [&mut a, &mut b], "shared damage/break", |c| {
            c.iter().all(|c| {
                let w = c.session.world.as_ref().unwrap();
                if hit < 3 {
                    w.tiles[2549].foreground == 2 && w.tiles[2549].damage.amount == hit * 6
                } else {
                    w.tiles[2549].foreground == 0 && w.objects.iter().any(|o| o.item == 2)
                }
            })
        })?;
    }
    let object = a
        .session
        .world
        .as_ref()
        .unwrap()
        .objects
        .iter()
        .find(|o| o.item == 2)
        .unwrap()
        .clone();
    // Both clients compete for one UID. Serialized server handling awards it once.
    for c in [&mut a, &mut b] {
        let id = c.session.avatars.local_id.unwrap();
        c.session
            .avatars
            .actors
            .get_mut(&id)
            .unwrap()
            .correct([object.x, object.y])?;
        if !c.session.collect_object(object.uid)? {
            return Err("pickup not queued".into());
        }
    }
    wait(
        &mut [&mut a, &mut b],
        "single pickup award and shared object removal",
        |c| {
            c.iter()
                .all(|c| c.session.world.as_ref().unwrap().objects.is_empty())
                && c.iter()
                    .map(|c| c.session.inventory.quantity(2) as u16)
                    .sum::<u16>()
                    == 1
        },
    )?;
    let winner = if a.session.inventory.quantity(2) == 1 {
        0
    } else {
        1
    };
    {
        let c = if winner == 0 { &mut a } else { &mut b };
        let id = c.session.avatars.local_id.unwrap();
        c.session
            .avatars
            .actors
            .get_mut(&id)
            .unwrap()
            .correct([1576., 802.])?;
        if !c.session.inventory.select(2) {
            return Err("collected dirt not selectable".into());
        }
    }
    if winner == 0 {
        edit(&mut a, &mut b, [49, 24])?;
    } else {
        edit(&mut b, &mut a, [49, 24])?;
    }
    wait(
        &mut [&mut a, &mut b],
        "shared placement with winner-only inventory debit",
        |c| {
            c.iter()
                .all(|c| tile(c, 2449) == 2 && c.session.inventory.quantity(2) == 0)
        },
    )?;
    println!(
        "multiplayer interactions PASS shared damage/break/place; competing pickup awarded once"
    );

    let mut late = connect("MultiLate")?;
    enter(&mut late, &mut [&mut a, &mut b])?;
    let late_id = late.session.avatars.local_id.unwrap();
    wait(
        &mut [&mut a, &mut b, &mut late],
        "three clients and late shared-world snapshot",
        |c| {
            c.iter().all(|c| c.session.avatars.actors.len() == 3)
                && tile(c[2], 2449) == 2
                && tile(c[2], 2549) == 0
        },
    )?;
    if let Some(path) = capture {
        let s = &late.session;
        let res = crate::render::Resources::load(&media.assets)?;
        let mut renderer = crate::world_view::WorldRenderer::default();
        renderer.load(
            s.world.as_ref().unwrap(),
            s.items.as_ref().unwrap(),
            &media.assets,
            &media.cache,
        )?;
        let mut canvas = crate::render::Canvas::new(1024, 768);
        renderer.draw(
            &mut canvas,
            &res,
            s.world.as_ref().unwrap(),
            s.items.as_ref().unwrap(),
            &s.avatars,
            &s.inventory,
            0,
        );
        canvas.write_png(path).map_err(|e| e.to_string())?;
    }
    b.session.leave_world()?;
    wait(
        &mut [&mut a, &mut b, &mut late],
        "world exit removes remote avatar",
        |c| {
            c[1].session.state == State::WorldSelectReady
                && !c[0].session.avatars.actors.contains_key(&b_id)
                && !c[2].session.avatars.actors.contains_key(&b_id)
        },
    )?;
    enter(&mut b, &mut [&mut a, &mut late])?;
    wait(
        &mut [&mut a, &mut b, &mut late],
        "rejoin without duplicate actors",
        |c| c.iter().all(|c| c.session.avatars.actors.len() == 3),
    )?;
    drop(late); // Connection::drop sends a real ENet disconnect.
    wait(
        &mut [&mut a, &mut b],
        "disconnect removes remote avatar",
        |c| {
            c.iter().all(|c| {
                c.session.avatars.actors.len() == 2
                    && !c.session.avatars.actors.contains_key(&late_id)
            })
        },
    )?;
    println!(
        "multiplayer-smoke PASS live ENet late join, movement, chat, shared interactions, exit/rejoin/disconnect; UI skipped"
    );
    Ok(())
}
