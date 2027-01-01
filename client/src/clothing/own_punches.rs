// SPDX-License-Identifier: MIT
//! The start of a punch with an item that has a class of its own (types 237 and 241 to 248):
//! `OnPunchStart` of the class. What the punch leaves on the tile is in `clothing::item_hits`.
//!
//! The kinds of Altair (`140344a10`) and the shapes of the vtables were read in 5.63. The
//! offsets, the callbacks and the other items are 5.43 only, unverified in 5.63: the shared
//! `TransformItemsPunchImpl::RenderProjectileParticle` 14072ef90, and the class named at each
//! item. `CalculateEdgeCasesOffset`, which moves a few items on a seat or with a mermaid's tail,
//! is not recovered; it is 0 for a standing avatar. Nothing here was compared with the running
//! game.
use super::mask_punches::{NEUROVISION, NEUROVISION_DARK};
use crate::{
    avatar::Player,
    emotes::Rand,
    particle_v2::{Curve, Emit, Field, ParticleSettings, Recipe, settings::PREMULTIPLIED},
    punch_effects::{Body, bearing, step},
};
use std::sync::Arc;

const HAND: usize = 5;
pub(super) const P10: &str = "game/particles10.rttex";
pub(super) const P11: &str = "game/particles11.rttex";

const LOCKSLEY: u16 = 11994;
const CANDY_BOW: u16 = 12870;
const ROCKET_LANCE: u16 = 14220;
const ROCKET_LANCE_ROYAL: u16 = 14222;
const FOOD: u16 = 12850;
/// The meals of the Food Replicator take turns; the original takes the one of its screen's clock.
pub(super) fn dish(count: i32) -> i32 {
    4 + count.rem_euclid(4)
}

/// The types of the Mystic Tonfa and its kin. Their fist stretches, but the class still sends its
/// own (5.43 `MysticTonfaRenderObject::OnPunchStart` 1407f25f0).
pub fn tonfa(kind: u8) -> bool {
    matches!(kind, 207 | 212..=215)
}

/// The slot whose class a punch type belongs to (`m_avroPunchType`).
pub fn slot(kind: u8) -> Option<usize> {
    match kind {
        237 => Some(HAND),
        241..=245 => Some(usize::from(kind - 241)),
        246..=248 => Some(usize::from(kind - 240)),
        kind if tonfa(kind) => Some(HAND),
        _ => None,
    }
}

/// Artifacts, worn in the tenth place, whose class compares the player's type with the back's
/// (docs/evidence/5.63-punch-types; 14028 by its pose).
const ARTIFACTS: [u16; 4] = [12432, 12434, 13268, 14028];

/// The worn item that punches with type `kind`, or 0. With such an artifact and a back item of the
/// same type both classes answer in the game; here it is the artifact alone.
pub fn puncher(player: &Player, kind: u8) -> u16 {
    if kind == 246 && ARTIFACTS.contains(&player.custom.other) {
        return player.custom.other;
    }
    let item = slot(kind).map_or(0, |slot| player.looks()[slot]);
    if tonfa(kind) && !crate::clothing::hand_shots::TONFAS.contains(&item) { 0 } else { item }
}

/// The endless ones of these classes, which their `OnPunchStop` switches off again.
pub(super) fn lasting(player: &Player, item: u16, target: [f32; 2]) -> Vec<(u32, Arc<Recipe>, Emit)> {
    let (body, [sx, sy]) = (Body::of(player), crate::clothing::area_items::scale(player));
    match item {
        // Sgt. Stuffins' Wings, 5.63 1400a7e70: sparkles and what flies at the target.
        12842 => {
            let mut sparkles = Recipe::new(0x5ae);
            sparkles.emitter = Box::new(|vars, _| vars.particles_per_emission = 4);
            let at = |up: f32| [body.middle, body.bottom - up * sy];
            vec![
                (8, Arc::new(sparkles), Emit::new(0x5ae, at(4.))),
                (9, Arc::new(Recipe::new(0x5af)), Emit { target, ..Emit::new(0x5af, at(12.)) }),
            ]
        }
        // The shine at the PearlBracelet, 1407f3920.
        12184 => {
            let [x, y] = body.hand(player.pose.angles[1], 6., 4.);
            let at = [x + body.dir * 3.5 * sy, y - 3.];
            vec![(8, Arc::new(Recipe::new(0x4f1)), Emit::new(0x4f1, at))]
        }
        // And at the WizardWand, 1406b9680.
        12412 => {
            let [x, y] = body.hand(player.pose.angles[0], 6., 4.);
            let at = [x + body.dir * (16. * sx + 18. * sy), y - 4. * sx];
            vec![(8, Arc::new(Recipe::new(0x55c)), Emit { target, angle: body.dir, ..Emit::new(0x55c, at) })]
        }
        _ => Vec::new(),
    }
}

