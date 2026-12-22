use super::*;

const CALF: u16 = 870;

fn db() -> Option<ItemDatabase> {
    let root = std::path::PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join("Growtopia/cache/items.dat");
    Some(ItemDatabase::parse_offline(&std::fs::read(root).ok()?).unwrap())
}
fn owner(item: u16) -> Owner {
    let mut clothing = [0; 9];
    clothing[5] = item;
    Owner {
        feet: [1000., 500.],
        size: [20., 30.],
        speed: [0.; 2],
        left: false,
        grounded: true,
        dead: false,
        resting: true,
        asleep: false,
        dancing: false,
        punch: None,
        punch_type: 0,
        arm: 0.,
        clothing,
        hidden: false,
        ..Owner::default()
    }
}
fn run(pet: &mut Pet, owner: &Owner, db: &ItemDatabase, seconds: f32) -> Vec<Puff> {
    (0..(seconds / 0.017) as i32).flat_map(|_| pet.update(owner, db, 0.017)).collect()
}

#[test]
fn a_pet_appears_behind_its_owner_with_a_puff_and_leaves_with_one() {
    let Some(db) = db() else { return };
    let (mut pet, mut o) = (Pet::default(), owner(CALF));
    let puffs = pet.update(&o, &db, 0.017);
    assert_eq!(puffs, [Puff { kind: 1, at: [984., 484.], angle: 0., value: 1., value2: 0. }]);
    assert_eq!((pet.item, pet.pos), (CALF, [984., 500.]));
    assert!(run(&mut pet, &o, &db, 1.2).is_empty());
    assert_eq!(pet.scale, 1.);
    o.clothing[5] = 0;
    assert_eq!(pet.update(&o, &db, 0.017).len(), 1);
    assert_eq!(pet.item, 0);
    // Hidden owners change pets silently, and flag bit 4 hides Rayman's Fist.
    o.clothing[5] = CALF;
    o.hidden = true;
    assert!(pet.update(&o, &db, 0.017).is_empty());
    let fist = Owner { no_fist_pet: true, ..owner(RAYMANS_FIST) };
    let mut pet = Pet::default();
    pet.update(&fist, &db, 0.017);
    assert_eq!(pet.item, 0);
}

#[test]
fn a_walking_pet_trails_twenty_steps_behind() {
    let Some(db) = db() else { return };
    let (mut pet, mut o) = (Pet::default(), owner(CALF));
    pet.update(&o, &db, 0.017);
    o.speed = [200., 0.];
    for step in 1..=60 {
        o.feet[0] += 200. * 0.017;
        pet.update(&o, &db, 0.017);
        if step == 18 {
            assert_eq!(pet.pos, [984., 500.]);
        }
    }
    let behind = o.heel()[0] - pet.pos[0];
    assert!((behind - 19. * 3.4).abs() < 0.1, "{behind}");
    assert!((1..=2).contains(&pet.look(&o, 0, false).frame) || pet.look(&o, 0, false).frame == 0);
    // A long way off it is put straight at its place.
    o.feet = [3000., 900.];
    o.speed = [0.; 2];
    run(&mut pet, &o, &db, 0.5);
    assert_eq!(pet.pos, [2984., 900.]);
}

#[test]
fn frames_follow_the_delayed_step_and_the_punch() {
    let Some(db) = db() else { return };
    let (mut pet, mut o) = (Pet::default(), owner(CALF));
    run(&mut pet, &o, &db, 0.1);
    assert_eq!(pet.look(&o, 0, false).frame, 0);
    pet.steps[0].grounded = false;
    pet.steps[0].speed = [0., -50.];
    assert_eq!(pet.look(&o, 0, false).frame, 3);
    pet.steps[0].speed = [0., 50.];
    assert_eq!(pet.look(&o, 0, false).frame, 4);
    // A flame punch to the left turns the pet and keeps it attacking.
    o.punch = Some(([900., 480.], 0.));
    pet.attack(0.1, Some([900., 480.]));
    pet.update(&o, &db, 0.017);
    let look = pet.look(&o, 0, false);
    assert_eq!((look.frame, look.left), (5, true));
    // An ordinary punch does not involve the pet.
    let mut pet = Pet::default();
    o.punch_type = 0;
    pet.update(&o, &db, 0.017);
    assert_eq!(pet.attack_time, 0.);
}

#[test]
fn sleepers_settle_on_their_owner_and_snore() {
    let Some(db) = db() else { return };
    let id = db.records.iter().find(|i| i.audio_volume == 5 && i.visual_effect == 6 && i.id != 0x1de0 && i.id != 0x3010);
    let id = id.unwrap().id as u16;
    let (mut pet, o) = (Pet::default(), owner(id));
    let puffs = run(&mut pet, &o, &db, 14.);
    assert_eq!(pet.frame, 2);
    assert!(distance(pet.pos, [1000., 475.]) <= 7., "{:?}", pet.pos);
    assert!(puffs.iter().any(|p| p.kind == 5));
    assert!((4..=5).contains(&pet.look(&o, 0, false).frame));
}

