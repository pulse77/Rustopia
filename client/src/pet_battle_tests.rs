use super::*;

const XML: &str = r#"<Pets><!-- <Pet itemID="ITEM_ID_CALF_LEASH"></Pet> -->
<Pet itemID="ITEM_ID_PET_CYCLOPS"><Name>"Cy"</Name><PowerName>"Rock &amp; Roll"</PowerName>
<Element>"AIR"</Element><Damage>5</Damage><PowerType>"ATTACK"</PowerType><PowerFlags>16</PowerFlags>
<AnimType>"HOP_SPLAT"</AnimType><PowerParticle>43</PowerParticle><HitParticle>11</HitParticle>
<PowerParticleV2>47</PowerParticleV2><HitParticleV2>1</HitParticleV2>
<PowerSound>"audio/a.wav"</PowerSound><PowerHitSound>""</PowerHitSound>
<BattleAnimation file="game/x.rttex" frameSize="32,32"><Animation type="Attack" frameInterval="100">
<Frame>0,1</Frame><Frame>1, 1</Frame></Animation></BattleAnimation></Pet>
<Pet itemID="ITEM_ID_COOL_CAPYBARA"><CageIcon file="game/pets/a.rttex" frameSize="64,32" frame="1, 2"/></Pet>
<Pet itemID="ITEM_ID_UNKNOWN"></Pet></Pets>"#;

#[test]
fn pet_definitions_are_read_by_item_name() {
    let defs = parse(XML);
    assert_eq!(defs.len(), 2);
    let cage = defs[1].cage.as_ref().unwrap();
    assert_eq!((cage.file.as_str(), cage.size, cage.frame), ("game/pets/a.rttex", [64, 32], [1, 2]));
    assert!(defs[0].cage.is_none());
    let d = &defs[0];
    assert_eq!((d.item, d.power_name.as_str(), d.element, d.power), (16460, "Rock & Roll", 2, Power::Attack));
    assert_eq!((d.flags, d.anim, d.shot, d.hit, d.emitter), (16, 10, 43, 11, 47));
    assert_eq!((d.sound.as_str(), d.hit_sound.as_str()), ("audio/a.wav", ""));
    let a = d.animation.as_ref().unwrap();
    assert_eq!((a.file.as_str(), &a.clips[1]), ("game/x.rttex", &(100, vec![[0, 1], [1, 1]])));
    // Every pet of the installed game has a known item.
    let installed = super::defs();
    assert!(installed.is_empty() || installed.len() >= 199, "{}", installed.len());
}

fn db() -> Option<ItemDatabase> {
    let root = std::path::PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join("Growtopia/cache/items.dat");
    if defs().is_empty() {
        return None;
    }
    Some(ItemDatabase::parse_offline(&std::fs::read(root).ok()?).unwrap())
}
fn state(powers: [u16; 3], foe: i32) -> Vec<u8> {
    let mut b = 0u32.to_le_bytes().to_vec();
    let string = |b: &mut Vec<u8>, s: &str| {
        b.extend((s.len() as u16).to_le_bytes());
        b.extend(s.as_bytes());
    };
    for id in [7, foe] {
        string(&mut b, "Side");
        b.extend(id.to_le_bytes());
        b.extend([20, 9]);
        b.extend(1500i32.to_le_bytes());
        for name in ["One", "Two"] {
            string(&mut b, name);
            b.extend([150i32, 150].map(i32::to_le_bytes).concat());
            for power in powers {
                b.extend(i32::from(power).to_le_bytes());
                b.extend(3000i32.to_le_bytes());
            }
        }
        b.extend([0; 90]);
    }
    b
}
fn players() -> Players {
    let mut players = Players::default();
    let spawn = b"spawn|avatar\nnetID|7\nname|Probe\ntype|local\ninvis|0\nmstate|0\nsmstate|0\nposXY|400|290\ncolrect|0|0|20|30\n";
    players.actors.insert(7, Player::spawn(spawn).unwrap());
    players.local_id = Some(7);
    players
}
fn attack() -> Option<&'static Def> {
    defs().iter().find(|d| d.power == Power::Attack && d.anim == 2 && d.shot != 0)
}
const ID: i32 = 3;
fn send(players: &mut Players, db: &ItemDatabase, event: u8, [a, b, c, d]: [i32; 4], f: f32) -> Reply {
    let e = Event { event, a, b, battle: ID, c, d, f };
    players.pet_battle_event(e, &[], db, Duration::ZERO).unwrap()
}
fn start(db: &ItemDatabase) -> (Players, Reply) {
    let mut players = players();
    let item = attack().unwrap().item;
    let e = Event { event: 1, battle: ID, ..Event::default() };
    let reply = players.pet_battle_event(e, &state([item; 3], -1), db, Duration::ZERO).unwrap();
    (players, reply)
}

