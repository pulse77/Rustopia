// SPDX-License-Identifier: MIT
//! Shoes that carry their wearer: horses, cars, boards, birds, comets and so on. Their picture is
//! two halves, one per foot, and each kind puts the halves, the rider and the trousers elsewhere.
//!
//! Read from 5.43 `AvatarRenderer::Render` 140a71f70, `RenderShoes` 140a8cc60 (5.63 `14041ccc0`),
//! `RenderPants` 140a8a3d0 (5.63 `14041a290`), `RenderHorsePants` 140a875b0 and `RenderBody`
//! 140a7d800, and compared with pictures of the running 5.63 client (docs/evidence/5.63-auras).
use crate::{
    avatar::Player,
    avatar_animation::AnimationState,
    clothing::{
        effects::{Figure, Motion, Sprite},
        look_changes::is_motorcycle,
    },
    items::{ItemDatabase, ItemInfo},
    avatar::swimming::floats,
    world::World,
};

const SHIRT: usize = 1;
const PANTS: usize = 2;
const SHOES: usize = 3;
/// Mermaid Tail, which has no legs.
const TAIL: u16 = 3464;
const GROWFORMER: u16 = 7384;
const RAPTOR_LEGS: u16 = 6294;

/// `GetCarItemTypes`.
pub fn is_car(id: u16) -> bool {
    matches!(id, 766 | 898 | 1272 | 1274 | 1582 | 1830 | 1950 | 1966 | 2216 | 2220 | 2230 | 2384 | 2394 | 3068
        | 3650..=3666 | 4152 | 4168 | 4262 | 4628 | 4714 | 4948 | 5022 | 5212 | 5422 | 6112 | 6376 | 6982 | 7296
        | 7298 | 7384 | 7950 | 8018 | 8952 | 8956 | 8958 | 9034 | 9426 | 9434 | 9442 | 9650 | 10504 | 10720 | 10990)
}
/// `GetHorseItemTypes`.
pub fn is_horse(id: u16) -> bool {
    matches!(id, 592 | 1012 | 1018 | 1176 | 1178 | 1320 | 1978 | 2214 | 2402 | 2868 | 2984 | 3118 | 3250
        | 4112..=4118 | 4662 | 4998 | 5012 | 5018 | 5210 | 6038 | 6040 | 6194 | 6196 | 6338 | 6966 | 7100 | 7146
        | 7348 | 7562 | 7640 | 7642 | 7906 | 7976 | 8054 | 8314 | 8356 | 8368 | 8608 | 9208 | 9360 | 9470 | 10066
        | 10236 | 10248 | 10504 | 11310)
}
/// `IsSkateboard`.
pub fn is_board(id: u16) -> bool {
    matches!(id, 1496 | 1740 | 1758 | 2574 | 3230 | 4990 | 6372 | 7918 | 8834 | 8948 | 9648 | 10390 | 10404 | 10878
        | 11140 | 11904)
}
/// `IsAComet`.
fn is_comet(id: u16) -> bool {
    matches!(id, 2048 | 2064 | 3788 | 9134)
}
/// `IsARidingBird`.
fn is_bird(id: u16) -> bool {
    matches!(id, 3442 | 3696 | 4184 | 4412 | 4414 | 4536 | 4946 | 4960 | 5208 | 5544 | 5554 | 5558 | 5562 | 5566
        | 5576 | 5582 | 6298 | 7118 | 7144 | 7518 | 7530 | 7756 | 7762 | 7994 | 8288 | 8290 | 8292 | 8294 | 8494
        | 8812 | 9056 | 9136 | 9138 | 9184 | 10668 | 10688 | 10890 | 11168)
}
fn is_lock(id: u16) -> bool {
    matches!(id, 8898 | 8900 | 8902 | 8904)
}
fn is_genie(id: u16) -> bool {
    matches!(id, 8288 | 8290 | 8292 | 8294)
}
/// The ones whose halves lie a whole cell apart and four pixels deeper.
fn is_fish(id: u16) -> bool {
    matches!(id, 4960 | 5208 | 5544 | 5558 | 5562 | 5576 | 5582 | 7118 | 7144 | 7762 | 7994 | 9056)
}
/// `IsAVehicle`.
/// `IsSurfingOrSkating`, 5.63 `1403bc580`, with the classes that say so themselves (+0x280, +0x290).
pub fn skates(player: &Player) -> bool {
    let id = player.looks()[SHOES];
    is_board(id)
        || crate::avatar::swimming::floats(id)
        || crate::avatar::swimming::floating_class(id)
        || matches!(id, 11468 | 11532 | 12050)
        || skateboards(id)
        || player.surfing()
}
/// Blingin' Board and Black Blingin' Board.
pub fn skateboards(id: u16) -> bool {
    matches!(id, 13334 | 14024)
}
/// Whether a skateboard is in the hand of its wearer, who jumps.
pub fn holds_board(player: &Player) -> bool {
    skateboards(player.looks()[SHOES])
        && player.pose.state == AnimationState::Air
        && player.pose.interaction.is_none()
        && !player.dead
}
/// `IsRiding`, 5.63 `1403bc4a0`, with the classes that are cars (+0x240).
pub fn rides(player: &Player) -> bool {
    let id = player.looks()[SHOES];
    is_vehicle(id) || matches!(id, 11306 | 11356 | 11700 | 12890 | 13684 | 14048) || skates(player)
}
/// How high Raptor Legs 6294 hold their wearer; the clawed feet stay on the ground
/// (`GetAvatarDataOffsetSpecified`, 5.63 `14010ab90`).
pub fn claw_lift(player: &Player) -> f32 {
    let still = player.looks()[PANTS] != 6294
        || player.extra.seat.sitting
        || ghost(player)
        || player.body.may_2019 & 1 << 7 != 0
        || crate::furniture::sleeping_on_bed(player)
        || crate::body_effects::fighter(player)
        || rides(player) && !skates(player)
        || matches!(player.looks()[SHOES], 3230 | 6996 | 7432 | 7908 | 9442 | 11456 | 14260);
    if still { 0. } else { -3. }
}
fn is_vehicle(id: u16) -> bool {
    is_car(id)
        || is_horse(id)
        || is_comet(id)
        || is_bird(id)
        || matches!(id, 760 | 1496 | 1740 | 2574 | 2974 | 3074 | 3230 | 6996 | 7654 | 9426 | 9648)
}

