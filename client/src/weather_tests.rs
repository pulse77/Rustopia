use super::*;
use crate::{assets, items::ItemDatabase, render::Canvas, world_view::WorldRenderer};
use std::path::PathBuf;

/// Installed modern catalogue: weather machine -> weather ID.
const MACHINES: &[(usize, u16)] = &[
    (932, 4), (934, 2), (946, 3), (984, 5), (1210, 8), (1364, 11), (1490, 10), (1750, 15),
    (2046, 17), (2284, 18), (2744, 19), (3252, 20), (3446, 21), (3534, 22), (3694, 28),
    (3832, 29), (4242, 30), (4486, 31), (4776, 32), (4892, 33), (5000, 34), (5112, 35),
    (5654, 36), (5716, 37), (6280, 41), (6854, 42), (7644, 44), (8836, 48), (8896, 47),
    (10286, 51), (11880, 59), (12054, 60), (12056, 61), (12408, 62), (12844, 64), (13004, 65),
    (13070, 66), (13640, 69), (13690, 70), (14032, 71), (14094, 72), (14598, 76), (14802, 77),
    (15150, 79), (15240, 80), (15764, 81), (15802, 82), (15860, 83), (16094, 85), (16282, 87),
    (16406, 88),
];

fn world(size: [u32; 2]) -> World {
    let tile = crate::world::Tile {
        component: None,
        foreground: 0,
        background: 0,
        parent: 0,
        flags: 0,
        extra: None,
        received_at: Default::default(),
        damage: Default::default(),
        effect_timer: Default::default(),
        popped_until: Default::default(),
    };
    World {
        respawn_timeout: false,
        adventure: Default::default(),
        battle_weather: None,
        version: 27,
        flags: 0,
        name: b"WX".to_vec(),
        width: size[0],
        height: size[1],
        tiles: vec![tile; (size[0] * size[1]) as usize],
        world_lock: None,
        objects: vec![],
        last_object_uid: 0,
        environment: Some(crate::world::WorldEnvironment { fields: [0; 4], value: 0 }),
        serialization: None,
    }
}
fn place(w: &mut World, at: usize, item: u16, kind: u8, bytes: Vec<u8>) {
    w.tiles[at].foreground = item;
    w.tiles[at].extra = Some(TileExtra::Known { kind, bytes });
}
fn lock(w: &mut World, mascot: u32) {
    w.world_lock = Some(0);
    w.tiles[0].extra = Some(TileExtra::Lock(crate::world::LockData {
        modern_tail: None,
        flags: 0,
        owner: 1,
        access: vec![],
        guild: Some(crate::world::GuildData { flags: 0, fields: [9, mascot, 0, 0] }),
    }));
}

#[test]
fn every_machine_has_a_scene() {
    for &(item, id) in MACHINES {
        // These come from files of the installed game.
        let files = matches!(id, 74..=81 | 83..=88);
        let known = !recipe(id).is_empty() || !layers::textures(id).is_empty();
        assert!(id == 4 || known != files, "machine {item} weather {id}");
    }
    // Non-machine scenes the server can still select.
    for id in [1, 6, 7, 9, 12, 13, 14, 16, 24, 25, 26, 27, 38, 39, 40, 43, 45, 46] {
        assert!(!recipe(id).is_empty(), "weather {id}");
    }
}

#[test]
fn machine_settings_follow_the_native_extra_layout() {
    let mut w = world([4, 4]);
    assert_eq!(settings(&w, 28).color, [255, 128, 64]);
    place(&mut w, 3, 3694, 0x28, 0x3020_10ffu32.to_le_bytes().to_vec());
    assert_eq!(settings(&w, 28).color, [0x10, 0x20, 0x30]);
    let mut stuff = 242u32.to_le_bytes().to_vec();
    stuff.extend((-80i32).to_le_bytes());
    stuff.push(2);
    place(&mut w, 5, 3832, 0x31, stuff);
    let s = settings(&w, 29);
    assert_eq!((s.items[0], s.gravity, s.spin, s.invert), (242, -80., false, true));
    assert_eq!(settings(&w, 34).items[0], 14);
    place(&mut w, 6, 5000, 0x28, 52u32.to_le_bytes().to_vec());
    assert_eq!(settings(&w, 34).items[0], 52);
    assert_eq!(ambience(&w, 42), None);
    place(&mut w, 7, 6854, 0x28, 1u32.to_le_bytes().to_vec());
    assert_eq!(ambience(&w, 42), Some("audio/ogg/digital_rain.ogg"));
    // A truncated extra must fall back instead of panicking.
    place(&mut w, 5, 3832, 0x31, vec![1, 2]);
    assert_eq!(settings(&w, 29).items[0], 2);
}