/// `TransformItemsRenderObject`: something thrown from beside the avatar's middle, up to six
/// pixels off the line to the target.
struct Thrown {
    items: &'static [u16],
    kind: u32,
    /// The bit of `charFlagsMay2019` of the transformed avatar, and from where that one throws.
    flag: u32,
    formed: [f32; 2],
    plain: [f32; 2],
}
const fn thrown(items: &'static [u16], kind: u32, flag: u32, formed: [f32; 2]) -> Thrown {
    Thrown { items, kind, flag, formed, plain: [0.; 2] }
}
#[rustfmt::skip]
const THROWN: &[Thrown] = &[
    thrown(&[11554], 0x441, 1 << 20, [16., 0.]),
    thrown(&[11556], 0x445, 1 << 20, [16., 0.]),
    thrown(&[11560], 0x44c, 1 << 20, [16., 0.]),
    thrown(&[12016], 0x4c7, 1 << 21, [8., -8.]),
    Thrown { plain: [-16., 0.], ..thrown(&[12018], 0x4d1, 1 << 21, [16., -8.]) },
    thrown(&[12646], 0x56b, 1 << 23, [16., 0.]),
    thrown(&[12648], 0x57a, 1 << 23, [16., 0.]),
    thrown(&[12872, 12874], 0x5c6, 1 << 26, [-16., -8.]),
    thrown(&[13196], 0x615, 1 << 20, [16., -8.]),
    thrown(&[13220], 0x61b, 1 << 20, [16., -16.]),
    thrown(&[13892], 0x6ae, 1 << 23, [16., 0.]),
    thrown(&[13894], 0x6b4, 1 << 23, [16., 0.]),
    thrown(&[13896], 0x6a9, 1 << 23, [16., 0.]),
];

/// `MuzzleParticleCallback` and `ProjectileParticleCallback` of the Shadow Soul, 5.43.
fn soul_shot(kind: u32) -> Arc<Recipe> {
    let mut recipe = Recipe::new(kind);
    if kind == 0x6ea {
        recipe.emitter = Box::new(|vars, _| {
            (vars.life_time, vars.emission_interval, vars.inf_particles) = (0.25, 0.25, true);
            (vars.particles_to_emit, vars.check_particle_num_to_emit) = (1, true);
        });
    }
    recipe.particle = Box::new(move |p, birth, _| {
        p.life_time = 0.25;
        if kind == 0x6ea {
            p.vel_relative_to_emitter = true;
            (p.interpolate_scale, p.interpolate_alpha) = (true, true);
            (p.final_scale, p.initial_alpha, p.final_alpha) = (p.initial_scale.map(|v| v * 1.5), 1., 0.);
            crate::clothing::emitter_callbacks::one(p, P11, 32., [0, 10]);
        } else {
            p.initial_velocity = [0, 1].map(|i| (p.target_pos[i] - birth.emitter[i]) * 4.);
            p.rotate_with_velocity = true;
            crate::clothing::emitter_callbacks::one(p, P11, 32., [4, 9]);
        }
    });
    Arc::new(recipe)
}

