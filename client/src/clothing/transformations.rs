//! Worn items that turn the wearer into another figure, or that carry the wearer.
//!
//! Figures that replace the avatar: Go-Go-Growformer!, the armoured Winter Bot set, the Diamond
//! Dust and fox spirit forms, the Mystic Tonfas and the Dragon Masks; `clothing::guests` has more.
//! Around the ordinary avatar:
//! the Perilous Pirate Ship, the Tactical Stealth Espionage Device, the Nightking's Capes and the
//! Snow Leopard Tail. Also the arm poses of cars, horses, boards and two-handed weapons.
//!
//! Cells, offsets and frame times of the figures were recorded by running the render objects of
//! 5.63 (`RenderBehind`/`RenderInFront` after `Update`), and the arm angles by running 5.63
//! `UpdateWalk` 1403f1ee0, `UpdateIdle` 1403e5db0 and `UpdateJump` 1403e6770 for every worn item
//! with a render class or clothing action. Other 5.63 code read: the render object list 1403bc9ac
//! (sets), pirate ship test 1403bc430, folded cape test 1403bc330, tail 14040c8cc, crystals
//! 140213560, horse list 140660200, car list 14065df90. Statements marked "5.43" were not checked
//! in 5.63, and nothing here was compared with the running game.
use crate::{
    avatar::Player,
    avatar_animation::{AnimationState, approach_angle},
    clothing::effects::{Figure, Sprite},
    particle_v2::Emit,
};
use std::f32::consts::TAU;

const ROBOT: &str = "game/bt_mov.rttex";
const ROBOT_CHANGE: &str = "game/bt_trans.rttex";
const WINTER_BOT: &str = "game/wf_tbo.rttex";
const DIAMOND: &str = "game/wf_ddus.rttex";
const TURTLES: &str = "game/nk_trut.rttex";
const PARTICLES6: &str = "game/particles6.rttex";
const LARGE1: &str = "game/particles_large1.rttex";
const FEET14: &str = "game/player_feet14.rttex";
const COSMETICS: &str = "game/player_cosmetics1.rttex";
const CAPES: &str = "game/cp_bcap.rttex";
const BACK3: &str = "game/player_back3.rttex";
/// Every sheet used here; most are not an item's own.
pub const ASSETS: [&str; 11] = [
    ROBOT, ROBOT_CHANGE, WINTER_BOT, DIAMOND, TURTLES, PARTICLES6, LARGE1, FEET14, COSMETICS, CAPES, BACK3,
];

const HAT: usize = 0;
const SHIRT: usize = 1;
const PANTS: usize = 2;
const SHOES: usize = 3;
const FACE: usize = 4;
const HAND: usize = 5;
const BACK: usize = 6;
const CHEST: usize = 8;

const GROWFORMER: u16 = 7384;
const DIAMOND_DUST: u16 = 10412;
const FOX_SPIRIT: u16 = 10426;
const PIRATE_SHIP: u16 = 10618;
const STEALTH_DEVICE: u16 = 10048;
const LEOPARD_TAIL: u16 = 7416;
const GOBLIN_MASKS: [u16; 2] = [4260, 4288];

/// Second state word: the Growformer is a robot.
const ROBOT_MODE: u32 = 1 << 19;
/// `OnFlagMay2019` bits.
const DIAMOND_FORM: u32 = 1 << 10;
const FOX_FORM: u32 = 1 << 11;
const SHIP_FORM: u32 = 1 << 12;
const TONFA_FORM: u32 = 1 << 18;
pub(super) const DRAGON_FORM: u32 = 1 << 19;

const ROBOT_CHANGE_MS: f32 = 900.;
/// How long the tonfas and the masks show nothing after the change.
const HIDDEN_MS: f32 = 800.;
const GLOW_MS: f32 = 7500.;
/// Standing still this long folds a Nightking's Cape around the wearer.
const FOLD_MS: f32 = 2000.;

/// One arm's pose: a target angle and degrees per second, or the ordinary pose.
type Arm = Option<(f32, f32)>;