#[test]
fn guild_weather_needs_a_mascot() {
    let mut w = world([4, 4]);
    assert_eq!(effective(&w, 41), 0);
    lock(&mut w, 0);
    assert_eq!(effective(&w, 41), 0);
    lock(&mut w, 242 | 954 << 16);
    assert_eq!(effective(&w, 41), 41);
    assert_eq!(settings(&w, 41).items, [242, 954]);
}

#[test]
fn every_scene_steps_at_every_detail_without_losing_its_bounds() {
    let mut w = world([100, 60]);
    lock(&mut w, 242 | 954 << 16);
    for id in (0..=90).chain([500]) {
        for detail in [0., 0.5, 1.] {
            let mut sim = Sim::default();
            for frame in 0..240 {
                // Walk, then jump through a door, then zoom.
                let origin = if frame < 100 { [frame as f32 * 4., 100.] } else { [1800., 900.] };
                let zoom = if frame < 180 { 1. } else { 2.5 };
                sim.advance(0.1, &w, id, View { size: [960., 576.], origin, zoom, detail }, &|_| None);
            }
            assert!(sim.fade == 0. && sim.parts.len() <= if id == 39 { 384 } else { 250 }, "{id}");
            for q in &sim.parts {
                assert!(q.p.iter().chain(&q.s).all(|v| v.is_finite()), "{id}");
            }
            if id == 11 && detail == 1. {
                // Snow stays inside the visible world rectangle plus its margin.
                assert!(sim.parts.iter().all(|q| q.p[0] >= 1770. && q.p[0] <= 1800. + 384. + 30.));
            }
        }
    }
}

#[test]
fn changes_fade_from_white_and_settings_refresh_only_their_scene() {
    let mut w = world([4, 4]);
    let v = View { size: [640., 480.], origin: [0.; 2], zoom: 1., detail: 1. };
    let mut sim = Sim::default();
    sim.advance(0.05, &w, 28, v, &|_| None);
    assert!((sim.fade - 0.95).abs() < 1e-5);
    for _ in 0..20 {
        sim.advance(0.1, &w, 28, v, &|_| None);
    }
    assert_eq!(sim.fade, 0.);
    place(&mut w, 3, 3694, 0x28, 0x3020_10ffu32.to_le_bytes().to_vec());
    sim.advance(0.05, &w, 28, v, &|_| None);
    assert!(sim.fade > 0.9);
    for _ in 0..20 {
        sim.advance(0.1, &w, 11, v, &|_| None);
    }
    place(&mut w, 3, 3694, 0x28, vec![0; 4]);
    sim.advance(0.05, &w, 11, v, &|_| None);
    assert_eq!(sim.fade, 0.);
}

fn install() -> (PathBuf, ItemDatabase) {
    let root = PathBuf::from(std::env::var("LOCALAPPDATA").unwrap()).join("Growtopia");
    let db = ItemDatabase::parse_offline(&std::fs::read(root.join("cache/items.dat")).unwrap()).unwrap();
    (root, db)
}

#[test]
#[ignore = "requires the supplied game installation"]
fn installed_catalogue_and_art_cover_every_scene() {
    let (root, db) = install();
    for item in &db.records {
        // Weather machines store their background ID in the audio-volume word.
        if item.action == 41 {
            let id = item.audio_volume as u16;
            assert!(MACHINES.contains(&(item.id as usize, id)), "{} -> {id}", item.id);
        }
    }
    for &(item, id) in MACHINES {
        assert_eq!(db.records[item].audio_volume, id as u32, "item {item}");
    }
    for id in 0..=90 {
        for name in textures(id) {
            let file = [root.join("cache").join(name), root.join(name)].into_iter().find(|p| p.is_file());
            assets::load_texture(file.unwrap_or_else(|| panic!("{id}: {name}"))).unwrap();
        }
    }
}

