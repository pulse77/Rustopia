//! Interaction puffs and flying seed sprites recovered from Windows 2.994.
//! See docs/research/punch-effects-research and docs/research/seed-placement-animation for provenance and limits.
use crate::{
    assets::TextureData,
    avatar::Camera,
    render::{Canvas, Rect},
};
use std::collections::HashMap;

pub const ASSET: &str = "game/particles.rttex";
const LIMIT: usize = 512;

#[derive(Clone, Debug)]
struct Particle {
    slot: usize,
    position: [f32; 2],
    remaining: f32,
    frame: u32,
    rotation: f32,
    scale: f32,
    kind: Kind,
    velocity: [f32; 2],
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    Puff,
    Water,
    Ouch,
}

#[derive(Clone, Debug)]
pub struct InteractionEffects {
    emotes: Vec<EmoteParticle>,
    particles: Vec<Particle>,
    seeds: Vec<SeedFlight>,
    random: u32,
    rand: crate::emotes::Rand,
    /// The other native particle types, by their 5.63 numbers.
    pub native: crate::particles::Particles,
}

/// Particles of the chat emotes: 4 tear, 5 sleeping Z, 6 love sparkle, 7 heart, 8 soap bubble, 11 slap flash, 20 shower and
/// stomping puffs, 57 steam from the ears. Fields follow the native struct (+14..+28).
/// Initializer 14015f718, update 140163b38, drawing 140169e74; see docs/research/emotes.md.
#[derive(Clone, Debug, PartialEq)]
pub struct EmoteParticle {
    pub kind: i32,
    pub position: [f32; 2],
    pub velocity: [f32; 2],
    pub rotation: f32,
    /// +20 and +24: size and opacity, or type-specific state.
    pub values: [f32; 2],
    pub life: f32,
}
impl EmoteParticle {
    pub fn new(kind: i32, position: [f32; 2], angle: f32, scale: f32, rand: &mut crate::emotes::Rand) -> Option<Self> {
        let mut p = Self { kind, position, velocity: [0.; 2], rotation: 0., values: [scale, 0.], life: 0. };
        match kind {
            4 => {
                p.life = 1.;
                p.values[0] = 1.;
                p.velocity[1] = 3.;
            }
            6 => {
                p.life = 0.3;
                p.values = [1., 0.1];
            }
            7 => {
                p.life = 2.;
                p.rotation = rand.float(0., 360.);
                p.values = [rand.float(-720., 720.), rand.float(0.5, 2.)];
                p.steer();
                p.position[0] += p.velocity[0] / 6.;
                p.position[1] += p.velocity[1] / 6.;
            }
            5 => {
                p.life = 3.;
                p.values[0] = rand.float(0.8, 1.);
                p.rotation = rand.float(-10., 10.);
                p.values[1] = rand.float(-60., 60.);
                p.velocity[0] = if angle == 0. { rand.float(6., 16.) } else { rand.float(-16., -6.) };
                p.velocity[1] = rand.float(-25., -15.);
            }
            8 => {
                p.life = 2.5;
                p.values = [if scale == 1. { 0.2 } else { 0.05 }, position[0]];
                p.velocity[0] = rand.float(-10., 10.);
            }
            11 => {
                p.rotation = rand.float(0., 360.);
                p.life = 0.3;
            }
            20 => {
                p.life = 1.;
                p.rotation = rand.float(0., 360.);
                p.values = [0., 0.1];
                let (sin, cos) = angle.to_radians().sin_cos();
                p.velocity = [cos * 20., sin * 20.];
            }
            57 => {
                p.rotation = rand.float(0., 360.);
                p.values = [0.1, 1.];
                p.life = 0.4;
                let (sin, cos) = (angle + rand.float(-5., 5.)).to_radians().sin_cos();
                p.velocity = [cos, sin].map(|v| rand.float(-20., 20.) + v * scale / 0.2);
            }
            _ => return None,
        }
        Some(p)
    }
    /// Hearts fly where they point.
    fn steer(&mut self) {
        let (sin, cos) = self.rotation.to_radians().sin_cos();
        self.velocity = [cos * 60., sin * 60.];
    }
    pub fn tick(&mut self, dt: f32) -> bool {
        for axis in 0..2 {
            self.position[axis] += self.velocity[axis] * dt;
        }
        self.life -= dt;
        match self.kind {
            4 => {
                self.velocity[1] += dt * 50.;
                self.values[0] -= dt;
            }
            6 => {
                self.values[0] = if self.life >= 0.1 { 1. } else { self.values[0] - dt * 5. };
                self.values[1] += dt * 5.;
            }
            7 => {
                self.rotation = (self.rotation + dt * self.values[0]).rem_euclid(360.);
                self.steer();
                self.values[1] -= dt;
                if self.values[1] <= 0.1 {
                    return false;
                }
            }
            5 => {
                self.values[0] -= dt / 3.;
                self.rotation += self.values[1] * dt;
                if self.values[0] <= 0. {
                    return false;
                }
            }
            8 => {
                self.values[0] += dt * 0.15;
                self.velocity[1] -= dt * 20.;
                self.velocity[0] += if self.values[1] <= self.position[0] { -dt } else { dt } * 12.;
            }
            11 => {
                self.rotation += dt * 360.;
                self.values[0] -= dt * 6.;
                if self.values[0] < 0. {
                    return false;
                }
            }
            20 => {
                for v in &mut self.velocity {
                    *v -= v.clamp(-dt * 10., dt * 10.);
                }
                if self.life > 0.5 {
                    self.values = [(self.values[0] + dt).min(1.), self.values[1] + dt * 2.];
                } else {
                    self.values = self.values.map(|v| v - dt);
                    if self.values[0] < 0. {
                        return false;
                    }
                }
                self.rotation += dt * 180.;
            }
            _ => {
                self.rotation += dt * 720.;
                self.values = [self.values[0] + dt * 5., self.values[1] - dt * 2.5];
                if self.values[1] < 0. {
                    return false;
                }
                if self.life < 0.2 {
                    self.velocity = [0., -60.];
                }
            }
        }
        self.life > 0.
    }
    /// Atlas cell, size, opacity, mirrored, additive.
    fn look(&self) -> ([f32; 2], f32, f32, bool, bool) {
        let [a, b] = self.values;
        match self.kind {
            4 => ([13., 0.], a, a, false, false),
            6 => ([15., 0.], b, a, false, false),
            7 => ([15., 0.], b, self.life.min(1.), false, false),
            5 => ([14., 0.], a, a, false, false),
            8 => ([0., 1.], a, if self.life < 0.3 { self.life * 0.33 } else { 1. }, false, false),
            11 => ([3., 1.], 1., a.min(1.), false, true),
            20 => ([8., 1.], b, a, true, false),
            _ => ([8., 1.], a, b, false, true),
        }
    }
}