fn sprite(asset: &'static str, cell: [u32; 2], size: u32, anchor: [f32; 2], alignment: u8, tint: [u8; 4]) -> Sprite<'static> {
    Sprite {
        asset,
        cell,
        size: [size; 2],
        anchor,
        alignment,
        scale: [1.; 2],
        tint,
        angle: 0.,
        pivot: [0.; 2],
        flipped: false,
        additive: false,
    }
}
/// A sine of the given period.
fn pulse(ms: u64, period: u64) -> f32 {
    ((ms % period) as f32 / period as f32 * TAU).sin()
}
pub(super) fn punching(player: &Player) -> bool {
    player.pose.interaction.as_ref().is_some_and(|a| !a.build)
}
fn ghost(player: &Player) -> bool {
    player.state[0] & 1 << 16 != 0
}
/// The avatar is drawn by its seat or bed.
fn resting(player: &Player) -> bool {
    player.extra.seat.sitting || crate::furniture::sleeping_on_bed(player)
}
fn standing_still(player: &Player) -> bool {
    player.grounded
        && player.velocity == [0.; 2]
        && player.pose.state == AnimationState::Idle
        && player.pose.interaction.is_none()
        && !player.dead
}

/// The figure drawn instead of the avatar and everything it wears.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Form {
    Robot,
    WinterBot,
    Diamond,
    Fox,
    /// 0 to 4, in the order of the item numbers.
    Tonfa(u32),
    /// 0 or 1.
    Dragon(u32),
    /// Somebody of `clothing::guests`.
    Guest(usize),
}