/// Astral Crest 140353a40 and 14033f980: nothing but a trail, which swings out to one side, goes
/// straight and swings out to the other in turn, and ends half a block past the target.
fn star(from: [f32; 2], target: [f32; 2], turn: i32, royal: bool) -> Arc<Recipe> {
    let way = [target[0] - from[0], target[1] - from[1]];
    let length = way[0].hypot(way[1]);
    let side = if way[0] < 0. { -1. } else { 1. };
    let aim = way[1].atan2(way[0]) + (turn as f32 - 1.) * std::f32::consts::FRAC_PI_3 * side;
    let half = [aim.cos(), aim.sin()].map(|v| v * length * 0.5);
    let first = half.map(|v| v / 0.175);
    let last: [f32; 2] = [0, 1].map(|i| (way[i] + way[i] / length.max(0.001) * 16. - half[i]) / 0.2625);
    let angle = last[1].abs().atan2(last[0]).to_degrees();
    let angle = if last[1] <= 0. { 180. - angle } else { angle };
    let cell = [if royal { 7 } else { 6 }, 13];
    let trail = Recipe {
        emitter: Box::new(|vars, _| {
            (vars.particles_per_emission, vars.life_time, vars.inf_particles) = (2, 0.35, true);
        }),
        particle: Box::new(move |p, _, _| {
            (p.life_time, p.initial_scale, p.initial_alpha) = (0.35, [0.5, 1.5], 0.6);
            (p.initial_angle, p.blending_mode) = (angle, 1);
            picture(p, P11, &[cell]);
        }),
        ..Recipe::new(0x6fe)
    };
    Arc::new(Recipe {
        particle: Box::new(move |p, _, _| {
            (p.life_time, p.initial_scale, p.initial_velocity) = (0.35, [0.; 2], first);
            (p.rotate_with_velocity, p.blending_mode) = (true, 1);
            let keys = [(0., first), (1., last)].map(|(at, [x, y])| (at, [x, y, 0., 0.]));
            p.curves.push(Curve { field: Field::Velocity, keys: keys.to_vec() });
            picture(p, P11, &[cell]);
        }),
        secondary: Some(Arc::new(trail)),
        ..Recipe::new(0x6fd)
    })
}

/// What a punch sends out, in order. A recipe is there when the class shapes the particles.
#[derive(Debug, Default)]
pub struct Sent(pub Vec<(Option<Arc<Recipe>>, Emit)>);
impl Sent {
    fn plain(&mut self, emit: Emit) {
        self.0.push((None, emit));
    }
}

/// Classes that keep the emitter of their shot and toggle it on, and whose emitter runs for a
/// quarter of a second or longer.
const TOGGLED: [u16; 13] = [11460, 11622, 11786, 11882, 11884, 11994, 12350, 12402, 12850, 12870, 13326, 13572, 14028];