#[test]
fn a_battle_starts_with_music_and_ends_quietly() {
    let Some(db) = db() else { return };
    let (mut p, reply) = start(&db);
    assert_eq!(reply.sounds[0].0, "audio/gong.wav");
    assert_eq!(reply.music, Some(Some("audio/mp3/theme4.mp3")));
    assert!(p.local().unwrap().extra.pet_battle && p.pet_battles.flash.is_some());
    let (battle, side) = p.pet_battle().unwrap();
    assert_eq!(side, 0);
    // The trainer stands on tile (20, 9), to the right.
    assert_eq!(battle.sides[1].owner.feet, [656., 320.]);
    assert!(!battle.sides[0].owner.left && battle.sides[1].owner.left);
    assert_eq!(p.battle_weather(), None);
    send(&mut p, &db, 11, [0, 0, 0x2d, 0], 0.);
    assert_eq!(p.battle_weather(), Some(29));
    assert_eq!(send(&mut p, &db, 2, [0; 4], 0.).music, Some(None));
    assert!(p.pet_battle().is_none() && !p.local().unwrap().extra.pet_battle);
    // A battle of players who are not here is not kept; a cut one is an error.
    let e = Event { event: 1, battle: ID, ..Event::default() };
    let item = attack().unwrap().item;
    assert_eq!(p.pet_battle_event(e, &state([item; 3], 99), &db, Duration::ZERO), Ok(Reply::default()));
    assert!(p.pet_battle_event(e, &state([item; 3], -1)[..90], &db, Duration::ZERO).is_err());
    assert!(p.pet_battles.list.is_empty());
}

#[test]
fn a_power_shoots_hurts_and_cools_down() {
    let Some(db) = db() else { return };
    let (mut p, _) = start(&db);
    let def = attack().unwrap();
    for _ in 0..60 {
        p.update_pet_battles(0.017, Duration::ZERO);
    }
    assert_eq!(p.choose_battle_action(1), Some((ID, 2)));
    assert_eq!(p.choose_battle_action(1), None);
    let reply = send(&mut p, &db, 4, [0, 1, i32::from(def.item), 0], 9000.);
    assert!(reply.puffs.iter().any(|q| q.kind == def.shot), "{reply:?}");
    let battle = &p.pet_battles.list[0];
    assert_eq!(battle.sides[0].queued, None);
    assert_eq!(battle.sides[0].pets[0].cooldowns, [9000; 3]);
    assert_eq!(battle.sides[0].swap, 2000);
    assert_eq!((battle.sides[0].pets[0].action, battle.sides[1].pets[0].hit_timer), (act::SHOOT, 0.1));
    // A critical hit, with its yellow number.
    let reply = send(&mut p, &db, 6, [1, 0, 40, 110], 2.);
    assert_eq!(reply.puffs.iter().map(|q| (q.kind, q.value)).collect::<Vec<_>>(), [(11, 1.), (173, 40.)]);
    let mut hit = false;
    for _ in 0..12 {
        p.update_pet_battles(0.017, Duration::ZERO);
        hit |= p.pet_battles.list[0].sides[1].pets[0].action == act::HIT;
    }
    assert!(hit);
    // Beaten: it lies on its back behind its owner.
    send(&mut p, &db, 6, [1, 0, 110, 0], 0.);
    for _ in 0..60 {
        p.update_pet_battles(0.017, Duration::ZERO);
    }
    let foe = &p.pet_battles.list[0].sides[1].pets[0];
    assert_eq!((foe.action, foe.pet.pos), (act::DEAD, [672., 304.]));
}

