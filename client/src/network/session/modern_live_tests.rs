//! Synthetic loopback integration. Media is explicitly outside this headless test;
//! production Connection retains its full validation gate. Start the copied fixture
//! with scripts/modern559-run-fixture.ps1 before explicitly running this ignored test.
use super::*;
use crate::network::Connection;
use std::time::Instant;

fn wait(c: &mut Connection, label: &str, predicate: impl Fn(&Session) -> bool) {
    let deadline = Instant::now() + Duration::from_secs(8);
    loop {
        c.poll();
        assert!(
            !matches!(c.session.state, State::Failed(_) | State::Disconnected),
            "{label}: {:?}",
            c.session.state
        );
        if predicate(&c.session) {
            return;
        }
        assert!(Instant::now() < deadline, "timed out: {label}");
        std::thread::sleep(Duration::from_millis(10));
    }
}
fn move_to(c: &mut Connection, position: [f32; 2]) {
    let id = c.session.avatars.local_id.unwrap();
    c.session
        .avatars
        .actors
        .get_mut(&id)
        .unwrap()
        .correct_for_profile(position, ProtocolVersion::Modern562)
        .unwrap();
    c.move_players(crate::avatar::Input::default(), 0.);
    std::thread::sleep(Duration::from_millis(220));
    c.poll();
}
fn edit(c: &mut Connection, tile: [i32; 2]) {
    let deadline = Instant::now() + Duration::from_secs(3);
    while !c.session.edit_tile(tile).unwrap() {
        assert!(Instant::now() < deadline, "edit cooldown did not finish");
        c.poll();
        std::thread::sleep(Duration::from_millis(20));
    }
}
fn click(c: &mut Connection, name: &str) {
    let index = c
        .session
        .dialog
        .as_ref()
        .unwrap()
        .records
        .iter()
        .position(|r| matches!(r,crate::dialog::Record::Button{name:n,..} if n==name))
        .unwrap();
    assert!(c.session.click_dialog_button(index));
}

fn dialog(c: &mut Connection, name: &str) {
    wait(c, name, |s| {
        s.dialog.as_ref().is_some_and(|d| d.name == name)
    });
}

fn fixture_catalog() -> std::path::PathBuf {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap();
    std::env::var_os("GT_FIXTURE_ITEMS")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| root.join("GrowtopiaServer/GrowtopiaGame/items.dat"))
}

fn join_guest(name: &str) -> Connection {
    join_with_catalog(name, Some(&fixture_catalog()))
}

fn join_with_catalog(name: &str, items: Option<&std::path::Path>) -> Connection {
    let mut c = Connection::connect_with_options(
        std::net::SocketAddr::from((
            [127, 0, 0, 1],
            std::env::var("GT_FIXTURE_PORT")
                .map(|v| v.parse::<u16>().expect("numeric fixture port"))
                .unwrap_or(17236),
        )),
        name,
        items,
        None,
        ConnectionOptions {
            profile: ProtocolVersion::Modern562,
            transport: if std::env::var_os("GT_NATIVE_ENET").is_some() {
                crate::network::TransportMode::ModernPrivate
            } else {
                crate::network::TransportMode::Private
            },
            ..Default::default()
        },
    )
    .unwrap();
    wait(&mut c, "item validation", |s| {
        matches!(s.state, State::ItemsValidated { .. })
    });
    let State::ItemsValidated { source, .. } = c.session.state else {
        unreachable!();
    };
    assert_eq!(
        source,
        if items.is_some() {
            ItemSource::Cached
        } else {
            ItemSource::Downloaded
        }
    );
    // Explicit protocol-only test substitution: no claim of complete modern assets.
    let now = c.start.elapsed();
    c.session.begin_media(now).unwrap();
    c.session.media_ready(now).unwrap();
    wait(&mut c, "selector", |s| s.state == State::WorldSelectReady);
    c.session.validate_world("TEST").unwrap();
    wait(&mut c, "validation", |s| s.validation.is_some());
    assert_eq!(c.session.validation, Some(("TEST".to_owned(), 0)));
    c.session.join_world("TEST").unwrap();
    wait(&mut c, "map inventory spawn", |s| {
        s.state == State::WorldLoaded && s.inventory.ready && s.avatars.local().is_some()
    });
    c
}

#[test]
#[ignore = "requires C++ server with v27 catalog on loopback, GT_FIXTURE_PORT"]
fn revised_server_uncached_catalog() {
    std::env::var("GT_FIXTURE_PORT").expect("set GT_FIXTURE_PORT to an isolated server");
    let mut c = join_with_catalog("UncachedGuest", None);
    assert_eq!(c.session.items.as_ref().unwrap().version, 27);
    assert_eq!(c.session.world.as_ref().unwrap().tiles.len(), 6000);
    c.session.quit();
    c.poll();
}

fn installed_catalog() -> std::path::PathBuf {
    assert_eq!(ProtocolVersion::Modern562.version(), "5.63");
    assert_eq!(ProtocolVersion::Modern562.number(), 228);
    std::env::var("GT_FIXTURE_PORT").expect("set GT_FIXTURE_PORT to an isolated server");
    std::path::PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap())
        .join("Growtopia/cache/items.dat")
}