/// Which form the wearer has taken. Ghosts keep their own figure.
pub fn form(player: &Player) -> Option<Form> {
    let looks = player.looks();
    let may = player.body.may_2019;
    if ghost(player) || player.state[0] >> 21 & 3 == 3 {
        return None;
    }
    if looks[SHOES] == GROWFORMER && player.state[1] & ROBOT_MODE != 0 {
        return Some(Form::Robot);
    }
    let winter = [(HAND, 9176), (SHIRT, 9178), (PANTS, 9180), (SHOES, 9174), (BACK, 9172)];
    if winter.into_iter().all(|(slot, id)| looks[slot] == id) {
        return Some(Form::WinterBot);
    }
    if looks[CHEST] == DIAMOND_DUST && may & DIAMOND_FORM != 0 {
        return Some(Form::Diamond);
    }
    if looks[BACK] == FOX_SPIRIT && may & FOX_FORM != 0 {
        return Some(Form::Fox);
    }
    match (looks[HAND], looks[FACE]) {
        (id @ (10952 | 10954 | 10956 | 10958 | 10960), _) if may & TONFA_FORM != 0 => {
            Some(Form::Tonfa(u32::from(id - 10952) / 2))
        }
        (_, id @ (11506 | 11508)) if may & DRAGON_FORM != 0 => Some(Form::Dragon(u32::from(id - 11506) / 2)),
        _ => super::guests::guest(player).map(Form::Guest),
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Step {
    Idle,
    Walk,
    Rise,
    Fall,
    Punch,
}
fn step(player: &Player) -> Step {
    let [vx, vy] = player.velocity;
    if punching(player) {
        Step::Punch
    } else if !player.grounded {
        if vy <= 0. { Step::Rise } else { Step::Fall }
    } else if vx != 0. {
        Step::Walk
    } else {
        Step::Idle
    }
}

fn frame(ms: u64, rate: u64, cells: &[[u32; 2]]) -> [u32; 2] {
    cells[(ms / rate) as usize % cells.len()]
}
/// The same for frames of one row.
fn column(ms: u64, rate: u64, row: u32, columns: &[u32]) -> [u32; 2] {
    [columns[(ms / rate) as usize % columns.len()], row]
}

/// The robots' cells.
fn robot_cell(step: Step, ms: u64, rate: u64) -> [u32; 2] {
    match step {
        Step::Idle => column(ms, rate, 0, &[0, 1, 2, 3]),
        Step::Walk => frame(ms, rate, &[[0, 1], [1, 1], [2, 1], [3, 1], [0, 2], [1, 2], [2, 2], [3, 2]]),
        Step::Rise => [2, 3],
        Step::Fall => [3, 3],
        Step::Punch => column(ms, rate, 3, &[0, 1]),
    }
}
fn diamond_cell(step: Step, ms: u64) -> [u32; 2] {
    const TURN: [u32; 6] = [0, 1, 2, 3, 2, 1];
    match step {
        Step::Idle => {
            let i = (ms / 150 % 24) as u32;
            if (12..18).contains(&i) { [i - 12, 1] } else { [TURN[(i % 6) as usize], 0] }
        }
        Step::Walk => column(ms, 150, 2, &TURN),
        Step::Rise => [3, 3],
        Step::Fall => [4, 3],
        Step::Punch => column(ms, 150, 3, &[0, 2, 1, 2]),
    }
}
fn tonfa_cell(kind: u32, step: Step, ms: u64) -> [u32; 2] {
    const IDLE: [u32; 36] = [
        0, 1, 2, 3, 4, 5, 0, 6, 2, 3, 4, 5, 0, 1, 2, 7, 4, 5, 0, 1, 2, 3, 4, 5, 0, 6, 2, 7, 4, 5, 0, 1, 2, 3, 4, 5,
    ];
    let row = kind * 2;
    // The last one stands slower and moves faster than the other four.
    let (stand, act) = if kind == 4 { (200, 50) } else { (100, 100) };
    match step {
        Step::Idle => column(ms, stand, row, &IDLE),
        Step::Walk => column(ms, act, row, &[8, 9, 10, 11, 12, 13, 11]),
        Step::Rise => [14, row],
        Step::Fall => [15, row],
        Step::Punch => column(ms, act, row + 1, &[0, 1, 0, 2]),
    }
}
fn dragon_cell(kind: u32, step: Step, ms: u64) -> [u32; 2] {
    let row = 10 + kind;
    match step {
        Step::Idle => {
            column(ms, 200, 12 + kind, &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 0, 10, 2, 3, 4, 5, 11, 7, 8, 9])
        }
        Step::Walk => column(ms, 100, row, &[2, 3, 4, 5, 6, 7]),
        Step::Rise => column(ms, 100, row, &[8, 9, 10]),
        Step::Fall => column(ms, 100, row, &[11, 12]),
        Step::Punch => column(ms, 100, row, &[13, 14, 15]),
    }
}

/// The fox: its tail, its body, then the three crystals that float behind it.
fn fox(player: &Player, state: &State, fig: Figure) -> Vec<Sprite<'static>> {
    let ms = fig.ms;
    let side = if player.facing_left { -1. } else { 1. };
    let flipped = player.facing_left;
    let [vx, vy] = player.velocity;
    let i = ms / 100;
    let blink = match i % 36 {
        1 | 23 | 34 => 1,
        2 | 24 | 35 => 2,
        _ => 0,
    };
    let along = (i % 8) as u32;
    let (body, tail, height) = if punching(player) {
        (9, [along, 4], -20.)
    } else if vx != 0. && vy == 0. {
        (3 + (i % 4) as u32, [along, 6], -20.)
    } else if vy < 0. {
        (7, [0, 7], 0.)
    } else if vy > 0. {
        (8, [2, 7], -28.)
    } else {
        (blink, [along, 5], -20.)
    };
    let at = |x: f32, y: f32| [fig.center + x * side, fig.bottom + y];
    let mut out = vec![
        Sprite { flipped, ..sprite(LARGE1, tail, 64, at(-16., height), 1, fig.tint) },
        Sprite { flipped, ..sprite(PARTICLES6, [body, 8], 32, at(4., -16.), 1, fig.tint) },
    ];
    let wave = pulse(ms, 1500);
    for (n, (x, y)) in [(-40., -12. - wave), (-30., -42. - 2. * wave), (-10., -60. - wave)].into_iter().enumerate() {
        let mut tint = fig.tint;
        // 5.43: the crystal that was fired comes back within a second.
        if let Some(since) = state.fired.filter(|_| state.crystal == n) {
            tint[3] = (f32::from(tint[3]) * since.clamp(0., 1.)) as u8;
        }
        out.push(Sprite { flipped, ..sprite(PARTICLES6, [0, 7], 32, at(x, y), 1, tint) });
    }
    out
}

