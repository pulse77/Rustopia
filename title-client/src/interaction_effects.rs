//! Interaction puffs and flying seed sprites recovered from Windows 2.994.
//! See docs/punch-effects-research and docs/seed-placement-animation for provenance and limits.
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
}

#[derive(Clone, Debug)]
pub struct InteractionEffects {
    particles: Vec<Particle>,
    seeds: Vec<SeedFlight>,
    random: u32,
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
            particles: Vec::new(),
            seeds: Vec::new(),
            random: 0x0009_9450,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn planting_sprite_uses_seed_layers_moves_and_fades_without_build_puffs() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../Growtopia v2-994");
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
        let root = std::path::Path::new("../Growtopia v2-994");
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

    fn emit(&mut self, position: [f32; 2], scale: f32) {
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
        };
        if self.particles.len() == LIMIT {
            self.particles[0] = particle;
        } else {
            self.particles.insert(slot, particle);
        }
    }

    pub fn tick(&mut self, dt: f32) {
        if !dt.is_finite() || dt <= 0. {
            return;
        }
        self.seeds.retain_mut(|seed| seed.tick(dt));
        for particle in &mut self.particles {
            particle.remaining -= dt;
            if particle.remaining <= 0. {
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
        for particle in &self.particles {
            let center = camera.project(particle.position);
            let size = 32. * particle.scale * camera.zoom;
            canvas.blit_rotated(
                texture,
                Rect {
                    x: (particle.frame * 32) as f32,
                    y: 0.,
                    w: 32.,
                    h: 32.,
                },
                Rect {
                    x: center[0] - size * 0.5,
                    y: center[1] - size * 0.5,
                    w: size,
                    h: size,
                },
                [255; 4],
                false,
                particle.rotation,
                center,
            );
        }
    }
}