fn ghost(player: &Player) -> bool {
    player.state[0] & 1 << 16 != 0
}
fn pulse(ms: u64, period: u64) -> f32 {
    ((ms % period) as f32 / period as f32 * std::f32::consts::TAU).sin()
}

/// How far up the lower foot takes a rider, never below 0.
fn stride(player: &Player) -> f32 {
    let [a, b] = player.pose.bob;
    if matches!(player.looks()[SHOES], 9470 | 10248 | 10504) { 0. } else { a.min(b).min(0.) }
}
/// How far below its place the whole figure is drawn because of what it rides, and the distance
/// `RenderShoes` takes off a horse.
fn seat(player: &Player) -> (f32, f32) {
    let looks = player.looks();
    let mut low = stride(player);
    if ghost(player) || crate::clothing::transformations::form(player).is_some() {
        return (0., low);
    }
    let down = match looks[SHOES] {
        id if is_genie(id) => if looks[SHIRT] == 5088 { 0. } else { -5. },
        10492 if looks[PANTS] == TAIL => 4.,
        id if is_horse(id) => {
            low -= if matches!(id, 6338 | 7146 | 7976) { 3. } else { 0.5 };
            low
        }
        id if is_lock(id) => -2.,
        6376 => -3.,
        7950 => -low - 3.,
        7296 | 7298 | 7918 | 8952 => -low - 4.,
        8018 | 9034 => 1. - low,
        GROWFORMER if looks[PANTS] != TAIL => -low - 6.,
        760 => low - 2.,
        10668 => low,
        766 | 1274 | 1582 | 2384 | 2394 | 4262 => 1.,
        6982 => -4.,
        _ => 0.,
    };
    (down, low)
}
pub fn lift(player: &Player) -> f32 {
    seat(player).0 + aloft(player) + crate::clothing::surfing::lift(player)
}
/// Cars, comets, birds and locks: the rider holds on with both arms.
pub fn drives(id: u16) -> bool {
    is_car(id) || is_comet(id) || is_bird(id) || is_lock(id)
}
/// What is drawn three pixels up anyway, see `aloft`.
pub fn raised(id: u16) -> bool {
    matches!(id, 2216 | 6996) || is_comet(id) || is_bird(id) && id != 10688 || is_board(id)
}
/// What flies or glides is three pixels up (5.43 `GetClotingAvatarOffset` 140a2ac40), and two
/// classes of horses have a height of their own (`GetAvatarOffset`).
fn aloft(player: &Player) -> f32 {
    match player.looks()[SHOES] {
        _ if ghost(player) || player.body.may_2019 & 1 << 7 != 0 => 0.,
        // `hover` and the `lift` of their classes have all of it.
        1496 | 3230 | 6298 | 7762 | 9134 | 9648 | 10668 | 10688 | 10878 | 10890 | 11140 | 11904 => 0.,
        1740 | 6966 => -4.,
        7100 => -7.,
        id if matches!(id, 2216 | 6996) || is_comet(id) || is_bird(id) || is_board(id) => -3.,
        _ => 0.,
    }
}