/// The figure drawn instead of the avatar, or `None` for the ordinary avatar. The list is empty
/// while a change hides the wearer.
pub fn whole(player: &Player, state: &State, fig: Figure) -> Option<Vec<Sprite<'static>>> {
    let flipped = player.facing_left;
    let figure = |asset, cell| Sprite { flipped, ..sprite(asset, cell, 64, [fig.center, fig.bottom - 32.], 1, fig.tint) };
    if state.changing > 0. && player.looks()[SHOES] == GROWFORMER {
        // 5.43, emitters 0x8c and 0x8d: nine frames folding up, played backwards to fold down.
        const CELLS: [[u32; 2]; 9] = [[0, 0], [1, 0], [2, 0], [3, 0], [0, 1], [1, 1], [2, 1], [3, 1], [3, 1]];
        let i = (((ROBOT_CHANGE_MS - state.changing) / (1100. / 9.)) as usize).min(8);
        let cell = CELLS[if state.robot { i } else { 8 - i }];
        return Some(vec![Sprite { flipped, ..sprite(ROBOT_CHANGE, cell, 64, [fig.center, fig.bottom], 2, fig.tint) }]);
    }
    let form = form(player)?;
    let step = step(player);
    let ms = fig.ms;
    Some(match form {
        Form::Robot => vec![figure(ROBOT, robot_cell(step, ms, 150))],
        Form::WinterBot => vec![figure(WINTER_BOT, robot_cell(step, ms, 200))],
        Form::Diamond => vec![figure(DIAMOND, diamond_cell(step, ms))],
        Form::Fox => fox(player, state, fig),
        // 5.43 also hides these two during action 10, taken to be the death (inferred).
        Form::Tonfa(_) | Form::Dragon(_) if state.hidden > 0. || player.dead => Vec::new(),
        Form::Guest(_) if player.dead => Vec::new(),
        Form::Guest(guest) => {
            let (sheet, cell) = super::guests::picture(player, guest, ms);
            let mut out = super::mitt::layers(player, true, fig);
            out.push(figure(sheet, cell));
            out
        }
        Form::Tonfa(kind) => vec![figure(TURTLES, tonfa_cell(kind, step, ms))],
        Form::Dragon(kind) => {
            let mut out = vec![figure(TURTLES, dragon_cell(kind, step, ms))];
            // 5.43: a glow comes and goes while the dragon stands. Its cell is in the 5.63 object.
            let glow = glow(state.glow);
            if step == Step::Idle && !fig.shadow && glow > 0. {
                let tint = [255, 255, 255, (glow * 255.) as u8];
                out.push(Sprite { tint, ..figure(TURTLES, [1, 10 + kind]) });
            }
            out
        }
    })
}
/// 1.5 s dark, 1.5 s rising, 3 s bright, 1.5 s falling.
fn glow(ms: f32) -> f32 {
    match ms {
        t if t < 1500. => 0.,
        t if t < 3000. => (t - 1500.) / 1500.,
        t if t < 6000. => 1.,
        t => (1. - (t - 6000.) / 1500.).max(0.),
    }
}

/// The ship has unfolded around the wearer; its shoes are then not drawn.
pub fn pirate_ship(player: &Player) -> bool {
    let looks = player.looks();
    looks[SHOES] == PIRATE_SHIP
        && player.body.may_2019 & SHIP_FORM != 0
        && !GOBLIN_MASKS.contains(&looks[FACE])
        && looks[SHIRT] != STEALTH_DEVICE
        && !ghost(player)
        && !resting(player)
}
/// How far down the wearer is drawn (negative is up). 5.43.
pub fn lift(player: &Player, ms: u64) -> f32 {
    if pirate_ship(player) { -5. + 2. * pulse(ms, 1000) } else { 0. }
}

fn nightking(id: u16) -> Option<u32> {
    matches!(id, 8576 | 8578 | 8580 | 8582).then(|| u32::from(id - 8576))
}
/// The folded Nightking's Cape covers both arms. Only the item itself does, not its look.
pub fn hides_arms(player: &Player, state: &State) -> bool {
    nightking(player.clothing[BACK]).is_some() && state.still >= FOLD_MS
}

