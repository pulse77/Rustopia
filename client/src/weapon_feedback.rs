//! What a player sees and hears when it hits a tile, and what a hit leaves on another player:
//! `AvatarRenderData::OnDamagedTile` (5.63 `1403bd030`), `OnDestroyedTile` (`1403bf840`), the hit
//! face of `OnHitVFX` (`14050e110`, `1403b63a0`) and the weapon sound override.
//!
//! Only the older particles of tiles are here; `tile_hit_effects` has the newer emitters
//! (`ParticleSystem::AddEmitter` `1409d1650`) and decides which hits show these too.

use std::{borrow::Cow, collections::HashMap};

use crate::{
    assets::TextureData,
    avatar::{Camera, Player},
    clothing::effects::Spawn,
    emotes::Rand,
    particles::{self, Add, toward},
    render::Canvas,
};

const HAT: usize = 0;
const SHOES: usize = 3;
const FACE: usize = 4;
const HAND: usize = 5;
const BACK: usize = 6;
const CHEST: usize = 8;

const SMOKE: i32 = 1;
const FLASH: i32 = 2;
const CONFETTI: i32 = 0x18;
const SPARK: i32 = 0x29;
const DEBRIS: i32 = 0x2b;
const SHRAPNEL: i32 = 0x61;
const TRAIL: i32 = 0x14;
const FRUIT: i32 = 0x10d;
const SPIN: i32 = 0x111;
const SWEET: i32 = 0x11e;
const RISING: i32 = 0x13e;
const GLOW: i32 = 0x142;
const SHELL_SPARK: i32 = 0x160;
const SHELL: i32 = 0x162;
const ROSE: i32 = 0x167;
const PETAL: i32 = 0x169;
const STREAMER: i32 = 0x185;

/// The item action of pinatas.
pub const PINATA: u8 = 35;
/// The face a player hit by the Cactus Cannon makes (`1403da1fb`).
const STUNG: u32 = 22;

/// The player that hits.
#[derive(Clone, Copy, Debug, Default)]
pub struct Hitter {
    /// `Player::looks`.
    pub looks: [u16; 9],
    pub punch_type: u8,
    /// The collision box.
    pub size: [f32; 2],
}
impl Hitter {
    pub fn of(player: &Player) -> Self {
        Self { looks: player.looks(), punch_type: player.extra.punch_type, size: player.size }
    }
}

/// The tile that is hit. For a broken tile this is what stood there before.
#[derive(Clone, Copy, Debug, Default)]
pub struct Struck {
    pub foreground: u16,
    pub background: u16,
    pub flags: u16,
    /// The foreground item's action is [`PINATA`].
    pub pinata: bool,
    /// Centre of the tile.
    pub at: [f32; 2],
}

/// Which of the four neon eye shades is worn: red, green-blue, purple, orange.
fn shades(face: u16) -> Option<usize> {
    [8816, 8822, 8820, 8818].iter().position(|&id| id == face)
}
fn scatter(rand: &mut Rand, at: [f32; 2]) -> [f32; 2] {
    let reach = rand.float(-10., 10.);
    let arc = (90. - reach * 0.7).max(10.);
    let (sin, cos) = rand.float(-arc, arc).to_radians().sin_cos();
    [at[0] + cos * reach, at[1] + sin * reach]
}
fn still(kind: i32, at: [f32; 2], value: f32) -> Spawn {
    Spawn { kind, at, add: Add { value, ..Add::default() } }
}