/// Windows FlyingObject type2, created by OnBuild for action19.
#[derive(Clone, Debug)]
pub struct SeedFlight {
    pub item: u16,
    pub position: [f32; 2],
    pub destination: [f32; 2],
    pub scale: f32,
    pub alpha: f32,
    velocity: [f32; 2],
    acceleration: f32,
    age: f32,
}
impl SeedFlight {
    /// Windows1401c3cb8 type2. Native GameTimer delta is milliseconds /20.
    fn tick(&mut self, dt: f32) -> bool {
        self.age += dt;
        if self.age > 2.5 {
            return false;
        }
        let delta = dt * 50.;
        let direction = [
            self.destination[0] - self.position[0],
            self.destination[1] - self.position[1],
        ];
        let distance = direction[0].hypot(direction[1]);
        self.acceleration = (self.acceleration + delta * 0.06).min(1.);
        if distance != 0. {
            for axis in 0..2 {
                self.velocity[axis] += direction[axis] / distance * self.acceleration * delta * 3.;
            }
        }
        let speed = self.velocity[0].hypot(self.velocity[1]);
        if speed > 5. {
            self.velocity.iter_mut().for_each(|v| *v *= 5. / speed);
        }
        for axis in 0..2 {
            self.position[axis] += self.velocity[axis] * delta;
        }
        self.scale -= self.scale * delta * 0.01;
        let remaining =
            (self.destination[0] - self.position[0]).hypot(self.destination[1] - self.position[1]);
        if remaining < 20. {
            let step = delta * 0.1;
            for value in [&mut self.scale, &mut self.alpha] {
                *value += (0.01 - *value).clamp(-step, step);
            }
            if self.scale < 0.02 || self.alpha < 0.02 {
                return false;
            }
        }
        true
    }
}
impl Default for InteractionEffects {
    fn default() -> Self {
        Self {
            emotes: Vec::new(),
            particles: Vec::new(),
            seeds: Vec::new(),
            random: 0x0009_9450,
            rand: Default::default(),
            native: Default::default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn consumables_emit_once_at_center_and_water_expands_native_droplets() {
        let mut effects = InteractionEffects::default();
        effects.emit_consumable(228, [48., 80.]);
        assert_eq!(effects.particles.len(), 1);
        assert_eq!(effects.particles[0].position, [48., 80.]);
        assert_eq!(effects.particles[0].scale, 1.);
        assert_eq!(effects.particles[0].kind, Kind::Puff);
        effects.emit_consumable(822, [48., 80.]);
        assert_eq!(effects.particles.len(), 11);
        for p in &effects.particles[1..] {
            assert_eq!(p.kind, Kind::Water);
            assert_eq!(p.remaining, 1.);
            assert!((40. ..=56.).contains(&p.position[0]));
            assert!((72. ..=88.).contains(&p.position[1]));
            assert!((p.velocity[0].hypot(p.velocity[1]) - 60.).abs() < 0.001);
        }
        let before = effects.particles[1].clone();
        effects.tick(0.25);
        let after = &effects.particles[1];
        assert_eq!(after.remaining, 0.75);
        assert_eq!(
            after.position[0],
            before.position[0] + before.velocity[0] * 0.25
        );
        assert_eq!(
            after.position[1],
            before.position[1] + before.velocity[1] * 0.25
        );
        assert_eq!(after.velocity[1], before.velocity[1] + 30.);
        effects.tick(0.75);
        assert!(effects.particles.is_empty());
    }

    #[test]
    fn native_particle_callbacks_preserve_type_one_scale_and_reject_unknowns() {
        let mut effects = InteractionEffects::default();
        assert!(effects.emit_native_particle_scaled(1, [16.; 2], 0., 0.));
        assert_eq!(effects.particles[0].scale, 0.);
        assert!(effects.emit_native_particle_scaled(1, [16.; 2], 0., 2.));
        assert_eq!(effects.particles[1].scale, 2.);
        assert!(!effects.emit_native_particle(999, [16.; 2]));
        assert!(!effects.emit_native_particle(1, [f32::NAN, 16.]));
        assert_eq!(effects.particles.len(), 2);
        assert!(effects.emit_native_particle_scaled(36, [16.; 2], 0., 0.));
        assert_eq!(effects.particles.len(), 12);
        assert!(
            effects.particles[2..]
                .iter()
                .all(|p| p.kind == Kind::Water && p.remaining == 1.)
        );
    }

    #[test]
    fn ouch_scatters_eight_shrinking_particles() {
        let mut effects = InteractionEffects::default();
        effects.emit_ouch([50., 60.]);
        assert_eq!(effects.particles.len(), 8);
        effects.tick(0.25);
        for p in &effects.particles {
            assert_eq!(p.kind, Kind::Ouch);
            assert!(((p.position[0] - 50.).hypot(p.position[1] - 60.) - 15.).abs() < 0.01);
            assert!((p.velocity[0].hypot(p.velocity[1]) - 45.).abs() < 0.01);
        }
        effects.tick(0.25);
        assert!(effects.particles.is_empty());
    }
    #[test]
    fn water_draw_uses_cell_seven_two_lifetime_scale_and_alpha() {
        let mut rgba = vec![0; 512 * 512 * 4];
        for y in 512 - 96..512 - 64 {
            for x in 224..256 {
                rgba[(y * 512 + x) * 4..(y * 512 + x) * 4 + 4].copy_from_slice(&[255; 4]);
            }
        }
        let textures = HashMap::from([(
            ASSET.into(),
            TextureData {
                width: 512,
                height: 512,
                original_width: 512,
                original_height: 512,
                rgba,
            },
        )]);
        let mut effects = InteractionEffects::default();
        effects.emit_consumable(822, [32.; 2]);
        effects.particles.truncate(1);
        let p = &mut effects.particles[0];
        p.position = [32.; 2];
        p.rotation = 0.;
        p.remaining = 0.5;
        let mut canvas = Canvas::new(64, 64);
        effects.draw(
            &mut canvas,
            &textures,
            &Camera {
                origin: [0.; 2],
                zoom: 1.,
            },
        );
        // Canvas blends onto its opaque output buffer; white at alpha127 gives RGB127.
        assert_eq!(canvas.pixels[(32 * 64 + 32) * 4], 127);
        assert_eq!(canvas.pixels[(32 * 64 + 32) * 4 + 3], 255);
        assert_eq!(canvas.pixels[(32 * 64 + 20) * 4 + 3], 0);
    }

    #[test]
    fn planting_sprite_uses_seed_layers_moves_and_fades_without_build_puffs() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../gameFiles/Growtopia v2-994");
        if !root.join("items.dat").is_file() {
            return;
        }
        let items = crate::items::ItemDatabase::parse_network(
            &std::fs::read(root.join("items.dat")).unwrap(),
        )
        .unwrap();
        let mut textures = HashMap::new();
        textures.insert(
            "game/seed.rttex".into(),
            crate::assets::load_texture(root.join("game/seed.rttex")).unwrap(),
        );
        let camera = Camera {
            origin: [0.; 2],
            zoom: 4.,
        };
        let mut effects = InteractionEffects::default();
        effects.emit_seed(3, [20., 18.], [90., 35.]);
        let mut sheet = Canvas::new(400, 640);
        sheet.fill([96, 215, 242, 255]);
        for row in 0..4 {
            let mut image = Canvas::new(400, 160);
            image.fill([96, 215, 242, 255]);
            let blank = image.pixels.clone();
            effects.draw_seeds(&mut image, &textures, &camera, &items);
            assert_ne!(image.pixels, blank);
            assert!(effects.particles.is_empty());
            for y in 0..160 {
                let dst = ((row * 160 + y) * 400 * 4) as usize;
                let src = (y * 400 * 4) as usize;
                sheet.pixels[dst..dst + 400 * 4].copy_from_slice(&image.pixels[src..src + 400 * 4]);
            }
            for _ in 0..6 {
                effects.tick(1. / 60.);
            }
        }
        assert!(effects.seeds[0].position[0] > 20.);
        assert!(effects.seeds[0].scale < 1.);
        for _ in 0..120 {
            effects.tick(1. / 60.);
        }
        assert!(effects.seeds.is_empty());
        sheet
            .write_png(std::path::Path::new("target/seed-placement-flight.png"))
            .unwrap();
    }

    #[test]
    fn native_puff_lifetime_and_action_sizes() {
        let mut effects = InteractionEffects::default();
        effects.emit_build([16., 16.]);
        effects.emit_punch([48., 16.]);
        assert_eq!(effects.particles[0].scale, 1.);
        assert_eq!(effects.particles[1].scale, 2.);
        let angle = effects.particles[0].rotation;
        effects.tick(0.125);
        assert!((effects.particles[0].rotation - (angle + 45.).rem_euclid(360.)).abs() < 0.001);
        assert_eq!(effects.particles[0].frame, 2);
        effects.tick(0.374);
        assert_eq!(effects.particles.len(), 2);
        effects.tick(0.002);
        assert!(effects.particles.is_empty());
    }

    #[test]
    fn puff_atlas_columns_follow_native_remaining_time_including_last_frame() {
        let mut effects = InteractionEffects::default();
        effects.emit_build([16.; 2]);
        assert_eq!(effects.particles[0].frame, 0);
        effects.tick(1. / 128.);
        assert_eq!(effects.particles[0].frame, 1);
        // Exactly1/16 second is still frame1; the next update selects2.
        effects.tick(7. / 128.);
        assert_eq!(effects.particles[0].frame, 1);
        effects.tick(1. / 128.);
        assert_eq!(effects.particles[0].frame, 2);
        effects.tick(47. / 128.);
        assert_eq!(effects.particles[0].frame, 7);
        effects.tick(1. / 128.);
        assert_eq!(effects.particles[0].frame, 8);
        effects.tick(7. / 128.);
        assert!(effects.particles.is_empty());
    }

    #[test]
    fn bursts_remain_bounded_and_jitter_stays_inside_target_tile() {
        let mut effects = InteractionEffects::default();
        for _ in 0..2048 {
            let offset = effects.jitter();
            assert!(
                offset
                    .into_iter()
                    .all(|value| (-16. ..=16.).contains(&value))
            );
            effects.emit_build(offset);
        }
        assert_eq!(effects.particles.len(), LIMIT);
        effects.tick(f32::NAN);
        effects.tick(-1.);
        assert_eq!(effects.particles.len(), LIMIT);
        effects.tick(1.);
        assert!(effects.particles.is_empty());
    }

    #[test]
    fn native_pool_reuses_free_slots_and_full_pool_overwrites_first_equal_priority() {
        let mut effects = InteractionEffects::default();
        effects.emit_build([0.; 2]);
        effects.tick(0.25);
        effects.emit_build([1.; 2]);
        effects.tick(0.25);
        assert_eq!(effects.particles[0].slot, 1);
        effects.emit_punch([2.; 2]);
        assert_eq!(
            effects.particles.iter().map(|p| p.slot).collect::<Vec<_>>(),
            vec![0, 1]
        );
        assert_eq!(effects.particles[0].position, [2.; 2]);
        for i in 2..LIMIT {
            effects.emit_build([i as f32; 2]);
        }
        effects.emit_build([999.; 2]);
        assert_eq!(effects.particles[0].position, [999.; 2]);
        assert_eq!(effects.particles[1].position, [1.; 2]);
        assert_eq!(effects.particles[511].position, [511.; 2]);
    }

    #[test]
    fn rendering_reads_the_updated_atlas_column_instead_of_static_first_frame() {
        let mut rgba = Vec::new();
        for _ in 0..32 {
            for x in 0..288 {
                rgba.extend_from_slice(&[(x / 32) as u8 * 20, 0, 0, 255]);
            }
        }
        let mut textures = HashMap::new();
        textures.insert(
            ASSET.into(),
            TextureData {
                width: 288,
                height: 32,
                original_width: 288,
                original_height: 32,
                rgba,
            },
        );
        let mut effects = InteractionEffects::default();
        effects.emit_build([16.; 2]);
        let camera = Camera {
            origin: [0.; 2],
            zoom: 1.,
        };
        let mut canvas = Canvas::new(32, 32);
        for (dt, expected) in [(0., 0), (1. / 128., 1), (15. / 128., 2), (45. / 128., 8)] {
            effects.tick(dt);
            canvas.fill([0; 4]);
            effects.draw(&mut canvas, &textures, &camera);
            assert_eq!(canvas.pixels[(16 * 32 + 16) * 4], expected * 20);
        }
    }

    #[test]
    fn original_atlas_puff_timeline_and_held_build_cloud() {
        let root = std::path::Path::new("../gameFiles/Growtopia v2-994");
        if !root.exists() {
            return;
        }
        let res = crate::render::Resources::load(root).unwrap();
        let mut textures = HashMap::new();
        textures.insert(
            ASSET.into(),
            crate::assets::load_texture(root.join(ASSET)).unwrap(),
        );
        let times = [
            0., 0.03125, 0.09375, 0.15625, 0.21875, 0.28125, 0.34375, 0.40625, 0.46875, 0.5,
        ];
        let camera = Camera {
            origin: [0.; 2],
            zoom: 3.,
        };
        let mut canvas = Canvas::new(2000, 440);
        canvas.fill([96, 215, 242, 255]);
        for (column, age) in times.into_iter().enumerate() {
            let x = column as f32 * 200. + 100.;
            canvas.label(
                &res,
                &format!("{age:.3}s"),
                x - 35.,
                8.,
                18.,
                [255; 4],
                false,
            );
            for (y, build) in [(90., true), (270., false)] {
                let mut effects = InteractionEffects::default();
                if build {
                    effects.emit_build([x / 3., y / 3.]);
                } else {
                    effects.emit_punch([x / 3., y / 3.]);
                }
                effects.particles[0].rotation = 0.;
                effects.tick(age);
                effects.draw(&mut canvas, &textures, &camera);
            }
        }
        std::fs::create_dir_all("validation/punch-particle-correction").unwrap();
        canvas
            .write_png(std::path::Path::new(
                "validation/punch-particle-correction/corrected-puff-timeline.png",
            ))
            .unwrap();
        let mut cloud = Canvas::new(480, 320);
        cloud.fill([96, 215, 242, 255]);
        let mut effects = InteractionEffects::default();
        // Ten consecutive 50ms build emissions; each puff advances independently.
        for _ in 0..10 {
            effects.tick(0.05);
            let jitter = effects.jitter();
            effects.emit_build([80. + jitter[0], 53. + jitter[1]]);
        }
        effects.draw(&mut cloud, &textures, &camera);
        cloud
            .write_png(std::path::Path::new(
                "validation/punch-particle-correction/corrected-build-cloud.png",
            ))
            .unwrap();
    }

    #[test]
    fn missing_atlas_draw_preserves_canvas() {
        let mut effects = InteractionEffects::default();
        effects.emit_punch([16., 16.]);
        let mut canvas = Canvas::new(32, 32);
        canvas.fill([30, 40, 50, 255]);
        let before = canvas.pixels.clone();
        effects.draw(
            &mut canvas,
            &HashMap::new(),
            &Camera {
                origin: [0., 0.],
                zoom: 1.,
            },
        );
        assert_eq!(canvas.pixels, before);
    }
}
impl InteractionEffects {
    pub fn emit_seed(&mut self, item: u16, position: [f32; 2], destination: [f32; 2]) {
        self.seeds.push(SeedFlight {
            item,
            position,
            destination,
            scale: 1.,
            alpha: 1.,
            velocity: [0.; 2],
            acceleration: 0.1,
            age: 0.,
        });
    }