/// The wearer is a cardboard box: of the avatar only the shoes, `stealth_box`, the front arm with
/// its sleeve and then the pieces in front are drawn, in that order.
pub fn stealth(player: &Player) -> bool {
    player.looks()[SHIRT] == STEALTH_DEVICE
        && !player.extra.seat.sitting
        && !ghost(player)
        && player.body.may_2019 & TONFA_FORM == 0
}
pub fn stealth_box(player: &Player, fig: Figure) -> Sprite<'static> {
    let up = if matches!(step(player), Step::Idle | Step::Punch) { 12. } else { 14. };
    let at = [fig.center, fig.bottom - up];
    Sprite { flipped: player.facing_left, ..sprite(COSMETICS, [9, 22], 32, at, 1, fig.tint) }
}

/// Whether the ordinary picture of what is worn in `slot` is not drawn, because `layers` draws it
/// or the ship has taken its place.
pub fn replaces(player: &Player, slot: usize) -> bool {
    match slot {
        SHOES => pirate_ship(player),
        BACK => player.looks()[BACK] == LEOPARD_TAIL,
        _ => false,
    }
}

/// What is drawn during `list`, one of the original's `Render...` steps, with the ordinary avatar.
pub fn layers(list: &str, player: &Player, state: &State, fig: Figure) -> Vec<Sprite<'static>> {
    let ms = fig.ms;
    let side = if player.facing_left { -1. } else { 1. };
    let piece = |asset, cell, size, x: f32, y: f32| Sprite {
        flipped: player.facing_left,
        ..sprite(asset, cell, size, [fig.center + x * side, fig.bottom + y], 2, fig.tint)
    };
    const FLAP: [u32; 6] = [12, 13, 14, 15, 14, 13];
    let back = player.looks()[BACK];
    match list {
        "RenderBehind" if pirate_ship(player) => vec![
            piece(PARTICLES6, column(ms, 100, 13, &FLAP), 32, 16., -12.),
            // The cell of the rear half is from 5.43.
            piece(FEET14, [5, 6], 32, -16., 2.),
        ],
        "RenderInFront" if pirate_ship(player) => vec![
            piece(FEET14, [5, 7], 32, 16., 2.),
            piece(PARTICLES6, column(ms, 100, 12, &FLAP), 32, -16., 2.),
        ],
        "RenderBackpack" if back == LEOPARD_TAIL => {
            // The original starts every avatar at a random frame.
            let frame = (ms / 200) as u32 + player.net_id as u32 % 4 & 3;
            vec![piece(BACK3, [frame, 3], 32, -16., 8.)]
        }
        // Moving capes are in `clothing::classes`.
        "RenderBackpack" | "RenderFrontpack" if step(player) == Step::Idle => {
            let Some(row) = nightking(back) else { return Vec::new() };
            let folded = state.still >= FOLD_MS;
            match (list, folded) {
                ("RenderBackpack", _) => vec![piece(CAPES, [if folded { 6 } else { 0 }, row], 64, 0., 0.)],
                (_, true) => {
                    let closing = state.still < FOLD_MS + 200.;
                    vec![piece(CAPES, [if closing { 4 } else { 5 }, row], 64, 0., 0.)]
                }
                _ => Vec::new(),
            }
        }
        _ => Vec::new(),
    }
}