fn join_save_test() -> Connection {
    let mut c = join_with_catalog("SaveGuest", Some(&installed_catalog()));
    c.session.join_world("SAVETEST").unwrap();
    wait(&mut c, "SAVETEST spawn", |s| {
        s.state == State::WorldLoaded && s.inventory.ready && s.avatars.local().is_some()
    });
    assert_eq!(c.session.world.as_ref().unwrap().name, b"SAVETEST");
    c
}

#[test]
#[ignore = "requires fresh server storage, GT_FIXTURE_PORT and installed v27 catalog"]
fn revised_server_before_restart() {
    let mut c = join_save_test();
    assert_eq!(c.session.world.as_ref().unwrap().tiles[2351].foreground, 0);
    move_to(&mut c, [1610., 738.]);
    assert!(c.session.inventory.select(2));
    edit(&mut c, [51, 23]);
    wait(&mut c, "SAVETEST placement", |s| {
        s.world.as_ref().unwrap().tiles[2351].foreground == 2
    });
    c.session.leave_world().unwrap();
    wait(&mut c, "selector after placement", |s| {
        s.state == State::WorldSelectReady
    });
    c.session.quit();
    c.poll();
}

#[test]
#[ignore = "restart server with the same storage after revised_server_before_restart"]
fn revised_server_after_restart() {
    let mut c = join_save_test();
    assert_eq!(c.session.world.as_ref().unwrap().tiles[2351].foreground, 2);
    c.session.quit();
    c.poll();
}

#[test]
#[ignore = "requires fresh C++ server on loopback, GT_FIXTURE_PORT, installed v27 catalog"]
fn revised_server_loopback() {
    let items = installed_catalog();
    let mut a = join_with_catalog("FirstGuest", Some(&items));
    assert_eq!(a.session.items.as_ref().unwrap().version, 27);
    assert_eq!(a.session.world.as_ref().unwrap().version, 28);
    assert_eq!(
        a.session.world.as_ref().unwrap().tiles[2351].foreground,
        0,
        "use a fresh server data directory for this test"
    );
    let mut b = join_with_catalog("SecondGuest", Some(&items));
    let a_id = a.session.avatars.local_id.unwrap();
    let b_id = b.session.avatars.local_id.unwrap();
    assert_ne!(a_id, b_id);
    wait(&mut a, "second player", |s| {
        s.avatars.actors.contains_key(&b_id)
    });
    wait(&mut b, "first player", |s| {
        s.avatars.actors.contains_key(&a_id)
    });
    a.session.send_chat("shared message").unwrap();
    a.poll();
    wait(&mut b, "world chat", |s| {
        s.console.iter().any(|line| line.contains("shared message"))
    });
    let before = a.session.inventory.quantity(2);
    move_to(&mut a, [1610., 738.]);
    assert!(a.session.inventory.select(2));
    edit(&mut a, [51, 23]);
    wait(&mut a, "debit", |s| s.inventory.quantity(2) == before - 1);
    wait(&mut b, "remote placement", |s| {
        s.world.as_ref().unwrap().tiles[2351].foreground == 2
    });
    b.session.join_world("SEPARATE").unwrap();
    wait(&mut b, "new world", |s| {
        s.state == State::WorldLoaded && s.avatars.local().is_some()
    });
    let separate = b.session.world.as_ref().unwrap();
    assert_eq!(separate.name, b"SEPARATE");
    assert_eq!(separate.tiles[2351].foreground, 0);
    wait(&mut a, "other player left", |s| {
        !s.avatars.actors.contains_key(&b_id)
    });
    a.session.send_chat("original world only").unwrap();
    a.poll();
    wait(&mut a, "chat echo", |s| {
        s.console
            .iter()
            .any(|line| line.contains("original world only"))
    });
    b.session.send_chat("separate world only").unwrap();
    wait(&mut b, "isolated chat", |s| {
        s.console
            .iter()
            .any(|line| line.contains("separate world only"))
    });
    assert!(
        !b.session
            .console
            .iter()
            .any(|line| line.contains("original world only"))
    );
    assert_eq!(b.session.avatars.actors.len(), 1);
    b.session.join_world("TEST").unwrap();
    wait(&mut b, "return to TEST", |s| {
        s.state == State::WorldLoaded && s.avatars.actors.contains_key(&a_id)
    });
    assert_eq!(b.session.world.as_ref().unwrap().tiles[2351].foreground, 2);
    for c in [&mut a, &mut b] {
        c.session.quit();
        c.poll();
    }
}