/// `OnDamagedTile`: the particles of a hit that did not break the tile.
pub fn damaged(by: &Hitter, tile: &Struck, rand: &mut Rand) -> Vec<Spawn> {
    let hand = by.looks[HAND];
    if hand == 7912 {
        return vec![still(SPIN, tile.at, 2.)];
    }
    if let Some(i) = shades(by.looks[FACE]) {
        return (0..10).map(|_| still(GLOW, scatter(rand, tile.at), i as f32)).collect();
    }
    if hand == 9340 && by.punch_type == 111 {
        return vec![still(ROSE, tile.at, 1.5)];
    }
    if by.punch_type == 170 {
        return Vec::new();
    }
    if tile.pinata {
        return match tile.foreground {
            836 => (0..3)
                .map(|_| {
                    let value = -(rand.int(0, 3) as f32);
                    Spawn {
                        kind: SPARK,
                        at: tile.at,
                        add: Add { angle: rand.float(0., 360.), value, ..Add::default() },
                    }
                })
                .collect(),
            // `tile_hit_effects` has the emitter of this one.
            10294 => Vec::new(),
            10826 => vec![still(STREAMER, tile.at, 0.); 4],
            _ => vec![still(CONFETTI, tile.at, 0.); 4],
        };
    }
    let lit = tile.flags & 0x40 != 0;
    if matches!(hand, 11006 | 9058) || tile.foreground == 6398 && !lit || tile.foreground == 10682 && lit {
        return Vec::new();
    }
    vec![still(SMOKE, tile.at, 2.)]
}

/// `OnDestroyedTile`: the particles of a broken tile, and the sound at the player.
pub fn destroyed(by: &Hitter, tile: &Struck, rand: &mut Rand) -> (Vec<Spawn>, Option<&'static str>) {
    if tile.foreground == 0 && tile.background == 0 {
        return (Vec::new(), None);
    }
    let hand = by.looks[HAND];
    let (own, sound) = crate::tile_extras_view::broken(hand);
    if let Some((kind, add)) = own {
        return (vec![Spawn { kind, at: tile.at, add }], sound);
    }
    (pieces(by, tile, rand), sound)
}

fn pieces(by: &Hitter, tile: &Struck, rand: &mut Rand) -> Vec<Spawn> {
    let (looks, at) = (&by.looks, tile.at);
    let hand = looks[HAND];
    if let Some(i) = shades(looks[FACE]) {
        return (0..15).map(|_| still(RISING + i as i32, scatter(rand, at), 1.)).collect();
    }
    if looks[CHEST] == 9254 {
        return vec![still(SHELL + rand.int(0, 4), at, 0.)];
    }
    let fan = match (looks[SHOES], looks[HAT]) {
        (7950, _) => Some(FRUIT),
        (_, 8372) => Some(SWEET),
        _ => None,
    };
    if let Some(kind) = fan {
        return (0..8)
            .map(|i| {
                let angle = (rand.float(-20., 20.) + i as f32 * 33.75 + 135.).rem_euclid(360.);
                let at = at.map(|v| v + rand.float(-16., 16.));
                Spawn { kind, at, add: Add { angle, value: 6994., ..Add::default() } }
            })
            .collect();
    }
    if hand == 6312 {
        let mut all: Vec<_> = (0..16)
            .map(|_| {
                let at = [0, 1].map(|i| at[i] + rand.float(-by.size[i], by.size[i]));
                Spawn { kind: DEBRIS, at, add: Add { angle: rand.float(0., 360.), value: 20., ..Add::default() } }
            })
            .collect();
        all.push(Spawn { kind: FLASH, at, add: Add { angle: 1., value: 1., ..Add::default() } });
        return all;
    }
    if hand == 7912 {
        return vec![still(SPIN, at, 2.)];
    }
    let mut all = vec![still(SMOKE, at, 2.)];
    if tile.pinata {
        match tile.foreground {
            10294 => {}
            10826 => all.extend([still(STREAMER, at, 0.); 32]),
            _ => all.extend([still(CONFETTI, at, 0.); 32]),
        }
    } else if matches!(hand, 1874 | 9082) || looks[BACK] == 8366 {
        let id = if tile.foreground != 0 { tile.foreground } else { tile.background };
        all.push(still(SHRAPNEL, at, id.into()));
    }
    all
}

/// The face of a player that `OnHitVFX` marked with the Cactus Cannon. The original never clears
/// the mark; the next `OnHitVFX` replaces it.
pub fn stung_face(player: &Player) -> Option<u32> {
    (player.extra.hit_effect_item == 10800).then_some(STUNG)
}