/// Cars, comets, birds and bicycles: one arm forward, one on the wheel while they drive.
#[rustfmt::skip]
const DRIVEN: &[u16] = &[
    766, 898, 1272, 1274, 1582, 1830, 1950, 1966, 2048, 2064, 2216, 2220, 2230, 2384, 2394, 2974, 3068, 3230, 3442,
    3650, 3652, 3654, 3656, 3658, 3660, 3662, 3664, 3666, 3696, 3788, 4152, 4168, 4184, 4262, 4412, 4414, 4536, 4628,
    4714, 4948, 4960, 5022, 5208, 5212, 5422, 5544, 5554, 5558, 5562, 5566, 5576, 5582, 6112, 6298, 6376, 6996, 7118,
    7144, 7296, 7298, 7384, 7518, 7530, 7654, 7756, 7762, 7950, 7994, 8018, 8288, 8290, 8292, 8294, 8494, 8812, 8898,
    8900, 8902, 8904, 8948, 8952, 8956, 8958, 9034, 9056, 9134, 9136, 9138, 9184, 9426, 9434, 9442, 9650, 10248, 10504,
    10666, 10688, 10720, 10890, 10990, 11012, 11168, 11356, 12042, 12050, 12238, 12268, 13258, 13260, 13406, 13498,
    13564, 13684, 13966,
];
/// Mounts whose reins both hands hold, also while they stand.
#[rustfmt::skip]
const HORSES: &[u16] = &[
    592, 1012, 1018, 1176, 1178, 1320, 1978, 2214, 2402, 2868, 2984, 3118, 3250, 4112, 4114, 4116, 4118, 4662, 4998,
    5012, 5018, 5210, 6038, 6040, 6194, 6196, 6338, 6966, 7100, 7146, 7348, 7562, 7640, 7642, 7906, 7976, 8054, 8314,
    8356, 8368, 8608, 9208, 9360, 9470, 10066, 10236, 11306, 11308, 11310, 12890, 13058, 13264, 13322, 13642, 13824, 13826,
    14068, 14070,
];
/// Boards and things that float along: the arms balance. The slot does not matter.
#[rustfmt::skip]
const BALANCED: &[u16] = &[
    1496, 1740, 1758, 2574, 4990, 5088, 6372, 7918, 8834, 9648, 10390, 10404, 10810, 11006, 11140, 11300, 11468,
    11532, 11700, 11750, 11752, 11882, 11884, 12378, 12848, 13320, 13334, 13458, 13460, 13714, 13942, 14024, 14048,
    14288, 14290,
];
/// Shoes, hats and a back item whose wearer glides: the feet stay still while moving.
const GLIDING: &[u16] =
    &[7432, 7908, 10390, 11012, 11288, 11306, 11308, 11456, 11670, 13370, 14022, 14068, 14070];

fn horse(foot: f32) -> f32 {
    (foot + 1.) * 10. - 45.
}

/// Where the back and front arm go, in place of the ordinary pose.
fn pose(player: &Player) -> [Arm; 2] {
    use AnimationState::{Air, Idle, Walk};
    let [f1, f2] = player.pose.bob;
    let state = player.pose.state;
    let looks = player.looks();
    let both = |a, b, rate| [Some((a, rate)), Some((b, rate))];
    let (walk, idle, air) = (state == Walk, state == Idle, state == Air);
    if !(walk || idle || air) {
        return [None; 2];
    }
    if ghost(player) {
        return both(270. - f1 * 10., 280. - f2 * 10., 300.);
    }
    let ms = player.pose.clock;
    let hand = match looks[HAND] {
        7406 | 8432 | 8434 | 8436 | 8438 | 8910 | 9450 | 10442 => both(-30., 5., 800.),
        8950 if !air => both(-30., 5., 800.),
        11240 => both(-30., -20., 800.),
        // Bouncing a ball; the periods are from 5.43.
        id @ (2890 | 4278) if !air => {
            let period = if id == 2890 { 400 } else { 800 };
            [Some((335., 600.)), Some((270. + 10. * pulse(ms, period), 900.))]
        }
        4166 if idle => [None, Some((290., 900.))],
        7996 if idle => [None, Some((330., 900.))],
        13484 if walk => [None, Some((274., 900.))],
        12384 if walk || air && player.velocity[1] < 0. => [None, Some((0., 900.))],
        12384 if air => [None, Some((0., 200.))],
        _ => [None; 2],
    };
    let shoes = match looks[SHOES] {
        760 if walk => both(0., 0., 900.),
        6376 if idle => both(350., 310., 900.),
        // 5.43 has (foot - 1) * 20 of the front foot; both arms agree with it in 5.63.
        6982 if walk => both((f2 - 1.) * 20., (f2 - 1.) * 20., 900.),
        7432 | 7908 | 11456 if walk => both(270., 20., 900.),
        10878 | 11904 if walk => both(-86., 45., 300.),
        10878 | 11904 if idle => both(-86., 0., 900.),
        10878 | 11904 => [Some((-86., if player.velocity[1] < 0. { 900. } else { 200. })), None],
        11670 if walk && looks[SHIRT] != STEALTH_DEVICE => both(0., 0., 1e5),
        id if walk && DRIVEN.contains(&id) => both(330., 300., 900.),
        id if !air && HORSES.contains(&id) => both(horse(f1), horse(f1), 900.),
        // 5.43.
        _ if pirate_ship(player) && walk => both(330., 300., 900.),
        _ => [None; 2],
    };
    let rest = if walk && looks[HAT] == 9454 {
        both(270. - f1 * 10., 280. - f2 * 10., 300.)
    } else if walk && (looks.iter().any(|id| BALANCED.contains(id)) || player.wardrobe.any("ShouldHover")) {
        both(315., 45., 300.)
    } else {
        [None; 2]
    };
    // Which of two items wins was only read for the hand (5.43).
    [0, 1].map(|i| hand[i].or(shoes[i]).or(rest[i]))
}