/// `WX=1,2,3` limits the sheet; output is client/target/weather-sheet.png.
#[test]
#[ignore = "requires the supplied game installation"]
fn weather_sheet() {
    let (root, db) = install();
    let res = crate::render::Resources::load(&root).unwrap();
    let ids: Vec<u16> = match std::env::var("WX") {
        Ok(v) => v.split(',').map(|v| v.parse().unwrap()).collect(),
        _ => (0..=90).filter(|&i| i == 0 || !recipe(i).is_empty() || !textures(i).is_empty()).collect(),
    };
    let (w, h) = (960, 576);
    let columns = ids.len().min(if ids.len() > 6 { 6 } else { 2 }) as u32;
    let (cw, ch) = (1920 / columns, 1920 / columns * h / w);
    let mut sheet = Canvas::new(cw * columns, ch * (ids.len() as u32).div_ceil(columns));
    for (n, &id) in ids.iter().enumerate() {
        let mut world = world([100, 60]);
        lock(&mut world, 242 | 954 << 16);
        for x in 0..100 {
            for y in 35..60 {
                world.tiles[y * 100 + x].foreground = 2;
            }
        }
        let mut stuff = 242u32.to_le_bytes().to_vec();
        stuff.extend(50i32.to_le_bytes());
        stuff.push(1);
        place(&mut world, 1, 3832, 0x31, stuff);
        world.environment.as_mut().unwrap().fields[0] = id;
        let mut renderer = WorldRenderer::default();
        renderer.load(&world, &db, &root, &root.join("cache")).unwrap();
        let mut players = crate::avatar::Players::default();
        players.zoom = 1.;
        let mut hud = crate::world_hud::Hud::default();
        hud.inventory_y = 900.;
        hud.console_open = false;
        let size = [w as f32, h as f32];
        let camera = crate::avatar::Camera { origin: [1120., 640.], zoom: 1. };
        for _ in 0..160 {
            renderer.advance_sky(0.05, 1., &world, &camera, size);
        }
        let mut c = Canvas::new(w, h);
        let start = std::time::Instant::now();
        renderer.draw_with_hud(&mut c, &res, &world, &db, &players, &Default::default(), &hud, &[]);
        println!("weather {id}: {:.1} ms, row {} col {}", start.elapsed().as_secs_f32() * 1000., n as u32 / columns, n as u32 % columns);
        c.label(&res, &id.to_string(), 8., 8., 40., [255; 4], true);
        let shot = crate::assets::TextureData {
            key: Default::default(),
            width: w,
            height: h,
            original_width: w,
            original_height: h,
            // Textures keep OpenGL's lower-left row origin.
            rgba: c.pixels.chunks_exact(w as usize * 4).rev().flatten().copied().collect(),
        };
        let dst = crate::render::Rect {
            x: (n as u32 % columns * cw) as f32,
            y: (n as u32 / columns * ch) as f32,
            w: cw as f32,
            h: ch as f32,
        };
        sheet.texture(&shot, dst, [255; 4]);
    }
    sheet.write_png(std::path::Path::new("target/weather-sheet.png")).unwrap();
}

/// Offsets recorded from the native 2.994 client at two camera positions and zooms.
#[test]
fn parallax_offsets_match_native_recordings() {
    let native = [
        (2, 1354., 0.2, 2., -271.), (2, 1354., 0.4, 2., -542.), (2, 1354., 0.6, 2., -813.),
        (7, 1292.09, 0.6, 1.61051, -776.), (30, 1892.09, 0.4, 1.61051, -757.),
        (11, 1292.09, 0.2, 1.61051, -417.), (13, 1892.09, 0.2, 1.61051, -610.), (20, 1292.09, 0.4, 1.61051, -833.),
    ];
    for (id, x, par, zoom, expected) in native {
        let at = draw::strip_x(id, x, par, zoom, 0.).rem_euclid(1024.) - 1024.;
        assert_eq!(at, expected, "{id} {x} {par} {zoom}");
    }
}