#[test]
fn every_class_stays_near_its_owner() {
    let Some(db) = db() else { return };
    let mut classes = std::collections::BTreeSet::new();
    for item in db.records.iter().filter(|i| sheet(i).is_some()) {
        if !classes.insert(item.audio_volume) {
            continue;
        }
        let (mut pet, mut o) = (Pet::default(), owner(item.id as u16));
        for frame in 0..1200 {
            o.speed = if frame % 400 < 150 { [240., 0.] } else { [0.; 2] };
            o.resting = o.speed[0] == 0.;
            o.grounded = frame % 100 < 80;
            o.feet[0] += o.speed[0] * 0.017;
            pet.update(&o, &db, 0.017);
            assert!(distance(pet.pos, o.feet) < 720., "class {} at {:?}", item.audio_volume, pet.pos);
            let look = pet.look(&o, 0, true);
            assert!((0..16).contains(&look.frame), "class {}", item.audio_volume);
        }
    }
    assert!(classes.len() > 25, "{classes:?}");
}

#[test]
fn the_twin_hat_adds_a_second_pet() {
    let Some(db) = db() else { return };
    let (mut pet, mut o) = (Pet::default(), owner(CALF));
    o.clothing[0] = TWIN_HAT;
    run(&mut pet, &o, &db, 1.);
    assert_eq!(pet.twin, Some([950., 500.]));
}

#[test]
fn special_pets_are_left_to_their_own_renderers() {
    let Some(db) = db() else { return };
    let drawn = db.records.iter().filter(|i| sheet(i).is_some()).count();
    assert!(drawn > 300, "{drawn}");
    // Snow Cone Pet has a class of its own, Mechasaurus Rex an ItemRenderers XML.
    assert!(sheet(&db.records[11460]).is_none() && sheet(&db.records[15514]).is_none());
}

#[test]
fn every_drawn_pet_has_a_sheet_that_loads_and_paints() {
    let Some(db) = db() else { return };
    let root = std::path::PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap()).join("Growtopia");
    if !root.join("game").is_dir() {
        return;
    }
    let mut player = crate::avatar::Player::spawn(b"spawn|avatar\nnetID|1\nname|Probe\ntype|local\ninvis|0\nmstate|0\nsmstate|0\nposXY|60|60\ncolrect|0|0|20|30\n").unwrap();
    let mut view = crate::world_view::WorldRenderer::default();
    let camera = Camera { origin: [0.; 2], zoom: 2. };
    let mut blank = Vec::new();
    // PET_SHEET=file writes all of them on one picture, to look at.
    let mut sheet_png = Canvas::new(1280, 1280);
    sheet_png.fill([90, 140, 200, 255]);
    let mut slot = 0;
    let mut seen = std::collections::HashSet::new();
    for item in db.records.iter().filter(|i| sheet(i).is_some()) {
        if !seen.insert((item.audio_volume, sheet(item).unwrap())) {
            continue;
        }
        view.load_item(item.id as u16, &db, &root, &root.join("cache")).unwrap();
        player.clothing[5] = item.id as u16;
        let mut pet = Pet::default();
        let o = Owner::of(&player, false);
        run(&mut pet, &o, &db, 1.2);
        let mut canvas = Canvas::new(320, 320);
        canvas.fill([0; 4]);
        pet.draw(&mut canvas, &view.textures, &camera, &player, &db, 3710, Duration::ZERO);
        let at = [100. - (slot % 13) as f32 * 49., 60. - (slot / 13) as f32 * 45.];
        let at = Camera { origin: [at[0] - 70., at[1] - 10.], zoom: 2. };
        if slot < 182 {
            pet.draw(&mut sheet_png, &view.textures, &at, &player, &db, 3710, Duration::ZERO);
        }
        slot += 1;
        if canvas.pixels.iter().all(|&p| p == 0) {
            let t = view.textures.get(sheet(item).unwrap());
            blank.push((item.id, item.audio_volume, t.map(|t| [t.width, t.height, t.original_width, t.original_height])));
        }
    }
    if let Some(path) = std::env::var_os("PET_SHEET") {
        sheet_png.write_png(std::path::Path::new(&path)).unwrap();
    }
    // The 5.63 install itself lacks some sheets; those pets stay invisible until it has them.
    blank.retain(|b| b.2.is_some());
    assert!(blank.is_empty(), "{blank:?}");
}
