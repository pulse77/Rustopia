// SPDX-License-Identifier: MIT
//! Balloon Warz as 5.63 draws it: the colour of an avatar hit by a war balloon, the water
//! that drips off it, the splash of a balloon (game update 36), the balloon shield, and the
//! faction badge beside a name.
//!
//! 5.63 routines: OnFactionDataChanged `14050d920`, CalcColors `1403fd0c0`, clothing particles
//! `1403a90f0`, char-flag particles `1403a85d0`, OnParticleEffectV2 `14055ba10`,
//! ParticleEmitter::Init `140862b80`, Update `1409cda40`, EmitParticle `140862070` and
//! SetInitParticleInfo_Part2 `1408c8110`, and the name label `140506950`.
use crate::avatar::Player;
use crate::particle_v2::{Emit, System};
use crate::render::{Canvas, Rect, Resources};
use std::collections::BTreeMap;
use std::time::Duration;

const ICONS: &str = "interface/flags/faction_icons.rttex";
/// Effect slots; those of items start at 16.
const HIT_SLOT: u32 = 1;
const SOAKED_SLOT: u32 = 2;
const SHIELD_SLOT: u32 = 3;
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

/// The emitters of a wet or shielded avatar: kinds 6 and 7 of the effects system, which also
/// has the splashes, kinds 1 to 5.
#[derive(Clone, Debug, Default)]
pub struct BalloonWarz {
    /// The colour each wet avatar drips in.
    tints: BTreeMap<i32, [f32; 3]>,
}
impl BalloonWarz {
    /// One frame: keeps the emitters of these avatars running.
    pub fn advance(&mut self, effects: &mut System, wearers: &[Wearer]) {
        self.tints.retain(|id, _| wearers.iter().any(|w| w.net_id == *id && w.faction.wet != 0));
        for w in wearers {
            let emit = |kind| Emit { net_id: w.net_id, ..Emit::new(kind, w.feet) };
            if w.char_flags & SHIELDED != 0 {
                effects.hold((w.net_id, SHIELD_SLOT), emit(7));
            }
            if w.faction.wet != 0 {
                let tint = self.tints.entry(w.net_id).or_insert([1.; 3]);
                if let hit @ 1..=3 = w.faction.hit {
                    *tint = std::array::from_fn(|i| f32::from(u8::from(i as i32 == hit - 1)));
                }
                effects.hold((w.net_id, HIT_SLOT), Emit { tint: *tint, ..emit(6) });
            }
            if w.char_flags & SOAKED != 0 {
                // The emitter's angle picks the picture.
                let angle = if w.tea { 200. } else { 720. };
                effects.hold((w.net_id, SOAKED_SLOT), Emit { angle, ..emit(6) });
            }
        }
    }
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
/// top left of the name, `height` the height of its text and `unit` a pixel of a 1024x768 window.
pub(crate) fn draw_badge(
    c: &mut Canvas,
    res: &Resources,
    faction: &Faction,
    name: [f32; 2],
    height: f32,
    unit: [f32; 2],
    now: Duration,
) {
    let (Some(badge), Some(texture)) = (badge(faction, now), res.textures.get(ICONS)) else { return };
    // 12 left and 20 up, then half a 16 px frame; drawn 1.5 times its size.
    let centre = [name[0] - 12. * unit[0] - 8., name[1] - 20. * unit[1] + 8.];
    let edge = 24.;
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
    fn a_wet_avatar_drips_in_the_colour_of_the_balloon_until_it_dries() {
        let (mut b, mut effects) = (BalloonWarz::default(), System::seeded(3));
        let mut frame = |w: &[Wearer], dt: f32| {
            b.advance(&mut effects, w);
            effects.advance(dt);
            (effects.particles().map(|p| (p.settings.initial_rgb, p.settings.life_time)).collect::<Vec<_>>(), b.tints.len())
        };
        let wet = wearer(Faction { hit: 2, wet: 1, ..Default::default() }, 0);
        assert_eq!(frame(&[wet], 0.05), (vec![([0., 1., 0.], 0.4)], 1));
        assert_eq!(frame(&[wet], 0.06).0.len(), 1);
        assert_eq!(frame(&[wet], 0.06).0.len(), 2);
        // The colour stays when only the wetness is left of the hit.
        let still = wearer(Faction { wet: 1, ..Default::default() }, 0);
        assert!(frame(&[still], 0.1).0.iter().all(|p| p.0 == [0., 1., 0.]));
        assert_eq!(frame(&[wearer(Faction::default(), 0)], 0.5), (vec![], 0));
        // Being wet without a known faction drips without a colour.
        assert_eq!(frame(&[still], 0.05).0, [([1.; 3], 0.4)]);
    }

    #[test]
    fn char_flags_bring_the_shield_and_the_other_drops() {
        let (mut b, mut effects) = (BalloonWarz::default(), System::seeded(3));
        let both = wearer(Faction::default(), SHIELDED | SOAKED);
        b.advance(&mut effects, &[both]);
        effects.advance(0.05);
        b.advance(&mut effects, &[both]);
        effects.advance(0.05);
        let cells = |e: &System| -> Vec<_> { e.particles().map(|p| p.settings.anim_frames[0]).collect() };
        assert_eq!(cells(&effects), [[0, 1], [7, 2]]);
        let shield = effects.particles().next().unwrap();
        assert_eq!((shield.at, shield.scale), ([100., 180.], [2.; 2]));
        let mut tea = wearer(Faction::default(), SOAKED);
        tea.tea = true;
        b.advance(&mut effects, &[tea]);
        effects.advance(0.11);
        // The shield goes with its emitter, and the new drop is tea.
        assert!(!cells(&effects).contains(&[0, 1]) && cells(&effects).contains(&[5, 14]));
        assert_eq!(
            effects.particles().find(|p| p.settings.anim_frames[0] == [5, 14]).unwrap().settings.texture.as_deref(),
            Some("game/particles5.rttex"),
        );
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
            players.balloon_warz.advance(&mut players.v2, &wearers);
            players.v2.advance(1. / 60.);
        }
        players.v2.add(Emit::new(3, [544., 160.]));
        for _ in 0..12 {
            players.balloon_warz.advance(&mut players.v2, &wearers);
            players.v2.advance(1. / 60.);
        }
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
        renderer.load_effects(&players.v2, &root, &root.join("cache"));
        let mut hud = crate::world_hud::Hud::default();
        hud.inventory_y = 900.;
        hud.console_open = false;
        let mut c = Canvas::new(1280, 768);
        renderer.draw_with_hud(&mut c, &res, &world, &db, &players, &Default::default(), &hud, &[]);
        c.write_png(std::path::Path::new("target/balloon-warz.png")).unwrap();
    }
}