#[test]
#[ignore = "requires isolated synthetic modern559 listener on127.0.0.1:17236; never target a shared server"]
fn modern559_live_private_fixture_gameplay() {
    let mut c = join_guest("ModernProbe");
    assert!(matches!(c.session.world.as_ref().unwrap().version, 27 | 28));
    assert_eq!(c.session.world.as_ref().unwrap().tiles.len(), 6000);
    assert_eq!(c.session.world.as_ref().unwrap().world_lock, Some(2449));

    c.session.inventory.select(32);
    let deadline = Instant::now() + Duration::from_secs(3);
    while !c.session.wrench_self().unwrap() {
        assert!(
            Instant::now() < deadline,
            "self wrench cooldown did not finish"
        );
        c.poll();
        std::thread::sleep(Duration::from_millis(20));
    }
    dialog(&mut c, "popup");
    assert_eq!(
        c.session.dialog.as_ref().unwrap().popup_name.as_deref(),
        Some("WrenchMenu")
    );
    click(&mut c, "seed_diary_customization");
    dialog(&mut c, "seed_diary_tutorial");
    c.session.close_dialog(true);
    wait(&mut c, "diary completion", |s| {
        s.console
            .iter()
            .any(|line| line.contains("tutorial completed"))
    });
    c.session.hud_request("friends").unwrap();
    dialog(&mut c, "socialportal");
    click(&mut c, "showfriend");
    dialog(&mut c, "friends");
    c.session.close_dialog(false);
    c.poll();
    move_to(&mut c, [1644., 738.]);
    c.session.inventory.select(32);
    edit(&mut c, [53, 24]);
    dialog(&mut c, "boombox_edit");
    c.session.dialog.as_mut().unwrap().checkboxes[0].checked = true;
    c.session.close_dialog(true);
    wait(&mut c, "boombox public", |s| {
        s.world.as_ref().unwrap().tiles[2453].flags & 0x80 != 0
    });
    c.session.inventory.select(18);
    for lit in [false, true] {
        edit(&mut c, [53, 24]);
        wait(&mut c, "torch toggle", |s| {
            (s.world.as_ref().unwrap().tiles[2453].flags & 0x40 != 0) == lit
        });
    }
    c.session.inventory.select(32);
    edit(&mut c, [52, 24]);
    dialog(&mut c, "sign_edit");
    c.session
        .dialog
        .as_mut()
        .unwrap()
        .inputs
        .iter_mut()
        .find(|i| i.name == "sign_text")
        .unwrap()
        .value = "hello world this is a sign!!!".into();
    c.session.close_dialog(true);
    wait(
        &mut c,
        "sign saved",
        |s| matches!(&s.world.as_ref().unwrap().tiles[2452].extra,Some(crate::world::TileExtra::Sign{label,..}) if label==b"hello world this is a sign!!!"),
    );

    move_to(&mut c, [1472., 738.]);
    edit(&mut c, [46, 24]);
    dialog(&mut c, "door_edit");
    // The reference shows "Is open to public" only inside a lock; doors default to public.
    if let Some(public) = c.session.dialog.as_mut().unwrap().checkboxes.iter_mut().find(|c| c.name == "checkbox_locked") {
        public.checked = true;
    }
    c.session.close_dialog(true);
    wait(&mut c, "door public", |s| {
        s.world.as_ref().unwrap().tiles[2446].flags & 128 != 0
    });
    move_to(&mut c, [1548., 738.]);
    let mut guest = join_guest("PickerGuest");
    let guest_id = guest.session.avatars.local_id.unwrap();
    wait(&mut c, "remote guest", |s| {
        s.avatars.actors.contains_key(&guest_id)
    });
    let player = &c.session.avatars.actors[&guest_id];
    let user = player.user_id.unwrap();
    let net = c.session.remote_at(player.position).unwrap();
    assert_eq!(net, guest_id);
    for public in [true, false] {
        c.session.inventory.select(32);
        edit(&mut c, [49, 24]);
        dialog(&mut c, "lock_edit");
        assert!(c.session.dialog.as_ref().unwrap().is_player_picker(0));
        if public {
            c.session.dialog.as_mut().unwrap().inputs[0].value = net.to_string();
        }
        c.session
            .dialog
            .as_mut()
            .unwrap()
            .checkboxes
            .iter_mut()
            .find(|b| b.name == "checkbox_public")
            .unwrap()
            .checked = public;
        c.session.close_dialog(true);
        wait(&mut c, "lock flags", |s| {
            (s.world.as_ref().unwrap().tiles[2449].flags & 0x80 != 0) == public
        });
        if public {
            // SendLockRequest: access needs the guest's acceptance (HandleAccessDialog).
            wait(&mut guest, "lock offer", |s| {
                s.console.iter().any(|l| l.contains("Wrench yourself to accept"))
            });
            guest
                .host
                .peer_mut(guest.peer)
                .send(
                    0,
                    &rusty_enet::Packet::reliable(super::wire::text_packet(
                        2,
                        "action|dialog_return\ndialog_name|acceptaccess\n",
                    )),
                )
                .unwrap();
            guest.poll();
            wait(&mut c, "access granted", |s| {
                matches!(&s.world.as_ref().unwrap().tiles[2449].extra,Some(crate::world::TileExtra::Lock(lock)) if lock.access.contains(&user))
            });
        }
    }

    assert!(
        matches!(&c.session.world.as_ref().unwrap().tiles[2449].extra,Some(crate::world::TileExtra::Lock(lock)) if lock.access.contains(&user))
    );
    guest.session.quit();
    guest.poll();
    move_to(&mut c, [1610., 738.]);
    c.session.inventory.select(2);
    edit(&mut c, [51, 23]);
    wait(&mut c, "place", |s| {
        s.world.as_ref().unwrap().tiles[2351].foreground == 2
    });
    c.session.inventory.select(18);
    for _ in 0..12 {
        edit(&mut c, [51, 23]);
        c.poll();
        std::thread::sleep(Duration::from_millis(220));
        c.poll();
        if c.session.world.as_ref().unwrap().tiles[2351].foreground == 0 {
            break;
        }
    }
    assert_eq!(c.session.world.as_ref().unwrap().tiles[2351].foreground, 0);

    let npcs = &c
        .session
        .world
        .as_ref()
        .unwrap()
        .serialization
        .as_ref()
        .unwrap()
        .npcs;
    assert_eq!(npcs.get(0).unwrap().dest, [1500., 650.]);
    for (x, first, second, result) in [(51, 5, 3, 101), (48, 11, 15, 21)] {
        move_to(&mut c, [x as f32 * 32., 738.]);
        for (id, expected) in [(first, first), (second, result)] {
            assert!(c.session.inventory.select(id));
            edit(&mut c, [x, 24]);
            wait(&mut c, "captured splice", |s| {
                let tile = &s.world.as_ref().unwrap().tiles[2400 + x as usize];
                tile.foreground == expected
                    && matches!(tile.extra, Some(crate::world::TileExtra::Tree(_)))
            });
        }
    }
    move_to(&mut c, [1610., 738.]);

    // Authoritative drop transaction guarantees a pickup object independently of RNG.
    c.session.inventory.select(2);
    let before = c.session.inventory.quantity(2);
    c.session.hud_request("drop").unwrap();
    dialog(&mut c, "drop_item");
    c.session.dialog.as_mut().unwrap().inputs[0].value = "1".into();
    c.session.close_dialog(true);
    wait(&mut c, "dropped inventory", |s| {
        s.inventory.quantity(2) == before - 1
    });
    wait(&mut c, "drop object", |s| {
        s.world
            .as_ref()
            .unwrap()
            .objects
            .iter()
            .any(|o| o.item == 2)
    });
    let object = c
        .session
        .world
        .as_ref()
        .unwrap()
        .objects
        .iter()
        .find(|o| o.item == 2)
        .unwrap()
        .clone();
    wait(&mut c, "drop animation maturity", |s| {
        s.world
            .as_ref()
            .unwrap()
            .objects
            .iter()
            .find(|o| o.uid == object.uid)
            .is_some_and(|o| crate::dropped_items::scale(o, s.clock) == 1.)
    });
    move_to(&mut c, [object.x, object.y - 8.]);
    if c.session
        .world
        .as_ref()
        .unwrap()
        .objects
        .iter()
        .any(|o| o.uid == object.uid)
        && !c.session.pickup_pending.contains_key(&object.uid)
    {
        assert!(c.session.collect_object(object.uid).unwrap());
    }
    wait(&mut c, "pickup removed", |s| {
        !s.world
            .as_ref()
            .unwrap()
            .objects
            .iter()
            .any(|o| o.uid == object.uid)
    });

    c.session.inventory.select(2);
    let before = c.session.inventory.quantity(2);
    c.session.hud_request("trash").unwrap();
    dialog(&mut c, "trash_item");
    c.session.dialog.as_mut().unwrap().inputs[0].value = "01".into();
    c.session.close_dialog(true);
    wait(&mut c, "trash authoritative", |s| {
        s.inventory.quantity(2) == before - 1
    });

    let id = c.session.avatars.local_id.unwrap();
    c.session.avatars.actors.get_mut(&id).unwrap().clothing[2] = 370;
    if c.session.inventory.selected != 370 {
        c.session.select_item(370).unwrap();
    }
    c.session.select_item(370).unwrap();
    wait(&mut c, "clothing", |s| {
        s.avatars.local().unwrap().clothing == [0; 9]
    });
    c.session.hud_request("store").unwrap();
    wait(&mut c, "store", |s| {
        s.dialog.as_ref().is_some_and(|d| d.store)
    });
    let locks = c.session.dialog.as_ref().and_then(|d| d.shop.as_ref()).unwrap().tab_page(1).unwrap().to_owned();
    assert_eq!(locks, "locks");
    c.session.browse_store(&locks).unwrap();
    wait(&mut c, "locks page", |s| {
        s.dialog.as_ref().and_then(|d| d.shop.as_ref()).is_some_and(|shop| {
            shop.result.is_none()
                && shop.entries.iter().any(|e| matches!(e, crate::store::Entry::Product(p) if p.code == "small_lock"))
        })
    });
    // Breaking a block has a 1 in 20 chance of a bonus gem, so 25 is only the minimum.
    let gems = c.session.gems;
    assert!(gems >= 25);
    let before = [12, 20].map(|id| c.session.inventory.quantity(id));
    // The shop shows a reply in its own popup.
    let receipt = |s: &Session| {
        let shop = s.dialog.as_ref().and_then(|d| d.shop.as_ref());
        shop.and_then(|shop| shop.result.clone()).unwrap_or_default()
    };
    c.session.browse_store("itempack").unwrap();
    wait(&mut c, "pack offer", |s| {
        s.dialog.as_ref().is_some_and(|d| {
            d.presentation
                .iter()
                .any(|l| l.starts_with("add_button|door_pack|"))
        })
    });
    // Buy the way a player does: click the picture, then confirm the popup.
    let code = {
        use crate::store::{Click, Entry, Price};
        let shop = c.session.dialog.as_mut().unwrap().shop.as_mut().unwrap();
        let index = shop
            .entries
            .iter()
            .position(|e| matches!(e, Entry::Product(p) if p.code == "door_pack"))
            .unwrap();
        assert_eq!(shop.click(index), Click::Shown);
        assert_eq!(shop.chosen().unwrap().price, Price::Gems(15));
        shop.chosen().unwrap().code.clone()
    };
    c.session.browse_store(&code).unwrap();
    wait(&mut c, "pack purchase", |s| {
        s.gems == gems - 15
            && receipt(s).starts_with(
                "You've purchased the `oDoor And Sign Hello Pack`` for `$15`` Gems.",
            )
    });
    c.session.browse_store("door_pack").unwrap();
    let refusal = format!(
        "You can't afford the `oDoor And Sign Hello Pack``!  You're `${}`` Gems short.",
        30 - gems // two packs at 15 gems each
    );
    wait(&mut c, "declined purchase", |s| receipt(s) == refusal);
    assert_eq!(c.session.gems, gems - 15);
    assert_eq!(
        [12, 20].map(|id| c.session.inventory.quantity(id)),
        before.map(|n| n + 1)
    );
    c.session.close_dialog(false);
    c.poll();

    move_to(&mut c, [46. * 32., 768.]);
    assert!(c.session.activate_nearby().unwrap());
    wait(&mut c, "portal", |s| {
        s.avatars.local().unwrap().position[0] == 54. * 32.
    });
    std::thread::sleep(Duration::from_millis(220));
    c.poll();
    assert!(c.session.activate_tile([54, 24]).unwrap());
    dialog(&mut c, "adventure_door");
    click(&mut c, "button1");
    wait(&mut c, "adventure return", |s| {
        s.avatars.local().unwrap().position[0] == 46. * 32.
    });
    std::thread::sleep(Duration::from_millis(220));
    c.poll();
    move_to(&mut c, [55. * 32., 768.]);
    wait(&mut c, "checkpoint", |s| s.doors.checkpoint == Some(2455));
    move_to(&mut c, [50. * 32., 768.]);
    c.session.hud_request("respawn").unwrap();
    wait(&mut c, "killed", |s| s.avatars.local().unwrap().dead);
    wait(&mut c, "respawn", |s| {
        s.avatars.local().is_some_and(|p| !p.dead && !p.frozen)
    });
    assert_eq!(
        c.session.avatars.local().unwrap().position,
        [55. * 32., 768.]
    );
    c.session.leave_world().unwrap();
    wait(&mut c, "return selector", |s| {
        s.state == State::WorldSelectReady
    });
    c.session.join_world("TEST").unwrap();
    wait(&mut c, "rejoin", |s| {
        s.state == State::WorldLoaded && s.avatars.local().is_some()
    });
    c.session.quit();
    c.poll();
    println!(
        "modern559 loopback PASS: login/cache, validation, map/inventory/spawn, self/sign/lock, place/break, drop/pickup/trash, clothing/store, respawn, leave/rejoin; explicit headless media substitution; synthetic server, no native parity claim"
    );
}