/// `count` is `m_punchCount` with this punch.
pub fn begin(player: &mut Player, kind: u8, target: [f32; 2], count: i32, rand: &mut Rand) -> Sent {
    let item = puncher(player, kind);
    let mut out = sends(player, kind, target, count, rand);
    for (_, emit) in &mut out.0 {
        emit.waits = TOGGLED.contains(&item);
    }
    out
}
fn sends(player: &mut Player, kind: u8, target: [f32; 2], count: i32, rand: &mut Rand) -> Sent {
    let mut out = Sent::default();
    let Some(item) = Some(puncher(player, kind)).filter(|id| *id != 0) else { return out };
    let (body, [sx, sy]) = (Body::of(player), crate::clothing::area_items::scale(player));
    // Of the item's picture: 1 facing right, -1 facing left; and one of two frames in turn.
    let shown = |kind: u32, at: [f32; 2]| Emit {
        angle: body.dir,
        target,
        scale: sx,
        frames: Some([count % 2, 0]),
        ..Emit::new(kind, at)
    };
    if matches!(item, NEUROVISION | NEUROVISION_DARK) {
        out.plain(crate::clothing::mask_punches::drones_hit(player, item, target));
        return out;
    }
    let half = player.size[1] * 0.5;
    let middle = |[x, y]: [f32; 2]| body.at(x * sx, y * sy - half);
    if let Some(t) = THROWN.iter().find(|t| t.items.contains(&item)) {
        let from = middle(if player.body.may_2019 & t.flag != 0 { t.formed } else { t.plain });
        let at = beside(from, target, 6., [sx, sy], rand);
        let mut emit = shown(t.kind, at);
        match item {
            12872 | 12874 => emit.variant = item.into(),
            13892 => {
                out.0.push((Some(recipe(t.kind, Some(0.25), dagger)), emit));
                return out;
            }
            _ => {}
        }
        out.plain(emit);
        return out;
    }
    if crate::clothing::weapons::start(player, item, target, count, rand, &mut out)
        || crate::clothing::shots::start(player, item, target, count, rand, &mut out)
        || crate::clothing::drawn_shots::start(player, item, target, count, rand, &mut out)
        || crate::clothing::hand_shots::start(player, item, target, count, &mut out)
    {
        return out;
    }
    match item {
        // Shadow Soul, 5.43 `GetFireSpot`: beyond the hand, farther for the changed one.
        14028 => {
            let changed = crate::clothing::guests::soul_changed(player);
            let [x, y] = if changed { [56., -6. * body.dir] } else { [40., 0.] };
            let line = bearing(body.on_seat(player).hand(player.pose.angles[1], 0., 0.), target);
            let (sin, cos) = line.to_radians().sin_cos();
            let centre = middle([0., body.lift]);
            let from = [centre[0] + x * cos - y * sin, centre[1] + x * sin + y * cos];
            for (kind, angle) in [(0x6ea, line), (0x6eb, 0.)] {
                out.0.push((Some(soul_shot(kind)), Emit { target, angle, scale: sx, ..Emit::new(kind, from) }));
            }
        }
        14146 | 14148 => {
            let m = crate::clothing::effects::Motion::of(player);
            if !m.hidden && !m.ghost {
                let at = body.at(0., (body.lift - 15.) * sy - 32.);
                out.0.push((Some(star(at, target, (count - 1).rem_euclid(3), item == 14148)), Emit { target, ..Emit::new(0x6fd, at) }));
            }
        }
        // Snowglobe Staff, 5.43 `SnowglobeStaffRenderObject`: four shells of snow.
        14092 => {
            let at = body.at(24. * sx, body.lift - 34. * sx);
            let snow = Recipe {
                emitter: Box::new(|vars, _| (vars.particles_to_emit, vars.life_time) = (4, 0.3)),
                particle: Box::new(move |p, _, rand| {
                    let to = [target[0], target[1] + rand.float(-20., 20.)];
                    fly(p, to, 0.3);
                    p.rotate_with_velocity = true;
                    (p.initial_scale, p.final_scale, p.interpolate_scale) = ([0.5; 2], [1.2; 2], true);
                    crate::clothing::emitter_callbacks::alpha(p, &[(0., 1.), (0.75, 1.), (1., 0.)]);
                    p.flip_x = target[0] < at[0];
                    picture(p, P11, &[[rand.int(4, 6), 13]]);
                }),
                ..Recipe::new(0x6f9)
            };
            let angle = bearing(at, target);
            out.0.push((Some(Arc::new(snow)), Emit { target, angle, ..Emit::new(0x6f9, at) }));
        }
        // Pet Mech Robot and its stealthy brother, 5.43 `SpawnMissile`.
        14240 | 14960 => {
            let cell = if item == 14240 { [27, 14] } else { [16, 26] };
            let missile = Recipe {
                particle: Box::new(move |p, _, _| {
                    fly(p, target, 0.35);
                    p.rotate_with_velocity = true;
                    crate::clothing::emitter_callbacks::alpha(p, &[(0., 0.), (0.2, 1.), (0.8, 1.), (1., 0.)]);
                    picture(p, P11, &[cell]);
                }),
                ..Recipe::new(0x70e)
            };
            let at = player.pet.muzzle(body.dir);
            out.0.push((Some(Arc::new(missile)), Emit { target, variant: item.into(), ..Emit::new(0x70e, at) }));
        }
        // Aurorasaurus, 5.43 `UpdateHitFXParticle`: a flash where it bites.
        13824 | 13826 => {
            let m = crate::clothing::effects::Motion::of(player);
            if !m.hidden && !m.ghost && !player.extra.seat.sitting && !crate::body_effects::fighter(player) {
                let row = if item == 13826 { 2 } else { 1 };
                let flash = Recipe {
                    emitter: Box::new(|vars, _| {
                        (vars.life_time, vars.emission_interval) = (0.2, 0.2);
                        (vars.particles_per_emission, vars.particles_to_emit) = (1, 1);
                    }),
                    particle: Box::new(move |p, _, rand| {
                        (p.life_time, p.anim_frame_interval, p.blending_mode) = (0.2, 0.05, PREMULTIPLIED);
                        p.initial_angle = rand.float(0., 360.);
                        picture(p, P11, &[8, 9, 10, 11].map(|x| [x, row]));
                    }),
                    ..Recipe::new(0x6a5)
                };
                let offset = [rand.float(-6., 6.), rand.float(-8., 8.)];
                out.0.push((Some(Arc::new(flash)), Emit { offset, delay: 0.2, ..Emit::new(0x6a5, target) }));
            }
        }
        // Draconic Soul Cannon 140055410: a fireball and sparks ahead, smoke behind.
        11622 => {
            let angle = f32::from(u8::from(player.facing_left));
            for (kind, x) in [(0x460, 24.), (0x45f, 24.), (0x45e, -12.)] {
                out.plain(Emit { target, angle, ..Emit::new(kind, body.at(x * sx, (body.lift - 20.) * sy)) });
            }
        }
        // Bayek 1409ca520: only the transformed avatar.
        12650 if player.body.may_2019 & 1 << 23 != 0 => {
            for kind in [0x572, 0x573] {
                out.plain(Emit { target, scale: sx, ..Emit::new(kind, middle([12., 0.])) });
            }
        }
        // SamFisher 14078a390.
        11558 => out.plain(shown(0x452, middle([22., -6.]))),
        // PersonalStormCloud, 5.63 140119890: lightning from the cloud.
        12350 => {
            let Some(at) = player.pet.clouds(body.at(0., 0.), body.dir).next() else { return out };
            let mut recipe = Recipe::new(0x52d);
            recipe.emitter = Box::new(|vars, _| {
                (vars.inf_particles, vars.particles_per_emission) = (true, 1);
                (vars.life_time, vars.emission_interval) = (0.35, 0.35);
            });
            let at = [at[0] + 12. * body.dir * sx, at[1] - 13. * sy];
            out.0.push((Some(Arc::new(recipe)), Emit { target, ..Emit::new(0x52d, at) }));
        }
        // Bullfrog, 5.63 1403550c0: its tongue.
        14292 => {
            let at = [player.pet.pos[0] + body.dir, player.pet.pos[1] - 14.];
            out.0.push((Some(recipe(0x716, Some(0.25), tongue)), Emit { target, ..Emit::new(0x716, at) }));
        }
        // StreetDog 140713230.
        12866 => {
            let from = middle(if player.body.may_2019 & 1 << 18 != 0 { [12., 0.] } else { [0.; 2] });
            // The line is taken from the middle of the avatar.
            let (sin, cos) = bearing(middle([0.; 2]), target).to_radians().sin_cos();
            let aside = rand.float(-6., 6.);
            out.plain(shown(0x5a2, [from[0] - sin * aside * sx, from[1] + cos * aside * sy]));
        }
        14050 | 16308 => out.0.extend(crate::clothing::baton::start(player, target, [sx, sy])),
        crate::clothing::soulbinder::ITEM => crate::clothing::soulbinder::start(player),
        // Cape of Dunes, 5.63 140355630.
        12834 | 12836 => {
            let variant = i32::from(item == 12836);
            out.plain(Emit { variant, ..Emit::new(0x5b9, [body.middle, body.bottom - 20. * sy]) });
        }
        // Scepter of Shadows, 5.63 1400a4cc0.
        12862 => {
            let [x, y] = body.on_seat(player).hand(player.pose.angles[1], 0., 0.);
            let spot = [x + 4. * body.dir * sy, y - 25. * sx];
            let angle = bearing(spot, target);
            let at = [spot[0], spot[1] + rand.float(-4., 4.)];
            out.plain(Emit { target, angle, scale: sx, frames: Some([30, 4]), ..Emit::new(0x59b, at) });
        }
        // Growtronic Food Replicator, 5.63 1402ea2a0: the meal its screen shows flies from the pet.
        FOOD => {
            let variant = dish(count);
            out.plain(Emit { target, variant, ..Emit::new(0x5ab, player.pet.pos) });
        }
        // RidingRabbid 14078ac90.
        11594 => {
            let from = body.at(4. * sx, (-half - 22.) * sy);
            out.plain(shown(0x44a, beside(from, target, 8., [sx, sy], rand)));
        }
        // MalletOfSucellus 1407f0c90.
        11716 => {
            let (x, y) = (rand.float(-3., 3.), rand.float(-6., 6.) - 16.);
            out.plain(Emit { target, ..Emit::new(0x47c, [body.middle + x * sx, body.bottom + y * sy]) });
        }
        // PoppinPopsiclePickaxe 14078a110.
        12176 => {
            let (x, y) = (rand.float(-3., 3.), rand.float(-6., 6.) - 16.);
            out.plain(Emit { target, angle: body.dir, ..Emit::new(0x4e4, [body.middle + x * sx, body.bottom + y * sy]) });
        }
        // PhoenixSickles 1407899f0: the sickle and its trail of flames.
        13572 => {
            let from = [body.middle, body.bottom - 16. * sy];
            let at = step(from, bearing(from, target), 16. * sx);
            out.0.push((Some(sickle(target, body.dir)), Emit { target, angle: body.dir, ..Emit::new(0x67e, at) }));
        }
        // FreezingFists 140879640.
        12880 => {
            let (x, ahead) = (rand.float(-3., 3.), rand.float(-6., 18.));
            let at = [body.middle + (x + ahead * body.dir) * sx, body.bottom - 16. * sy];
            out.plain(Emit { target, angle: body.dir, ..Emit::new(0x5ce, at) });
        }
        // SerpentShoulders 1407139d0: the two snakes in turn, the right one first.
        11876 => {
            let side = if count % 2 == 0 { -16. } else { 16. };
            let emit = Emit::new(0x4b8, [body.middle, body.bottom]);
            out.plain(Emit { target, offset: [side * sx, -32. * sy], ..emit });
        }
        // PineappleOfLocksley 140789e10 and CandyCaneBow: both arms draw the bow.
        LOCKSLEY | CANDY_BOW => {
            let from = body.hand(player.pose.angles[1], 16., 0.);
            let arm = ((bearing(from, target) - 90.) * body.dir).rem_euclid(360.);
            player.pose.angles = [arm; 2];
            let kind = if item == LOCKSLEY { 0x4da } else { 0x5bc };
            out.plain(Emit { target, angle: body.dir, ..Emit::new(kind, body.hand(arm, 16., 0.)) });
        }
        // PearlBracelet 1407f3920.
        12184 => {
            let [x, y] = body.hand(player.pose.angles[1], 6., 4.);
            let at = [x + body.dir * 3.5 * sy, y - 3.];
            out.plain(Emit { target, angle: (count % 3) as f32, ..Emit::new(0x4f2, at) });
        }
        // WizardWand 1406b9680.
        12412 => {
            let [x, y] = body.hand(player.pose.angles[0], 6., 4.);
            let at = [x + body.dir * (16. * sx + 18. * sy), y - 4. * sx];
            out.plain(Emit { target, angle: (count % 3) as f32, ..Emit::new(0x55d, at) });
        }
        // SchoolBag 140713760: three things from the bag in turn.
        13688 => {
            let at = [body.middle, body.bottom + rand.float(-12., -7.) * sy];
            let emit = Emit { target, frames: Some([count % 3 + 27, 29]), ..Emit::new(0x69a, at) };
            out.0.push((Some(recipe(0x69a, Some(0.4), school)), emit));
        }
        // DefaultBussinSword 14095a570.
        13486 | 13488 | 13490 | 13492 | 13494 => {
            let from = [body.middle, body.bottom - 16.];
            let (sin, cos) = bearing(from, target).to_radians().sin_cos();
            let aside = rand.float(-12., 12.);
            let by = [-sin * aside, cos * aside];
            let variant = fruit_row(item);
            let emit = Emit {
                target: [target[0] + by[0], target[1] + by[1]],
                variant,
                ..Emit::new(0x66e, [from[0] + by[0], from[1] + by[1]])
            };
            out.0.push((Some(recipe(0x66e, Some(0.25), fruit)), emit));
        }
        // RocketLance 14078ae10.
        ROCKET_LANCE | ROCKET_LANCE_ROYAL => {
            let from = [body.middle, body.bottom - 16. * sy];
            let (sin, cos) = bearing(from, target).to_radians().sin_cos();
            let (reach, aside) = (sx.hypot(sy) * 8., rand.float(-8., 8.));
            let at = [from[0] + cos * reach + sin * aside, from[1] + sin * reach - cos * aside];
            out.0.push((Some(recipe(0x709, None, rocket)), Emit { target, variant: item.into(), ..Emit::new(0x709, at) }));
        }
        _ => {}
    }
    out
}