    pub fn seed_flights(&self) -> impl Iterator<Item = &SeedFlight> {
        self.seeds.iter()
    }

    pub fn draw_seeds(
        &self,
        canvas: &mut Canvas,
        textures: &HashMap<String, TextureData>,
        camera: &Camera,
        items: &crate::items::ItemDatabase,
    ) {
        for seed in &self.seeds {
            if let Some(item) = items.records.get(seed.item as usize) {
                let center = camera.project(seed.position);
                let size = 32. * seed.scale * camera.zoom;
                crate::tile_visuals::draw_icon_alpha(
                    canvas,
                    textures,
                    item,
                    Rect {
                        x: center[0] - size * 0.5,
                        y: center[1] - size * 0.5,
                        w: size,
                        h: size,
                    },
                    seed.alpha,
                );
            }
        }
    }

    pub fn jitter(&mut self) -> [f32; 2] {
        [self.random() * 32. - 16., self.random() * 32. - 16.]
    }
    fn random(&mut self) -> f32 {
        self.random ^= self.random << 13;
        self.random ^= self.random >> 17;
        self.random ^= self.random << 5;
        self.random as f32 / u32::MAX as f32
    }

    /// Native UpdateBuild emits type 1 at its already randomized target spot.
    /// Call once for each 50 ms of the ordinary build pose.
    pub fn emit_build(&mut self, position: [f32; 2]) {
        self.emit(position, 1.);
    }

