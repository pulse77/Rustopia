//! Hand items that 5.63 draws from a class of their own.
//!
//! The table was read out of the 5.63 classes the way `clothing::classes` was: their own machine
//! code ran on a made-up player and every `WorldCamera::RenderWithCameraAnim` (14044ff50) call was
//! noted. Each picture was recorded at nine arm angles and at two during the whole animation, and
//! split into a fixed place, an offset that turns with the arm and an angle that may follow the
//! arm. Particles, thrown items and strings (yo-yos, balloons) are not in it.
//!
//! `WORN` is the same for eight items of other slots that `clothing::classes` does not have. Five
//! of them draw nothing for a server protocol below 33 or 100, and three have a class whose
//! table of functions was found later.
use crate::{
    avatar::Player,
    clothing::{
        aimed, own_pictures, weapons,
        effects::{Effects, Figure, Motion, Sprite},
    },
};

/// The sheets of `TABLE`.
const SHEETS: [&str; 28] = [
    "game/player_handitem6.rttex",
    "game/player_handitem7.rttex",
    "game/player_cosmetics1.rttex",
    "game/player_longhanditem1.rttex",
    "game/player_longhanditem2.rttex",
    "game/particles7.rttex",
    "game/player_cosmetics2.rttex",
    "game/wn_zod.rttex",
    "game/particles_large3.rttex",
    "game/particles8.rttex",
    "game/player_longhanditem3.rttex",
    "game/particles_large4.rttex",
    "game/particles9.rttex",
    "game/particles_large5.rttex",
    "game/particles10.rttex",
    "game/particles_large9.rttex",
    "game/player_cosmetics3.rttex",
    "game/particles_large11.rttex",
    "game/particles11.rttex",
    "game/player_longhanditem4.rttex",
    "game/particles_large12.rttex",
    "game/particles12.rttex",
    "game/robe_cloth.rttex",
    "game/player_chestitem2.rttex",
    "game/player_back2.rttex",
    "game/particles5.rttex",
    "game/player_feet_large1.rttex",
    "game/player_feet16.rttex",
];

const BEHIND: u8 = 0;
const BACK_UNDER: u8 = 1;
const BACK_OVER: u8 = 2;
const FRONT_UNDER: u8 = 3;
const FRONT_OVER: u8 = 4;
const HAT: u8 = 5;
const AURA: u8 = 6;
const IN_FRONT: u8 = 7;
// Only in `WORN`.
const BACKPACK: u8 = 8;
const SHOES: u8 = 9;
const SHIRT: u8 = 10;
const CHEST: u8 = 11;

// What the wearer is doing, as bits of a row.
const IDLE: u8 = 1;
const WALK: u8 = 2;
const PUNCH: u8 = 4;
const RISE: u8 = 8;
const FALL: u8 = 16;
/// Punching with a type other than 0, where that looks different: the back hand keeps what it
/// holds and has no fist.
const OTHER_PUNCH: u8 = 64;
/// Punching with the type `own_type` gives.
const OWN_PUNCH: u8 = 32;

// How a piece is placed. Facing left mirrors everything unless a flag says otherwise.
const MIRRORED: u8 = 1;
/// Its angle is added to the arm's.
const ARM: u8 = 2;
/// The picture is not mirrored when the wearer faces left.
const KEEPS_FLIP: u8 = 4;
/// Turned the same way when the wearer faces left.
const KEEPS_LEAN: u8 = 8;
/// Upside down when the wearer faces left.
const TIPS_OVER: u8 = 16;
/// Goes up and down with the right foot.
const STEPS: u8 = 32;
/// Drawn in the skin colour.
const SKIN: u8 = 64;

/// One picture. `at` is measured from the middle of the wearer's feet; `arm` is turned by the
/// arm's angle and added to it.
#[derive(Clone, Copy)]
struct Piece {
    sheet: u8,
    size: [u8; 2],
    alignment: u8,
    /// Milliseconds a cell lasts.
    step: u16,
    /// Column, row and how many steps it stays.
    cells: &'static [(u8, u8, u8)],
    at: [f32; 2],
    arm: [f32; 2],
    scale: [f32; 2],
    rgb: [u8; 3],
    alpha: u8,
    angle: f32,
    pivot: [f32; 2],
    flags: u8,
    /// 0 x, 1 y, 2 width, 3 height, 4 alpha, 5 angle, 6 and 7 `arm`, and the curve in `CURVES`.
    moves: &'static [(u8, u16)],
}
const fn p(sheet: u8, w: u8, h: u8, alignment: u8, step: u16, cells: &'static [(u8, u8, u8)]) -> Piece {
    Piece {
        sheet,
        size: [w, h],
        alignment,
        step,
        cells,
        at: [0.; 2],
        arm: [0.; 2],
        scale: [1.; 2],
        rgb: [255; 3],
        alpha: 255,
        angle: 0.,
        pivot: [0.; 2],
        flags: 0,
        moves: &[],
    }
}
impl Piece {
    const fn at(self, x: f32, y: f32) -> Self {
        Self { at: [x, y], ..self }
    }
    const fn arm(self, x: f32, y: f32) -> Self {
        Self { arm: [x, y], ..self }
    }
    const fn scale(self, x: f32, y: f32) -> Self {
        Self { scale: [x, y], ..self }
    }
    const fn rgb(self, r: u8, g: u8, b: u8) -> Self {
        Self { rgb: [r, g, b], ..self }
    }
    const fn alpha(self, alpha: u8) -> Self {
        Self { alpha, ..self }
    }
    const fn turned(self, angle: f32, x: f32, y: f32) -> Self {
        Self { angle, pivot: [x, y], ..self }
    }
    const fn flags(self, flags: u8) -> Self {
        Self { flags, ..self }
    }
    const fn moves(self, moves: &'static [(u8, u16)]) -> Self {
        Self { moves, ..self }
    }

    fn cell(&self, ms: u64) -> [u32; 2] {
        let total = self.cells.iter().map(|c| u64::from(c.2)).sum::<u64>().max(1);
        let mut n = if self.step == 0 { 0 } else { ms / u64::from(self.step) } % total;
        for &(x, y, times) in self.cells {
            if n < u64::from(times) {
                return [u32::from(x), u32::from(y)];
            }
            n -= u64::from(times);
        }
        [0; 2]
    }

    /// `arm` is the arm's angle as the pose has it, `step` how far the right foot is down.
    fn draw(&self, fig: Figure, left: bool, arm: f32, step: f32, skin: [u8; 4]) -> Option<Sprite<'static>> {
        let mut v = [
            self.at[0],
            self.at[1],
            self.scale[0],
            self.scale[1],
            f32::from(self.alpha),
            self.angle,
            self.arm[0],
            self.arm[1],
        ];
        for &(what, curve) in self.moves {
            v[what as usize] = follow(&CURVES[curve as usize], fig.ms);
        }
        let [x, y, w, h, alpha, mut angle, off_x, off_y] = v;
        let has = |flag: u8| self.flags & flag != 0;
        let (sin, cos) = arm.to_radians().sin_cos();
        let x = x + cos * off_x - sin * off_y;
        let mut y = y + sin * off_x + cos * off_y;
        if has(STEPS) {
            y += step;
        }
        if has(ARM) {
            angle += arm;
        }
        let side = if left { -1. } else { 1. };
        let mut anchor = [fig.center + x * side, fig.bottom + y];
        let mut pivot = [self.pivot[0] * side, self.pivot[1]];
        let mut flipped = has(MIRRORED) != (left && !has(KEEPS_FLIP));
        if !has(KEEPS_LEAN) {
            angle *= side;
        }
        if left && has(TIPS_OVER) {
            // Upside down is mirrored and half a turn around the other side of the pivot.
            flipped = !flipped;
            angle += 180.;
            anchor = [anchor[0] + 2. * pivot[0], anchor[1] + 2. * pivot[1]];
            pivot = pivot.map(|v| -v);
        }
        let base = if has(SKIN) && !fig.shadow { skin } else { fig.tint };
        let tint: [u8; 4] = std::array::from_fn(|i| {
            let own = if i < 3 { f32::from(self.rgb[i]) } else { alpha.clamp(0., 255.) };
            (f32::from(base[i]) * own / 255.) as u8
        });
        (tint[3] != 0).then(|| Sprite {
            asset: SHEETS[self.sheet as usize],
            cell: self.cell(fig.ms),
            size: self.size.map(u32::from),
            anchor,
            alignment: self.alignment.into(),
            scale: [w, h],
            tint,
            angle,
            pivot,
            flipped,
            additive: false,
        })
    }
}

/// A value over time: its period and its corners.
type Curve = (u16, &'static [(u16, f32)]);

fn follow(&(period, corners): &Curve, ms: u64) -> f32 {
    let t = (ms % u64::from(period.max(1))) as f32;
    for pair in corners.windows(2) {
        let ((t0, a), (t1, b)) = (pair[0], pair[1]);
        let (t0, t1) = (f32::from(t0), f32::from(t1));
        if t < t1 {
            return a + (b - a) * (t - t0) / (t1 - t0);
        }
    }
    corners.last().map_or(0., |c| c.1)
}

fn rows(table: &'static [Row], id: u16) -> &'static [Row] {
    let start = table.partition_point(|row| row.0 < id);
    let end = table.partition_point(|row| row.0 <= id);
    &table[start..end]
}

/// The punch type an item has a look of its own for. The class compares the player's type with it
/// while it draws. Recorded from 5.63 as the table was, with the type set.
///
/// What follows the target is drawn by `clothing::aimed` on top of the table. A particle stands in
/// for 12176 and 13572 while they punch.
fn own_type(id: u16) -> Option<u8> {
    Some(match id {
        10494 | 10626 | 11312 | 11358 | 11440 | 11442 => 111,
        11292 => 231,
        11542 | 11718 | 11762 | 12172 | 12176 | 12230 | 12410 | 12860 | 13188 => 237,
        13486 | 13488 | 13490 | 13492 | 13494 | 13552 | 13554 | 13572 | 13828 => 237,
        _ => return None,
    })
}
/// The type of the player's punch, or 0.
fn punch_type(player: &Player) -> u8 {
    player.pose.interaction.as_ref().filter(|a| !a.build).map_or(0, |a| a.weapon.kind)
}
/// Whether the held item has a look of its own for the punch that goes on.
pub(super) fn own_punch(player: &Player) -> bool {
    let kind = punch_type(player);
    kind != 0 && player.state[0] & 0x10000 == 0 && own_type(player.looks()[5]) == Some(kind)
}
/// `PUNCH_TYPE_AVRO_DEFINED_HAND` and `PUNCH_TYPE_CUSTOMIZED_PUNCH_FROM_HAND`.
pub(super) const OWN: u8 = 237;
pub(super) const FROM_HAND: u8 = 111;
/// `IsItemPunch` of a class whose punch has this type.
pub(super) fn item_punch(player: &Player, kind: u8) -> bool {
    let punch = player.pose.interaction.as_ref().filter(|a| !a.build);
    punch.is_some_and(|a| kind == if a.weapon.fired != 0 { a.weapon.fired } else { a.weapon.kind })
        && player.state[0] & 0x10000 == 0
        && super::transformations::form(player).is_none()
}
/// `CanRenderBackArmItem`: the back arm is free of building and of the ordinary fist.
pub(super) fn shows_back_arm_item(player: &Player) -> bool {
    player.pose.interaction.as_ref().is_none_or(|a| !a.build && crate::weapon_punch::full_type(player) != 0)
}
/// Whether the wearer just stands there.
pub(super) fn stands(motion: Motion) -> bool {
    pose(motion) == IDLE
}
/// `pose` for the held item, whose punch may depend on the punch type.
fn held_pose(player: &Player, rows: &[Row]) -> u8 {
    let pose = pose(Motion::of(player));
    if pose != PUNCH {
        return pose;
    }
    let kind = punch_type(player);
    if own_punch(player) {
        OWN_PUNCH
    } else if kind != 0 && rows.iter().any(|row| row.2 & OTHER_PUNCH != 0) {
        OTHER_PUNCH
    } else {
        PUNCH
    }
}

fn pose(m: Motion) -> u8 {
    if m.punching {
        PUNCH
    } else if !m.on_ground {
        if m.velocity[1] <= 0. { RISE } else { FALL }
    } else if m.velocity[0] != 0. {
        WALK
    } else {
        IDLE
    }
}

/// What the held item draws during `list`: one of the original's `Render...` steps, or before
/// and after an arm with "HandUnderBackArm", "HandOverBackArm", "HandUnderFrontArm" and
/// "HandOverFrontArm". `arms` are the angles from `arm_angles`, back arm first.
pub fn layers(
    list_name: &str,
    player: &Player,
    fig: Figure,
    fx: &Effects,
    arms: [f32; 2],
    skin: [u8; 4],
) -> Vec<Sprite<'static>> {
    let _ = fx;
    if crate::special_deaths::staff_away(player) {
        return Vec::new();
    }
    let (lists, arm): (&[u8], f32) = match list_name {
        "HandUnderBackArm" => (&[BACK_UNDER], arms[0]),
        "HandOverBackArm" => (&[BACK_OVER], arms[0]),
        "HandUnderFrontArm" => (&[FRONT_UNDER], arms[1]),
        "HandOverFrontArm" => (&[FRONT_OVER], arms[1]),
        // The original draws the auras and then what is behind everybody.
        "RenderBehind" => (&[AURA, BEHIND], arms[1]),
        "RenderHat" => (&[HAT], arms[1]),
        "RenderInFront" => (&[IN_FRONT], arms[1]),
        _ => return Vec::new(),
    };
    let motion = Motion::of(player);
    let rows = rows(TABLE, player.looks()[5]);
    let pose = held_pose(player, rows);
    let mut out = Vec::new();
    for list in lists {
        for row in rows.iter().filter(|row| row.1 == *list && row.2 & pose != 0) {
            out.extend(row.3.iter().filter_map(|p| p.draw(fig, motion.left, arm, player.pose.bob[0], skin)));
        }
    }
    super::doom_staff::place(player, &mut out, fig);
    if aimed::away(player) {
        out.clear();
    }
    out.extend(aimed::layers(list_name, player, fig, arms));
    if player.looks()[5] == super::kraken::KRAKEN {
        out.splice(..0, super::kraken::layers(list_name, player, fig, arms[1]));
    }
    if list_name == "HandUnderFrontArm" {
        out.extend(super::mitt::layers(player, false, fig));
    }
    if list_name == "HandOverFrontArm" {
        out.extend(own_pictures::flash(player, fig));
        super::rides::light(player, &mut out, fig);
        super::worn_trails::light(player, &mut out, fig);
    }
    if matches!(player.looks()[5], 11542 | 12860) {
        out.iter_mut().for_each(|yoyo| yoyo.cell[0] += u32::from(weapons::yoyo(player)));
    }
    super::baton::in_hand(player, &mut out);
    super::axe::in_hand(list_name, player, fig, arms[0], &mut out);
    if let Some(cell) = super::shields::empty_hand(player) {
        out.iter_mut().for_each(|hand| hand.cell = cell);
    }
    if weapons::bare_shaft(player) {
        out.truncate(1);
        out.iter_mut().for_each(|shaft| shaft.cell = [2, 8]);
    }
    if list_name == "RenderInFront" {
        out.extend(weapons::blades(player, fig));
    }
    out
}

/// How the Phoenix Sickles hold the arms, back arm first (5.43 `PhoenixSicklesRenderObject::Update`
/// 1407a7f60; 5.43 only). Two things differ: they turn there at 1200 degrees a second, and who
/// walks off an edge without a jump keeps them down.
pub fn sickle_arms(motion: &Motion, leapt: bool) -> [f32; 2] {
    let [vx, vy] = motion.velocity;
    match (motion.on_ground, leapt) {
        (true, _) if vx != 0. => [45.; 2],
        (false, true) if vy < 0. => [315., 45.],
        (false, true) => [225., 135.],
        _ => [0.; 2],
    }
}

/// The arms' angles, back arm first, after the held item changed them.
pub fn arm_angles(player: &Player, arms: [f32; 2]) -> [f32; 2] {
    if super::stances::over_hand(player) {
        return arms;
    }
    let pose = pose(Motion::of(player));
    let [back, front] = arms;
    match player.looks()[5] {
        // The fruit swords lie over the shoulder, the yellow umbrella is held up.
        13486 | 13488 | 13490 | 13492 | 13494 if pose != PUNCH => [205., front],
        13694 => [back, -90.],
        9606 if pose & (IDLE | WALK) != 0 => [back, 35.],
        // Its own punch swings the arm.
        12176 if pose != PUNCH || punch_type(player) != 237 => [back, 35.],
        13572 if pose != PUNCH => sickle_arms(&Motion::of(player), true),
        11006 => [back, 90.],
        11316 if pose == PUNCH => [back, -90.],
        14154 if pose == PUNCH => [back, 230.],
        // The open umbrella is held straight up.
        11292 if pose & (RISE | FALL) != 0 && front.rem_euclid(360.) > 180. => [back, 180.],
        // The cannon rests on both arms.
        12402 if pose == PUNCH => [back, 180.],
        12402 => [front, 0.],
        14072 if let Some(back) = super::axe::arm(player) => [back, front],
        14072 if pose == PUNCH && punch_type(player) == 0 => [-73., front],
        _ => aimed::arms(player, arms),
    }
}

/// Whether the class draws no arm there because its picture is the arm: back, front.
pub fn no_arms(player: &Player) -> [bool; 2] {
    match player.looks()[5] {
        11762 => [pose(Motion::of(player)) != PUNCH || punch_type(player) != 0, true],
        14158 => [false, true],
        _ => [false; 2],
    }
}

/// Whether the ordinary picture in the hand is not drawn, because its class draws something else.
pub fn replaces(player: &Player) -> bool {
    !rows(TABLE, player.looks()[5]).is_empty()
}

/// What the eight items of `WORN` draw during `list`, one of the original's `Render...` steps.
pub fn worn_layers(list: &str, player: &Player, fig: Figure) -> Vec<Sprite<'static>> {
    let list = match list {
        "RenderBehind" => BEHIND,
        "RenderBackpack" => BACKPACK,
        "RenderShoes" => SHOES,
        "RenderShirt" => SHIRT,
        "RenderChestItem" => CHEST,
        "RenderInFront" => IN_FRONT,
        _ => return Vec::new(),
    };
    let motion = Motion::of(player);
    let pose = pose(motion);
    let mut out = Vec::new();
    for id in player.looks() {
        // The golem's stones stay where they are when the wearer turns.
        let left = motion.left && id != 10044;
        for row in rows(WORN, id).iter().filter(|row| row.1 == list && row.2 & pose != 0) {
            out.extend(row.3.iter().filter_map(|p| p.draw(fig, left, trailing(player), 0., [255; 4])));
        }
        if id == super::late_emitters::ROYAL_CLAM && !fig.shadow {
            out.extend(clam_glow(list, player, fig));
        }
    }
    out
}

