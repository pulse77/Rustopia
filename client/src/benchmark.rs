//! Repeatable reconstruction-only CPU benchmark. No server, original runtime or save access.
use crate::{
    avatar::{Input, Players},
    inventory::{Inventory, Stack},
    items::ItemDatabase,
    render::{self, Canvas, Page, Rect, Resources, View, WHITE},
    save::{Save, TitleSettings},
    secondary::SecondaryState,
    world::{Tile, World},
    world_hud::Hud,
    world_view::{Selector, WorldRenderer},
};
use bevy::{
    asset::RenderAssetUsages,
    image::ImageSampler,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
    window::WindowResolution,
    winit::WinitSettings,
};
use std::{
    hint::black_box,
    io::Write,
    path::Path,
    time::{Duration, Instant},
};

fn hash(pixels: &[u8]) -> u64 {
    pixels.iter().fold(0xcbf29ce484222325, |h, b| {
        (h ^ *b as u64).wrapping_mul(0x100000001b3)
    })
}

fn measure(mut operation: impl FnMut(usize), count: usize) -> Vec<f64> {
    for i in 0..10 {
        operation(i);
    }
    (0..count)
        .map(|i| {
            let start = Instant::now();
            operation(i);
            start.elapsed().as_secs_f64() * 1000.
        })
        .collect()
}

fn row(
    output: &mut impl Write,
    name: &str,
    size: (u32, u32),
    mut times: Vec<f64>,
    hash: u64,
) -> Result<(), String> {
    let mean = times.iter().sum::<f64>() / times.len() as f64;
    times.sort_by(f64::total_cmp);
    let percentile = |p: f64| times[((times.len() as f64 * p).ceil() as usize).saturating_sub(1)];
    writeln!(
        output,
        "{name},{},{},{},{mean:.6},{:.6},{:.6},{:.6},{hash:016x}",
        size.0,
        size.1,
        times.len(),
        percentile(0.5),
        percentile(0.95),
        percentile(0.99)
    )
    .map_err(|e| e.to_string())
}