    /// Native confirmed tile damage emits type 1 at tile center with scale 2.
    pub fn emit_punch(&mut self, position: [f32; 2]) {
        self.emit(position, 2.);
    }

    /// Windows OnBuild1400b626c: action8 emits once, before returning without a hand pose.
    pub fn emit_consumable(&mut self, item: u16, position: [f32; 2]) {
        self.emit_native_particle(if item == 822 { 36 } else { 1 }, position);
    }

    /// Supported native ParticleSystem::Add selectors; unknown effects stay explicit.
    pub fn emit_native_particle(&mut self, effect: i32, position: [f32; 2]) -> bool {
        self.emit_native_particle_scaled(effect, position, 0., 1.)
    }

    /// Type1 retains Add's scale argument. Composite type36 supplies child scale0 itself.
    /// `angle` and `scale` are Add's fifth and sixth arguments.
    pub fn emit_native_particle_scaled(
        &mut self,
        effect: i32,
        position: [f32; 2],
        angle: f32,
        scale: f32,
    ) -> bool {
        if !position.iter().all(|v| v.is_finite()) || !scale.is_finite() {
            return false;
        }
        if effect == 1 {
            self.emit(position, scale);
            return true;
        }
        if effect != 36 {
            return self.native.add(effect, position, crate::particles::Add { angle, value: scale, ..Default::default() });
        }
        // Add14019a410 effect36 expands ten type35 droplets: +/-8 position,
        // random0..360 direction, speed60. See docs/research/consumables/animation.md.
        self.emit_droplets(position, 0., 360.);
        true
    }