/// What the items of this file remember for one avatar.
#[derive(Clone, Debug, Default)]
pub struct State {
    robot: bool,
    /// Milliseconds left of the Growformer's change.
    changing: f32,
    diamond: bool,
    fox: bool,
    /// The tonfa or mask form of the last update, and how long its change still hides it.
    masked: Option<Form>,
    hidden: f32,
    /// The one that has just changed, there or back.
    changed: Option<Form>,
    glow: f32,
    /// Milliseconds a Nightking's Cape has been standing still.
    still: f32,
    /// The fox's last fired crystal, and the seconds since then.
    crystal: usize,
    guest: Option<usize>,
    fired: Option<f32>,
    punching: bool,
}

/// Runs after the pose update. `before` are the arm angles from before it.
pub fn update(player: &mut Player, before: [f32; 2], dt: f32) {
    if !dt.is_finite() || dt <= 0. {
        return;
    }
    arms(player, before, dt);
    guests(player);
    let mut state = std::mem::take(&mut player.forms);
    if let Some(sound) = state.update(player, dt * 1000.) {
        player.sound(sound);
    }
    if let Some(form) = state.changed.take() {
        burst(player, form);
    }
    if state.still >= FOLD_MS && state.still - dt * 1000. < FOLD_MS {
        // 5.43.
        player.sound("audio/wing_flap.wav");
    }
    player.forms = state;
}

/// A guest's change, which a respawn plays again.
fn guests(player: &mut Player) {
    if player.dead {
        player.forms.guest = None;
    } else if !ghost(player) {
        super::guests::aura(player);
        let now = super::guests::guest(player);
        let before = std::mem::replace(&mut player.forms.guest, now);
        if let Some(changed) = now.or(before).filter(|_| now != before) {
            super::guests::burst(player, changed);
        }
    }
}

/// What a change of a tonfa or a mask gives off, unless the change is that it was taken off.
fn burst(player: &mut Player, form: Form) {
    let follow = |player: &Player, kind, at| Emit {
        angle: if player.facing_left { -1. } else { 1. },
        facing_left: player.facing_left,
        net_id: player.net_id,
        single: true,
        ..Emit::new(kind, at)
    };
    match form {
        // `GetRespawnParticles` 1401707b0, 1401706b0, 1401705b0, 1401704b0 and 1401708b0.
        Form::Tonfa(kind) if player.looks()[HAND] == 10952 + 2 * kind as u16 => {
            let kinds = [
                [0x306, 0x307, 0x3ea],
                [0x330, 0x331, 0x3f0],
                [0x323, 0x324, 0x320],
                [0x32a, 0x32b, 0x3f2],
                [0x336, 0x3eb, 0x3f1],
            ][kind as usize];
            for (kind, delay) in kinds.into_iter().zip([0., 0.66, 0.66]) {
                let emit = Emit { delay, ..follow(player, kind, player.center_point()) };
                player.v2.emit(emit);
            }
        }
        // `MaskOfDragonRenderObject::OnAvatarRenderDataUpdate` 1401799f0.
        Form::Dragon(kind) if player.looks()[FACE] == 11506 + 2 * kind as u16 => {
            let feet = crate::punch_effects::Body::of(player).at(0., 0.);
            let offset = [0., -48. * crate::clothing::area_items::scale(player)[1]];
            let variant = 11506 + 2 * kind as i32;
            let emit = Emit { offset, variant, ..follow(player, 0x421, feet) };
            player.v2.emit(emit);
        }
        _ => {}
    }
}