/// A point off the line from `from` to the target.
pub(super) fn beside(from: [f32; 2], target: [f32; 2], reach: f32, scale: [f32; 2], rand: &mut Rand) -> [f32; 2] {
    let (sin, cos) = bearing(from, target).to_radians().sin_cos();
    let aside = rand.float(-reach, reach);
    [from[0] - sin * aside * scale[0], from[1] + cos * aside * scale[1]]
}

/// What a class's particle callback needs of its emitter.
#[derive(Clone, Copy)]
pub(super) struct Shot {
    pub target: [f32; 2],
    pub frames: [i32; 2],
    pub variant: i32,
    pub left: bool,
    pub scale: f32,
}
pub(super) type Paint = fn(&mut ParticleSettings, Shot, &mut Rand);

/// One particle; with a time, the emitter lives and waits that long.
pub(super) fn recipe(kind: u32, single: Option<f32>, paint: Paint) -> Arc<Recipe> {
    paced(kind, single.map_or(Pace::Free, Pace::Once), paint)
}
/// How often an emitter sends out a particle.
#[derive(Clone, Copy)]
pub(super) enum Pace {
    /// One particle; the emitter lives this long.
    Once(f32),
    /// The emitter has no time of its own.
    Free,
    /// One after another with this interval, for as long as it is held.
    Every(f32),
}
pub(super) fn paced(kind: u32, pace: Pace, paint: Paint) -> Arc<Recipe> {
    // The particle closure does not see the emitter, so the emitter leaves its values here.
    let seen = Arc::new(std::sync::Mutex::new(Shot { target: [0.; 2], frames: [0; 2], variant: 0, left: false, scale: 1. }));
    let noted = seen.clone();
    Arc::new(Recipe {
        emitter: Box::new(move |vars, _| {
            vars.particles_per_emission = 1;
            match pace {
                Pace::Once(time) => {
                    vars.particles_to_emit = 1;
                    (vars.life_time, vars.emission_interval) = (time, 0.25);
                }
                Pace::Free => vars.life_time = 0.,
                Pace::Every(time) => {
                    (vars.inf_particles, vars.inf_life_time) = (true, true);
                    vars.emission_interval = time;
                }
            }
            if let Ok(mut shot) = noted.lock() {
                *shot = Shot {
                    target: vars.particle_target,
                    frames: vars.particles_frames,
                    variant: vars.variant_id,
                    left: vars.player_facing_left,
                    scale: vars.scale_modifier[0],
                };
            }
        }),
        particle: Box::new(move |p, _, rand| {
            if let Ok(shot) = seen.lock().map(|s| *s) {
                paint(p, shot, rand);
            }
        }),
        ..Recipe::new(kind)
    })
}