/// `NetAvatar::CheckWeaponOverrideAndPlayPositioned` (5.43 `140b72160`; no match in 5.63): at most
/// one sound every 150 ms, and the server's weapon sound instead of `file` when it sent one.
/// An empty name is silent.
pub fn weapon_sound(player: &mut Player, file: Cow<'static, str>, now_ms: u64) -> Option<Cow<'static, str>> {
    if !player.can_play_audio_again(now_ms) {
        return None;
    }
    let own = &player.extra.weapon_sfx[0];
    let file = if own.is_empty() { file } else { Cow::Owned(own.clone()) };
    (!file.is_empty()).then_some(file)
}

/// The shooter of a paintball marker (punch type 115) punches at the tile it painted
/// (`OnTileBePaintballed`, 5.43 `140b7eac0`). `index` is the tile's place in the map.
pub fn paint_punch(player: &mut Player, index: usize, width: usize) {
    if player.extra.punch_type == 115 && width > 0 {
        player.pose.interact([index % width, index / width].map(|v| v as f32 * 32. + 16.), false);
    }
}

#[derive(Clone, Debug)]
struct Bit {
    kind: i32,
    at: [f32; 2],
    vel: [f32; 2],
    angle: f32,
    value: f32,
    value2: f32,
    life: f32,
    frame: i32,
}

/// The older particles that only these hits make. Everything else goes to `particles::Particles`.
#[derive(Clone, Debug, Default)]
pub struct Bits {
    list: Vec<Bit>,
    rand: Rand,
    /// For `Particles::add`: what these particles leave behind.
    children: Vec<Spawn>,
    sounds: Vec<(&'static str, [f32; 2])>,
}

struct Look {
    sheet: &'static str,
    cell: [i32; 2],
    size: f32,
    colour: [u8; 3],
    alpha: f32,
    angle: f32,
    additive: bool,
}

const SHEET2: &str = "game/particles2.rttex";
const SHEET4: &str = "game/particles4.rttex";
const SHEET7: &str = "game/particles7.rttex";
/// The sheets `Bits::draw` needs.
pub const ASSETS: [&str; 3] = [SHEET2, SHEET4, SHEET7];
const MOST: usize = 512;

impl Bits {
    /// The kind and the place of each.
    pub fn alive(&self) -> impl Iterator<Item = (i32, [f32; 2])> {
        self.list.iter().map(|b| (b.kind, b.at))
    }
    /// `ParticleSystem::Add` for the kinds of this list. False when the kind is not one of them.
    pub fn spawn(&mut self, s: Spawn) -> bool {
        if !matches!(s.kind, FRUIT | SPIN | SWEET | 0x13e..=0x142 | SHELL_SPARK | 0x162..=0x165 | ROSE | PETAL | STREAMER)
        {
            return false;
        }
        if !s.at.iter().chain([&s.add.angle, &s.add.value]).all(|v| v.is_finite()) {
            return true;
        }
        if s.kind == ROSE {
            // 5.63 `1409d1173`: four petals around the place.
            for _ in 0..4 {
                let at = s.at.map(|v| v + self.rand.float(-16., 16.));
                self.spawn(still(PETAL, at, 1.));
            }
            return true;
        }
        if self.list.len() >= MOST {
            return true;
        }
        let bit = self.start(s);
        self.list.push(bit);
        true
    }

    /// `Particle::Init` `1408416b0`.
    fn start(&mut self, s: Spawn) -> Bit {
        let rand = &mut self.rand;
        let (sin, cos) = s.add.angle.to_radians().sin_cos();
        let along = |speed: f32| [cos * speed, sin * speed];
        let mut p = Bit {
            kind: s.kind,
            at: s.at,
            vel: [0.; 2],
            angle: s.add.angle,
            value: s.add.value,
            value2: 0.,
            life: 1.,
            frame: 0,
        };
        match s.kind {
            FRUIT | SWEET => {
                (p.life, p.value) = (2., 2.);
                p.vel = along(rand.float(80., 200.));
                p.angle = rand.float(0., 360.);
            }
            SPIN => {
                p.life = 0.5;
                p.angle = rand.float(0., 360.);
            }
            0x13e..=0x141 => {
                (p.life, p.value, p.value2) = (2., 0., 1.);
                p.vel = [rand.float(-2., 2.), -10.];
            }
            GLOW => p.life = 0.5,
            SHELL_SPARK => {
                p.life = 2.;
                // A negative number means the slower inner ring; it carries the colour either way.
                let speed = if p.value < 0. { rand.float(40., 170.) } else { rand.float(170., 220.) };
                p.frame = p.value.abs() as i32;
                p.vel = along(speed);
                (p.value, p.value2) = (rand.float(0.7, 1.2), 1.);
            }
            0x162..=0x165 => {
                p.frame = s.kind - SHELL;
                p.kind = SHELL;
                p.vel = along(p.value);
                (p.life, p.value, p.value2) = (10., 0.25, 1.);
                self.sounds.push(("audio/launch.wav", s.at));
            }
            PETAL => {
                p.life = s.add.value;
                p.frame = rand.float(6., 10.) as i32;
                p.value = rand.float(0.4, 0.6);
                p.value2 = rand.float(-90., 90.);
                p.angle = rand.float(-90., 90.);
                p.vel = [rand.float(-20., 20.), rand.float(-150., -100.)];
            }
            // STREAMER, which starts like the confetti.
            _ => {
                let way = if p.value != 0. { rand.float(180., 360.) } else { rand.float(0., 360.) };
                let (sin, cos) = way.to_radians().sin_cos();
                let speed = rand.float(40., 160.);
                p.vel = [cos * speed, sin * speed];
                p.angle = way;
                (p.life, p.value, p.value2) = (2., rand.float(-720., 720.), 1.);
            }
        }
        p
    }

    /// `Particle::Update` `140858220`. `screen_width` is the width of the view in pixels.
    pub fn tick(&mut self, dt: f32, screen_width: f32) {
        let dt = if dt.is_finite() { dt.clamp(0., 0.25) } else { 0. };
        self.rand.next(); // so that flickering cells change from frame to frame
        let mut list = std::mem::take(&mut self.list);
        let mut burst = Vec::new();
        list.retain_mut(|p| {
            p.life -= dt;
            p.at = [p.at[0] + p.vel[0] * dt, p.at[1] + p.vel[1] * dt];
            p.life > 0. && self.advance(p, dt, screen_width, &mut burst)
        });
        self.list = list;
        for s in burst {
            self.spawn(s);
        }
    }

    fn advance(&mut self, p: &mut Bit, dt: f32, screen_width: f32, burst: &mut Vec<Spawn>) -> bool {
        let rand = &mut self.rand;
        match p.kind {
            FRUIT | SWEET => {
                p.vel[1] += 120. * dt;
                p.value2 += dt;
                if p.value2 > 0.15 && p.life > 0.5 {
                    p.value2 -= 0.15;
                    if self.children.len() < MOST {
                        self.children.push(still(TRAIL, p.at, 0.));
                    }
                }
                p.angle = (p.angle + 360. * dt).rem_euclid(360.);
                p.value -= dt;
                p.value > 0.
            }
            SPIN => {
                p.angle = (p.angle + 360. * dt).rem_euclid(360.);
                p.frame = 8 - (p.life * 16.) as i32;
                true
            }
            0x13e..=0x141 => {
                p.value2 -= dt / 1.5;
                p.vel[0] += p.value * dt;
                p.vel[1] -= 10. * dt;
                p.value = (p.value + rand.float(-20., 20.) * dt).clamp(-20., 20.);
                p.value2 >= 0.2
            }
            SHELL => {
                p.angle = p.vel[1].atan2(p.vel[0]).to_degrees();
                p.vel[1] += 80. * dt;
                if p.vel[1] <= 0. {
                    return true;
                }
                self.sounds.push(("audio/fire_pop.wav", p.at));
                for i in 0..48 {
                    // The fourth shell mixes the colours.
                    let colour = if p.frame == 3 { rand.int(0, 3) } else { p.frame } as f32;
                    let value = if i < 32 { colour } else { -colour };
                    let add = Add { angle: rand.float(0., 360.), value, ..Add::default() };
                    burst.push(Spawn { kind: SHELL_SPARK, at: p.at, add });
                }
                false
            }
            SHELL_SPARK => {
                p.angle = p.vel[1].atan2(p.vel[0]).to_degrees();
                p.vel[1] += 80. * dt;
                for v in &mut p.vel {
                    toward(v, 0., 50. * dt);
                }
                p.value = (p.value - 0.5 * dt).max(0.);
                p.value2 -= 0.5 * dt;
                p.value2 > 0.
            }
            PETAL => {
                p.value = (p.value + dt / 3.).min(1.);
                p.angle += p.value2 * dt;
                if p.angle.abs() > 90. {
                    if p.angle * p.value2 > 0. {
                        p.value2 = 0.;
                    }
                    p.angle = p.angle.clamp(-90., 90.);
                }
                p.value2 += if p.angle < 0. { 160. } else { -160. } * dt + rand.float(-20., 20.) * dt;
                let drag = screen_width * 0.5 * dt;
                if p.vel[0].abs() > 40. {
                    toward(&mut p.vel[0], 0., drag);
                }
                if p.vel[1] < 0. {
                    toward(&mut p.vel[1], 0., drag);
                }
                p.vel[0] += rand.float(-30., 30.) * dt;
                p.vel[1] += 5. * dt;
                true
            }
            STREAMER => {
                toward(&mut p.vel[0], 0., 10. * dt);
                toward(&mut p.vel[1], 0., 10. * dt);
                p.vel[1] += 60. * dt;
                p.value += rand.float(-100., 100.);
                p.angle += p.value * dt;
                p.value2 -= 0.5 * dt;
                p.value2 > 0.
            }
            _ => true,
        }
    }

    /// Particles for `Particles::add`, once.
    pub fn take_children(&mut self) -> Vec<Spawn> {
        std::mem::take(&mut self.children)
    }
    /// Sounds and where they play, once.
    pub fn take_sounds(&mut self) -> Vec<(&'static str, [f32; 2])> {
        std::mem::take(&mut self.sounds)
    }

    /// `Particle::Render` `1408467a0`.
    fn look(p: &Bit, rand: &mut Rand) -> Look {
        let white =
            Look { sheet: SHEET4, cell: [0; 2], size: 1., colour: [255; 3], alpha: 1., angle: 0., additive: false };
        match p.kind {
            FRUIT => Look { sheet: SHEET2, cell: [rand.int(2, 5), 12], angle: p.angle, ..white },
            SWEET => Look { sheet: SHEET2, cell: [rand.int(8, 11), 15], angle: p.angle, ..white },
            SPIN => Look { sheet: SHEET2, cell: [p.frame + 3, 13], size: p.value, angle: p.angle, ..white },
            0x13e..=0x141 => Look {
                cell: [2 + (p.kind - RISING) * 3, 3],
                size: p.value2,
                alpha: (2.5 - p.life) * 0.5,
                additive: true,
                ..white
            },
            GLOW => Look {
                cell: [12, 3],
                size: 0.8,
                colour: match p.value as i32 {
                    0 => [0x89, 0x1e, 0x2b],
                    1 => [0x0f, 0x85, 0x5d],
                    2 => [0x44, 0x1c, 0x8c],
                    _ => [0xb8, 0x38, 0x02],
                },
                alpha: p.life * 0.5,
                additive: true,
                ..white
            },
            SHELL | SHELL_SPARK => {
                Look { cell: [p.frame + 9, 9], size: p.value, alpha: p.value2, angle: p.angle, additive: true, ..white }
            }
            PETAL => Look { cell: [p.frame, 10], size: p.value, alpha: p.life, angle: p.angle, ..white },
            _ => Look { sheet: SHEET7, cell: [rand.int(6, 8), 8], size: p.value2, ..white },
        }
    }

    pub fn draw(&self, canvas: &mut Canvas, textures: &HashMap<String, TextureData>, camera: &Camera) {
        let before = canvas.additive;
        let mut rand = self.rand.clone();
        for p in &self.list {
            let look = Self::look(p, &mut rand);
            let Some(texture) = textures.get(look.sheet) else { continue };
            canvas.additive = look.additive;
            let [r, g, b] = look.colour;
            let alpha = (look.alpha.clamp(0., 1.) * 255.) as u8;
            let cell = look.cell.map(|v| v.max(0) as u32);
            particles::sprite(canvas, texture, camera, cell, p.at, [look.size; 2], [r, g, b, alpha], look.angle, false);
        }
        canvas.additive = before;
    }
}

#[cfg(test)]
#[path = "weapon_feedback_tests.rs"]
mod tests;
