//! Ordinary interaction particles recovered from Windows 2.994.
//! See docs/punch-effects-research/README.md for provenance and limits.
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
    position: [f32; 2],
    age: f32,
    rotation: f32,
    scale: f32,
}

#[derive(Clone, Debug)]
pub struct InteractionEffects {
    particles: Vec<Particle>,
    random: u32,
}
impl Default for InteractionEffects {
    fn default() -> Self {
        Self {
            particles: Vec::new(),
            random: 0x0009_9450,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn native_puff_lifetime_and_action_sizes() {
        let mut effects = InteractionEffects::default();
        effects.emit_build([16., 16.]);
        effects.emit_punch([48., 16.]);
        assert_eq!(effects.particles[0].scale, 1.);
        assert_eq!(effects.particles[1].scale, 2.);
        let angle = effects.particles[0].rotation;
        effects.tick(0.125);
        assert!((effects.particles[0].rotation - (angle - 90.).rem_euclid(360.)).abs() < 0.001);
        effects.tick(0.374);
        assert_eq!(effects.particles.len(), 2);
        effects.tick(0.002);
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
        if self.particles.len() == LIMIT {
            self.particles.remove(0);
        }
        let rotation = self.random() * 360.;
        self.particles.push(Particle {
            position,
            age: 0.,
            rotation,
            scale,
        });
    }

    pub fn tick(&mut self, dt: f32) {
        if !dt.is_finite() || dt <= 0. {
            return;
        }
        for particle in &mut self.particles {
            particle.age += dt;
            particle.rotation = (particle.rotation - dt * 720.).rem_euclid(360.);
        }
        self.particles.retain(|particle| particle.age < 0.5);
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
                    x: 0.,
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