pub(crate) struct Scene {
    pub world: World,
    pub players: Players,
    pub inventory: Inventory,
    pub renderer: WorldRenderer,
    pub hud: Hud,
    pub console: Vec<String>,
    pub bubbles: bool,
}
impl Scene {
    pub fn new(root: &Path, db: &ItemDatabase, width: u32, height: u32) -> Result<Self, String> {
        let mut world = World {
           respawn_timeout: false,
           adventure: Default::default(),
           battle_weather: None,
            version: 3,
            flags: 0,
            name: b"BENCHMARK".to_vec(),
            width,
            height,
            tiles: Vec::with_capacity((width * height) as usize),
            world_lock: None,
            objects: Vec::new(),
            last_object_uid: 0,
            serialization: None,
            environment: None,
        };
        // Ordinary dirt/rock with cave gaps and a background layer. Never written to disk/server.
        for y in 0..height {
            for x in 0..width {
                world.tiles.push(Tile {
                    component: None,
                    foreground: if y < height / 2 {
                        0
                    } else if (x + y) % 13 == 0 {
                        4
                    } else if (x / 7 + y / 5) % 4 == 0 {
                        0
                    } else {
                        2
                    },
                    background: if y >= height / 2 { 14 } else { 0 },
                    parent: 0,
                    flags: 0,
                    extra: None,
                    damage: Default::default(),
                    received_at: std::time::Duration::ZERO,
                    effect_timer: std::time::Duration::ZERO,
                    popped_until: std::time::Duration::ZERO,
                });
            }
        }
        let mut players = Players::default();
        players.spawn(format!("spawn|avatar\nnetID|1\nname|Benchmark\ntype|local\ninvis|0\nmstate|0\nsmstate|0\ncolrect|0|0|20|30\nposXY|{}|{}\n", width * 16, height * 16 - 30).as_bytes())?;
        let mut inventory = Inventory {
            ready: true,
            capacity: 20,
            ..Default::default()
        };
        for id in [2, 4, 14, 18, 32] {
            inventory.stacks.insert(
                id,
                Stack {
                    amount: 20,
                    flags: 0,
                },
            );
        }
        let mut renderer = WorldRenderer::default();
        let absent_cache = root.join(".absent-benchmark-overlay");
        renderer.load(&world, db, root, &absent_cache)?;
        renderer.load_inventory(&inventory, db, root, &absent_cache)?;
        Ok(Self {
            world,
            players,
            inventory,
            renderer,
            hud: Hud::default(),
            console: Vec::new(),
            bubbles: false,
        })
    }
    /// The same map with what a crowded live world adds: rain, many block kinds, water,
    /// damage, dressed players, drops, a full console and talk bubbles.
    pub fn busy(root: &Path, db: &ItemDatabase, width: u32, height: u32) -> Result<Self, String> {
        let mut scene = Self::new(root, db, width, height)?;
        let cache = root.join(".absent-benchmark-overlay");
        scene.world.environment = Some(crate::world::WorldEnvironment { fields: [5, 0, 0, 0], value: 0 });
        // Ordinary placeable blocks with textures, spread over the catalog's first sheets.
        let blocks: Vec<u16> = (2..db.records.len().min(1200) as u16)
            .step_by(2)
            .filter(|&id| {
                let item = &db.records[usize::from(id)];
                matches!(item.action, 17 | 18) && !item.texture.is_empty()
            })
            .take(48)
            .collect();
        if blocks.is_empty() {
            return Err("the item database has no ordinary blocks".into());
        }
        for (i, tile) in scene.world.tiles.iter_mut().enumerate() {
            let (x, y) = (i as u32 % width, i as u32 / width);
            if y + 6 >= height / 2 && (x * 7 + y * 3) % 5 < 2 {
                tile.foreground = blocks[(x as usize * 5 + y as usize * 11) % blocks.len()];
            }
            if y >= height / 2 && (x / 9 + y / 4) % 6 == 0 {
                tile.flags |= crate::tile_visuals::WATER;
            }
            if tile.foreground != 0 && (x + y * 5) % 23 == 0 {
                tile.damage.amount = 1;
            }
        }
        // One clothing item per body part, taken from the catalog.
        let mut outfit = [0u16; 9];
        for (id, item) in db.records.iter().enumerate().take(u16::MAX.into()) {
            let part = usize::from(item.clothing_type);
            if item.action == 20 && part < 9 && outfit[part] == 0 && !item.texture.is_empty() {
                outfit[part] = id as u16;
            }
        }
        let [cx, cy] = [width as f32 * 16., height as f32 * 16. - 30.];
        for n in 2..22 {
            let x = cx + (n as f32 - 11.) * 34.;
            let y = cy - (n % 4) as f32 * 40.;
            scene.players.spawn(format!("spawn|avatar\nnetID|{n}\nname|Player{n}\ntype|remote\ninvis|0\nmstate|0\nsmstate|0\ncolrect|0|0|20|30\nposXY|{x}|{y}\n").as_bytes())?;
        }
        for player in scene.players.actors.values_mut() {
            player.clothing = outfit;
        }
        for n in 0..200u32 {
            scene.world.objects.push(crate::world::WorldObject {
                item: blocks[n as usize % blocks.len()],
                x: cx - 400. + (n % 40) as f32 * 20.,
                y: cy - 60. + (n / 40) as f32 * 18.,
                amount: (n % 200 + 1) as u8,
                flags: 0,
                uid: n + 1,
                spawned_at: None,
                picked_at: None,
            });
        }
        scene.renderer.load(&scene.world, db, root, &cache)?;
        for id in outfit.into_iter().filter(|&id| id != 0) {
            scene.renderer.load_item(id, db, root, &cache)?;
        }
        scene.console = (0..40)
            .map(|n| format!("`2Player{n}`` `$said something long enough to need wrapping in the console``"))
            .collect();
        scene.bubbles = true;
        Ok(scene)
    }
    pub fn draw(&self, canvas: &mut Canvas, res: &Resources, db: &ItemDatabase) {
        let camera = self.renderer.draw_with_hud(
            canvas,
            res,
            &self.world,
            db,
            &self.players,
            &self.inventory,
            &self.hud,
            &self.console,
        );
        if self.bubbles {
            for player in self.players.actors.values().take(8) {
                let anchor = camera.project([player.position[0] + 10., player.position[1]]);
                let bubble = crate::network::Bubble {
                    items: vec!["`2hello there, this is a talk bubble``".into()],
                    chat: true,
                    style: 0,
                    alpha: 1.,
                };
                canvas.talk_bubble(res, anchor, &bubble, 1.);
            }
        }
    }
}