/// One half of the shoes: what is added to the cell's column and how far it is from its place,
/// which already has the foot in it. x is ahead of the wearer.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Half {
    pub column: u32,
    pub at: [f32; 2],
}

/// Both halves of shoes `id`, the one drawn first at 0. `feet` are the feet's heights and `low`
/// is from `seat`. `effect_ms` is the item's own rate.
fn halves(player: &Player, id: u16, feet: [f32; 2], low: f32, effect_ms: u64, ms: u64) -> [Half; 2] {
    let m = Motion::of(player);
    let [first, second] = feet;
    let strides = u32::from(first < -0.5);
    let moving = m.velocity[0] != 0. && m.velocity[1] == 0.;
    let (mut column, mut y) = (0, [first, second]);
    if is_horse(id) {
        column = if matches!(id, 7640 | 7642) && m.punching && ms / 200 & 1 == 1 {
            2
        } else if id == 1012 {
            0
        } else {
            strides
        };
        let mut off = low - 0.5;
        off -= match id {
            9360 | 10066 | 11310 => 8.,
            6038 | 6040 | 8054 | 9208 => 4.,
            10504 => 1.,
            4998 | 6194 | 6196 | 7562 | 7640 | 7642 | 7906 | 8314 | 8356 | 8368 | 8608 | 9470 | 10248 => 5.,
            _ => 0.,
        };
        y = if matches!(id, 9470 | 10248 | 10504) { [-off; 2] } else { [first / 2. - off, second / 2. - off] };
    } else if id == 760 || is_car(id) && id != 2216 {
        column = if matches!(id, 1582 | 2384 | 2394 | 4714 | 10990) { 0 } else { strides };
        y = match id {
            766 | 1274 | 1582 | 2384 | 2394 | 4262 => [-1.; 2],
            8956 | 8958 => [3., 1.],
            8952 => [4., 0.],
            _ => [0.; 2],
        };
    } else if is_board(id) || floats(id) || matches!(id, 2216 | 3074) {
        column = match id {
            2216 => u32::from(pulse(ms, 300) > 0.),
            4990 => u32::from(player.pose.state == AnimationState::Air),
            _ => 0,
        };
        y = [match id {
            _ if floats(id) || id == 1740 => 3.,
            3230 | 7918 => 0.,
            2216 => 12.,
            2574 => 8.,
            4990 => 4.,
            _ => 2.,
        }; 2];
    } else if id == 2974 {
        (column, y) = (strides, [0.; 2]);
    } else if id == 7144 {
        y = [0.; 2];
    } else if is_comet(id) || is_bird(id) || is_lock(id) {
        column = match id {
            9056 => strides,
            7762 => (ms / 1000 & 1) as u32,
            _ => 0,
        };
        y = [3.; 2];
    } else if matches!(id, 8370 | 8512) {
        y = [first + 1., second + 1.];
    }
    if skateboards(id) {
        // `GenericSkateboardRenderObject::RenderFeet`: in a jump the board is in the hand.
        column = u32::from(holds_board(player));
        y = [if player.looks()[PANTS] == RAPTOR_LEGS { 9. } else { 6. }; 2];
    }
    if matches!(id, 7146 | 7976 | 9360 | 10066 | 11310) && m.punching {
        column += (ms / effect_ms.max(1) & 1) as u32 * 2;
    }
    // Ahead and down, for the half drawn first and then the other.
    let (front, back) = match id {
        _ if is_fish(id) => ([16., 4.], [-16., 4.]),
        GROWFORMER if player.looks()[PANTS] != TAIL => ([16., 6.], [-16., 6.]),
        7756 | 8494 => ([16., -2.], [-16., -2.]),
        8956 => ([16., -2.], [-16., 0.]),
        8958 => ([16., -2.], [-8., 0.]),
        9426 => ([16., 5.], [-16., 5.]),
        8948 => ([16., 0.], [-16., 0.]),
        7296 | 7298 => ([16., 4.], [-16., 4.]),
        8952 => ([16., 0.], [-16., 4.]),
        _ if is_genie(id) => ([-4., 5.], [-4., 5.]),
        6064 => ([8., 6.], [0., 0.]),
        6982 => ([32., 4.], [0., 4.]),
        9650 => ([if moving { 36. } else { 32. }, 0.], [if moving { 5. } else { 1. }, 0.]),
        6194 | 6196 | 6996 | 7146 | 7518 | 7530 | 7562 | 7640 | 7642 | 7906 | 7918 | 7976 | 8054 | 8314 | 8356 | 8368
        | 8608 | 9360 | 9442 | 9470 | 10066 | 10878 | 11310 | 11904 => ([16., 0.], [-16., 0.]),
        10248 | 10504 => ([16., 2.], [-16., 2.]),
        10720 => ([16., 4.], [-16., 4.]),
        10990 => ([16., 7.], [-16., 7.]),
        10404 => ([16., 8.], [-16., 8.]),
        _ => ([0.; 2], [0.; 2]),
    };
    [Half { column, at: [front[0], y[0] + front[1]] }, Half { column, at: [back[0], y[1] + back[1]] }]
}
/// The halves of the worn shoes.
pub fn shoes(player: &Player, effect_ms: u64, feet: [f32; 2], ms: u64) -> [Half; 2] {
    let id = player.looks()[SHOES];
    if ghost(player) {
        return halves(player, 0, feet, 0., effect_ms, ms);
    }
    halves(player, id, feet, seat(player).1, effect_ms, ms)
}