    #[cfg(test)]
    pub fn set_emotes(&mut self, emotes: Vec<EmoteParticle>) {
        self.emotes = emotes;
    }

    pub fn emit_emote(&mut self, kind: i32, position: [f32; 2], angle: f32, scale: f32) {
        if self.emotes.len() < LIMIT {
            self.emotes.extend(EmoteParticle::new(kind, position, angle, scale, &mut self.rand));
        }
    }

    /// Effect 34: the same ten droplets within 80 degrees of `angle` (screen degrees).
    pub fn emit_splash(&mut self, position: [f32; 2], angle: f32) {
        self.emit_droplets(position, angle - 80., 160.);
    }

    /// Eight type 9 particles, as Windows 1400b6114 adds them when an avatar is hurt.
    pub fn emit_ouch(&mut self, position: [f32; 2]) {
        for _ in 0..8 {
            let rotation = self.random() * 360.;
            let slot = self.emit(position, 1.);
            let particle = self.particles.iter_mut().find(|p| p.slot == slot).unwrap();
            particle.kind = Kind::Ouch;
            particle.rotation = rotation;
            let angle = rotation.to_radians();
            particle.velocity = [angle.cos() * 60., angle.sin() * 60.];
        }
    }

    fn emit_droplets(&mut self, position: [f32; 2], first: f32, spread: f32) {
        for _ in 0..10 {
            let rotation = (first + self.random() * spread).rem_euclid(360.);
            let point = [
                position[0] + self.random() * 16. - 8.,
                position[1] + self.random() * 16. - 8.,
            ];
            let slot = self.emit(point, 1.);
            let particle = self.particles.iter_mut().find(|p| p.slot == slot).unwrap();
            particle.kind = Kind::Water;
            particle.remaining = 1.;
            particle.rotation = rotation;
            particle.velocity = [
                rotation.to_radians().cos() * 60.,
                rotation.to_radians().sin() * 60.,
            ];
        }
    }

