// SPDX-License-Identifier: MIT
//! Balloon Warz as 5.63 draws it: the colour of an avatar hit by a war balloon, the water
//! that drips off it, the splash of a balloon (game update 36), the balloon shield, and the
//! faction badge beside a name.
//!
//! 5.63 routines: OnFactionDataChanged `14050d920`, CalcColors `1403fd0c0`, clothing particles
//! `1403a90f0`, char-flag particles `1403a85d0`, OnParticleEffectV2 `14055ba10`,
//! ParticleEmitter::Init `140862b80`, Update `1409cda40`, EmitParticle `140862070` and
//! SetInitParticleInfo_Part2 `1408c8110`, and the name label `140506950`.
use crate::assets::TextureData;
use crate::avatar::{Camera, Player};
use crate::render::{Canvas, Rect, Resources};
use std::collections::{BTreeMap, HashMap};
use std::time::Duration;

const SHEET: &str = "game/particles.rttex";
const TEA_SHEET: &str = "game/particles5.rttex";
const ICONS: &str = "interface/flags/faction_icons.rttex";
/// ParticleSystem::AddV2 keeps this many particles.
const LIMIT: usize = 512;
/// charFlags bits read by AddCharFlagParticles.
const SHIELDED: u32 = 0x400_0000;
const SOAKED: u32 = 0x800_0000;
/// AvatarRenderData constructor `1403a5afb`: the red, green and blue balloon tints, packed
/// like every avatar colour (alpha in byte 0, then red, green, blue).
const TINTS: [u32; 3] = [0x3232_ffff, 0x32ff_32ff, 0xff32_32ff];

/// What OnFactionDataChanged says about one avatar.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Faction {
    /// The avatar's own faction: 0 none, 1 red, 2 green, 3 blue.
    pub side: i32,
    /// The faction whose balloon hit it, 0 for none.
    pub hit: i32,
    /// Non-zero while the avatar drips.
    pub wet: i32,
    pub bounty_level: i32,
    pub bounty_score: i32,
    /// The war is running.
    pub war: bool,
}
impl Faction {
    /// The colour of a hit avatar. Any other non-zero faction gives white, as 5.63 resets the
    /// tint before it picks one (5.43 kept the previous tint).
    pub fn tint(&self) -> Option<u32> {
        (self.hit != 0).then(|| match self.hit {
            hit @ 1..=3 => TINTS[hit as usize - 1],
            _ => u32::MAX,
        })
    }

    /// The colour of a worn item: the balloon tint replaces it when it is nearly opaque.
    pub fn wash(&self, colour: u32) -> u32 {
        self.tint().filter(|_| colour & 0xff > 0xe0).unwrap_or(colour)
    }
}

/// One ParticleV2: colour, alpha and scale move from the first value to the second.
#[derive(Clone, Debug)]
struct Particle {
    sheet: &'static str,
    cell: [u32; 2],
    at: [f32; 2],
    /// Start and end velocity.
    velocity: [[f32; 2]; 2],
    gravity: f32,
    alpha: [f32; 2],
    scale: [f32; 2],
    tint: [f32; 3],
    /// Fixed angle in degrees; `None` follows the velocity.
    angle: Option<f32>,
    life: f32,
    duration: f32,
}
impl Particle {
    fn progress(&self) -> f32 {
        (self.life / self.duration).clamp(0., 1.)
    }
    fn speed(&self) -> [f32; 2] {
        let t = self.progress();
        let [from, to] = self.velocity;
        // Gravity adds to the velocity by age; it is not accumulated.
        [from[0] + (to[0] - from[0]) * t, from[1] + (to[1] - from[1]) * t + self.gravity * self.life]
    }
    fn advance(&mut self, dt: f32) -> bool {
        self.life += dt;
        let speed = self.speed();
        self.at = [self.at[0] + speed[0] * dt, self.at[1] + speed[1] * dt];
        self.life < self.duration
    }
    fn draw(&self, canvas: &mut Canvas, textures: &HashMap<String, TextureData>, camera: &Camera) {
        let Some(texture) = textures.get(self.sheet) else { return };
        let t = self.progress();
        let mix = |[a, b]: [f32; 2]| a + (b - a) * t;
        let byte = |v: f32| (v.clamp(0., 1.) * 255.) as u8;
        let [r, g, b] = self.tint.map(byte);
        let speed = self.speed();
        let angle = self.angle.unwrap_or_else(|| speed[1].atan2(speed[0]).to_degrees());
        let tint = [r, g, b, byte(mix(self.alpha))];
        crate::particles::sprite(canvas, texture, camera, self.cell, self.at, [mix(self.scale); 2], tint, angle, false);
    }
}