/// An animal in front of a chariot or plough, drawn before it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Steed {
    pub item: u16,
    /// The far one is darker.
    pub dark: bool,
    /// Where it stands, from the rider's feet.
    pub at: [f32; 2],
    pub halves: [Half; 2],
}
pub fn steeds(player: &Player, feet: [f32; 2], ms: u64) -> Vec<Steed> {
    let shoes = player.looks()[SHOES];
    let item = match shoes {
        4168 => 1178,
        4628 => 4412,
        4948 => 5012,
        5022 => 5018,
        5212 => 5210,
        _ => return Vec::new(),
    };
    if ghost(player) {
        return Vec::new();
    }
    let plough = matches!(shoes, 5022 | 5212);
    let drop = player.clothing_punches.harness;
    (if plough { 1 } else { 0 }..2u64)
        .map(|n| {
            let mut at = [24. + 8. * n as f32, drop];
            if plough {
                at[0] -= 12.;
            } else if shoes == 4628 {
                at[0] += 4. + 2. * pulse(ms + 750 * n, 1500);
                at[1] += 2. * pulse(ms + 500 * n, 1000) - 4.;
            }
            let feet = if n == 1 { [feet[1], feet[0]] } else { feet };
            let mut halves = halves(player, item, feet, 0., 200, ms);
            for half in &mut halves {
                half.at = [half.at[0] + at[0], half.at[1] + at[1]];
            }
            Steed { item, dark: n == 0, at, halves }
        })
        .collect()
}

/// A vehicle with animals in front (`DefaultVehicleRenderObject`, 5.43 140973490): the numbers
/// its 5.63 constructors at 14047c7e7..14047ca90 are called with.
struct Carriage {
    shoes: u16,
    animal: u16,
    count: usize,
    /// How far the pairs are apart.
    apart: f32,
    reins: u32,
    /// Where the reins are tied to an animal, and how far ahead the vehicle and the animals are.
    tied: [f32; 2],
    ahead: [f32; 2],
    down: f32,
    feet: bool,
}
const REINS: [f32; 2] = [3., -8.];
#[rustfmt::skip]
const CARRIAGES: [Carriage; 6] = [
    Carriage { shoes: 5422, animal: 2224, count: 6, apart: 24., reins: 0x400ab4ff, tied: [8., -14.], ahead: [0., 0.], down: 0., feet: false },
    Carriage { shoes: 7432, animal: 7430, count: 4, apart: 30., reins: 0x0e640aff, tied: REINS, ahead: [20., 0.], down: 0., feet: true },
    Carriage { shoes: 7654, animal: 7674, count: 2, apart: 25., reins: 0x223d89ff, tied: REINS, ahead: [0., 0.], down: 0., feet: true },
    Carriage { shoes: 7908, animal: 6194, count: 2, apart: 15., reins: 0x271c57ff, tied: REINS, ahead: [10., 9.], down: 9., feet: true },
    // Its two sea horses start with the one further ahead, and 5.43 `RenderReins` 14080a780 ties them in the other order.
    Carriage { shoes: CHARIOT, animal: 11010, count: 2, apart: 28., reins: 0xf0af00ff, tied: [0., -14.], ahead: [10., 5.], down: 3., feet: false },
    Carriage { shoes: 11456, animal: 10454, count: 4, apart: 30., reins: 0xfacd00ff, tied: REINS, ahead: [20., 0.], down: 0., feet: true },
];
/// Neptune's Chariot, 5.43 `NeptunesChariotRenderObject`.
const CHARIOT: u16 = 11012;
const REINDEER: &str = "game/petrain2.rttex";