    fn emit(&mut self, position: [f32; 2], scale: f32) -> usize {
        // 14019a410 chooses the first free native slot, then first lowest priority.
        // All ordinary puffs have priority100, so a full pool replaces slot0.
        let slot = if self.particles.len() == LIMIT {
            0
        } else {
            self.particles
                .iter()
                .enumerate()
                .find_map(|(i, p)| (p.slot != i).then_some(i))
                .unwrap_or(self.particles.len())
        };
        let rotation = self.random() * 360.;
        let particle = Particle {
            slot,
            position,
            remaining: 0.5,
            frame: 0,
            rotation,
            scale,
            kind: Kind::Puff,
            velocity: [0.; 2],
        };
        if self.particles.len() == LIMIT {
            self.particles[0] = particle;
        } else {
            self.particles.insert(slot, particle);
        }
        slot
    }

    pub fn tick(&mut self, dt: f32) {
        if !dt.is_finite() || dt <= 0. {
            return;
        }
        self.seeds.retain_mut(|seed| seed.tick(dt));
        self.emotes.retain_mut(|p| p.tick(dt));
        for particle in &mut self.particles {
            for axis in 0..2 {
                particle.position[axis] += particle.velocity[axis] * dt;
            }
            particle.remaining -= dt;
            if particle.remaining <= 0. {
                continue;
            }
            if particle.kind == Kind::Ouch {
                particle.rotation = (particle.rotation - dt * 720.).rem_euclid(360.);
                particle.velocity = particle.velocity.map(|v| v * (1. - dt));
                continue;
            }
            if particle.kind == Kind::Water {
                particle.velocity[1] += dt * 120.;
                particle.rotation = particle.velocity[1]
                    .atan2(particle.velocity[0])
                    .to_degrees();
                continue;
            }
            particle.rotation += dt * 360.;
            if particle.rotation >= 360. {
                particle.rotation -= 360.;
            }
            // Windows type1 maps to normalized switch0, not switch1 (type2).
            // 140167f44: frame = 8 - trunc((remaining * 8) + (remaining * 8)).
            // First positive update selects1; the final live interval selects8.
            let frames_left = particle.remaining * 8.;
            particle.frame = (8 - (frames_left + frames_left) as i32).clamp(0, 8) as u32;
        }
        self.particles.retain(|particle| particle.remaining > 0.);
    }