/// The two particle-6 emitters an avatar can carry, as the time left to the next drop.
#[derive(Clone, Copy, Debug)]
struct Drips {
    /// Clothing emitter 1, from a balloon hit, and its colour.
    hit: Option<f32>,
    tint: [f32; 3],
    /// The emitter of char flag bit 27.
    soaked: Option<f32>,
}
impl Default for Drips {
    fn default() -> Self {
        Self { hit: None, tint: [1.; 3], soaked: None }
    }
}

/// An avatar as the emitters see it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wearer {
    pub net_id: i32,
    /// Bottom centre of the avatar.
    pub feet: [f32; 2],
    pub faction: Faction,
    pub char_flags: u32,
    /// OnTeaSoakedUpdate was received.
    pub tea: bool,
}
impl Wearer {
    pub fn new(player: &Player, tea: bool) -> Self {
        Self {
            net_id: player.net_id,
            feet: [player.position[0] + player.size[0] * 0.5, player.position[1] + player.size[1]],
            faction: player.extra.balloon,
            char_flags: player.state[0],
            tea,
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct BalloonWarz {
    particles: Vec<Particle>,
    drips: BTreeMap<i32, Drips>,
    /// Shielded avatars: the shield follows them.
    shields: Vec<[f32; 2]>,
    rand: crate::emotes::Rand,
}
impl BalloonWarz {
    fn push(&mut self, particle: Particle) {
        if self.particles.len() < LIMIT {
            self.particles.push(particle);
        }
    }

    /// OnParticleEffectV2 for kinds 1 to 5, the red, green, blue, yellow and white splashes:
    /// ten drops at once. Returns the sound when `loud`. Other kinds are not handled.
    pub fn splash(&mut self, kind: i32, at: [f32; 2], angle: f32, loud: bool) -> Option<&'static str> {
        let tint = match kind {
            1 => [1., 0., 0.],
            2 => [0., 1., 0.],
            3 => [0., 0., 1.],
            4 => [1., 1., 0.],
            5 => [1.; 3],
            _ => return None,
        };
        if !angle.is_finite() || at.iter().any(|v| !v.is_finite()) {
            return None;
        }
        for _ in 0..10 {
            let (sin, cos) = (angle + self.rand.float(-180., 180.)).to_radians().sin_cos();
            let speed = self.rand.float(25., 50.);
            let away = self.rand.float(8., 16.);
            self.push(Particle {
                sheet: SHEET,
                cell: [15, 11],
                at: [at[0] + cos * away, at[1] + sin * away],
                velocity: [[cos * speed, sin * speed]; 2],
                gravity: 30.,
                alpha: [1., 0.],
                scale: [1., 0.25],
                tint,
                angle: None,
                life: 0.,
                duration: 1.,
            });
        }
        loud.then_some("audio/squish.wav")
    }

    /// Particle 6, a drop falling off an avatar.
    fn drop_from(&mut self, feet: [f32; 2], sheet: &'static str, cell: [u32; 2], tint: [f32; 3]) {
        let x = feet[0] + self.rand.float(-8., 8.);
        let y = feet[1] - 16. + self.rand.float(-8., 8.);
        self.push(Particle {
            sheet,
            cell,
            at: [x, y],
            velocity: [[0.; 2], [0., 50.]],
            gravity: 0.,
            alpha: [0.7; 2],
            scale: [1., 0.],
            tint,
            angle: Some(90.),
            life: 0.,
            duration: 0.4,
        });
    }

    /// One frame: moves the drops and lets the wet avatars drip every 0.1 s.
    pub fn advance(&mut self, dt: f32, wearers: &[Wearer]) {
        if !dt.is_finite() || dt <= 0. {
            return;
        }
        self.particles.retain_mut(|p| p.advance(dt));
        self.drips.retain(|id, _| wearers.iter().any(|w| w.net_id == *id));
        self.shields.clear();
        for w in wearers {
            if w.char_flags & SHIELDED != 0 {
                self.shields.push([w.feet[0], w.feet[1] - 20.]);
            }
            let (wet, soaked) = (w.faction.wet != 0, w.char_flags & SOAKED != 0);
            if !wet && !soaked {
                self.drips.remove(&w.net_id);
                continue;
            }
            let mut drips = self.drips.get(&w.net_id).copied().unwrap_or_default();
            if !wet {
                // InitVars puts the emitter's colour back to white.
                drips.tint = [1.; 3];
            } else if let hit @ 1..=3 = w.faction.hit {
                drips.tint = std::array::from_fn(|i| f32::from(u8::from(i as i32 == hit - 1)));
            }
            if due(&mut drips.hit, wet, dt) {
                self.drop_from(w.feet, SHEET, [10, 9], drips.tint);
            }
            if due(&mut drips.soaked, soaked, dt) {
                // The emitter's angle, 720 or 200, picks the picture.
                let (sheet, cell) = if w.tea { (TEA_SHEET, [5, 14]) } else { (SHEET, [7, 2]) };
                self.drop_from(w.feet, sheet, cell, [1.; 3]);
            }
            self.drips.insert(w.net_id, drips);
        }
    }

    pub fn draw(&self, canvas: &mut Canvas, textures: &HashMap<String, TextureData>, camera: &Camera) {
        for particle in &self.particles {
            particle.draw(canvas, textures, camera);
        }
        // Particle 7: a still picture at twice its size.
        if let Some(texture) = textures.get(SHEET) {
            for &at in &self.shields {
                crate::particles::sprite(canvas, texture, camera, [0, 1], at, [2.; 2], [255; 4], 0., false);
            }
        }
    }
}

/// ParticleEmitter::Update: the first drop comes at once, the next ones 0.1 s apart.
fn due(timer: &mut Option<f32>, on: bool, dt: f32) -> bool {
    if !on {
        *timer = None;
        return false;
    }
    let left = timer.unwrap_or(0.) - dt;
    *timer = Some(if left <= 0. { 0.1 } else { left });
    left <= 0.
}

/// The badge beside a name: frame, alpha and angle in degrees.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Badge {
    frame: [u32; 2],
    alpha: u8,
    angle: f32,
}

fn badge(faction: &Faction, now: Duration) -> Option<Badge> {
    if faction.side == 0 {
        return None;
    }
    let pulse = |ms| crate::world_view::sin_pulse_by_ms(now, ms);
    let frame = [u32::try_from(faction.side - 1).ok()?, u32::from(faction.bounty_level > 0)];
    Some(if faction.bounty_level > 1 {
        Badge { frame, alpha: (pulse(1000.) * 60. + 190.) as u8, angle: pulse(3000.) * 20. }
    } else {
        Badge { frame, alpha: 255, angle: 0. }
    })
}

/// The faction badge and bounty score of DrawPlayerNameLabel (`140508ba7`-`140508ee0`). An
/// avatar with a faction shows it instead of its flag, guild or battle icon. `name` is the
/// top left of the name, `height` the height of its text and `scale` the screen's scale.
pub(crate) fn draw_badge(
    c: &mut Canvas,
    res: &Resources,
    faction: &Faction,
    name: [f32; 2],
    height: f32,
    scale: f32,
    now: Duration,
) {
    let (Some(badge), Some(texture)) = (badge(faction, now), res.textures.get(ICONS)) else { return };
    // 12 left and 20 up, then half a 16 px frame; drawn 1.5 times its size.
    let centre = [name[0] - 20. * scale, name[1] - 12. * scale];
    let edge = 24. * scale;
    c.blit_rotated(
        texture,
        Rect { x: badge.frame[0] as f32 * 16., y: badge.frame[1] as f32 * 16., w: 16., h: 16. },
        Rect { x: centre[0] - edge * 0.5, y: centre[1] - edge * 0.5, w: edge, h: edge },
        [255, 255, 255, badge.alpha],
        false,
        badge.angle,
        centre,
    );
    if faction.bounty_level > 0 {
        let colour = if faction.bounty_level > 1 { [0, 255, 0, 255] } else { [255; 4] };
        let text = faction.bounty_score.to_string();
        let size = height / res.normal.line_height as f32;
        c.text(&res.normal, &text, centre[0], centre[1] - height, size, colour, false);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wearer(faction: Faction, char_flags: u32) -> Wearer {
        Wearer { net_id: 1, feet: [100., 200.], faction, char_flags, tea: false }
    }

    #[test]
    fn a_hit_picks_the_tint_and_washes_only_opaque_colours() {
        let hit = |hit| Faction { hit, ..Default::default() };
        assert_eq!(hit(0).tint(), None);
        assert_eq!([1, 2, 3].map(|h| hit(h).tint().unwrap()), TINTS);
        assert_eq!(hit(4).tint(), Some(u32::MAX));
        // Alpha is byte 0 and red byte 1.
        assert_eq!(crate::avatar_render::color(TINTS[0]), [255, 50, 50, 255]);
        assert_eq!(crate::avatar_render::color(TINTS[1]), [50, 255, 50, 255]);
        assert_eq!(crate::avatar_render::color(TINTS[2]), [50, 50, 255, 255]);
        assert_eq!(hit(1).wash(0x1234_56e1), TINTS[0]);
        assert_eq!(hit(1).wash(0x1234_56e0), 0x1234_56e0);
        assert_eq!(hit(0).wash(0x1234_56ff), 0x1234_56ff);
    }

    #[test]
    fn a_splash_throws_ten_drops_that_slow_fade_and_end_after_a_second() {
        let mut b = BalloonWarz { rand: crate::emotes::Rand::seeded(7), ..Default::default() };
        assert_eq!(b.splash(3, [50., 60.], 0., true), Some("audio/squish.wav"));
        assert_eq!(b.particles.len(), 10);
        for p in &b.particles {
            let away = (p.at[0] - 50.).hypot(p.at[1] - 60.);
            let speed = p.velocity[0][0].hypot(p.velocity[0][1]);
            assert!((7.99..16.01).contains(&away), "{away}");
            assert!((24.99..50.01).contains(&speed), "{speed}");
            assert_eq!((p.cell, p.tint, p.scale), ([15, 11], [0., 0., 1.], [1., 0.25]));
        }
        let before = b.particles[0].clone();
        b.advance(0.5, &[]);
        let after = &b.particles[0];
        // Velocity plus gravity times age, for this frame.
        assert!((after.at[1] - before.at[1] - (before.velocity[0][1] + 15.) * 0.5).abs() < 1e-3);
        b.advance(0.5, &[]);
        assert!(b.particles.is_empty());
    }

    #[test]
    fn only_the_first_splash_sounds_and_other_kinds_do_nothing() {
        let mut b = BalloonWarz::default();
        assert_eq!(b.splash(1, [0.; 2], 90., false), None);
        assert_eq!(b.particles.len(), 10);
        for kind in [-1, 0, 6, 7, 0x71b] {
            assert_eq!(b.splash(kind, [0.; 2], 0., true), None);
        }
        assert_eq!(b.splash(1, [f32::NAN, 0.], 0., true), None);
        assert_eq!(b.particles.len(), 10);
        for _ in 0..100 {
            b.splash(5, [0.; 2], 0., false);
        }
        assert_eq!(b.particles.len(), LIMIT);
    }

    #[test]
    fn a_wet_avatar_drips_in_the_colour_of_the_balloon_until_it_dries() {
        let mut b = BalloonWarz::default();
        let wet = wearer(Faction { hit: 2, wet: 1, ..Default::default() }, 0);
        b.advance(0.05, &[wet]);
        assert_eq!(b.particles.len(), 1);
        let p = &b.particles[0];
        assert_eq!((p.cell, p.tint, p.duration), ([10, 9], [0., 1., 0.], 0.4));
        assert!((p.at[0] - 100.).abs() <= 8. && (p.at[1] - 184.).abs() <= 8.);
        b.advance(0.06, &[wet]);
        assert_eq!(b.particles.len(), 1);
        b.advance(0.06, &[wet]);
        assert_eq!(b.particles.len(), 2);
        b.advance(0.06, &[wearer(Faction::default(), 0)]);
        assert_eq!(b.particles.len(), 2);
        assert!(b.drips.is_empty());
        // Being wet without a known faction drips without a colour.
        b.advance(0.05, &[wearer(Faction { wet: 1, ..Default::default() }, 0)]);
        assert_eq!(b.particles.last().unwrap().tint, [1.; 3]);
    }

    #[test]
    fn char_flags_bring_the_shield_and_the_other_drops() {
        let mut b = BalloonWarz::default();
        b.advance(0.05, &[wearer(Faction::default(), SHIELDED | SOAKED)]);
        assert_eq!(b.shields, [[100., 180.]]);
        assert_eq!((b.particles[0].sheet, b.particles[0].cell), (SHEET, [7, 2]));
        let mut tea = wearer(Faction::default(), SOAKED);
        tea.tea = true;
        b.advance(0.11, &[tea]);
        assert!(b.shields.is_empty());
        let last = b.particles.last().unwrap();
        assert_eq!((last.sheet, last.cell), (TEA_SHEET, [5, 14]));
        // An avatar that left takes its emitters along.
        b.advance(0.01, &[]);
        assert!(b.drips.is_empty());
    }

    #[test]
    fn the_badge_shows_the_faction_and_moves_at_the_second_bounty_level() {
        let mut f = Faction::default();
        assert_eq!(badge(&f, Duration::ZERO), None);
        f.side = 3;
        assert_eq!(badge(&f, Duration::ZERO), Some(Badge { frame: [2, 0], alpha: 255, angle: 0. }));
        f.bounty_level = 1;
        assert_eq!(badge(&f, Duration::ZERO).unwrap().frame, [2, 1]);
        f.bounty_level = 2;
        let moving = badge(&f, Duration::from_millis(250)).unwrap();
        // A quarter of the 1 s alpha pulse and a twelfth of the 3 s swing.
        assert!((248..=250).contains(&moving.alpha), "{}", moving.alpha);
        assert!((moving.angle - 10.).abs() < 0.01, "{}", moving.angle);
    }

    /// Hit, wet and shielded avatars with their badges, a splash and card battle health bars,
    /// drawn with the installed game's art (read only): `target/balloon-warz.png`.
    #[test]
    #[ignore = "writes a picture from the installed game's art"]
    fn picture_of_a_balloon_war() {
        let root = std::path::PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap()).join("Growtopia");
        let bytes = std::fs::read(root.join("cache/items.dat")).unwrap();
        let db = crate::items::ItemDatabase::parse_offline(&bytes).unwrap();
        let res = Resources::load(&root).unwrap();
        let (mut world, _, player) = crate::avatar::tests::scene();
        (world.width, world.height) = (20, 12);
        let mut empty = world.tiles[0].clone();
        empty.foreground = 0;
        world.tiles = vec![empty; 240];
        for tile in &mut world.tiles[160..180] {
            tile.foreground = 2;
        }
        let mut players = crate::avatar::Players::default();
        players.zoom = 2.;
        players.local_id = Some(1);
        let clothes: [u16; 9] = std::array::from_fn(|slot| {
            let worn = |i: &&crate::items::ItemInfo| i.action == 20 && usize::from(i.clothing_type) == slot;
            if slot == 4 { 0 } else { db.records.iter().find(worn).map_or(0, |i| i.id as u16) }
        });
        for i in 0..5 {
            let mut p = player.clone();
            (p.net_id, p.local) = (i + 1, i == 0);
            p.position = [40. + 96. * i as f32, 226.];
            if i > 0 {
                p.clothing = clothes;
            }
            let hit = if i < 4 { i } else { 0 };
            p.extra.balloon =
                Faction { side: i % 4, hit, wet: hit, bounty_level: i - 1, bounty_score: 20 * i, war: true };
            if i == 4 {
                p.state[0] |= SHIELDED;
            }
            players.actors.insert(i + 1, p);
        }
        let wearers: Vec<_> = players.actors.values().map(|p| Wearer::new(p, false)).collect();
        for _ in 0..20 {
            players.balloon_warz.advance(1. / 60., &wearers);
        }
        players.balloon_warz.splash(3, [544., 160.], 0., true);
        players.balloon_warz.advance(0.2, &wearers);
        let mut data = Vec::new();
        for (net_id, life) in [(1i32, 60i32), (2, 100)] {
            data.extend(0u16.to_le_bytes());
            data.extend(net_id.to_le_bytes());
            data.extend([0; 2]);
            data.extend(life.to_le_bytes());
            data.extend(100i32.to_le_bytes());
        }
        let start = crate::card_battle::Event { battle: 1, ..Default::default() };
        players.card_battles.event(start, &data, &players.actors, Some(1)).unwrap();
        let mut renderer = crate::world_view::WorldRenderer::default();
        renderer.load(&world, &db, &root, &root.join("cache")).unwrap();
        for id in clothes {
            renderer.load_item(id, &db, &root, &root.join("cache")).unwrap();
        }
        let mut hud = crate::world_hud::Hud::default();
        hud.inventory_y = 900.;
        hud.console_open = false;
        let mut c = Canvas::new(1280, 768);
        renderer.draw_with_hud(&mut c, &res, &world, &db, &players, &Default::default(), &hud, &[]);
        c.write_png(std::path::Path::new("target/balloon-warz.png")).unwrap();
    }
}