/// The GPU prototype on the plain and busy scenes, checked against the CPU canvas.
fn gpu_cases(
    root: &Path,
    db: &ItemDatabase,
    res: &Resources,
    size: (u32, u32),
    count: usize,
    output_path: &Path,
    output: &mut std::fs::File,
) -> Result<(), String> {
    let mut gpu = crate::gpu_headless::Headless::new(size.0, size.1)?;
    println!("GPU: {}", gpu.adapter);
    let mut cpu = Canvas::new(size.0, size.1);
    let mut recording = Canvas::new(size.0, size.1);
    recording.list = Some(Default::default());
    for (kind, mut scene) in [("gameplay", Scene::new(root, db, 100, 60)?), ("busy", Scene::busy(root, db, 100, 60)?)] {
        for zoom in [2., 1.] {
            scene.players.zoom = zoom;
            let record = |canvas: &mut Canvas| {
                canvas.hits.clear();
                canvas.clip = None;
                canvas.list.as_mut().expect("recording").clear();
                scene.draw(canvas, res, db);
            };
            let recorded = measure(|_| record(&mut recording), count);
            let mut draws = 0;
            let mut failed = None;
            let times = measure(
                |_| {
                    record(&mut recording);
                    match gpu.render(&mut recording.list.as_mut().expect("recording").frame) {
                        Ok(n) => draws = n,
                        Err(error) => failed = Some(error),
                    }
                },
                count,
            );
            if let Some(error) = failed {
                return Err(error);
            }
            let quads = recording.list.as_ref().expect("recording").frame.quads.len();
            let pixels = gpu.read()?;
            cpu.hits.clear();
            cpu.clip = None;
            scene.draw(&mut cpu, res, db);
            // How far the two renderers are apart, by the worst channel of each pixel.
            let apart = |limit: u8| {
                let n = pixels
                    .chunks_exact(4)
                    .zip(cpu.pixels.chunks_exact(4))
                    .filter(|(a, b)| (0..3).any(|k| a[k].abs_diff(b[k]) > limit))
                    .count();
                100. * n as f64 / (size.0 * size.1) as f64
            };
            println!(
                "{kind} zoom {zoom}: {quads} quads in {draws} draw calls; pixels off by more than 0: {:.2}%, 2: {:.2}%, 16: {:.2}%",
                apart(0),
                apart(2),
                apart(16)
            );
            let name = format!("{kind}_zoom{zoom}");
            row(output, &format!("gpu_record_{name}"), size, recorded, 0)?;
            row(output, &format!("gpu_{name}"), size, times, hash(&pixels))?;
            for (label, data) in [("cpu", &cpu.pixels), ("gpu", &pixels)] {
                let path = output_path.with_extension(format!("{name}.{label}.png"));
                image::save_buffer(path, data, size.0, size.1, image::ColorType::Rgba8).map_err(|e| e.to_string())?;
            }
        }
    }
    Ok(())
}