#[test]
#[ignore = "requires a pair of isolated listeners via modern559-travel-fixture.ps1"]
fn modern_travel_loopback() {
    let items = fixture_catalog();
    let port = std::env::var("GT_FIXTURE_PORT")
        .expect("set GT_FIXTURE_PORT to the TEST listener")
        .parse::<u16>()
        .unwrap();
    let mut c = Connection::connect_with_options(
        ([127, 0, 0, 1], port).into(),
        "TravelProbe",
        Some(&items),
        None,
        ConnectionOptions {
            profile: ProtocolVersion::Modern562,
            ..Default::default()
        },
    )
    .unwrap();
    wait(&mut c, "items", |s| {
        matches!(s.state, State::ItemsValidated { .. })
    });
    let now = c.start.elapsed();
    c.session.begin_media(now).unwrap();
    c.session.media_ready(now).unwrap();
    wait(&mut c, "selector", |s| s.state == State::WorldSelectReady);
    for (key, expected) in [("_catselect_", "_-5000"), ("_12", "BUYGRASS")] {
        let rev = c.session.menu_revision;
        c.session.world_button(key).unwrap();
        wait(&mut c, "categories", |s| s.menu_revision != rev);
        assert!(
            String::from_utf8_lossy(c.session.world_select.as_ref().unwrap()).contains(expected)
        );
    }
    c.session.validate_world("buyworld").unwrap();
    wait(&mut c, "validation", |s| s.validation.is_some());
    assert_eq!(c.session.validation, Some(("buyworld".to_owned(), 0)));
    c.session.join_world("buyworld").unwrap();
    wait(&mut c, "denied", |s| s.state == State::WorldSelectReady);
    assert!(
        c.session
            .console
            .iter()
            .any(|line| line.contains("level 35"))
    );
    for name in ["TEST", "BUYWINGS", "TEST"] {
        c.session.join_world(name).unwrap();
        wait(&mut c, "arrive", |s| {
            s.avatars.local().is_some() && s.state == State::WorldLoaded
        });
        assert_eq!(c.session.world.as_ref().unwrap().name, name.as_bytes());
        if name == "BUYWINGS" {
            wait(&mut c, "world flags", |s| {
                s.world
                    .as_ref()
                    .unwrap()
                    .serialization
                    .as_ref()
                    .unwrap()
                    .modifiers
                    .len()
                    == 5
            });
        }
    }
    c.session.quit();
    c.poll();
}