/// The glow of the Royal Clam Cruiser while it stands still, over the shell and over the cannon.
fn clam_glow(list: u8, player: &Player, fig: Figure) -> Option<Sprite<'static>> {
    let piece = match list {
        BEHIND => p(11, 64, 64, 1, 0, &[(11, 3, 1)]).at(2., -18.),
        IN_FRONT => p(12, 32, 32, 2, 0, &[(25, 1, 1)]).at(-15., 14.),
        _ => return None,
    };
    let t = player.clothing_punches.clam as f32 / 5000.;
    let bright = ((t - 0.2) * 5.).clamp(0., 1.).min((1. - t) * 5.);
    piece.alpha((bright * 255.) as u8).draw(fig, player.facing_left, 0., 0., [255; 4])
}

/// The angle something loose hangs at, for a wearer who faces right: up to 45 degrees against
/// the way they move (5.43 `AvatarRenderData::GetAttachPointTargetAngle`). The original eases
/// towards it over about two seconds.
fn trailing(player: &Player) -> f32 {
    let [x, y] = player.velocity;
    if x == 0. {
        return if y > 0. { -45. } else { 0. };
    }
    let ahead = if player.facing_left { -x } else { x };
    ahead.atan2(-y).to_degrees().clamp(-45., 45.)
}

/// Whether the ordinary picture of the item in `slot` is not drawn because `WORN` has it.
pub fn worn_replaces(player: &Player, slot: usize) -> bool {
    let id = player.looks()[slot];
    // The robe's tassels and the golem's stones are added to the ordinary picture.
    !rows(WORN, id).is_empty() && !matches!(id, 5088 | 10044)
}

/// Like `clothing::classes::lift`, for items that are not in it: how far below its place the
/// whole wearer is drawn (negative is up). The three are added up.
pub fn lift(player: &Player, ms: u64) -> f32 {
    let worn = player.looks();
    let wave = ((ms % 1000) as f32 / 1000. * std::f32::consts::TAU).sin();
    let shoes = match worn[3] {
        7762 | 9134 => -3. - wave,
        10878 | 11904 => -2.,
        9648 | 12878 => -4.,
        11306 | 11308 => -14.,
        14048 | 14068 | 14070 => -17.,
        _ => 0.,
    };
    shoes + if worn[5] == 11006 { -5. } else { 0. }
}

/// The sheets item `id` needs besides its own.
pub fn sheets(id: u16) -> Vec<&'static str> {
    let mut all: Vec<_> =
        rows(TABLE, id).iter().chain(rows(WORN, id)).flat_map(|row| row.3).map(|p| SHEETS[p.sheet as usize]).collect();
    all.extend(aimed::sheets(id));
    all.extend(weapons::sheets(id));
    all.extend(super::kraken::SHEETS.into_iter().filter(|_| id == super::kraken::KRAKEN));
    all.extend(own_pictures::sheets(id));
    all.extend((id == super::mitt::MITT).then_some(super::mitt::SHEET));
    all.extend((id == super::rides::TREE_SWORD).then_some("game/particles6.rttex"));
    all.sort_unstable();
    all.dedup();
    all
}

#[rustfmt::skip]
static CURVES: &[Curve] = &[
    (200, &[(0, -7.), (25, -6.3), (50, -6.), (75, -6.3), (125, -7.7), (150, -8.), (175, -7.7), (200, -7.)]),
    (200, &[(0, -15.), (25, -14.3), (50, -14.), (75, -14.3), (125, -15.7), (150, -16.), (200, -15.)]),
    (200, &[(0, 25.), (25, 25.7), (50, 26.), (75, 25.7), (125, 24.3), (150, 24.), (175, 24.3), (200, 25.)]),
    (100, &[(0, -29.8), (100, -29.8)]),
    (3925, &[(0, -7.), (350, -10.5), (375, -11.6), (875, -17.1), (1175, -19.2), (1425, -19.9), (1675, -19.5), (1950, -17.8), (2175, -15.6), (2800, -8.6), (3000, -6.8), (3175, -5.8), (3375, -5.1), (3550, -5.2), (3725, -5.8), (3925, -7.)]),
    (100, &[(0, -90.), (100, -90.)]),
    (2000, &[(0, -11.6), (350, -15.6), (625, -18.2), (825, -19.4), (1050, -19.9), (1300, -19.5), (1600, -17.5), (1975, -13.7), (2000, -11.6)]),
    (400, &[(0, 24.), (25, 60.), (100, 202.), (125, 236.), (150, 253.), (175, 251.), (200, 230.), (225, 194.), (300, 52.), (325, 18.), (350, 1.), (375, 3.), (400, 24.)]),
    (400, &[(0, -9.), (50, -10.1), (100, -10.5), (150, -10.1), (275, -7.6), (325, -7.6), (400, -9.)]),
    (1975, &[(0, 31.), (150, 79.), (225, 108.), (250, 128.), (475, 211.), (600, 242.), (725, 255.), (825, 252.), (975, 225.), (1425, 61.), (1600, 14.), (1800, 2.), (1975, 31.)]),
    (2000, &[(0, 128.), (175, 195.), (325, 237.), (450, 254.), (575, 252.), (775, 211.), (1275, 31.), (1375, 10.), (1500, 0.), (1625, 10.), (1725, 31.), (2000, 128.)]),
    (2950, &[(0, 43.), (650, 203.), (875, 242.), (1050, 255.), (1200, 253.), (1450, 223.), (2325, 14.), (2500, 1.), (2650, 3.), (2950, 43.)]),
    (4000, &[(0, 18.), (250, 0.), (475, 14.), (750, 64.), (1400, 223.), (1700, 255.), (1850, 253.), (2100, 223.), (2750, 64.), (3025, 14.), (3250, 0.), (3475, 14.), (3700, 53.), (3975, 121.), (4000, 18.)]),
    (2000, &[(0, 18.), (250, 0.), (475, 14.), (750, 64.), (1400, 223.), (1700, 255.), (1975, 242.), (2000, 18.)]),
    (950, &[(0, 1.013), (275, 1.062), (725, 1.003), (950, 1.013)]),
    (400, &[(0, -15.), (50, -16.1), (100, -16.5), (150, -16.1), (275, -13.6), (325, -13.6), (400, -15.)]),
    (200, &[(0, 2.), (25, 3.4), (50, 4.), (75, 3.4), (125, 0.6), (150, 0.), (175, 0.6), (200, 2.)]),
    (2475, &[(0, 0.), (200, 0.), (700, 255.), (1700, 255.), (2200, 0.), (2475, 0.)]),
    (400, &[(0, -19.), (50, -20.1), (100, -20.5), (150, -20.1), (275, -17.6), (325, -17.6), (400, -19.)]),
    (500, &[(0, 16.), (50, 21.9), (75, 24.1), (100, 25.5), (125, 26.), (150, 25.5), (175, 24.1), (200, 21.9), (225, 19.1), (300, 10.1), (325, 7.9), (350, 6.5), (375, 6.), (400, 6.5), (425, 7.9), (450, 10.1), (500, 16.)]),
    (2000, &[(0, 127.), (175, 255.), (825, 255.), (875, 225.), (1100, 51.), (1900, 51.), (2000, 127.)]),
    (1575, &[(0, -12.7), (75, -12.), (175, -10.3), (425, -4.7), (525, -2.8), (625, -1.5), (725, -1.), (825, -1.5), (925, -2.8), (1075, -5.8), (1100, -7.), (1200, -9.3), (1350, -12.), (1450, -12.9), (1575, -12.7)]),
    (800, &[(0, 4.), (75, 8.4), (125, 10.7), (175, 11.8), (225, 11.8), (275, 10.7), (325, 8.4), (450, 0.9), (500, -1.7), (550, -3.4), (600, -4.), (650, -3.4), (700, -1.7), (750, 0.9), (800, 4.)]),
    (800, &[(0, -7.), (50, -16.2), (75, -20.3), (100, -24.), (125, -27.), (150, -29.2), (175, -30.5), (200, -31.), (225, -30.5), (250, -29.2), (275, -27.), (300, -24.), (325, -20.3), (350, -16.2), (425, -2.3), (475, 6.3), (500, 10.), (525, 13.), (550, 15.2), (575, 16.5), (600, 17.), (625, 16.5), (650, 15.2), (675, 13.), (700, 10.), (725, 6.3), (750, 2.2), (800, -7.)]),
    (800, &[(0, -24.), (50, -14.8), (75, -10.7), (100, -7.), (125, -4.), (150, -1.8), (175, -0.5), (200, 0.), (225, -0.5), (250, -1.8), (275, -4.), (300, -7.), (325, -10.7), (350, -14.8), (450, -33.2), (475, -37.3), (500, -41.), (525, -44.), (550, -46.2), (575, -47.5), (600, -48.), (625, -47.5), (650, -46.2), (675, -44.), (700, -41.), (725, -37.3), (750, -33.2), (800, -24.)]),
    (100, &[(0, 250.), (25, 0.), (50, 250.), (75, 0.), (100, 250.)]),
    (2500, &[(0, 0.), (525, 0.), (1025, 250.), (2025, 250.), (2475, 24.), (2500, 0.)]),
    (2000, &[(0, 0.), (525, 0.), (1025, 250.), (1975, 250.), (2000, 0.)]),
    (2000, &[(0, 127.), (175, 255.), (825, 255.), (875, 225.), (1125, 29.), (1175, 0.), (1825, 0.), (1875, 29.), (2000, 127.)]),
    (2475, &[(0, 59.), (300, 159.), (525, 220.), (675, 246.), (825, 255.), (975, 246.), (1125, 220.), (1700, 52.), (1925, 8.), (2050, 0.), (2225, 8.), (2475, 59.)]),
    (2000, &[(0, 127.), (325, 220.), (475, 246.), (625, 255.), (775, 246.), (925, 220.), (1500, 52.), (1725, 8.), (1975, 4.), (2000, 127.)]),
    (2500, &[(0, 0.), (525, 0.), (1025, 253.), (2025, 253.), (2475, 25.), (2500, 0.)]),
    (1200, &[(0, 127.), (175, 227.), (300, 254.), (375, 244.), (450, 216.), (725, 49.), (850, 4.), (925, 1.), (1000, 17.), (1075, 49.), (1200, 127.)]),
    (1975, &[(0, 30.), (150, 78.), (225, 107.), (250, 127.), (475, 210.), (600, 241.), (750, 255.), (900, 241.), (1025, 210.), (1425, 60.), (1600, 13.), (1800, 1.), (1975, 30.)]),
    (2000, &[(0, 127.), (275, 224.), (375, 245.), (500, 255.), (625, 245.), (725, 224.), (1225, 44.), (1425, 3.), (1550, 1.), (1675, 18.), (1825, 60.), (2000, 127.)]),
    (975, &[(0, 12.), (25, 0.), (50, 12.), (475, 229.), (500, 255.), (975, 12.)]),
    (1000, &[(0, 127.), (150, 230.), (250, 255.), (325, 241.), (375, 217.), (600, 52.), (675, 13.), (725, 1.), (775, 1.), (850, 24.), (1000, 127.)]),
    (2525, &[(0, 177.), (75, 254.), (325, 254.), (825, 0.), (2350, 0.), (2525, 177.)]),
    (2000, &[(0, 63.), (300, 255.), (1100, 255.), (1500, 0.), (1900, 0.), (2000, 63.)]),
    (100, &[(0, 0.), (25, 255.), (50, 0.), (75, 255.), (100, 0.)]),
    (1500, &[(0, -12.), (125, -12.5), (250, -12.87), (375, -13.), (500, -12.87), (625, -12.5), (750, -12.), (875, -11.5), (1000, -11.13), (1125, -11.), (1250, -11.13), (1375, -11.5), (1500, -12.)]),
    (1500, &[(0, -36.), (125, -37.), (250, -37.73), (375, -38.), (500, -37.73), (625, -37.), (750, -36.), (875, -35.), (1000, -34.27), (1125, -34.), (1250, -34.27), (1375, -35.), (1500, -36.)]),
    (1500, &[(0, -56.), (125, -56.5), (250, -56.87), (375, -57.), (500, -56.87), (625, -56.5), (750, -56.), (875, -55.5), (1000, -55.13), (1125, -55.), (1250, -55.13), (1375, -55.5), (1500, -56.)]),
    (3000, &[(0, 244.), (1975, 254.), (2000, 166.), (2125, 190.), (2425, 220.), (3000, 244.)]),
    (3000, &[(0, 202.), (575, 34.), (725, 8.), (850, 0.), (1025, 8.), (1175, 34.), (1750, 202.), (1975, 246.), (2000, 127.), (2325, 220.), (2550, 252.), (2775, 246.), (3000, 202.)]),
];