fn arms(player: &mut Player, before: [f32; 2], dt: f32) {
    if player.dead || player.extra.seat.sitting || player.pose.interaction.is_some() {
        return;
    }
    let looks = player.looks();
    // Three of the gliding shoes keep the feet still in the air as well.
    let still = match player.pose.state {
        AnimationState::Walk => {
            looks.iter().any(|id| GLIDING.contains(id)) || player.wardrobe.any("ShouldHover")
        }
        AnimationState::Air => matches!(looks[SHOES], 10390 | 11012 | 11670),
        _ => false,
    };
    if still {
        player.pose.bob = [0.; 2];
    }
    if looks[SHOES] == 10390 && player.pose.state == AnimationState::Air && !ghost(player) {
        player.pose.angles = before;
        return;
    }
    let wings = crate::thrown_items::wing_arms(player, before);
    for (i, arm) in pose(player).into_iter().enumerate() {
        if let Some((target, rate)) = wings[i].or(arm) {
            let mut angle = before[i];
            approach_angle(&mut angle, target.rem_euclid(360.), rate * dt);
            player.pose.angles[i] = angle;
        }
    }
}

impl State {
    /// Returns the sound of a change.
    fn update(&mut self, player: &Player, ms: f32) -> Option<&'static str> {
        const CHANGE: Option<&str> = Some("audio/transform.wav");
        let looks = player.looks();
        let may = player.body.may_2019;
        let mut sound = None;

        // 5.43 AvatarRenderData: other shoes end the robot without a change, and nothing happens
        // to pineapples.
        self.changing = (self.changing - ms).max(0.);
        let robot = player.state[1] & ROBOT_MODE != 0;
        if looks[SHOES] != GROWFORMER {
            (self.robot, self.changing) = (false, 0.);
        } else if player.state[0] >> 21 & 3 < 2 && robot != self.robot {
            self.robot = robot;
            // The diamond and the fox change with a sound of their own.
            if robot || may & (DIAMOND_FORM | FOX_FORM) == 0 {
                self.changing = ROBOT_CHANGE_MS;
                sound = CHANGE;
            }
        }

        // 5.43.
        for (seen, now) in [
            (&mut self.diamond, looks[CHEST] == DIAMOND_DUST && may & DIAMOND_FORM != 0),
            (&mut self.fox, looks[BACK] == FOX_SPIRIT && may & FOX_FORM != 0),
        ] {
            if std::mem::replace(seen, now) != now {
                sound = CHANGE;
            }
        }

        let masked = form(player).filter(|form| matches!(form, Form::Tonfa(_) | Form::Dragon(_)));
        self.hidden = (self.hidden - ms).max(0.);
        self.glow = (self.glow + ms) % GLOW_MS;
        // `OnRespawned` of both plays the change again; a ghost keeps what it had (`Update`, 5.43).
        if player.dead {
            self.masked = None;
        } else if masked != self.masked && !ghost(player) {
            self.changed = masked.or(self.masked);
            self.masked = masked;
            self.glow = 0.;
            self.hidden = if masked.is_some() { HIDDEN_MS } else { 0. };
        }

        let cape = nightking(looks[BACK]).is_some() && standing_still(player);
        self.still = if cape { self.still + ms } else { 0. };

        let punching = punching(player);
        self.fired = self.fired.map(|since| since + ms / 1000.).filter(|&since| since < 1.);
        if punching && !self.punching && self.fox {
            self.crystal = (self.crystal + 1) % 3;
            self.fired = Some(0.);
        }
        self.punching = punching;
        sound
    }
}

#[cfg(test)]
#[path = "transformations_tests.rs"]
mod tests;