#[test]
#[ignore = "requires a fresh isolated modern listener"]
fn placed_special_tiles_loopback() {
    let mut c = join_guest("Builder");
    for (id, n) in [(12, 2), (20, 1), (1240, 1), (1276, 1)] {
        c.session.send_chat(&format!("/give {id} {n}")).unwrap();
        wait(&mut c, "given", |s| s.inventory.quantity(id) == n);
    }
    for (id, x, y) in [
        (12, 51, 24),
        (12, 48, 24),
        (20, 51, 23),
        (1240, 50, 23),
        (1276, 49, 23),
    ] {
        let before = c.session.inventory.quantity(id);
        assert!(c.session.inventory.select(id));
        edit(&mut c, [x, y]);
        wait(&mut c, "placed", |s| {
            s.world.as_ref().unwrap().tiles[(x + y * 100) as usize].foreground == id
                && s.inventory.quantity(id) == before - 1
        });
    }
    assert!(
        matches!(&c.session.world.as_ref().unwrap().tiles[2350].extra,
        Some(crate::world::TileExtra::HeartMonitor { name, .. }) if name == b"Builder")
    );
    c.session.inventory.select(32);
    for (x, label, id, target) in [(48, "West", "W", ""), (51, "East", "E", ":W")] {
        edit(&mut c, [x, 24]);
        dialog(&mut c, "door_edit");
        let d = c.session.dialog.as_mut().unwrap();
        for (key, value) in [("door_name", label), ("door_id", id), ("door_target", target)] {
            d.inputs.iter_mut().find(|i| i.name == key).unwrap().value = value.into();
        }
        if let Some(public) = d.checkboxes.iter_mut().find(|c| c.name == "checkbox_locked") {
            public.checked = true;
        }
        c.session.close_dialog(true);
        wait(&mut c, "door saved", |s| {
            matches!(&s.world.as_ref().unwrap().tiles[2400+x as usize].extra,
            Some(crate::world::TileExtra::Door{label:l,..}) if l==label.as_bytes())
        });
    }
    edit(&mut c, [51, 23]);
    dialog(&mut c, "sign_edit");
    c.session.dialog.as_mut().unwrap().inputs[0].value = "A".repeat(100);
    c.session.close_dialog(true);
    wait(&mut c, "sign saved", |s| {
        matches!(&s.world.as_ref().unwrap().tiles[2351].extra,
        Some(crate::world::TileExtra::Sign{label,..}) if label.len()==100)
    });
    c.session.inventory.select(18);
    edit(&mut c, [49, 23]);
    wait(&mut c, "jammer enabled", |s| {
        s.world.as_ref().unwrap().tiles[2349].flags & 64 != 0
    });
    assert!(c.session.activate_tile([51, 24]).unwrap());
    wait(&mut c, "arrived", |s| {
        s.avatars.local().unwrap().position[0] == 48. * 32.
    });
    let mut guest = join_guest("Visitor");
    wait(&mut guest, "monitor online", |s| {
        s.world.as_ref().unwrap().tiles[2350].flags & 64 != 0
    });
    move_to(&mut c, [1600., 768.]);
    move_to(&mut guest, [1632., 704.]);
    edit(&mut c, [51, 22]);
    wait(&mut c, "punch blocked", |s| {
        s.console.iter().any(|m| m.contains("punches are jammed"))
    });
    guest.poll();
    assert_eq!(guest.session.avatars.local().unwrap().position[0], 1632.);
    edit(&mut c, [49, 23]);
    wait(&mut c, "jammer off", |s| {
        s.world.as_ref().unwrap().tiles[2349].flags & 64 == 0
    });
    edit(&mut c, [51, 22]);
    c.poll();
    wait(&mut guest, "punch moves player", |s| {
        s.avatars.local().unwrap().position[0] == 1664.
    });
    c.session.leave_world().unwrap();
    c.poll();
    wait(&mut guest, "monitor offline", |s| {
        s.world.as_ref().unwrap().tiles[2350].flags & 64 == 0
    });
}