#[test]
fn statuses_lock_powers_and_speed_up_cooldowns() {
    let Some(db) = db() else { return };
    let (mut p, _) = start(&db);
    send(&mut p, &db, 5, [0, status::FROZEN as i32, 1, 1], 5000.);
    let side = &p.pet_battles.list[0].sides[0];
    assert_eq!((side.pets[0].cooldowns, side.swap), ([5000; 3], 5000));
    send(&mut p, &db, 5, [0, status::FROZEN as i32, 0, 0], 0.);
    assert!(!p.pet_battles.list[0].sides[0].has(status::FROZEN));
    send(&mut p, &db, 5, [0, status::RUSH as i32, 1, 1], 5000.);
    p.update_pet_battles(0.5, Duration::ZERO);
    let battle = &p.pet_battles.list[0];
    assert_eq!((battle.sides[0].swap, battle.sides[1].swap), (4000, 1000));
    // Swapping needs the pet that waits, and tells the front pet to rest.
    let item = i32::from(attack().unwrap().item);
    send(&mut p, &db, 3, [0, 0, item + 1, 2000], 8000.);
    assert_eq!(p.pet_battles.list[0].sides[0].pets[0].name, "One");
    send(&mut p, &db, 3, [0, 0, item, 2000], 8000.);
    let side = &p.pet_battles.list[0].sides[0];
    assert_eq!((side.pets[0].name.as_str(), side.swap), ("Two", 8000));
    // The battle leaves with its player.
    p.actors.clear();
    assert_eq!(p.update_pet_battles(0.017, Duration::ZERO).music, Some(None));
}

#[test]
fn the_leash_shows_the_servers_pet_until_it_fights() {
    let Some(db) = db() else { return };
    let item = attack().unwrap().item;
    let mut owner = Owner { feet: [1000., 500.], size: [20., 30.], ..Owner::default() };
    owner.clothing[7] = LEASH;
    let mut pet = Pet::default();
    pet.update(&owner, &db, 0.017);
    assert_eq!(pet.item, 0);
    owner.leash_pet = item;
    assert_eq!(pet.update(&owner, &db, 0.017).len(), 1);
    assert_eq!(pet.item, item);
}

#[test]
fn every_battle_pet_is_drawn() {
    let Some(db) = db() else { return };
    let missing: Vec<_> = defs()
        .iter()
        .filter(|d| d.animation.is_none() && crate::pets::battle_sheet(&db.records[usize::from(d.item)]).is_none())
        .map(|d| {
            let i = &db.records[usize::from(d.item)];
            (d.item, i.visual_effect, i.audio_volume, String::from_utf8_lossy(&i.extra_file).into_owned())
        })
        .collect();
    // The Discoball Companion names no sheet, and its file does not draw in battles.
    assert!(missing.iter().all(|m| m.0 == 15278), "{missing:?}");
}