/// Flies straight to the target and is there after `time`.
pub(super) fn fly(p: &mut ParticleSettings, target: [f32; 2], time: f32) {
    p.life_time = time;
    p.target_pos = target;
    p.initial_velocity = [(target[0] - p.world_pos[0]) / time, (target[1] - p.world_pos[1]) / time];
}
pub(super) fn picture(p: &mut ParticleSettings, sheet: &'static str, cells: &[[i32; 2]]) {
    (p.texture, p.anim_frames) = (Some(sheet.into()), cells.to_vec());
}
/// Bullfrog, 5.63 140383000.
fn tongue(p: &mut ParticleSettings, shot: Shot, _: &mut Rand) {
    fly(p, shot.target, 0.2);
    (p.initial_scale, p.rotate_with_velocity) = ([0.75; 2], true);
    picture(p, P11, &[[12, 4]]);
}
/// UpdatePunchProjectileParticle 1409f3180.
fn dagger(p: &mut ParticleSettings, shot: Shot, _: &mut Rand) {
    fly(p, shot.target, 0.4);
    p.rotate_with_velocity = true;
    picture(p, P11, &[[shot.frames[0] + 20, 0]]);
}
/// PhoenixSickles EmitProjectile 140777570 and EmitPunchTrail 140777a20.
fn sickle(target: [f32; 2], dir: f32) -> Arc<Recipe> {
    let trail = Recipe {
        emitter: Box::new(|vars, _| {
            (vars.life_time, vars.emission_interval) = (0.35, 0.035);
            (vars.particles_per_emission, vars.particles_to_emit) = (1, 10);
            vars.check_particle_num_to_emit = true;
        }),
        particle: Box::new(|p, _, rand| {
            p.life_time = 0.4;
            p.initial_velocity = [0., -80.];
            (p.initial_alpha, p.final_alpha, p.interpolate_alpha) = (1., 0., true);
            p.world_pos[0] += rand.float(-4., 4.);
            p.world_pos[1] += rand.float(-4., 4.) - 8.;
            p.blending_mode = PREMULTIPLIED;
            p.anim_frame_interval = 0.1;
            picture(p, P10, &[[20, 27], [21, 27], [22, 27], [23, 27]]);
        }),
        ..Recipe::new(0x680)
    };
    Arc::new(Recipe {
        emitter: Box::new(|vars, _| {
            (vars.particles_to_emit, vars.particles_per_emission) = (1, 1);
            (vars.life_time, vars.inf_particles, vars.check_particle_num_to_emit) = (0.25, true, true);
        }),
        particle: Box::new(move |p, _, rand| {
            fly(p, target, 0.4);
            p.initial_rotation_rate = rand.float(1600., 2000.) * dir;
            p.flip_y = p.initial_velocity[0] < 0.;
            let keys = [(0., 1.), (0.7, 1.), (1., 0.2)];
            p.curves.push(Curve { field: Field::Alpha, keys: keys.map(|(at, v)| (at, [v; 4])).to_vec() });
            picture(p, P10, &[[20, 24]]);
        }),
        secondary: Some(Arc::new(trail)),
        ..Recipe::new(0x67e)
    })
}
/// SchoolBag EmitProjectile 1406fe820.
fn school(p: &mut ParticleSettings, shot: Shot, rand: &mut Rand) {
    p.initial_scale = [rand.float(0.8, 1.2); 2];
    fly(p, shot.target, 0.4);
    p.initial_angle = rand.float(0., 360.);
    p.initial_rotation_rate = rand.float(-360., 360.);
    picture(p, P10, &[shot.frames]);
}
/// DefaultBussinSword EmitProjectile 140949150.
/// `m_variantOffset` of the Bussin' Swords: the row of each fruit.
pub(super) fn fruit_row(item: u16) -> i32 {
    match item {
        13488 => 1,
        13494 => 2,
        13492 => 3,
        13490 => 4,
        _ => 0,
    }
}
fn fruit(p: &mut ParticleSettings, shot: Shot, rand: &mut Rand) {
    fly(p, shot.target, 0.4);
    p.rotate_with_velocity = true;
    p.initial_scale = [rand.float(1.3, 1.7), rand.float(1.3, 1.7)];
    (p.anim_loop, p.anim_frame_interval) = (true, 0.2);
    let row = shot.variant + 22;
    picture(p, P10, &[[0, row], [1, row]]);
}
/// RocketLance ProjectileParticleCallback 14078ba50.
fn rocket(p: &mut ParticleSettings, shot: Shot, _: &mut Rand) {
    fly(p, shot.target, 0.25);
    (p.rotate_with_velocity, p.flip_y, p.initial_scale) = (true, shot.left, [1.5; 2]);
    (p.initial_alpha, p.final_alpha, p.interpolate_alpha) = (0., 1., true);
    (p.pingpong_alpha, p.pingpong_alpha_start, p.pingpong_alpha_end) = (true, 0.1, 1.);
    let row = if shot.variant == i32::from(ROCKET_LANCE_ROYAL) { 12 } else { 13 };
    // The original gives 100 seconds for each picture, so only the first one is seen.
    (p.anim_loop, p.anim_frame_interval) = (true, 100.);
    picture(p, P11, &[[20, row], [21, row], [22, row], [23, row]]);
}