#[test]
#[ignore = "requires fresh paired TEST and BUYWINGS listeners"]
fn door_between_fixture_worlds() {
    let mut c = join_guest("Traveler");
    for (world, target) in [("BUYWINGS", "BUYWINGS"), ("TEST", "TEST:HOME")] {
        c.session.send_chat("/give 12 1").unwrap();
        wait(&mut c, "door given", |s| s.inventory.quantity(12) == 1);
        c.session.inventory.select(12);
        edit(&mut c, [51, 24]);
        wait(&mut c, "door placed", |s| {
            s.world.as_ref().unwrap().tiles[2451].foreground == 12
        });
        c.session.inventory.select(32);
        edit(&mut c, [51, 24]);
        dialog(&mut c, "door_edit");
        let d = c.session.dialog.as_mut().unwrap();
        d.inputs
            .iter_mut()
            .find(|i| i.name == "door_target")
            .unwrap()
            .value = target.into();
        d.inputs
            .iter_mut()
            .find(|i| i.name == "door_id")
            .unwrap()
            .value = "HOME".into();
        if let Some(public) = d.checkboxes.iter_mut().find(|c| c.name == "checkbox_locked") {
            public.checked = true;
        }
        c.session.close_dialog(true);
        wait(&mut c, "door configured", |s| {
            s.world.as_ref().unwrap().tiles[2451].flags & 128 != 0
        });
        assert!(c.session.activate_tile([51, 24]).unwrap());
        wait(&mut c, "world changed", |s| {
            s.world.as_ref().is_some_and(|w| w.name == world.as_bytes())
                && s.avatars.local().is_some()
        });
    }
    wait(&mut c, "arrival at HOME", |s| {
        s.avatars.local().unwrap().position[0] == 51. * 32.
    });
}