/// Machine settings, guild fallback and base/current order recorded from the native 2.994
/// client's World and WorldRenderer (harness/machines.py).
#[test]
fn machines_match_the_recorded_native_client() {
    let rows: Vec<serde_json::Value> =
        serde_json::from_str(include_str!("../../docs/evidence/parity-2994/native-weather-machines.json")).unwrap();
    assert_eq!(rows.len(), 28);
    let (mut w, mut weather) = (world([4, 4]), [0u16; 2]);
    for row in &rows {
        for command in row["commands"].as_array().unwrap() {
            let c: Vec<_> = command.as_str().unwrap().split_whitespace().collect();
            match c[0] {
                "base" => weather[0] = c[1].parse().unwrap(),
                "cur" => weather[1] = c[1].parse().unwrap(),
                _ => {
                    w.tiles[1].foreground = c[3].parse().unwrap();
                    w.tiles[1].extra = c.get(6).map(|hex| {
                        let b: Vec<_> = (0..hex.len() / 2)
                            .map(|i| u8::from_str_radix(&hex[i * 2..i * 2 + 2], 16).unwrap())
                            .collect();
                        TileExtra::Known { kind: b[0], bytes: b[1..].to_vec() }
                    });
                }
            }
        }
        let step = &row["step"];
        assert_eq!([row["base"].as_u64(), row["current"].as_u64()], weather.map(|v| Some(v as u64)), "{step}");
        let active = if weather[1] == 0 { weather[0] } else { weather[1] };
        let id = effective(&w, active);
        // 4 is the default sunny scene; native keeps scene 0 when nothing would change.
        let scene = |v: u64| if v == 4 { 0 } else { v };
        assert_eq!(scene(id as u64), scene(row["scene"].as_u64().unwrap()), "{step}");
        let s = settings(&w, id);
        if let Some(color) = row["color"].as_array() {
            // Native shifts the packed colour as signed, so blue above 127 turns negative
            // (-1 here). The bytes are the item's intended colour and are kept.
            let native: Vec<_> = color.iter().map(|v| v.as_i64().unwrap() as u8).collect();
            assert_eq!(native, s.color, "{step}");
        }
        if !row["gravity"].is_null() {
            // The renderer swaps an item missing from the catalogue for dirt.
            let item = if s.items[0] == 65000 { 2 } else { s.items[0] };
            assert_eq!(row["item"], item, "{step}");
            assert_eq!(row["gravity"].as_f64().unwrap() as f32, s.gravity, "{step}");
            assert_eq!([row["spin"] == 1, row["invert"] == 1], [s.spin, s.invert], "{step}");
        }
    }
}

/// Native RenderObject scenes scroll by dt * speed * camera movement and ignore jumps.
#[test]
fn object_scenes_scroll_with_walking_only() {
    let w = world([100, 60]);
    let mut sim = Sim::default();
    let mut go = |x: f32| {
        sim.advance(0.05, &w, 37, View { size: [1024., 768.], origin: [x, 100.], zoom: 1., detail: 1. }, &|_| None);
        sim.scroll
    };
    assert_eq!(go(1000.), 0.);
    assert_eq!(go(1010.), -0.5);
    assert_eq!(go(1500.), -0.5);
    assert_eq!(go(1490.), 0.);
}

#[test]
fn digital_rain_never_shares_a_column() {
    let w = world([100, 60]);
    let mut sim = Sim::default();
    for _ in 0..600 {
        sim.advance(0.05, &w, 42, View { size: [1024., 768.], origin: [800., 400.], zoom: 2., detail: 1. }, &|_| None);
        let mut at: Vec<_> = sim.texts.iter().flatten().filter(|t| !t.text.is_empty()).map(|t| t.p[0] as i32).collect();
        let n = at.len();
        at.sort();
        at.dedup();
        assert_eq!(n, at.len());
        assert!(n <= 32, "{n}");
    }
}

#[test]
fn comets_follow_the_servers_time_of_day() {
    use super::sim::comet;
    let size = [1000., 600.];
    let at = |id, day| comet(id, day, size).0.map(f32::round);
    // Weather 16 takes a day from the left edge over the top to the right one.
    assert_eq!([at(16, 0), at(16, 43_200), at(16, 86_399)], [[0., 200.], [500., 50.], [1000., 200.]]);
    // 17 takes two minutes.
    assert_eq!((at(17, 60), at(17, 180)), (at(17, 60 + 7200), [500., 50.]));
}