    pub fn draw(
        &self,
        canvas: &mut Canvas,
        textures: &HashMap<String, TextureData>,
        camera: &Camera,
    ) {
        let Some(texture) = textures.get(ASSET) else {
            return;
        };
        for p in &self.emotes {
            let ([x, y], size, alpha, mirrored, additive) = p.look();
            let center = camera.project(p.position);
            let size = size * 32. * camera.zoom;
            let src = Rect { x: x * 32., y: y * 32., w: 32., h: 32. };
            let dst = Rect { x: center[0] - size * 0.5, y: center[1] - size * 0.5, w: size, h: size };
            let tint = [255, 255, 255, (alpha.clamp(0., 1.) * 255.) as u8];
            canvas.additive = additive;
            canvas.blit_rotated(texture, src, dst, tint, mirrored, p.rotation, center);
        }
        canvas.additive = false;
        for particle in &self.particles {
            let center = camera.project(particle.position);
            let (cell, scale) = match particle.kind {
                Kind::Puff => ([particle.frame, 0], particle.scale),
                Kind::Water => ([7, 2], particle.remaining),
                // Render case 14016c88d: shrinks to half size over its half second.
                Kind::Ouch => ([1, 1], particle.remaining + 0.5),
            };
            let size = 32. * scale * camera.zoom;
            canvas.blit_rotated(
                texture,
                Rect {
                    x: (cell[0] * 32) as f32,
                    y: (cell[1] * 32) as f32,
                    w: 32.,
                    h: 32.,
                },
                Rect {
                    x: center[0] - size * 0.5,
                    y: center[1] - size * 0.5,
                    w: size,
                    h: size,
                },
                [
                    255,
                    255,
                    255,
                    if particle.kind == Kind::Water {
                        (particle.remaining * 255.) as u8
                    } else {
                        255
                    },
                ],
                false,
                particle.rotation,
                center,
            );
        }
    }
}