#[test]
#[ignore = "requires fresh isolated modern listener"]
fn gates_and_walk_in_portals() {
    let mut c = join_guest("GateProbe");
    for (id, x, y) in [(598, 49, 23), (544, 51, 24), (546, 48, 24), (12, 51, 23)] {
        c.session.send_chat(&format!("/give {id} 1")).unwrap();
        wait(&mut c, "give", |s| s.inventory.quantity(id) == 1);
        c.session.inventory.select(id);
        edit(&mut c, [x, y]);
        wait(&mut c, "placement", |s| {
            s.world.as_ref().unwrap().tiles[(x + y * 100) as usize].foreground == id
                && s.inventory.quantity(id) == 0
        });
    }
    c.session.inventory.select(18);
    assert!(c.session.activate_tile([51, 23]).unwrap());
    wait(&mut c, "unset door feedback", |s| {
        s.interaction_hint.contains("set a destination")
    });
    for open in [true, false] {
        edit(&mut c, [49, 23]);
        wait(&mut c, "gate toggle", |s| {
            let t = &s.world.as_ref().unwrap().tiles[2349];
            t.foreground == 598 && (t.flags & 64 != 0) == open
        });
    }
    c.session.inventory.select(32);
    for (x, y, id, target) in [
        (51, 24, "ORANGE", ":BLUE"),
        (48, 24, "BLUE", ":ORANGE"),
        (51, 23, "DOOR", "BLUE"),
    ] {
        edit(&mut c, [x, y]);
        dialog(&mut c, "door_edit");
        let d = c.session.dialog.as_mut().unwrap();
        for (key, value) in [("door_id", id), ("door_target", target)] {
            d.inputs.iter_mut().find(|i| i.name == key).unwrap().value = value.into();
        }
        if let Some(public) = d.checkboxes.iter_mut().find(|c| c.name == "checkbox_locked") {
            public.checked = true;
        }
        c.session.close_dialog(true);
        wait(&mut c, "portal saved", |s| {
            s.world.as_ref().unwrap().tiles[(x + y * 100) as usize].flags & 128 != 0
        });
    }
    move_to(&mut c, [1632., 768.]);
    wait(&mut c, "walk through orange", |s| {
        s.avatars.local().unwrap().position[0] == 1536.
    });
    c.move_players(crate::avatar::Input::default(), 0.);
    std::thread::sleep(Duration::from_millis(250));
    c.poll();
    assert_eq!(c.session.avatars.local().unwrap().position[0], 1536.);
    move_to(&mut c, [1600., 768.]);
    move_to(&mut c, [1536., 768.]);
    wait(&mut c, "re-enter blue", |s| {
        s.avatars.local().unwrap().position[0] == 1632.
    });
    move_to(&mut c, [1632., 736.]);
    let tile = c.session.standing_door().unwrap();
    assert_eq!(tile, [51, 23]);
    assert!(c.session.activate_tile(tile).unwrap());
    wait(&mut c, "bare local ID", |s| {
        s.avatars.local().unwrap().position[0] == 1536.
    });
}

#[test]
#[ignore = "requires fresh isolated modern listener"]
fn catalog_special_tiles() {
    let mut c = join_guest("Catalog");
    for (name, kind, x, y) in [
        ("Display Block", 23, 49, 23),
        ("Vending Machine", 24, 51, 24),
        ("Mannequin", 14, 48, 24),
        ("Display Shelf", 43, 51, 23),
        ("GrowScan 9000", 66, 50, 23),
    ] {
        let id = c
            .session
            .items
            .as_ref()
            .unwrap()
            .records
            .iter()
            .find(|i| i.name == name.as_bytes())
            .expect(name)
            .id as u16;
        c.session.send_chat(&format!("/give {id} 1")).unwrap();
        wait(&mut c, name, |s| s.inventory.quantity(id) == 1);
        c.session.inventory.select(id);
        edit(&mut c, [x, y]);
        wait(&mut c, name, |s| {
            let t = &s.world.as_ref().unwrap().tiles[(x + y * 100) as usize];
            t.foreground == id
                && matches!(t.extra,Some(crate::world::TileExtra::Known{kind:k,..}) if k==kind)
                && s.inventory.quantity(id) == 0
        });
    }
}

#[test]
#[ignore = "requires fresh isolated modern listener"]
fn adventure_door_primary_click() {
    let mut c = join_guest("DoorClick");
    move_to(&mut c, [46. * 32., 768.]);
    assert!(c.session.activate_nearby().unwrap());
    wait(&mut c, "portal", |s| {
        s.avatars.local().unwrap().position[0] == 54. * 32.
    });
    std::thread::sleep(Duration::from_millis(220));
    c.poll();
    c.session.inventory.select(18);
    assert!(
        c.session
            .primary_pointer([54. * 32. + 16., 784.], true)
            .unwrap()
    );
    dialog(&mut c, "adventure_door");
    click(&mut c, "button1");
    wait(&mut c, "adventure return", |s| {
        s.avatars.local().unwrap().position[0] == 46. * 32.
    });
}