/// The sound of such a punch: the file of the item, or one the class names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Voice {
    Item(u16),
    File(&'static str),
}
/// `None` when the class leaves the sound to the ordinary punch, or plays it by a clock that is
/// not recovered (the harp, the microphone, Disco Fever).
pub fn voice(kind: u8, worn: &[u16; 9]) -> Option<Voice> {
    let item = worn[slot(kind)?];
    match item {
        10952 | 10954 | 10956 | 10958 | 10960 => Some(Voice::Item(item)),
        11438 | LOCKSLEY | CANDY_BOW => Some(Voice::File("audio/arrow_thwip.wav")),
        12886 => Some(Voice::File("audio/slashquick.wav")),
        13498 => Some(Voice::File("audio/mlaunch.wav")),
        11704 | 11706 => Some(Voice::File("audio/buster.wav")),
        14292 => Some(Voice::File("audio/punch_miss.wav")),
        12404 => Some(Voice::File("audio/slash.wav")),
        11622 | 12402 => Some(Voice::File("audio/fireball.wav")),
        11506 | 11508 | 13326 => Some(Voice::File("audio/flame_go.wav")),
        11534 | 12416 => Some(Voice::File("audio/laser.wav")),
        13168 | 13402 => Some(Voice::File("audio/chorizobark.wav")),
        13060 => Some(Voice::File("audio/drumloop.wav")),
        11464 | 11630 | 11674 | 14046 | 11548 | 11552 | 11558 | 11720 | 12014 | 12016 | 12018 | 12020 | 12024 | 12230 | 12232 | 12240
        | 12242 | 12246 | 12248 | 12302 | 12350 | 12356 | 12374 | 13058 | 13962 | 12866 | 12868 | 12992 | 13114 | 13136 | 13366 | 13412 | 13414
        | 13638 | 13970 | 14082 | 14154 | 14158 => Some(Voice::Item(item)),
        _ => None,
    }
}

#[cfg(test)]
#[path = "own_punches_tests.rs"]
mod tests;