fn carriage(player: &Player) -> Option<&'static Carriage> {
    // The chariot is let go on a climbing wall.
    let hangs = player.pose.emote() == Some(crate::emotes::Emote::WallHang);
    CARRIAGES.iter().find(|c| c.shoes == player.looks()[SHOES] && !ghost(player) && !(hangs && c.shoes == CHARIOT))
}
/// How far up the noble's carriage carries its wearer.
pub fn carriage_lift(player: &Player) -> f32 {
    let looks = player.looks();
    if looks[SHOES] == 7908 && looks[PANTS] != TAIL { -9. } else { 0. }
}
/// Jet Ski Chariot, 5.43 `JetSkiChariotRenderObject`: a jet ski pulls its wearer.
const TOWED_SKI: u16 = 10390;
const SKI_SHEET: &str = "game/particles6.rttex";
const ROPE_SHEET: &str = "game/particles4.rttex";

pub fn tows(player: &Player) -> bool {
    player.looks()[SHOES] == TOWED_SKI && !ghost(player)
}
/// Where the jet ski is from the sole, before a block lifts it.
fn ski_place(player: &Player) -> [f32; 2] {
    let m = Motion::of(player);
    let level = m.velocity[1] == 0. && m.on_ground;
    let drop = if level { 0. } else { player.clothing_punches.harness * 3. };
    [48., -16. + drop + if player.looks()[PANTS] == RAPTOR_LEGS { 3. } else { 0. }]
}
/// What `AvatarRenderData::Update` (5.43 140a3f3c0) keeps of whatever is pulled.
pub fn pull(player: &mut Player, world: &World, db: &ItemDatabase, dt: f32) {
    if !dt.is_finite() {
        return;
    }
    let goal = player.velocity[1] / 50. - 0.5;
    let harness = &mut player.clothing_punches.harness;
    *harness += (goal - *harness) * (1. - 0.9_f32.powf(dt * 60.));
    player.clothing_punches.ski = 0.;
    if !tows(player) || player.velocity[1] <= 0. {
        return;
    }
    // In a fall it stays on top of a block, and climbs up to three.
    let [x, y] = ski_place(player);
    let side = if player.facing_left { -1. } else { 1. };
    let sole = player.position[1] + player.size[1];
    let at = [player.position[0] + player.size[0] * 0.5 + side * x, sole + y];
    let mut foot = at[1] + 17.;
    for _ in 0..3 {
        let tile = [at[0], foot].map(|v| (v / 32.).floor() as i32);
        let Ok(index) = crate::interaction::index(world, tile) else { break };
        if !crate::darkness::blocks_light(world, db, index) {
            break;
        }
        foot = tile[1] as f32 * 32. + 16. - 17.;
    }
    player.clothing_punches.ski = foot - 17. - at[1];
}
/// The jet ski and its rope, over the shoes.
pub fn towed(player: &Player, fig: Figure) -> Option<[Sprite<'static>; 2]> {
    if !tows(player) {
        return None;
    }
    let side = if player.facing_left { -1. } else { 1. };
    let [x, y] = ski_place(player);
    let at = [fig.center + side * x, fig.bottom + y + player.clothing_punches.ski];
    let ski = Sprite { flipped: player.facing_left, ..Sprite::new(SKI_SHEET, [12, 5], at, 1, fig.tint) };
    let m = Motion::of(player);
    let mut angle = 3.;
    if m.velocity[1] != 0. || !m.on_ground {
        let drop = player.clothing_punches.harness * 3.;
        angle += drop.atan2(x).to_degrees();
    }
    // It turns about the end in the hand.
    let (sin, cos) = (side * angle).to_radians().sin_cos();
    let half = side * 32. * 1.4 * 0.5;
    let hand = [fig.center + side * 12., fig.bottom - 14. + if player.looks()[PANTS] == RAPTOR_LEGS { 3. } else { 0. }];
    let middle = [hand[0] + cos * half, hand[1] + sin * half];
    let rope = Sprite {
        flipped: player.facing_left,
        angle: side * angle,
        scale: [1.4, 0.125],
        ..Sprite::new(ROPE_SHEET, [11, 2], middle, 1, fig.tint)
    };
    Some([ski, rope])
}
/// The sheets of the animals in front of shoes `id`.
pub fn sheets(db: &ItemDatabase, id: u16) -> Vec<String> {
    if id == TOWED_SKI {
        return vec![SKI_SHEET.into(), ROPE_SHEET.into()];
    }
    let animals: &[u16] = match id {
        4168 => &[1178],
        4628 => &[4412],
        4948 => &[5012],
        5022 => &[5018],
        5212 => &[5210],
        _ => match CARRIAGES.iter().find(|c| c.shoes == id) {
            // The coachman's boots as well.
            Some(c) if id == 7908 => return [c.animal, 42].iter().filter_map(|&id| sheet(db, id)).collect(),
            Some(Carriage { animal: 2224, .. }) => return vec![REINDEER.into()],
            Some(c) => return sheet(db, c.animal).into_iter().collect(),
            None => &[],
        },
    };
    animals.iter().filter_map(|&id| sheet(db, id)).collect()
}
/// The sheet an animal in front is drawn from: that of the pet, or of the item.
fn sheet(db: &ItemDatabase, id: u16) -> Option<String> {
    let item = db.records.get(usize::from(id))?;
    if matches!(item.visual_effect, 6 | 7) && !item.extra_file.is_empty() {
        return String::from_utf8(item.extra_file.clone()).ok();
    }
    std::str::from_utf8(&item.texture).ok().filter(|name| !name.is_empty()).map(|name| format!("game/{name}"))
}