/// A battle drawn with the installed game's art. GT_BATTLE_PICTURE names a PNG to keep.
#[test]
fn a_battle_draws_its_pets_bars_and_slots() {
    let Some(db) = db() else { return };
    let root = std::path::PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap()).join("Growtopia");
    let Ok(res) = Resources::load(&root) else { return };
    let (mut world, _, _) = crate::avatar::tests::scene();
    (world.width, world.height) = (100, 60);
    let mut tile = world.tiles[0].clone();
    (tile.foreground, tile.background) = (0, 0);
    world.tiles = vec![tile; 6000];
    for tile in &mut world.tiles[1000..] {
        (tile.foreground, tile.background) = (2, 14);
    }
    let (mut p, _) = start(&db);
    p.zoom = 2.;
    for step in 0..75 {
        if step == 55 {
            send(&mut p, &db, 5, [1, status::BURNING as i32, 1, 1], 9000.);
            send(&mut p, &db, 4, [0, 1, i32::from(attack().unwrap().item), 0], 9000.);
            let hit = send(&mut p, &db, 6, [1, 0, 60, 90], 2.);
            for q in hit.puffs {
                let add = crate::particles::Add { angle: q.angle, value: q.value, ..Default::default() };
                p.effects.native.add(q.kind, q.at, add);
            }
        }
        p.update_pet_battles(0.017, Duration::ZERO);
    }
    let mut renderer = crate::world_view::WorldRenderer::default();
    let cache = root.join("cache");
    renderer.load(&world, &db, &root, &cache).unwrap();
    for id in p.battle_items() {
        renderer.load_item(id, &db, &root, &cache).unwrap();
    }
    let hud = crate::world_hud::Hud { inventory_open: false, console_open: false, ..Default::default() };
    p.visual_time = Duration::from_secs(5);
    let picture = |p: &Players| {
        let mut c = Canvas::new(1024, 768);
        renderer.draw_with_hud(&mut c, &res, &world, &db, p, &Default::default(), &hud, &[]);
        c
    };
    let c = picture(&p);
    let slots: Vec<_> = c.hits.iter().filter(|h| matches!(h.action, Action::BattleSlot(_))).collect();
    assert_eq!(slots.len(), 4);
    if let Some(path) = std::env::var_os("GT_BATTLE_PICTURE") {
        c.write_png(std::path::Path::new(&path)).unwrap();
    }
    let green = |c: &Canvas| c.pixels.chunks(4).filter(|v| v[..3] == [0, 255, 0]).count();
    assert!(green(&c) > 2000);
    send(&mut p, &db, 2, [0; 4], 0.);
    let after = picture(&p);
    assert!(green(&after) == 0 && !after.hits.iter().any(|h| matches!(h.action, Action::BattleSlot(_))));
}

#[test]
fn powers_launch_emitters_at_their_target() {
    // Without the game the battle file is missing, so the moves are made by hand.
    let mut reply = Reply::default();
    reply.launch_emitter(0, [1., 2.], [3., 4.]);
    assert!(reply.emits.is_empty());
    reply.launch_emitter(47, [1., 2.], [3., 4.]);
    assert_eq!(reply.emits, [Emit { target: [3., 4.], ..Emit::new(47, [1., 2.]) }]);

    let Some(db) = db() else { return };
    let (mut p, _) = start(&db);
    let count = |p: &mut Players, action, emitter| {
        let (mut reply, mut rand) = (Reply::default(), Rand::seeded(3));
        let side = &mut p.pet_battles.list[0].sides[0];
        let aim = [500., 300.];
        let shot = Move { action, time: 0.02, to: aim, aim, shot: 0, emitter, sound: "", hit_shot: 0, hit_sound: "" };
        side.pets[0].perform(shot, &mut rand, &mut reply);
        let first = reply.emits.len();
        for _ in 0..4 {
            side.pets[0].step(&side.owner, 0.01, &mut rand, &mut reply);
        }
        assert!(reply.emits.iter().all(|e| e.kind == emitter) && reply.puffs.is_empty());
        (first, reply.emits.len())
    };
    for (action, all) in [
        (act::CHARGE, (1, 1)),
        (act::SHOOT, (1, 1)),
        (act::COMET, (1, 1)),
        (act::SPLAT, (10, 10)),
        (act::HOP_SPLAT, (0, 10)),
        (act::DANCE, (0, 0)),
    ] {
        assert_eq!(count(&mut p, action, 53), all, "action {action}");
        assert_eq!(count(&mut p, action, 0), (0, 0));
    }
    // A stream sends one out with every frame that it lasts.
    let (first, all) = count(&mut p, act::STREAM, 206);
    assert!(first == 0 && (2..=3).contains(&all));
}