/// Item, step, poses, pictures. Sorted by item.
type Row = (u16, u8, u8, &'static [Piece]);
#[rustfmt::skip]
static TABLE: &[Row] = &[
    (6866, FRONT_OVER, 31, &[p(0, 32, 32, 5, 0, &[(0, 2, 1)]).at(-7., -14.).arm(0., -12.).turned(0., 0., 1.).flags(2)]),
    (6868, FRONT_OVER, 31, &[p(0, 32, 32, 5, 200, &[(1, 2, 1), (2, 2, 1)]).at(-7., -14.).arm(0., -12.).turned(0., 0., 1.).flags(2)]),
    (6870, FRONT_OVER, 31, &[p(0, 32, 32, 5, 200, &[(3, 2, 1), (4, 2, 1)]).at(-7., -14.).arm(0., -12.).turned(0., 0., 1.).flags(2)]),
    (6872, FRONT_OVER, 31, &[p(0, 32, 32, 5, 200, &[(5, 2, 1), (6, 2, 1)]).at(-7., -14.).arm(0., -12.).turned(0., 0., 1.).flags(2)]),
    (6874, BACK_UNDER, 27, &[p(0, 32, 32, 5, 0, &[(2, 3, 1)]).at(7., -20.).turned(0., 0., 7.).flags(2)]),
    (6874, FRONT_OVER, 31, &[p(0, 32, 32, 5, 200, &[(0, 3, 1), (1, 3, 1)]).at(-7., -14.).arm(0., -12.).turned(0., 0., 1.).flags(2)]),
    (6874, BACK_UNDER, 64, &[p(0, 32, 32, 5, 0, &[(2, 3, 1)]).at(7., -20.).turned(0., 0., 7.).flags(2)]),
    (6874, FRONT_OVER, 64, &[p(0, 32, 32, 5, 200, &[(0, 3, 1), (1, 3, 1)]).at(-7., -14.).arm(0., -12.).turned(0., 0., 1.).flags(2)]),
    (6876, BACK_UNDER, 27, &[p(0, 32, 32, 5, 0, &[(5, 3, 1)]).at(7., -20.).turned(0., 0., 7.).flags(2)]),
    (6876, FRONT_OVER, 31, &[p(0, 32, 32, 5, 200, &[(3, 3, 1), (4, 3, 1)]).at(-7., -14.).arm(0., -12.).turned(0., 0., 1.).flags(2)]),
    (6876, BACK_UNDER, 64, &[p(0, 32, 32, 5, 0, &[(5, 3, 1)]).at(7., -20.).turned(0., 0., 7.).flags(2)]),
    (6876, FRONT_OVER, 64, &[p(0, 32, 32, 5, 200, &[(3, 3, 1), (4, 3, 1)]).at(-7., -14.).arm(0., -12.).turned(0., 0., 1.).flags(2)]),
    (6878, BACK_UNDER, 27, &[p(0, 32, 32, 5, 0, &[(2, 4, 1)]).at(7., -20.).turned(0., 0., 7.).flags(2)]),
    (6878, FRONT_OVER, 31, &[p(0, 32, 32, 5, 200, &[(0, 4, 1), (1, 4, 1)]).at(-7., -14.).arm(0., -12.).turned(0., 0., 1.).flags(2)]),
    (6878, BACK_UNDER, 64, &[p(0, 32, 32, 5, 0, &[(2, 4, 1)]).at(7., -20.).turned(0., 0., 7.).flags(2)]),
    (6878, FRONT_OVER, 64, &[p(0, 32, 32, 5, 200, &[(0, 4, 1), (1, 4, 1)]).at(-7., -14.).arm(0., -12.).turned(0., 0., 1.).flags(2)]),
    (7044, FRONT_OVER, 31, &[p(0, 32, 32, 5, 200, &[(6, 1, 2), (7, 1, 1)]).at(-7., -14.).turned(0., 0., 1.).flags(2)]),
    (7098, FRONT_OVER, 31, &[p(0, 32, 32, 5, 200, &[(6, 4, 2), (7, 4, 1)]).at(-7., -14.).turned(0., 0., 1.).flags(2)]),
    (7406, FRONT_UNDER, 27, &[p(1, 32, 32, 5, 0, &[(0, 0, 1)]).at(-7., -14.).arm(9., -3.).turned(0., 0., 1.).flags(34)]),
    (7406, FRONT_UNDER, 4, &[p(1, 32, 32, 5, 100, &[(0, 0, 1), (1, 0, 1)]).at(0., -14.).arm(9., -3.).turned(0., 0., 1.).flags(34).moves(&[(0, 0)])]),
    (8418, FRONT_OVER, 31, &[p(2, 32, 32, 5, 0, &[(9, 7, 1)]).at(-7., -14.).turned(0., 0., 1.).flags(2)]),
    (8418, IN_FRONT, 31, &[p(2, 32, 32, 5, 0, &[(9, 7, 1)]).at(-7., -14.).turned(0., 0., 1.).flags(2)]),
    (8432, FRONT_UNDER, 27, &[p(3, 64, 32, 5, 0, &[(0, 3, 1)]).at(-15., -20.).arm(9., -3.).turned(0., 0., 1.).flags(34)]),
    (8432, FRONT_UNDER, 4, &[p(3, 64, 32, 5, 0, &[(1, 3, 1)]).at(0., -20.).arm(9., -3.).turned(0., 0., 1.).flags(34).moves(&[(0, 1)])]),
    (8434, FRONT_UNDER, 27, &[p(3, 64, 32, 5, 0, &[(2, 3, 1)]).at(-15., -20.).arm(9., -3.).turned(0., 0., 1.).flags(34)]),
    (8434, FRONT_UNDER, 4, &[p(3, 64, 32, 5, 0, &[(3, 3, 1)]).at(0., -20.).arm(9., -3.).turned(0., 0., 1.).flags(34).moves(&[(0, 1)])]),
    (8436, FRONT_UNDER, 27, &[p(3, 64, 32, 5, 0, &[(0, 4, 1)]).at(-15., -20.).arm(9., -3.).turned(0., 0., 1.).flags(34)]),
    (8436, FRONT_UNDER, 4, &[p(3, 64, 32, 5, 0, &[(1, 4, 1)]).at(0., -20.).arm(9., -3.).turned(0., 0., 1.).flags(34).moves(&[(0, 1)])]),
    (8438, FRONT_UNDER, 27, &[p(3, 64, 32, 5, 0, &[(2, 4, 1)]).at(-15., -20.).arm(9., -3.).turned(0., 0., 1.).flags(34)]),
    (8438, FRONT_UNDER, 4, &[p(3, 64, 32, 5, 0, &[(3, 4, 1)]).at(0., -20.).arm(9., -3.).turned(0., 0., 1.).flags(34).moves(&[(0, 1)])]),
    (8910, FRONT_UNDER, 27, &[p(2, 32, 32, 5, 0, &[(27, 11, 1)]).at(-7., -14.).arm(9., -3.).turned(0., 0., 1.).flags(34)]),
    (8910, FRONT_UNDER, 4, &[p(2, 32, 32, 5, 0, &[(27, 11, 1)]).at(0., -14.).arm(9., -3.).turned(0., 0., 1.).flags(34).moves(&[(0, 0)])]),
    (8950, FRONT_UNDER, 27, &[p(3, 64, 32, 5, 0, &[(0, 6, 1)]).at(-7., -12.).arm(3., -11.).turned(0., 0., 1.).flags(34)]),
    (8950, FRONT_UNDER, 4, &[p(3, 64, 32, 1, 0, &[(0, 6, 1)]).at(0., -12.).arm(6., -20.).turned(90., -32., 1.).flags(34).moves(&[(0, 2)])]),
    (9116, FRONT_OVER, 1, &[p(4, 64, 32, 1, 0, &[(0, 1, 1)]).at(-7., -14.).arm(0., 8.).turned(0., 0., 1.).flags(2)]),
    (9116, FRONT_OVER, 30, &[p(4, 64, 32, 1, 50, &[(3, 1, 1), (4, 1, 1), (5, 1, 1), (6, 1, 1), (3, 1, 1), (4, 1, 1), (3, 1, 1), (4, 1, 1), (3, 1, 1), (4, 1, 1), (5, 1, 1), (6, 1, 1), (5, 1, 1), (3, 1, 1), (4, 1, 1)]).at(-7., -14.).arm(0., 8.).turned(0., 0., 1.).flags(2)]),
    (9118, FRONT_OVER, 1, &[p(4, 64, 32, 1, 0, &[(0, 2, 1)]).at(-7., -14.).arm(0., 8.).turned(0., 0., 1.).flags(2)]),
    (9118, FRONT_OVER, 30, &[p(4, 64, 32, 1, 50, &[(3, 2, 1), (4, 2, 1), (5, 2, 1), (6, 2, 1), (3, 2, 1), (4, 2, 1), (3, 2, 1), (4, 2, 1), (3, 2, 1), (4, 2, 1), (5, 2, 1), (6, 2, 1), (5, 2, 1), (3, 2, 1), (4, 2, 1)]).at(-7., -14.).arm(0., 8.).turned(0., 0., 1.).flags(2)]),
    (9120, FRONT_OVER, 1, &[p(4, 64, 32, 1, 0, &[(0, 3, 1)]).at(-7., -14.).arm(0., 8.).turned(0., 0., 1.).flags(2)]),
    (9120, FRONT_OVER, 30, &[p(4, 64, 32, 1, 50, &[(3, 3, 1), (4, 3, 1), (5, 3, 1), (6, 3, 1), (3, 3, 1), (4, 3, 1), (3, 3, 1), (4, 3, 1), (3, 3, 1), (4, 3, 1), (5, 3, 1), (6, 3, 1), (5, 3, 1), (3, 3, 1), (4, 3, 1)]).at(-7., -14.).arm(0., 8.).turned(0., 0., 1.).flags(2)]),
    (9122, FRONT_OVER, 1, &[p(4, 64, 32, 1, 0, &[(0, 4, 1)]).at(-7., -14.).arm(0., 8.).turned(0., 0., 1.).flags(2)]),
    (9122, FRONT_OVER, 30, &[p(4, 64, 32, 1, 50, &[(3, 4, 1), (4, 4, 1), (5, 4, 1), (6, 4, 1), (3, 4, 1), (4, 4, 1), (3, 4, 1), (4, 4, 1), (3, 4, 1), (4, 4, 1), (5, 4, 1), (6, 4, 1), (5, 4, 1), (3, 4, 1), (4, 4, 1)]).at(-7., -14.).arm(0., 8.).turned(0., 0., 1.).flags(2)]),
    (9378, BEHIND, 31, &[p(2, 32, 32, 2, 200, &[(17, 17, 1), (18, 17, 1), (19, 17, 1), (20, 17, 1)]).at(0., 0.)]),
    (9378, BACK_OVER, 27, &[p(2, 32, 32, 5, 50, &[(14, 17, 1), (15, 17, 1), (16, 17, 1)]).at(8., -14.).turned(0., 0., 1.).flags(2)]),
    (9378, FRONT_OVER, 31, &[p(2, 32, 32, 5, 50, &[(14, 17, 1), (15, 17, 1), (16, 17, 1)]).at(-7., -14.).turned(0., 0., 1.).flags(2)]),
    (9378, BEHIND, 64, &[p(2, 32, 32, 2, 200, &[(17, 17, 1), (18, 17, 1), (19, 17, 1), (20, 17, 1)]).at(0., 0.)]),
    (9378, BACK_OVER, 64, &[p(2, 32, 32, 5, 50, &[(14, 17, 1), (15, 17, 1), (16, 17, 1)]).at(8., -14.).turned(0., 0., 1.).flags(2)]),
    (9378, FRONT_OVER, 64, &[p(2, 32, 32, 5, 50, &[(14, 17, 1), (15, 17, 1), (16, 17, 1)]).at(-7., -14.).turned(0., 0., 1.).flags(2)]),
    (9410, IN_FRONT, 1, &[p(4, 64, 32, 1, 25, &[(2, 5, 5), (3, 5, 22), (2, 5, 5), (1, 5, 5), (0, 5, 22), (1, 5, 5), (2, 5, 5), (3, 5, 22), (2, 5, 5), (1, 5, 5), (0, 5, 21), (1, 5, 6), (2, 5, 5), (3, 5, 21), (2, 5, 6), (1, 5, 5), (0, 5, 22), (1, 5, 5), (2, 5, 5), (3, 5, 22), (2, 5, 5), (1, 5, 5), (0, 5, 22), (1, 5, 5), (2, 5, 5), (3, 5, 22), (2, 5, 5), (1, 5, 5), (0, 5, 22), (1, 5, 5)]).at(0., 0.).turned(0., -16., 0.).moves(&[(0, 3), (1, 4), (5, 5)])]),
    (9410, IN_FRONT, 2, &[p(4, 64, 32, 1, 25, &[(2, 5, 5), (3, 5, 22), (2, 5, 5), (1, 5, 5), (0, 5, 22), (1, 5, 5)]).at(0., 0.).turned(0., -16., 0.).moves(&[(0, 3), (1, 4), (5, 5)])]),
    (9410, IN_FRONT, 4, &[p(4, 64, 32, 1, 25, &[(2, 5, 5), (3, 5, 22), (2, 5, 5), (1, 5, 5), (0, 5, 22), (1, 5, 5)]).at(55., -5.).turned(-90., -16., 0.)]),
    (9410, IN_FRONT, 24, &[p(4, 64, 32, 1, 25, &[(2, 5, 5), (3, 5, 22), (2, 5, 5), (1, 5, 5), (0, 5, 22), (1, 5, 5)]).at(0., 0.).turned(0., -16., 0.).moves(&[(0, 3), (1, 6), (5, 5)])]),
    (9450, FRONT_UNDER, 27, &[p(2, 32, 32, 5, 0, &[(30, 17, 1)]).at(-7., -14.).arm(9., -3.).turned(0., 0., 1.).flags(34)]),
    (9450, FRONT_UNDER, 4, &[p(2, 32, 32, 5, 100, &[(30, 17, 1), (31, 17, 1)]).at(0., -14.).arm(9., -3.).turned(0., 0., 1.).flags(34).moves(&[(0, 0)])]),
    (9606, FRONT_UNDER, 3, &[p(4, 64, 32, 1, 400, &[(4, 5, 1), (5, 5, 1)]).at(-11., -8.).flags(1), p(4, 64, 32, 1, 400, &[(4, 5, 1), (5, 5, 1)]).at(-11., -8.).alpha(0).flags(1).moves(&[(4, 7)])]),
    (9606, FRONT_UNDER, 4, &[p(4, 64, 32, 1, 400, &[(4, 5, 1), (5, 5, 1)]).at(-7.5, -20.).turned(-180., 0., 6.).flags(2)]),
    (9606, FRONT_UNDER, 24, &[p(4, 64, 32, 1, 400, &[(4, 5, 1), (5, 5, 1)]).at(-11., -8.).turned(0., 3., -7.).flags(3), p(4, 64, 32, 1, 400, &[(4, 5, 1), (5, 5, 1)]).at(-11., -8.).alpha(0).turned(0., 3., -7.).flags(3).moves(&[(4, 7)])]),
    (9618, FRONT_UNDER, 31, &[p(2, 32, 32, 2, 0, &[(20, 18, 1)]).at(2., 0.).turned(1., 0., 1.)]),
    (9620, BACK_OVER, 27, &[p(2, 32, 32, 5, 0, &[(19, 18, 1)]).at(7., -20.).arm(0., 8.).turned(0., 0., 7.).flags(2)]),
    (9716, FRONT_OVER, 27, &[p(4, 64, 32, 5, 0, &[(5, 0, 1)]).at(-7., -22.).turned(0., 0., 8.).flags(2)]),
    (9716, FRONT_OVER, 4, &[p(4, 64, 32, 5, 0, &[(6, 0, 1)]).at(-7., -22.).turned(0., 0., 8.).flags(2)]),
    (9738, FRONT_OVER, 27, &[p(4, 64, 32, 5, 0, &[(0, 0, 1)]).at(-7., -22.).turned(0., 0., 8.).flags(2)]),
    (9738, FRONT_OVER, 4, &[p(4, 64, 32, 5, 0, &[(4, 8, 1)]).at(-7., -22.).turned(0., 0., 8.).flags(2)]),
    (10186, FRONT_UNDER, 24, &[p(4, 64, 32, 5, 400, &[(2, 12, 1), (3, 12, 1)]).at(-23., -19.).arm(0., 8.).turned(-90., 0., 1.)]),
    (10186, FRONT_OVER, 7, &[p(4, 64, 32, 5, 1000, &[(0, 12, 1), (1, 12, 1)]).at(-7., -12.).arm(2.5, -11.).turned(0., 0., 1.).flags(2)]),
    (10250, FRONT_OVER, 31, &[p(2, 32, 32, 5, 0, &[(3, 28, 1)]).at(-7., -14.).turned(0., 0., 1.).flags(2)]),
    (10278, FRONT_OVER, 31, &[p(2, 32, 32, 5, 100, &[(4, 30, 1), (5, 30, 1), (6, 30, 1), (7, 30, 1), (8, 30, 1), (9, 30, 1)]).at(-7., -14.).turned(0., 0., 1.).flags(2)]),
    (10292, FRONT_OVER, 27, &[p(2, 32, 32, 5, 0, &[(9, 26, 1)]).at(-7., -14.).turned(0., 0., 1.).flags(2)]),
    (10292, FRONT_OVER, 4, &[p(2, 32, 32, 5, 25, &[(11, 26, 1), (9, 26, 2), (12, 26, 1), (11, 26, 1), (10, 26, 1), (9, 26, 4), (12, 26, 2), (9, 26, 4), (10, 26, 1), (11, 26, 1), (12, 26, 1), (9, 26, 2), (10, 26, 1), (12, 26, 1), (9, 26, 1), (10, 26, 1), (12, 26, 1), (9, 26, 1), (11, 26, 1), (9, 26, 1), (11, 26, 1), (9, 26, 1), (11, 26, 1), (9, 26, 1), (12, 26, 1), (10, 26, 1), (9, 26, 1), (11, 26, 1), (10, 26, 1), (9, 26, 1), (12, 26, 1), (10, 26, 1), (9, 26, 2), (12, 26, 2), (11, 26, 1), (10, 26, 8), (11, 26, 1), (12, 26, 2), (9, 26, 2), (10, 26, 1), (12, 26, 1), (9, 26, 1), (10, 26, 1), (11, 26, 1), (9, 26, 1), (10, 26, 1), (12, 26, 1), (9, 26, 1), (11, 26, 1), (9, 26, 1), (11, 26, 1), (9, 26, 1), (11, 26, 1), (9, 26, 1), (12, 26, 1), (10, 26, 1), (9, 26, 1), (12, 26, 1), (11, 26, 1), (9, 26, 2), (12, 26, 1), (11, 26, 1), (10, 26, 1), (9, 26, 4), (12, 26, 4), (9, 26, 4), (10, 26, 1), (11, 26, 1), (12, 26, 1), (9, 26, 2), (11, 26, 1), (12, 26, 1), (9, 26, 1), (10, 26, 1), (12, 26, 1), (9, 26, 1), (11, 26, 1), (9, 26, 1), (11, 26, 1), (9, 26, 1), (11, 26, 1), (9, 26, 1), (12, 26, 1), (10, 26, 1), (9, 26, 1), (11, 26, 1), (9, 26, 2), (12, 26, 1), (10, 26, 1), (9, 26, 2), (12, 26, 2), (11, 26, 2), (10, 26, 6), (11, 26, 2), (12, 26, 2), (9, 26, 2), (10, 26, 1), (12, 26, 1), (9, 26, 2), (11, 26, 1), (9, 26, 1), (10, 26, 1), (12, 26, 1), (9, 26, 1), (11, 26, 1), (9, 26, 1), (11, 26, 1), (9, 26, 1), (11, 26, 1), (9, 26, 1), (12, 26, 1), (10, 26, 1), (9, 26, 1), (12, 26, 1)]).at(-7., -14.).turned(0., 0., 1.).flags(2)]),
    (10402, FRONT_OVER, 31, &[p(4, 64, 32, 1, 0, &[(4, 12, 1)]).at(-7., -14.).arm(0., 8.).turned(0., 0., 1.).flags(2), p(4, 64, 32, 1, 500, &[(5, 12, 1), (6, 12, 1)]).at(-7., -14.).arm(0., 8.).flags(2)]),
    (10494, FRONT_OVER, 31, &[p(2, 32, 32, 5, 0, &[(17, 31, 1)]).at(-7., -14.).turned(0., 0., 1.).flags(2)]),
    (10494, HAT, 31, &[p(2, 32, 32, 2, 0, &[(18, 31, 1)]).at(-1., 0.)]),
    (10494, HAT, 32, &[p(2, 32, 32, 2, 0, &[(18, 31, 1)]).at(-1., 0.)]),
    (10626, FRONT_UNDER, 1, &[p(4, 64, 32, 1, 0, &[(7, 13, 1)]).at(-7., -8.)]),
    (10626, FRONT_UNDER, 2, &[p(4, 64, 32, 1, 0, &[(7, 13, 1)]).at(-11., 0.).moves(&[(1, 8)])]),
    (10626, FRONT_UNDER, 28, &[p(4, 64, 32, 1, 0, &[(7, 13, 1)]).at(-7., -14.).arm(0., 8.).turned(0., 0., 1.).flags(2)]),
    (10670, FRONT_OVER, 31, &[p(1, 32, 32, 5, 200, &[(0, 3, 1), (1, 3, 1), (2, 3, 1), (3, 3, 1)]).at(-7., -14.).turned(0., 0., 1.).flags(2)]),
    (10694, FRONT_OVER, 3, &[p(5, 32, 32, 5, 0, &[(14, 3, 1)]).at(-11., -37.), p(5, 32, 32, 5, 0, &[(15, 3, 1)]).at(-11., -37.).alpha(0).moves(&[(4, 9)])]),
    (10694, FRONT_OVER, 4, &[p(5, 32, 32, 5, 0, &[(14, 4, 1)]).at(-11., -37.), p(5, 32, 32, 5, 0, &[(15, 4, 1)]).at(-11., -37.).alpha(0).moves(&[(4, 9)])]),
    (10694, FRONT_OVER, 24, &[p(5, 32, 32, 5, 0, &[(14, 3, 1)]).at(-11., -37.), p(5, 32, 32, 5, 0, &[(15, 3, 1)]).at(-11., -37.).alpha(0).moves(&[(4, 10)])]),
    (10714, FRONT_OVER, 7, &[p(1, 32, 32, 5, 1000, &[(4, 3, 1), (5, 3, 1), (6, 3, 1)]).at(-7., -14.).arm(0., -12.).turned(0., 0., 1.).flags(2)]),
    (10714, FRONT_OVER, 24, &[p(1, 32, 32, 5, 1000, &[(6, 3, 1), (4, 3, 1)]).at(-7., -14.).arm(0., -12.).turned(0., 0., 1.).flags(2)]),
    (10724, FRONT_UNDER, 3, &[p(1, 32, 32, 5, 0, &[(7, 3, 1)]).at(-7., -14.).turned(0., 0., 1.).flags(2), p(1, 32, 32, 5, 0, &[(7, 2, 1)]).at(-7., -14.).alpha(0).turned(0., 0., 1.).flags(2).moves(&[(4, 11)])]),
    (10724, FRONT_UNDER, 4, &[p(1, 32, 32, 5, 0, &[(7, 3, 1)]).at(3., -22.).flags(1), p(1, 32, 32, 5, 0, &[(7, 2, 1)]).at(3., -22.).alpha(0).flags(1).moves(&[(4, 12)])]),
    (10724, FRONT_UNDER, 24, &[p(1, 32, 32, 5, 0, &[(7, 3, 1)]).at(-7., -14.).turned(0., 0., 1.).flags(2), p(1, 32, 32, 5, 0, &[(7, 2, 1)]).at(-7., -14.).alpha(0).turned(0., 0., 1.).flags(2).moves(&[(4, 13)])]),
    (10816, FRONT_UNDER, 31, &[p(6, 32, 32, 5, 0, &[(20, 0, 1)]).at(-6.5, -13.).arm(1., 0.).turned(0., 0., 1.).flags(2)]),
    (10886, FRONT_OVER, 31, &[p(6, 32, 32, 5, 0, &[(24, 0, 1)]).at(-6.5, -13.5).scale(0., 0.).rgb(63, 63, 63).alpha(127).turned(0., 0., 1.).flags(2).moves(&[(2, 14), (3, 14)]), p(6, 32, 32, 5, 0, &[(24, 0, 1)]).at(-7.5, -13.5).scale(0., 0.).rgb(63, 63, 63).alpha(127).turned(0., 0., 1.).flags(2).moves(&[(2, 14), (3, 14)]), p(6, 32, 32, 5, 0, &[(24, 0, 1)]).at(-7.5, -14.5).scale(0., 0.).rgb(63, 63, 63).alpha(127).turned(0., 0., 1.).flags(2).moves(&[(2, 14), (3, 14)]), p(6, 32, 32, 5, 0, &[(24, 0, 1)]).at(-6.5, -14.5).scale(0., 0.).rgb(63, 63, 63).alpha(127).turned(0., 0., 1.).flags(2).moves(&[(2, 14), (3, 14)]), p(6, 32, 32, 5, 0, &[(24, 0, 1)]).at(-7., -14.).turned(0., 0., 1.).flags(2)]),
    (10922, FRONT_OVER, 7, &[p(4, 64, 32, 1, 0, &[(0, 15, 1)]).at(-7., -14.).arm(0., 8.).turned(0., 0., 1.).flags(2), p(4, 64, 32, 1, 0, &[(1, 15, 1)]).at(-7., -14.).arm(0., 8.).alpha(0).turned(0., 0., 1.).flags(2).moves(&[(4, 9)])]),
    (10922, FRONT_OVER, 24, &[p(4, 64, 32, 1, 0, &[(0, 15, 1)]).at(-7., -14.).arm(0., 8.).turned(0., 0., 1.).flags(2), p(4, 64, 32, 1, 0, &[(1, 15, 1)]).at(-7., -14.).arm(0., 8.).alpha(0).turned(0., 0., 1.).flags(2).moves(&[(4, 10)])]),
    (10952, FRONT_OVER, 31, &[p(6, 32, 32, 5, 0, &[(11, 1, 1)]).at(-6., -12.5).turned(0., 0., 1.).flags(2)]),
    (10954, FRONT_OVER, 31, &[p(6, 32, 32, 5, 0, &[(11, 2, 1)]).at(-7., -14.).arm(0., 2.).turned(0., 0., 1.).flags(2)]),
    (10956, FRONT_OVER, 31, &[p(6, 32, 32, 5, 0, &[(14, 2, 1)]).at(-6., -12.5).turned(0., 0., 1.).flags(2)]),
    (10958, FRONT_UNDER, 25, &[p(6, 32, 32, 5, 0, &[(14, 8, 1)]).at(1., -15.)]),
    (10958, FRONT_UNDER, 2, &[p(6, 32, 32, 5, 0, &[(14, 8, 1)]).at(1., 0.).moves(&[(1, 15)])]),
    (10958, FRONT_UNDER, 4, &[p(6, 32, 32, 5, 0, &[(14, 8, 1)]).at(0., -15.).moves(&[(0, 16)])]),
    (10960, BACK_OVER, 27, &[p(6, 32, 32, 5, 0, &[(14, 3, 1)]).at(8., -14.).turned(0., 0., 1.).flags(2)]),
    (10960, FRONT_OVER, 31, &[p(6, 32, 32, 5, 0, &[(13, 3, 1)]).at(-6., -15.5).turned(0., 0., 1.).flags(2)]),
    (10960, BACK_OVER, 64, &[p(6, 32, 32, 5, 0, &[(14, 3, 1)]).at(8., -14.).turned(0., 0., 1.).flags(2)]),
    (10960, FRONT_OVER, 64, &[p(6, 32, 32, 5, 0, &[(13, 3, 1)]).at(-6., -15.5).turned(0., 0., 1.).flags(2)]),
    (10994, FRONT_OVER, 27, &[p(6, 32, 32, 5, 0, &[(13, 1, 1)]).at(-7., -14.).turned(0., 0., 1.).flags(2)]),
    (10994, FRONT_OVER, 4, &[p(6, 32, 32, 5, 0, &[(13, 1, 1)]).at(-7., -14.).turned(0., 0., 1.).flags(2), p(6, 32, 32, 5, 0, &[(14, 1, 1)]).at(-7., -14.).alpha(0).turned(0., 0., 1.).flags(2).moves(&[(4, 17)])]),
    (10996, FRONT_OVER, 27, &[p(6, 32, 32, 5, 0, &[(15, 1, 1)]).at(-7., -14.).turned(0., 0., 1.).flags(2)]),
    (10996, FRONT_OVER, 4, &[p(6, 32, 32, 5, 0, &[(15, 1, 1)]).at(-7., -14.).turned(0., 0., 1.).flags(2), p(6, 32, 32, 5, 0, &[(16, 1, 1)]).at(-7., -14.).alpha(0).turned(0., 0., 1.).flags(2).moves(&[(4, 17)])]),
    (11006, FRONT_UNDER, 31, &[p(7, 64, 64, 1, 0, &[(0, 3, 1)]).at(0., -22.5)]),
    (11052, BACK_OVER, 27, &[p(6, 32, 32, 5, 0, &[(24, 4, 1)]).at(8., -14.).arm(0., 1.).turned(0., 0., 1.).flags(2)]),
    (11052, FRONT_UNDER, 27, &[p(6, 32, 32, 5, 0, &[(26, 4, 1)]).at(2., -25.).turned(1., 0., 1.)]),
    (11052, FRONT_UNDER, 4, &[p(6, 32, 32, 5, 0, &[(27, 4, 1)]).at(2., -25.).turned(1., 0., 1.)]),
    (11052, FRONT_OVER, 31, &[p(6, 32, 32, 5, 0, &[(24, 4, 1)]).at(-7., -14.).arm(0., 1.).turned(0., 0., 1.).flags(2)]),
    (11052, BACK_OVER, 64, &[p(6, 32, 32, 5, 0, &[(24, 4, 1)]).at(8., -14.).arm(0., 1.).turned(0., 0., 1.).flags(2)]),
    (11052, FRONT_UNDER, 64, &[p(6, 32, 32, 5, 0, &[(27, 4, 1)]).at(2., -25.).turned(1., 0., 1.)]),
    (11052, FRONT_OVER, 64, &[p(6, 32, 32, 5, 0, &[(24, 4, 1)]).at(-7., -14.).arm(0., 1.).turned(0., 0., 1.).flags(2)]),
    (11076, FRONT_OVER, 27, &[p(4, 64, 32, 1, 0, &[(2, 15, 1)]).at(-7., -14.).arm(0., 8.).turned(0., 0., 1.).flags(2)]),
    (11076, FRONT_OVER, 4, &[p(4, 64, 32, 1, 0, &[(4, 15, 1)]).at(-7., -14.).arm(0., 8.).turned(0., 0., 1.).flags(2)]),
    (11084, FRONT_OVER, 27, &[p(4, 64, 32, 1, 0, &[(6, 15, 1)]).at(-7., -14.).arm(0., 8.).turned(0., 0., 1.).flags(2)]),
    (11084, FRONT_OVER, 4, &[p(4, 64, 32, 1, 0, &[(7, 15, 1)]).at(-7., -14.).arm(0., 8.).turned(0., 0., 1.).flags(2)]),
    (11118, BEHIND, 27, &[p(8, 64, 64, 1, 0, &[(0, 1, 1)]).at(0., -32.)]),
    (11118, BEHIND, 4, &[p(8, 64, 64, 1, 0, &[(2, 1, 1)]).at(0., -32.)]),
    (11118, FRONT_UNDER, 27, &[p(9, 32, 32, 1, 0, &[(11, 3, 1)]).at(1., -15.)]),
    (11118, FRONT_UNDER, 4, &[p(9, 32, 32, 1, 0, &[(11, 3, 1)]).at(1., -15.), p(10, 64, 32, 1, 0, &[(0, 0, 1)]).at(-7., -14.).arm(0., 8.).turned(0., 0., 1.).flags(2)]),
    (11120, FRONT_OVER, 3, &[p(10, 64, 32, 1, 0, &[(1, 0, 1)]).at(-7., -14.).arm(0., 8.).turned(0., 0., 1.).flags(2), p(10, 64, 32, 1, 0, &[(2, 0, 1)]).at(-7., -14.).arm(0., 8.).alpha(0).turned(0., 0., 1.).flags(2).moves(&[(4, 11)])]),
    (11120, FRONT_OVER, 4, &[p(10, 64, 32, 1, 0, &[(1, 0, 1)]).at(-7., -14.).arm(0., 8.).turned(0., 0., 1.).flags(2), p(10, 64, 32, 1, 0, &[(2, 0, 1)]).at(-7., -14.).arm(0., 8.).alpha(0).turned(0., 0., 1.).flags(2).moves(&[(4, 12)])]),
    (11120, FRONT_OVER, 24, &[p(10, 64, 32, 1, 0, &[(1, 0, 1)]).at(-7., -14.).arm(0., 8.).turned(0., 0., 1.).flags(2), p(10, 64, 32, 1, 0, &[(2, 0, 1)]).at(-7., -14.).arm(0., 8.).alpha(0).turned(0., 0., 1.).flags(2).moves(&[(4, 13)])]),
    (11158, FRONT_OVER, 31, &[p(9, 32, 32, 1, 0, &[(13, 6, 1)]).at(-7., -14.).arm(0., 7.).scale(0.6, 0.6).flags(4)]),
    (11240, FRONT_UNDER, 27, &[p(6, 32, 32, 5, 0, &[(18, 7, 1)]).at(-7., -14.).arm(6.83, 4.62).turned(20., 0., 1.).flags(34)]),
    (11240, FRONT_UNDER, 4, &[p(6, 32, 32, 5, 100, &[(18, 7, 1), (19, 7, 1)]).at(0., -14.).arm(6.83, 4.62).turned(20., 0., 1.).flags(34).moves(&[(0, 0)])]),
    (11248, FRONT_UNDER, 31, &[p(6, 32, 32, 5, 0, &[(20, 7, 1)]).at(-7., -14.).turned(0., 0., 1.).flags(2)]),
    (11292, FRONT_OVER, 7, &[p(10, 64, 32, 1, 0, &[(0, 1, 1)]).at(-7., -14.).arm(0., 8.).turned(0., 0., 1.).flags(2)]),
    (11292, FRONT_OVER, 24, &[p(10, 64, 32, 1, 100, &[(2, 1, 1), (3, 1, 1), (4, 1, 1), (5, 1, 1), (6, 1, 1)]).at(-7., -12.).arm(3., 14.).turned(90., 0., 0.).flags(10)]),
    (11292, FRONT_OVER, 32, &[p(10, 64, 32, 1, 100, &[(2, 1, 1), (3, 1, 1), (4, 1, 1), (5, 1, 1), (6, 1, 1)]).at(-4.3, -16.77).arm(4.58, -0.12).turned(130., 0., 0.).flags(8)]),
    (11312, FRONT_UNDER, 1, &[p(4, 64, 32, 1, 0, &[(7, 14, 1)]).at(1., -18.).arm(1.39, 7.88).turned(-10., 0., 1.).flags(2)]),
    (11312, FRONT_UNDER, 2, &[p(4, 64, 32, 1, 0, &[(7, 14, 1)]).at(1., 0.).arm(1.39, 7.88).turned(-10., 0., 1.).flags(2).moves(&[(1, 18)])]),
    (11312, FRONT_UNDER, 28, &[p(4, 64, 32, 1, 0, &[(7, 14, 1)]).at(-7., -14.).arm(0., 8.).turned(0., 0., 1.).flags(2)]),
    (11316, FRONT_OVER, 27, &[p(10, 64, 32, 1, 0, &[(0, 2, 1)]).at(-7., -14.).arm(0., 8.).turned(0., 0., 1.).flags(2)]),
    (11316, FRONT_OVER, 4, &[p(10, 64, 32, 1, 100, &[(2, 2, 1), (3, 2, 1), (4, 2, 1), (5, 2, 1), (6, 2, 1), (7, 2, 1)]).at(1., -14.).turned(-90., 0., 1.)]),
    (11326, FRONT_UNDER, 31, &[p(11, 64, 64, 2, 0, &[(2, 2, 1)]).at(0., 12.)]),
    (11326, FRONT_OVER, 31, &[p(6, 32, 32, 5, 0, &[(0, 5, 1)]).at(-7., -14.).turned(0., 0., 1.).flags(2)]),
    (11354, FRONT_OVER, 31, &[p(6, 32, 32, 5, 0, &[(6, 5, 1)]).at(-7., -14.).arm(0., 3.).turned(0., 0., 1.).flags(2)]),
    (11358, FRONT_OVER, 5, &[p(6, 32, 32, 5, 0, &[(5, 5, 1)]).at(-7., -14.).turned(0., 0., 1.).flags(2), p(12, 32, 32, 1, 0, &[(24, 4, 1)]).at(16., 4.).flags(4)]),
    (11358, FRONT_OVER, 2, &[p(6, 32, 32, 5, 0, &[(5, 5, 1)]).at(-7., -14.).turned(0., 0., 1.).flags(2), p(12, 32, 32, 1, 0, &[(24, 4, 1)]).at(0., 4.).flags(4).moves(&[(0, 19)])]),
    (11358, FRONT_OVER, 24, &[p(6, 32, 32, 5, 0, &[(5, 5, 1)]).at(-7., -14.).turned(0., 0., 1.).flags(2)]),
    (11358, FRONT_OVER, 32, &[p(6, 32, 32, 5, 0, &[(5, 5, 1)]).at(-7., -14.).turned(0., 0., 1.).flags(2)]),
    (11380, FRONT_OVER, 31, &[p(6, 32, 32, 5, 200, &[(0, 7, 2), (1, 7, 1), (2, 7, 1), (3, 7, 1)]).at(-7., -14.).turned(0., 0., 1.).flags(2)]),
    (11438, FRONT_OVER, 3, &[p(6, 32, 32, 5, 50, &[(16, 8, 40), (19, 8, 1), (18, 8, 1), (17, 8, 1), (16, 8, 10), (17, 8, 1), (19, 8, 1), (16, 8, 20), (18, 8, 1)]).at(-7., -14.).turned(0., 0., 1.).flags(2)]),
    (11438, FRONT_OVER, 4, &[p(6, 32, 32, 5, 50, &[(19, 8, 1), (18, 8, 1), (17, 8, 1), (16, 8, 10), (17, 8, 1), (19, 8, 1), (16, 8, 20), (18, 8, 1), (16, 8, 24)]).at(-7., -14.).turned(0., 0., 1.).flags(2)]),
    (11438, FRONT_OVER, 24, &[p(6, 32, 32, 5, 50, &[(19, 8, 1), (18, 8, 1), (17, 8, 1), (16, 8, 10), (17, 8, 1), (19, 8, 1), (16, 8, 20)]).at(-7., -14.).turned(0., 0., 1.).flags(2)]),
    (11440, FRONT_UNDER, 31, &[p(10, 64, 32, 1, 0, &[(3, 0, 1)]).at(-6., -12.).flags(2), p(10, 64, 32, 1, 0, &[(4, 0, 1)]).at(-6., -12.).alpha(0).flags(2).moves(&[(4, 20)])]),
    (11440, FRONT_UNDER, 32, &[p(10, 64, 32, 1, 0, &[(3, 0, 1)]).at(-6., -12.).flags(2), p(10, 64, 32, 1, 0, &[(4, 0, 1)]).at(-6., -12.).alpha(0).flags(2).moves(&[(4, 43)])]),
    (11442, FRONT_UNDER, 31, &[p(10, 64, 32, 1, 0, &[(5, 0, 1)]).at(-6., -12.).flags(2), p(10, 64, 32, 1, 0, &[(6, 0, 1)]).at(-6., -12.).alpha(0).flags(2).moves(&[(4, 20)])]),
    (11442, FRONT_UNDER, 32, &[p(10, 64, 32, 1, 0, &[(5, 0, 1)]).at(-6., -12.).flags(2), p(10, 64, 32, 1, 0, &[(6, 0, 1)]).at(-6., -12.).alpha(0).flags(2).moves(&[(4, 43)])]),
    (11542, FRONT_UNDER, 3, &[p(6, 32, 32, 1, 0, &[(21, 9, 1)]).at(0., 0.).arm(0., 8.).turned(90., 0., 0.).flags(14).moves(&[(0, 21), (1, 22)])]),
    (11542, FRONT_UNDER, 4, &[p(6, 32, 32, 1, 0, &[(21, 9, 1)]).at(0., 0.).arm(0., 8.).turned(90., 0., 0.).flags(14).moves(&[(0, 23), (1, 24)])]),
    (11542, FRONT_UNDER, 24, &[p(6, 32, 32, 1, 0, &[(21, 9, 1)]).at(-7., -12.).arm(0., 8.).turned(90., 0., 0.).flags(14)]),
    (11542, FRONT_UNDER, 32, &[p(6, 32, 32, 1, 0, &[(21, 9, 1)]).at(-7., -12.).arm(0., 8.).turned(90., 0., 0.).flags(14)]),
    (11630, FRONT_UNDER, 27, &[p(10, 64, 32, 1, 0, &[(1, 3, 1)]).at(-7., -14.).arm(0., 8.)]),
    (11630, FRONT_UNDER, 4, &[p(10, 64, 32, 1, 0, &[(3, 3, 1)]).at(-7., -14.).arm(0., 8.).turned(90., 0., 1.).flags(2)]),
    (11668, FRONT_OVER, 31, &[p(12, 32, 32, 5, 0, &[(16, 5, 1)]).at(-27., -62.)]),
    (11674, FRONT_UNDER, 27, &[p(6, 32, 32, 5, 0, &[(26, 11, 1)]).at(-7., -12.).arm(3., 4.).flags(2), p(6, 32, 32, 5, 0, &[(27, 11, 1)]).at(-7., -12.).arm(3., 4.).alpha(0).flags(2).moves(&[(4, 25)])]),
    (11674, FRONT_UNDER, 4, &[p(6, 32, 32, 5, 0, &[(26, 11, 1)]).at(-7., -12.).arm(3., 4.), p(6, 32, 32, 5, 0, &[(27, 11, 1)]).at(-7., -12.).arm(3., 4.).alpha(0).moves(&[(4, 25)])]),
    (11718, FRONT_UNDER, 3, &[p(6, 32, 32, 5, 0, &[(20, 12, 1)]).at(-7., -14.).turned(0., 0., 1.).flags(2), p(6, 32, 32, 5, 0, &[(20, 13, 1)]).at(-7., -14.).alpha(0).turned(0., 0., 1.).flags(2).moves(&[(4, 26)])]),
    (11718, FRONT_UNDER, 36, &[p(6, 32, 32, 5, 100, &[(21, 12, 1), (22, 12, 1), (23, 12, 1)]).at(-7., -14.).turned(0., 0., 1.).flags(2)]),
    (11718, FRONT_UNDER, 24, &[p(6, 32, 32, 5, 0, &[(20, 12, 1)]).at(-7., -14.).turned(0., 0., 1.).flags(2), p(6, 32, 32, 5, 0, &[(20, 13, 1)]).at(-7., -14.).alpha(0).turned(0., 0., 1.).flags(2).moves(&[(4, 27)])]),
    (11762, BACK_OVER, 27, &[p(12, 32, 32, 5, 0, &[(22, 13, 1)]).at(9., -20.).turned(0., 0., 4.).flags(2), p(12, 32, 32, 5, 0, &[(20, 13, 1)]).at(9., -20.).turned(0., 0., 4.).flags(2)]),
    (11762, FRONT_OVER, 31, &[p(12, 32, 32, 5, 0, &[(19, 13, 1)]).at(-7., -20.).turned(0., 0., 4.).flags(2), p(12, 32, 32, 5, 0, &[(19, 14, 1)]).at(-7., -20.).alpha(0).turned(0., 0., 4.).flags(2).moves(&[(4, 28)]), p(12, 32, 32, 5, 0, &[(21, 13, 1)]).at(-7., -20.).turned(0., 0., 4.).flags(2)]),
    (11762, BACK_OVER, 64, &[p(12, 32, 32, 5, 0, &[(22, 13, 1)]).at(9., -20.).turned(0., 0., 4.).flags(2), p(12, 32, 32, 5, 0, &[(20, 13, 1)]).at(9., -20.).turned(0., 0., 4.).flags(2)]),
    (11762, FRONT_OVER, 64, &[p(12, 32, 32, 5, 0, &[(19, 13, 1)]).at(-7., -20.).turned(0., 0., 4.).flags(2), p(12, 32, 32, 5, 0, &[(19, 14, 1)]).at(-7., -20.).alpha(0).turned(0., 0., 4.).flags(2).moves(&[(4, 28)]), p(12, 32, 32, 5, 0, &[(21, 13, 1)]).at(-7., -20.).turned(0., 0., 4.).flags(2)]),
    (12014, BACK_OVER, 27, &[p(6, 32, 32, 5, 0, &[(31, 15, 1)]).at(8., -14.).turned(0., 0., 1.).flags(2)]),
    (12014, FRONT_OVER, 31, &[p(6, 32, 32, 5, 0, &[(30, 15, 1)]).at(-7., -14.).turned(0., 0., 1.).flags(2)]),
    (12014, BACK_OVER, 64, &[p(6, 32, 32, 5, 0, &[(31, 15, 1)]).at(8., -14.).turned(0., 0., 1.).flags(2)]),
    (12014, FRONT_OVER, 64, &[p(6, 32, 32, 5, 0, &[(30, 15, 1)]).at(-7., -14.).turned(0., 0., 1.).flags(2)]),
    (12018, BACK_OVER, 27, &[p(6, 32, 32, 5, 0, &[(28, 15, 1)]).at(8., -14.).turned(0., 0., 1.).flags(2)]),
    (12018, FRONT_OVER, 31, &[p(6, 32, 32, 5, 0, &[(28, 15, 1)]).at(-7., -14.).turned(0., 0., 1.).flags(2)]),
    (12018, BACK_OVER, 64, &[p(6, 32, 32, 5, 0, &[(28, 15, 1)]).at(8., -14.).turned(0., 0., 1.).flags(2)]),
    (12018, FRONT_OVER, 64, &[p(6, 32, 32, 5, 0, &[(28, 15, 1)]).at(-7., -14.).turned(0., 0., 1.).flags(2)]),
    (12024, FRONT_UNDER, 31, &[p(10, 64, 32, 1, 0, &[(2, 4, 1)]).at(-3., -10.)]),
    (12172, BEHIND, 1, &[p(13, 64, 64, 2, 0, &[(0, 11, 1)]).at(0., 16.)]),
    (12172, BEHIND, 2, &[p(13, 64, 64, 2, 200, &[(0, 11, 1), (1, 11, 1)]).at(0., 16.)]),
    (12172, BEHIND, 36, &[p(13, 64, 64, 2, 0, &[(2, 11, 1)]).at(0., 16.)]),
    (12172, BEHIND, 8, &[p(13, 64, 64, 2, 200, &[(3, 11, 1), (4, 11, 1)]).at(0., 16.)]),
    (12172, BEHIND, 16, &[p(13, 64, 64, 2, 200, &[(5, 11, 1), (6, 11, 1)]).at(0., 16.)]),
    (12172, FRONT_UNDER, 63, &[p(6, 32, 32, 2, 0, &[(13, 16, 1)]).at(0., 0.)]),
    (12172, FRONT_OVER, 27, &[p(6, 32, 32, 5, 0, &[(11, 16, 1)]).at(-7., -14.).turned(0., 0., 1.).flags(2)]),
    (12172, FRONT_OVER, 36, &[p(6, 32, 32, 5, 0, &[(12, 16, 1)]).at(-7., -14.).turned(0., 0., 1.).flags(2)]),
    (12176, FRONT_OVER, 7, &[p(10, 64, 32, 1, 0, &[(4, 4, 1)]).at(-10.5, -7.)]),
    (12176, FRONT_OVER, 24, &[p(10, 64, 32, 1, 0, &[(4, 4, 1)]).at(-7., -14.).arm(0., 8.).turned(0., 0., 1.).flags(2)]),
    (12184, FRONT_OVER, 7, &[p(6, 32, 32, 5, 0, &[(16, 15, 1)]).at(-7., -14.).turned(0., 0., 1.).flags(2), p(6, 32, 32, 5, 0, &[(17, 15, 1)]).at(-7., -14.).alpha(0).turned(0., 0., 1.).flags(2).moves(&[(4, 29)])]),
    (12184, FRONT_OVER, 24, &[p(6, 32, 32, 5, 0, &[(16, 15, 1)]).at(-7., -14.).turned(0., 0., 1.).flags(2), p(6, 32, 32, 5, 0, &[(17, 15, 1)]).at(-7., -14.).alpha(0).turned(0., 0., 1.).flags(2).moves(&[(4, 30)])]),
    (12230, FRONT_OVER, 31, &[p(10, 64, 32, 1, 100, &[(0, 6, 1), (1, 6, 1), (2, 6, 1), (3, 6, 1), (4, 6, 1)]).at(-7., -14.).arm(0., 8.).turned(0., 0., 1.).flags(2)]),
    (12230, FRONT_OVER, 32, &[p(10, 64, 32, 1, 0, &[(7, 3, 1)]).at(-7., -14.).arm(0., 8.).turned(0., 0., 1.).flags(2)]),
    (12242, FRONT_OVER, 3, &[p(10, 64, 32, 1, 100, &[(0, 5, 8), (1, 5, 1), (2, 5, 1), (3, 5, 1), (4, 5, 1), (0, 5, 16), (1, 5, 1), (2, 5, 1), (3, 5, 1), (4, 5, 1), (0, 5, 4), (1, 5, 1), (2, 5, 1), (3, 5, 1), (4, 5, 1), (0, 5, 8)]).at(-7., -14.).arm(0., 8.).turned(0., 0., 1.).flags(2)]),
    (12242, FRONT_OVER, 4, &[p(10, 64, 32, 1, 100, &[(0, 5, 4), (1, 5, 1), (2, 5, 1), (3, 5, 1), (4, 5, 1), (0, 5, 16), (1, 5, 1), (2, 5, 1), (3, 5, 1), (4, 5, 1)]).at(-7., -14.).arm(0., 8.).turned(0., 0., 1.).flags(2)]),
    (12242, FRONT_OVER, 24, &[p(10, 64, 32, 1, 100, &[(1, 5, 1), (2, 5, 1), (3, 5, 1), (4, 5, 1), (0, 5, 16)]).at(-7., -14.).arm(0., 8.).turned(0., 0., 1.).flags(2)]),
    (12246, BACK_OVER, 3, &[p(10, 64, 32, 1, 0, &[(5, 4, 1)]).at(16., -12.).turned(-90., 0., 0.), p(10, 64, 32, 1, 0, &[(6, 4, 1)]).at(16., -12.).alpha(0).turned(-90., 0., 0.).moves(&[(4, 31)]), p(12, 32, 32, 1, 100, &[(4, 30, 1), (5, 30, 1), (6, 30, 1), (7, 30, 1)]).at(16., -36.)]),
    (12246, BACK_OVER, 4, &[p(10, 64, 32, 1, 0, &[(5, 4, 1)]).at(16., -12.).turned(-75., 0., 0.), p(10, 64, 32, 1, 0, &[(6, 4, 1)]).at(16., -12.).turned(-75., 0., 0.), p(12, 32, 32, 1, 100, &[(4, 30, 1), (5, 30, 1), (6, 30, 1), (7, 30, 1)]).at(22., -36.).turned(15., 0., 0.)]),
    (12246, BACK_OVER, 24, &[p(10, 64, 32, 1, 0, &[(5, 4, 1)]).at(14., -20.).turned(-90., 0., 0.), p(10, 64, 32, 1, 0, &[(6, 4, 1)]).at(14., -20.).turned(-90., 0., 0.), p(12, 32, 32, 1, 100, &[(4, 30, 1), (5, 30, 1), (6, 30, 1), (7, 30, 1)]).at(14., -44.)]),
    (12246, IN_FRONT, 8, &[p(12, 32, 32, 2, 100, &[(0, 30, 1), (1, 30, 1), (2, 30, 1), (3, 30, 1)]).at(0., 0.).scale(1.25, 1.25)]),
    (12248, BACK_OVER, 3, &[p(10, 64, 32, 1, 0, &[(5, 5, 1)]).at(16., -12.).turned(-90., 0., 0.), p(10, 64, 32, 1, 0, &[(6, 5, 1)]).at(16., -12.).alpha(0).turned(-90., 0., 0.).moves(&[(4, 31)]), p(12, 32, 32, 1, 100, &[(4, 30, 1), (5, 30, 1), (6, 30, 1), (7, 30, 1)]).at(12., -36.)]),
    (12248, BACK_OVER, 4, &[p(10, 64, 32, 1, 0, &[(5, 5, 1)]).at(16., -12.).turned(-75., 0., 0.), p(10, 64, 32, 1, 0, &[(6, 5, 1)]).at(16., -12.).turned(-75., 0., 0.), p(12, 32, 32, 1, 100, &[(4, 30, 1), (5, 30, 1), (6, 30, 1), (7, 30, 1)]).at(18., -36.).turned(15., 0., 0.)]),
    (12248, BACK_OVER, 24, &[p(10, 64, 32, 1, 0, &[(5, 5, 1)]).at(14., -20.).turned(-90., 0., 0.), p(10, 64, 32, 1, 0, &[(6, 5, 1)]).at(14., -20.).turned(-90., 0., 0.), p(12, 32, 32, 1, 100, &[(4, 30, 1), (5, 30, 1), (6, 30, 1), (7, 30, 1)]).at(10., -44.)]),
    (12248, IN_FRONT, 8, &[p(12, 32, 32, 2, 100, &[(0, 30, 1), (1, 30, 1), (2, 30, 1), (3, 30, 1)]).at(0., 0.).scale(1.25, 1.25)]),
    (12300, BACK_UNDER, 27, &[p(6, 32, 32, 5, 0, &[(12, 17, 1)]).at(7., -20.).turned(0., 0., 7.).flags(2)]),
    (12300, BACK_UNDER, 4, &[p(12, 32, 32, 1, 0, &[(15, 28, 1)]).at(7., -14.).arm(4., 5.).turned(0., 0., 1.).flags(2)]),
    (12300, FRONT_OVER, 27, &[p(6, 32, 32, 5, 0, &[(11, 17, 1)]).at(-7., -14.).turned(0., 0., 1.).flags(2)]),
    (12300, FRONT_OVER, 4, &[p(12, 32, 32, 1, 0, &[(14, 28, 1)]).at(-7., -14.).arm(-5., 5.).turned(0., 0., 1.).flags(2), p(6, 32, 32, 5, 0, &[(11, 17, 1)]).at(-7., -14.).turned(0., 0., 1.).flags(2)]),
    (12300, BACK_UNDER, 64, &[p(12, 32, 32, 1, 0, &[(15, 28, 1)]).at(7., -14.).arm(4., 5.).turned(0., 0., 1.).flags(2), p(6, 32, 32, 5, 0, &[(12, 17, 1)]).at(7., -20.).turned(0., 0., 7.).flags(2)]),
    (12300, FRONT_OVER, 64, &[p(12, 32, 32, 1, 0, &[(14, 28, 1)]).at(-7., -14.).arm(-5., 5.).turned(0., 0., 1.).flags(2), p(6, 32, 32, 5, 0, &[(11, 17, 1)]).at(-7., -14.).turned(0., 0., 1.).flags(2)]),
    (12342, FRONT_OVER, 31, &[p(10, 64, 32, 1, 200, &[(0, 7, 1), (1, 7, 1), (2, 7, 1), (3, 7, 1), (2, 7, 1), (1, 7, 1)]).at(-7., -14.).arm(0., 8.).turned(0., 0., 1.).flags(2)]),
    (12374, BACK_OVER, 27, &[p(6, 32, 32, 5, 0, &[(21, 21, 1)]).at(8., -14.).turned(0., 0., 1.).flags(2), p(6, 32, 32, 5, 0, &[(25, 21, 1)]).at(8., -20.).alpha(0).turned(0., 0., 8.).flags(2).moves(&[(4, 32)])]),
    (12374, FRONT_OVER, 27, &[p(6, 32, 32, 5, 0, &[(21, 21, 1)]).at(-7., -14.).turned(0., 0., 1.).flags(2), p(6, 32, 32, 5, 0, &[(22, 21, 1)]).at(-7., -14.).alpha(0).turned(0., 0., 1.).flags(2).moves(&[(4, 32)])]),
    (12374, FRONT_OVER, 4, &[p(6, 32, 32, 5, 0, &[(21, 21, 1)]).at(-7., -14.).turned(0., 0., 1.).flags(2)]),
    (12374, BACK_OVER, 64, &[p(6, 32, 32, 5, 0, &[(21, 21, 1)]).at(8., -14.).turned(0., 0., 1.).flags(2)]),
    (12374, FRONT_OVER, 64, &[p(6, 32, 32, 5, 0, &[(21, 21, 1)]).at(-7., -14.).turned(0., 0., 1.).flags(2)]),
    (12384, FRONT_OVER, 1, &[p(10, 64, 32, 1, 0, &[(6, 6, 1)]).at(-4.8, -14.).arm(0., 8.).turned(0., -2.2, 1.).flags(2), p(12, 32, 32, 5, 30, &[(18, 19, 7), (17, 19, 2), (16, 19, 8), (17, 19, 2), (18, 19, 8), (17, 19, 2), (16, 19, 8), (17, 19, 2), (18, 19, 8), (17, 19, 2), (16, 19, 7), (17, 19, 3), (18, 19, 7), (17, 19, 3), (16, 19, 7), (17, 19, 3), (18, 19, 7), (17, 19, 3), (16, 19, 7), (17, 19, 3), (18, 19, 7), (17, 19, 3), (16, 19, 7), (17, 19, 3), (18, 19, 7), (17, 19, 3), (16, 19, 3), (18, 19, 2), (17, 19, 2), (16, 19, 8), (17, 19, 2), (18, 19, 8), (17, 19, 2), (16, 19, 8), (17, 19, 2), (18, 19, 8), (17, 19, 2), (16, 19, 8), (17, 19, 2), (18, 19, 8), (17, 19, 2), (16, 19, 8), (17, 19, 2), (18, 19, 8), (17, 19, 2), (16, 19, 8), (17, 19, 2), (18, 19, 8), (17, 19, 2), (16, 19, 8), (17, 19, 2), (18, 19, 8), (17, 19, 2), (16, 19, 8), (17, 19, 2), (18, 19, 1)]).at(-7., -12.).arm(30., 3.9).flags(4)]),
    (12384, FRONT_OVER, 2, &[p(10, 64, 32, 1, 0, &[(6, 6, 1)]).at(-4.8, -14.).arm(0., 8.).turned(0., -2.2, 1.).flags(2), p(12, 32, 32, 5, 30, &[(16, 19, 6), (17, 19, 2), (18, 19, 8), (17, 19, 2), (16, 19, 8), (17, 19, 2), (18, 19, 8), (17, 19, 2), (16, 19, 8), (17, 19, 2), (18, 19, 8), (17, 19, 2), (16, 19, 7), (17, 19, 3), (18, 19, 6), (17, 19, 2), (16, 19, 8), (17, 19, 2), (18, 19, 8), (17, 19, 2), (16, 19, 8), (17, 19, 2), (18, 19, 8), (17, 19, 2), (16, 19, 8), (17, 19, 2), (18, 19, 8), (17, 19, 2), (16, 19, 8), (17, 19, 2), (18, 19, 8), (17, 19, 2), (16, 19, 8), (17, 19, 2), (18, 19, 8), (17, 19, 2), (16, 19, 8), (17, 19, 2), (18, 19, 8), (17, 19, 2), (16, 19, 2)]).at(-7., -12.).arm(30., 3.9).flags(4)]),
    (12384, FRONT_OVER, 28, &[p(10, 64, 32, 1, 0, &[(6, 6, 1)]).at(-4.8, -14.).arm(0., 8.).turned(0., -2.2, 1.).flags(2), p(12, 32, 32, 5, 60, &[(18, 19, 4), (17, 19, 1), (16, 19, 4), (17, 19, 1)]).at(-7., -12.).arm(30., 3.9).flags(4)]),
    (12402, FRONT_UNDER, 25, &[p(10, 64, 32, 1, 0, &[(4, 7, 1)]).at(-7., -6.)]),
    (12402, FRONT_UNDER, 2, &[p(10, 64, 32, 1, 0, &[(4, 7, 1)]).at(-7., -6.).flags(32)]),
    (12402, FRONT_UNDER, 4, &[p(10, 64, 32, 1, 0, &[(5, 7, 1)]).at(0., -18.).moves(&[(0, 0)])]),
    (12404, BACK_OVER, 27, &[p(6, 32, 32, 5, 0, &[(11, 24, 1)]).at(8., -14.).turned(0., 0., 1.).flags(2)]),
    (12404, FRONT_OVER, 27, &[p(6, 32, 32, 5, 0, &[(11, 24, 1)]).at(-7., -14.).turned(0., 0., 1.).flags(2)]),
    (12404, FRONT_OVER, 4, &[p(6, 32, 32, 5, 0, &[(12, 24, 1)]).at(-7., -14.).turned(0., 0., 1.).flags(2)]),
    (12404, BACK_OVER, 64, &[p(6, 32, 32, 5, 0, &[(12, 24, 1)]).at(8., -14.).turned(0., 0., 1.).flags(2)]),
    (12404, FRONT_OVER, 64, &[p(6, 32, 32, 5, 0, &[(12, 24, 1)]).at(-7., -14.).turned(0., 0., 1.).flags(2)]),
    (12410, BACK_OVER, 3, &[p(6, 32, 32, 5, 0, &[(5, 23, 1)]).at(8., -14.).turned(0., 0., 1.).flags(2), p(6, 32, 32, 5, 0, &[(6, 23, 1)]).at(8., -14.).alpha(0).turned(0., 0., 1.).flags(2).moves(&[(4, 29)])]),
    (12410, BACK_OVER, 4, &[p(6, 32, 32, 5, 0, &[(6, 23, 1)]).at(8., -14.).alpha(0).turned(0., 0., 1.).flags(2).moves(&[(4, 29)])]),
    (12410, BACK_OVER, 24, &[p(6, 32, 32, 5, 0, &[(5, 23, 1)]).at(8., -14.).turned(0., 0., 1.).flags(2), p(6, 32, 32, 5, 0, &[(6, 23, 1)]).at(8., -14.).alpha(0).turned(0., 0., 1.).flags(2).moves(&[(4, 30)])]),
    (12410, FRONT_OVER, 7, &[p(6, 32, 32, 5, 0, &[(5, 23, 1)]).at(-7., -14.).turned(0., 0., 1.).flags(2), p(6, 32, 32, 5, 0, &[(6, 23, 1)]).at(-7., -14.).alpha(0).turned(0., 0., 1.).flags(2).moves(&[(4, 29)])]),
    (12410, FRONT_OVER, 24, &[p(6, 32, 32, 5, 0, &[(5, 23, 1)]).at(-7., -14.).turned(0., 0., 1.).flags(2), p(6, 32, 32, 5, 0, &[(6, 23, 1)]).at(-7., -14.).alpha(0).turned(0., 0., 1.).flags(2).moves(&[(4, 30)])]),
    (12410, BACK_OVER, 32, &[p(6, 32, 32, 5, 0, &[(5, 23, 1)]).at(8., -14.).turned(0., 0., 1.).flags(2), p(6, 32, 32, 5, 0, &[(6, 23, 1)]).at(8., -14.).alpha(0).turned(0., 0., 1.).flags(2).moves(&[(4, 44)])]),
    (12410, FRONT_OVER, 32, &[p(6, 32, 32, 5, 100, &[(7, 23, 1), (8, 23, 1), (9, 23, 1), (10, 23, 1), (11, 23, 1), (12, 23, 1), (13, 23, 1), (14, 23, 1), (15, 23, 1), (16, 23, 1), (17, 23, 1), (18, 23, 1), (19, 23, 1), (20, 23, 1), (21, 23, 1), (22, 23, 1)]).at(-7., -14.).turned(0., 0., 1.).flags(2)]),
    (12410, BACK_OVER, 64, &[p(6, 32, 32, 5, 0, &[(5, 23, 1)]).at(8., -14.).turned(0., 0., 1.).flags(2), p(6, 32, 32, 5, 0, &[(6, 23, 1)]).at(8., -14.).alpha(0).turned(0., 0., 1.).flags(2).moves(&[(4, 44)])]),
    (12410, FRONT_OVER, 64, &[p(6, 32, 32, 5, 0, &[(5, 23, 1)]).at(-7., -14.).turned(0., 0., 1.).flags(2), p(6, 32, 32, 5, 0, &[(6, 23, 1)]).at(-7., -14.).alpha(0).turned(0., 0., 1.).flags(2).moves(&[(4, 44)])]),
    (12412, BACK_OVER, 27, &[p(6, 32, 32, 5, 0, &[(5, 24, 1)]).at(7., -14.).flags(2)]),
    (12420, BACK_OVER, 31, &[p(6, 32, 32, 5, 0, &[(6, 22, 1)]).at(7., -20.).turned(0., 0., 7.).flags(2)]),
    (12420, FRONT_OVER, 31, &[p(6, 32, 32, 5, 0, &[(5, 22, 1)]).at(-7., -14.).turned(0., 0., 1.).flags(2)]),
    (12628, FRONT_OVER, 7, &[p(10, 64, 32, 1, 0, &[(1, 8, 1)]).at(-7., -14.).arm(0., 8.).turned(0., 0., 1.).flags(2), p(10, 64, 32, 1, 0, &[(0, 8, 1)]).at(-7., -14.).arm(0., 8.).alpha(0).turned(0., 0., 1.).flags(2).moves(&[(4, 33)])]),
    (12628, FRONT_OVER, 24, &[p(10, 64, 32, 1, 0, &[(1, 8, 1)]).at(-7., -14.).arm(0., 8.).turned(0., 0., 1.).flags(2), p(10, 64, 32, 1, 0, &[(0, 8, 1)]).at(-7., -14.).arm(0., 8.).alpha(0).turned(0., 0., 1.).flags(2).moves(&[(4, 34)])]),
    (12846, FRONT_OVER, 5, &[p(6, 32, 32, 5, 100, &[(2, 25, 1), (3, 25, 1), (4, 25, 1), (5, 25, 1), (6, 25, 1), (2, 25, 9)]).at(-7., -14.).turned(0., 0., 1.).flags(2)]),
    (12846, FRONT_OVER, 26, &[p(6, 32, 32, 5, 0, &[(2, 25, 1)]).at(-7., -14.).turned(0., 0., 1.).flags(2)]),
    (12860, FRONT_UNDER, 3, &[p(6, 32, 32, 1, 0, &[(8, 24, 1)]).at(0., 0.).arm(0., 8.).turned(90., 0., 0.).flags(14).moves(&[(0, 21), (1, 22)])]),
    (12860, FRONT_UNDER, 4, &[p(6, 32, 32, 1, 0, &[(8, 24, 1)]).at(0., 0.).arm(0., 8.).turned(90., 0., 0.).flags(14).moves(&[(0, 23), (1, 24)])]),
    (12860, FRONT_UNDER, 24, &[p(6, 32, 32, 1, 0, &[(8, 24, 1)]).at(-7., -12.).arm(0., 8.).turned(90., 0., 0.).flags(14)]),
    (12860, FRONT_UNDER, 32, &[p(6, 32, 32, 1, 0, &[(8, 24, 1)]).at(-7., -12.).arm(0., 8.).turned(90., 0., 0.).flags(14)]),
    (12868, BACK_OVER, 27, &[p(6, 32, 32, 5, 0, &[(13, 25, 1)]).at(8., -12.).turned(0., 0., 1.).flags(2)]),
    (12868, FRONT_OVER, 31, &[p(6, 32, 32, 5, 0, &[(12, 25, 1)]).at(-7., -14.).turned(0., 0., 1.).flags(2)]),
    (12868, BACK_OVER, 64, &[p(6, 32, 32, 5, 0, &[(13, 25, 1)]).at(8., -12.).turned(0., 0., 1.).flags(2)]),
    (12868, FRONT_OVER, 64, &[p(6, 32, 32, 5, 0, &[(12, 25, 1)]).at(-7., -14.).turned(0., 0., 1.).flags(2)]),
    (12880, FRONT_OVER, 31, &[p(6, 32, 32, 1, 0, &[(9, 27, 1)]).at(-7., -12.).arm(0., 6.5).scale(0.15, 0.15)]),
    (12886, FRONT_UNDER, 27, &[p(10, 64, 32, 1, 0, &[(4, 8, 1)]).at(-7., -14.).arm(0., 8.), p(10, 64, 32, 1, 0, &[(5, 8, 1)]).at(-7., -14.).arm(0., 8.).alpha(0).moves(&[(4, 35)])]),
    (12886, FRONT_UNDER, 4, &[p(10, 64, 32, 1, 0, &[(6, 8, 1)]).at(-7., -14.).arm(0., 8.).turned(90., 0., 1.).flags(2)]),
    (12990, FRONT_OVER, 31, &[p(6, 32, 32, 5, 0, &[(13, 27, 1)]).at(-7., -14.).turned(0., 0., 1.).flags(2), p(6, 32, 32, 5, 0, &[(14, 27, 1)]).at(-7., -14.).alpha(0).turned(0., 0., 1.).flags(2).moves(&[(4, 36)])]),
    (12992, BACK_UNDER, 27, &[p(14, 32, 32, 1, 0, &[(16, 10, 1)]).at(-4., -16.)]),
    (12992, FRONT_UNDER, 27, &[p(14, 32, 32, 1, 0, &[(17, 10, 1)]).at(0., -16.)]),
    (12992, FRONT_UNDER, 4, &[p(14, 32, 32, 1, 0, &[(18, 10, 1)]).at(0., -16.), p(10, 64, 32, 1, 0, &[(0, 9, 1)]).at(-7., -6.)]),
    (13060, BACK_UNDER, 31, &[p(6, 32, 32, 5, 0, &[(30, 23, 1)]).at(7., -14.).turned(0., 0., 1.).flags(2)]),
    (13060, FRONT_UNDER, 31, &[p(6, 32, 32, 2, 0, &[(29, 23, 1)]).at(0., 0.), p(6, 32, 32, 5, 0, &[(31, 23, 1)]).at(-7., -14.).turned(0., 0., 1.).flags(2)]),
    (13114, FRONT_UNDER, 27, &[p(10, 64, 32, 1, 0, &[(2, 9, 1)]).at(-7., -14.).arm(0., 8.).turned(0., 0., 1.).flags(2)]),
    (13114, FRONT_UNDER, 4, &[p(10, 64, 32, 1, 0, &[(3, 9, 1)]).at(-7., -14.).arm(0., 8.).turned(0., 0., 1.).flags(2)]),
    (13114, FRONT_OVER, 4, &[p(10, 64, 32, 1, 0, &[(4, 9, 1)]).at(-7., -14.).arm(0., 8.).alpha(0).turned(0., 0., 1.).flags(2).moves(&[(4, 37)])]),
    (13136, FRONT_UNDER, 27, &[p(10, 64, 32, 1, 0, &[(5, 9, 1)]).at(-7., -14.).arm(0., 8.).turned(0., 0., 1.).flags(2)]),
    (13136, FRONT_UNDER, 4, &[p(10, 64, 32, 1, 0, &[(6, 9, 1)]).at(-7., -14.).arm(0., 8.).turned(0., 0., 1.).flags(2)]),
    (13136, FRONT_OVER, 4, &[p(10, 64, 32, 1, 0, &[(7, 9, 1)]).at(-7., -14.).arm(0., 8.).alpha(0).turned(0., 0., 1.).flags(2).moves(&[(4, 37)])]),
    (13188, FRONT_OVER, 27, &[p(6, 32, 32, 5, 0, &[(28, 31, 1)]).at(-7., -14.).turned(0., 0., 1.).flags(2)]),
    (13188, FRONT_OVER, 36, &[p(6, 32, 32, 5, 0, &[(29, 31, 1)]).at(-7., -14.).turned(0., 0., 1.).flags(2)]),
    (13190, FRONT_OVER, 27, &[p(6, 32, 32, 5, 0, &[(27, 30, 1)]).at(-7., -14.).turned(0., 0., 1.).flags(2)]),
    (13190, FRONT_OVER, 4, &[p(6, 32, 32, 5, 0, &[(28, 30, 1)]).at(-7., -14.).turned(0., 0., 1.).flags(2)]),
    (13326, FRONT_OVER, 27, &[p(10, 64, 32, 1, 0, &[(0, 10, 1)]).at(-7., -14.).arm(0., 8.).turned(0., 0., 1.).flags(2)]),
    (13326, FRONT_OVER, 4, &[p(10, 64, 32, 1, 0, &[(1, 10, 1)]).at(-7., -14.).arm(0., 8.).turned(0., 0., 1.).flags(2)]),
    (13330, BACK_OVER, 31, &[p(6, 32, 32, 5, 0, &[(2, 31, 1)]).at(8., -14.).turned(0., 0., 1.).flags(2)]),
    (13366, BACK_UNDER, 27, &[p(14, 32, 32, 2, 200, &[(15, 20, 1), (16, 20, 1), (17, 20, 1), (18, 20, 1), (19, 20, 1)]).at(0., 0.)]),
    (13366, FRONT_UNDER, 31, &[p(14, 32, 32, 1, 0, &[(14, 20, 1)]).at(0., -16.)]),
    (13366, FRONT_OVER, 4, &[p(10, 64, 32, 1, 0, &[(7, 8, 1)]).at(-7., -13.).arm(0., 6.5).turned(90., 0., 0.).flags(18)]),
    (13412, BACK_UNDER, 5, &[p(15, 64, 64, 2, 100, &[(3, 14, 1), (4, 14, 1)]).at(11., -10.).arm(0., 7.5).flags(1)]),
    (13412, BACK_UNDER, 10, &[p(15, 64, 64, 2, 100, &[(5, 14, 1), (6, 14, 1)]).at(11., -3.).arm(0., 7.5).turned(15., 0., 0.).flags(1)]),
    (13412, BACK_UNDER, 16, &[p(15, 64, 64, 2, 100, &[(7, 14, 1), (8, 14, 1)]).at(8., -7.).arm(0., 7.5).turned(-30., 0., 0.).flags(1)]),
    (13412, FRONT_OVER, 31, &[p(16, 32, 32, 5, 0, &[(28, 0, 1)]).at(-7., -14.).turned(0., 0., 1.).flags(2)]),
    (13414, BACK_UNDER, 5, &[p(15, 64, 64, 2, 100, &[(9, 14, 1), (10, 14, 1)]).at(11., -10.).arm(0., 7.5).flags(1)]),
    (13414, BACK_UNDER, 10, &[p(15, 64, 64, 2, 100, &[(11, 14, 1), (12, 14, 1)]).at(11., -3.).arm(0., 7.5).turned(15., 0., 0.).flags(1)]),
    (13414, BACK_UNDER, 16, &[p(15, 64, 64, 2, 100, &[(13, 14, 1), (14, 14, 1)]).at(8., -7.).arm(0., 7.5).turned(-30., 0., 0.).flags(1)]),
    (13414, FRONT_OVER, 31, &[p(16, 32, 32, 5, 0, &[(29, 0, 1)]).at(-7., -14.).turned(0., 0., 1.).flags(2)]),
    (13484, FRONT_UNDER, 31, &[p(16, 32, 32, 5, 0, &[(0, 3, 1)]).at(-7., -14.).turned(0., 0., 1.).flags(2)]),
    (13486, BACK_UNDER, 27, &[p(10, 64, 32, 1, 0, &[(2, 10, 1)]).at(22.5, -12.).arm(32., 7.).turned(-180., -14.75, -1.).flags(3)]),
    (13486, BACK_UNDER, 32, &[p(10, 64, 32, 1, 0, &[(2, 10, 1)]).at(-7., -14.).arm(32., 8.5).turned(0., 14.75, 1.).flags(2)]),
    (13486, BACK_UNDER, 64, &[p(10, 64, 32, 1, 0, &[(2, 10, 1)]).at(22.5, -12.).arm(32., 7.).turned(-180., -14.75, -1.).flags(3)]),
    (13488, BACK_UNDER, 27, &[p(10, 64, 32, 1, 0, &[(3, 10, 1)]).at(22.5, -12.).arm(32., 7.).turned(-180., -14.75, -1.).flags(3)]),
    (13488, BACK_UNDER, 32, &[p(10, 64, 32, 1, 0, &[(3, 10, 1)]).at(-7., -14.).arm(32., 8.5).turned(0., 14.75, 1.).flags(2)]),
    (13488, BACK_UNDER, 64, &[p(10, 64, 32, 1, 0, &[(3, 10, 1)]).at(22.5, -12.).arm(32., 7.).turned(-180., -14.75, -1.).flags(3)]),
    (13490, BACK_UNDER, 27, &[p(10, 64, 32, 1, 0, &[(6, 10, 1)]).at(22.5, -12.).arm(32., 7.).turned(-180., -14.75, -1.).flags(3)]),
    (13490, BACK_UNDER, 32, &[p(10, 64, 32, 1, 0, &[(6, 10, 1)]).at(-7., -14.).arm(32., 8.5).turned(0., 14.75, 1.).flags(2)]),
    (13490, BACK_UNDER, 64, &[p(10, 64, 32, 1, 0, &[(6, 10, 1)]).at(22.5, -12.).arm(32., 7.).turned(-180., -14.75, -1.).flags(3)]),
    (13492, BACK_UNDER, 27, &[p(10, 64, 32, 1, 0, &[(5, 10, 1)]).at(22.5, -12.).arm(32., 7.).turned(-180., -14.75, -1.).flags(3)]),
    (13492, BACK_UNDER, 32, &[p(10, 64, 32, 1, 0, &[(5, 10, 1)]).at(-7., -14.).arm(32., 8.5).turned(0., 14.75, 1.).flags(2)]),
    (13492, BACK_UNDER, 64, &[p(10, 64, 32, 1, 0, &[(5, 10, 1)]).at(22.5, -12.).arm(32., 7.).turned(-180., -14.75, -1.).flags(3)]),
    (13494, BACK_UNDER, 27, &[p(10, 64, 32, 1, 0, &[(4, 10, 1)]).at(22.5, -12.).arm(32., 7.).turned(-180., -14.75, -1.).flags(3)]),
    (13494, BACK_UNDER, 32, &[p(10, 64, 32, 1, 0, &[(4, 10, 1)]).at(-7., -14.).arm(32., 8.5).turned(0., 14.75, 1.).flags(2)]),
    (13494, BACK_UNDER, 64, &[p(10, 64, 32, 1, 0, &[(4, 10, 1)]).at(22.5, -12.).arm(32., 7.).turned(-180., -14.75, -1.).flags(3)]),
    (13552, FRONT_OVER, 31, &[p(10, 64, 32, 1, 0, &[(2, 11, 1)]).at(-7., -14.).arm(0., 8.).turned(0., 0., 1.).flags(2)]),
    (13554, FRONT_OVER, 31, &[p(10, 64, 32, 1, 0, &[(4, 11, 1)]).at(-7., -14.).arm(0., 8.).turned(0., 0., 1.).flags(2)]),
    (13572, BACK_UNDER, 29, &[p(14, 32, 32, 2, 100, &[(20, 25, 1), (21, 25, 1), (22, 25, 1), (23, 25, 1), (24, 25, 1), (25, 25, 1), (26, 25, 1), (27, 25, 1), (28, 25, 1), (29, 25, 1), (30, 25, 1), (31, 25, 1)]).at(8., -14.).arm(20., 12.).scale(0.85, 0.85).flags(1), p(10, 64, 32, 1, 0, &[(1, 11, 1)]).at(8., -14.).arm(0., 8.).turned(0., 0., 1.).flags(2)]),
    (13572, BACK_UNDER, 2, &[p(14, 32, 32, 2, 100, &[(20, 25, 1), (21, 25, 1), (22, 25, 1), (23, 25, 1), (24, 25, 1), (25, 25, 1), (26, 25, 1), (27, 25, 1), (28, 25, 1), (29, 25, 1), (30, 25, 1), (31, 25, 1)]).at(-12., -10.).arm(0., 8.).scale(0.85, 0.85), p(10, 64, 32, 1, 0, &[(1, 11, 1)]).at(10., -14.).arm(0., 8.).flags(1)]),
    (13572, FRONT_UNDER, 29, &[p(14, 32, 32, 2, 100, &[(20, 25, 1), (21, 25, 1), (22, 25, 1), (23, 25, 1), (24, 25, 1), (25, 25, 1), (26, 25, 1), (27, 25, 1), (28, 25, 1), (29, 25, 1), (30, 25, 1), (31, 25, 1)]).at(-7., -14.).arm(-20., 12.).scale(0.85, 0.85), p(10, 64, 32, 1, 0, &[(0, 11, 1)]).at(-7., -14.).arm(0., 8.).turned(0., 0., 1.).flags(2)]),
    (13572, FRONT_UNDER, 2, &[p(14, 32, 32, 2, 100, &[(20, 25, 1), (21, 25, 1), (22, 25, 1), (23, 25, 1), (24, 25, 1), (25, 25, 1), (26, 25, 1), (27, 25, 1), (28, 25, 1), (29, 25, 1), (30, 25, 1), (31, 25, 1)]).at(-27., -10.).arm(0., 8.).scale(0.85, 0.85), p(10, 64, 32, 1, 0, &[(0, 11, 1)]).at(-5., -14.).arm(0., 8.)]),
    (13578, FRONT_OVER, 5, &[p(16, 32, 32, 5, 100, &[(21, 2, 1), (22, 2, 1), (23, 2, 1), (24, 2, 1), (25, 2, 1), (21, 2, 9)]).at(-7., -14.).turned(0., 0., 1.).flags(2)]),
    (13578, FRONT_OVER, 26, &[p(16, 32, 32, 5, 0, &[(21, 2, 1)]).at(-7., -14.).turned(0., 0., 1.).flags(2)]),
    (13606, FRONT_UNDER, 31, &[p(14, 32, 32, 1, 0, &[(24, 27, 1)]).at(-7., -14.).arm(14.5, 7.).rgb(108, 201, 255).turned(0., 0., 1.).flags(2), p(10, 64, 32, 1, 200, &[(0, 12, 1), (1, 12, 1), (2, 12, 1), (3, 12, 1), (4, 12, 1), (5, 12, 1), (6, 12, 1), (7, 12, 1)]).at(-7., -14.).arm(0., 8.).turned(0., 0., 1.).flags(2)]),
    (13638, FRONT_OVER, 27, &[p(10, 64, 32, 1, 0, &[(6, 11, 1)]).at(-6.5, -13.).arm(0., 6.75)]),
    (13638, FRONT_OVER, 4, &[p(10, 64, 32, 1, 0, &[(7, 11, 1)]).at(-6.5, -13.).arm(0., 6.75).turned(90., 0., 0.).flags(18)]),
    (13710, FRONT_OVER, 31, &[p(10, 64, 32, 1, 100, &[(0, 13, 1), (1, 13, 1), (2, 13, 1), (3, 13, 1), (4, 13, 1)]).at(-7., -14.).arm(0., 8.).turned(0., 0., 1.).flags(2)]),
    (13712, FRONT_UNDER, 31, &[p(10, 64, 32, 1, 0, &[(7, 10, 1)]).at(-7., -14.).arm(0., 8.).turned(0., 0., 1.).flags(2)]),
    (13828, BACK_UNDER, 27, &[p(10, 64, 32, 1, 0, &[(7, 13, 1)]).at(-7., -14.).arm(32., 8.5).turned(0., 14.75, 0.5).flags(2)]),
    (13828, BACK_UNDER, 64, &[p(10, 64, 32, 1, 0, &[(7, 13, 1)]).at(-7., -14.).arm(32., 8.5).turned(0., 14.75, 0.5).flags(2)]),
    (13834, FRONT_UNDER, 31, &[p(16, 32, 32, 5, 0, &[(18, 6, 1)]).at(-7., -14.).turned(0., 0., 1.).flags(2)]),
    (13834, FRONT_OVER, 31, &[p(17, 64, 64, 5, 0, &[(3, 7, 1)]).at(-24.2, -56.4).scale(0.6, 0.6), p(17, 64, 64, 5, 0, &[(4, 7, 1)]).at(-24.2, -56.4).scale(0.6, 0.6).alpha(0).moves(&[(4, 38)])]),
    (13934, FRONT_OVER, 31, &[p(16, 32, 32, 5, 0, &[(20, 6, 1)]).at(-7., -14.).turned(0., 0., 1.).flags(2)]),
    (13936, FRONT_OVER, 31, &[p(16, 32, 32, 2, 0, &[(17, 7, 1)]).at(-4., -4.).arm(4., 6.)]),
    (13936, IN_FRONT, 1, &[p(17, 64, 64, 2, 100, &[(0, 10, 1), (1, 10, 1), (2, 10, 1), (3, 10, 1), (4, 10, 1), (5, 10, 1), (6, 10, 1), (7, 10, 1)]).at(0., -32.)]),
    (13936, IN_FRONT, 26, &[p(17, 64, 64, 2, 100, &[(0, 11, 1), (1, 11, 1), (2, 11, 1), (3, 11, 1), (4, 11, 1), (5, 11, 1), (6, 11, 1), (7, 11, 1)]).at(0., -32.)]),
    (13936, IN_FRONT, 4, &[p(17, 64, 64, 2, 100, &[(0, 12, 1), (1, 12, 1), (2, 12, 1), (3, 12, 1), (4, 12, 1), (5, 12, 1), (6, 12, 1), (7, 12, 1)]).at(0., -32.)]),
    (13962, FRONT_UNDER, 27, &[p(10, 64, 32, 1, 200, &[(0, 14, 1), (1, 14, 1), (2, 14, 1), (3, 14, 1)]).at(-7., -14.).arm(0., 8.).turned(0., 0., 1.).flags(2)]),
    (13962, FRONT_UNDER, 4, &[p(10, 64, 32, 1, 200, &[(4, 14, 1), (5, 14, 1), (6, 14, 1), (7, 14, 1)]).at(-7., -14.).arm(0., 8.).turned(0., 0., 1.).flags(2)]),
    (13970, FRONT_UNDER, 27, &[p(10, 64, 32, 1, 0, &[(0, 15, 1)]).at(-7., -14.).arm(0., 8.).turned(0., 0., 1.).flags(2)]),
    (13970, FRONT_UNDER, 4, &[p(10, 64, 32, 1, 0, &[(2, 15, 1)]).at(-7., -14.).arm(0., 8.).turned(0., 0., 1.).flags(2)]),
    (13970, FRONT_OVER, 4, &[p(10, 64, 32, 1, 0, &[(1, 15, 1)]).at(-7., -14.).arm(0., 8.).alpha(0).turned(0., 0., 1.).flags(2).moves(&[(4, 37)])]),
    (14026, FRONT_UNDER, 31, &[p(18, 32, 32, 1, 0, &[(20, 7, 1)]).at(-7., -14.).arm(14.5, 7.).rgb(32, 32, 32).turned(0., 0., 1.).flags(2), p(19, 64, 32, 1, 200, &[(0, 0, 1), (1, 0, 1), (2, 0, 1), (3, 0, 1), (4, 0, 1), (5, 0, 1), (6, 0, 1), (7, 0, 1)]).at(-7., -14.).arm(0., 8.).turned(0., 0., 1.).flags(2)]),
    (14046, BACK_UNDER, 27, &[p(17, 64, 64, 2, 0, &[(0, 15, 1)]).at(-16., 0.)]),
    (14046, FRONT_UNDER, 31, &[p(18, 32, 32, 1, 0, &[(23, 8, 1)]).at(0., -16.)]),
    (14046, FRONT_OVER, 4, &[p(10, 64, 32, 1, 0, &[(3, 15, 1)]).at(11., -13.).arm(0., 6.5).turned(90., -18., 0.).flags(18)]),
    (14050, FRONT_UNDER, 127, &[p(18, 32, 32, 1, 0, &[(24, 4, 1)]).at(-7., -14.).arm(0., 8.).flags(4)]),
    (14072, BACK_UNDER, 31, &[p(10, 64, 32, 5, 0, &[(5, 15, 1)]).at(17.1, -6.8).turned(-73., 0., 0.)]),
    (14072, BACK_OVER, 27, &[p(16, 32, 32, 5, 0, &[(21, 7, 1)]).at(8., -13.6).turned(0., 0., 0.5).flags(66)]),
    (14072, BACK_OVER, 4, &[p(16, 32, 32, 5, 0, &[(21, 7, 1)]).at(8., -13.6).turned(-73., 0., 0.5).flags(64)]),
    (14072, BACK_UNDER, 64, &[p(10, 64, 32, 5, 0, &[(5, 15, 1)]).at(17.1, -6.8).turned(-73., 0., 0.)]),
    (14072, BACK_OVER, 64, &[p(16, 32, 32, 5, 0, &[(21, 7, 1)]).at(8., -13.6).turned(0., 0., 0.5).flags(66)]),
    (14092, BACK_OVER, 3, &[p(19, 64, 32, 1, 0, &[(0, 2, 1)]).at(16., -12.).turned(-90., 0., 0.)]),
    (14092, BACK_OVER, 4, &[p(19, 64, 32, 1, 0, &[(0, 2, 1)]).at(16., -12.).turned(-75., 0., 0.)]),
    (14092, BACK_OVER, 24, &[p(19, 64, 32, 1, 0, &[(0, 2, 1)]).at(14., -20.).turned(-90., 0., 0.)]),
    (14144, BACK_OVER, 31, &[p(19, 64, 32, 1, 0, &[(0, 1, 1)]).at(5., -16.).arm(0., 8.).turned(110., 0., 1.).flags(2)]),
    (14144, FRONT_OVER, 31, &[p(19, 64, 32, 1, 0, &[(0, 1, 1)]).at(-7., -14.).arm(0., 8.).turned(0., 0., 1.).flags(2)]),
    (14154, FRONT_UNDER, 27, &[p(16, 32, 32, 5, 0, &[(28, 9, 1)]).at(-7., -14.).arm(1., 0.).turned(0., 0., 1.).flags(2)]),
    (14154, FRONT_UNDER, 4, &[p(16, 32, 32, 5, 0, &[(28, 9, 1)]).at(-4.64, -19.77).turned(-90., 0., 1.)]),
    (14158, FRONT_OVER, 31, &[p(16, 32, 32, 5, 0, &[(0, 10, 1)]).at(-7., -16.).turned(0., 0., 1.).flags(2)]),
    (14220, FRONT_OVER, 25, &[p(19, 64, 32, 1, 0, &[(0, 4, 1)]).at(-7., -14.).arm(0., 8.)]),
    (14220, FRONT_OVER, 2, &[p(19, 64, 32, 1, 0, &[(0, 4, 1)]).at(-7., -14.).arm(0., 8.), p(20, 64, 64, 1, 0, &[(8, 10, 1)]).at(-7., -40.).arm(0., 8.)]),
    (14220, FRONT_OVER, 4, &[p(19, 64, 32, 1, 0, &[(0, 6, 1)]).at(-7., -14.).arm(0., 8.).turned(90., 0., 1.).flags(2)]),
    (14222, FRONT_OVER, 25, &[p(19, 64, 32, 1, 0, &[(0, 4, 1)]).at(-7., -14.).arm(0., 8.)]),
    (14222, FRONT_OVER, 2, &[p(19, 64, 32, 1, 0, &[(0, 4, 1)]).at(-7., -14.).arm(0., 8.), p(20, 64, 64, 1, 0, &[(8, 10, 1)]).at(-7., -40.).arm(0., 8.)]),
    (14222, FRONT_OVER, 4, &[p(19, 64, 32, 1, 0, &[(0, 6, 1)]).at(-7., -14.).arm(0., 8.).turned(90., 0., 1.).flags(2)]),
    (14292, FRONT_OVER, 31, &[p(16, 32, 32, 1, 0, &[(25, 13, 1)]).at(-7., -13.).arm(0.15, 15.).flags(2)]),
    (16308, FRONT_UNDER, 127, &[p(21, 32, 32, 1, 0, &[(14, 21, 1)]).at(-7., -14.).arm(0., 8.).flags(4)]),
];

/// The same for items of other slots.
#[rustfmt::skip]
static WORN: &[Row] = &[
    (5088, SHIRT, 31, &[p(22, 8, 10, 5, 200, &[(10, 0, 1), (11, 0, 1)]).at(-9., -8.).flags(ARM), p(22, 8, 10, 5, 200, &[(6, 0, 1), (7, 0, 1)]).at(-6., -7.).flags(ARM), p(22, 8, 10, 5, 200, &[(4, 0, 1), (5, 0, 1)]).at(-1., -6.).flags(ARM), p(22, 8, 10, 5, 200, &[(8, 0, 1), (9, 0, 1)]).at(3., -10.).flags(ARM), p(22, 8, 10, 5, 200, &[(0, 0, 1), (1, 0, 1)]).at(5., -5.).flags(ARM), p(22, 8, 10, 5, 200, &[(10, 0, 1), (11, 0, 1)]).at(8., -8.).flags(ARM)]),
    (5200, BEHIND, 31, &[p(23, 32, 32, 2, 0, &[(0, 0, 1)])]),
    (5200, CHEST, 31, &[p(23, 32, 32, 2, 160, &[(1, 0, 1), (2, 0, 1)]), p(23, 32, 32, 2, 160, &[(2, 0, 1), (1, 0, 1)]).at(-1., 0.).flags(MIRRORED)]),
    (5206, BACKPACK, 15, &[p(24, 32, 32, 2, 200, &[(2, 4, 1), (3, 4, 1), (4, 4, 1)])]),
    (5206, BACKPACK, 16, &[p(24, 32, 32, 2, 200, &[(0, 5, 1), (1, 5, 1), (2, 5, 1)])]),
    (10044, BEHIND, 31, &[p(25, 32, 32, 1, 0, &[(0, 11, 1)]).at(-30., -12.).moves(&[(1, 40)]), p(25, 32, 32, 1, 0, &[(1, 11, 1)]).at(-30., -36.).moves(&[(1, 41)]), p(25, 32, 32, 1, 0, &[(2, 11, 1)]).at(0., -56.).moves(&[(1, 42)]), p(25, 32, 32, 1, 0, &[(0, 11, 1)]).at(30., -36.).turned(180., 0., 0.).flags(MIRRORED).moves(&[(1, 41)]), p(25, 32, 32, 1, 0, &[(2, 11, 1)]).at(30., -12.).flags(MIRRORED).moves(&[(1, 40)])]),
    (11306, BEHIND, 1, &[p(11, 64, 64, 1, 0, &[(0, 4, 1)]).at(2., -18.)]),
    (11306, BEHIND, 2, &[p(11, 64, 64, 1, 200, &[(1, 4, 1), (2, 4, 1), (3, 4, 1), (4, 4, 1), (5, 4, 1)]).at(2., -18.)]),
    (11306, BEHIND, 4, &[p(11, 64, 64, 1, 100, &[(9, 4, 1), (10, 4, 1)]).at(2., -18.)]),
    (11306, BEHIND, 8, &[p(11, 64, 64, 1, 0, &[(6, 4, 1)]).at(2., -18.)]),
    (11306, BEHIND, 16, &[p(11, 64, 64, 1, 0, &[(7, 4, 1)]).at(2., -18.)]),
    (11306, IN_FRONT, 3, &[p(12, 32, 32, 2, 0, &[(19, 0, 1)]).at(-15., 14.)]),
    (11306, IN_FRONT, 4, &[p(12, 32, 32, 2, 100, &[(20, 0, 1), (21, 0, 1)]).at(-15., 14.)]),
    (11306, IN_FRONT, 8, &[p(12, 32, 32, 2, 0, &[(22, 0, 1)]).at(-15., 14.)]),
    (11306, IN_FRONT, 16, &[p(12, 32, 32, 2, 0, &[(23, 0, 1)]).at(-15., 14.)]),
    (11308, BEHIND, 1, &[p(11, 64, 64, 1, 0, &[(0, 3, 1)]).at(2., -18.)]),
    (11308, BEHIND, 2, &[p(11, 64, 64, 1, 200, &[(1, 3, 1), (2, 3, 1), (3, 3, 1), (4, 3, 1), (5, 3, 1)]).at(2., -18.)]),
    (11308, BEHIND, 4, &[p(11, 64, 64, 1, 100, &[(9, 3, 1), (10, 3, 1)]).at(2., -18.)]),
    (11308, BEHIND, 8, &[p(11, 64, 64, 1, 0, &[(6, 3, 1)]).at(2., -18.)]),
    (11308, BEHIND, 16, &[p(11, 64, 64, 1, 0, &[(7, 3, 1)]).at(2., -18.)]),
    (11308, IN_FRONT, 3, &[p(12, 32, 32, 2, 0, &[(19, 1, 1)]).at(-15., 14.)]),
    (11308, IN_FRONT, 4, &[p(12, 32, 32, 2, 100, &[(20, 1, 1), (21, 1, 1)]).at(-15., 14.)]),
    (11308, IN_FRONT, 8, &[p(12, 32, 32, 2, 0, &[(22, 1, 1)]).at(-15., 14.)]),
    (11308, IN_FRONT, 16, &[p(12, 32, 32, 2, 0, &[(23, 1, 1)]).at(-15., 14.)]),
    (14048, BEHIND, 31, &[p(26, 64, 64, 1, 0, &[(2, 5, 1)]).at(31.9, -25.), p(26, 64, 64, 1, 0, &[(2, 4, 1)]).at(-31.9, -25.)]),
    (14048, IN_FRONT, 7, &[p(18, 32, 32, 5, 67, &[(24, 7, 1), (25, 7, 1)]).at(-11., 7.).scale(0.85, 0.85), p(18, 32, 32, 5, 67, &[(25, 7, 1), (24, 7, 1)]).at(11., 7.).scale(0.85, 0.85)]),
    (14048, IN_FRONT, 24, &[p(18, 32, 32, 5, 67, &[(26, 7, 1), (27, 7, 1)]).at(-11., 7.).scale(0.85, 0.85), p(18, 32, 32, 5, 67, &[(27, 7, 1), (26, 7, 1)]).at(11., 7.).scale(0.85, 0.85)]),
    (14068, SHOES, 1, &[p(27, 32, 32, 1, 200, &[(6, 14, 1), (7, 14, 1), (8, 14, 1), (9, 14, 1)]).at(-16., 1.), p(27, 32, 32, 1, 200, &[(6, 15, 1), (7, 15, 1), (8, 15, 1), (9, 15, 1)]).at(16., 1.)]),
    (14068, SHOES, 26, &[p(27, 32, 32, 1, 200, &[(10, 14, 1), (11, 14, 1), (12, 14, 1), (13, 14, 1)]).at(-16., 1.), p(27, 32, 32, 1, 200, &[(10, 15, 1), (11, 15, 1), (12, 15, 1), (13, 15, 1)]).at(16., 1.)]),
    (14068, SHOES, 4, &[p(27, 32, 32, 1, 200, &[(22, 14, 1), (23, 14, 1), (24, 14, 1), (25, 14, 1)]).at(-16., 1.), p(27, 32, 32, 1, 200, &[(22, 15, 1), (23, 15, 1), (24, 15, 1), (25, 15, 1)]).at(16., 1.)]),
    (14070, SHOES, 1, &[p(27, 32, 32, 1, 200, &[(6, 16, 1), (7, 16, 1), (8, 16, 1), (9, 16, 1)]).at(-16., 1.), p(27, 32, 32, 1, 200, &[(6, 17, 1), (7, 17, 1), (8, 17, 1), (9, 17, 1)]).at(16., 1.)]),
    (14070, SHOES, 26, &[p(27, 32, 32, 1, 200, &[(10, 16, 1), (11, 16, 1), (12, 16, 1), (13, 16, 1)]).at(-16., 1.), p(27, 32, 32, 1, 200, &[(10, 17, 1), (11, 17, 1), (12, 17, 1), (13, 17, 1)]).at(16., 1.)]),
    (14070, SHOES, 4, &[p(27, 32, 32, 1, 200, &[(22, 16, 1), (23, 16, 1), (24, 16, 1), (25, 16, 1)]).at(-16., 1.), p(27, 32, 32, 1, 200, &[(22, 17, 1), (23, 17, 1), (24, 17, 1), (25, 17, 1)]).at(16., 1.)]),
];

#[cfg(test)]
#[path = "hands_tests.rs"]
mod tests;