/// Surgery on a placed Surg-E robot (ClientDialog::HandleSurgE @00697ad0):
/// the wrench opens the surgery dialog, a tool turn consumes the tool and
/// redraws it, and giving up destroys the robot.
#[test]
#[ignore = "requires fresh isolated modern listener"]
fn surgery_robot_loopback() {
    let mut c = join_guest("Surgeon");
    for (id, n) in [(4296, 1), (1258, 5)] {
        c.session.send_chat(&format!("/give {id} {n}")).unwrap();
        wait(&mut c, "given", |s| s.inventory.quantity(id) == n);
    }
    assert!(c.session.inventory.select(4296));
    edit(&mut c, [51, 24]);
    wait(&mut c, "robot placed", |s| {
        s.world.as_ref().unwrap().tiles[2451].foreground == 4296
    });
    c.session.inventory.select(32);
    edit(&mut c, [51, 24]);
    wait(&mut c, "surgery started", |s| {
        s.console.iter().any(|l| l.contains("performing surgery"))
    });
    dialog(&mut c, "surgery");
    click(&mut c, "tool1258");
    wait(&mut c, "sponge used", |s| s.inventory.quantity(1258) == 4);
    dialog(&mut c, "surgery");
    click(&mut c, "cancel");
    wait(&mut c, "gave up", |s| {
        s.console.iter().any(|l| l.contains("couldn't save them"))
            && s.world.as_ref().unwrap().tiles[2451].foreground == 0
    });
}

/// Reference dialogs on the C++ server: a mailbox letter from a visitor and a
/// mutual friend request (dialogs.md sections 4 and 7). The first TEST player
/// owns the world lock, so the visitor cannot edit the owner's tiles.
#[test]
#[ignore = "requires C++ server with v27 catalog on loopback, GT_FIXTURE_PORT"]
fn dialog_containers_loopback() {
    let mut owner = join_guest("BoxOwner");
    owner.session.send_chat("/give 656 1").unwrap();
    wait(&mut owner, "mailbox given", |s| s.inventory.quantity(656) == 1);
    assert!(owner.session.inventory.select(656));
    edit(&mut owner, [51, 23]);
    wait(&mut owner, "mailbox placed", |s| {
        s.world.as_ref().unwrap().tiles[2351].foreground == 656
    });
    let mut visitor = join_guest("Letter");
    wait(&mut visitor, "mailbox seen", |s| {
        s.world.as_ref().unwrap().tiles[2351].foreground == 656
    });
    visitor.session.inventory.select(32);
    edit(&mut visitor, [51, 23]);
    dialog(&mut visitor, "mailbox_edit");
    visitor
        .session
        .dialog
        .as_mut()
        .unwrap()
        .inputs
        .iter_mut()
        .find(|i| i.name == "sign_text")
        .unwrap()
        .value = "hello owner".into();
    click(&mut visitor, "send");
    visitor.poll();
    wait(&mut owner, "mail flag", |s| {
        s.world.as_ref().unwrap().tiles[2351].flags & 0x40 != 0
    });
    owner.session.inventory.select(32);
    edit(&mut owner, [51, 23]);
    dialog(&mut owner, "mailbox_edit");
    click(&mut owner, "clear");
    wait(&mut owner, "mailbox emptied", |s| {
        s.world.as_ref().unwrap().tiles[2351].flags & 0x40 == 0
    });

    // Friend request, then the reverse request links both players.
    let visitor_id = visitor.session.avatars.local_id.unwrap();
    let owner_id = owner.session.avatars.local_id.unwrap();
    wait(&mut owner, "visitor avatar", |s| s.avatars.actors.contains_key(&visitor_id));
    let deadline = Instant::now() + Duration::from_secs(3);
    while !owner.session.wrench_player(visitor_id).unwrap() {
        assert!(Instant::now() < deadline);
        owner.poll();
        std::thread::sleep(Duration::from_millis(20));
    }
    dialog(&mut owner, "popup");
    click(&mut owner, "friend_add");
    owner.poll();
    wait(&mut visitor, "friend request", |s| {
        s.console.iter().any(|l| l.contains("FRIEND REQUEST"))
    });
    let deadline = Instant::now() + Duration::from_secs(3);
    while !visitor.session.wrench_player(owner_id).unwrap() {
        assert!(Instant::now() < deadline);
        visitor.poll();
        std::thread::sleep(Duration::from_millis(20));
    }
    dialog(&mut visitor, "popup");
    click(&mut visitor, "friend_add");
    visitor.poll();
    for c in [&mut owner, &mut visitor] {
        wait(c, "friends added", |s| {
            s.console.iter().any(|l| l.contains("FRIEND ADDED"))
        });
    }
    owner.session.hud_request("friends").unwrap();
    dialog(&mut owner, "socialportal");
    click(&mut owner, "showfriend");
    dialog(&mut owner, "friends");
    assert!(owner.session.dialog.as_ref().unwrap().records.iter().any(|r| {
        matches!(r, crate::dialog::Record::Button { name, .. } if name.parse::<u32>().is_ok())
    }));
}