/// One part of a carriage in the order they are drawn.
#[derive(Clone, Debug, PartialEq)]
pub enum Part<'a> {
    Picture(Sprite<'a>),
    Rein { from: [f32; 2], to: [f32; 2], colour: [u8; 4] },
}
/// The animals, their reins and the vehicle, in place of the shoes. `fig.bottom` is the sole, and
/// `skin` the colour of the feet inside.
pub fn carriage_parts<'a>(
    player: &Player,
    db: &'a ItemDatabase,
    fig: Figure,
    skin: [u8; 4],
    feet: [f32; 2],
) -> Option<Vec<Part<'a>>> {
    let c = carriage(player)?;
    let own = db.records.get(usize::from(c.shoes))?;
    let animal = db.records.get(usize::from(c.animal))?;
    let file = |item: &'a ItemInfo| {
        let pet = matches!(item.visual_effect, 6 | 7) && !item.extra_file.is_empty();
        std::str::from_utf8(if pet { &item.extra_file } else { &item.texture }).ok()
    };
    let side = if player.facing_left { -1. } else { 1. };
    let m = Motion::of(player);
    let step = fig.ms / 200;
    let moving = m.velocity[0] != 0.;
    let picture = |sheet, cell, x: f32, y: f32, tint| {
        let at = [fig.center + side * x, fig.bottom + y];
        Part::Picture(Sprite { flipped: player.facing_left, ..Sprite::new(sheet, cell, at, 2, tint) })
    };
    let mut parts = Vec::new();
    if fig.tint[3] > 0xe0 {
        // Every other animal is half a step ahead, and in the air they trail behind.
        let drop = if m.on_ground && m.velocity[1] == 0. { 0. } else { player.clothing_punches.harness };
        let places: Vec<[f32; 2]> = (0..c.count)
            .map(|n| {
                let first = if c.shoes == CHARIOT { 1 - n % 2 } else { n % 2 };
                let x = first as f32 * 6. + (n / 2 + 1) as f32 * c.apart + c.ahead[0];
                [x, c.ahead[1] + (n + 1) as f32 * drop]
            })
            .collect();
        for (n, &[x, y]) in places.iter().enumerate() {
            let tint = if n % 2 == 0 { fig.tint.map(|v| v / 2) } else { fig.tint };
            let tint = [tint[0], tint[1], tint[2], fig.tint[3]];
            let base = [u32::from(animal.texture_x), u32::from(animal.texture_y) * 2];
            let cell = match c.animal {
                2224 => [if moving { (step % 3) as u32 } else { 0 }, 0],
                11010 if m.punching => [0, 1],
                11010 | 7430 | 10454 if !m.on_ground => [6 + u32::from(m.velocity[1] >= 0.), 0],
                11010 | 7430 | 10454 if moving => [3 + (step % 3) as u32, 0],
                7430 | 10454 if m.punching => [0, 1],
                7430 | 10454 => [(step & 1) as u32, 0],
                // One of them or both move, others every three seconds.
                11010 => {
                    let pick = |turn: u64| turn.wrapping_mul(0x9e37_79b9_7f4a_7c15) >> 40;
                    let who = pick(fig.ms / 3000) % 3;
                    [if who == 2 || who == n as u64 { (step % 3) as u32 } else { 1 }, 0]
                }
                7674 if m.punching => [(step & 1) as u32 * 5, 0],
                7674 if !m.on_ground => [3 + u32::from(m.velocity[1] < 0.), 0],
                7674 if moving => [1 + (step & 1) as u32, 0],
                7674 => [0, 0],
                _ => [base[0] + if moving && n == 0 { (step & 1) as u32 } else { 0 }, base[1]],
            };
            let sheet = if c.animal == 2224 { REINDEER } else { file(animal)? };
            parts.push(picture(sheet, cell, x, y, tint));
            if c.animal == 6194 {
                parts.push(picture(sheet, [cell[0], cell[1] + 1], x + 32., y, tint));
            }
        }
        // From the vehicle to the first animal and on from each to the next.
        if player.pose.emote() != Some(crate::emotes::Emote::Sleep) {
            let mut last = [c.tied[0] + c.ahead[0], c.tied[1] + c.ahead[1]];
            let mut places = places;
            if c.shoes == CHARIOT {
                last = [0., -9.];
                places.reverse();
            }
            for [x, y] in places {
                let next = [c.tied[0] + x, c.tied[1] + y];
                let at = |p: [f32; 2]| [fig.center + side * p[0], fig.bottom + p[1]];
                let colour = crate::avatar_render::color(c.reins);
                let colour = [0, 1, 2, 3].map(|i| (u16::from(colour[i]) * u16::from(fig.tint[i]) / 255) as u8);
                parts.push(Part::Rein { from: at(next), to: at(last), colour });
                last = next;
            }
        }
    }
    let feet = if m.on_ground && moving { [-0.3; 2] } else { feet };
    match c.shoes {
        7432 => {
            parts.push(picture(file(own)?, [7, 3], 0., feet[0], skin));
            parts.push(picture(file(own)?, [7, 2], 0., feet[1], skin));
        }
        11456 => {
            parts.push(picture(file(own)?, [4, 1], 0., feet[0], skin));
            parts.push(picture(file(own)?, [4, 0], 0., feet[1], skin));
        }
        7908 => {
            let boots = file(db.records.get(42)?)?;
            parts.push(picture(boots, [2, 0], 0., feet[0], skin));
            parts.push(picture(boots, [2, 0], 10., feet[1], skin));
        }
        _ => {}
    }
    let rolls = matches!(c.shoes, 7654 | 7908) && moving;
    let base = [u32::from(own.texture_x) + if rolls { (step & 1) as u32 } else { 0 }, u32::from(own.texture_y) * 2];
    if c.shoes == CHARIOT {
        // Its two halves stand side by side, and over them comes a glow: a second to rise and to
        // fall, two seconds of light and one without.
        let t = (fig.ms % 5000) as f32 / 1000.;
        let light = (t - 1.).min(5. - t).clamp(0., 1.);
        for (column, alpha) in [(0, 1.), (1, light)] {
            let mut tint = fig.tint;
            tint[3] = (f32::from(tint[3]) * alpha) as u8;
            for (row, x) in [(0, -16.), (1, 16.)] {
                parts.push(picture(file(own)?, [base[0] + column, base[1] + row], x, c.down, tint));
            }
        }
        return Some(parts);
    }
    for row in 0..2 {
        parts.push(picture(file(own)?, [base[0], base[1] + row], c.ahead[0], c.down, fig.tint));
    }
    Some(parts)
}