pub fn run(
    root: &Path,
    items: Option<&Path>,
    output: &Path,
    size: (u32, u32),
    count: usize,
) -> Result<(), String> {
    if let Some(parent) = output.parent().filter(|p| !p.as_os_str().is_empty()) {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let output_path = output;
    let mut output = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(output)
        .map_err(|e| e.to_string())?;
    writeln!(
        output,
        "case,width,height,samples,mean_ms,p50_ms,p95_ms,p99_ms,pixel_hash"
    )
    .map_err(|e| e.to_string())?;
    let res = Resources::load(root)?;
    let settings = TitleSettings::default();
    let selector = Selector::default();
    let secondary = SecondaryState::new(&Save::default());
    let auth_state = crate::network::auth::AuthState::LoggedOut;
    let auth = crate::render::AuthView {
        target_open: false,
        account_mode: false,
        username: "",
        password: "",
        server: Some(""),
        state: &auth_state,
    };
    let mut view = View {
        login_mode: crate::render::LoginMode::Legacy,
        auth,
        page: Page::Title,
        settings: &settings,
        profile: "benchmark",
        server_address: "127.0.0.1:17091",
        time: 3.,
        scroll: 0.,
        focused: None,
        selected: false,
        hover: None,
        message: None,
        pending_link: None,
        toggles: [false; 4],
        selector: &selector,
    };
    let mut canvas = Canvas::new(size.0, size.1);
    for (name, page) in [("title", Page::Title), ("online", Page::Online)] {
        view.page = page;
        let times = measure(
            |_| {
                canvas.hits.clear();
                canvas.clip = None;
                render::compose(&mut canvas, &res, &view, &secondary);
                black_box(&canvas.pixels);
            },
            count,
        );
        row(&mut output, name, size, times, hash(&canvas.pixels))?;
    }
    let times = measure(
        |_| {
            canvas.texture(
                res.tex("interface/large/generic_menu.rttex"),
                Rect {
                    x: 0.,
                    y: 0.,
                    w: size.0 as f32,
                    h: size.1 as f32,
                },
                WHITE,
            );
            black_box(&canvas.pixels);
        },
        count,
    );
    row(
        &mut output,
        "menu_background",
        size,
        times,
        hash(&canvas.pixels),
    )?;
    let item_path = items
        .map(Path::to_path_buf)
        .unwrap_or_else(|| root.join("items.dat"));
    let item_bytes = std::fs::read(&item_path).map_err(|e| e.to_string())?;
    let db = ItemDatabase::parse_offline(&item_bytes).map_err(|e| e.to_string())?;
    println!(
        "CPU benchmark: {}x{}, {count} samples + 10 warmups/case; items {} v{} records={} wire_hash={:08x}",
        size.0,
        size.1,
        item_path.display(),
        db.version,
        db.records.len(),
        crate::items::hash(&item_bytes)
    );
    for (width, height) in [(100, 60), (250, 250)] {
        let mut scene = Scene::new(root, &db, width, height)?;
        for zoom in [2., 1.] {
            scene.players.zoom = zoom;
            view.page = Page::World;
            let name = format!("gameplay_{width}x{height}_zoom{zoom}");
            let times = measure(
                |_| {
                    canvas.hits.clear();
                    canvas.clip = None;
                    render::compose(&mut canvas, &res, &view, &secondary);
                    scene.draw(&mut canvas, &res, &db);
                    render::message_overlay(&mut canvas, &res, &view);
                    black_box(&canvas.pixels);
                },
                count,
            );
            row(&mut output, &name, size, times, hash(&canvas.pixels))?;
        }
        let times = measure(
            |_| {
                canvas.hits.clear();
                canvas.clip = None;
                scene.draw(&mut canvas, &res, &db);
                black_box(&canvas.pixels);
            },
            count,
        );
        row(
            &mut output,
            &format!("world_only_{width}x{height}"),
            size,
            times,
            hash(&canvas.pixels),
        )?;
        let times = measure(
            |i| {
                let p = scene.players.actors.get_mut(&1).unwrap();
                p.position = [width as f32 * 16., height as f32 * 16. - 30.];
                p.step(
                    Input {
                        right: true,
                        jump: true,
                        jump_pressed: i % 2 == 0,
                        ..Default::default()
                    },
                    &scene.world,
                    &db,
                    1. / 60.,
                    Duration::from_secs_f64(i as f64 / 60.),
                )
                .unwrap();
                black_box(&p.position);
            },
            count * 100,
        );
        row(
            &mut output,
            &format!("movement_{width}x{height}"),
            size,
            times,
            0,
        )?;
    }
    let mut busy = Scene::busy(root, &db, 100, 60)?;
    view.page = Page::World;
    for zoom in [2., 1.] {
        busy.players.zoom = zoom;
        let name = format!("busy_100x60_zoom{zoom}");
        let times = measure(
            |_| {
                canvas.hits.clear();
                canvas.clip = None;
                busy.draw(&mut canvas, &res, &db);
                black_box(&canvas.pixels);
            },
            count,
        );
        row(&mut output, &name, size, times, hash(&canvas.pixels))?;
    }
    match gpu_cases(root, &db, &res, size, count, output_path, &mut output) {
        Ok(()) => {}
        Err(error) => println!("GPU cases skipped: {error}"),
    }
    let times = measure(
        |_| {
            black_box(canvas.pixels.clone());
        },
        count,
    );
    row(
        &mut output,
        "image_clone",
        size,
        times,
        hash(&canvas.pixels),
    )?;
    let mut target = None;
    let times = measure(
        |_| {
            canvas.copy_pixels_to(&mut target);
            black_box(&target);
        },
        count,
    );
    row(
        &mut output,
        "image_reuse",
        size,
        times,
        hash(target.as_ref().unwrap()),
    )?;
    Ok(())
}

#[derive(Resource)]
struct WindowBenchmark {
    scene: Scene,
    db: ItemDatabase,
    resources: Resources,
    canvas: Canvas,
    settings: TitleSettings,
    selector: Selector,
    secondary: SecondaryState,
    image: Handle<Image>,
    output: std::fs::File,
    samples: usize,
    frame: usize,
    previous: Option<Instant>,
    cpu: bool,
    /// Where the window's last frame is saved, to check what was shown.
    picture: std::path::PathBuf,
}

pub fn run_window(
    root: &Path,
    items: Option<&Path>,
    output: &Path,
    size: (u32, u32),
    samples: usize,
    cpu: bool,
) -> Result<(), String> {
    let output_path = output.to_path_buf();
    let db = ItemDatabase::parse_offline(
        &std::fs::read(
            items
                .map(Path::to_path_buf)
                .unwrap_or_else(|| root.join("items.dat")),
        )
        .map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;
    let scene = Scene::busy(root, &db, 100, 60)?;
    let resources = Resources::load(root)?;
    if let Some(parent) = output.parent().filter(|p| !p.as_os_str().is_empty()) {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let mut output = std::fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(output)
        .map_err(|e| e.to_string())?;
    writeln!(
        output,
        "frame,width,height,frame_ms,compose_ms,image_update_ms"
    )
    .map_err(|e| e.to_string())?;
    let mut app = App::new();
    app.insert_resource(WindowBenchmark {
        scene,
        db,
        resources,
        canvas: Canvas::new(size.0, size.1),
        settings: TitleSettings::default(),
        selector: Selector::default(),
        secondary: SecondaryState::new(&Save::default()),
        image: Handle::default(),
        output,
        samples,
        frame: 0,
        previous: None,
        cpu,
        picture: output_path.with_extension("png"),
    })
    .insert_resource(WinitSettings::game())
    .add_plugins(DefaultPlugins.set(WindowPlugin {
        primary_window: Some(Window {
            title: "Growtopia: Rust — performance benchmark".into(),
            resolution: WindowResolution::new(size.0, size.1),
            resizable: false,
            ..default()
        }),
        ..default()
    }))
    .add_plugins(crate::gpu_present::plugin)
    .add_systems(Startup, window_setup)
    .add_systems(Update, window_frame);
    let result = app.run();
    if !matches!(result, AppExit::Success)
        || std::fs::read_to_string(output_path)
            .map_err(|e| e.to_string())?
            .lines()
            .count()
            != samples + 1
    {
        Err("window benchmark failed or closed before collecting all samples".into())
    } else {
        Ok(())
    }
}

fn window_setup(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut bench: ResMut<WindowBenchmark>,
    device: Option<Res<bevy::render::renderer::RenderDevice>>,
    adapter: Option<Res<bevy::render::renderer::RenderAdapter>>,
) {
    commands.spawn(Camera2d);
    let gpu = !bench.cpu
        && device.zip(adapter).is_some_and(|(device, adapter)| crate::gpu_present::supported(&device, &adapter));
    println!("Drawing on the {}", if gpu { "GPU" } else { "CPU" });
    if gpu {
        bench.canvas.list = Some(Default::default());
        bench.image = images.add(crate::gpu_present::target(bench.canvas.width, bench.canvas.height));
        commands.spawn(Sprite::from_image(bench.image.clone()));
        return;
    }
    let mut image = Image::new(
        Extent3d {
            width: bench.canvas.width,
            height: bench.canvas.height,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        bench.canvas.pixels.clone(),
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );
    image.sampler = ImageSampler::linear();
    bench.image = images.add(image);
    commands.spawn(Sprite::from_image(bench.image.clone()));
}

fn window_frame(
    time: Res<Time<Real>>,
    mut bench: ResMut<WindowBenchmark>,
    mut images: ResMut<Assets<Image>>,
    mut pending: ResMut<crate::gpu_present::Pending>,
    window: Single<&Window>,
    mut sprite: Single<&mut Sprite>,
    mut commands: Commands,
    mut exit: MessageWriter<AppExit>,
) {
    // The canvas is in logical pixels, whatever the display's scale.
    sprite.custom_size = Some(Vec2::new(window.width(), window.height()));
    if bench.frame > bench.samples + 60 {
        // Give the screenshot a few frames to reach the disk.
        bench.frame += 1;
        if bench.frame > bench.samples + 120 {
            exit.write(AppExit::Success);
        }
        return;
    }
    let start = Instant::now();
    let frame_ms = bench
        .previous
        .replace(start)
        .map(|last| start.duration_since(last).as_secs_f64() * 1000.)
        .unwrap_or(0.);
    let b = &mut *bench;
    // Repeat a short walk with a jump; scene never connects or changes supplied files.
    let phase = b.frame % 120;
    if phase == 0 {
        let p = b.scene.players.actors.get_mut(&1).unwrap();
        p.position = [1600., 930.];
        p.velocity = [0.; 2];
        p.remainder = [0.; 2];
    }
    b.scene
        .players
        .actors
        .get_mut(&1)
        .unwrap()
        .step(
            Input {
                right: phase < 60,
                left: phase >= 60,
                jump: phase == 15,
                jump_pressed: phase == 15,
            },
            &b.scene.world,
            &b.db,
            time.delta_secs(),
            time.elapsed(),
        )
        .unwrap();
    let auth_state = crate::network::auth::AuthState::LoggedOut;
    let auth = crate::render::AuthView {
        target_open: false,
        account_mode: false,
        username: "",
        password: "",
        server: Some(""),
        state: &auth_state,
    };
    let view = View {
        login_mode: crate::render::LoginMode::Legacy,
        auth,
        page: Page::World,
        settings: &b.settings,
        profile: "benchmark",
        server_address: "127.0.0.1:17091",
        time: 3.,
        scroll: 0.,
        focused: None,
        selected: false,
        hover: None,
        message: None,
        pending_link: None,
        toggles: [false; 4],
        selector: &b.selector,
    };
    b.canvas.hits.clear();
    b.canvas.clip = None;
    let compose = Instant::now();
    if let Some(list) = &mut b.canvas.list {
        list.clear();
    }
    render::compose(&mut b.canvas, &b.resources, &view, &b.secondary);
    b.scene.draw(&mut b.canvas, &b.resources, &b.db);
    render::message_overlay(&mut b.canvas, &b.resources, &view);
    let compose_ms = compose.elapsed().as_secs_f64() * 1000.;
    let upload = Instant::now();
    if let Some(list) = &mut b.canvas.list {
        pending.0 = Some(crate::gpu_present::Listed {
            image: b.image.id(),
            size: [b.canvas.width, b.canvas.height],
            frame: std::mem::take(&mut list.frame),
        });
    } else if let Some(image) = images.get_mut(&b.image) {
        b.canvas.copy_pixels_to(&mut image.data);
    }
    let image_update_ms = upload.elapsed().as_secs_f64() * 1000.;
    if b.frame >= 60 {
        if writeln!(
            b.output,
            "{},{},{},{frame_ms:.6},{compose_ms:.6},{image_update_ms:.6}",
            b.frame - 60,
            b.canvas.width,
            b.canvas.height
        )
        .is_err()
        {
            exit.write(AppExit::error());
            return;
        }
    }
    b.frame += 1;
    if b.frame == b.samples + 60 {
        commands
            .spawn(bevy::render::view::screenshot::Screenshot::primary_window())
            .observe(bevy::render::view::screenshot::save_to_disk(b.picture.clone()));
        b.frame += 1;
    }
}