/// A picture of trousers other than the ordinary one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Trousers {
    /// The item's own picture.
    Worn,
    /// A column of player_horsepants.
    Astride(u32),
    /// A cell of player_sit.
    Seated([u32; 2]),
    /// A cell of player_sit2.
    Deep([u32; 2]),
}
/// What a rider's shoes and trousers are drawn as, in this order. A distance is down.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Step {
    Shoes,
    BareFeet,
    Trousers(Trousers, f32),
}

/// Around the shirt: the steps before it and after it. `front` is the shoes' item flag 0x2000.
/// `None` for shoes that carry nobody, and for motorcycles, which `look_changes` has.
pub fn steps(player: &Player, front: bool) -> Option<[Vec<Step>; 2]> {
    use Step::{BareFeet, Shoes, Trousers as Legs};
    use Trousers::{Astride, Deep, Seated, Worn};
    let looks = player.looks();
    let id = looks[SHOES];
    let carried = is_vehicle(id) || matches!(id, 7908 | 7918);
    if !carried || is_motorcycle(id) || ghost(player) || player.extra.seat.sitting {
        return None;
    }
    let low = player.pose.bob[0] < -0.5;
    let tail = looks[PANTS] == TAIL;
    // Trousers and the shoes around them.
    let around = |far: Option<Step>, near: Option<Step>| {
        let (before, after) = if front { (None, Some(Shoes)) } else { (Some(Shoes), None) };
        far.into_iter().chain(before).chain(near).chain(after).collect::<Vec<_>>()
    };
    let before = if is_board(id) || matches!(id, 3074 | 4168 | 4628 | 5022 | 5212 | 6996 | 7908 | 9442 | 9650) {
        let worn = (!matches!(id, 3230 | 7918)).then_some(Legs(Worn, 0.));
        let mut all = around(None, worn);
        if id == 9650 {
            all.insert(all.len() - usize::from(front) - 1, BareFeet);
        }
        all
    } else {
        Vec::new()
    };
    // Legs astride show for the tail too: it is then its own picture.
    let legs = |picture: Trousers, down: f32| {
        let hidden = matches!(id, 11168 | 10666 | 13120)
            || is_lock(id)
            || matches!((id, picture), (6996 | 7144 | 7918, Astride(_)))
            || tail && matches!(id, 7654);
        let picture = match picture {
            Astride(_) if matches!(id, 10248 | 10504 | 10890) => Deep([2, 0]),
            Astride(_) if id == 10688 => Seated([1, 0]),
            _ => picture,
        };
        (!hidden).then_some(Legs(picture, down))
    };
    let after = if is_horse(id) && id != 1012 {
        around(None, legs(Astride(0), 0.))
    } else if id == 1012 || id == 7654 || is_comet(id) || is_bird(id) || is_lock(id) {
        match id {
            3788 | 9134 => around(legs(Seated([3, 1]), 1.), None),
            7654 => around(legs(Worn, 0.), None),
            _ => around(legs(Seated([2, 1]), 0.), legs(Astride(1), 1.)),
        }
    } else if id == 2974 {
        around(legs(Seated([if low { 3 } else { 2 }, 1]), 1.), None)
    } else if is_car(id) || matches!(id, 760 | 3074 | 7908) {
        vec![Shoes]
    } else {
        Vec::new()
    };
    Some([before, after])
}

/// The rider has no legs of its own: the body's second picture, without the stretched legs.
pub fn legless(player: &Player) -> bool {
    let looks = player.looks();
    let id = looks[SHOES];
    if ghost(player) {
        return false;
    }
    let standing = is_board(id)
        || is_fish(id)
        || is_lock(id)
        || matches!(id, 3074 | 4168 | 4628 | 5022 | 5212 | 5554 | 5566 | 6996 | 7518 | 7530 | 7756 | 7762 | 8494 | 9442
            | 9650 | 10668);
    let surfing = player.surfing();
    (is_vehicle(id) && !standing || id == 10666) && !surfing
        || matches!(looks[PANTS], TAIL | 6294 | 6384 | 9950)
        || matches!(id, 8018 | 9034)
}
/// Riders whose legs never stretch.
pub fn no_legs(player: &Player) -> bool {
    let looks = player.looks();
    let id = looks[SHOES];
    let legs = is_board(id) && !matches!(id, 2574 | 3230) || matches!(id, 3074 | 9650);
    !ghost(player)
        && (is_vehicle(id) && !legs
            || matches!(looks[PANTS], TAIL | 6294 | 9950)
            || matches!(id, 8018 | 9034 | 10666 | 10688 | 11168))
}
/// How much longer the legs are drawn on boards, which are lower than the feet.
pub fn leg_stretch(player: &Player) -> f32 {
    let id = player.looks()[SHOES];
    let low = is_board(id) || id == 3074 || crate::clothing::surfing::board_in_hand(player);
    if low && !ghost(player) { 1. } else { 0. }
}
/// Sandals leave the foot visible.
pub fn open(id: u16) -> bool {
    matches!(id, 498 | 3698..=3702)
}

#[cfg(test)]
#[path = "mounts_tests.rs"]
mod tests;
