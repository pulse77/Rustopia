//! Clothes that 5.63 draws from a class of their own: wings, capes, auras, masks and mounts whose
//! picture in items.dat is often only an icon.
//!
//! The table was read out of the 5.63 classes by running their own machine code, taken from the
//! runtime memory image, on a made-up player and noting each `WorldCamera::RenderWithCameraAnim`
//! (14044ff50) call: sheet, cell, place, size, tint, angle and mirroring. Standing still and
//! walking were sampled every 25 ms for 8 seconds; jumping, falling and punching for 2. Motion
//! that did not repeat within that time starts over at the end of it. Short pictures that only
//! play once when the pose begins are in `timed`, like everything else that depends on what the
//! wearer did before. Punching while walking, rising, falling or gliding was sampled later, as was
//! rising after the event of a jump, which ten items wait for, and everything in `SITUATIONS`. The wishful wings 13106 and 13108
//! show a flash of 0.8 s when a punch in the air begins, which is left out. Particles and
//! the abilities of the classes are not in it.
//!
//! `RenderAura`, `RenderBehind` and `RenderInFront` were recorded twice. The game passes them a tint
//! of 0, and many classes draw nothing there for another one; the first recording passed white and
//! missed those. What circles the wearer is in `orbits`.
use crate::{
    avatar::Player,
    avatar_animation::AnimationState,
    emotes::Emote,
    clothing::{
        effects::{Effects, Figure, Motion, Sprite},
        galaxy_aura, orbits, own_pictures, soulbinder, timed, worn_trails,
    },
};

/// The sheets of `TABLE`.
const SHEETS: [&str; 76] = [
    "game/d_aura.rttex",
    "game/player_hair3.rttex",
    "game/player_feet7.rttex",
    "game/particles2.rttex",
    "game/player_hair4.rttex",
    "game/player_feet8.rttex",
    "game/player_faceitem7.rttex",
    "game/player_back2.rttex",
    "game/player_shirt4.rttex",
    "game/player_back3.rttex",
    "game/player_chestitem2.rttex",
    "game/wn_awg.rttex",
    "game/player_hater.rttex",
    "game/player_cosmetics1.rttex",
    "game/io_morele.rttex",
    "game/cp_bcap.rttex",
    "game/ld_phw.rttex",
    "game/player_feet11.rttex",
    "game/ld_bisuna.rttex",
    "game/bk_wradi.rttex",
    "game/gld_lock.rttex",
    "game/io_wav.rttex",
    "game/particles4.rttex",
    "game/es_egchmp.rttex",
    "game/io_phari.rttex",
    "game/sf_pnxcaf.rttex",
    "game/io_pgwn.rttex",
    "game/wn_zod.rttex",
    "game/particles3.rttex",
    "game/particles5.rttex",
    "game/wn_week.rttex",
    "game/wn_quaa.rttex",
    "game/wn_none.rttex",
    "game/wn_guhl.rttex",
    "game/particles6.rttex",
    "game/player_feet14.rttex",
    "game/bf_begchmp.rttex",
    "game/io_rif.rttex",
    "game/particles_large1.rttex",
    "game/wf_ddus.rttex",
    "game/particles_large2.rttex",
    "game/player_feet_monthly1.rttex",
    "game/player_hair5.rttex",
    "game/bt_trans.rttex",
    "game/io_gosb.rttex",
    "game/mi_minbot.rttex",
    "game/particles7.rttex",
    "game/player_cosmetics2.rttex",
    "game/io_gax.rttex",
    "game/player_feet15.rttex",
    "game/pets/p_shorse.rttex",
    "game/particles8.rttex",
    "game/ld_culv.rttex",
    "game/particles_large3.rttex",
    "game/particles_large4.rttex",
    "game/particles9.rttex",
    "game/player_feet16.rttex",
    "game/tf_page1.rttex",
    "game/particles_large5.rttex",
    "game/particles_large6.rttex",
    "game/tf_page2.rttex",
    "game/particles_large7.rttex",
    "game/particles10.rttex",
    "game/particles_large8.rttex",
    "game/particles_large9.rttex",
    "game/player_feet16_icon.rttex",
    "game/player_cosmetics3.rttex",
    "game/particles_large10.rttex",
    "game/particles_large11.rttex",
    "game/player_feet_large1.rttex",
    "game/particles11.rttex",
    "game/particles_large12.rttex",
    "game/particles_large13.rttex",
    "game/bk_wglow.rttex",
    "game/sf_goct.rttex",
    "game/gd_snpw.rttex",
];

const BEHIND: u8 = 0;
const BACKPACK: u8 = 1;
const CHEST_BACK: u8 = 2;
const SHOES: u8 = 3;
const PANTS: u8 = 4;
const SHIRT: u8 = 5;
const FRONTPACK: u8 = 6;
const CHEST: u8 = 7;
const FACE: u8 = 8;
const HAIR: u8 = 9;
const HAT: u8 = 10;
const AURA: u8 = 11;
const IN_FRONT: u8 = 12;
/// Their names, in that order.
#[rustfmt::skip]
const STEPS: [&str; 13] = [
    "RenderBehind", "RenderBackpack", "RenderChestBackItem", "RenderShoes", "RenderPants", "RenderShirt", "RenderFrontpack",
    "RenderChestItem", "RenderFaceItem", "RenderHair", "RenderHat", "RenderAura", "RenderInFront",
];

// What the wearer is doing, as bits of a row.
const IDLE: u16 = 1;
const WALK: u16 = 2;
const PUNCH: u16 = 4;
const RISE: u16 = 8;
const FALL: u16 = 16;
/// Punching meanwhile. Only for items that differ from `PUNCH` then.
const WALK_PUNCH: u16 = 32;
const RISE_PUNCH: u16 = 64;
const FALL_PUNCH: u16 = 128;
/// In the air while the back item is at work, and punching meanwhile, where that differs.
const GLIDE: u16 = 256;
const GLIDE_PUNCH: u16 = 512;
/// Rows that only `SITUATIONS` points at.
const S1: u16 = 1024;
const S2: u16 = 2048;
const NOTHING: u16 = 0;

// Situations, for `SITUATIONS`.
/// In the air with a speed to the side, and punching meanwhile.
const SIDE: u32 = 1;
const SIDE_RISE: u32 = 1 << 1;
const SIDE_FALL: u32 = 1 << 2;
const SIDE_PUNCH: u32 = 1 << 3;
/// Placing a block, like the four moving poses.
const BUILD: u32 = 1 << 4;
const BUILD_WALK: u32 = 1 << 5;
const BUILD_RISE: u32 = 1 << 6;
const BUILD_FALL: u32 = 1 << 7;
/// Afloat.
const SWIM_RISE: u32 = 1 << 8;
const SWIM_FALL: u32 = 1 << 9;
const SWIM_SIDE: u32 = 1 << 10;
const SIT: u32 = 1 << 11;
const DEAD: u32 = 1 << 12;
const HANG: u32 = 1 << 13;
const OUCH: u32 = 1 << 14;
const DANCE: u32 = 1 << 15;
/// Dabbing, flossing and marching.
const DANCES: u32 = 1 << 16;
const SLEEP: u32 = 1 << 17;
const FURIOUS: u32 = 1 << 18;
/// The other emotes.
const EMOTE: u32 = 1 << 19;

// How a piece is placed.
const MIRRORED: u8 = 1;
/// Mirrored the other way when the wearer faces left.
const TURNS: u8 = 2;
/// On the other side when the wearer faces left.
const CHANGES_SIDE: u8 = 4;
/// Turned the other way when the wearer faces left.
const LEANS: u8 = 8;
/// A second one, mirrored, on the other side.
const TWIN: u8 = 16;
/// `at` is the middle of the picture instead of the middle of its bottom edge.
const CENTRED: u8 = 32;
const ADDITIVE: u8 = 64;
/// Left out of the wearer's shadow.
const NO_SHADOW: u8 = 128;

/// One picture. `at` is measured from the middle of the wearer's feet.
#[derive(Clone, Copy)]
struct Piece {
    sheet: u8,
    px: u8,
    /// Milliseconds a cell lasts; 0 picks it by how far the wings are up.
    step: u16,
    /// Column, row and how many steps it stays.
    cells: &'static [(u8, u8, u8)],
    at: [f32; 2],
    scale: [f32; 2],
    rgb: [u8; 3],
    alpha: u8,
    angle: f32,
    pivot: [f32; 2],
    flags: u8,
    /// 0 x, 1 y, 2 width, 3 height, 4 alpha, 5 angle, and the curve in `CURVES` it follows.
    moves: &'static [(u8, u16)],
}
const fn p(sheet: u8, px: u8, step: u16, cells: &'static [(u8, u8, u8)], x: f32, y: f32) -> Piece {
    Piece {
        sheet,
        px,
        step,
        cells,
        at: [x, y],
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

    fn cell(&self, ms: u64, wing: u32) -> [u32; 2] {
        let total = self.cells.iter().map(|c| u64::from(c.2)).sum::<u64>().max(1);
        let mut n = if self.step == 0 { u64::from(wing) } else { ms / u64::from(self.step) } % total;
        for &(x, y, times) in self.cells {
            if n < u64::from(times) {
                return [u32::from(x), u32::from(y)];
            }
            n -= u64::from(times);
        }
        [0; 2]
    }

    fn draw(&self, fig: Figure, left: bool, wing: u32, out: &mut Vec<Sprite<'static>>) {
        let mut v =
            [self.at[0], self.at[1], self.scale[0], self.scale[1], f32::from(self.alpha), self.angle];
        for &(what, curve) in self.moves {
            v[what as usize] = follow(&CURVES[curve as usize], fig.ms);
        }
        let [x, y, w, h, alpha, angle] = v;
        let has = |flag: u8| self.flags & flag != 0;
        let side = if left && has(CHANGES_SIDE) { -1. } else { 1. };
        let lean = if left && has(LEANS) { -1. } else { 1. };
        let flipped = has(MIRRORED) != (left && has(TURNS));
        let tint = std::array::from_fn(|i| {
            let own = if i < 3 { f32::from(self.rgb[i]) } else { alpha.clamp(0., 255.) };
            (f32::from(fig.tint[i]) * own / 255.) as u8
        });
        if tint[3] == 0 || fig.shadow && has(NO_SHADOW) {
            return;
        }
        let one = Sprite {
            asset: SHEETS[self.sheet as usize],
            cell: self.cell(fig.ms, wing),
            size: [u32::from(self.px); 2],
            anchor: [fig.center + x * side, fig.bottom + y],
            alignment: if has(CENTRED) { 1 } else { 2 },
            scale: [w, h],
            tint,
            angle: angle * lean,
            pivot: [self.pivot[0] * side, self.pivot[1]],
            flipped,
            additive: has(ADDITIVE),
        };
        out.push(one);
        if has(TWIN) {
            out.push(Sprite { anchor: [fig.center - x * side, one.anchor[1]], flipped: !flipped, ..one });
        }
    }
}

/// A value over time: its period and its corners.
type Curve = (u32, &'static [(u32, f32)]);

fn follow(&(period, corners): &Curve, ms: u64) -> f32 {
    let t = (ms % u64::from(period.max(1))) as f32;
    for pair in corners.windows(2) {
        let ((t0, a), (t1, b)) = (pair[0], pair[1]);
        let (t0, t1) = (t0 as f32, t1 as f32);
        if t < t1 {
            return a + (b - a) * (t - t0) / (t1 - t0);
        }
    }
    corners.last().map_or(0., |c| c.1)
}

fn rows(id: u16) -> &'static [Row] {
    let start = TABLE.partition_point(|row| row.0 < id);
    let end = TABLE.partition_point(|row| row.0 <= id);
    &TABLE[start..end]
}

/// The poses that fit, the best one first; an item is drawn in the first one it has rows for.
fn poses(m: Motion, gliding: bool) -> [u16; 3] {
    let moving = if !m.on_ground {
        if m.velocity[1] <= 0. { RISE } else { FALL }
    } else if m.velocity[0] != 0. {
        WALK
    } else {
        IDLE
    };
    let glide = if m.on_ground || !gliding { 0 } else { GLIDE };
    if !m.punching {
        return [glide, moving, 0];
    }
    let both = match moving {
        WALK => WALK_PUNCH,
        RISE => RISE_PUNCH,
        FALL => FALL_PUNCH,
        _ => 0,
    };
    [if glide != 0 { GLIDE_PUNCH } else { 0 }, both, PUNCH]
}

fn situation(player: &Player, m: Motion) -> u32 {
    let aside = m.velocity[0] != 0.;
    let up = m.velocity[1] <= 0.;
    if player.extra.seat.sitting {
        return SIT;
    }
    match player.pose.state {
        AnimationState::Dead => return DEAD,
        _ if m.punching => return if aside && !m.on_ground { SIDE_PUNCH } else { 0 },
        _ if player.pose.interaction.is_some() => {
            return match (m.on_ground, aside, up) {
                (true, false, _) => BUILD,
                (true, true, _) => BUILD_WALK,
                (_, _, true) => BUILD_RISE,
                _ => BUILD_FALL,
            };
        }
        AnimationState::Swim if aside => return SWIM_SIDE,
        AnimationState::Swim => return if up { SWIM_RISE } else { SWIM_FALL },
        AnimationState::Emote(emote) => {
            return match emote {
                Emote::Dance => DANCE,
                Emote::Dab | Emote::Floss | Emote::March => DANCES,
                Emote::Sleep => SLEEP,
                Emote::Furious => FURIOUS,
                Emote::WallHang => HANG,
                Emote::Ouch => OUCH,
                _ => EMOTE,
            };
        }
        _ => (),
    }
    match (m.on_ground || !aside, up) {
        (true, _) => 0,
        (_, true) => SIDE | SIDE_RISE,
        _ => SIDE | SIDE_FALL,
    }
}

/// The poses of an item, `usual` unless `SITUATIONS` has another one for where its wearer is.
fn elsewhere(id: u16, list: u8, situation: u32, usual: [u16; 3]) -> [u16; 3] {
    let start = SITUATIONS.partition_point(|entry| entry.0 < id);
    let mut own = SITUATIONS[start..].iter().take_while(|entry| entry.0 == id);
    own.find(|entry| entry.1 == list && entry.2 & situation != 0).map_or(usual, |entry| [entry.3, 0, 0])
}

const LION_CAPES: [(u16, u32, [u16; 4]); 3] = [
    // The cape, its row, and the hair, shirt, trousers and shoes of its set.
    (13838, 0, [13870, 13868, 13866, 13864]),
    (13836, 1, [13878, 13876, 13874, 13872]),
    (13840, 2, [13886, 13884, 13882, 13880]),
];

/// The cape of a whole lion dancer set has legs of its own (5.63 `LionDancerCapeRenderObject::
/// Update` 1401a0060 and its constructor).
fn lion_legs(id: u16, player: &Player, m: Motion, ms: u64) -> Option<[u32; 2]> {
    let (_, row, set) = LION_CAPES.into_iter().find(|cape| cape.0 == id)?;
    let worn = player.looks();
    if [7, 1, 2, 3].map(|slot: usize| worn[slot]) != set {
        return None;
    }
    let step = (ms / 100) as u32;
    Some(match player.pose.emote() {
        Some(Emote::Dance | Emote::Dab | Emote::Floss | Emote::March) => [6 + step % 10, 4 + row],
        _ if !m.on_ground => [if m.velocity[1] <= 0. { 4 } else { 5 }, 4 + row],
        _ if m.velocity[0].abs() > 0.1 => [step % 4, 4 + row],
        _ => [12, 1 + row],
    })
}

/// What the worn items draw during `list`, one of the original's `Render...` steps. Auras come
/// with "RenderBehind", so "RenderAura" is always empty.
pub fn layers(list: &str, player: &Player, fig: Figure, fx: &Effects) -> Vec<Sprite<'static>> {
    let list = match list {
        // AvatarRenderer::Render calls RenderAura (140402433) and then RenderBehind (140402a4c)
        // before it draws anything of the body.
        "RenderBehind" => {
            let mut out = pieces(AURA, player, fig, fx);
            out.extend(pieces(BEHIND, player, fig, fx));
            return out;
        }
        _ => match STEPS.iter().position(|step| *step == list) {
            Some(step) if step != AURA as usize => step as u8,
            _ => return Vec::new(),
        },
    };
    pieces(list, player, fig, fx)
}

fn pieces(list: u8, player: &Player, fig: Figure, fx: &Effects) -> Vec<Sprite<'static>> {
    let motion = Motion::of(player);
    let usual = poses(motion, fx.back_active());
    let situation = situation(player, motion);
    // Face items move with the head, hair and hats half as far.
    let share = match list {
        FACE => 1.,
        HAIR | HAT => 0.5,
        _ => 0.,
    };
    let mut fig = fig;
    fig.center += player.pose.head[0] * share;
    fig.bottom += player.pose.head[1] * share;
    let dye = player.pose.appearance.hair_dye;
    if list == HAIR && dye != 0 && !fig.shadow && fig.tint[3] > 0xe0 {
        // ColorCombine 140d0e070: every byte a + b - 255.
        let dye = crate::avatar_render::color(dye);
        fig.tint = std::array::from_fn(|i| (u16::from(fig.tint[i]) + u16::from(dye[i])).saturating_sub(255) as u8);
    }
    let mut out = Vec::new();
    // The tenth item has a class like the nine others.
    for id in player.looks().into_iter().chain([player.custom.other]) {
        if id == galaxy_aura::ITEM {
            match list {
                AURA => galaxy_aura::behind(fig, &mut out),
                IN_FRONT => galaxy_aura::in_front(fig, &mut out),
                _ => (),
            }
        }
        if matches!(list, AURA | IN_FRONT) {
            // A mannequin has no clock of its own.
            let ms = match player.clothing_punches.cauldron {
                own if id == orbits::CAULDRON && own > 0. => own as u64,
                _ => fig.ms,
            };
            orbits::draw(id, list == AURA, Figure { ms, ..fig }, &mut out);
            worn_trails::draw(id, list == AURA, player, fig, &mut out);
            if id == soulbinder::ITEM {
                soulbinder::draw(player, list == AURA, motion, fig, &mut out);
            }
        }
        // From 5.43 `SamillesAbductorRenderObject::RenderInFront`, not from the recording.
        if id == 11134 && player.extra.seat.sitting {
            continue;
        }
        let mine = || rows(id).iter().filter(|row| id != 0 && row.1 == list);
        let poses = elsewhere(id, list, situation, usual);
        let pose = poses.into_iter().find(|pose| mine().any(|row| row.2 & pose != 0)).unwrap_or(0);
        let start = out.len();
        for row in mine().filter(|row| row.2 & pose != 0) {
            for piece in row.3 {
                piece.draw(fig, motion.left, fx.wing_frame(), &mut out);
            }
        }
        if list == BACKPACK && let Some(cell) = lion_legs(id, player, motion, fig.ms) {
            if let Some(cape) = out[start..].last_mut() {
                cape.cell = cell;
            }
        }
        timed::draw(id, STEPS[list as usize], player, motion, fig, &mut out);
        own_pictures::draw(id, STEPS[list as usize], player, motion, fig, &mut out);
        super::ghosts::shine(id, player, &mut out, fig);
        worn_trails::crown_glow(id, player, &mut out, fig);
    }
    out
}

/// How far below its place the whole wearer is drawn (negative is up) because of the items here,
/// on top of what `clothing::effects::hover` already gives. The two are added; like `hover`, it is
/// not for somebody who sits, lies in bed or is transformed. Measured by running
/// `AvatarRenderData::GetClotingAvatarOffset` (5.63 1403b9d70) for every item of `TABLE`; the
/// items that are not here got 0. Heights of different slots add up.
pub fn lift(player: &Player, ms: u64) -> f32 {
    let worn = player.looks();
    let wave = ((ms % 1000) as f32 / 1000. * std::f32::consts::TAU).sin();
    // Punching meanwhile changes nothing for these, except for the bike 13162.
    let walking = player.grounded && player.velocity[0] != 0.;
    let punching = Motion::of(player).punching;
    // A running engine: while the wearer stands still, one frame every 100 ms is up to 1 px off.
    let rattle = if player.velocity == [0.; 2] && ms % 100 < 17 {
        (ms / 100 * 7919 % 201) as f32 / 100. - 1.
    } else {
        0.
    };
    let shoes = match worn[3] {
        6298 | 8898 | 8900 | 8902 | 8904 => -3. - wave,
        // `hover` has the other -5 and -2 of these two.
        10890 | 11356 => -3. - wave,
        10666 => -5. + wave,
        12050 => -6. - wave,
        11468 | 11532 => -13. - wave,
        11140 => -30. - wave,
        12268 => -10. + rattle,
        13966 => -6. + rattle,
        13564 => -2. + rattle,
        12636 if walking => -4.,
        13162 if walking && !punching => -7.,
        // The centaur's trot.
        13120 if walking => [-6., -8.][(ms / 200 % 2) as usize],
        13824 | 13826 => -22.,
        12042 | 13258 | 13260 | 13642 => -12.,
        13162 | 13644 => -9.,
        10688 | 11722 | 12238 | 12636 | 13058 => -8.,
        11670 | 13120 => -7.,
        13684 | 13942 => -6.,
        12890 => -5.5,
        13334 | 13498 | 13604 | 14024 => -5.,
        13264 => -4.5,
        13322 | 13406 => -4.,
        _ => 0.,
    };
    let body = if matches!(worn[8], 11750 | 11752) || worn[1] == 12378 { -8. } else { 0. };
    let hair = if worn[7] == 13320 { -8. } else { 0. };
    shoes + body + hair
}

/// Whether the ordinary picture of the item in `slot` is not drawn, because its class draws
/// something else or nothing.
pub fn replaces(player: &Player, slot: usize) -> bool {
    let id = player.looks()[slot];
    HIDDEN.contains(&id)
        || id == galaxy_aura::ITEM
        || !timed::sheets(id).is_empty()
        || own_pictures::replaces(id)
        || (!rows(id).is_empty() && !WITH_ORDINARY.contains(&id))
}

/// Bare feet show under these shoes although their class draws them.
pub fn bare_feet(player: &Player) -> bool {
    BARE_FEET.contains(&player.looks()[3])
}

/// The sheets item `id` needs besides its own.
pub fn sheets(id: u16) -> Vec<&'static str> {
    if id == galaxy_aura::ITEM {
        return galaxy_aura::SHEETS.to_vec();
    }
    // Their feet, `mounts::claw_lift`.
    if id == 6294 {
        return vec!["game/player_feet7.rttex"];
    }
    let mut all: Vec<_> =
        rows(id).iter().flat_map(|row| row.3).map(|piece| SHEETS[piece.sheet as usize]).collect();
    all.extend(orbits::sheets(id));
    if id == soulbinder::ITEM {
        all.extend(soulbinder::SHEETS);
    }
    all.extend(timed::sheets(id));
    all.extend(own_pictures::sheets(id));
    all.extend(worn_trails::sheets(id));
    all.sort_unstable();
    all.dedup();
    all
}

/// Auras made of particles alone; their items.dat picture is an icon.
const HIDDEN: &[u16] = &[9428, 9712, 10644, 10726, 11050];
/// The class only adds to the ordinary picture. 9648 never learns which item it is for (5.63
/// `1401c8ed0` leaves +0x24 alone), so nothing replaces its shoes.
#[rustfmt::skip]
const WITH_ORDINARY: &[u16] = &[9618, 9648, 10748, 10810, 11140, 11770, 12000, 12224, 12344, 12346, 12380, 12388, 12390, 12642, 12644, 12878, 13220, 13268, 13334, 13940, 14024];
const BARE_FEET: &[u16] = &[11468, 11532, 11722];

#[rustfmt::skip]
static CURVES: &[Curve] = &[
    (1800, &[(0, 0.), (175, 0.), (200, 255.), (350, 255.), (375, 0.), (525, 0.), (550, 255.), (700, 255.), (725, 0.), (875, 0.), (900, 255.), (1075, 255.), (1100, 0.), (1250, 0.), (1275, 255.), (1425, 255.), (1450, 0.), (1600, 0.), (1625, 255.), (1775, 255.), (1800, 0.)]),
    (725, &[(0, 255.), (25, 255.), (50, 0.), (575, 0.), (600, 255.), (725, 255.)]),
    (725, &[(0, 0.), (200, 0.), (225, 255.), (375, 255.), (400, 0.), (725, 0.)]),
    (100, &[(0, 0.), (100, 0.)]),
    (725, &[(0, 0.), (25, 0.), (50, 255.), (200, 255.), (225, 0.), (375, 0.), (400, 255.), (575, 255.), (600, 0.), (725, 0.)]),
    (950, &[(0, 0.2), (300, 1.), (725, 0.1), (950, 0.2)]),
    (950, &[(0, 0.8), (300, 0.), (725, 0.9), (950, 0.8)]),
    (2750, &[(0, 21.6), (750, 18.4), (1025, 18.), (1375, 18.5), (2225, 21.8), (2475, 22.), (2750, 21.6)]),
    (1975, &[(0, 2.), (175, 0.2), (225, -0.4), (250, -1.), (475, -3.6), (625, -4.7), (750, -5.), (875, -4.7), (1000, -3.8), (1425, 1.1), (1600, 2.6), (1775, 3.), (1975, 2.)]),
    (2000, &[(0, 18.4), (275, 18.), (525, 18.2), (1300, 21.2), (1675, 22.), (1975, 21.6), (2000, 18.4)]),
    (2000, &[(0, -1.), (275, -4.), (375, -4.7), (500, -5.), (625, -4.7), (750, -3.8), (1225, 1.6), (1425, 2.9), (1550, 2.9), (1675, 2.4), (1825, 1.1), (2000, -1.)]),
    (2475, &[(0, -54.7), (475, -56.6), (775, -57.2), (1100, -56.9), (1675, -54.7), (1950, -54.1), (2200, -54.1), (2475, -54.7)]),
    (100, &[(0, 1.257), (100, 1.257)]),
    (2425, &[(0, 1.25), (325, 1.261), (825, 1.327), (1175, 1.35), (1500, 1.339), (2425, 1.25)]),
    (2000, &[(0, -55.6), (350, -56.9), (575, -57.2), (900, -56.9), (1475, -54.7), (1750, -54.1), (1975, -54.1), (2000, -55.6)]),
    (2000, &[(0, 1.3), (575, 1.35), (900, 1.339), (1750, 1.252), (1975, 1.252), (2000, 1.3)]),
    (2000, &[(0, -58.8), (350, -60.), (575, -60.4), (900, -60.), (1475, -57.9), (1750, -57.3), (1975, -57.3), (2000, -58.8)]),
    (100, &[(0, 1.157), (100, 1.157)]),
    (2000, &[(0, 1.4), (575, 1.45), (900, 1.439), (1750, 1.352), (1975, 1.352), (2000, 1.4)]),
    (100, &[(0, 45.), (100, 45.)]),
    (1475, &[(0, 32.), (150, 0.), (300, 17.), (425, 63.), (750, 222.), (825, 248.), (900, 255.), (975, 248.), (1075, 222.), (1475, 32.)]),
    (2000, &[(0, 248.), (100, 254.), (225, 230.), (325, 191.), (600, 52.), (700, 17.), (800, 0.), (875, 2.), (1000, 32.), (1350, 202.), (1525, 252.), (1625, 252.), (1725, 230.), (1825, 191.), (1975, 114.), (2000, 248.)]),
    (100, &[(0, 255.), (25, 0.), (75, 0.), (100, 255.)]),
    (975, &[(0, -16.8), (150, -17.7), (275, -18.), (400, -17.7), (700, -16.), (825, -16.1), (975, -16.8)]),
    (1975, &[(0, 31.), (150, 79.), (225, 108.), (250, 128.), (475, 211.), (600, 242.), (725, 255.), (825, 252.), (975, 225.), (1425, 61.), (1600, 14.), (1800, 2.), (1975, 31.)]),
    (100, &[(0, 18.), (100, 18.)]),
    (100, &[(0, 1.), (100, 1.)]),
    (100, &[(0, -18.), (100, -18.)]),
    (100, &[(0, -102.), (25, -101.), (75, -101.), (100, -102.)]),
    (100, &[(0, 1.009), (100, 1.009)]),
    (100, &[(0, 102.), (25, 101.), (75, 101.), (100, 102.)]),
    (2000, &[(0, -102.), (25, -101.), (75, -101.), (100, -100.), (150, -100.), (175, -99.), (250, -99.), (275, -98.), (325, -98.), (350, -97.), (400, -97.), (425, -96.), (500, -96.), (525, -95.), (575, -95.), (600, -94.), (650, -94.), (675, -93.), (750, -93.), (775, -92.), (825, -92.), (850, -91.), (900, -91.), (925, -90.), (1000, -90.), (1025, -89.), (1075, -89.), (1100, -88.), (1150, -88.), (1175, -87.), (1250, -87.), (1275, -86.), (1325, -86.), (1350, -85.), (1400, -85.), (1425, -84.), (1500, -84.), (1525, -83.), (1575, -83.), (1600, -82.), (1650, -82.), (1675, -81.), (1750, -81.), (1775, -80.), (1825, -80.), (1850, -79.), (1900, -79.), (1925, -78.), (1975, -78.), (2000, -102.)]),
    (2000, &[(0, 102.), (25, 101.), (75, 101.), (100, 100.), (150, 100.), (175, 99.), (250, 99.), (275, 98.), (325, 98.), (350, 97.), (400, 97.), (425, 96.), (500, 96.), (525, 95.), (575, 95.), (600, 94.), (650, 94.), (675, 93.), (750, 93.), (775, 92.), (825, 92.), (850, 91.), (900, 91.), (925, 90.), (1000, 90.), (1025, 89.), (1075, 89.), (1100, 88.), (1150, 88.), (1175, 87.), (1250, 87.), (1275, 86.), (1325, 86.), (1350, 85.), (1400, 85.), (1425, 84.), (1500, 84.), (1525, 83.), (1575, 83.), (1600, 82.), (1650, 82.), (1675, 81.), (1750, 81.), (1775, 80.), (1825, 80.), (1850, 79.), (1900, 79.), (1925, 78.), (1975, 78.), (2000, 102.)]),
    (1000, &[(0, -7.), (125, -4.2), (200, -3.2), (250, -3.), (300, -3.2), (375, -4.2), (600, -9.3), (675, -10.6), (725, -10.9), (800, -10.8), (850, -10.2), (1000, -7.)]),
    (1000, &[(0, 0.75), (125, 0.927), (200, 0.988), (250, 1.), (300, 0.988), (375, 0.927), (600, 0.603), (675, 0.527), (725, 0.503), (775, 0.503), (850, 0.548), (900, 0.603), (1000, 0.75)]),
    (1000, &[(0, 8.2), (150, 9.8), (275, 10.2), (400, 9.4), (650, 6.6), (750, 6.2), (850, 6.6), (1000, 8.2)]),
    (1000, &[(0, -13.4), (150, -16.6), (200, -17.2), (275, -17.4), (325, -17.), (400, -15.8), (625, -10.6), (700, -9.6), (750, -9.4), (850, -10.2), (1000, -13.4)]),
    (1000, &[(0, 0.35), (100, 0.203), (150, 0.148), (200, 0.112), (275, 0.103), (325, 0.127), (400, 0.203), (625, 0.527), (700, 0.588), (750, 0.6), (800, 0.588), (850, 0.552), (900, 0.497), (1000, 0.35)]),
    (1000, &[(0, 4.5), (150, 1.7), (250, 1.), (300, 1.2), (375, 2.), (600, 6.6), (675, 7.6), (725, 8.), (775, 8.), (850, 7.3), (1000, 4.5)]),
    (2000, &[(0, 3.1), (425, 4.7), (625, 5.), (775, 4.8), (1175, 3.3), (1375, 3.), (1575, 3.3), (1975, 4.8), (2000, 3.1)]),
    (2000, &[(0, -27.7), (450, -24.5), (625, -24.), (800, -24.5), (1175, -27.3), (1375, -28.), (1575, -27.3), (1975, -24.4), (2000, -27.7)]),
    (2000, &[(0, -44.9), (425, -43.3), (625, -43.), (775, -43.2), (1175, -44.7), (1375, -45.), (1575, -44.7), (1975, -43.2), (2000, -44.9)]),
    (700, &[(0, 0.), (250, 0.), (275, 255.), (350, 255.), (375, 0.), (400, 255.), (500, 255.), (525, 0.), (700, 0.)]),
    (350, &[(0, 0.), (150, 0.), (175, 255.), (250, 255.), (275, 0.), (350, 0.)]),
    (700, &[(0, 255.), (25, 0.), (50, 255.), (150, 255.), (175, 0.), (600, 0.), (625, 255.), (700, 255.)]),
    (700, &[(0, 0.), (25, 255.), (50, 0.), (700, 0.)]),
    (1975, &[(0, 30.), (150, 78.), (225, 107.), (250, 127.), (475, 210.), (600, 241.), (750, 255.), (900, 241.), (1025, 210.), (1425, 60.), (1600, 13.), (1800, 1.), (1975, 30.)]),
    (2000, &[(0, 127.), (275, 224.), (375, 245.), (500, 255.), (625, 245.), (725, 224.), (1225, 44.), (1425, 3.), (1550, 1.), (1675, 18.), (1825, 60.), (2000, 127.)]),
    (100, &[(0, 255.), (50, 255.), (75, 0.), (100, 255.)]),
    (2475, &[(0, 141.), (175, 230.), (200, 255.), (1200, 255.), (1700, 0.), (2200, 0.), (2475, 141.)]),
    (4950, &[(0, 63.), (175, 19.), (200, 255.), (225, 0.), (1200, 0.), (2200, 255.), (4200, 255.), (4950, 63.)]),
    (8250, &[(0, 0.), (1250, 0.), (2250, 255.), (3475, 255.), (3500, 0.), (8250, 0.)]),
    (2975, &[(0, 95.), (375, 255.), (1575, 255.), (2125, 21.), (2150, 170.), (2175, 0.), (2750, 0.), (2975, 95.)]),
    (8250, &[(0, 0.), (1850, 0.), (2450, 255.), (3475, 255.), (3500, 0.), (8250, 0.)]),
    (500, &[(0, 16.), (175, 16.), (200, 15.), (275, 15.), (300, 16.), (500, 16.)]),
    (2000, &[(0, 127.), (175, 255.), (825, 255.), (875, 225.), (1125, 29.), (1175, 0.), (1825, 0.), (1875, 29.), (2000, 127.)]),
    (700, &[(0, 0.), (400, 0.), (425, 255.), (475, 255.), (500, 0.), (700, 0.)]),
    (700, &[(0, 0.), (475, 0.), (500, 255.), (575, 255.), (600, 0.), (700, 0.)]),
    (700, &[(0, 0.), (575, 0.), (600, 255.), (675, 255.), (700, 0.)]),
    (700, &[(0, 255.), (75, 255.), (100, 0.), (675, 0.), (700, 255.)]),
    (700, &[(0, 0.), (75, 0.), (100, 255.), (175, 255.), (200, 0.), (700, 0.)]),
    (700, &[(0, 0.), (175, 0.), (200, 255.), (275, 255.), (300, 0.), (700, 0.)]),
    (700, &[(0, 0.), (275, 0.), (300, 255.), (375, 255.), (400, 0.), (700, 0.)]),
    (2000, &[(0, 127.), (300, 179.), (475, 191.), (700, 179.), (1150, 98.), (1400, 66.), (1700, 75.), (2000, 127.)]),
    (2000, &[(0, 0.), (1000, 255.), (1975, 255.), (2000, 0.)]),
    (12000, &[(0, 3.), (6000, 253.), (12000, 3.)]),
    (12000, &[(0, 252.), (6000, 2.), (12000, 252.)]),
    (2500, &[(0, 0.), (500, 0.), (1000, 255.), (2000, 255.), (2500, 0.)]),
    (2500, &[(0, 0.), (500, 0.), (1000, 253.), (2000, 253.), (2500, 0.)]),
    (3500, &[(0, 250.), (2000, 250.), (2500, 0.), (3000, 0.), (3500, 250.)]),
    (8250, &[(0, 0.), (2800, 0.), (3300, 250.), (3475, 250.), (3500, 0.), (8250, 0.)]),
    (1275, &[(0, -42.9), (175, -42.9), (575, -41.2), (725, -41.), (850, -41.2), (1275, -42.9)]),
    (1325, &[(0, -23.), (150, -22.9), (550, -21.3), (700, -21.), (875, -21.3), (1325, -23.)]),
    (1375, &[(0, -23.), (150, -22.9), (550, -21.3), (725, -21.), (1375, -23.)]),
    (1425, &[(0, 1.), (700, 3.), (850, 2.8), (1250, 1.3), (1425, 1.)]),
    (1475, &[(0, 1.), (175, 1.3), (575, 2.8), (725, 3.), (900, 2.7), (1300, 1.2), (1475, 1.)]),
    (1000, &[(0, -42.), (150, -43.6), (250, -44.), (350, -43.6), (600, -40.8), (725, -40.), (850, -40.4), (1000, -42.)]),
    (1000, &[(0, -22.), (150, -23.6), (250, -24.), (350, -23.6), (600, -20.8), (725, -20.), (850, -20.4), (1000, -22.)]),
    (1000, &[(0, 2.), (150, 0.4), (250, 0.), (350, 0.4), (600, 3.2), (725, 4.), (850, 3.6), (1000, 2.)]),
    (2000, &[(0, 1.), (475, 2.7), (650, 3.), (800, 2.8), (1200, 1.3), (1375, 1.), (1575, 1.3), (1975, 2.8), (2000, 1.)]),
    (2000, &[(0, 2.9), (425, 1.3), (625, 1.), (775, 1.2), (1175, 2.7), (1375, 3.), (1575, 2.7), (1975, 1.2), (2000, 2.9)]),
    (8250, &[(0, 255.), (3475, 255.), (3500, 0.), (3700, 255.), (8250, 255.)]),
    (2000, &[(0, 255.), (200, 0.), (1975, 0.), (2000, 255.)]),
    (1200, &[(0, 127.), (175, 227.), (300, 254.), (375, 244.), (450, 216.), (725, 49.), (850, 4.), (925, 1.), (1000, 17.), (1075, 49.), (1200, 127.)]),
    (2475, &[(0, 59.), (300, 159.), (525, 220.), (675, 246.), (825, 255.), (975, 246.), (1125, 220.), (1700, 52.), (1925, 8.), (2050, 0.), (2225, 8.), (2475, 59.)]),
    (2000, &[(0, 127.), (325, 220.), (475, 246.), (625, 255.), (775, 246.), (925, 220.), (1500, 52.), (1725, 8.), (1975, 4.), (2000, 127.)]),
    (8250, &[(0, 90.), (3475, 90.), (3500, 9.), (3550, 24.4), (3625, 42.2), (3700, 55.1), (3775, 64.6), (3950, 77.8), (4200, 85.8), (4850, 89.7), (8250, 90.)]),
    (2000, &[(0, 81.), (100, 53.1), (200, 34.9), (325, 20.6), (500, 9.8), (675, 4.7), (925, 1.6), (1925, 0.), (1975, 0.), (2000, 81.)]),
    (975, &[(0, -0.2), (150, 0.7), (275, 1.), (400, 0.7), (700, -0.9), (825, -0.9), (975, -0.2)]),
    (975, &[(0, 0.2), (150, -0.7), (275, -1.), (400, -0.7), (700, 0.9), (825, 0.9), (975, 0.2)]),
    (8250, &[(0, 15.), (3475, 15.), (3500, 1.5), (3775, 10.8), (4200, 14.3), (8250, 15.)]),
    (2000, &[(0, 13.5), (200, 5.8), (500, 1.6), (1875, 0.), (1975, 0.), (2000, 13.5)]),
    (425, &[(0, 0.), (25, 0.), (225, 255.), (425, 0.)]),
    (1475, &[(0, 119.), (350, 0.), (1075, 255.), (1475, 119.)]),
    (1975, &[(0, -15.), (175, -16.8), (225, -17.4), (250, -18.), (475, -20.6), (625, -21.7), (750, -22.), (875, -21.7), (1000, -20.8), (1425, -15.9), (1600, -14.4), (1775, -14.), (1975, -15.)]),
    (2000, &[(0, -18.), (175, -20.1), (300, -21.2), (500, -22.), (625, -21.7), (750, -20.8), (1225, -15.4), (1425, -14.1), (1550, -14.), (1675, -14.6), (1825, -15.9), (2000, -18.)]),
    (1025, &[(0, -28.8), (500, -32.), (525, -25.6), (1025, -28.8)]),
    (1025, &[(0, -21.6), (500, -20.), (525, -23.2), (1025, -21.6)]),
    (1025, &[(0, 1.3), (500, 1.5), (525, 1.1), (1025, 1.3)]),
    (1025, &[(0, 1.4), (500, 1.5), (525, 1.3), (1025, 1.4)]),
    (1025, &[(0, 127.), (500, 0.), (525, 255.), (1025, 127.)]),
    (1025, &[(0, 28.8), (500, 32.), (525, 25.6), (1025, 28.8)]),
    (1025, &[(0, 127.), (500, 255.), (525, 0.), (1025, 127.)]),
    (1000, &[(0, -30.7), (175, -31.8), (200, -25.6), (1000, -30.7)]),
    (1000, &[(0, -20.6), (175, -20.1), (200, -23.2), (1000, -20.6)]),
    (1000, &[(0, 1.42), (175, 1.49), (200, 1.1), (1000, 1.42)]),
    (1000, &[(0, 1.46), (175, 1.495), (200, 1.3), (1000, 1.46)]),
    (1000, &[(0, 204.), (175, 248.), (200, 0.), (1000, 204.)]),
    (1000, &[(0, 30.7), (175, 31.8), (200, 25.6), (1000, 30.7)]),
    (1000, &[(0, -18.), (150, -16.4), (250, -16.), (350, -16.4), (600, -19.2), (725, -20.), (850, -19.6), (1000, -18.)]),
    (4925, &[(0, 69.), (275, 111.), (300, 127.), (775, 199.), (1175, 241.), (1550, 255.), (1850, 246.), (2125, 223.), (3275, 55.), (3750, 8.), (3975, 0.), (4350, 8.), (4925, 69.)]),
    (2000, &[(0, 127.), (675, 223.), (950, 246.), (1250, 255.), (1625, 241.), (1975, 205.), (2000, 127.)]),
    (100, &[(0, 156.), (25, 255.), (75, 255.), (100, 156.)]),
    (2000, &[(0, -15.), (100, 0.5), (200, 10.6), (325, 18.6), (500, 24.5), (925, 29.1), (1900, 30.), (1975, 30.), (2000, -15.)]),
    (2000, &[(0, 16.1), (875, 18.7), (1975, 21.3), (2000, 16.1)]),
    (100, &[(0, 0.502), (100, 0.502)]),
    (2000, &[(0, -16.1), (875, -18.7), (1975, -21.3), (2000, -16.1)]),
    (100, &[(0, 28.8), (100, 28.8)]),
    (100, &[(0, 0.9), (100, 0.9)]),
    (100, &[(0, -28.8), (100, -28.8)]),
    (2000, &[(0, 29.8), (1000, 27.3), (1975, 25.3), (2000, 29.8)]),
    (100, &[(0, 0.931), (100, 0.931)]),
    (2000, &[(0, -29.8), (1000, -27.3), (1975, -25.3), (2000, -29.8)]),
    (1975, &[(0, 0.878), (250, 0.85), (1250, 0.95), (1975, 0.878)]),
    (3600, &[(0, 0.), (3600, 360.)]),
    (2500, &[(0, 33.), (650, 219.), (775, 242.), (925, 254.), (1075, 249.), (1250, 221.), (1825, 53.), (2025, 12.), (2275, 1.), (2500, 33.)]),
    (360000, &[(0, 0.), (360000, 360.)]),
    (2500, &[(0, 222.), (650, 36.), (775, 13.), (925, 1.), (1075, 6.), (1250, 34.), (1825, 202.), (2025, 243.), (2275, 254.), (2500, 222.)]),
    (360000, &[(0, 0.), (360000, -360.)]),
    (4800, &[(0, 50.), (650, 48.), (800, 45.), (1550, 41.), (2550, 41.), (4050, 50.), (4800, 50.)]),
    (400, &[(0, 0.), (175, 0.), (200, 255.), (275, 255.), (300, 0.), (400, 0.)]),
    (450, &[(0, 0.), (200, 0.), (225, 255.), (350, 255.), (375, 0.), (450, 0.)]),
    (450, &[(0, 0.), (350, 0.), (375, 255.), (425, 255.), (450, 0.)]),
    (450, &[(0, 255.), (50, 255.), (75, 0.), (425, 0.), (450, 255.)]),
    (450, &[(0, 0.), (50, 0.), (75, 255.), (175, 255.), (200, 0.), (450, 0.)]),
    (6000, &[(0, 0.), (6000, 360.)]),
    (2571, &[(0, 0.), (2571, 360.)]),
    (3000, &[(0, -25.6), (400, -23.8), (700, -23.2), (1050, -23.6), (1875, -27.3), (2200, -28.), (2550, -27.6), (3000, -25.6)]),
    (3000, &[(0, 0.925), (400, 0.869), (700, 0.85), (1050, 0.864), (1900, 0.981), (2200, 1.), (2550, 0.986), (3000, 0.925)]),
    (3000, &[(0, 172.), (400, 138.), (700, 127.), (1100, 138.), (1825, 200.), (2175, 216.), (2550, 208.), (3000, 172.)]),
    (800, &[(0, 255.), (199, 255.), (200, 0.), (399, 0.), (400, 255.), (599, 255.), (600, 0.), (799, 0.), (800, 255.)]),
    (800, &[(0, 255.), (199, 255.), (200, 0.), (399, 0.), (400, 0.), (599, 0.), (600, 0.), (799, 0.), (800, 255.)]),
    (800, &[(0, 0.), (199, 0.), (200, 255.), (399, 255.), (400, 255.), (599, 255.), (600, 255.), (799, 255.), (800, 0.)]),
    (2975, &[(0, 1.232), (875, 1.3), (1250, 1.289), (2250, 1.202), (2625, 1.205), (2975, 1.232)]),
    (2500, &[(0, 1.25), (575, 1.3), (900, 1.289), (1825, 1.2), (2150, 1.211), (2500, 1.25)]),
    (4000, &[(0, 0.), (475, 171.), (500, -180.), (1000, 0.), (3000, 0.), (3500, -180.), (3525, 171.), (4000, 0.)]),
    (350, &[(0, 1.357), (50, 1.), (175, 1.), (200, 0.929), (250, 0.571), (275, 0.714), (325, 1.429), (350, 1.357)]),
    (350, &[(0, 1.), (25, 1.), (50, 0.786), (75, 1.), (100, 1.), (125, 0.964), (175, 0.607), (200, 0.643), (250, 1.357), (275, 1.393), (325, 1.036), (350, 1.)]),
    (350, &[(0, 1.), (25, 1.), (50, 0.929), (75, 0.821), (100, 0.643), (125, 0.571), (175, 1.286), (200, 1.429), (250, 1.071), (275, 1.), (350, 1.)]),
    (8250, &[(0, -6.), (3475, -6.), (3500, -0.2), (4075, -6.), (8250, -6.)]),
    (8250, &[(0, -38.), (3475, -38.), (3500, -32.2), (4075, -38.), (8250, -38.)]),
    (8250, &[(0, 26.), (3475, 26.), (3500, 31.8), (4075, 26.), (8250, 26.)]),
    (2000, &[(0, -10.), (25, -35.), (50, -45.), (1975, -45.), (2000, -10.)]),
    (2000, &[(0, -10.), (125, -135.), (1975, -135.), (2000, -10.)]),
    (2000, &[(0, -10.), (75, -85.), (100, -90.), (1975, -90.), (2000, -10.)]),
    (2475, &[(0, -57.9), (475, -59.8), (775, -60.4), (1100, -60.), (1675, -57.9), (1950, -57.3), (2200, -57.3), (2475, -57.9)]),
    (2425, &[(0, 1.35), (325, 1.361), (825, 1.427), (1175, 1.45), (1500, 1.439), (2425, 1.35)]),
];

/// What to draw in situations the poses above leave out, where the recording differs from the
/// pose that `poses` gives: item, step, situations, pose. Sorted by item.
#[rustfmt::skip]
static SITUATIONS: &[(u16, u8, u32, u16)] = &[
    (6298, SHOES, SIDE | SIDE_PUNCH | SWIM_SIDE, WALK),
    (6300, HAT, DANCE, S1),
    (6758, BACKPACK, HANG, IDLE),
    (6758, BACKPACK, SIDE_RISE, S1),
    (6758, BACKPACK, SIDE_FALL, S2),
    (6758, FRONTPACK, HANG, IDLE),
    (6966, SHOES, BUILD_FALL | BUILD_RISE | BUILD_WALK | HANG | OUCH | SWIM_FALL | SWIM_RISE | SWIM_SIDE, IDLE),
    (7084, BACKPACK, BUILD_FALL | BUILD_RISE | HANG | OUCH | SWIM_FALL | SWIM_RISE | SWIM_SIDE, IDLE),
    (7100, SHOES, BUILD_FALL | BUILD_RISE | BUILD_WALK | HANG | OUCH | SWIM_FALL | SWIM_RISE | SWIM_SIDE, IDLE),
    (7106, FACE, SLEEP, S1),
    (7196, BACKPACK, BUILD | BUILD_FALL | BUILD_RISE | DANCE | DANCES | DEAD | EMOTE | FURIOUS | HANG | OUCH | SLEEP | SWIM_FALL | SWIM_RISE | SWIM_SIDE, WALK),
    (7216, HAT, BUILD | BUILD_FALL | BUILD_RISE | BUILD_WALK | DANCE | DANCES | DEAD | EMOTE | FURIOUS | HANG | OUCH | SLEEP | SWIM_FALL | SWIM_RISE | SWIM_SIDE, PUNCH),
    (7836, CHEST_BACK, HANG, IDLE),
    (7836, CHEST_BACK, BUILD_FALL | OUCH | SWIM_FALL | SWIM_SIDE, RISE),
    (7836, FACE, HANG, IDLE),
    (7836, FACE, BUILD_FALL | OUCH | SWIM_FALL | SWIM_SIDE, RISE),
    (7838, CHEST_BACK, HANG, IDLE),
    (7838, CHEST_BACK, BUILD_FALL | OUCH | SWIM_FALL | SWIM_SIDE, RISE),
    (7838, FACE, HANG, IDLE),
    (7838, FACE, BUILD_FALL | OUCH | SWIM_FALL | SWIM_SIDE, RISE),
    (7840, CHEST_BACK, HANG, IDLE),
    (7840, CHEST_BACK, BUILD_FALL | OUCH | SWIM_FALL | SWIM_SIDE, RISE),
    (7840, FACE, HANG, IDLE),
    (7840, FACE, BUILD_FALL | OUCH | SWIM_FALL | SWIM_SIDE, RISE),
    (7842, CHEST_BACK, HANG, IDLE),
    (7842, CHEST_BACK, BUILD_FALL | OUCH | SWIM_FALL | SWIM_SIDE, RISE),
    (7842, FACE, HANG, IDLE),
    (7842, FACE, BUILD_FALL | OUCH | SWIM_FALL | SWIM_SIDE, RISE),
    (8372, HAT, SLEEP, S1),
    (8576, BACKPACK, BUILD | BUILD_FALL | BUILD_RISE | DANCE | DANCES | DEAD | EMOTE | FURIOUS | HANG | OUCH | SLEEP | SWIM_FALL | SWIM_RISE | SWIM_SIDE, PUNCH),
    (8578, BACKPACK, BUILD | BUILD_FALL | BUILD_RISE | DANCE | DANCES | DEAD | EMOTE | FURIOUS | HANG | OUCH | SLEEP | SWIM_FALL | SWIM_RISE | SWIM_SIDE, PUNCH),
    (8580, BACKPACK, BUILD | BUILD_FALL | BUILD_RISE | DANCE | DANCES | DEAD | EMOTE | FURIOUS | HANG | OUCH | SLEEP | SWIM_FALL | SWIM_RISE | SWIM_SIDE, PUNCH),
    (8582, BACKPACK, BUILD | BUILD_FALL | BUILD_RISE | DANCE | DANCES | DEAD | EMOTE | FURIOUS | HANG | OUCH | SLEEP | SWIM_FALL | SWIM_RISE | SWIM_SIDE, PUNCH),
    (8954, IN_FRONT, SLEEP, NOTHING),
    (9006, IN_FRONT, HANG, IDLE),
    (9006, IN_FRONT, SIT | SLEEP, NOTHING),
    (9132, HAT, BUILD_FALL | BUILD_RISE | HANG | OUCH | SWIM_FALL | SWIM_RISE | SWIM_SIDE, IDLE),
    (9444, HAT, FURIOUS, S1),
    (9446, BACKPACK, HANG, IDLE),
    (9652, SHIRT, BUILD_FALL | BUILD_RISE | BUILD_WALK | HANG | OUCH | SWIM_FALL | SWIM_RISE | SWIM_SIDE, IDLE),
    (9730, BEHIND, HANG, IDLE),
    (9730, BEHIND, SIT, NOTHING),
    (9736, HAT, BUILD | DANCE | DANCES | DEAD | EMOTE | FURIOUS | SLEEP, WALK),
    (9760, BACKPACK, BUILD_FALL | BUILD_RISE | HANG | OUCH | SWIM_FALL | SWIM_RISE | SWIM_SIDE, IDLE),
    (10054, BACKPACK, BUILD | DANCE | DANCES | DEAD | EMOTE | FURIOUS | SLEEP, WALK),
    (10166, HAT, SLEEP, S1),
    (10166, HAT, SIDE | SIDE_PUNCH | SWIM_SIDE, WALK),
    (10168, BACKPACK, BUILD_FALL | BUILD_RISE | HANG | OUCH | SWIM_FALL | SWIM_RISE | SWIM_SIDE, IDLE),
    (10170, BACKPACK, HANG, IDLE),
    (10182, BACKPACK, HANG, IDLE),
    (10182, BACKPACK, DANCE, WALK),
    (10212, HAIR, HANG, IDLE),
    (10236, SHOES, SIDE | SIDE_PUNCH | SWIM_SIDE, WALK),
    (10332, AURA, DEAD, NOTHING),
    (10338, BACKPACK, HANG, IDLE),
    (10426, BACKPACK, HANG, IDLE),
    (10500, BACKPACK, HANG, IDLE),
    (10632, CHEST_BACK, HANG, NOTHING),
    (10632, CHEST, HANG, NOTHING),
    (10634, CHEST_BACK, HANG, NOTHING),
    (10634, CHEST, HANG, NOTHING),
    (10684, BACKPACK, HANG, IDLE),
    (10684, BACKPACK, BUILD_FALL | BUILD_RISE | SWIM_FALL | SWIM_RISE | SWIM_SIDE, RISE_PUNCH),
    (10688, SHOES, SIT, NOTHING),
    (10718, BACKPACK, BUILD_FALL | BUILD_RISE | HANG | OUCH | SWIM_FALL | SWIM_RISE | SWIM_SIDE, IDLE),
    (10806, BACKPACK, BUILD | BUILD_FALL | BUILD_RISE | BUILD_WALK | DANCE | DANCES | DEAD | EMOTE | FURIOUS | HANG | OUCH | SLEEP | SWIM_FALL | SWIM_RISE | SWIM_SIDE, PUNCH),
    (10890, SHOES, SIDE | SWIM_SIDE, WALK),
    (11012, SHOES, HANG, NOTHING),
    (11012, IN_FRONT, SIT, NOTHING),
    (11048, CHEST_BACK, HANG, IDLE),
    (11048, CHEST, HANG, IDLE),
    (11132, HAT, HANG, IDLE),
    (11134, IN_FRONT, SIT | SLEEP, NOTHING),
    (11140, BEHIND, SIT, NOTHING),
    (11166, BEHIND, HANG, IDLE),
    (11232, AURA, DEAD, NOTHING),
    (11242, HAT, HANG, IDLE),
    (11300, BACKPACK, HANG, IDLE),
    (11302, CHEST_BACK, HANG, FALL),
    (11302, CHEST, HANG, FALL),
    (11318, CHEST_BACK, HANG, IDLE),
    (11318, CHEST, HANG, IDLE),
    (11352, AURA, BUILD_FALL | BUILD_RISE | HANG | OUCH | SWIM_FALL | SWIM_RISE | SWIM_SIDE, IDLE),
    (11386, AURA, DEAD, NOTHING),
    (11504, BACKPACK, BUILD_FALL | BUILD_RISE | HANG | OUCH | SWIM_FALL | SWIM_RISE | SWIM_SIDE, IDLE),
    (11536, FACE, DANCE, S1),
    (11546, FACE, BUILD_FALL | BUILD_RISE | HANG | OUCH | SWIM_FALL | SWIM_RISE | SWIM_SIDE, IDLE),
    (11594, BACKPACK, HANG, IDLE),
    (11670, SHOES, SIT, NOTHING),
    (11766, BACKPACK, HANG, IDLE),
    (11906, HAT, HANG, IDLE),
    (11908, HAT, HANG, IDLE),
    (11992, BACKPACK, BUILD_FALL | BUILD_RISE | HANG | OUCH | SWIM_FALL | SWIM_RISE, IDLE),
    (11992, BACKPACK, SIDE_PUNCH | SWIM_SIDE, WALK),
    (11992, FRONTPACK, HANG, IDLE),
    (11992, FRONTPACK, BUILD_FALL | BUILD_RISE | SWIM_FALL | SWIM_RISE, RISE_PUNCH),
    (11992, FRONTPACK, SIDE_PUNCH, WALK),
    (12042, SHOES, SIDE | SIDE_PUNCH | SWIM_SIDE, WALK),
    (12174, BACKPACK, BUILD_FALL | BUILD_RISE | HANG | OUCH | SWIM_FALL | SWIM_RISE | SWIM_SIDE, IDLE),
    (12238, SHOES, HANG, IDLE),
    (12238, SHOES, SIT, NOTHING),
    (12298, HAT, SIDE | SIDE_PUNCH | SWIM_SIDE, WALK),
    (12306, FRONTPACK, SLEEP, NOTHING),
    (12378, SHIRT, SIDE | SIDE_PUNCH | SWIM_SIDE, WALK),
    (12380, AURA, DEAD, NOTHING),
    (12380, IN_FRONT, DEAD, NOTHING),
    (12388, AURA, DEAD, NOTHING),
    (12388, IN_FRONT, DEAD, NOTHING),
    (12390, AURA, DEAD, NOTHING),
    (12390, IN_FRONT, DEAD, NOTHING),
    (12392, BACKPACK, SIT, NOTHING),
    (12392, IN_FRONT, SIT, NOTHING),
    (12406, BACKPACK, BUILD_FALL | BUILD_RISE | HANG | OUCH | SWIM_FALL | SWIM_RISE | SWIM_SIDE, IDLE),
    (12630, CHEST_BACK, HANG, IDLE),
    (12630, CHEST, HANG, IDLE),
    (12636, BEHIND, SIT, NOTHING),
    (12636, BEHIND, SIDE | SIDE_PUNCH | SWIM_SIDE, WALK),
    (12636, PANTS, SIT, NOTHING),
    (12636, PANTS, SIDE | SIDE_PUNCH | SWIM_SIDE, WALK),
    (12834, BEHIND, HANG, IDLE),
    (12834, SHIRT, HANG, IDLE),
    (12836, BEHIND, HANG, IDLE),
    (12836, SHIRT, HANG, IDLE),
    (12842, BACKPACK, HANG, IDLE),
    (12848, BACKPACK, HANG, IDLE),
    (12864, BACKPACK, HANG, IDLE),
    (12892, BACKPACK, HANG, IDLE),
    (13002, FRONTPACK, SLEEP, NOTHING),
    (13022, BEHIND, HANG, IDLE),
    (13022, IN_FRONT, HANG, IDLE),
    (13024, BEHIND, HANG, IDLE),
    (13024, IN_FRONT, HANG, IDLE),
    (13058, SHOES, BUILD_WALK, IDLE),
    (13120, SHOES, HANG, IDLE),
    (13120, SHOES, DANCE, S1),
    (13120, SHOES, SIDE | SIDE_PUNCH | SWIM_SIDE, WALK),
    (13140, BACKPACK, HANG, IDLE),
    (13162, BEHIND, BUILD_WALK, IDLE),
    (13162, BEHIND, SIT, NOTHING),
    (13162, PANTS, BUILD_WALK, IDLE),
    (13162, PANTS, SIT, NOTHING),
    (13258, SHOES, HANG, IDLE),
    (13258, SHOES, SIT, NOTHING),
    (13260, SHOES, HANG, IDLE),
    (13260, SHOES, SIT, NOTHING),
    (13264, SHOES, HANG, IDLE),
    (13268, IN_FRONT, SIDE | SWIM_SIDE, WALK),
    (13320, BEHIND, DEAD, NOTHING),
    (13320, BEHIND, SIDE | SWIM_SIDE, WALK),
    (13320, HAIR, SIDE | SWIM_SIDE, WALK),
    (13322, SHOES, HANG, IDLE),
    (13322, IN_FRONT, HANG, IDLE),
    (13322, IN_FRONT, SIT, NOTHING),
    (13334, IN_FRONT, BUILD_FALL | BUILD_RISE | HANG | OUCH | SWIM_FALL | SWIM_RISE | SWIM_SIDE, NOTHING),
    (13372, BACKPACK, HANG, IDLE),
    (13406, SHOES, HANG, IDLE),
    (13418, BACKPACK, BUILD_FALL | BUILD_RISE | SWIM_FALL | SWIM_RISE | SWIM_SIDE, RISE_PUNCH),
    (13422, BEHIND, SIT, NOTHING),
    (13432, BACKPACK, BUILD | BUILD_FALL | BUILD_RISE | BUILD_WALK | DANCE | DANCES | DEAD | EMOTE | FURIOUS | HANG | OUCH | SLEEP | SWIM_FALL | SWIM_RISE | SWIM_SIDE, PUNCH),
    (13498, SHOES, HANG, IDLE),
    (13500, HAT, HANG, IDLE),
    (13604, BEHIND, SIT, NOTHING),
    (13604, SHOES, SIT, NOTHING),
    (13642, SHOES, BUILD_WALK, IDLE),
    (13642, IN_FRONT, BUILD_WALK, IDLE),
    (13642, IN_FRONT, SIT, NOTHING),
    (13644, BEHIND, SIT, NOTHING),
    (13644, PANTS, SIT, NOTHING),
    (13684, BEHIND, SIT, NOTHING),
    (13714, BACKPACK, DANCE|DANCES, S1),
    (13716, AURA, BUILD_FALL | BUILD_RISE | HANG | OUCH | SWIM_FALL | SWIM_RISE | SWIM_SIDE, IDLE),
    (13716, AURA, DEAD, NOTHING),
    (13716, AURA, DANCE|DANCES, S1),
    (13718, AURA, BUILD_FALL | BUILD_RISE | HANG | OUCH | SWIM_FALL | SWIM_RISE | SWIM_SIDE, IDLE),
    (13718, AURA, DEAD, NOTHING),
    (13718, AURA, DANCE|DANCES, S1),
    (13824, PANTS, SIT, NOTHING),
    (13826, PANTS, SIT, NOTHING),
    (13940, BEHIND, DEAD, NOTHING),
    (14024, IN_FRONT, BUILD_FALL | BUILD_RISE | HANG | OUCH | SWIM_FALL | SWIM_RISE | SWIM_SIDE, NOTHING),
    (14052, CHEST_BACK, HANG, IDLE),
    (14052, CHEST, HANG, IDLE),
    (14230, BEHIND, HANG, IDLE),
    (14230, BEHIND, DEAD | SIT, NOTHING),
    (14288, BACKPACK, HANG, IDLE),
    (14288, BACKPACK, DEAD, NOTHING),
    (14290, BACKPACK, HANG, IDLE),
    (14290, BACKPACK, DEAD, NOTHING),
];

/// Item, step, poses, pictures. Sorted by item.
type Row = (u16, u8, u16, &'static [Piece]);
#[rustfmt::skip]
static TABLE: &[Row] = &[
    (5020, IN_FRONT, 31, &[p(0, 64, 160, &[(0, 0, 1), (1, 0, 1), (2, 0, 1), (3, 0, 1)], -2., -30.).scale(1.1, 1.1).flags(32)]),
    (5020, AURA, 31, &[p(0, 64, 160, &[(0, 1, 1), (1, 1, 1), (2, 1, 1), (3, 1, 1)], -2., -30.).scale(1.1, 1.1).flags(160), p(0, 64, 0, &[(2, 2, 1)], 0., -22.).scale(0., 0.).flags(160).moves(&[(2, 123), (3, 123), (5, 124)])]),
    (5322, HAT, 23, &[p(1, 32, 0, &[(0, 2, 1)], 0., -16.).flags(2)]),
    (5322, HAT, 72, &[p(1, 32, 0, &[(1, 2, 1)], 0., -16.).flags(2)]),
    (6298, SHOES, 1, &[p(2, 32, 180, &[(0, 6, 7), (1, 6, 7)], -16., 4.).flags(6), p(2, 32, 180, &[(0, 7, 7), (1, 7, 7)], 16., 4.).flags(6)]),
    (6298, SHOES, 34, &[p(2, 32, 180, &[(0, 6, 3), (1, 6, 3)], -16., 4.).flags(6), p(2, 32, 180, &[(0, 7, 3), (1, 7, 3)], 16., 4.).flags(6)]),
    (6298, SHOES, 28, &[p(2, 32, 180, &[(1, 6, 2), (0, 6, 7), (1, 6, 2)], -16., 4.).flags(6), p(2, 32, 180, &[(1, 7, 2), (0, 7, 7), (1, 7, 2)], 16., 4.).flags(6)]),
    (6298, PANTS, 1, &[p(2, 32, 0, &[(3, 6, 1)], 0., 4.).alpha(0).moves(&[(4, 0)]), p(2, 32, 0, &[(2, 6, 1)], 0., 4.).alpha(0).moves(&[(4, 1)]), p(2, 32, 0, &[(2, 7, 1)], 0., 4.).alpha(0).moves(&[(4, 2)])]),
    (6298, PANTS, 2, &[p(2, 32, 0, &[(3, 6, 1)], 0., 4.).alpha(0).moves(&[(4, 0)]), p(2, 32, 0, &[(2, 6, 1)], 0., 4.).alpha(0).moves(&[(4, 1)]), p(2, 32, 0, &[(2, 7, 1)], 0., 4.).alpha(0).moves(&[(4, 2)])]),
    (6298, PANTS, 4, &[p(2, 32, 0, &[(3, 6, 1)], 0., 4.).alpha(0).moves(&[(4, 4)]), p(2, 32, 0, &[(2, 6, 1)], 0., 4.).alpha(0).moves(&[(4, 1)]), p(2, 32, 0, &[(2, 7, 1)], 0., 4.).alpha(0).moves(&[(4, 2)])]),
    (6298, PANTS, 24, &[p(2, 32, 180, &[(2, 6, 1), (3, 6, 1), (2, 7, 1), (3, 6, 1)], 0., 4.)]),
    (6300, HAT, 31, &[p(4, 32, 200, &[(0, 0, 1), (1, 0, 1), (2, 0, 1), (3, 0, 1)], 0., -16.).flags(2)]),
    (6300, HAT, 1024, &[p(4, 32, 200, &[(0, 0, 1), (1, 0, 1), (2, 0, 1), (3, 0, 1), (4, 0, 1), (5, 0, 1), (6, 0, 1), (7, 0, 1)], 0., -16.).flags(2)]),
    (6338, SHOES, 1, &[p(5, 32, 0, &[(0, 0, 1)], -16., 0.).flags(6), p(5, 32, 0, &[(0, 1, 1)], 16., 0.).flags(6)]),
    (6338, SHOES, 2, &[p(5, 32, 200, &[(0, 0, 1), (1, 0, 1)], -16., 0.).flags(6), p(5, 32, 200, &[(0, 1, 1), (1, 1, 1)], 16., 0.).flags(6)]),
    (6338, SHOES, 4, &[p(5, 32, 0, &[(2, 0, 1)], -16., 0.).flags(6), p(5, 32, 0, &[(2, 1, 1)], 16., 0.).flags(6)]),
    (6338, SHOES, 24, &[p(5, 32, 0, &[(1, 0, 1)], -16., 0.).flags(6), p(5, 32, 0, &[(1, 1, 1)], 16., 0.).flags(6)]),
    (6338, IN_FRONT, 31, &[p(6, 32, 0, &[(0, 1, 1)], 0., -16.).flags(2)]),
    (6758, BACKPACK, 5, &[p(7, 32, 200, &[(0, 7, 1), (1, 7, 1), (2, 7, 1), (3, 7, 1)], 0., 0.).flags(2)]),
    (6758, BACKPACK, 34, &[p(7, 32, 200, &[(0, 7, 1), (1, 7, 1), (2, 7, 1), (3, 7, 1)], -31., 0.).flags(2)]),
    (6758, BACKPACK, 72, &[p(7, 32, 200, &[(0, 7, 1), (1, 7, 1), (2, 7, 1), (3, 7, 1)], 0., 36.).flags(2)]),
    (6758, BACKPACK, 144, &[p(7, 32, 200, &[(0, 7, 1), (1, 7, 1), (2, 7, 1), (3, 7, 1)], 0., -36.).flags(2)]),
    (6758, BACKPACK, 1024, &[p(7, 32, 200, &[(0, 7, 1), (1, 7, 1), (2, 7, 1), (3, 7, 1)], -31., 36.).flags(2)]),
    (6758, BACKPACK, 2048, &[p(7, 32, 200, &[(0, 7, 1), (1, 7, 1), (2, 7, 1), (3, 7, 1)], -31., -36.).flags(2)]),
    (6758, FRONTPACK, 5, &[p(7, 32, 0, &[(4, 7, 1)], 0., 0.).flags(2)]),
    (6758, FRONTPACK, 224, &[]),
    (6966, SHOES, 1, &[p(5, 32, 0, &[(5, 0, 1)], -16., 4.).flags(6), p(5, 32, 0, &[(5, 1, 1)], 16., 4.).flags(6)]),
    (6966, SHOES, 2, &[p(5, 32, 200, &[(5, 0, 1), (6, 0, 1)], -16., 4.).flags(6), p(5, 32, 200, &[(5, 1, 1), (6, 1, 1)], 16., 4.).flags(6)]),
    (6966, SHOES, 4, &[p(5, 32, 200, &[(7, 0, 1), (5, 0, 1)], -16., 4.).flags(6), p(5, 32, 200, &[(7, 1, 1), (5, 1, 1)], 16., 4.).flags(6)]),
    (6966, SHOES, 24, &[p(5, 32, 0, &[(6, 0, 1)], -16., 4.).flags(6), p(5, 32, 0, &[(6, 1, 1)], 16., 4.).flags(6)]),
    (7084, BACKPACK, 7, &[p(9, 32, 200, &[(2, 0, 1), (3, 0, 1), (4, 0, 1), (2, 0, 1), (4, 0, 1), (3, 0, 1)], 0., 0.).flags(2)]),
    (7084, BACKPACK, 8, &[p(9, 32, 200, &[(6, 0, 1), (7, 0, 1)], 0., 0.).flags(2)]),
    (7084, BACKPACK, 16, &[p(9, 32, 200, &[(4, 0, 1), (5, 0, 1)], 0., 0.).flags(2)]),
    (7100, SHOES, 5, &[p(5, 32, 200, &[(2, 4, 1), (3, 4, 1)], -16., 7.).flags(6), p(5, 32, 200, &[(2, 5, 1), (3, 5, 1)], 16., 7.).flags(6)]),
    (7100, SHOES, 2, &[p(5, 32, 200, &[(3, 4, 1), (4, 4, 1)], -16., 7.).flags(6), p(5, 32, 200, &[(3, 5, 1), (4, 5, 1)], 16., 7.).flags(6)]),
    (7100, SHOES, 24, &[p(5, 32, 0, &[(4, 4, 1)], -16., 7.).flags(6), p(5, 32, 0, &[(4, 5, 1)], 16., 7.).flags(6)]),
    (7102, HAT, 3, &[p(4, 32, 40, &[(6, 5, 1), (7, 5, 7), (6, 5, 1), (5, 5, 2), (4, 5, 7), (5, 5, 1), (6, 5, 2), (7, 5, 7), (6, 5, 1), (5, 5, 2), (4, 5, 7), (5, 5, 1), (6, 5, 2), (7, 5, 7), (6, 5, 1), (5, 5, 2), (4, 5, 7), (5, 5, 1), (6, 5, 2), (7, 5, 6), (6, 5, 2), (5, 5, 2), (4, 5, 6), (5, 5, 2), (6, 5, 2), (7, 5, 6), (6, 5, 2), (5, 5, 2), (4, 5, 6), (5, 5, 2), (6, 5, 2), (7, 5, 7), (6, 5, 1), (5, 5, 2), (4, 5, 7), (5, 5, 1), (6, 5, 2), (7, 5, 7), (6, 5, 1), (5, 5, 2), (4, 5, 7), (5, 5, 1), (6, 5, 2), (7, 5, 7), (6, 5, 1), (5, 5, 2), (4, 5, 7), (5, 5, 1), (6, 5, 2), (7, 5, 7), (6, 5, 1), (5, 5, 2), (4, 5, 7), (5, 5, 1), (6, 5, 2), (7, 5, 7), (6, 5, 1), (5, 5, 2), (4, 5, 7), (5, 5, 1), (6, 5, 1)], 0., -16.).flags(2)]),
    (7102, HAT, 28, &[p(4, 32, 40, &[(6, 5, 1), (7, 5, 7), (6, 5, 1), (5, 5, 2), (4, 5, 7), (5, 5, 1), (6, 5, 1)], 0., -16.).flags(2)]),
    (7106, FACE, 31, &[p(6, 32, 300, &[(0, 3, 1), (1, 3, 1), (2, 3, 1), (0, 3, 1)], 0., 0.).flags(2)]),
    (7106, FACE, 1024, &[p(6, 32, 0, &[(2, 3, 1)], 0., 0.).flags(2)]),
    (7192, CHEST_BACK, 31, &[p(10, 32, 200, &[(6, 5, 1), (7, 5, 1)], 0., 0.).flags(2)]),
    (7192, CHEST, 31, &[p(10, 32, 200, &[(6, 5, 1), (7, 5, 1)], 0., 0.).flags(2)]),
    (7192, IN_FRONT, 31, &[p(10, 32, 0, &[(5, 5, 1)], 0., -14.).flags(2)]),
    (7196, BACKPACK, 1, &[p(11, 64, 0, &[(0, 0, 1)], -32., 17.).flags(16)]),
    (7196, BACKPACK, 2, &[p(11, 64, 200, &[(0, 0, 1), (1, 0, 1), (2, 0, 1), (3, 0, 1)], -32., 17.).flags(16)]),
    (7196, BACKPACK, 4, &[p(11, 64, 200, &[(0, 2, 1), (1, 2, 1)], -32., 17.).flags(16)]),
    (7196, BACKPACK, 24, &[p(11, 64, 200, &[(0, 1, 1), (1, 1, 1), (2, 1, 1), (3, 1, 1)], -32., 17.).flags(16)]),
    (7214, BACKPACK, 31, &[p(9, 32, 50, &[(4, 1, 3), (3, 1, 4), (4, 1, 1)], 0., 0.).flags(2)]),
    (7216, HAT, 1, &[p(12, 64, 250, &[(0, 0, 1), (1, 0, 1), (2, 0, 1), (1, 0, 1)], 0., -16.).flags(2)]),
    (7216, HAT, 2, &[p(12, 64, 250, &[(0, 3, 1), (1, 3, 1)], 0., -16.).flags(2)]),
    (7216, HAT, 4, &[p(12, 64, 250, &[(0, 0, 1), (1, 0, 1), (2, 0, 1)], 0., -16.).flags(2)]),
    (7216, HAT, 8, &[p(12, 64, 250, &[(0, 1, 1), (1, 1, 1)], 0., -16.).flags(2)]),
    (7216, HAT, 16, &[p(12, 64, 250, &[(0, 2, 1), (1, 2, 1)], 0., -16.).flags(2)]),
    (7648, BACKPACK, 31, &[p(13, 32, 200, &[(4, 0, 1), (5, 0, 1), (6, 0, 1), (7, 0, 1)], 0., 0.).flags(2)]),
    (7676, BACKPACK, 7, &[p(13, 32, 0, &[(12, 1, 1)], -23., 16.).flags(6).moves(&[(1, 5)]), p(13, 32, 0, &[(13, 1, 1)], 23., 16.).flags(6).moves(&[(1, 6)])]),
    (7676, BACKPACK, 216, &[p(13, 32, 0, &[(12, 1, 1)], -23., 0.).flags(6), p(13, 32, 0, &[(13, 1, 1)], 23., 0.).flags(6)]),
    (7678, BACKPACK, 7, &[p(13, 32, 0, &[(14, 1, 1)], -23., 16.).flags(6).moves(&[(1, 5)]), p(13, 32, 0, &[(15, 1, 1)], 23., 16.).flags(6).moves(&[(1, 6)])]),
    (7678, BACKPACK, 216, &[p(13, 32, 0, &[(14, 1, 1)], -23., 0.).flags(6), p(13, 32, 0, &[(15, 1, 1)], 23., 0.).flags(6)]),
    (7680, BACKPACK, 7, &[p(13, 32, 0, &[(10, 1, 1)], -23., 16.).flags(6).moves(&[(1, 5)]), p(13, 32, 0, &[(11, 1, 1)], 23., 16.).flags(6).moves(&[(1, 6)])]),
    (7680, BACKPACK, 216, &[p(13, 32, 0, &[(10, 1, 1)], -23., 0.).flags(6), p(13, 32, 0, &[(11, 1, 1)], 23., 0.).flags(6)]),
    (7682, BACKPACK, 7, &[p(13, 32, 0, &[(16, 1, 1)], -23., 16.).flags(6).moves(&[(1, 5)]), p(13, 32, 0, &[(17, 1, 1)], 23., 16.).flags(6).moves(&[(1, 6)])]),
    (7682, BACKPACK, 216, &[p(13, 32, 0, &[(16, 1, 1)], -23., 0.).flags(6), p(13, 32, 0, &[(17, 1, 1)], 23., 0.).flags(6)]),
    (7836, CHEST_BACK, 7, &[p(14, 64, 0, &[(1, 1, 1)], 0., 0.).flags(2)]),
    (7836, CHEST_BACK, 8, &[p(14, 64, 100, &[(0, 1, 1), (1, 1, 1), (2, 1, 1), (3, 1, 1), (2, 1, 1)], 0., 0.).flags(2)]),
    (7836, CHEST_BACK, 16, &[p(14, 64, 100, &[(6, 1, 1), (7, 1, 1)], 0., 0.).flags(2)]),
    (7836, CHEST_BACK, 192, &[p(14, 64, 100, &[(0, 1, 1), (1, 1, 1), (2, 1, 1), (3, 1, 1), (2, 1, 1)], 0., 0.).flags(2)]),
    (7836, CHEST_BACK, 768, &[p(14, 64, 100, &[(4, 1, 1), (5, 1, 1)], 0., 0.).flags(2)]),
    (7836, FACE, 3, &[p(14, 64, 0, &[(1, 0, 1)], 0., 0.).flags(2), p(14, 64, 0, &[(8, 0, 1)], 5., 12.).flags(6)]),
    (7836, FACE, 4, &[p(14, 64, 0, &[(1, 0, 1)], 0., 0.).flags(2), p(14, 64, 100, &[(9, 0, 1), (10, 0, 1)], 5., -20.).turned(-116.9, 0., 0.).flags(38)]),
    (7836, FACE, 8, &[p(14, 64, 100, &[(0, 0, 1), (1, 0, 1), (2, 0, 1), (3, 0, 1), (2, 0, 1)], 0., 0.).flags(2), p(14, 64, 0, &[(8, 0, 1)], 5., 12.).flags(6)]),
    (7836, FACE, 16, &[p(14, 64, 100, &[(6, 0, 1), (7, 0, 1)], 0., 0.).flags(2), p(14, 64, 0, &[(8, 0, 1)], 5., 12.).flags(6)]),
    (7836, FACE, 192, &[p(14, 64, 100, &[(0, 0, 1), (1, 0, 1), (2, 0, 1), (3, 0, 1), (2, 0, 1)], 0., 0.).flags(2), p(14, 64, 100, &[(9, 0, 1), (10, 0, 1)], 5., -20.).turned(-116.9, 0., 0.).flags(38)]),
    (7836, FACE, 256, &[p(14, 64, 100, &[(4, 0, 1), (5, 0, 1)], 0., 0.).flags(2), p(14, 64, 0, &[(8, 0, 1)], 5., 12.).flags(6)]),
    (7836, FACE, 512, &[p(14, 64, 100, &[(4, 0, 1), (5, 0, 1)], 0., 0.).flags(2), p(14, 64, 100, &[(9, 0, 1), (10, 0, 1)], 5., -20.).turned(-116.9, 0., 0.).flags(38)]),
    (7838, CHEST_BACK, 7, &[p(14, 64, 0, &[(1, 3, 1)], 0., 0.).flags(2)]),
    (7838, CHEST_BACK, 8, &[p(14, 64, 100, &[(0, 3, 1), (1, 3, 1), (2, 3, 1), (3, 3, 1), (2, 3, 1)], 0., 0.).flags(2)]),
    (7838, CHEST_BACK, 16, &[p(14, 64, 100, &[(6, 3, 1), (7, 3, 1)], 0., 0.).flags(2)]),
    (7838, CHEST_BACK, 192, &[p(14, 64, 100, &[(0, 3, 1), (1, 3, 1), (2, 3, 1), (3, 3, 1), (2, 3, 1)], 0., 0.).flags(2)]),
    (7838, CHEST_BACK, 768, &[p(14, 64, 100, &[(4, 3, 1), (5, 3, 1)], 0., 0.).flags(2)]),
    (7838, FACE, 3, &[p(14, 64, 0, &[(1, 2, 1)], 0., 0.).flags(2), p(14, 64, 0, &[(8, 2, 1)], 5., 12.).flags(6)]),
    (7838, FACE, 4, &[p(14, 64, 0, &[(1, 2, 1)], 0., 0.).flags(2), p(14, 64, 100, &[(9, 2, 1), (10, 2, 1)], 5., -20.).turned(-116.9, 0., 0.).flags(38)]),
    (7838, FACE, 8, &[p(14, 64, 100, &[(0, 2, 1), (1, 2, 1), (2, 2, 1), (3, 2, 1), (2, 2, 1)], 0., 0.).flags(2), p(14, 64, 0, &[(8, 2, 1)], 5., 12.).flags(6)]),
    (7838, FACE, 16, &[p(14, 64, 100, &[(6, 2, 1), (7, 2, 1)], 0., 0.).flags(2), p(14, 64, 0, &[(8, 2, 1)], 5., 12.).flags(6)]),
    (7838, FACE, 192, &[p(14, 64, 100, &[(0, 2, 1), (1, 2, 1), (2, 2, 1), (3, 2, 1), (2, 2, 1)], 0., 0.).flags(2), p(14, 64, 100, &[(9, 2, 1), (10, 2, 1)], 5., -20.).turned(-116.9, 0., 0.).flags(38)]),
    (7838, FACE, 256, &[p(14, 64, 100, &[(4, 2, 1), (5, 2, 1)], 0., 0.).flags(2), p(14, 64, 0, &[(8, 2, 1)], 5., 12.).flags(6)]),
    (7838, FACE, 512, &[p(14, 64, 100, &[(4, 2, 1), (5, 2, 1)], 0., 0.).flags(2), p(14, 64, 100, &[(9, 2, 1), (10, 2, 1)], 5., -20.).turned(-116.9, 0., 0.).flags(38)]),
    (7840, CHEST_BACK, 7, &[p(14, 64, 0, &[(1, 5, 1)], 0., 0.).flags(2)]),
    (7840, CHEST_BACK, 8, &[p(14, 64, 100, &[(0, 5, 1), (1, 5, 1), (2, 5, 1), (3, 5, 1), (2, 5, 1)], 0., 0.).flags(2)]),
    (7840, CHEST_BACK, 16, &[p(14, 64, 100, &[(6, 5, 1), (7, 5, 1)], 0., 0.).flags(2)]),
    (7840, CHEST_BACK, 192, &[p(14, 64, 100, &[(0, 5, 1), (1, 5, 1), (2, 5, 1), (3, 5, 1), (2, 5, 1)], 0., 0.).flags(2)]),
    (7840, CHEST_BACK, 768, &[p(14, 64, 100, &[(4, 5, 1), (5, 5, 1)], 0., 0.).flags(2)]),
    (7840, FACE, 3, &[p(14, 64, 0, &[(1, 4, 1)], 0., 0.).flags(2), p(14, 64, 0, &[(8, 4, 1)], 5., 12.).flags(6)]),
    (7840, FACE, 4, &[p(14, 64, 0, &[(1, 4, 1)], 0., 0.).flags(2), p(14, 64, 100, &[(9, 4, 1), (10, 4, 1)], 5., -20.).turned(-116.9, 0., 0.).flags(38)]),
    (7840, FACE, 8, &[p(14, 64, 100, &[(0, 4, 1), (1, 4, 1), (2, 4, 1), (3, 4, 1), (2, 4, 1)], 0., 0.).flags(2), p(14, 64, 0, &[(8, 4, 1)], 5., 12.).flags(6)]),
    (7840, FACE, 16, &[p(14, 64, 100, &[(6, 4, 1), (7, 4, 1)], 0., 0.).flags(2), p(14, 64, 0, &[(8, 4, 1)], 5., 12.).flags(6)]),
    (7840, FACE, 192, &[p(14, 64, 100, &[(0, 4, 1), (1, 4, 1), (2, 4, 1), (3, 4, 1), (2, 4, 1)], 0., 0.).flags(2), p(14, 64, 100, &[(9, 4, 1), (10, 4, 1)], 5., -20.).turned(-116.9, 0., 0.).flags(38)]),
    (7840, FACE, 256, &[p(14, 64, 100, &[(4, 4, 1), (5, 4, 1)], 0., 0.).flags(2), p(14, 64, 0, &[(8, 4, 1)], 5., 12.).flags(6)]),
    (7840, FACE, 512, &[p(14, 64, 100, &[(4, 4, 1), (5, 4, 1)], 0., 0.).flags(2), p(14, 64, 100, &[(9, 4, 1), (10, 4, 1)], 5., -20.).turned(-116.9, 0., 0.).flags(38)]),
    (7842, CHEST_BACK, 7, &[p(14, 64, 0, &[(1, 7, 1)], 0., 0.).flags(2)]),
    (7842, CHEST_BACK, 8, &[p(14, 64, 100, &[(0, 7, 1), (1, 7, 1), (2, 7, 1), (3, 7, 1), (1, 7, 1)], 0., 0.).flags(2)]),
    (7842, CHEST_BACK, 16, &[p(14, 64, 100, &[(5, 7, 1), (6, 7, 1)], 0., 0.).flags(2)]),
    (7842, CHEST_BACK, 192, &[p(14, 64, 100, &[(0, 7, 1), (1, 7, 1), (2, 7, 1), (3, 7, 1), (1, 7, 1)], 0., 0.).flags(2)]),
    (7842, CHEST_BACK, 768, &[p(14, 64, 100, &[(2, 7, 1), (4, 7, 1)], 0., 0.).flags(2)]),
    (7842, FACE, 3, &[p(14, 64, 0, &[(1, 6, 1)], 0., 0.).flags(2), p(14, 64, 0, &[(8, 6, 1)], 5., 12.).flags(6)]),
    (7842, FACE, 4, &[p(14, 64, 0, &[(1, 6, 1)], 0., 0.).flags(2), p(14, 64, 100, &[(9, 6, 1), (10, 6, 1)], 5., -20.).turned(-116.9, 0., 0.).flags(38)]),
    (7842, FACE, 8, &[p(14, 64, 100, &[(0, 6, 1), (1, 6, 1), (2, 6, 1), (3, 6, 1), (1, 6, 1)], 0., 0.).flags(2), p(14, 64, 0, &[(8, 6, 1)], 5., 12.).flags(6)]),
    (7842, FACE, 16, &[p(14, 64, 100, &[(5, 6, 1), (6, 6, 1)], 0., 0.).flags(2), p(14, 64, 0, &[(8, 6, 1)], 5., 12.).flags(6)]),
    (7842, FACE, 192, &[p(14, 64, 100, &[(0, 6, 1), (1, 6, 1), (2, 6, 1), (3, 6, 1), (1, 6, 1)], 0., 0.).flags(2), p(14, 64, 100, &[(9, 6, 1), (10, 6, 1)], 5., -20.).turned(-116.9, 0., 0.).flags(38)]),
    (7842, FACE, 256, &[p(14, 64, 100, &[(2, 6, 1), (4, 6, 1)], 0., 0.).flags(2), p(14, 64, 0, &[(8, 6, 1)], 5., 12.).flags(6)]),
    (7842, FACE, 512, &[p(14, 64, 100, &[(2, 6, 1), (4, 6, 1)], 0., 0.).flags(2), p(14, 64, 100, &[(9, 6, 1), (10, 6, 1)], 5., -20.).turned(-116.9, 0., 0.).flags(38)]),
    (8372, HAT, 3, &[p(13, 32, 100, &[(27, 6, 1), (26, 6, 3), (27, 6, 1), (28, 6, 1), (27, 6, 1), (26, 6, 13), (27, 6, 1), (28, 6, 1), (27, 6, 1), (26, 6, 1), (27, 6, 1), (28, 6, 1)], 0., -16.).flags(2)]),
    (8372, HAT, 4, &[p(13, 32, 0, &[(29, 6, 1)], 0., -16.).flags(2)]),
    (8372, HAT, 24, &[p(13, 32, 100, &[(26, 6, 4), (27, 6, 1), (28, 6, 1), (27, 6, 1), (26, 6, 1), (27, 6, 1), (28, 6, 1), (27, 6, 1), (26, 6, 3), (27, 6, 1), (28, 6, 1), (27, 6, 1), (26, 6, 1)], 0., -16.).flags(2)]),
    (8372, HAT, 1024, &[p(13, 32, 0, &[(28, 6, 1)], 0., -16.).flags(2)]),
    (8420, FACE, 31, &[p(13, 32, 0, &[(10, 7, 1)], 0., 0.).flags(2)]),
    (8420, IN_FRONT, 31, &[p(13, 32, 0, &[(10, 7, 1)], 0., 0.).flags(2)]),
    (8422, FACE, 31, &[p(13, 32, 0, &[(11, 7, 1)], 0., -16.).flags(2)]),
    (8422, IN_FRONT, 31, &[p(13, 32, 0, &[(11, 7, 1)], 0., -16.).flags(2)]),
    (8424, HAIR, 31, &[p(13, 32, 0, &[(12, 7, 1)], 0., -16.).flags(2)]),
    (8424, IN_FRONT, 31, &[p(13, 32, 0, &[(12, 7, 1)], 0., -16.).flags(2)]),
    (8486, BEHIND, 3, &[p(13, 32, 25, &[(23, 7, 5), (24, 7, 22), (23, 7, 5), (22, 7, 5), (21, 7, 22), (22, 7, 5), (23, 7, 5), (24, 7, 22), (23, 7, 5), (22, 7, 5), (21, 7, 21), (22, 7, 6), (23, 7, 5), (24, 7, 21), (23, 7, 6), (22, 7, 5), (21, 7, 22), (22, 7, 5), (23, 7, 5), (24, 7, 22), (23, 7, 5), (22, 7, 5), (21, 7, 22), (22, 7, 5), (23, 7, 5), (24, 7, 22), (23, 7, 5), (22, 7, 5), (21, 7, 22), (22, 7, 5)], -4., -20.).flags(6)]),
    (8486, BEHIND, 28, &[p(13, 32, 25, &[(23, 7, 5), (24, 7, 22), (23, 7, 5), (22, 7, 5), (21, 7, 22), (22, 7, 5)], -4., -20.).flags(6)]),
    (8496, HAT, 31, &[p(13, 32, 400, &[(25, 7, 1), (26, 7, 1), (27, 7, 1), (28, 7, 1)], 0., -16.).flags(2)]),
    (8576, BACKPACK, 34, &[p(15, 64, 200, &[(0, 1, 1), (1, 1, 1), (2, 1, 1), (3, 1, 1)], 0., 0.).flags(2)]),
    (8576, BACKPACK, 4, &[p(15, 64, 0, &[(0, 0, 1)], 0., 0.).flags(2)]),
    (8576, BACKPACK, 8, &[p(15, 64, 0, &[(1, 0, 1)], 0., 0.).flags(2)]),
    (8576, BACKPACK, 16, &[p(15, 64, 0, &[(2, 0, 1)], 0., 0.).flags(2)]),
    (8578, BACKPACK, 34, &[p(15, 64, 200, &[(0, 3, 1), (1, 3, 1), (2, 3, 1), (3, 3, 1)], 0., 0.).flags(2)]),
    (8578, BACKPACK, 4, &[p(15, 64, 0, &[(0, 2, 1)], 0., 0.).flags(2)]),
    (8578, BACKPACK, 8, &[p(15, 64, 0, &[(1, 2, 1)], 0., 0.).flags(2)]),
    (8578, BACKPACK, 16, &[p(15, 64, 0, &[(2, 2, 1)], 0., 0.).flags(2)]),
    (8580, BACKPACK, 34, &[p(15, 64, 200, &[(0, 5, 1), (1, 5, 1), (2, 5, 1), (3, 5, 1)], 0., 0.).flags(2)]),
    (8580, BACKPACK, 4, &[p(15, 64, 0, &[(0, 4, 1)], 0., 0.).flags(2)]),
    (8580, BACKPACK, 8, &[p(15, 64, 0, &[(1, 4, 1)], 0., 0.).flags(2)]),
    (8580, BACKPACK, 16, &[p(15, 64, 0, &[(2, 4, 1)], 0., 0.).flags(2)]),
    (8582, BACKPACK, 34, &[p(15, 64, 200, &[(0, 7, 1), (1, 7, 1), (2, 7, 1), (3, 7, 1)], 0., 0.).flags(2)]),
    (8582, BACKPACK, 4, &[p(15, 64, 0, &[(0, 6, 1)], 0., 0.).flags(2)]),
    (8582, BACKPACK, 8, &[p(15, 64, 0, &[(1, 6, 1)], 0., 0.).flags(2)]),
    (8582, BACKPACK, 16, &[p(15, 64, 0, &[(2, 6, 1)], 0., 0.).flags(2)]),
    (8588, HAIR, 31, &[p(16, 64, 200, &[(0, 0, 1), (1, 0, 1), (0, 1, 1), (1, 0, 1)], 0., 0.).flags(2)]),
    (8810, HAT, 27, &[p(13, 32, 0, &[(20, 10, 1)], 0., -16.).flags(2)]),
    (8810, HAT, 4, &[p(13, 32, 0, &[(21, 10, 1)], 0., -16.).flags(2)]),
    (8898, SHOES, 31, &[p(17, 32, 0, &[(4, 4, 1)], 0., 14.).flags(2), p(17, 32, 0, &[(5, 4, 1)], 0., 14.).flags(2)]),
    (8900, SHOES, 31, &[p(17, 32, 0, &[(2, 4, 1)], 0., 14.).flags(2), p(17, 32, 0, &[(3, 4, 1)], 0., 14.).flags(2)]),
    (8902, SHOES, 31, &[p(17, 32, 0, &[(6, 4, 1)], 0., 14.).flags(2), p(17, 32, 0, &[(7, 4, 1)], 0., 14.).flags(2)]),
    (8904, SHOES, 31, &[p(17, 32, 0, &[(0, 4, 1)], 0., 14.).flags(2), p(17, 32, 0, &[(1, 4, 1)], 0., 14.).flags(2)]),
    (8954, IN_FRONT, 3, &[p(13, 32, 400, &[(9, 12, 1), (10, 12, 1), (11, 12, 1), (12, 12, 1)], 0., 16.).flags(6).moves(&[(0, 7), (1, 8)])]),
    (8954, IN_FRONT, 28, &[p(13, 32, 400, &[(9, 12, 1), (10, 12, 1), (11, 12, 1), (12, 12, 1)], 0., 16.).flags(6).moves(&[(0, 9), (1, 10)])]),
    (9006, IN_FRONT, 3, &[p(18, 64, 0, &[(0, 0, 1)], 0., 0.).scale(0., 0.).flags(98).moves(&[(1, 11), (2, 12), (3, 13)])]),
    (9006, IN_FRONT, 4, &[p(18, 64, 0, &[(1, 0, 1)], 0., 0.).scale(0., 0.).flags(98).moves(&[(1, 14), (2, 12), (3, 15)])]),
    (9006, IN_FRONT, 24, &[p(18, 64, 0, &[(0, 0, 1)], 0., 0.).scale(0., 0.).flags(98).moves(&[(1, 16), (2, 17), (3, 18)])]),
    (9006, IN_FRONT, 192, &[p(18, 64, 0, &[(1, 0, 1)], 0., 0.).scale(0., 0.).flags(98).moves(&[(1, 155), (2, 17), (3, 156)])]),
    (9064, BACKPACK, 31, &[p(13, 32, 200, &[(5, 13, 1), (6, 13, 1), (7, 13, 1), (8, 13, 1)], 0., 0.).flags(2)]),
    (9132, HAT, 7, &[p(13, 32, 0, &[(11, 14, 1)], 0., -16.).flags(2)]),
    (9132, HAT, 24, &[p(13, 32, 50, &[(12, 14, 1), (13, 14, 1), (14, 14, 1), (13, 14, 1)], 0., -16.).flags(2)]),
    (9190, BACKPACK, 31, &[p(13, 32, 200, &[(0, 15, 1), (1, 15, 1), (2, 15, 1), (3, 15, 1)], 0., 0.).flags(2)]),
    (9210, IN_FRONT, 31, &[p(19, 32, 200, &[(0, 0, 1), (1, 0, 1), (2, 0, 1), (3, 0, 1)], 0., -18.).scale(1.8, 1.8).flags(32).moves(&[(5, 19)])]),
    (9210, AURA, 31, &[p(73, 32, 0, &[(0, 0, 1)], 0., -16.).scale(2., 2.).flags(160).moves(&[(4, 125), (5, 126)]), p(73, 32, 0, &[(1, 0, 1)], 0., -16.).scale(2., 2.).flags(160).moves(&[(4, 127), (5, 128)]), p(19, 32, 200, &[(0, 1, 1), (1, 1, 1), (2, 1, 1), (3, 1, 1)], 0., -18.).scale(1.8, 1.8).flags(160).moves(&[(5, 129)])]),
    (9320, BACKPACK, 31, &[p(13, 32, 200, &[(12, 16, 1), (13, 16, 1), (14, 16, 1), (15, 16, 1)], 0., 0.).flags(2)]),
    (9320, FRONTPACK, 31, &[p(13, 32, 0, &[(16, 16, 1)], 0., 0.).flags(2)]),
    (9322, BACKPACK, 3, &[p(13, 32, 200, &[(17, 16, 1), (18, 16, 1), (19, 16, 1), (20, 16, 1)], 0., 0.).flags(2), p(13, 32, 200, &[(21, 16, 1), (22, 16, 1), (23, 16, 1), (24, 16, 1)], 0., 0.).alpha(0).flags(2).moves(&[(4, 20)])]),
    (9322, BACKPACK, 28, &[p(13, 32, 200, &[(17, 16, 1), (18, 16, 1), (19, 16, 1), (20, 16, 1)], 0., 0.).flags(2), p(13, 32, 200, &[(21, 16, 1), (22, 16, 1), (23, 16, 1), (24, 16, 1)], 0., 0.).alpha(0).flags(2).moves(&[(4, 21)])]),
    (9322, FRONTPACK, 31, &[p(13, 32, 0, &[(25, 16, 1)], 0., 0.).flags(2)]),
    (9344, BEHIND, 216, &[p(20, 64, 100, &[(0, 0, 1), (1, 0, 1), (2, 0, 1), (3, 0, 1)], -40., 17.).flags(16)]),
    (9344, CHEST_BACK, 31, &[p(13, 32, 0, &[(9, 17, 1)], 0., 0.).flags(2)]),
    (9344, CHEST, 31, &[p(13, 32, 0, &[(9, 17, 1)], 0., 0.).flags(2)]),
    (9348, HAT, 3, &[p(13, 32, 400, &[(0, 16, 1), (1, 16, 1), (2, 16, 1), (3, 16, 1), (4, 16, 1), (5, 16, 1), (6, 16, 1)], 0., -16.).flags(2)]),
    (9348, HAT, 28, &[p(13, 32, 400, &[(1, 16, 1), (2, 16, 1), (3, 16, 1), (4, 16, 1), (5, 16, 1)], 0., -16.).flags(2)]),
    (9444, HAT, 1, &[p(13, 32, 0, &[(28, 18, 1)], 0., -16.).flags(2)]),
    (9444, HAT, 34, &[p(13, 32, 25, &[(31, 18, 2), (30, 18, 8), (31, 18, 8), (30, 18, 8), (31, 18, 8), (30, 18, 8), (31, 18, 8), (30, 18, 8), (31, 18, 8), (30, 18, 8), (31, 18, 8), (30, 18, 8), (31, 18, 8), (30, 18, 8), (31, 18, 8), (30, 18, 8), (31, 18, 8), (30, 18, 8), (31, 18, 2), (28, 18, 41), (29, 18, 7), (28, 18, 8), (29, 18, 8), (28, 18, 8), (29, 18, 8), (28, 18, 8), (29, 18, 8), (28, 18, 8), (29, 18, 8), (28, 18, 8), (29, 18, 1), (31, 18, 7), (30, 18, 8), (31, 18, 8), (30, 18, 8), (31, 18, 8), (30, 18, 8), (31, 18, 8), (30, 18, 8), (31, 18, 6)], 0., -16.).flags(2)]),
    (9444, HAT, 220, &[p(13, 32, 200, &[(30, 18, 1), (31, 18, 1)], 0., -16.).flags(2)]),
    (9444, HAT, 1024, &[p(13, 32, 200, &[(30, 18, 1), (31, 18, 1)], 0., -16.).flags(2)]),
    (9446, BACKPACK, 5, &[p(23, 64, 0, &[(0, 0, 1)], 0., 0.).flags(2)]),
    (9446, BACKPACK, 34, &[p(23, 64, 200, &[(0, 0, 1), (1, 0, 1)], 0., 0.).flags(2)]),
    (9446, BACKPACK, 72, &[p(23, 64, 0, &[(2, 1, 1)], 0., 0.).flags(2)]),
    (9446, BACKPACK, 144, &[p(23, 64, 200, &[(2, 0, 1), (3, 0, 1)], 0., 0.).flags(2)]),
    (9446, FRONTPACK, 31, &[p(23, 64, 0, &[(0, 1, 1)], 0., 0.).flags(2)]),
    (9618, IN_FRONT, 1, &[p(3, 32, 0, &[(3, 9, 1)], 12., -8.).scale(0.5, 0.5).flags(38).moves(&[(4, 130)])]),
    (9648, BEHIND, 1, &[p(44, 64, 0, &[(2, 1, 1)], 0., 0.).flags(128).moves(&[(4, 131)]), p(44, 64, 0, &[(3, 1, 1)], 0., 0.).flags(128).moves(&[(4, 132)]), p(44, 64, 0, &[(0, 1, 1)], 0., 0.).flags(128).moves(&[(4, 133)]), p(44, 64, 0, &[(1, 1, 1)], 0., 0.).flags(128).moves(&[(4, 134)])]),
    (9648, BEHIND, 6, &[p(44, 64, 75, &[(0, 1, 1), (1, 1, 2), (2, 1, 2), (3, 1, 1)], 0., 0.).flags(128)]),
    (9648, IN_FRONT, 7, &[p(22, 32, 75, &[(8, 15, 1), (9, 15, 2), (10, 15, 2), (11, 15, 1)], 0., -20.8).scale(1.3, 1.3).flags(162)]),
    (9652, SHIRT, 5, &[p(13, 32, 0, &[(0, 20, 1)], 0., 0.).flags(2)]),
    (9652, SHIRT, 2, &[p(13, 32, 40, &[(0, 20, 2), (1, 20, 5), (2, 20, 5), (3, 20, 5), (0, 20, 10), (1, 20, 5), (2, 20, 5), (3, 20, 5), (0, 20, 10), (1, 20, 5), (2, 20, 5), (3, 20, 5), (0, 20, 10), (1, 20, 5), (2, 20, 5), (3, 20, 5), (0, 20, 10), (1, 20, 5), (2, 20, 5), (3, 20, 5), (0, 20, 10), (1, 20, 5), (2, 20, 5), (3, 20, 5), (0, 20, 10), (1, 20, 5), (2, 20, 5), (3, 20, 5), (0, 20, 17)], 0., 0.).flags(2)]),
    (9652, SHIRT, 24, &[p(13, 32, 200, &[(2, 20, 1), (3, 20, 1), (0, 20, 2), (1, 20, 1), (2, 20, 1), (3, 20, 1), (0, 20, 3)], 0., 0.).flags(2)]),
    (9730, BEHIND, 3, &[p(25, 64, 200, &[(0, 0, 1), (1, 0, 1), (2, 0, 1), (3, 0, 1), (2, 0, 1), (1, 0, 1)], -6., -38.).scale(0., 0.).alpha(150).flags(38).moves(&[(2, 12), (3, 13)])]),
    (9730, BEHIND, 4, &[p(25, 64, 200, &[(0, 0, 1), (1, 0, 1), (2, 0, 1), (3, 0, 1), (2, 0, 1), (1, 0, 1)], -6., -38.).scale(0., 0.).alpha(150).flags(38).moves(&[(2, 12), (3, 15)])]),
    (9730, BEHIND, 216, &[p(25, 64, 100, &[(0, 1, 1), (1, 1, 1), (2, 1, 1), (3, 1, 1), (2, 1, 1), (1, 1, 1)], -6., -38.).scale(0., 0.).alpha(150).flags(38).moves(&[(2, 17), (3, 18)])]),
    (9732, BEHIND, 3, &[p(74, 64, 200, &[(0, 0, 1), (1, 0, 1), (2, 0, 1), (3, 0, 1)], 0., 0.).flags(130)]),
    (9732, BEHIND, 4, &[p(74, 64, 0, &[(0, 2, 1)], 0., 0.).flags(130)]),
    (9732, BEHIND, 8, &[p(74, 64, 0, &[(3, 1, 1)], 0., 0.).flags(130)]),
    (9732, BEHIND, 16, &[p(74, 64, 0, &[(2, 1, 1)], 0., 0.).flags(130)]),
    (9732, IN_FRONT, 3, &[p(13, 32, 200, &[(18, 20, 1), (19, 20, 1), (20, 20, 1), (21, 20, 1), (18, 20, 1), (19, 20, 1), (20, 20, 1), (21, 20, 1), (18, 20, 1), (19, 20, 1), (18, 21, 1), (21, 20, 1)], 0., 0.).flags(130)]),
    (9732, IN_FRONT, 4, &[p(13, 32, 0, &[(24, 20, 1)], 0., 0.).flags(130)]),
    (9732, IN_FRONT, 8, &[p(13, 32, 0, &[(22, 20, 1)], 0., 0.).flags(130)]),
    (9732, IN_FRONT, 16, &[p(13, 32, 0, &[(23, 20, 1)], 0., 0.).flags(130)]),
    (9736, HAT, 1, &[p(13, 32, 200, &[(14, 20, 1), (12, 20, 1), (13, 20, 1), (12, 20, 1), (13, 20, 1), (14, 20, 1), (15, 20, 1), (16, 20, 1), (15, 20, 1), (16, 20, 1), (14, 20, 1)], 0., -16.5).flags(2)]),
    (9736, HAT, 26, &[p(13, 32, 0, &[(11, 20, 1)], 0., -16.5).flags(2)]),
    (9736, HAT, 4, &[p(13, 32, 0, &[(17, 20, 1)], 0., -16.5).flags(2)]),
    (9760, BACKPACK, 7, &[p(26, 64, 200, &[(0, 1, 1), (1, 1, 1), (2, 1, 1), (1, 1, 1)], -38., 13.).flags(16)]),
    (9760, BACKPACK, 24, &[p(26, 64, 0, &[(0, 0, 1), (1, 0, 1), (2, 0, 1), (3, 0, 1)], -38., 13.).flags(16)]),
    (10054, BACKPACK, 1, &[p(27, 64, 200, &[(3, 0, 1), (0, 1, 1), (1, 1, 1), (2, 1, 1), (3, 1, 1), (0, 2, 1), (1, 2, 1), (2, 2, 1), (0, 1, 1), (1, 1, 1), (2, 1, 1), (3, 1, 1), (0, 2, 1), (1, 2, 1), (2, 2, 1), (3, 0, 9)], -39., 13.).flags(16)]),
    (10054, BACKPACK, 6, &[p(27, 64, 0, &[(3, 0, 1)], -39., 13.).flags(16)]),
    (10054, BACKPACK, 24, &[p(27, 64, 0, &[(0, 0, 1), (1, 0, 1), (2, 0, 1), (3, 0, 1)], -39., 13.).flags(16)]),
    (10166, HAT, 1, &[p(29, 32, 0, &[(0, 15, 1)], 0., 16.).flags(2).moves(&[(1, 23)]), p(29, 32, 0, &[(1, 15, 1)], 0., 16.).alpha(0).flags(2).moves(&[(1, 23), (4, 24)])]),
    (10166, HAT, 34, &[p(29, 32, 0, &[(0, 15, 1)], -16., -32.).turned(-30., 0., 0.).flags(34), p(29, 32, 0, &[(1, 15, 1)], -16., -32.).alpha(0).turned(-30., 0., 0.).flags(34).moves(&[(4, 24)])]),
    (10166, HAT, 1024, &[p(34, 32, 0, &[(12, 1, 1)], 0., 16.).flags(2).moves(&[(1, 23)])]),
    (10168, BACKPACK, 7, &[p(30, 64, 100, &[(0, 1, 1), (1, 1, 1), (2, 1, 1), (3, 1, 1), (2, 1, 1), (1, 1, 1), (0, 1, 6)], -40., 17.).flags(16)]),
    (10168, BACKPACK, 24, &[p(30, 64, 0, &[(3, 0, 1), (2, 0, 1), (1, 0, 1), (0, 0, 1)], -40., 17.).flags(16)]),
    (10170, BACKPACK, 1, &[p(29, 32, 150, &[(10, 15, 1), (11, 15, 1)], 0., -20.).scale(0., 0.).flags(39).moves(&[(0, 25), (2, 26), (3, 26)]), p(29, 32, 150, &[(12, 15, 1), (13, 15, 1)], 0., -20.).scale(0., 0.).flags(38).moves(&[(0, 27), (2, 26), (3, 26)]), p(31, 64, 150, &[(0, 1, 1), (1, 1, 1), (2, 1, 1), (3, 1, 1), (0, 2, 1), (1, 2, 1)], -38., 14.).flags(16)]),
    (10170, BACKPACK, 2, &[p(29, 32, 150, &[(10, 15, 1), (11, 15, 1)], 0., -20.).scale(0., 0.).flags(38).moves(&[(0, 28), (2, 29), (3, 29)]), p(29, 32, 150, &[(12, 15, 1), (13, 15, 1)], 0., -20.).scale(0., 0.).flags(39).moves(&[(0, 30), (2, 29), (3, 29)]), p(31, 64, 150, &[(0, 1, 1), (1, 1, 1), (2, 1, 1), (3, 1, 1), (0, 2, 1), (1, 2, 1)], -38., 14.).flags(16)]),
    (10170, BACKPACK, 4, &[p(29, 32, 150, &[(10, 15, 1), (11, 15, 1)], 0., -20.).scale(0., 0.).flags(38).moves(&[(0, 31), (2, 29), (3, 29)]), p(29, 32, 150, &[(12, 15, 1), (13, 15, 1)], 0., -20.).scale(0., 0.).flags(39).moves(&[(0, 32), (2, 29), (3, 29)]), p(31, 64, 150, &[(0, 1, 1), (1, 1, 1), (2, 1, 1), (3, 1, 1), (0, 2, 1), (1, 2, 1)], -38., 14.).flags(16)]),
    (10170, BACKPACK, 216, &[p(29, 32, 150, &[(10, 15, 1), (11, 15, 1)], 0., -20.).scale(0., 0.).flags(38).moves(&[(0, 31), (2, 29), (3, 29)]), p(29, 32, 150, &[(12, 15, 1), (13, 15, 1)], 0., -20.).scale(0., 0.).flags(39).moves(&[(0, 32), (2, 29), (3, 29)]), p(31, 64, 0, &[(0, 0, 1)], -38., 14.).flags(16)]),
    (10172, BACKPACK, 1, &[p(32, 64, 100, &[(3, 1, 5), (2, 1, 1), (3, 1, 4), (0, 1, 1), (3, 1, 8), (1, 1, 1), (3, 1, 4), (0, 1, 1), (3, 1, 1), (2, 1, 1), (3, 1, 3), (2, 1, 1), (3, 1, 1), (2, 1, 1), (3, 1, 1), (2, 1, 1), (3, 1, 1), (0, 1, 6), (1, 1, 1), (2, 1, 1), (0, 1, 1), (3, 1, 16)], -32., 18.).flags(22), p(28, 64, 100, &[(7, 4, 4), (0, 4, 1), (1, 4, 1), (2, 4, 1), (3, 4, 1), (4, 4, 1), (5, 4, 1), (6, 4, 1), (7, 4, 4), (0, 4, 1), (1, 4, 1), (2, 4, 1), (3, 4, 1), (4, 4, 1), (5, 4, 1), (6, 4, 1), (7, 4, 4), (1, 4, 1), (3, 4, 1), (4, 4, 1), (5, 4, 1), (6, 4, 1), (7, 4, 12)], -32., 18.).flags(22)]),
    (10172, BACKPACK, 34, &[p(32, 64, 100, &[(3, 1, 5), (2, 1, 1), (3, 1, 4), (0, 1, 1), (3, 1, 8), (1, 1, 1), (3, 1, 4), (0, 1, 1), (3, 1, 1), (2, 1, 1), (3, 1, 3), (2, 1, 1), (3, 1, 1), (2, 1, 1), (3, 1, 1), (2, 1, 1), (3, 1, 1), (0, 1, 6), (1, 1, 1), (2, 1, 1), (0, 1, 1), (3, 1, 16)], -32., 18.).flags(22)]),
    (10172, BACKPACK, 4, &[p(32, 64, 100, &[(3, 1, 2), (1, 1, 1), (3, 1, 4), (0, 1, 1), (3, 1, 1), (2, 1, 1), (3, 1, 3), (2, 1, 1), (3, 1, 1), (2, 1, 1), (3, 1, 1), (2, 1, 1), (3, 1, 1), (0, 1, 1)], -32., 18.).flags(22), p(28, 64, 100, &[(4, 4, 1), (5, 4, 1), (6, 4, 1), (7, 4, 16), (0, 4, 1)], -32., 18.).flags(22)]),
    (10172, BACKPACK, 216, &[p(32, 64, 0, &[(0, 0, 1), (1, 0, 1), (2, 0, 1), (3, 0, 1)], -32., 18.).flags(22)]),
    (10178, BACKPACK, 7, &[p(32, 64, 0, &[(3, 3, 1)], -39., 14.).flags(22)]),
    (10178, BACKPACK, 88, &[p(32, 64, 0, &[(0, 3, 1), (1, 3, 1), (2, 3, 1), (3, 3, 1)], -39., 14.).flags(22)]),
    (10180, BACKPACK, 7, &[p(30, 64, 0, &[(3, 3, 1)], -32., 14.).flags(22)]),
    (10180, BACKPACK, 88, &[p(30, 64, 0, &[(0, 3, 1), (1, 3, 1), (2, 3, 1), (3, 3, 1)], -32., 14.).flags(22)]),
    (10182, BACKPACK, 5, &[p(33, 64, 0, &[(0, 2, 1)], -31., 13.).flags(16)]),
    (10182, BACKPACK, 250, &[p(33, 64, 100, &[(0, 2, 1), (1, 2, 1), (2, 2, 1), (3, 2, 1), (0, 3, 1), (1, 3, 1), (2, 3, 1)], -31., 13.).flags(16)]),
    (10184, BACKPACK, 3, &[p(13, 32, 200, &[(0, 26, 1), (1, 26, 1), (2, 26, 1), (3, 26, 1)], 0., 0.).flags(2), p(13, 32, 200, &[(4, 26, 1), (5, 26, 1), (6, 26, 1), (7, 26, 1)], 0., 0.).alpha(0).flags(2).moves(&[(4, 20)])]),
    (10184, BACKPACK, 28, &[p(13, 32, 200, &[(0, 26, 1), (1, 26, 1), (2, 26, 1), (3, 26, 1)], 0., 0.).flags(2), p(13, 32, 200, &[(4, 26, 1), (5, 26, 1), (6, 26, 1), (7, 26, 1)], 0., 0.).alpha(0).flags(2).moves(&[(4, 21)])]),
    (10184, FRONTPACK, 31, &[p(13, 32, 0, &[(8, 26, 1)], 0., 0.).flags(2)]),
    (10188, BACKPACK, 31, &[p(33, 64, 150, &[(0, 0, 1), (1, 0, 1), (2, 0, 1), (3, 0, 1), (0, 1, 1), (1, 1, 1), (2, 1, 1), (3, 1, 1)], -40., 18.).flags(16)]),
    (10210, BACKPACK, 31, &[p(13, 32, 200, &[(0, 27, 1), (1, 27, 1), (2, 27, 1), (3, 27, 1)], 0., 0.)]),
    (10210, FRONTPACK, 31, &[p(13, 32, 0, &[(4, 27, 1)], 1., 0.).flags(4)]),
    (10212, HAIR, 5, &[p(34, 32, 0, &[(0, 1, 1)], -14.1, 0.).scale(1., 0.).flags(32).moves(&[(1, 33), (3, 34)]), p(34, 32, 0, &[(1, 1, 1)], -14.1, 16.).moves(&[(1, 35)]), p(13, 32, 0, &[(11, 25, 1)], 0., -6.).flags(2), p(34, 32, 0, &[(0, 1, 1)], 14.1, 0.).scale(1., 0.).flags(32).moves(&[(1, 36), (3, 37)]), p(34, 32, 0, &[(1, 1, 1)], 14.1, 16.).moves(&[(1, 38)])]),
    (10212, HAIR, 250, &[p(34, 32, 0, &[(0, 1, 1)], -14.1, 0.).scale(1., 0.).flags(32).moves(&[(1, 33), (3, 34)]), p(34, 32, 0, &[(1, 1, 1)], -14.1, 16.).moves(&[(1, 35)]), p(13, 32, 200, &[(11, 25, 1), (12, 25, 1), (13, 25, 1), (14, 25, 1), (13, 25, 1), (12, 25, 1)], 0., -6.).flags(2), p(34, 32, 0, &[(0, 1, 1)], 14.1, 0.).scale(1., 0.).flags(32).moves(&[(1, 36), (3, 37)]), p(34, 32, 0, &[(1, 1, 1)], 14.1, 16.).moves(&[(1, 38)])]),
    (10236, SHOES, 1, &[p(35, 32, 25, &[(0, 4, 6), (2, 4, 1), (4, 4, 1), (0, 4, 4), (3, 4, 1), (0, 4, 3), (3, 4, 1), (0, 4, 2), (3, 4, 1), (0, 4, 2), (4, 4, 1), (0, 4, 1), (2, 4, 1), (0, 4, 7), (3, 4, 1), (0, 4, 4), (5, 4, 1), (0, 4, 3), (2, 4, 1), (0, 4, 3), (4, 4, 1), (0, 4, 7), (5, 4, 1), (4, 4, 4), (5, 4, 1), (0, 4, 7), (4, 4, 1), (0, 4, 3), (2, 4, 1), (0, 4, 3), (5, 4, 1), (0, 4, 4), (3, 4, 1), (0, 4, 7), (2, 4, 1), (0, 4, 1), (4, 4, 1), (0, 4, 2), (3, 4, 1), (0, 4, 2), (3, 4, 1), (0, 4, 3), (3, 4, 1), (0, 4, 4), (4, 4, 1), (2, 4, 1), (0, 4, 6)], -16., 5.5).flags(6), p(35, 32, 25, &[(0, 5, 6), (2, 5, 1), (4, 5, 1), (0, 5, 4), (3, 5, 1), (0, 5, 3), (3, 5, 1), (0, 5, 2), (3, 5, 1), (0, 5, 2), (4, 5, 1), (0, 5, 1), (2, 5, 1), (0, 5, 7), (3, 5, 1), (0, 5, 4), (5, 5, 1), (0, 5, 3), (2, 5, 1), (0, 5, 3), (4, 5, 1), (0, 5, 7), (5, 5, 1), (4, 5, 4), (5, 5, 1), (0, 5, 7), (4, 5, 1), (0, 5, 3), (2, 5, 1), (0, 5, 3), (5, 5, 1), (0, 5, 4), (3, 5, 1), (0, 5, 7), (2, 5, 1), (0, 5, 1), (4, 5, 1), (0, 5, 2), (3, 5, 1), (0, 5, 2), (3, 5, 1), (0, 5, 3), (3, 5, 1), (0, 5, 4), (4, 5, 1), (2, 5, 1), (0, 5, 6)], 16., 5.5).flags(6)]),
    (10236, SHOES, 34, &[p(35, 32, 0, &[(0, 4, 1)], -16., 5.5).flags(6), p(35, 32, 0, &[(0, 5, 1)], 16., 5.5).flags(6)]),
    (10236, SHOES, 4, &[p(35, 32, 25, &[(0, 4, 1), (5, 4, 1), (2, 4, 1), (0, 4, 4), (4, 4, 1), (2, 4, 1), (0, 4, 12), (2, 4, 1), (4, 4, 1), (0, 4, 4), (2, 4, 1), (5, 4, 1), (0, 4, 2), (3, 4, 1), (0, 4, 2), (2, 4, 1), (0, 4, 2), (4, 4, 1), (0, 4, 1), (2, 4, 1), (0, 4, 7), (3, 4, 1), (0, 4, 1), (5, 4, 1), (0, 4, 2), (4, 4, 1), (0, 4, 2), (5, 4, 1), (0, 4, 1), (3, 4, 1), (0, 4, 7), (2, 4, 1), (0, 4, 1), (4, 4, 1), (0, 4, 2), (2, 4, 1), (0, 4, 2), (3, 4, 1), (0, 4, 1)], -16., 5.5).flags(6), p(35, 32, 25, &[(0, 5, 1), (5, 5, 1), (2, 5, 1), (0, 5, 4), (4, 5, 1), (2, 5, 1), (0, 5, 12), (2, 5, 1), (4, 5, 1), (0, 5, 4), (2, 5, 1), (5, 5, 1), (0, 5, 2), (3, 5, 1), (0, 5, 2), (2, 5, 1), (0, 5, 2), (4, 5, 1), (0, 5, 1), (2, 5, 1), (0, 5, 7), (3, 5, 1), (0, 5, 1), (5, 5, 1), (0, 5, 2), (4, 5, 1), (0, 5, 2), (5, 5, 1), (0, 5, 1), (3, 5, 1), (0, 5, 7), (2, 5, 1), (0, 5, 1), (4, 5, 1), (0, 5, 2), (2, 5, 1), (0, 5, 2), (3, 5, 1), (0, 5, 1)], 16., 5.5).flags(6)]),
    (10236, SHOES, 8, &[p(35, 32, 25, &[(0, 4, 1), (4, 4, 1), (0, 4, 4), (4, 4, 1), (0, 4, 2), (5, 4, 1), (0, 4, 3), (4, 4, 1), (0, 4, 5), (4, 4, 1), (2, 4, 1), (0, 4, 10), (2, 4, 1), (4, 4, 1), (0, 4, 5), (4, 4, 1), (0, 4, 3), (5, 4, 1), (0, 4, 2), (4, 4, 1), (0, 4, 4), (4, 4, 1), (0, 4, 1), (2, 4, 1), (0, 4, 1), (2, 4, 1), (0, 4, 1), (3, 4, 1), (0, 4, 1), (5, 4, 1), (0, 4, 2), (2, 4, 1), (0, 4, 2), (2, 4, 1), (0, 4, 2), (5, 4, 1), (0, 4, 1), (3, 4, 1), (0, 4, 1), (2, 4, 1), (0, 4, 1), (2, 4, 1)], -16., 5.5).flags(6), p(35, 32, 25, &[(0, 5, 1), (4, 5, 1), (0, 5, 4), (4, 5, 1), (0, 5, 2), (5, 5, 1), (0, 5, 3), (4, 5, 1), (0, 5, 5), (4, 5, 1), (2, 5, 1), (0, 5, 10), (2, 5, 1), (4, 5, 1), (0, 5, 5), (4, 5, 1), (0, 5, 3), (5, 5, 1), (0, 5, 2), (4, 5, 1), (0, 5, 4), (4, 5, 1), (0, 5, 1), (2, 5, 1), (0, 5, 1), (2, 5, 1), (0, 5, 1), (3, 5, 1), (0, 5, 1), (5, 5, 1), (0, 5, 2), (2, 5, 1), (0, 5, 2), (2, 5, 1), (0, 5, 2), (5, 5, 1), (0, 5, 1), (3, 5, 1), (0, 5, 1), (2, 5, 1), (0, 5, 1), (2, 5, 1)], 16., 5.5).flags(6)]),
    (10236, SHOES, 16, &[p(35, 32, 25, &[(0, 4, 4), (3, 4, 1), (0, 4, 5), (2, 4, 1), (0, 4, 5), (3, 4, 1), (0, 4, 9), (2, 4, 1), (0, 4, 1), (4, 4, 1), (0, 4, 2), (3, 4, 1), (0, 4, 2), (5, 4, 1), (0, 4, 3), (5, 4, 1), (2, 4, 1), (0, 4, 5), (5, 4, 1), (4, 4, 1), (3, 4, 6), (4, 4, 1), (5, 4, 1), (0, 4, 5), (2, 4, 1), (5, 4, 1), (0, 4, 3), (5, 4, 1), (0, 4, 2), (3, 4, 1), (0, 4, 2), (4, 4, 1), (0, 4, 1), (2, 4, 1), (0, 4, 5)], -16., 5.5).flags(6), p(35, 32, 25, &[(0, 5, 4), (3, 5, 1), (0, 5, 5), (2, 5, 1), (0, 5, 5), (3, 5, 1), (0, 5, 9), (2, 5, 1), (0, 5, 1), (4, 5, 1), (0, 5, 2), (3, 5, 1), (0, 5, 2), (5, 5, 1), (0, 5, 3), (5, 5, 1), (2, 5, 1), (0, 5, 5), (5, 5, 1), (4, 5, 1), (3, 5, 6), (4, 5, 1), (5, 5, 1), (0, 5, 5), (2, 5, 1), (5, 5, 1), (0, 5, 3), (5, 5, 1), (0, 5, 2), (3, 5, 1), (0, 5, 2), (4, 5, 1), (0, 5, 1), (2, 5, 1), (0, 5, 5)], 16., 5.5).flags(6)]),
    (10332, AURA, 31, &[p(28, 64, 0, &[(7, 0, 1)], 0., 14.).alpha(225)]),
    (10338, BACKPACK, 7, &[p(36, 64, 200, &[(0, 0, 1), (1, 0, 1)], 0., 0.).flags(2)]),
    (10338, BACKPACK, 72, &[p(36, 64, 200, &[(1, 1, 1), (2, 1, 1)], 0., 0.).flags(2)]),
    (10338, BACKPACK, 144, &[p(36, 64, 200, &[(2, 0, 1), (3, 0, 1)], 0., 0.).flags(2)]),
    (10338, FRONTPACK, 31, &[p(36, 64, 0, &[(0, 1, 1)], 0., 0.).flags(2)]),
    (10426, BACKPACK, 1, &[p(38, 64, 100, &[(0, 5, 1), (1, 5, 1), (2, 5, 1), (3, 5, 1), (4, 5, 1), (5, 5, 1), (6, 5, 1), (7, 5, 1)], -16., 12.).flags(6)]),
    (10426, BACKPACK, 2, &[p(38, 64, 100, &[(0, 6, 1), (1, 6, 1), (2, 6, 1), (3, 6, 1), (4, 6, 1), (5, 6, 1), (6, 6, 1), (7, 6, 1)], -16., 12.).flags(6)]),
    (10426, BACKPACK, 4, &[p(38, 64, 100, &[(0, 4, 1), (1, 4, 1), (2, 4, 1), (3, 4, 1), (4, 4, 1), (5, 4, 1), (6, 4, 1), (7, 4, 1)], -16., 12.).flags(6), p(34, 32, 0, &[(0, 7, 1)], -40., 16.).flags(6).moves(&[(1, 39)]), p(34, 32, 0, &[(0, 7, 1)], -30., 16.).flags(6).moves(&[(1, 40)]), p(34, 32, 0, &[(0, 7, 1)], -10., 16.).flags(6).moves(&[(1, 41)])]),
    (10426, BACKPACK, 8, &[p(38, 64, 0, &[(0, 7, 1)], -16., 32.).flags(6)]),
    (10426, BACKPACK, 16, &[p(38, 64, 0, &[(2, 7, 1)], -16., 12.).flags(6)]),
    (10440, HAIR, 31, &[p(39, 64, 200, &[(0, 4, 1), (1, 4, 1), (2, 4, 1), (3, 4, 1), (4, 4, 1), (5, 4, 1), (0, 5, 1)], 0., 0.).flags(2)]),
    (10496, HAT, 31, &[p(13, 32, 100, &[(4, 28, 1), (5, 28, 1), (6, 28, 1), (7, 28, 1)], 0., -16.).flags(2)]),
    (10496, BEHIND, 27, &[p(40, 64, 0, &[(0, 2, 1)], 0., -24.).flags(160).moves(&[(5, 135)])]),
    (10496, BEHIND, 4, &[p(40, 64, 0, &[(0, 3, 1)], 0., -28.8).scale(1.2, 1.2).flags(160).moves(&[(5, 136)]), p(40, 64, 0, &[(1, 3, 1)], 0., -28.8).scale(0.4, 0.4).flags(228)]),
    (10500, BACKPACK, 5, &[p(40, 64, 160, &[(0, 1, 1), (1, 1, 1), (2, 1, 1), (3, 1, 1), (4, 1, 1), (5, 1, 1), (6, 1, 1), (7, 1, 1)], 0., 0.)]),
    (10500, BACKPACK, 250, &[p(40, 64, 100, &[(0, 1, 1), (1, 1, 1), (2, 1, 1), (3, 1, 1), (4, 1, 1), (5, 1, 1), (6, 1, 1), (7, 1, 1)], 0., 0.)]),
    (10500, BEHIND, 31, &[p(34, 32, 0, &[(10, 9, 1)], -20., 8.).flags(134)]),
    (10500, IN_FRONT, 31, &[p(34, 32, 0, &[(11, 9, 1)], 0., 8.).flags(128), p(34, 32, 0, &[(12, 9, 1)], 0., 8.).flags(128), p(34, 32, 0, &[(13, 9, 1)], 0., 8.).flags(128)]),
    (10502, AURA, 3, &[p(34, 32, 100, &[(0, 10, 1), (1, 10, 1), (2, 10, 1), (3, 10, 1)], 2., -50.).scale(1.2, 1.2).flags(38), p(40, 64, 100, &[(0, 0, 6), (2, 0, 1), (0, 0, 4), (3, 0, 1), (0, 0, 6), (3, 0, 2), (2, 0, 1), (1, 0, 1), (0, 0, 4)], 0., 2.).flags(2), p(40, 64, 100, &[(7, 5, 4), (0, 5, 1), (1, 5, 1), (2, 5, 1), (3, 5, 1), (4, 5, 1), (5, 5, 1), (6, 5, 1), (7, 5, 4), (0, 5, 1), (1, 5, 1), (2, 5, 1), (3, 5, 1), (4, 5, 1), (5, 5, 1), (6, 5, 1), (7, 5, 4), (1, 5, 1), (3, 5, 1), (4, 5, 1), (5, 5, 1), (6, 5, 1), (7, 5, 12)], 0., 2.).flags(2)]),
    (10502, AURA, 28, &[p(34, 32, 100, &[(0, 10, 1), (1, 10, 1), (2, 10, 1), (3, 10, 1)], 2., -50.).scale(1.2, 1.2).flags(38), p(40, 64, 100, &[(0, 0, 5), (2, 0, 1), (0, 0, 4), (3, 0, 2), (2, 0, 1), (1, 0, 1), (0, 0, 5)], 0., 2.).flags(2), p(40, 64, 100, &[(4, 5, 1), (5, 5, 1), (6, 5, 1), (7, 5, 16), (0, 5, 1)], 0., 2.).flags(2)]),
    (10576, CHEST_BACK, 27, &[p(13, 32, 0, &[(19, 30, 1)], 0., 0.).flags(2)]),
    (10576, CHEST_BACK, 4, &[p(13, 32, 0, &[(19, 30, 1)], 0., 0.).flags(2), p(34, 32, 0, &[(0, 13, 1)], 8., -32.).alpha(0).flags(2).moves(&[(4, 42)]), p(34, 32, 0, &[(1, 13, 1)], 8., -32.).alpha(0).flags(2).moves(&[(4, 43)]), p(34, 32, 0, &[(2, 13, 1)], 8., -32.).alpha(0).flags(2).moves(&[(4, 44)]), p(34, 32, 0, &[(3, 13, 1)], 8., -32.).alpha(0).flags(2).moves(&[(4, 45)])]),
    (10576, CHEST, 27, &[p(13, 32, 0, &[(19, 30, 1)], 0., 0.).flags(2)]),
    (10576, CHEST, 4, &[p(13, 32, 0, &[(19, 30, 1)], 0., 0.).flags(2), p(34, 32, 0, &[(0, 13, 1)], 8., -32.).alpha(0).flags(2).moves(&[(4, 42)]), p(34, 32, 0, &[(1, 13, 1)], 8., -32.).alpha(0).flags(2).moves(&[(4, 43)]), p(34, 32, 0, &[(2, 13, 1)], 8., -32.).alpha(0).flags(2).moves(&[(4, 44)]), p(34, 32, 0, &[(3, 13, 1)], 8., -32.).alpha(0).flags(2).moves(&[(4, 45)])]),
    (10632, CHEST_BACK, 7, &[p(20, 64, 100, &[(1, 1, 1), (2, 1, 1), (3, 1, 1), (0, 2, 1), (1, 2, 1), (2, 2, 1), (3, 2, 1), (0, 3, 1)], -4., 0.).flags(6)]),
    (10632, CHEST_BACK, 72, &[p(20, 64, 0, &[(3, 3, 1)], -4., 0.).flags(6)]),
    (10632, CHEST_BACK, 144, &[p(20, 64, 100, &[(1, 3, 1), (2, 3, 1)], -4., 0.).flags(6)]),
    (10632, CHEST, 7, &[p(13, 32, 100, &[(17, 27, 1), (18, 27, 1), (19, 27, 1), (20, 27, 1), (21, 27, 1), (22, 27, 1), (23, 27, 1), (24, 27, 1)], -19., 2.).flags(6)]),
    (10632, CHEST, 72, &[p(13, 32, 0, &[(30, 22, 1)], -19., 2.).flags(6)]),
    (10632, CHEST, 144, &[p(13, 32, 100, &[(25, 27, 1), (26, 27, 1)], -19., 2.).flags(6)]),
    (10634, CHEST_BACK, 7, &[p(26, 64, 100, &[(0, 2, 1), (1, 2, 1), (2, 2, 1), (3, 2, 1), (0, 3, 1), (1, 3, 1), (2, 3, 1), (3, 3, 1)], -4., 0.).flags(6)]),
    (10634, CHEST_BACK, 72, &[p(26, 64, 0, &[(3, 1, 1)], -4., 0.).flags(6)]),
    (10634, CHEST_BACK, 144, &[p(40, 64, 100, &[(6, 0, 1), (7, 0, 1)], -4., 0.).flags(6)]),
    (10634, CHEST, 7, &[p(10, 32, 100, &[(0, 7, 1), (1, 7, 1), (2, 7, 1), (3, 7, 1), (4, 7, 1), (5, 7, 1), (6, 7, 1), (7, 7, 1)], -19., 2.).flags(6)]),
    (10634, CHEST, 72, &[p(10, 32, 0, &[(3, 6, 1)], -19., 2.).flags(6)]),
    (10634, CHEST, 144, &[p(10, 32, 100, &[(4, 6, 1), (5, 6, 1)], -19., 2.).flags(6)]),
    (10644, AURA, 31, &[p(40, 64, 0, &[(1, 2, 1)], 0., 0.).scale(0., 0.).flags(160).moves(&[(1, 137), (2, 138), (3, 138), (4, 139)])]),
    (10648, SHIRT, 31, &[p(13, 32, 200, &[(22, 29, 1), (23, 29, 1), (24, 29, 1), (25, 29, 1), (24, 29, 1), (23, 29, 1)], 0., 0.).flags(2)]),
    (10678, SHOES, 3, &[p(41, 32, 0, &[(3, 4, 1)], 0., 1.).alpha(0).flags(2).moves(&[(4, 46)]), p(41, 32, 0, &[(3, 5, 1)], 0., 1.).alpha(0).flags(2).moves(&[(4, 46)]), p(41, 32, 0, &[(2, 4, 1)], 0., 1.).flags(2), p(41, 32, 0, &[(2, 5, 1)], 0., 1.).flags(2)]),
    (10678, SHOES, 28, &[p(41, 32, 0, &[(3, 4, 1)], 0., 1.).alpha(0).flags(2).moves(&[(4, 47)]), p(41, 32, 0, &[(3, 5, 1)], 0., 1.).alpha(0).flags(2).moves(&[(4, 47)]), p(41, 32, 0, &[(2, 4, 1)], 0., 1.).flags(2), p(41, 32, 0, &[(2, 5, 1)], 0., 1.).flags(2)]),
    (10684, BACKPACK, 7, &[p(43, 64, 200, &[(0, 3, 1), (1, 3, 1), (2, 3, 1), (3, 3, 1)], 32., 0.).flags(17)]),
    (10684, BACKPACK, 24, &[p(43, 64, 0, &[(0, 2, 1), (1, 2, 1), (2, 2, 1), (3, 2, 1)], 32., 0.).flags(17)]),
    (10684, BACKPACK, 192, &[p(43, 64, 200, &[(0, 2, 1), (1, 2, 1), (2, 2, 1), (3, 2, 1)], 32., 0.).flags(17)]),
    (10688, SHOES, 5, &[p(41, 32, 400, &[(4, 7, 1), (5, 7, 1), (6, 7, 1), (7, 7, 1)], 13., 8.).flags(6), p(41, 32, 400, &[(4, 6, 1), (5, 6, 1), (6, 6, 1), (7, 6, 1)], -19., 8.).flags(6), p(44, 64, 200, &[(0, 3, 1), (1, 3, 1), (2, 3, 1), (3, 3, 1)], 0., 9.).flags(2)]),
    (10688, SHOES, 34, &[p(41, 32, 200, &[(4, 5, 1), (5, 5, 1), (6, 5, 1), (7, 5, 1)], 13., 8.).flags(6), p(41, 32, 200, &[(4, 4, 1), (5, 4, 1), (6, 4, 1), (7, 4, 1)], -19., 8.).flags(6), p(44, 64, 200, &[(0, 2, 1), (1, 2, 1), (2, 2, 1), (3, 2, 1)], 0., 9.).flags(2)]),
    (10688, SHOES, 216, &[p(41, 32, 200, &[(4, 5, 1), (5, 5, 1), (6, 5, 1), (7, 5, 1)], 13., 8.).flags(6), p(41, 32, 200, &[(4, 4, 1), (5, 4, 1), (6, 4, 1), (7, 4, 1)], -19., 8.).flags(6)]),
    (10718, BACKPACK, 7, &[p(45, 64, 100, &[(2, 1, 1), (3, 1, 1), (3, 2, 1), (2, 2, 1), (1, 2, 1), (0, 2, 3), (1, 2, 1), (2, 2, 1), (3, 2, 1), (3, 1, 1), (2, 1, 2)], 31., 16.).flags(1), p(45, 64, 100, &[(2, 1, 1), (3, 1, 1), (3, 2, 1), (2, 2, 1), (1, 2, 1), (0, 2, 3), (1, 2, 1), (2, 2, 1), (3, 2, 1), (3, 1, 1), (2, 1, 2)], -33., 16.)]),
    (10718, BACKPACK, 24, &[p(45, 64, 0, &[(0, 3, 1), (1, 3, 1), (2, 3, 1), (3, 3, 1)], 31., 16.).flags(1), p(45, 64, 0, &[(0, 3, 1), (1, 3, 1), (2, 3, 1), (3, 3, 1)], -33., 16.)]),
    (10726, AURA, 27, &[p(40, 64, 0, &[(1, 7, 1)], 0., 0.).flags(130)]),
    (10726, AURA, 4, &[p(40, 64, 0, &[(2, 6, 1)], 0., 0.).flags(130).moves(&[(4, 140)]), p(40, 64, 0, &[(1, 7, 1)], 0., 0.).flags(130).moves(&[(4, 141)]), p(40, 64, 0, &[(4, 7, 1)], 0., 0.).flags(130).moves(&[(4, 142)])]),
    (10748, BEHIND, 5, &[p(75, 64, 200, &[(0, 2, 1), (1, 2, 1), (2, 2, 1), (3, 2, 1), (2, 2, 1), (1, 2, 1)], -32., 16.).flags(134)]),
    (10748, BEHIND, 2, &[p(75, 64, 100, &[(0, 3, 1), (1, 3, 1), (2, 3, 1), (3, 3, 1), (2, 3, 1), (1, 3, 1)], -32., 16.).flags(134)]),
    (10748, BEHIND, 24, &[p(75, 64, 0, &[(3, 1, 1)], -32., 16.).flags(134)]),
    (10774, CHEST_BACK, 31, &[p(11, 64, 200, &[(0, 3, 1), (1, 3, 1), (2, 3, 1), (3, 3, 1), (2, 2, 1), (3, 2, 1)], 0., 0.).flags(2)]),
    (10774, CHEST, 31, &[p(47, 32, 200, &[(0, 0, 1), (1, 0, 1), (2, 0, 1), (3, 0, 1), (4, 0, 1), (5, 0, 1)], -6., 0.).flags(6)]),
    (10802, HAT, 29, &[p(48, 64, 200, &[(0, 2, 1), (1, 2, 1), (2, 2, 1), (3, 2, 1), (0, 3, 1), (1, 3, 1), (2, 3, 1), (3, 3, 1)], 0., 0.).flags(2)]),
    (10802, HAT, 34, &[p(48, 64, 200, &[(2, 0, 1), (3, 0, 1), (0, 1, 1), (1, 1, 1), (2, 1, 1), (3, 1, 1)], 0., 0.).flags(2)]),
    (10806, BACKPACK, 1, &[p(37, 64, 200, &[(0, 3, 1), (1, 3, 1), (2, 3, 1), (3, 3, 1), (4, 3, 1), (5, 3, 1)], 0., 0.).flags(2)]),
    (10806, BACKPACK, 6, &[p(37, 64, 200, &[(0, 4, 1), (1, 4, 1), (2, 4, 1), (3, 4, 1), (4, 4, 1), (5, 4, 1), (0, 5, 1), (1, 5, 1)], 0., 0.).flags(2)]),
    (10806, BACKPACK, 8, &[p(37, 64, 200, &[(2, 5, 1), (3, 5, 1)], 0., 0.).flags(2)]),
    (10806, BACKPACK, 16, &[p(37, 64, 200, &[(4, 5, 1), (5, 5, 1)], 0., 0.).flags(2)]),
    (10806, FRONTPACK, 31, &[p(47, 32, 0, &[(18, 0, 1)], 0., 0.).flags(2)]),
    (10810, BEHIND, 31, &[p(74, 64, 200, &[(0, 3, 1), (1, 3, 1), (2, 3, 1), (3, 3, 1)], 0., -20.).scale(1.2, 1.2).rgb(210, 55, 15).alpha(204).flags(162), p(74, 64, 200, &[(0, 3, 1), (1, 3, 1), (2, 3, 1), (3, 3, 1)], 0., -20.).scale(1.2, 1.2).rgb(210, 55, 15).alpha(76).flags(162)]),
    (10810, IN_FRONT, 31, &[p(74, 64, 0, &[(1, 2, 1)], 0., -20.).scale(1.2, 1.2).flags(162)]),
    (10890, SHOES, 1, &[p(49, 32, 200, &[(2, 0, 1), (3, 0, 1), (0, 0, 1), (1, 0, 1)], -16., 4.).flags(6), p(49, 32, 200, &[(2, 1, 1), (3, 1, 1), (0, 1, 1), (1, 1, 1)], 16., 4.).flags(6)]),
    (10890, SHOES, 2, &[p(49, 32, 0, &[(4, 0, 1)], -16., 4.).flags(6), p(49, 32, 0, &[(4, 1, 1)], 16., 4.).flags(6)]),
    (10890, SHOES, 4, &[p(49, 32, 0, &[(5, 0, 1)], -16., 4.).flags(6), p(49, 32, 0, &[(5, 1, 1)], 16., 4.).flags(6)]),
    (10890, SHOES, 24, &[p(49, 32, 30, &[(4, 0, 4), (0, 0, 6), (1, 0, 6), (2, 0, 7), (3, 0, 7), (0, 0, 6), (1, 0, 7), (2, 0, 7), (3, 0, 6), (0, 0, 7), (4, 0, 4)], -16., 4.).flags(6), p(49, 32, 30, &[(4, 1, 4), (0, 1, 6), (1, 1, 6), (2, 1, 7), (3, 1, 7), (0, 1, 6), (1, 1, 7), (2, 1, 7), (3, 1, 6), (0, 1, 7), (4, 1, 4)], 16., 4.).flags(6)]),
    (11008, SHIRT, 3, &[p(47, 32, 100, &[(24, 2, 1), (25, 2, 1), (26, 2, 1), (27, 2, 6), (26, 2, 1), (25, 2, 1), (24, 2, 5), (25, 2, 1), (26, 2, 1), (27, 2, 1), (28, 2, 1), (29, 2, 1), (30, 2, 1), (31, 2, 5), (29, 2, 1), (28, 2, 1), (27, 2, 1), (26, 2, 1), (25, 2, 1), (24, 2, 1)], 0., 0.).flags(2)]),
    (11008, SHIRT, 28, &[p(47, 32, 100, &[(26, 2, 1), (27, 2, 6), (26, 2, 1), (25, 2, 1), (24, 2, 5), (25, 2, 1), (26, 2, 1), (27, 2, 1), (28, 2, 1), (29, 2, 1), (30, 2, 1)], 0., 0.).flags(2)]),
    (11008, AURA, 31, &[p(25, 64, 100, &[(0, 3, 1), (1, 3, 1), (2, 3, 1), (3, 3, 1)], 0., 0.)]),
    (11012, SHOES, 1, &[p(50, 32, 0, &[(1, 0, 1)], 44., 5.).rgb(128, 128, 128).alpha(0).moves(&[(4, 48)]), p(50, 32, 0, &[(1, 0, 1)], 38., 5.).alpha(0).moves(&[(4, 48)]), p(49, 32, 0, &[(4, 2, 1)], -16., 3.).alpha(0).moves(&[(4, 48)]), p(49, 32, 0, &[(4, 3, 1)], 16., 3.).alpha(0).moves(&[(4, 48)])]),
    (11012, IN_FRONT, 7, &[p(22, 32, 100, &[(8, 15, 1), (9, 15, 1), (10, 15, 1), (11, 15, 1)], -2., -19.5).scale(1.5, 1.5).flags(38)]),
    (11012, IN_FRONT, 192, &[]),
    (11046, BACKPACK, 27, &[p(47, 32, 200, &[(16, 2, 1), (17, 2, 1), (18, 2, 1), (19, 2, 1)], -8., -8.).flags(6)]),
    (11046, BACKPACK, 4, &[p(47, 32, 200, &[(16, 2, 1), (20, 2, 1)], -8., -8.).flags(6)]),
    (11046, FRONTPACK, 31, &[p(47, 32, 0, &[(21, 2, 1)], 0., 0.).flags(2)]),
    (11048, CHEST_BACK, 1, &[p(47, 32, 0, &[(28, 4, 1)], 23., 0.).flags(6), p(47, 32, 0, &[(28, 6, 1)], 23., 0.).alpha(0).flags(6).moves(&[(4, 49)])]),
    (11048, CHEST_BACK, 6, &[p(47, 32, 0, &[(28, 4, 1)], 23., 0.).flags(6), p(47, 32, 0, &[(28, 6, 1)], 23., 0.).flags(6)]),
    (11048, CHEST_BACK, 72, &[p(47, 32, 0, &[(29, 4, 1)], 23., 0.).flags(6)]),
    (11048, CHEST_BACK, 144, &[p(47, 32, 0, &[(30, 4, 1)], 23., 0.).flags(6)]),
    (11048, CHEST, 1, &[p(47, 32, 0, &[(31, 3, 1)], 0., 0.).flags(2), p(47, 32, 0, &[(28, 3, 1)], -8., 0.).flags(6), p(47, 32, 0, &[(28, 5, 1)], -8., 0.).alpha(0).flags(6).moves(&[(4, 49)])]),
    (11048, CHEST, 6, &[p(47, 32, 0, &[(31, 3, 1)], 0., 0.).flags(2), p(47, 32, 0, &[(28, 3, 1)], -8., 0.).flags(6), p(47, 32, 0, &[(28, 5, 1)], -8., 0.).flags(6)]),
    (11048, CHEST, 72, &[p(47, 32, 0, &[(31, 3, 1)], 0., 0.).flags(2), p(47, 32, 0, &[(29, 3, 1)], -8., 0.).flags(6)]),
    (11048, CHEST, 144, &[p(47, 32, 0, &[(31, 3, 1)], 0., 0.).flags(2), p(47, 32, 0, &[(30, 3, 1)], -8., 0.).flags(6)]),
    (11116, HAT, 1, &[p(47, 32, 0, &[(28, 1, 1)], 0., -16.), p(47, 32, 0, &[(29, 1, 1)], 0., -16.).alpha(0).moves(&[(4, 50)])]),
    (11116, HAT, 2, &[p(47, 32, 0, &[(28, 1, 1)], 0., -16.), p(47, 32, 0, &[(29, 1, 1)], 0., -16.).alpha(0).moves(&[(4, 51)])]),
    (11116, HAT, 4, &[p(47, 32, 0, &[(29, 1, 1)], 0., -16.)]),
    (11116, HAT, 24, &[p(47, 32, 0, &[(28, 1, 1)], 0., -16.)]),
    (11132, HAT, 5, &[p(47, 32, 0, &[(22, 4, 1)], 0., -16.).flags(2)]),
    (11132, HAT, 250, &[p(47, 32, 0, &[(23, 4, 1)], 0., -16.).flags(2), p(51, 32, 100, &[(0, 5, 1), (1, 5, 1), (2, 5, 1), (3, 5, 1), (4, 5, 1), (5, 5, 1), (6, 5, 1)], -16., -16.).flags(2)]),
    (11134, IN_FRONT, 7, &[p(51, 32, 200, &[(0, 4, 1), (1, 4, 1), (2, 4, 1), (3, 4, 1), (4, 4, 1), (5, 4, 1)], 0., -16.).flags(34)]),
    (11134, IN_FRONT, 192, &[]),
    (11140, BEHIND, 1, &[p(52, 64, 200, &[(0, 0, 1), (1, 0, 1), (2, 0, 1), (3, 0, 1)], 0., 27.).flags(2)]),
    (11140, BEHIND, 2, &[p(52, 64, 200, &[(0, 1, 1), (1, 1, 1), (2, 1, 1), (3, 1, 1)], 0., 27.).flags(2)]),
    (11140, BEHIND, 4, &[p(52, 64, 100, &[(0, 3, 1), (0, 2, 1), (0, 3, 1), (1, 2, 1)], 0., 27.).flags(2)]),
    (11140, BEHIND, 8, &[p(52, 64, 0, &[(2, 2, 1)], 0., 27.).flags(2)]),
    (11140, BEHIND, 16, &[p(52, 64, 0, &[(3, 2, 1)], 0., 27.).flags(2)]),
    (11154, HAIR, 27, &[p(47, 32, 0, &[(22, 7, 1)], 0., -16.).flags(2)]),
    (11154, HAIR, 4, &[p(47, 32, 100, &[(23, 7, 1), (24, 7, 1)], 0., -16.).flags(2)]),
    (11166, BEHIND, 5, &[p(51, 32, 0, &[(11, 10, 1)], -15., 0.).flags(6)]),
    (11166, BEHIND, 250, &[p(51, 32, 200, &[(12, 10, 1), (13, 10, 1), (14, 10, 1), (15, 10, 1)], -15., 0.).flags(6)]),
    (11166, CHEST_BACK, 31, &[p(47, 32, 0, &[(17, 5, 1)], 0., 0.).flags(2)]),
    (11166, CHEST, 31, &[p(47, 32, 0, &[(17, 5, 1)], 0., 0.).flags(2)]),
    (11232, CHEST_BACK, 31, &[p(47, 32, 0, &[(13, 4, 1)], 0., 0.).flags(2)]),
    (11232, CHEST, 31, &[p(47, 32, 0, &[(13, 4, 1)], 0., 0.).flags(2)]),
    (11232, AURA, 27, &[p(53, 64, 0, &[(0, 2, 1)], 0., 12.).alpha(178), p(53, 64, 0, &[(0, 3, 1)], 0., 12.)]),
    (11232, AURA, 4, &[p(53, 64, 0, &[(0, 2, 1)], 0., 12.).alpha(204), p(53, 64, 0, &[(0, 3, 1)], 0., 12.)]),
    (11242, HAT, 1, &[p(47, 32, 0, &[(15, 7, 1)], 0., -12.).flags(2)]),
    (11242, HAT, 34, &[p(47, 32, 0, &[(17, 7, 1)], 0., -12.).flags(2)]),
    (11242, HAT, 4, &[p(47, 32, 0, &[(15, 7, 1)], 0., -12.).flags(2)]),
    (11242, HAT, 216, &[p(47, 32, 0, &[(17, 7, 1)], 0., -12.).flags(2)]),
    (11250, HAT, 1, &[p(47, 32, 0, &[(7, 4, 1)], 0., -16.), p(47, 32, 0, &[(8, 4, 1)], 0., -16.).alpha(0).moves(&[(4, 52)])]),
    (11250, HAT, 2, &[p(47, 32, 0, &[(7, 4, 1)], 0., -16.), p(47, 32, 0, &[(8, 4, 1)], 0., -16.).alpha(0).moves(&[(4, 53)])]),
    (11250, HAT, 4, &[p(47, 32, 50, &[(7, 4, 1), (0, 0, 3)], 0., -16.)]),
    (11250, HAT, 24, &[p(47, 32, 0, &[(7, 4, 1)], 0., -16.)]),
    (11288, BACKPACK, 5, &[p(53, 64, 0, &[(0, 6, 1)], 32., 15.).flags(7)]),
    (11288, BACKPACK, 34, &[p(54, 64, 100, &[(14, 0, 1), (3, 5, 1), (4, 5, 1), (15, 0, 1), (5, 5, 1)], 24., 32.).flags(6).moves(&[(1, 54)])]),
    (11288, BACKPACK, 216, &[p(53, 64, 0, &[(3, 6, 1), (2, 6, 1), (1, 6, 1), (0, 6, 1)], 32., 15.).flags(23)]),
    (11288, IN_FRONT, 5, &[p(53, 64, 0, &[(0, 6, 1)], -32., 15.).flags(6)]),
    (11288, IN_FRONT, 34, &[p(54, 64, 100, &[(12, 0, 1), (0, 5, 1), (1, 5, 1), (13, 0, 1), (2, 5, 1)], -24., 32.).flags(6).moves(&[(1, 54)])]),
    (11288, IN_FRONT, 192, &[]),
    (11290, BACKPACK, 9, &[p(53, 64, 0, &[(6, 6, 1)], 0., 0.).flags(2)]),
    (11290, BACKPACK, 2, &[p(53, 64, 200, &[(0, 7, 1), (1, 7, 1), (2, 7, 1), (3, 7, 1)], 0., 0.).flags(2)]),
    (11290, BACKPACK, 4, &[p(53, 64, 100, &[(4, 7, 1), (5, 7, 1), (6, 7, 1), (7, 7, 1)], 0., 0.).flags(2)]),
    (11290, BACKPACK, 16, &[p(53, 64, 0, &[(7, 6, 1)], 0., 0.).flags(2)]),
    (11290, FRONTPACK, 27, &[p(53, 64, 0, &[(4, 6, 1)], 0., 0.).flags(2)]),
    (11290, FRONTPACK, 4, &[p(53, 64, 0, &[(5, 6, 1)], 0., 0.).flags(2)]),
    (11294, BACKPACK, 31, &[p(30, 64, 0, &[(0, 2, 1)], -32., 0.), p(30, 64, 0, &[(1, 2, 1)], -32., 0.).alpha(0).moves(&[(4, 55)]), p(30, 64, 0, &[(0, 2, 1)], 32., 0.).flags(1), p(30, 64, 0, &[(1, 2, 1)], 32., 0.).alpha(0).flags(1).moves(&[(4, 55)])]),
    (11300, BACKPACK, 5, &[p(54, 64, 100, &[(5, 1, 1), (6, 1, 1), (7, 1, 1), (8, 1, 1), (9, 1, 1), (10, 1, 1), (11, 1, 1)], 0., 16.).flags(2)]),
    (11300, BACKPACK, 34, &[p(54, 64, 0, &[(1, 2, 1)], 0., 16.).flags(2)]),
    (11300, BACKPACK, 72, &[p(54, 64, 0, &[(1, 1, 1)], 0., 16.).flags(2)]),
    (11300, BACKPACK, 144, &[p(54, 64, 0, &[(3, 1, 1)], 0., 16.).flags(2)]),
    (11302, CHEST_BACK, 1, &[p(55, 32, 100, &[(0, 0, 1), (1, 0, 1), (2, 0, 1), (3, 0, 1), (4, 0, 1), (5, 0, 1), (6, 0, 1)], -16., 0.).flags(6), p(47, 32, 0, &[(1, 5, 1)], 0., 0.).flags(2)]),
    (11302, CHEST_BACK, 34, &[p(55, 32, 0, &[(7, 1, 1)], -16., 0.).flags(6), p(47, 32, 0, &[(1, 5, 1)], 0., 0.).flags(2)]),
    (11302, CHEST_BACK, 4, &[p(55, 32, 0, &[(7, 1, 1)], -16., 0.).alpha(0).flags(6).moves(&[(4, 22)]), p(47, 32, 0, &[(1, 5, 1)], 0., 0.).flags(2), p(55, 32, 0, &[(4, 0, 1)], -16., 0.).alpha(0).flags(6).moves(&[(4, 56)]), p(55, 32, 0, &[(5, 0, 1)], -16., 0.).alpha(0).flags(6).moves(&[(4, 57)]), p(55, 32, 0, &[(6, 0, 1)], -16., 0.).alpha(0).flags(6).moves(&[(4, 58)]), p(55, 32, 0, &[(0, 0, 1)], -16., 0.).alpha(0).flags(6).moves(&[(4, 59)]), p(55, 32, 0, &[(1, 0, 1)], -16., 0.).alpha(0).flags(6).moves(&[(4, 60)]), p(55, 32, 0, &[(2, 0, 1)], -16., 0.).alpha(0).flags(6).moves(&[(4, 61)]), p(55, 32, 0, &[(3, 0, 1)], -16., 0.).alpha(0).flags(6).moves(&[(4, 62)])]),
    (11302, CHEST_BACK, 72, &[p(55, 32, 0, &[(10, 1, 1)], -26., 0.).flags(6), p(47, 32, 0, &[(1, 5, 1)], 0., 0.).flags(2)]),
    (11302, CHEST_BACK, 144, &[p(55, 32, 0, &[(10, 0, 1)], -26., 0.).flags(6), p(47, 32, 0, &[(1, 5, 1)], 0., 0.).flags(2)]),
    (11302, CHEST, 1, &[p(55, 32, 100, &[(0, 0, 1), (1, 0, 1), (2, 0, 1), (3, 0, 1), (4, 0, 1), (5, 0, 1), (6, 0, 1)], -16., 0.).flags(6), p(47, 32, 0, &[(1, 5, 1)], 0., 0.).flags(2)]),
    (11302, CHEST, 34, &[p(55, 32, 0, &[(7, 1, 1)], -16., 0.).flags(6), p(47, 32, 0, &[(1, 5, 1)], 0., 0.).flags(2)]),
    (11302, CHEST, 4, &[p(55, 32, 0, &[(7, 1, 1)], -16., 0.).alpha(0).flags(6).moves(&[(4, 22)]), p(47, 32, 0, &[(1, 5, 1)], 0., 0.).flags(2), p(55, 32, 0, &[(4, 0, 1)], -16., 0.).alpha(0).flags(6).moves(&[(4, 56)]), p(55, 32, 0, &[(5, 0, 1)], -16., 0.).alpha(0).flags(6).moves(&[(4, 57)]), p(55, 32, 0, &[(6, 0, 1)], -16., 0.).alpha(0).flags(6).moves(&[(4, 58)]), p(55, 32, 0, &[(0, 0, 1)], -16., 0.).alpha(0).flags(6).moves(&[(4, 59)]), p(55, 32, 0, &[(1, 0, 1)], -16., 0.).alpha(0).flags(6).moves(&[(4, 60)]), p(55, 32, 0, &[(2, 0, 1)], -16., 0.).alpha(0).flags(6).moves(&[(4, 61)]), p(55, 32, 0, &[(3, 0, 1)], -16., 0.).alpha(0).flags(6).moves(&[(4, 62)])]),
    (11302, CHEST, 72, &[p(55, 32, 0, &[(10, 1, 1)], -26., 0.).flags(6), p(47, 32, 0, &[(1, 5, 1)], 0., 0.).flags(2)]),
    (11302, CHEST, 144, &[p(55, 32, 0, &[(10, 0, 1)], -26., 0.).flags(6), p(47, 32, 0, &[(1, 5, 1)], 0., 0.).flags(2)]),
    (11310, SHOES, 9, &[p(49, 32, 0, &[(2, 6, 1)], -16., 8.).flags(6), p(49, 32, 0, &[(2, 7, 1)], 16., 8.).flags(6)]),
    (11310, SHOES, 34, &[p(49, 32, 200, &[(2, 6, 1), (3, 6, 1)], -16., 8.).flags(6), p(49, 32, 200, &[(2, 7, 1), (3, 7, 1)], 16., 8.).flags(6)]),
    (11310, SHOES, 4, &[p(49, 32, 200, &[(4, 6, 1), (5, 6, 1)], -16., 8.).flags(6), p(49, 32, 200, &[(4, 7, 1), (5, 7, 1)], 16., 8.).flags(6)]),
    (11310, SHOES, 144, &[p(49, 32, 0, &[(3, 6, 1)], -16., 8.).flags(6), p(49, 32, 0, &[(3, 7, 1)], 16., 8.).flags(6)]),
    (11314, BACKPACK, 27, &[p(47, 32, 200, &[(0, 6, 1), (1, 6, 1), (2, 6, 1), (3, 6, 1)], -8., -8.).flags(6)]),
    (11314, BACKPACK, 4, &[p(47, 32, 0, &[(4, 6, 1)], -8., -8.).flags(6)]),
    (11314, FRONTPACK, 31, &[p(47, 32, 0, &[(5, 6, 1)], 0., 0.).flags(2)]),
    (11318, CHEST_BACK, 7, &[p(54, 64, 100, &[(0, 5, 1), (1, 5, 1), (2, 5, 1), (3, 5, 1), (4, 5, 1), (5, 5, 1), (6, 5, 1), (7, 5, 1)], 0., 0.).flags(2)]),
    (11318, CHEST_BACK, 72, &[p(54, 64, 0, &[(8, 5, 1)], 0., 0.).flags(2)]),
    (11318, CHEST_BACK, 144, &[p(54, 64, 100, &[(9, 5, 1), (10, 5, 1)], 0., 0.).flags(2)]),
    (11318, CHEST, 7, &[p(55, 32, 100, &[(7, 3, 1), (8, 3, 1), (9, 3, 1), (10, 3, 1), (11, 3, 1), (12, 3, 1), (13, 3, 1), (14, 3, 1)], -15., 0.).flags(6), p(47, 32, 0, &[(6, 6, 1)], 0., 2.).flags(2)]),
    (11318, CHEST, 72, &[p(55, 32, 0, &[(15, 3, 1)], -15., 0.).flags(6), p(47, 32, 0, &[(6, 6, 1)], 0., 2.).flags(2)]),
    (11318, CHEST, 144, &[p(55, 32, 100, &[(16, 3, 1), (17, 3, 1)], -15., 0.).flags(6), p(47, 32, 0, &[(6, 6, 1)], 0., 2.).flags(2)]),
    (11320, HAT, 27, &[p(47, 32, 0, &[(4, 4, 1)], 0., -16.).flags(2)]),
    (11320, HAT, 4, &[p(54, 64, 100, &[(11, 4, 1), (12, 4, 1), (13, 4, 1), (14, 4, 1), (15, 4, 1)], 0., 0.).flags(2)]),
    (11322, CHEST_BACK, 31, &[p(47, 32, 0, &[(6, 4, 1)], 0., 0.).flags(2)]),
    (11322, CHEST, 31, &[p(47, 32, 0, &[(6, 4, 1)], 0., 0.).flags(2)]),
    (11324, CHEST_BACK, 27, &[p(47, 32, 0, &[(2, 5, 1)], 0., 0.).flags(2)]),
    (11324, CHEST_BACK, 4, &[p(47, 32, 0, &[(2, 5, 1)], 0., 0.).flags(2), p(47, 32, 0, &[(3, 5, 1)], 0., 0.).alpha(0).flags(2).moves(&[(4, 63)])]),
    (11324, CHEST, 27, &[p(47, 32, 0, &[(2, 5, 1)], 0., 0.).flags(2)]),
    (11324, CHEST, 4, &[p(47, 32, 0, &[(2, 5, 1)], 0., 0.).flags(2), p(47, 32, 0, &[(3, 5, 1)], 0., 0.).alpha(0).flags(2).moves(&[(4, 63)])]),
    (11350, BACKPACK, 7, &[p(54, 64, 400, &[(12, 1, 1), (11, 2, 1), (12, 2, 1), (13, 2, 1)], -32., 10.).flags(16)]),
    (11350, BACKPACK, 216, &[p(54, 64, 0, &[(15, 1, 1), (14, 1, 1), (13, 1, 1), (12, 1, 1)], -32., 10.).flags(16)]),
    (11352, AURA, 7, &[p(54, 64, 100, &[(0, 6, 1), (1, 6, 1), (2, 6, 1), (3, 6, 1), (4, 6, 1), (5, 6, 1), (6, 6, 1), (7, 6, 1), (0, 6, 10)], 0., 8.).flags(2)]),
    (11352, AURA, 8, &[p(54, 64, 80, &[(12, 6, 1), (13, 6, 1), (14, 6, 1)], 32., 40.).flags(19), p(54, 64, 100, &[(0, 6, 1), (1, 6, 1), (2, 6, 1), (3, 6, 1), (4, 6, 1), (5, 6, 1), (6, 6, 1), (7, 6, 1), (0, 6, 10)], 0., 8.).flags(2)]),
    (11352, AURA, 16, &[p(54, 64, 80, &[(12, 6, 1), (13, 6, 1), (14, 6, 1)], 32., -56.).turned(180., 0., 0.).flags(34), p(54, 64, 80, &[(12, 6, 1), (13, 6, 1), (14, 6, 1)], -32., -56.).turned(180., 0., 0.).flags(35), p(54, 64, 100, &[(0, 6, 1), (1, 6, 1), (2, 6, 1), (3, 6, 1), (4, 6, 1), (5, 6, 1), (6, 6, 1), (7, 6, 1), (0, 6, 10)], 0., 8.).flags(2)]),
    (11356, SHOES, 5, &[p(56, 32, 0, &[(0, 0, 1)], -16., 2.).flags(6), p(56, 32, 0, &[(0, 1, 1)], 16., 2.).flags(6)]),
    (11356, SHOES, 2, &[p(56, 32, 100, &[(0, 0, 1), (1, 0, 1)], -16., 2.).flags(6), p(56, 32, 100, &[(0, 1, 1), (1, 1, 1)], 16., 2.).flags(6)]),
    (11356, SHOES, 24, &[p(56, 32, 0, &[(2, 0, 1)], -16., 2.).flags(6), p(56, 32, 0, &[(2, 1, 1)], 16., 2.).flags(6)]),
    (11386, AURA, 27, &[p(54, 64, 150, &[(0, 8, 1), (1, 8, 1), (2, 8, 1), (3, 8, 1), (4, 8, 1), (5, 8, 1), (6, 8, 1), (7, 8, 1), (8, 8, 1), (9, 8, 1), (10, 8, 1), (11, 8, 1)], 0., 8.).flags(2)]),
    (11386, AURA, 4, &[p(54, 64, 100, &[(0, 8, 1), (1, 8, 1), (2, 8, 1), (3, 8, 1), (4, 8, 1), (5, 8, 1), (6, 8, 1), (7, 8, 1), (8, 8, 1), (9, 8, 1), (10, 8, 1), (11, 8, 1)], 0., 8.).flags(2)]),
    (11458, BACKPACK, 27, &[p(47, 32, 0, &[(23, 8, 1)], -8., -8.).flags(6)]),
    (11458, BACKPACK, 4, &[p(47, 32, 200, &[(23, 8, 1), (24, 8, 1), (25, 8, 1)], -8., -8.).flags(6)]),
    (11458, FRONTPACK, 31, &[p(47, 32, 0, &[(26, 8, 1)], 0., 0.).flags(2)]),
    (11462, BACKPACK, 7, &[p(54, 64, 0, &[(15, 5, 1)], 40., 14.).flags(17)]),
    (11462, BACKPACK, 88, &[p(54, 64, 0, &[(12, 5, 1), (13, 5, 1), (14, 5, 1), (15, 5, 1)], 40., 14.).flags(17)]),
    (11466, HAT, 27, &[p(54, 64, 0, &[(13, 8, 1)], 0., 0.).flags(2)]),
    (11466, HAT, 4, &[p(54, 64, 0, &[(13, 8, 1)], 0., 0.).flags(2), p(54, 64, 0, &[(14, 8, 1)], 0., 0.).alpha(0).flags(2).moves(&[(4, 64)])]),
    (11468, SHOES, 31, &[p(54, 64, 0, &[(13, 7, 1)], 0., 10.).flags(2)]),
    (11482, BACKPACK, 27, &[p(47, 32, 200, &[(8, 9, 1), (9, 9, 1), (10, 9, 1), (11, 9, 1)], 1., 0.).flags(6)]),
    (11482, BACKPACK, 4, &[p(47, 32, 100, &[(13, 9, 1), (14, 9, 1), (15, 9, 1), (16, 9, 1)], 1., 0.).flags(6)]),
    (11482, FRONTPACK, 27, &[p(47, 32, 0, &[(12, 9, 1)], 1., 0.).flags(6)]),
    (11482, FRONTPACK, 4, &[p(47, 32, 0, &[(17, 9, 1)], 1., 0.).flags(6)]),
    (11504, BACKPACK, 7, &[p(54, 64, 0, &[(0, 12, 1)], -32., 1.).flags(16)]),
    (11504, BACKPACK, 24, &[p(54, 64, 0, &[(6, 12, 1), (5, 12, 1), (4, 12, 1), (3, 12, 1)], -32., 1.).flags(16)]),
    (11506, FACE, 27, &[p(54, 64, 0, &[(11, 10, 1)], 2.5, 0.).flags(6)]),
    (11506, FACE, 4, &[p(54, 64, 0, &[(12, 10, 1)], 2.5, 0.).flags(6)]),
    (11508, FACE, 27, &[p(54, 64, 0, &[(13, 10, 1)], 2.5, 0.).flags(6)]),
    (11508, FACE, 4, &[p(54, 64, 0, &[(14, 10, 1)], 2.5, 0.).flags(6)]),
    (11532, SHOES, 31, &[p(54, 64, 0, &[(14, 7, 1)], 0., 10.).flags(2)]),
    (11536, FACE, 27, &[p(47, 32, 0, &[(19, 9, 1)], 0., 0.).flags(2)]),
    (11536, FACE, 4, &[p(47, 32, 200, &[(19, 9, 2), (20, 9, 1)], 0., 0.).flags(2)]),
    (11536, FACE, 1024, &[p(47, 32, 0, &[(19, 9, 1)], 0., 0.).flags(2), p(55, 32, 150, &[(26, 7, 1), (24, 7, 1), (25, 7, 1)], 3., -4.).flags(6)]),
    (11544, BACKPACK, 7, &[p(54, 64, 200, &[(0, 13, 1), (0, 14, 1), (1, 14, 1), (2, 14, 1), (0, 14, 1)], 32., 14.).flags(17)]),
    (11544, BACKPACK, 216, &[p(54, 64, 0, &[(0, 13, 1), (1, 13, 1), (2, 13, 1), (3, 13, 1)], 32., 14.).flags(17)]),
    (11546, FACE, 3, &[p(47, 32, 0, &[(24, 9, 1)], 0., -16.).flags(2)]),
    (11546, FACE, 4, &[p(47, 32, 0, &[(28, 9, 1)], 0., -16.).flags(2)]),
    (11546, FACE, 24, &[p(47, 32, 0, &[(25, 9, 1)], 0., -16.).flags(2)]),
    (11588, BACKPACK, 5, &[p(54, 64, 0, &[(11, 14, 1)], -32., 0.).flags(16)]),
    (11588, BACKPACK, 34, &[p(54, 64, 200, &[(10, 13, 1), (11, 13, 1), (12, 13, 1), (13, 13, 1), (14, 13, 1), (15, 13, 1), (10, 14, 1), (11, 14, 1)], -32., 0.).flags(16)]),
    (11588, BACKPACK, 88, &[p(54, 64, 0, &[(14, 14, 1), (13, 14, 1), (12, 14, 1), (11, 14, 1)], -32., 0.).flags(16)]),
    (11594, BACKPACK, 1, &[p(57, 64, 100, &[(0, 10, 5), (1, 10, 5), (0, 10, 5), (1, 10, 5), (0, 10, 3), (2, 10, 1), (3, 10, 1), (1, 10, 5), (0, 10, 5), (1, 10, 5), (0, 10, 4), (3, 10, 1), (0, 10, 2), (3, 10, 1), (0, 10, 2), (4, 10, 1), (5, 10, 1), (6, 10, 10), (7, 10, 1), (0, 10, 10)], 0., 0.).flags(2)]),
    (11594, BACKPACK, 26, &[p(57, 64, 100, &[(8, 10, 1), (9, 10, 1), (10, 10, 1)], 0., 0.).flags(2)]),
    (11594, BACKPACK, 4, &[p(57, 64, 100, &[(11, 10, 1), (12, 10, 1)], 0., 0.).flags(2)]),
    (11594, FRONTPACK, 31, &[p(57, 64, 0, &[(13, 10, 1)], 0., 0.).flags(2)]),
    (11624, CHEST_BACK, 27, &[p(47, 32, 0, &[(11, 10, 1)], 0., 0.).flags(2)]),
    (11624, CHEST_BACK, 4, &[p(47, 32, 0, &[(13, 10, 1)], 0., 0.).flags(2)]),
    (11624, CHEST, 27, &[p(47, 32, 0, &[(11, 10, 1)], 0., 0.).flags(2)]),
    (11624, CHEST, 4, &[p(47, 32, 0, &[(13, 10, 1)], 0., 0.).flags(2)]),
    (11626, HAT, 27, &[p(47, 32, 0, &[(28, 11, 1)], 0., -16.).flags(2)]),
    (11626, HAT, 4, &[p(47, 32, 0, &[(29, 11, 1)], 0., -16.).flags(2)]),
    (11628, SHOES, 31, &[p(56, 32, 0, &[(0, 0, 1)], 14., 2.).flags(6), p(56, 32, 0, &[(0, 0, 1)], 4., 2.).flags(6)]),
    (11660, BACKPACK, 7, &[p(58, 64, 100, &[(4, 0, 10), (5, 0, 1), (6, 0, 1), (7, 0, 1), (8, 0, 1)], 34., 18.).flags(17)]),
    (11660, BACKPACK, 216, &[p(58, 64, 0, &[(3, 0, 1), (2, 0, 1), (1, 0, 1), (0, 0, 1)], 34., 18.).flags(17)]),
    (11662, BACKPACK, 7, &[p(58, 64, 100, &[(4, 1, 10), (5, 1, 1), (6, 1, 1), (7, 1, 1), (8, 1, 1)], 34., 18.).flags(17)]),
    (11662, BACKPACK, 216, &[p(58, 64, 0, &[(3, 1, 1), (2, 1, 1), (1, 1, 1), (0, 1, 1)], 34., 18.).flags(17)]),
    (11664, BACKPACK, 7, &[p(58, 64, 200, &[(9, 0, 1), (10, 0, 1)], -32., 10.).flags(16)]),
    (11664, BACKPACK, 216, &[p(58, 64, 0, &[(14, 0, 1), (13, 0, 1), (12, 0, 1), (11, 0, 1)], -32., 10.).flags(16)]),
    (11666, BACKPACK, 7, &[p(58, 64, 200, &[(9, 1, 1), (10, 1, 1)], -32., 10.).flags(16)]),
    (11666, BACKPACK, 216, &[p(58, 64, 0, &[(14, 1, 1), (13, 1, 1), (12, 1, 1), (11, 1, 1)], -32., 10.).flags(16)]),
    (11670, SHOES, 5, &[p(56, 32, 200, &[(10, 1, 1), (11, 1, 1), (12, 1, 1)], 18.5, 7.).flags(6), p(56, 32, 200, &[(10, 0, 1), (11, 0, 1), (12, 0, 1)], -12.5, 7.).flags(6), p(58, 64, 200, &[(1, 2, 1), (2, 2, 1), (3, 2, 1), (4, 2, 1), (5, 2, 1), (6, 2, 1), (7, 2, 1), (8, 2, 1)], 3., 9.).flags(6)]),
    (11670, SHOES, 34, &[p(56, 32, 200, &[(13, 1, 1), (14, 1, 1), (15, 1, 1)], 18.5, 7.).flags(6), p(56, 32, 200, &[(13, 0, 1), (14, 0, 1), (15, 0, 1)], -12.5, 7.).flags(6), p(58, 64, 200, &[(1, 2, 1), (2, 2, 1), (3, 2, 1), (4, 2, 1), (5, 2, 1), (6, 2, 1), (7, 2, 1), (8, 2, 1)], 3., 9.).flags(6)]),
    (11670, SHOES, 216, &[p(56, 32, 200, &[(13, 1, 1), (14, 1, 1), (15, 1, 1)], 18.5, 7.).flags(6), p(56, 32, 200, &[(13, 0, 1), (14, 0, 1), (15, 0, 1)], -12.5, 7.).flags(6)]),
    (11672, BEHIND, 31, &[p(58, 64, 0, &[(9, 2, 1)], 1., -2.).alpha(0).flags(70).moves(&[(4, 65)]), p(58, 64, 0, &[(10, 2, 1)], 1., -2.).alpha(0).flags(70).moves(&[(4, 66)])]),
    (11672, HAT, 31, &[p(47, 32, 0, &[(19, 11, 1)], 0., -16.).flags(2), p(47, 32, 0, &[(20, 11, 1)], 0., -16.).alpha(0).flags(2).moves(&[(4, 67)])]),
    (11700, SHOES, 31, &[p(54, 64, 0, &[(15, 15, 1)], 0., 0.).flags(2)]),
    (11714, CHEST_BACK, 1, &[p(47, 32, 0, &[(30, 12, 1)], 0., 0.), p(47, 32, 0, &[(31, 12, 1)], 0., 0.).alpha(0).moves(&[(4, 68)])]),
    (11714, CHEST_BACK, 2, &[p(47, 32, 0, &[(30, 12, 1)], 0., 0.), p(47, 32, 0, &[(31, 12, 1)], 0., 0.).alpha(0).moves(&[(4, 3)])]),
    (11714, CHEST_BACK, 28, &[p(47, 32, 0, &[(30, 12, 1)], 0., 0.)]),
    (11714, CHEST, 1, &[p(47, 32, 0, &[(30, 12, 1)], 0., 0.), p(47, 32, 0, &[(31, 12, 1)], 0., 0.).alpha(0).moves(&[(4, 68)])]),
    (11714, CHEST, 2, &[p(47, 32, 0, &[(30, 12, 1)], 0., 0.), p(47, 32, 0, &[(31, 12, 1)], 0., 0.).alpha(0).moves(&[(4, 3)])]),
    (11714, CHEST, 28, &[p(47, 32, 0, &[(30, 12, 1)], 0., 0.)]),
    (11720, FACE, 3, &[p(47, 32, 0, &[(25, 12, 1)], 0., -14.).flags(2), p(47, 32, 0, &[(26, 12, 1)], 0., -14.).alpha(0).flags(2).moves(&[(4, 46)])]),
    (11720, FACE, 4, &[p(47, 32, 0, &[(27, 12, 1)], 0., -14.).flags(2)]),
    (11720, FACE, 24, &[p(47, 32, 0, &[(25, 12, 1)], 0., -14.).flags(2), p(47, 32, 0, &[(26, 12, 1)], 0., -14.).alpha(0).flags(2).moves(&[(4, 47)])]),
    (11722, BEHIND, 31, &[p(58, 64, 0, &[(11, 2, 1)], 0., 11.)]),
    (11722, IN_FRONT, 31, &[p(56, 32, 0, &[(17, 0, 1)], -16., 10.).flags(16)]),
    (11750, BEHIND, 1, &[p(58, 64, 0, &[(9, 5, 1)], 0., 10.), p(58, 64, 0, &[(10, 5, 1)], 0., 10.).alpha(0).moves(&[(4, 69)])]),
    (11750, BEHIND, 2, &[p(58, 64, 0, &[(9, 5, 1)], 0., 10.), p(58, 64, 0, &[(10, 5, 1)], 0., 10.).alpha(0).moves(&[(4, 70)])]),
    (11750, BEHIND, 4, &[p(58, 64, 0, &[(9, 5, 1)], 0., 10.), p(58, 64, 0, &[(10, 5, 1)], 0., 10.).alpha(250)]),
    (11750, BEHIND, 24, &[p(58, 64, 0, &[(9, 5, 1)], 0., 10.)]),
    (11750, CHEST_BACK, 1, &[p(47, 32, 0, &[(7, 13, 1)], 0., 0.), p(47, 32, 0, &[(8, 13, 1)], 0., 0.).alpha(0).moves(&[(4, 69)])]),
    (11750, CHEST_BACK, 2, &[p(47, 32, 0, &[(7, 13, 1)], 0., 0.), p(47, 32, 0, &[(8, 13, 1)], 0., 0.).alpha(0).moves(&[(4, 70)])]),
    (11750, CHEST_BACK, 28, &[p(47, 32, 0, &[(7, 13, 1)], 0., 0.)]),
    (11750, CHEST, 1, &[p(47, 32, 0, &[(7, 13, 1)], 0., 0.), p(47, 32, 0, &[(8, 13, 1)], 0., 0.).alpha(0).moves(&[(4, 69)])]),
    (11750, CHEST, 2, &[p(47, 32, 0, &[(7, 13, 1)], 0., 0.), p(47, 32, 0, &[(8, 13, 1)], 0., 0.).alpha(0).moves(&[(4, 70)])]),
    (11750, CHEST, 28, &[p(47, 32, 0, &[(7, 13, 1)], 0., 0.)]),
    (11750, IN_FRONT, 31, &[p(58, 64, 0, &[(9, 6, 1)], 0., 10.).flags(2)]),
    (11752, BEHIND, 1, &[p(58, 64, 0, &[(11, 5, 1)], 0., 10.), p(58, 64, 0, &[(12, 5, 1)], 0., 10.).alpha(0).moves(&[(4, 69)])]),
    (11752, BEHIND, 2, &[p(58, 64, 0, &[(11, 5, 1)], 0., 10.), p(58, 64, 0, &[(12, 5, 1)], 0., 10.).alpha(0).moves(&[(4, 70)])]),
    (11752, BEHIND, 4, &[p(58, 64, 0, &[(11, 5, 1)], 0., 10.), p(58, 64, 0, &[(12, 5, 1)], 0., 10.).alpha(250)]),
    (11752, BEHIND, 24, &[p(58, 64, 0, &[(11, 5, 1)], 0., 10.)]),
    (11752, CHEST_BACK, 1, &[p(47, 32, 0, &[(9, 13, 1)], 0., 0.), p(47, 32, 0, &[(10, 13, 1)], 0., 0.).alpha(0).moves(&[(4, 69)])]),
    (11752, CHEST_BACK, 2, &[p(47, 32, 0, &[(9, 13, 1)], 0., 0.), p(47, 32, 0, &[(10, 13, 1)], 0., 0.).alpha(0).moves(&[(4, 70)])]),
    (11752, CHEST_BACK, 28, &[p(47, 32, 0, &[(9, 13, 1)], 0., 0.)]),
    (11752, CHEST, 1, &[p(47, 32, 0, &[(9, 13, 1)], 0., 0.), p(47, 32, 0, &[(10, 13, 1)], 0., 0.).alpha(0).moves(&[(4, 69)])]),
    (11752, CHEST, 2, &[p(47, 32, 0, &[(9, 13, 1)], 0., 0.), p(47, 32, 0, &[(10, 13, 1)], 0., 0.).alpha(0).moves(&[(4, 70)])]),
    (11752, CHEST, 28, &[p(47, 32, 0, &[(9, 13, 1)], 0., 0.)]),
    (11752, IN_FRONT, 31, &[p(58, 64, 0, &[(11, 6, 1)], 0., 10.).flags(2)]),
    (11760, BEHIND, 3, &[p(58, 64, 0, &[(8, 4, 1)], 0., 0.).flags(2)]),
    (11760, BEHIND, 4, &[p(58, 64, 0, &[(11, 4, 1)], 0., 0.).flags(2)]),
    (11760, BEHIND, 24, &[p(58, 64, 0, &[(8, 4, 1)], 0., 0.).flags(2)]),
    (11760, SHIRT, 3, &[p(47, 32, 40, &[(3, 13, 1), (4, 13, 7), (3, 13, 1), (2, 13, 2), (1, 13, 7), (2, 13, 1), (3, 13, 2), (4, 13, 7), (3, 13, 1), (2, 13, 2), (1, 13, 7), (2, 13, 1), (3, 13, 2), (4, 13, 7), (3, 13, 1), (2, 13, 2), (1, 13, 7), (2, 13, 1), (3, 13, 2), (4, 13, 6), (3, 13, 2), (2, 13, 2), (1, 13, 6), (2, 13, 2), (3, 13, 2), (4, 13, 6), (3, 13, 2), (2, 13, 2), (1, 13, 6), (2, 13, 2), (3, 13, 2), (4, 13, 7), (3, 13, 1), (2, 13, 2), (1, 13, 7), (2, 13, 1), (3, 13, 2), (4, 13, 7), (3, 13, 1), (2, 13, 2), (1, 13, 7), (2, 13, 1), (3, 13, 2), (4, 13, 7), (3, 13, 1), (2, 13, 2), (1, 13, 7), (2, 13, 1), (3, 13, 2), (4, 13, 7), (3, 13, 1), (2, 13, 2), (1, 13, 7), (2, 13, 1), (3, 13, 2), (4, 13, 7), (3, 13, 1), (2, 13, 2), (1, 13, 7), (2, 13, 1), (3, 13, 1)], 0., 0.).flags(2)]),
    (11760, SHIRT, 28, &[p(47, 32, 40, &[(3, 13, 1), (4, 13, 7), (3, 13, 1), (2, 13, 2), (1, 13, 7), (2, 13, 1), (3, 13, 1)], 0., 0.).flags(2)]),
    (11766, BACKPACK, 5, &[p(58, 64, 200, &[(0, 5, 1), (1, 5, 1), (2, 5, 1), (3, 5, 1), (2, 5, 1), (1, 5, 1)], 32., 16.).flags(6)]),
    (11766, BACKPACK, 34, &[p(58, 64, 100, &[(4, 5, 1), (5, 5, 1), (6, 5, 1), (7, 5, 1), (6, 5, 1), (5, 5, 1)], 32., 16.).flags(6)]),
    (11766, BACKPACK, 216, &[p(58, 64, 0, &[(8, 5, 1)], 32., 16.).flags(6)]),
    (11766, FRONTPACK, 31, &[p(47, 32, 0, &[(6, 13, 1)], 0., 0.).flags(2)]),
    (11768, FACE, 3, &[p(47, 32, 200, &[(0, 14, 1), (1, 14, 1), (0, 14, 1), (1, 14, 1), (2, 14, 1), (3, 14, 1), (4, 14, 1), (5, 14, 1), (6, 14, 1), (7, 14, 1), (8, 14, 1), (9, 14, 1), (12, 14, 1), (13, 14, 1), (14, 14, 1), (15, 14, 1), (4, 14, 1), (5, 14, 1), (6, 14, 1), (7, 14, 1), (8, 14, 1), (9, 14, 1), (0, 14, 1), (1, 14, 1), (2, 14, 1), (3, 14, 1), (4, 14, 1), (5, 14, 1), (6, 14, 1), (7, 14, 1), (8, 14, 1), (9, 14, 1), (0, 14, 1), (1, 14, 1), (2, 14, 1), (3, 14, 1), (4, 14, 1), (5, 14, 1), (10, 14, 1), (11, 14, 1), (8, 14, 1), (9, 14, 1)], 0., -16.).flags(2)]),
    (11768, FACE, 4, &[p(47, 32, 200, &[(18, 14, 1), (19, 14, 1), (20, 14, 1), (21, 14, 1), (22, 14, 1)], 0., -16.).flags(2)]),
    (11768, FACE, 24, &[p(47, 32, 200, &[(4, 14, 1), (5, 14, 1), (6, 14, 1), (7, 14, 1), (8, 14, 1), (9, 14, 1), (0, 14, 1), (1, 14, 1), (2, 14, 1), (3, 14, 1)], 0., -16.).flags(2)]),
    (11770, BEHIND, 7, &[p(58, 64, 200, &[(0, 6, 1), (1, 6, 1), (2, 6, 1), (3, 6, 1), (4, 6, 1), (5, 6, 1)], 0., -32.).flags(34)]),
    (11770, BEHIND, 24, &[p(58, 64, 50, &[(6, 6, 1), (7, 6, 1)], 0., -32.).flags(34)]),
    (11790, BACKPACK, 7, &[p(58, 64, 200, &[(2, 3, 1), (3, 3, 1), (4, 3, 1), (5, 3, 1)], -32., 16.).flags(16)]),
    (11790, BACKPACK, 216, &[p(58, 64, 0, &[(9, 3, 1), (8, 3, 1), (7, 3, 1), (6, 3, 1)], -32., 16.).flags(16)]),
    (11792, CHEST_BACK, 31, &[p(47, 32, 0, &[(1, 12, 1)], 0., 0.).flags(2)]),
    (11792, CHEST, 31, &[p(47, 32, 0, &[(1, 12, 1)], 0., 0.).flags(2)]),
    (11814, HAT, 3, &[p(47, 32, 200, &[(6, 12, 1), (7, 12, 2), (5, 12, 1), (4, 12, 15), (5, 12, 1), (6, 12, 1), (7, 12, 1), (6, 12, 1), (7, 12, 2), (8, 12, 2), (9, 12, 2), (7, 12, 3)], 0., -30.).flags(2)]),
    (11814, HAT, 4, &[p(47, 32, 100, &[(10, 12, 1), (11, 12, 1), (12, 12, 1), (13, 12, 1)], 0., -30.).flags(2)]),
    (11814, HAT, 24, &[p(47, 32, 0, &[(4, 12, 1)], 0., -30.).flags(2)]),
    (11870, BACKPACK, 7, &[p(58, 64, 200, &[(0, 8, 1), (1, 8, 1), (2, 8, 1), (3, 8, 1), (4, 8, 1), (5, 8, 1)], -32., 0.).flags(16)]),
    (11870, BACKPACK, 216, &[p(58, 64, 0, &[(9, 8, 1), (8, 8, 1), (7, 8, 1), (6, 8, 1)], -32., 0.).flags(16)]),
    (11876, CHEST_BACK, 31, &[p(58, 64, 0, &[(13, 5, 1)], 0., 0.).flags(2)]),
    (11878, HAIR, 27, &[p(47, 32, 0, &[(4, 15, 1)], -1., -22.).flags(6)]),
    (11878, HAIR, 4, &[p(47, 32, 220, &[(4, 15, 1), (7, 15, 9)], -1., -22.).flags(6)]),
    (11882, FACE, 27, &[p(47, 32, 0, &[(0, 15, 1)], 0., -1.).flags(2)]),
    (11882, FACE, 4, &[p(47, 32, 0, &[(1, 15, 1)], 0., -1.).flags(2)]),
    (11882, AURA, 3, &[p(55, 32, 0, &[(0, 22, 1)], 0., 16.).flags(2).moves(&[(1, 71)]), p(55, 32, 0, &[(1, 22, 1)], 0., 16.).flags(2).moves(&[(1, 71)]), p(55, 32, 0, &[(0, 22, 1)], -30., 16.).flags(2).moves(&[(1, 72)]), p(55, 32, 0, &[(1, 22, 1)], -30., 16.).flags(2).moves(&[(1, 72)]), p(55, 32, 0, &[(0, 22, 1)], 30., 16.).flags(2).moves(&[(1, 73)]), p(55, 32, 0, &[(1, 22, 1)], 30., 16.).flags(2).moves(&[(1, 73)]), p(55, 32, 0, &[(0, 22, 1)], -30., 16.).flags(2).moves(&[(1, 74)]), p(55, 32, 0, &[(1, 22, 1)], -30., 16.).flags(2).moves(&[(1, 74)]), p(55, 32, 0, &[(0, 22, 1)], 30., 16.).flags(2).moves(&[(1, 75)]), p(55, 32, 0, &[(1, 22, 1)], 30., 16.).flags(2).moves(&[(1, 75)])]),
    (11882, AURA, 4, &[p(55, 32, 0, &[(4, 22, 1)], 0., 16.).flags(3).moves(&[(1, 76)]), p(55, 32, 0, &[(4, 22, 1)], -30., 16.).flags(3).moves(&[(1, 77)]), p(55, 32, 0, &[(4, 22, 1)], 30., 16.).flags(3).moves(&[(1, 77)]), p(55, 32, 0, &[(4, 22, 1)], -30., 16.).flags(3).moves(&[(1, 78)]), p(55, 32, 0, &[(4, 22, 1)], 30., 16.).flags(3).moves(&[(1, 78)])]),
    (11882, AURA, 24, &[p(55, 32, 0, &[(4, 22, 1)], 0., 16.).flags(2).moves(&[(1, 71)]), p(55, 32, 0, &[(1, 22, 1)], 0., 16.).flags(2).moves(&[(1, 71)]), p(55, 32, 0, &[(4, 22, 1)], -30., 16.).flags(2).moves(&[(1, 72)]), p(55, 32, 0, &[(1, 22, 1)], -30., 16.).flags(2).moves(&[(1, 72)]), p(55, 32, 0, &[(4, 22, 1)], 30., 16.).flags(2).moves(&[(1, 73)]), p(55, 32, 0, &[(1, 22, 1)], 30., 16.).flags(2).moves(&[(1, 73)]), p(55, 32, 0, &[(4, 22, 1)], -30., 16.).flags(2).moves(&[(1, 79)]), p(55, 32, 0, &[(1, 22, 1)], -30., 16.).flags(2).moves(&[(1, 79)]), p(55, 32, 0, &[(4, 22, 1)], 30., 16.).flags(2).moves(&[(1, 80)]), p(55, 32, 0, &[(1, 22, 1)], 30., 16.).flags(2).moves(&[(1, 80)])]),
    (11884, FACE, 27, &[p(47, 32, 0, &[(2, 15, 1)], 0., -1.).flags(2)]),
    (11884, FACE, 4, &[p(47, 32, 0, &[(3, 15, 1)], 0., -1.).flags(2)]),
    (11884, AURA, 3, &[p(55, 32, 0, &[(10, 22, 1)], 0., 16.).flags(2).moves(&[(1, 71)]), p(55, 32, 0, &[(11, 22, 1)], 0., 16.).flags(2).moves(&[(1, 71)]), p(55, 32, 0, &[(10, 22, 1)], -30., 16.).flags(2).moves(&[(1, 72)]), p(55, 32, 0, &[(11, 22, 1)], -30., 16.).flags(2).moves(&[(1, 72)]), p(55, 32, 0, &[(10, 22, 1)], 30., 16.).flags(2).moves(&[(1, 73)]), p(55, 32, 0, &[(11, 22, 1)], 30., 16.).flags(2).moves(&[(1, 73)]), p(55, 32, 0, &[(10, 22, 1)], -30., 16.).flags(2).moves(&[(1, 74)]), p(55, 32, 0, &[(11, 22, 1)], -30., 16.).flags(2).moves(&[(1, 74)]), p(55, 32, 0, &[(10, 22, 1)], 30., 16.).flags(2).moves(&[(1, 75)]), p(55, 32, 0, &[(11, 22, 1)], 30., 16.).flags(2).moves(&[(1, 75)])]),
    (11884, AURA, 4, &[p(55, 32, 0, &[(14, 22, 1)], 0., 16.).flags(3).moves(&[(1, 76)]), p(55, 32, 0, &[(14, 22, 1)], -30., 16.).flags(3).moves(&[(1, 77)]), p(55, 32, 0, &[(14, 22, 1)], 30., 16.).flags(3).moves(&[(1, 77)]), p(55, 32, 0, &[(14, 22, 1)], -30., 16.).flags(3).moves(&[(1, 78)]), p(55, 32, 0, &[(14, 22, 1)], 30., 16.).flags(3).moves(&[(1, 78)])]),
    (11884, AURA, 24, &[p(55, 32, 0, &[(14, 22, 1)], 0., 16.).flags(2).moves(&[(1, 71)]), p(55, 32, 0, &[(11, 22, 1)], 0., 16.).flags(2).moves(&[(1, 71)]), p(55, 32, 0, &[(14, 22, 1)], -30., 16.).flags(2).moves(&[(1, 72)]), p(55, 32, 0, &[(11, 22, 1)], -30., 16.).flags(2).moves(&[(1, 72)]), p(55, 32, 0, &[(14, 22, 1)], 30., 16.).flags(2).moves(&[(1, 73)]), p(55, 32, 0, &[(11, 22, 1)], 30., 16.).flags(2).moves(&[(1, 73)]), p(55, 32, 0, &[(14, 22, 1)], -30., 16.).flags(2).moves(&[(1, 79)]), p(55, 32, 0, &[(11, 22, 1)], -30., 16.).flags(2).moves(&[(1, 79)]), p(55, 32, 0, &[(14, 22, 1)], 30., 16.).flags(2).moves(&[(1, 80)]), p(55, 32, 0, &[(11, 22, 1)], 30., 16.).flags(2).moves(&[(1, 80)])]),
    (11906, HAT, 31, &[p(47, 32, 0, &[(7, 16, 1)], 0., -16.).flags(2)]),
    (11908, HAT, 31, &[p(47, 32, 0, &[(9, 16, 1)], 0., -16.).flags(2)]),
    (11988, BEHIND, 7, &[p(58, 64, 0, &[(12, 6, 1)], 0., -24.).flags(2)]),
    (11988, BEHIND, 216, &[p(58, 64, 0, &[(13, 6, 1)], 0., -24.).flags(2)]),
    (11988, CHEST_BACK, 31, &[p(47, 32, 0, &[(6, 16, 1)], 0., 0.).flags(2)]),
    (11988, CHEST, 31, &[p(47, 32, 0, &[(6, 16, 1)], 0., 0.).flags(2)]),
    (11992, BACKPACK, 5, &[p(58, 64, 400, &[(0, 9, 1), (1, 9, 1), (2, 9, 1), (3, 9, 1)], -32., 0.).flags(22)]),
    (11992, BACKPACK, 34, &[p(58, 64, 100, &[(4, 9, 1), (5, 9, 1), (6, 9, 1), (7, 9, 1)], -32., 0.).flags(22)]),
    (11992, BACKPACK, 24, &[p(58, 64, 0, &[(10, 9, 2), (9, 9, 1), (8, 9, 1)], -32., 0.).flags(22)]),
    (11992, FRONTPACK, 5, &[p(55, 32, 0, &[(2, 24, 1)], -16., 0.).flags(22)]),
    (11992, FRONTPACK, 58, &[p(55, 32, 100, &[(2, 24, 1), (3, 24, 1), (4, 24, 1), (5, 24, 1)], -16., 0.).flags(22)]),
    (11992, FRONTPACK, 192, &[p(55, 32, 400, &[(2, 24, 1), (3, 24, 1), (4, 24, 1), (5, 24, 1)], -16., 0.).flags(22)]),
    (12000, AURA, 27, &[p(58, 64, 0, &[(0, 7, 1)], -10., -42.).scale(0., 0.).flags(230).moves(&[(2, 143), (3, 144)])]),
    (12000, AURA, 4, &[p(58, 64, 100, &[(1, 7, 1), (2, 7, 1), (3, 7, 1)], -10., -42.).scale(0., 0.).flags(230).moves(&[(2, 143), (3, 144)])]),
    (12042, SHOES, 29, &[p(56, 32, 0, &[(26, 0, 1)], 9., 12.).flags(6), p(56, 32, 0, &[(26, 1, 1)], 40.5, 12.).flags(6)]),
    (12042, SHOES, 34, &[p(56, 32, 100, &[(26, 0, 1), (27, 0, 1)], 9., 12.).flags(6), p(56, 32, 100, &[(26, 1, 1), (27, 1, 1)], 40.5, 12.).flags(6)]),
    (12050, SHOES, 1, &[p(56, 32, 0, &[(28, 0, 1)], -16., 5.).flags(6), p(56, 32, 0, &[(28, 1, 1)], 16., 5.).flags(6)]),
    (12050, SHOES, 34, &[p(56, 32, 0, &[(28, 0, 1)], -16., 5.).flags(6), p(56, 32, 0, &[(29, 0, 1)], -16., 5.).alpha(0).flags(6).moves(&[(4, 81)]), p(56, 32, 0, &[(28, 1, 1)], 16., 5.).flags(6), p(56, 32, 0, &[(29, 1, 1)], 16., 5.).alpha(0).flags(6).moves(&[(4, 81)])]),
    (12050, SHOES, 4, &[p(56, 32, 0, &[(28, 0, 1)], -16., 5.).flags(6), p(56, 32, 0, &[(29, 0, 1)], -16., 5.).alpha(0).flags(6).moves(&[(4, 82)]), p(56, 32, 0, &[(28, 1, 1)], 16., 5.).flags(6), p(56, 32, 0, &[(29, 1, 1)], 16., 5.).alpha(0).flags(6).moves(&[(4, 82)])]),
    (12050, SHOES, 216, &[p(56, 32, 0, &[(28, 0, 1)], -16., 5.).flags(6), p(56, 32, 0, &[(29, 0, 1)], -16., 5.).flags(6), p(56, 32, 0, &[(28, 1, 1)], 16., 5.).flags(6), p(56, 32, 0, &[(29, 1, 1)], 16., 5.).flags(6)]),
    (12052, BEHIND, 3, &[p(58, 64, 200, &[(5, 10, 1), (6, 10, 1), (7, 10, 1), (8, 10, 1), (9, 10, 1), (10, 10, 1), (11, 10, 1), (12, 10, 1), (13, 10, 1), (5, 10, 1), (6, 10, 1), (7, 10, 1), (14, 10, 1), (15, 10, 1), (14, 10, 1), (7, 10, 1), (6, 10, 1), (7, 10, 1), (8, 10, 1), (9, 10, 1), (10, 10, 1), (11, 10, 1), (6, 10, 1), (5, 10, 1)], 0., 0.).flags(2), p(58, 64, 200, &[(5, 10, 1), (6, 10, 1), (7, 10, 1), (8, 10, 1), (9, 10, 1), (10, 10, 1), (11, 10, 1), (12, 10, 1), (13, 10, 1), (5, 10, 1), (6, 10, 1), (7, 10, 1), (14, 10, 1), (15, 10, 1), (14, 10, 1), (7, 10, 1), (6, 10, 1), (7, 10, 1), (8, 10, 1), (9, 10, 1), (10, 10, 1), (11, 10, 1), (6, 10, 1), (5, 10, 1)], 0., 0.).flags(2)]),
    (12052, BEHIND, 4, &[p(58, 64, 0, &[(15, 9, 1)], 0., 0.).flags(2), p(58, 64, 0, &[(15, 9, 1)], 0., 0.).flags(2)]),
    (12052, BEHIND, 24, &[p(58, 64, 200, &[(9, 10, 1), (10, 10, 1), (11, 10, 1), (12, 10, 1), (13, 10, 1), (5, 10, 1), (6, 10, 1), (7, 10, 1), (14, 10, 1), (15, 10, 1)], 0., 0.).flags(2), p(58, 64, 200, &[(9, 10, 1), (10, 10, 1), (11, 10, 1), (12, 10, 1), (13, 10, 1), (5, 10, 1), (6, 10, 1), (7, 10, 1), (14, 10, 1), (15, 10, 1)], 0., 0.).flags(2)]),
    (12052, CHEST_BACK, 31, &[p(47, 32, 0, &[(24, 15, 1)], 0., 0.).flags(2)]),
    (12052, CHEST, 31, &[p(47, 32, 0, &[(24, 15, 1)], 0., 0.).flags(2)]),
    (12174, BACKPACK, 3, &[p(58, 64, 100, &[(0, 12, 1), (1, 12, 1), (2, 12, 1), (3, 12, 1), (4, 12, 18), (0, 12, 1), (1, 12, 1), (2, 12, 1), (3, 12, 1), (4, 12, 8)], -32., 0.).flags(22)]),
    (12174, BACKPACK, 4, &[p(58, 64, 100, &[(4, 12, 12), (0, 12, 1), (1, 12, 1), (2, 12, 1), (3, 12, 1)], -32., 0.).flags(22)]),
    (12174, BACKPACK, 24, &[p(58, 64, 100, &[(5, 12, 1), (6, 12, 1), (7, 12, 1), (8, 12, 1), (7, 12, 1), (6, 12, 1)], -32., 0.).flags(22)]),
    (12182, HAT, 27, &[p(47, 32, 0, &[(14, 15, 1)], 0., -16.).flags(2)]),
    (12182, HAT, 4, &[p(47, 32, 0, &[(14, 15, 1)], 0., -16.).flags(2), p(47, 32, 0, &[(15, 15, 1)], 0., -16.).flags(2)]),
    (12190, CHEST_BACK, 31, &[p(47, 32, 0, &[(18, 15, 1)], 0., 0.).flags(2), p(47, 32, 0, &[(19, 15, 1)], 0., 0.).alpha(0).flags(2).moves(&[(4, 83)])]),
    (12190, CHEST, 31, &[p(47, 32, 0, &[(18, 15, 1)], 0., 0.).flags(2), p(47, 32, 0, &[(19, 15, 1)], 0., 0.).alpha(0).flags(2).moves(&[(4, 83)])]),
    (12224, IN_FRONT, 27, &[p(58, 64, 100, &[(2, 13, 1), (3, 13, 1), (4, 13, 1), (5, 13, 1), (6, 13, 1), (0, 13, 1), (1, 13, 1)], 0., 16.)]),
    (12224, IN_FRONT, 4, &[p(58, 64, 50, &[(2, 13, 1), (3, 13, 1), (4, 13, 1), (5, 13, 1), (6, 13, 1), (0, 13, 1), (1, 13, 1)], 0., 16.)]),
    (12228, FACE, 31, &[p(58, 64, 100, &[(7, 13, 1), (8, 13, 1), (9, 13, 1), (10, 13, 1), (11, 13, 1)], 0., 0.).flags(2)]),
    (12232, HAT, 3, &[p(47, 32, 0, &[(16, 16, 1)], 0., -16.).flags(2), p(47, 32, 0, &[(17, 16, 1)], 0., -16.).alpha(0).flags(2).moves(&[(4, 84)])]),
    (12232, HAT, 28, &[p(47, 32, 0, &[(16, 16, 1)], 0., -16.).flags(2), p(47, 32, 0, &[(17, 16, 1)], 0., -16.).alpha(0).flags(2).moves(&[(4, 85)])]),
    (12234, BACKPACK, 3, &[p(58, 64, 100, &[(7, 14, 8), (8, 14, 1), (9, 14, 1), (10, 14, 1), (7, 14, 12), (8, 14, 1), (9, 14, 1), (10, 14, 1), (7, 14, 6), (8, 14, 1), (9, 14, 1), (10, 14, 1)], -32., 16.).flags(16)]),
    (12234, BACKPACK, 4, &[p(58, 64, 100, &[(10, 14, 1), (7, 14, 6), (8, 14, 1), (9, 14, 1), (10, 14, 1), (7, 14, 8), (8, 14, 1), (9, 14, 1)], -32., 16.).flags(16)]),
    (12234, BACKPACK, 216, &[p(58, 64, 0, &[(14, 14, 1), (13, 14, 1), (12, 14, 1), (11, 14, 1)], -32., 16.).flags(16)]),
    (12236, SHIRT, 31, &[p(58, 64, 200, &[(11, 11, 1), (12, 11, 1), (13, 11, 1), (14, 11, 1)], 0., 0.).flags(2)]),
    (12238, SHOES, 1, &[p(56, 32, 200, &[(0, 3, 1), (1, 3, 1), (2, 3, 1), (3, 3, 1), (0, 3, 2)], 18.5, 8.).flags(6), p(56, 32, 200, &[(0, 2, 1), (1, 2, 1), (2, 2, 1), (3, 2, 1), (0, 2, 2)], -12.5, 8.).flags(6)]),
    (12238, SHOES, 2, &[p(56, 32, 200, &[(4, 3, 1), (5, 3, 1), (6, 3, 1), (7, 3, 1), (4, 3, 2)], 18.5, 8.).flags(6), p(56, 32, 200, &[(4, 2, 1), (5, 2, 1), (6, 2, 1), (7, 2, 1), (4, 2, 2)], -12.5, 8.).flags(6)]),
    (12238, SHOES, 4, &[p(56, 32, 200, &[(10, 3, 1), (11, 3, 1), (12, 3, 1), (13, 3, 1)], 18.5, 8.).flags(6), p(56, 32, 200, &[(10, 2, 1), (11, 2, 1), (12, 2, 1), (13, 2, 1)], -12.5, 8.).flags(6)]),
    (12238, SHOES, 8, &[p(56, 32, 0, &[(8, 3, 1)], 18.5, 8.).flags(6), p(56, 32, 0, &[(8, 2, 1)], -12.5, 8.).flags(6)]),
    (12238, SHOES, 16, &[p(56, 32, 0, &[(9, 3, 1)], 18.5, 8.).flags(6), p(56, 32, 0, &[(9, 2, 1)], -12.5, 8.).flags(6)]),
    (12240, CHEST_BACK, 1, &[p(47, 32, 0, &[(20, 15, 1)], 0., 0.), p(47, 32, 0, &[(21, 15, 1)], 0., 0.).alpha(0).moves(&[(4, 68)])]),
    (12240, CHEST_BACK, 2, &[p(47, 32, 0, &[(20, 15, 1)], 0., 0.), p(47, 32, 0, &[(21, 15, 1)], 0., 0.).alpha(0).moves(&[(4, 3)])]),
    (12240, CHEST_BACK, 28, &[p(47, 32, 0, &[(20, 15, 1)], 0., 0.)]),
    (12240, CHEST, 1, &[p(47, 32, 0, &[(20, 15, 1)], 0., 0.), p(47, 32, 0, &[(21, 15, 1)], 0., 0.).alpha(0).moves(&[(4, 68)])]),
    (12240, CHEST, 2, &[p(47, 32, 0, &[(20, 15, 1)], 0., 0.), p(47, 32, 0, &[(21, 15, 1)], 0., 0.).alpha(0).moves(&[(4, 3)])]),
    (12240, CHEST, 28, &[p(47, 32, 0, &[(20, 15, 1)], 0., 0.)]),
    (12240, BEHIND, 31, &[p(59, 64, 100, &[(0, 1, 1), (1, 1, 1), (2, 1, 1), (3, 1, 1), (4, 1, 1), (5, 1, 1), (6, 1, 1), (7, 1, 1), (8, 1, 1), (9, 1, 1), (10, 1, 1), (11, 1, 1), (12, 1, 1), (13, 1, 1)], 0., 0.).flags(130)]),
    (12240, IN_FRONT, 31, &[p(59, 64, 100, &[(0, 0, 1), (1, 0, 1), (2, 0, 1), (3, 0, 1), (4, 0, 1), (5, 0, 1), (6, 0, 1), (7, 0, 1), (8, 0, 1), (9, 0, 1), (10, 0, 1), (11, 0, 1), (12, 0, 1), (13, 0, 1)], 0., 0.).flags(130)]),
    (12268, SHOES, 31, &[p(56, 32, 0, &[(16, 2, 1)], -18., 10.).flags(6), p(56, 32, 0, &[(16, 3, 1)], 14., 10.).flags(6)]),
    (12294, FACE, 3, &[p(47, 32, 100, &[(18, 17, 10), (19, 17, 1), (20, 17, 1), (21, 17, 1), (22, 17, 1), (18, 17, 19)], 0., -16.).flags(2)]),
    (12294, FACE, 28, &[p(47, 32, 100, &[(18, 17, 4), (19, 17, 1), (20, 17, 1), (21, 17, 1), (22, 17, 1), (18, 17, 4)], 0., -16.).flags(2)]),
    (12296, BEHIND, 5, &[p(58, 64, 0, &[(6, 15, 1)], 0., 17.).flags(2)]),
    (12296, BEHIND, 34, &[p(58, 64, 200, &[(7, 15, 1), (8, 15, 1)], 0., 17.).flags(2)]),
    (12296, BEHIND, 72, &[p(58, 64, 200, &[(9, 15, 1), (10, 15, 1)], 0., 17.).flags(2)]),
    (12296, BEHIND, 144, &[p(58, 64, 200, &[(11, 15, 1), (12, 15, 1)], 0., 17.).flags(2)]),
    (12296, HAIR, 31, &[p(47, 32, 0, &[(23, 17, 1)], 0., -5.).flags(2)]),
    (12298, HAT, 29, &[p(47, 32, 0, &[(0, 18, 1)], 0., -16.).flags(2)]),
    (12298, HAT, 34, &[p(47, 32, 100, &[(0, 18, 1), (1, 18, 1), (2, 18, 1), (3, 18, 1)], 0., -16.).flags(2)]),
    (12302, HAT, 3, &[p(59, 64, 100, &[(0, 3, 1), (1, 3, 1), (2, 3, 1), (3, 3, 1), (4, 3, 1), (5, 3, 1), (6, 3, 1), (7, 3, 1), (8, 3, 1), (9, 3, 1), (10, 3, 1), (11, 3, 1), (0, 3, 10), (1, 3, 1), (2, 3, 1), (3, 3, 1), (4, 3, 1), (5, 3, 1), (6, 3, 1), (7, 3, 1), (8, 3, 1), (9, 3, 1), (10, 3, 1), (11, 3, 1), (0, 3, 5)], 0., 0.).flags(2)]),
    (12302, HAT, 4, &[p(59, 64, 100, &[(0, 4, 1), (1, 4, 1), (2, 4, 1), (3, 4, 1), (4, 4, 1), (5, 4, 1), (6, 4, 1)], 0., 0.).flags(2)]),
    (12302, HAT, 24, &[p(59, 64, 100, &[(10, 3, 1), (11, 3, 1), (0, 3, 10), (1, 3, 1), (2, 3, 1), (3, 3, 1), (4, 3, 1), (5, 3, 1), (6, 3, 1), (7, 3, 1), (8, 3, 1)], 0., 0.).flags(2)]),
    (12304, BACKPACK, 31, &[p(47, 32, 200, &[(4, 18, 1), (5, 18, 1), (6, 18, 1), (7, 18, 1)], 0., 0.).flags(2)]),
    (12306, BACKPACK, 7, &[p(58, 64, 0, &[(0, 15, 1)], -32., 0.).flags(16)]),
    (12306, BACKPACK, 216, &[p(58, 64, 0, &[(4, 15, 1), (3, 15, 1), (2, 15, 1), (1, 15, 1)], -32., 0.).flags(16)]),
    (12306, FRONTPACK, 31, &[p(47, 32, 0, &[(7, 17, 1)], 0., 0.).flags(2)]),
    (12344, IN_FRONT, 31, &[p(55, 32, 100, &[(20, 31, 1), (21, 31, 1), (22, 31, 1), (23, 31, 1), (24, 31, 1), (25, 31, 1), (26, 31, 1), (27, 31, 1)], 0., 0.)]),
    (12346, IN_FRONT, 31, &[p(55, 32, 100, &[(20, 29, 1), (21, 29, 1), (22, 29, 1), (23, 29, 1), (24, 29, 1), (25, 29, 1), (26, 29, 1), (27, 29, 1)], 0., 0.)]),
    (12354, BACKPACK, 3, &[p(59, 64, 100, &[(7, 6, 9), (0, 6, 1), (1, 6, 1), (2, 6, 1), (3, 6, 1), (4, 6, 1), (5, 6, 1), (6, 6, 1), (7, 6, 20), (0, 6, 1), (1, 6, 1), (2, 6, 1), (3, 6, 1), (4, 6, 1), (5, 6, 1), (6, 6, 1), (7, 6, 1)], -32., 0.).flags(16)]),
    (12354, BACKPACK, 4, &[p(59, 64, 100, &[(0, 7, 1), (1, 7, 1), (2, 7, 1), (3, 7, 1), (4, 7, 1), (5, 7, 1)], -32., 0.).flags(16)]),
    (12354, BACKPACK, 24, &[p(59, 64, 0, &[(11, 6, 1), (10, 6, 1), (9, 6, 1), (8, 6, 1)], -32., 0.).flags(16)]),
    (12376, BACKPACK, 7, &[p(59, 64, 200, &[(0, 9, 1), (1, 9, 1), (2, 9, 1), (3, 9, 1), (4, 9, 1), (5, 9, 1)], -12., 10.).flags(16)]),
    (12376, BACKPACK, 216, &[p(59, 64, 0, &[(9, 9, 1), (8, 9, 1), (7, 9, 1), (6, 9, 1)], -12., 10.).flags(16)]),
    (12378, SHIRT, 25, &[p(55, 32, 200, &[(20, 24, 1), (21, 24, 1), (22, 24, 1), (23, 24, 1), (24, 24, 1), (25, 24, 1), (26, 24, 1), (27, 24, 1)], -5., 22.).flags(6), p(55, 32, 200, &[(20, 25, 1), (21, 25, 1), (22, 25, 1), (23, 25, 1), (24, 25, 1), (25, 25, 1), (26, 25, 1), (27, 25, 1)], 3., 22.).flags(6), p(55, 32, 200, &[(21, 26, 1), (22, 26, 1), (23, 26, 1), (24, 26, 1), (25, 26, 1), (26, 26, 1), (27, 26, 1), (28, 26, 1)], 0., 26.).flags(2), p(47, 32, 0, &[(28, 21, 1)], 0., 0.).flags(2), p(55, 32, 0, &[(29, 26, 1)], 2., 27.).flags(6)]),
    (12378, SHIRT, 34, &[p(55, 32, 200, &[(20, 24, 1), (21, 24, 1), (22, 24, 1), (23, 24, 1), (24, 24, 1), (25, 24, 1), (26, 24, 1), (27, 24, 1)], -5., 6.).turned(0., 0., -1.).flags(38).moves(&[(5, 86)]), p(55, 32, 200, &[(20, 25, 1), (21, 25, 1), (22, 25, 1), (23, 25, 1), (24, 25, 1), (25, 25, 1), (26, 25, 1), (27, 25, 1)], 3., 6.).turned(0., 2., 0.).flags(38).moves(&[(5, 86)]), p(55, 32, 200, &[(21, 26, 1), (22, 26, 1), (23, 26, 1), (24, 26, 1), (25, 26, 1), (26, 26, 1), (27, 26, 1), (28, 26, 1)], 0., 26.).flags(2), p(47, 32, 0, &[(28, 21, 1)], 0., 0.).flags(2), p(55, 32, 0, &[(29, 26, 1)], 2., 11.).turned(0., 1., 1.).flags(38).moves(&[(5, 86)])]),
    (12378, SHIRT, 4, &[p(55, 32, 200, &[(20, 24, 1), (21, 24, 1), (22, 24, 1), (23, 24, 1), (24, 24, 1), (25, 24, 1), (26, 24, 1), (27, 24, 1)], -5., 6.).turned(0., 0., -1.).flags(38).moves(&[(5, 87)]), p(55, 32, 200, &[(20, 25, 1), (21, 25, 1), (22, 25, 1), (23, 25, 1), (24, 25, 1), (25, 25, 1), (26, 25, 1), (27, 25, 1)], 3., 6.).turned(0., 2., 0.).flags(38).moves(&[(5, 87)]), p(55, 32, 200, &[(21, 26, 1), (22, 26, 1), (23, 26, 1), (24, 26, 1), (25, 26, 1), (26, 26, 1), (27, 26, 1), (28, 26, 1)], 0., 26.).flags(2), p(47, 32, 0, &[(28, 21, 1)], 0., 0.).flags(2), p(55, 32, 0, &[(29, 26, 1)], 2., 11.).turned(0., 1., 1.).flags(38).moves(&[(5, 87)])]),
    (12380, AURA, 31, &[p(59, 64, 0, &[(0, 11, 1)], 0., 7.).flags(2)]),
    (12380, IN_FRONT, 31, &[p(59, 64, 0, &[(0, 10, 1)], 0., 8.)]),
    (12386, CHEST_BACK, 7, &[p(47, 32, 0, &[(30, 21, 1)], 0., 0.).flags(2), p(55, 32, 100, &[(13, 21, 1), (14, 21, 1), (15, 21, 1), (16, 21, 1), (17, 21, 1), (18, 21, 1), (19, 21, 1), (20, 21, 1)], -24., 16.).flags(2).moves(&[(1, 88)]), p(55, 32, 100, &[(13, 21, 1), (14, 21, 1), (15, 21, 1), (16, 21, 1), (17, 21, 1), (18, 21, 1), (19, 21, 1), (20, 21, 1)], 24., 16.).flags(2).moves(&[(1, 89)])]),
    (12386, CHEST_BACK, 216, &[p(47, 32, 0, &[(30, 21, 1)], 0., 0.).flags(2), p(55, 32, 100, &[(13, 20, 1), (14, 20, 1), (15, 20, 1), (16, 20, 1), (17, 20, 1), (18, 20, 1), (19, 20, 1), (20, 20, 1)], -24., 0.).flags(2), p(55, 32, 100, &[(13, 20, 1), (14, 20, 1), (15, 20, 1), (16, 20, 1), (17, 20, 1), (18, 20, 1), (19, 20, 1), (20, 20, 1)], 24., 0.).flags(2)]),
    (12386, CHEST, 7, &[p(47, 32, 0, &[(30, 21, 1)], 0., 0.).flags(2), p(55, 32, 100, &[(13, 21, 1), (14, 21, 1), (15, 21, 1), (16, 21, 1), (17, 21, 1), (18, 21, 1), (19, 21, 1), (20, 21, 1)], -24., 16.).flags(2).moves(&[(1, 88)]), p(55, 32, 100, &[(13, 21, 1), (14, 21, 1), (15, 21, 1), (16, 21, 1), (17, 21, 1), (18, 21, 1), (19, 21, 1), (20, 21, 1)], 24., 16.).flags(2).moves(&[(1, 89)])]),
    (12386, CHEST, 216, &[p(47, 32, 0, &[(30, 21, 1)], 0., 0.).flags(2), p(55, 32, 100, &[(13, 20, 1), (14, 20, 1), (15, 20, 1), (16, 20, 1), (17, 20, 1), (18, 20, 1), (19, 20, 1), (20, 20, 1)], -24., 0.).flags(2), p(55, 32, 100, &[(13, 20, 1), (14, 20, 1), (15, 20, 1), (16, 20, 1), (17, 20, 1), (18, 20, 1), (19, 20, 1), (20, 20, 1)], 24., 0.).flags(2)]),
    (12388, AURA, 31, &[p(59, 64, 0, &[(0, 15, 1)], 0., 7.).flags(2)]),
    (12388, IN_FRONT, 31, &[p(59, 64, 0, &[(0, 14, 1)], 0., 8.)]),
    (12390, AURA, 31, &[p(59, 64, 0, &[(0, 13, 1)], 0., 7.).flags(2)]),
    (12390, IN_FRONT, 31, &[p(59, 64, 0, &[(0, 12, 1)], 0., 8.)]),
    (12392, BACKPACK, 1, &[p(60, 64, 200, &[(0, 9, 1), (1, 9, 1), (2, 9, 1), (3, 9, 1), (4, 9, 1), (5, 9, 1), (6, 9, 1), (7, 9, 1)], 0., 0.).flags(2)]),
    (12392, BACKPACK, 2, &[p(60, 64, 100, &[(8, 9, 1), (9, 9, 1), (10, 9, 1), (11, 9, 1)], 0., 0.).flags(2)]),
    (12392, BACKPACK, 4, &[p(60, 64, 0, &[(15, 9, 1)], 0., 0.).flags(2)]),
    (12392, BACKPACK, 8, &[p(60, 64, 0, &[(12, 9, 1)], 0., 0.).flags(2)]),
    (12392, BACKPACK, 16, &[p(60, 64, 0, &[(13, 9, 1)], 0., 0.).flags(2)]),
    (12392, IN_FRONT, 1, &[p(60, 64, 200, &[(0, 8, 1), (1, 8, 1), (2, 8, 1), (3, 8, 1), (4, 8, 1), (5, 8, 1), (6, 8, 1), (7, 8, 1)], 0., 0.).flags(2)]),
    (12392, IN_FRONT, 2, &[p(60, 64, 100, &[(8, 8, 1), (9, 8, 1), (10, 8, 1), (11, 8, 1)], 0., 0.).flags(2)]),
    (12392, IN_FRONT, 4, &[p(60, 64, 0, &[(15, 8, 1)], 0., 0.).flags(2)]),
    (12392, IN_FRONT, 8, &[p(60, 64, 0, &[(12, 8, 1)], 0., 0.).flags(2)]),
    (12392, IN_FRONT, 16, &[p(60, 64, 0, &[(13, 8, 1)], 0., 0.).flags(2)]),
    (12394, FACE, 27, &[p(47, 32, 0, &[(2, 22, 1)], 0., 0.).flags(2)]),
    (12394, FACE, 4, &[p(47, 32, 0, &[(3, 22, 1)], 0., 0.).flags(2)]),
    (12406, BACKPACK, 7, &[p(59, 64, 100, &[(2, 5, 1), (3, 5, 1), (4, 5, 1), (5, 5, 1), (6, 5, 1), (7, 5, 1), (8, 5, 1), (9, 5, 1)], -32., 0.).flags(22)]),
    (12406, BACKPACK, 24, &[p(59, 64, 0, &[(14, 5, 1), (13, 5, 1), (12, 5, 1), (11, 5, 1)], -32., 0.).flags(22)]),
    (12414, BACKPACK, 7, &[p(59, 64, 200, &[(6, 7, 1), (7, 7, 1), (8, 7, 1), (9, 7, 1)], -32., 0.).flags(16)]),
    (12414, BACKPACK, 216, &[p(59, 64, 0, &[(13, 7, 1), (12, 7, 1), (11, 7, 1), (10, 7, 1)], -32., 0.).flags(16)]),
    (12432, BACKPACK, 4, &[p(59, 64, 0, &[(15, 4, 1)], 0., 8.).flags(64)]),
    (12432, IN_FRONT, 31, &[p(62, 32, 0, &[(0, 2, 1)], -30., 16.).flags(2), p(62, 32, 0, &[(1, 2, 1)], 0., -34.).flags(2), p(62, 32, 0, &[(2, 2, 1)], 30., 16.).flags(2)]),
    (12434, BACKPACK, 4, &[p(59, 64, 0, &[(15, 3, 1)], 0., 8.).flags(64)]),
    (12434, IN_FRONT, 31, &[p(62, 32, 0, &[(0, 0, 1)], 30., 16.).flags(2), p(62, 32, 0, &[(1, 0, 1)], -30., 16.).flags(2), p(62, 32, 0, &[(2, 0, 1)], 30., -34.).flags(2), p(62, 32, 0, &[(3, 0, 1)], -30., -34.).flags(2)]),
    (12564, CHEST_BACK, 27, &[p(47, 32, 0, &[(0, 23, 1)], 0., 0.).flags(2)]),
    (12564, CHEST_BACK, 4, &[p(47, 32, 100, &[(0, 23, 1), (1, 23, 1), (2, 23, 1), (3, 23, 1)], 0., 0.).flags(2)]),
    (12564, CHEST, 27, &[p(47, 32, 0, &[(0, 23, 1)], 0., 0.).flags(2)]),
    (12564, CHEST, 4, &[p(47, 32, 100, &[(0, 23, 1), (1, 23, 1), (2, 23, 1), (3, 23, 1)], 0., 0.).flags(2)]),
    (12630, CHEST_BACK, 1, &[p(62, 32, 200, &[(10, 0, 1), (11, 0, 1), (12, 0, 1), (13, 0, 1), (14, 0, 1), (15, 0, 1), (16, 0, 1), (17, 0, 1)], -19., 16.).flags(6), p(47, 32, 0, &[(4, 22, 1)], 0., 0.).flags(2)]),
    (12630, CHEST_BACK, 34, &[p(62, 32, 200, &[(10, 0, 1), (11, 0, 1), (12, 0, 1), (13, 0, 1), (14, 0, 1), (15, 0, 1), (16, 0, 1), (17, 0, 1)], -19., 0.).flags(38).moves(&[(5, 90)]), p(47, 32, 0, &[(4, 22, 1)], 0., 0.).flags(2)]),
    (12630, CHEST_BACK, 4, &[p(62, 32, 200, &[(10, 0, 1), (11, 0, 1), (12, 0, 1), (13, 0, 1), (14, 0, 1), (15, 0, 1), (16, 0, 1), (17, 0, 1)], -19., 0.).flags(38).moves(&[(5, 91)]), p(47, 32, 0, &[(4, 22, 1)], 0., 0.).flags(2)]),
    (12630, CHEST_BACK, 216, &[p(62, 32, 200, &[(10, 0, 1), (11, 0, 1), (12, 0, 1), (13, 0, 1), (14, 0, 1), (15, 0, 1), (16, 0, 1), (17, 0, 1)], -19., 0.).turned(15., 0., 0.).flags(38), p(47, 32, 0, &[(4, 22, 1)], 0., 0.).flags(2)]),
    (12630, CHEST, 1, &[p(62, 32, 200, &[(10, 0, 1), (11, 0, 1), (12, 0, 1), (13, 0, 1), (14, 0, 1), (15, 0, 1), (16, 0, 1), (17, 0, 1)], -19., 16.).flags(6), p(47, 32, 0, &[(4, 22, 1)], 0., 0.).flags(2)]),
    (12630, CHEST, 34, &[p(62, 32, 200, &[(10, 0, 1), (11, 0, 1), (12, 0, 1), (13, 0, 1), (14, 0, 1), (15, 0, 1), (16, 0, 1), (17, 0, 1)], -19., 0.).flags(38).moves(&[(5, 90)]), p(47, 32, 0, &[(4, 22, 1)], 0., 0.).flags(2)]),
    (12630, CHEST, 4, &[p(62, 32, 200, &[(10, 0, 1), (11, 0, 1), (12, 0, 1), (13, 0, 1), (14, 0, 1), (15, 0, 1), (16, 0, 1), (17, 0, 1)], -19., 0.).flags(38).moves(&[(5, 91)]), p(47, 32, 0, &[(4, 22, 1)], 0., 0.).flags(2)]),
    (12630, CHEST, 216, &[p(62, 32, 200, &[(10, 0, 1), (11, 0, 1), (12, 0, 1), (13, 0, 1), (14, 0, 1), (15, 0, 1), (16, 0, 1), (17, 0, 1)], -19., 0.).turned(15., 0., 0.).flags(38), p(47, 32, 0, &[(4, 22, 1)], 0., 0.).flags(2)]),
    (12632, HAT, 31, &[p(47, 32, 100, &[(22, 25, 1), (23, 25, 1), (24, 25, 1), (25, 25, 1), (26, 25, 1), (27, 25, 1), (28, 25, 1), (29, 25, 1), (30, 25, 1), (31, 25, 1)], 0., -16.).flags(2)]),
    (12636, BEHIND, 1, &[p(56, 32, 0, &[(6, 6, 1)], -16., 8.), p(56, 32, 0, &[(6, 4, 1)], -16., 8.).alpha(0).moves(&[(4, 69)])]),
    (12636, BEHIND, 34, &[p(56, 32, 100, &[(7, 4, 1), (8, 4, 1), (9, 4, 1), (10, 4, 1)], -16., 4.)]),
    (12636, BEHIND, 28, &[p(56, 32, 0, &[(6, 6, 1)], -16., 8.)]),
    (12636, SHOES, 31, &[p(56, 32, 0, &[(7, 7, 1)], -1., 0.).flags(6)]),
    (12636, PANTS, 1, &[p(56, 32, 0, &[(6, 7, 1)], 15., 8.), p(56, 32, 0, &[(6, 5, 1)], 15., 8.).alpha(0).moves(&[(4, 69)]), p(56, 32, 0, &[(7, 6, 1)], 0., 0.)]),
    (12636, PANTS, 34, &[p(56, 32, 100, &[(7, 5, 1), (8, 5, 1), (9, 5, 1), (10, 5, 1)], 15., 4.), p(56, 32, 0, &[(7, 6, 1)], 0., 0.)]),
    (12636, PANTS, 28, &[p(56, 32, 0, &[(6, 7, 1)], 15., 8.), p(56, 32, 0, &[(7, 6, 1)], 0., 0.)]),
    (12638, BACKPACK, 31, &[p(61, 64, 100, &[(7, 2, 1), (8, 2, 1), (9, 2, 1), (10, 2, 1), (11, 2, 1), (12, 2, 1), (13, 2, 1), (14, 2, 1)], -32., 16.).flags(22)]),
    (12638, IN_FRONT, 216, &[p(62, 32, 100, &[(10, 3, 1), (11, 3, 1), (12, 3, 1), (13, 3, 1), (14, 3, 1), (15, 3, 1), (16, 3, 1), (17, 3, 1)], 0., 0.)]),
    (12642, AURA, 1, &[p(61, 64, 0, &[(0, 3, 1)], 0., -4.).flags(192), p(61, 64, 0, &[(0, 2, 1)], 0., -4.).flags(192), p(61, 64, 0, &[(0, 1, 1)], 0., -4.).flags(192)]),
    (12642, AURA, 2, &[p(61, 64, 0, &[(0, 3, 1)], -5., -4.).flags(192), p(61, 64, 0, &[(0, 2, 1)], -2.5, -4.).flags(192), p(61, 64, 0, &[(0, 1, 1)], 0., -36.).flags(224).moves(&[(5, 145)])]),
    (12642, AURA, 4, &[p(61, 64, 0, &[(0, 3, 1)], 0., -36.).scale(0., 0.).flags(224).moves(&[(2, 146), (3, 146)]), p(61, 64, 0, &[(0, 2, 1)], 0., -36.).scale(0., 0.).flags(224).moves(&[(2, 147), (3, 147)]), p(61, 64, 0, &[(0, 1, 1)], 0., -36.).scale(0., 0.).flags(224).moves(&[(2, 148), (3, 148)])]),
    (12642, AURA, 8, &[p(61, 64, 0, &[(0, 3, 1)], 0., 1.).flags(192), p(61, 64, 0, &[(0, 2, 1)], 0., -1.5).flags(192), p(61, 64, 0, &[(0, 1, 1)], 0., -4.).flags(192)]),
    (12642, AURA, 16, &[p(61, 64, 0, &[(0, 3, 1)], 0., -9.).flags(192), p(61, 64, 0, &[(0, 2, 1)], 0., -6.5).flags(192), p(61, 64, 0, &[(0, 1, 1)], 0., -4.).flags(192)]),
    (12644, AURA, 1, &[p(61, 64, 100, &[(6, 3, 1), (5, 3, 1), (4, 3, 1), (3, 3, 1), (2, 3, 1), (1, 3, 1)], 0., -4.).flags(192), p(61, 64, 100, &[(6, 2, 1), (5, 2, 1), (4, 2, 1), (3, 2, 1), (2, 2, 1), (1, 2, 1)], 0., -4.).flags(192), p(61, 64, 100, &[(6, 1, 1), (5, 1, 1), (4, 1, 1), (3, 1, 1), (2, 1, 1), (1, 1, 1)], 0., -4.).flags(192)]),
    (12644, AURA, 2, &[p(61, 64, 100, &[(6, 3, 1), (5, 3, 1), (4, 3, 1), (3, 3, 1), (2, 3, 1), (1, 3, 1)], -5., -4.).flags(192), p(61, 64, 100, &[(6, 2, 1), (5, 2, 1), (4, 2, 1), (3, 2, 1), (2, 2, 1), (1, 2, 1)], -2.5, -4.).flags(192), p(61, 64, 100, &[(6, 1, 1), (5, 1, 1), (4, 1, 1), (3, 1, 1), (2, 1, 1), (1, 1, 1)], 0., -36.).flags(224).moves(&[(5, 145)])]),
    (12644, AURA, 4, &[p(61, 64, 0, &[(6, 3, 1)], 0., -36.).scale(0., 0.).flags(224).moves(&[(2, 146), (3, 146)]), p(61, 64, 0, &[(6, 2, 1)], 0., -36.).scale(0., 0.).flags(224).moves(&[(2, 147), (3, 147)]), p(61, 64, 0, &[(6, 1, 1)], 0., -36.).scale(0., 0.).flags(224).moves(&[(2, 148), (3, 148)])]),
    (12644, AURA, 8, &[p(61, 64, 0, &[(6, 3, 1)], 0., 1.).flags(192), p(61, 64, 0, &[(6, 2, 1)], 0., -1.5).flags(192), p(61, 64, 0, &[(6, 1, 1)], 0., -4.).flags(192)]),
    (12644, AURA, 16, &[p(61, 64, 0, &[(6, 3, 1)], 0., -9.).flags(192), p(61, 64, 0, &[(6, 2, 1)], 0., -6.5).flags(192), p(61, 64, 0, &[(6, 1, 1)], 0., -4.).flags(192)]),
    (12834, BEHIND, 5, &[p(61, 64, 200, &[(0, 8, 1), (1, 8, 1), (2, 8, 1), (3, 8, 1)], 0., 0.).flags(2)]),
    (12834, BEHIND, 34, &[p(61, 64, 200, &[(0, 9, 1), (1, 9, 1), (2, 9, 1), (3, 9, 1), (4, 9, 1), (5, 9, 1), (6, 9, 1), (7, 9, 1)], 0., 0.).flags(2)]),
    (12834, BEHIND, 72, &[p(61, 64, 200, &[(4, 8, 1), (5, 8, 1)], 0., 0.).flags(2)]),
    (12834, BEHIND, 144, &[p(61, 64, 200, &[(6, 8, 1), (7, 8, 1)], 0., 0.).flags(2)]),
    (12834, SHIRT, 5, &[p(47, 32, 200, &[(25, 26, 1), (26, 26, 1), (27, 26, 1), (28, 26, 1)], 0., 0.).flags(2)]),
    (12834, SHIRT, 106, &[p(47, 32, 0, &[(29, 26, 1)], 0., 0.).flags(2)]),
    (12834, SHIRT, 144, &[p(47, 32, 0, &[(30, 26, 1)], 0., 0.).flags(2)]),
    (12836, BEHIND, 5, &[p(61, 64, 200, &[(8, 8, 1), (9, 8, 1), (10, 8, 1), (11, 8, 1)], 0., 0.).flags(2)]),
    (12836, BEHIND, 34, &[p(61, 64, 200, &[(8, 9, 1), (9, 9, 1), (10, 9, 1), (11, 9, 1), (12, 9, 1), (13, 9, 1), (14, 9, 1), (15, 9, 1)], 0., 0.).flags(2)]),
    (12836, BEHIND, 72, &[p(61, 64, 200, &[(12, 8, 1), (13, 8, 1)], 0., 0.).flags(2)]),
    (12836, BEHIND, 144, &[p(61, 64, 200, &[(14, 8, 1), (15, 8, 1)], 0., 0.).flags(2)]),
    (12836, SHIRT, 5, &[p(47, 32, 200, &[(25, 27, 1), (26, 27, 1), (27, 27, 1), (28, 27, 1)], 0., 0.).flags(2)]),
    (12836, SHIRT, 106, &[p(47, 32, 0, &[(29, 27, 1)], 0., 0.).flags(2)]),
    (12836, SHIRT, 144, &[p(47, 32, 0, &[(30, 27, 1)], 0., 0.).flags(2)]),
    (12842, BACKPACK, 19, &[p(63, 64, 200, &[(8, 0, 1), (9, 0, 1), (10, 0, 1), (11, 0, 1), (12, 0, 1), (13, 0, 1), (14, 0, 1), (15, 0, 1)], 0., 16.).flags(2), p(63, 64, 200, &[(0, 0, 1), (1, 0, 1), (2, 0, 1), (3, 0, 1), (4, 0, 1), (5, 0, 1), (6, 0, 1), (7, 0, 1)], -32., 0.).flags(16)]),
    (12842, BACKPACK, 4, &[p(63, 64, 100, &[(8, 1, 1), (9, 1, 1), (10, 1, 1), (11, 1, 1), (12, 1, 1), (13, 1, 1), (14, 1, 1), (15, 1, 1), (14, 1, 1), (13, 1, 1), (12, 1, 1), (11, 1, 1), (10, 1, 1), (9, 1, 1), (8, 1, 1)], 0., 16.).flags(2), p(63, 64, 100, &[(0, 1, 1), (1, 1, 1), (2, 1, 1), (3, 1, 1), (4, 1, 1), (5, 1, 1), (6, 1, 1), (7, 1, 1), (6, 1, 1), (5, 1, 1), (4, 1, 1), (3, 1, 1), (2, 1, 1), (1, 1, 1), (0, 1, 1)], -32., 0.).flags(16)]),
    (12842, BACKPACK, 8, &[p(63, 64, 0, &[(4, 2, 1)], 0., 16.).flags(2), p(63, 64, 100, &[(3, 2, 1), (2, 2, 1), (1, 2, 1), (0, 2, 1)], -32., 0.).flags(16)]),
    (12848, BACKPACK, 5, &[p(47, 32, 0, &[(0, 26, 1)], 0., 0.).flags(2), p(61, 64, 200, &[(0, 12, 1), (1, 12, 1), (2, 12, 1), (3, 12, 1)], 0., 16.).flags(2)]),
    (12848, BACKPACK, 34, &[p(47, 32, 0, &[(0, 26, 1)], 0., 0.).flags(2), p(61, 64, 100, &[(0, 13, 1), (1, 13, 1), (2, 13, 1), (3, 13, 1), (4, 13, 1), (5, 13, 1), (6, 13, 1), (7, 13, 1)], 0., 16.).flags(2)]),
    (12848, BACKPACK, 72, &[p(47, 32, 0, &[(0, 26, 1)], 0., 0.).flags(2), p(61, 64, 100, &[(4, 12, 1), (5, 12, 1)], 0., 16.).flags(2)]),
    (12848, BACKPACK, 144, &[p(47, 32, 0, &[(0, 26, 1)], 0., 0.).flags(2), p(61, 64, 100, &[(6, 12, 1), (7, 12, 1)], 0., 16.).flags(2)]),
    (12856, BACKPACK, 7, &[p(61, 64, 400, &[(10, 3, 1), (7, 3, 1), (8, 3, 1), (9, 3, 1)], -32., 10.).flags(16)]),
    (12856, BACKPACK, 216, &[p(61, 64, 0, &[(13, 3, 1), (12, 3, 1), (11, 3, 1), (10, 3, 1)], -32., 10.).flags(16)]),
    (12858, CHEST_BACK, 31, &[p(47, 32, 0, &[(9, 25, 1)], 0., 0.).flags(2), p(47, 32, 0, &[(10, 25, 1)], 0., 0.).alpha(0).flags(2).moves(&[(4, 83)])]),
    (12858, CHEST, 31, &[p(47, 32, 0, &[(9, 25, 1)], 0., 0.).flags(2), p(47, 32, 0, &[(10, 25, 1)], 0., 0.).alpha(0).flags(2).moves(&[(4, 83)])]),
    (12864, BACKPACK, 5, &[p(61, 64, 200, &[(0, 15, 1), (1, 15, 1), (2, 15, 1), (3, 15, 1), (4, 15, 1), (5, 15, 1), (6, 15, 1)], 0., 16.).flags(2)]),
    (12864, BACKPACK, 34, &[p(61, 64, 0, &[(7, 15, 1)], 0., 16.).flags(2)]),
    (12864, BACKPACK, 72, &[p(61, 64, 0, &[(8, 15, 1)], 0., 16.).flags(2)]),
    (12864, BACKPACK, 144, &[p(61, 64, 0, &[(9, 15, 1)], 0., 16.).flags(2)]),
    (12878, IN_FRONT, 5, &[p(55, 32, 0, &[(22, 27, 1)], -8., 0.).flags(130), p(55, 32, 0, &[(23, 27, 1)], 8., 0.).flags(130)]),
    (12878, IN_FRONT, 2, &[p(55, 32, 150, &[(24, 27, 1), (22, 27, 1), (23, 27, 1)], -8., 0.).flags(130), p(55, 32, 150, &[(24, 27, 1), (22, 27, 1), (23, 27, 1)], 8., 0.).flags(130)]),
    (12882, HAT, 27, &[p(47, 32, 0, &[(10, 27, 1)], 0., -16.).flags(2)]),
    (12882, HAT, 4, &[p(47, 32, 0, &[(11, 27, 1)], 0., -16.).flags(2)]),
    (12884, HAT, 31, &[p(47, 32, 100, &[(5, 27, 1), (6, 27, 1), (7, 27, 1), (8, 27, 1)], 0., -16.).flags(2)]),
    (12890, SHOES, 5, &[p(56, 32, 0, &[(25, 4, 1)], -16., 5.5).flags(6), p(56, 32, 0, &[(25, 5, 1)], 16., 5.5).flags(6)]),
    (12890, SHOES, 34, &[p(56, 32, 100, &[(25, 4, 1), (26, 4, 1)], -16., 5.5).flags(6), p(56, 32, 100, &[(25, 5, 1), (26, 5, 1)], 16., 5.5).flags(6)]),
    (12890, SHOES, 72, &[p(56, 32, 0, &[(27, 4, 1)], -16., 5.5).flags(6), p(56, 32, 0, &[(27, 5, 1)], 16., 5.5).flags(6)]),
    (12890, SHOES, 144, &[p(56, 32, 0, &[(28, 4, 1)], -16., 5.5).flags(6), p(56, 32, 0, &[(28, 5, 1)], 16., 5.5).flags(6)]),
    (12892, BACKPACK, 1, &[p(47, 32, 0, &[(17, 29, 1)], 0., 0.).flags(2), p(61, 64, 25, &[(11, 12, 6), (12, 12, 8), (13, 12, 8), (14, 12, 8), (15, 12, 8), (8, 12, 8), (9, 12, 8), (10, 12, 8), (11, 12, 8), (12, 12, 8), (13, 12, 8), (14, 12, 8), (15, 12, 8), (8, 12, 8), (9, 12, 8), (10, 12, 8), (11, 12, 8), (12, 12, 8), (13, 12, 1), (12, 12, 8), (13, 12, 8), (14, 12, 8), (15, 12, 8), (8, 12, 8), (9, 12, 8), (10, 12, 8), (11, 12, 8), (12, 12, 8), (13, 12, 8), (14, 12, 8), (15, 12, 8), (8, 12, 8), (9, 12, 8), (10, 12, 8), (11, 12, 8), (12, 12, 8), (13, 12, 8), (14, 12, 8), (15, 12, 8), (8, 12, 8), (9, 12, 8), (10, 12, 8), (11, 12, 2)], 0., 0.).flags(2)]),
    (12892, BACKPACK, 34, &[p(47, 32, 0, &[(17, 29, 1)], 0., 0.).flags(2), p(61, 64, 25, &[(11, 13, 3), (12, 13, 8), (13, 13, 8), (14, 13, 8), (15, 13, 8), (8, 13, 8), (9, 13, 8), (10, 13, 8), (11, 13, 8), (12, 13, 8), (13, 13, 8), (14, 13, 8), (15, 13, 8), (8, 13, 8), (9, 13, 8), (10, 13, 8), (11, 13, 8), (12, 13, 8), (13, 13, 1), (13, 12, 1), (12, 13, 8), (13, 13, 8), (14, 13, 8), (15, 13, 8), (8, 13, 8), (9, 13, 8), (10, 13, 8), (11, 13, 8), (12, 13, 8), (13, 13, 8), (14, 13, 8), (15, 13, 8), (8, 13, 8), (9, 13, 8), (10, 13, 8), (11, 13, 8), (12, 13, 8), (13, 13, 8), (14, 13, 8), (15, 13, 8), (8, 13, 8), (9, 13, 8), (10, 13, 8), (11, 13, 5)], 0., 0.).flags(2)]),
    (12892, BACKPACK, 4, &[p(47, 32, 0, &[(17, 29, 1)], 0., 0.).flags(2), p(61, 64, 25, &[(13, 13, 1), (12, 12, 8), (13, 12, 8), (14, 12, 8), (15, 12, 8), (8, 12, 8), (9, 12, 8), (10, 12, 8), (11, 12, 8), (12, 12, 8), (13, 12, 7)], 0., 0.).flags(2)]),
    (12892, BACKPACK, 72, &[p(47, 32, 0, &[(17, 29, 1)], 0., 0.).flags(2), p(61, 64, 0, &[(11, 7, 1)], 0., 0.).flags(2)]),
    (12892, BACKPACK, 144, &[p(47, 32, 0, &[(17, 29, 1)], 0., 0.).flags(2), p(61, 64, 25, &[(11, 7, 1), (12, 7, 8), (13, 7, 8), (12, 7, 8), (13, 7, 8), (12, 7, 8), (13, 7, 8), (12, 7, 8), (13, 7, 8), (12, 7, 8), (13, 7, 7)], 0., 0.).flags(2)]),
    (12994, HAT, 31, &[p(47, 32, 500, &[(13, 28, 1), (14, 28, 1), (15, 28, 1)], 0., -16.).flags(2), p(62, 32, 500, &[(26, 9, 1), (27, 9, 1)], 0., -36.).flags(2)]),
    (12996, BACKPACK, 3, &[p(63, 64, 100, &[(5, 2, 1), (6, 2, 1), (7, 2, 1), (8, 2, 1), (9, 2, 18), (5, 2, 1), (6, 2, 1), (7, 2, 1), (8, 2, 1), (9, 2, 8)], -32., 0.).flags(16)]),
    (12996, BACKPACK, 4, &[p(63, 64, 100, &[(9, 2, 12), (5, 2, 1), (6, 2, 1), (7, 2, 1), (8, 2, 1)], -32., 0.).flags(16)]),
    (12996, BACKPACK, 216, &[p(63, 64, 0, &[(13, 2, 1), (12, 2, 1), (11, 2, 1), (10, 2, 1)], -32., 16.).flags(16)]),
    (13002, BACKPACK, 7, &[p(63, 64, 0, &[(0, 7, 1)], 0., 16.)]),
    (13002, BACKPACK, 216, &[p(63, 64, 0, &[(6, 7, 1)], 0., 16.)]),
    (13002, FRONTPACK, 31, &[p(47, 32, 0, &[(16, 28, 1)], 0., 0.).flags(2)]),
    (13022, BEHIND, 5, &[p(63, 64, 100, &[(0, 8, 1), (1, 8, 1), (2, 8, 1), (3, 8, 1), (4, 8, 1), (5, 8, 1), (6, 8, 1), (7, 8, 1), (8, 8, 1), (9, 8, 1), (10, 8, 1), (11, 8, 1), (12, 8, 1), (13, 8, 1), (14, 8, 1)], 0., 0.).flags(2)]),
    (13022, BEHIND, 34, &[p(63, 64, 100, &[(0, 9, 1), (1, 9, 1), (2, 9, 1), (3, 9, 1), (4, 9, 1), (5, 9, 1), (6, 9, 1)], 0., 0.).flags(2)]),
    (13022, BEHIND, 72, &[p(63, 64, 100, &[(7, 9, 1), (8, 9, 1)], 0., 16.).flags(2)]),
    (13022, BEHIND, 144, &[p(63, 64, 100, &[(9, 9, 1), (10, 9, 1)], 0., 0.).flags(2)]),
    (13022, IN_FRONT, 5, &[p(62, 32, 100, &[(0, 30, 1), (1, 30, 1), (2, 30, 1), (3, 30, 1), (4, 30, 1), (5, 30, 1), (6, 30, 1), (7, 30, 1), (8, 30, 1), (9, 30, 1), (10, 30, 1), (11, 30, 1), (12, 30, 1), (13, 30, 1), (14, 30, 1)], -16., 0.).flags(6)]),
    (13022, IN_FRONT, 34, &[p(62, 32, 100, &[(15, 30, 1), (16, 30, 1), (17, 30, 1), (18, 30, 1), (19, 30, 1), (20, 30, 1), (21, 30, 1)], -32., -16.).flags(6)]),
    (13022, IN_FRONT, 72, &[p(62, 32, 100, &[(22, 30, 1), (23, 30, 1)], -16., 16.).flags(6)]),
    (13022, IN_FRONT, 144, &[p(62, 32, 100, &[(24, 30, 1), (25, 30, 1)], -16., -32.).flags(6)]),
    (13024, BEHIND, 5, &[p(63, 64, 100, &[(0, 10, 1), (1, 10, 1), (2, 10, 1), (3, 10, 1), (4, 10, 1), (5, 10, 1), (6, 10, 1), (7, 10, 1), (8, 10, 1), (9, 10, 1), (10, 10, 1), (11, 10, 1), (12, 10, 1), (13, 10, 1), (14, 10, 1)], 0., 0.).flags(2)]),
    (13024, BEHIND, 34, &[p(63, 64, 100, &[(0, 11, 1), (1, 11, 1), (2, 11, 1), (3, 11, 1), (4, 11, 1), (5, 11, 1), (6, 11, 1)], 0., 0.).flags(2)]),
    (13024, BEHIND, 72, &[p(63, 64, 100, &[(7, 11, 1), (8, 11, 1)], 0., 16.).flags(2)]),
    (13024, BEHIND, 144, &[p(63, 64, 100, &[(9, 11, 1), (10, 11, 1)], 0., 0.).flags(2)]),
    (13024, IN_FRONT, 5, &[p(62, 32, 100, &[(0, 31, 1), (1, 31, 1), (2, 31, 1), (3, 31, 1), (4, 31, 1), (5, 31, 1), (6, 31, 1), (7, 31, 1), (8, 31, 1), (9, 31, 1), (10, 31, 1), (11, 31, 1), (12, 31, 1), (13, 31, 1), (14, 31, 1)], -16., 0.).flags(6)]),
    (13024, IN_FRONT, 34, &[p(62, 32, 100, &[(15, 31, 1), (16, 31, 1), (17, 31, 1), (18, 31, 1), (19, 31, 1), (20, 31, 1), (21, 31, 1)], -32., -16.).flags(6)]),
    (13024, IN_FRONT, 72, &[p(62, 32, 100, &[(22, 31, 1), (23, 31, 1)], -16., 16.).flags(6)]),
    (13024, IN_FRONT, 144, &[p(62, 32, 100, &[(24, 31, 1), (25, 31, 1)], -16., -32.).flags(6)]),
    (13050, HAT, 27, &[p(47, 32, 0, &[(27, 23, 1)], 0., -16.).flags(2)]),
    (13050, HAT, 4, &[p(47, 32, 0, &[(28, 23, 1)], 0., -16.).flags(2)]),
    (13058, SHOES, 9, &[p(56, 32, 0, &[(12, 4, 1)], -16., 8.).flags(6), p(56, 32, 0, &[(12, 5, 1)], 16., 8.).flags(6)]),
    (13058, SHOES, 2, &[p(56, 32, 200, &[(13, 4, 1), (14, 4, 1)], -16., 8.).flags(6), p(56, 32, 200, &[(13, 5, 1), (14, 5, 1)], 16., 8.).flags(6)]),
    (13058, SHOES, 4, &[p(56, 32, 0, &[(15, 4, 1)], -16., 8.).flags(6), p(56, 32, 0, &[(15, 5, 1)], 16., 8.).flags(6)]),
    (13058, SHOES, 16, &[p(56, 32, 0, &[(14, 4, 1)], -16., 8.).flags(6), p(56, 32, 0, &[(14, 5, 1)], 16., 8.).flags(6)]),
    (13062, BACKPACK, 31, &[p(63, 64, 100, &[(7, 7, 1), (8, 7, 1), (9, 7, 1), (10, 7, 1), (11, 7, 1), (12, 7, 1), (13, 7, 1), (14, 7, 1), (15, 7, 1)], -32., 16.).flags(16)]),
    (13068, HAT, 27, &[p(63, 64, 100, &[(0, 12, 1), (1, 12, 1), (2, 12, 1), (3, 12, 1), (4, 12, 1), (5, 12, 1), (6, 12, 1), (7, 12, 1)], 0., 0.).flags(2)]),
    (13068, HAT, 4, &[p(63, 64, 50, &[(8, 12, 1), (9, 12, 1), (10, 12, 1), (11, 12, 1), (12, 12, 1), (13, 12, 1), (14, 12, 1), (15, 12, 1)], 0., 0.).flags(2)]),
    (13106, BACKPACK, 3, &[p(64, 64, 100, &[(0, 0, 1), (1, 0, 1), (2, 0, 1), (3, 0, 1), (4, 0, 1), (5, 0, 1), (6, 0, 1), (7, 0, 1)], -32., 16.).flags(16)]),
    (13106, BACKPACK, 4, &[p(64, 64, 30, &[(8, 1, 24), (0, 1, 2), (1, 1, 4), (2, 1, 3), (3, 1, 3), (4, 1, 4), (5, 1, 3), (6, 1, 3), (7, 1, 4), (0, 1, 3), (1, 1, 3), (2, 1, 4), (3, 1, 3), (8, 1, 3)], -32., 16.).flags(16)]),
    (13106, BACKPACK, 216, &[p(64, 64, 0, &[(15, 0, 1), (14, 0, 1), (13, 0, 1), (12, 0, 1)], -32., 16.).flags(16)]),
    (13108, BACKPACK, 3, &[p(64, 64, 100, &[(0, 2, 1), (1, 2, 1), (2, 2, 1), (3, 2, 1), (4, 2, 1), (5, 2, 1), (6, 2, 1), (7, 2, 1)], -32., 16.).flags(16)]),
    (13108, BACKPACK, 4, &[p(64, 64, 30, &[(8, 3, 24), (0, 3, 2), (1, 3, 4), (2, 3, 3), (3, 3, 3), (4, 3, 4), (5, 3, 3), (6, 3, 3), (7, 3, 4), (0, 3, 3), (1, 3, 3), (2, 3, 4), (3, 3, 3), (8, 3, 3)], -32., 16.).flags(16)]),
    (13108, BACKPACK, 216, &[p(64, 64, 0, &[(15, 2, 1), (14, 2, 1), (13, 2, 1), (12, 2, 1)], -32., 16.).flags(16)]),
    (13120, SHOES, 5, &[p(56, 32, 0, &[(16, 4, 1)], -16., 7.).flags(6), p(56, 32, 0, &[(16, 5, 1)], 16., 7.).flags(6)]),
    (13120, SHOES, 34, &[p(56, 32, 200, &[(17, 4, 1), (18, 4, 1)], -16., 5.5).flags(6), p(56, 32, 200, &[(17, 5, 1), (18, 5, 1)], 16., 5.5).flags(6)]),
    (13120, SHOES, 72, &[p(56, 32, 0, &[(17, 4, 1)], -16., 7.).flags(6), p(56, 32, 0, &[(17, 5, 1)], 16., 7.).flags(6)]),
    (13120, SHOES, 144, &[p(56, 32, 0, &[(18, 4, 1)], -16., 7.).flags(6), p(56, 32, 0, &[(18, 5, 1)], 16., 7.).flags(6)]),
    (13120, SHOES, 1024, &[p(56, 32, 200, &[(19, 4, 1), (20, 4, 1), (21, 4, 1), (22, 4, 1)], -16., 7.).flags(6), p(56, 32, 200, &[(19, 5, 1), (20, 5, 1), (21, 5, 1), (22, 5, 1)], 16., 7.).flags(6)]),
    (13140, BACKPACK, 5, &[p(47, 32, 0, &[(28, 28, 1)], 0., 0.).flags(2), p(63, 64, 150, &[(0, 15, 1), (1, 15, 1), (2, 15, 1), (3, 15, 1), (4, 15, 1), (5, 15, 1), (6, 15, 1), (7, 15, 1)], 0., 16.).flags(2)]),
    (13140, BACKPACK, 34, &[p(47, 32, 0, &[(28, 28, 1)], 0., 0.).flags(2), p(63, 64, 100, &[(8, 15, 1), (9, 15, 1), (10, 15, 1), (11, 15, 1), (12, 15, 1), (13, 15, 1), (14, 15, 1), (15, 15, 1)], 0., 16.).flags(2)]),
    (13140, BACKPACK, 72, &[p(47, 32, 0, &[(28, 28, 1)], 0., 0.).flags(2), p(63, 64, 100, &[(0, 14, 1), (1, 14, 1)], 0., 16.).flags(2)]),
    (13140, BACKPACK, 144, &[p(47, 32, 0, &[(28, 28, 1)], 0., 0.).flags(2), p(63, 64, 100, &[(2, 14, 1), (3, 14, 1), (4, 14, 1), (5, 14, 1)], 0., 16.).flags(2)]),
    (13162, BEHIND, 29, &[p(56, 32, 0, &[(8, 6, 1)], -16., 9.).flags(6)]),
    (13162, BEHIND, 2, &[p(56, 32, 100, &[(19, 6, 1), (20, 6, 1), (21, 6, 1), (22, 6, 1)], -16., 7.).flags(6), p(56, 32, 100, &[(9, 6, 1), (10, 6, 1), (11, 6, 1), (12, 6, 1)], -16., 7.).alpha(0).flags(6).moves(&[(4, 92)])]),
    (13162, SHOES, 31, &[p(56, 32, 0, &[(18, 7, 1)], -1., 0.).flags(6)]),
    (13162, PANTS, 29, &[p(56, 32, 0, &[(8, 7, 1)], 15., 9.).flags(6), p(56, 32, 0, &[(18, 6, 1)], -1., 0.).flags(6)]),
    (13162, PANTS, 2, &[p(56, 32, 100, &[(19, 7, 1), (20, 7, 1), (21, 7, 1), (22, 7, 1)], 15., 7.).flags(6), p(56, 32, 100, &[(9, 7, 1), (10, 7, 1), (11, 7, 1), (12, 7, 1)], 15., 7.).alpha(0).flags(6).moves(&[(4, 92)]), p(56, 32, 0, &[(18, 6, 1)], -1., 0.).flags(6)]),
    (13220, IN_FRONT, 31, &[p(47, 32, 0, &[(4, 30, 1)], 0., 0.).flags(2)]),
    (13228, BACKPACK, 7, &[p(64, 64, 100, &[(2, 4, 1), (3, 4, 1), (4, 4, 1), (5, 4, 1), (6, 4, 1), (7, 4, 1), (8, 4, 1), (9, 4, 1), (10, 4, 1), (11, 4, 1), (12, 4, 1), (13, 4, 1)], -32., 0.).flags(16)]),
    (13228, BACKPACK, 216, &[p(64, 64, 0, &[(5, 5, 1), (4, 5, 1), (3, 5, 1), (2, 5, 1)], -32., 0.).flags(16)]),
    (13258, SHOES, 5, &[p(56, 32, 0, &[(12, 8, 1)], -16., 12.).flags(6), p(56, 32, 0, &[(12, 9, 1)], 16., 12.).flags(6)]),
    (13258, SHOES, 250, &[p(56, 32, 100, &[(13, 8, 1), (14, 8, 1)], -16., 12.).flags(6), p(56, 32, 100, &[(13, 9, 1), (14, 9, 1)], 16., 12.).flags(6)]),
    (13260, SHOES, 5, &[p(56, 32, 0, &[(15, 8, 1)], -16., 12.).flags(6), p(56, 32, 0, &[(15, 9, 1)], 16., 12.).flags(6)]),
    (13260, SHOES, 250, &[p(56, 32, 100, &[(16, 8, 1), (17, 8, 1)], -16., 12.).flags(6), p(56, 32, 100, &[(16, 9, 1), (17, 9, 1)], 16., 12.).flags(6)]),
    (13264, SHOES, 5, &[p(56, 32, 200, &[(0, 8, 1), (1, 8, 1), (2, 8, 1), (3, 8, 1), (4, 8, 1), (5, 8, 1), (6, 8, 1), (7, 8, 1)], -18.2, 4.5).flags(6), p(56, 32, 200, &[(0, 9, 1), (1, 9, 1), (2, 9, 1), (3, 9, 1), (4, 9, 1), (5, 9, 1), (6, 9, 1), (7, 9, 1)], 13.5, 4.5).flags(6)]),
    (13264, SHOES, 34, &[p(56, 32, 200, &[(8, 8, 1), (9, 8, 1)], -18.2, 4.5).flags(6), p(56, 32, 200, &[(8, 9, 1), (9, 9, 1)], 13.5, 4.5).flags(6)]),
    (13264, SHOES, 72, &[p(56, 32, 0, &[(10, 8, 1)], -18.2, 4.5).flags(6), p(56, 32, 0, &[(10, 9, 1)], 13.5, 4.5).flags(6)]),
    (13264, SHOES, 144, &[p(56, 32, 0, &[(11, 8, 1)], -18.2, 4.5).flags(6), p(56, 32, 0, &[(11, 9, 1)], 13.5, 4.5).flags(6)]),
    (13266, BACKPACK, 7, &[p(64, 64, 200, &[(0, 7, 1), (1, 7, 1), (2, 7, 1), (3, 7, 1), (4, 7, 1), (5, 7, 1), (6, 7, 1), (7, 7, 1)], -32., 0.).flags(16)]),
    (13266, BACKPACK, 216, &[p(64, 64, 0, &[(11, 7, 1), (10, 7, 1), (9, 7, 1), (8, 7, 1)], -32., 0.).flags(16)]),
    (13268, IN_FRONT, 25, &[p(62, 32, 200, &[(10, 17, 1), (11, 17, 1), (12, 17, 1), (13, 17, 1), (14, 17, 1), (15, 17, 1), (16, 17, 1), (17, 17, 1)], 0., -44.8).scale(0.8, 0.8).flags(34), p(62, 32, 200, &[(10, 17, 1), (11, 17, 1), (12, 17, 1), (13, 17, 1), (14, 17, 1), (15, 17, 1), (16, 17, 1), (17, 17, 1)], -32., -12.8).scale(0.8, 0.8).flags(34), p(62, 32, 200, &[(10, 17, 1), (11, 17, 1), (12, 17, 1), (13, 17, 1), (14, 17, 1), (15, 17, 1), (16, 17, 1), (17, 17, 1)], 32., -12.8).scale(0.8, 0.8).flags(34)]),
    (13268, IN_FRONT, 2, &[p(62, 32, 200, &[(10, 17, 1), (11, 17, 1), (12, 17, 1), (13, 17, 1), (14, 17, 1), (15, 17, 1), (16, 17, 1), (17, 17, 1)], 0., -44.8).scale(0.8, 0.8).turned(15., 0., 0.).flags(34).moves(&[(0, 149)]), p(62, 32, 200, &[(10, 17, 1), (11, 17, 1), (12, 17, 1), (13, 17, 1), (14, 17, 1), (15, 17, 1), (16, 17, 1), (17, 17, 1)], 0., -12.8).scale(0.8, 0.8).turned(15., 0., 0.).flags(34).moves(&[(0, 150)]), p(62, 32, 200, &[(10, 17, 1), (11, 17, 1), (12, 17, 1), (13, 17, 1), (14, 17, 1), (15, 17, 1), (16, 17, 1), (17, 17, 1)], 0., -12.8).scale(0.8, 0.8).turned(15., 0., 0.).flags(34).moves(&[(0, 151)])]),
    (13268, IN_FRONT, 4, &[p(62, 32, 100, &[(10, 17, 1), (11, 17, 1), (12, 17, 1), (13, 17, 1), (14, 17, 1), (15, 17, 1), (16, 17, 1), (17, 17, 1)], -6., -44.8).scale(0.8, 0.8).flags(34).moves(&[(5, 152)]), p(62, 32, 100, &[(10, 17, 1), (11, 17, 1), (12, 17, 1), (13, 17, 1), (14, 17, 1), (15, 17, 1), (16, 17, 1), (17, 17, 1)], -38., -12.8).scale(0.8, 0.8).flags(34).moves(&[(5, 153)]), p(62, 32, 100, &[(10, 17, 1), (11, 17, 1), (12, 17, 1), (13, 17, 1), (14, 17, 1), (15, 17, 1), (16, 17, 1), (17, 17, 1)], 26., -12.8).scale(0.8, 0.8).flags(34).moves(&[(5, 154)])]),
    (13320, BEHIND, 25, &[p(64, 64, 100, &[(0, 9, 1), (1, 9, 1), (2, 9, 1), (3, 9, 1), (4, 9, 1), (5, 9, 1), (6, 9, 1), (7, 9, 1)], 0., 17.).flags(2)]),
    (13320, BEHIND, 2, &[p(64, 64, 100, &[(8, 9, 1), (9, 9, 1), (10, 9, 1), (11, 9, 1), (12, 9, 1), (13, 9, 1), (14, 9, 1), (15, 9, 1)], 0., 17.).flags(2)]),
    (13320, BEHIND, 4, &[p(64, 64, 100, &[(0, 11, 1), (1, 11, 1), (2, 11, 1), (3, 11, 1), (4, 11, 1), (5, 11, 1), (6, 11, 1), (7, 11, 1)], 0., 17.).flags(2)]),
    (13320, HAIR, 25, &[p(64, 64, 100, &[(0, 8, 1), (1, 8, 1), (2, 8, 1), (3, 8, 1), (4, 8, 1), (5, 8, 1), (6, 8, 1), (7, 8, 1)], 0., 16.).flags(2)]),
    (13320, HAIR, 2, &[p(64, 64, 100, &[(8, 8, 1), (9, 8, 1), (10, 8, 1), (11, 8, 1), (12, 8, 1), (13, 8, 1), (14, 8, 1), (15, 8, 1)], 0., 16.).flags(2)]),
    (13320, HAIR, 4, &[p(64, 64, 100, &[(0, 10, 1), (1, 10, 1), (2, 10, 1), (3, 10, 1), (4, 10, 1), (5, 10, 1), (6, 10, 1), (7, 10, 1)], 0., 16.).flags(2)]),
    (13322, SHOES, 1, &[p(56, 32, 0, &[(19, 8, 1)], -16., 4.).flags(6), p(56, 32, 0, &[(18, 8, 1)], -16., 4.).alpha(0).flags(6).moves(&[(4, 93)]), p(56, 32, 0, &[(19, 9, 1)], 16., 4.).flags(6), p(56, 32, 0, &[(18, 9, 1)], 16., 4.).alpha(0).flags(6).moves(&[(4, 93)])]),
    (13322, SHOES, 2, &[p(56, 32, 100, &[(20, 8, 1), (21, 8, 1)], -16., 4.).flags(6), p(56, 32, 100, &[(20, 9, 1), (21, 9, 1)], 16., 4.).flags(6)]),
    (13322, SHOES, 4, &[p(56, 32, 0, &[(28, 8, 1)], -16., 4.).flags(6), p(56, 32, 0, &[(28, 9, 1)], 16., 4.).flags(6)]),
    (13322, SHOES, 8, &[p(56, 32, 0, &[(25, 8, 1)], -16., 4.).flags(6), p(56, 32, 0, &[(25, 9, 1)], 16., 4.).flags(6)]),
    (13322, SHOES, 16, &[p(56, 32, 100, &[(26, 8, 1), (27, 8, 1)], -16., 4.).flags(6), p(56, 32, 100, &[(26, 9, 1), (27, 9, 1)], 16., 4.).flags(6)]),
    (13322, IN_FRONT, 1, &[p(62, 32, 0, &[(14, 19, 1)], -5., 4.).flags(6)]),
    (13322, IN_FRONT, 2, &[p(62, 32, 100, &[(15, 19, 1), (14, 19, 1)], -5., 4.).flags(6)]),
    (13322, IN_FRONT, 4, &[p(62, 32, 0, &[(16, 19, 1)], -5., 4.).flags(6)]),
    (13322, IN_FRONT, 8, &[p(62, 32, 0, &[(15, 19, 1)], -5., 4.).flags(6)]),
    (13322, IN_FRONT, 16, &[p(62, 32, 100, &[(16, 19, 1), (17, 19, 1)], -5., 4.).flags(6)]),
    (13324, HAT, 31, &[p(47, 32, 0, &[(11, 31, 1)], 0., -16.).flags(2)]),
    (13324, IN_FRONT, 4, &[p(64, 64, 0, &[(14, 4, 1)], 0., -19.2).scale(0.6, 0.6).flags(32)]),
    (13328, CHEST_BACK, 31, &[p(47, 32, 0, &[(9, 31, 1)], 0., 0.).flags(2), p(47, 32, 0, &[(9, 31, 1)], 0., 0.).flags(2)]),
    (13328, CHEST, 31, &[p(47, 32, 0, &[(9, 31, 1)], 0., 0.).flags(2), p(47, 32, 0, &[(9, 31, 1)], 0., 0.).flags(2)]),
    (13334, IN_FRONT, 24, &[p(65, 32, 0, &[(26, 6, 1)], -3., 8.)]),
    (13370, BEHIND, 5, &[p(64, 64, 0, &[(0, 13, 1)], 15., 2.).flags(6)]),
    (13370, BEHIND, 34, &[p(64, 64, 200, &[(1, 13, 1), (2, 13, 1), (3, 13, 1), (4, 13, 1), (5, 13, 1)], 15., 2.).flags(6)]),
    (13370, BEHIND, 72, &[p(64, 64, 0, &[(0, 15, 1)], 15., 2.).flags(6)]),
    (13370, BEHIND, 144, &[p(64, 64, 200, &[(1, 15, 1), (2, 15, 1)], 15., 2.).flags(6)]),
    (13370, IN_FRONT, 5, &[p(64, 64, 0, &[(0, 12, 1)], -16., 2.).flags(6)]),
    (13370, IN_FRONT, 34, &[p(64, 64, 200, &[(1, 12, 1), (2, 12, 1), (3, 12, 1), (4, 12, 1), (5, 12, 1)], -16., 2.).flags(6)]),
    (13370, IN_FRONT, 72, &[p(64, 64, 0, &[(0, 14, 1)], -16., 2.).flags(6)]),
    (13370, IN_FRONT, 144, &[p(64, 64, 200, &[(1, 14, 1), (2, 14, 1)], -16., 2.).flags(6)]),
    (13372, BACKPACK, 5, &[p(64, 64, 200, &[(8, 10, 1), (9, 10, 1), (10, 10, 1), (11, 10, 1), (12, 10, 1), (13, 10, 1), (14, 10, 1), (15, 10, 1)], 0., 0.).flags(2)]),
    (13372, BACKPACK, 34, &[p(64, 64, 200, &[(8, 11, 1), (9, 11, 1), (10, 11, 1), (11, 11, 1), (12, 11, 1), (13, 11, 1), (14, 11, 1), (15, 11, 1)], 0., 0.).flags(2)]),
    (13372, BACKPACK, 72, &[p(64, 64, 0, &[(13, 12, 1)], 0., 0.).flags(2)]),
    (13372, BACKPACK, 144, &[p(64, 64, 0, &[(14, 12, 1)], 0., 0.).flags(2)]),
    (13372, FRONTPACK, 31, &[p(47, 32, 0, &[(7, 31, 1)], 0., 0.).flags(2)]),
    (13396, CHEST_BACK, 31, &[p(66, 32, 0, &[(12, 0, 1)], 0., 0.).flags(2), p(66, 32, 0, &[(12, 0, 1)], 0., 0.).flags(2)]),
    (13396, CHEST, 31, &[p(66, 32, 0, &[(12, 0, 1)], 0., 0.).flags(2), p(66, 32, 0, &[(12, 0, 1)], 0., 0.).flags(2)]),
    (13398, CHEST_BACK, 31, &[p(66, 32, 0, &[(13, 0, 1)], 0., 0.).flags(2), p(66, 32, 0, &[(13, 0, 1)], 0., 0.).flags(2)]),
    (13398, CHEST, 31, &[p(66, 32, 0, &[(13, 0, 1)], 0., 0.).flags(2), p(66, 32, 0, &[(13, 0, 1)], 0., 0.).flags(2)]),
    (13406, SHOES, 5, &[p(56, 32, 100, &[(0, 10, 1), (1, 10, 1)], -8., 4.).flags(6), p(56, 32, 100, &[(0, 11, 1), (1, 11, 1)], 24., 4.).flags(6)]),
    (13406, SHOES, 250, &[p(56, 32, 100, &[(2, 10, 1), (3, 10, 1), (4, 10, 1), (5, 10, 1)], -8., 4.).flags(6), p(56, 32, 100, &[(2, 11, 1), (3, 11, 1), (4, 11, 1), (5, 11, 1)], 24., 4.).flags(6)]),
    (13408, BEHIND, 3, &[p(64, 64, 0, &[(12, 7, 1)], 0., 32.).moves(&[(1, 94)])]),
    (13408, BEHIND, 28, &[p(64, 64, 0, &[(12, 7, 1)], 0., 32.).moves(&[(1, 95)])]),
    (13418, BACKPACK, 7, &[p(64, 64, 0, &[(6, 13, 1)], -32., 1.).flags(16)]),
    (13418, BACKPACK, 216, &[p(64, 64, 0, &[(12, 13, 1), (11, 13, 1), (10, 13, 1), (9, 13, 1)], -32., 1.).flags(16)]),
    (13422, BEHIND, 31, &[p(62, 32, 0, &[(24, 22, 1)], 26., -10.).flags(7)]),
    (13422, CHEST_BACK, 31, &[p(66, 32, 0, &[(28, 1, 1)], 0., 0.).flags(2), p(62, 32, 0, &[(24, 22, 1)], 26., -10.).flags(7)]),
    (13422, CHEST, 31, &[p(66, 32, 0, &[(28, 1, 1)], 0., 0.).flags(2)]),
    (13422, IN_FRONT, 31, &[p(62, 32, 0, &[(24, 22, 1)], -24., -10.).flags(6)]),
    (13424, HAT, 31, &[p(66, 32, 0, &[(29, 1, 1)], 0., -16.).flags(2), p(66, 32, 0, &[(30, 1, 1)], 0., -16.).flags(2)]),
    (13432, BACKPACK, 1, &[p(67, 64, 200, &[(0, 0, 1), (1, 0, 1), (2, 0, 1), (3, 0, 1), (4, 0, 1), (5, 0, 1)], 0., 0.).flags(2)]),
    (13432, BACKPACK, 6, &[p(67, 64, 200, &[(6, 0, 1), (7, 0, 1), (8, 0, 1), (9, 0, 1), (10, 0, 1), (11, 0, 1), (12, 0, 1), (13, 0, 1)], 0., 0.).flags(2)]),
    (13432, BACKPACK, 8, &[p(67, 64, 200, &[(14, 0, 1), (15, 0, 1)], 0., 0.).flags(2)]),
    (13432, BACKPACK, 16, &[p(67, 64, 200, &[(14, 1, 1), (15, 1, 1)], 0., 0.).flags(2)]),
    (13432, FRONTPACK, 31, &[p(66, 32, 0, &[(30, 0, 1)], 0., 0.).flags(2)]),
    (13434, BACKPACK, 7, &[p(67, 64, 100, &[(0, 1, 1), (1, 1, 1), (2, 1, 1), (3, 1, 1), (4, 1, 1), (5, 1, 1)], -32., 0.).flags(16)]),
    (13434, BACKPACK, 216, &[p(67, 64, 0, &[(9, 1, 1), (8, 1, 1), (6, 1, 1), (7, 1, 1)], -32., 0.).flags(16)]),
    (13458, BACKPACK, 1, &[p(62, 32, 25, &[(7, 24, 8), (8, 24, 8), (9, 24, 8), (10, 24, 8), (11, 24, 8), (12, 24, 8), (13, 24, 8), (7, 24, 1), (14, 24, 7), (7, 24, 8), (8, 24, 8), (9, 24, 8), (10, 24, 8), (11, 24, 8), (12, 24, 8), (13, 24, 8), (14, 24, 8)], -24., -8.).flags(80), p(67, 64, 200, &[(0, 7, 1), (1, 7, 1), (2, 7, 1), (3, 7, 1), (4, 7, 1), (5, 7, 1), (6, 7, 1), (0, 7, 9)], -32., 0.).flags(80)]),
    (13458, BACKPACK, 34, &[p(67, 64, 0, &[(0, 7, 1)], -32., 0.).flags(80)]),
    (13458, BACKPACK, 4, &[p(62, 32, 200, &[(7, 24, 1), (8, 24, 1), (9, 24, 1), (10, 24, 1), (11, 24, 1), (12, 24, 1), (13, 24, 1), (14, 24, 1)], -24., -8.).flags(80), p(67, 64, 0, &[(0, 7, 1)], -32., 0.).flags(80)]),
    (13458, BACKPACK, 216, &[p(67, 64, 0, &[(3, 8, 1)], -32., 0.).flags(80)]),
    (13460, BACKPACK, 1, &[p(62, 32, 25, &[(7, 26, 8), (8, 26, 8), (9, 26, 8), (10, 26, 8), (11, 26, 8), (12, 26, 8), (13, 26, 8), (7, 26, 1), (14, 26, 7), (7, 26, 8), (8, 26, 8), (9, 26, 8), (10, 26, 8), (11, 26, 8), (12, 26, 8), (13, 26, 8), (14, 26, 8)], 0., 0.).scale(0., 0.).alpha(0).flags(32).moves(&[(0, 96), (1, 97), (2, 98), (3, 99), (4, 100)]), p(62, 32, 25, &[(7, 26, 8), (8, 26, 8), (9, 26, 8), (10, 26, 8), (11, 26, 8), (12, 26, 8), (13, 26, 8), (7, 26, 1), (14, 26, 7), (7, 26, 8), (8, 26, 8), (9, 26, 8), (10, 26, 8), (11, 26, 8), (12, 26, 8), (13, 26, 8), (14, 26, 8)], 0., 0.).scale(0., 0.).alpha(0).flags(33).moves(&[(0, 101), (1, 97), (2, 98), (3, 99), (4, 100)]), p(62, 32, 25, &[(7, 26, 8), (8, 26, 8), (9, 26, 8), (10, 26, 8), (11, 26, 8), (12, 26, 8), (13, 26, 8), (7, 26, 1), (14, 26, 7), (7, 26, 8), (8, 26, 8), (9, 26, 8), (10, 26, 8), (11, 26, 8), (12, 26, 8), (13, 26, 8), (14, 26, 8)], 0., 0.).scale(0., 0.).alpha(0).flags(36).moves(&[(0, 96), (1, 97), (2, 98), (3, 99), (4, 102)]), p(62, 32, 25, &[(7, 26, 8), (8, 26, 8), (9, 26, 8), (10, 26, 8), (11, 26, 8), (12, 26, 8), (13, 26, 8), (7, 26, 1), (14, 26, 7), (7, 26, 8), (8, 26, 8), (9, 26, 8), (10, 26, 8), (11, 26, 8), (12, 26, 8), (13, 26, 8), (14, 26, 8)], 0., 0.).scale(0., 0.).alpha(0).flags(37).moves(&[(0, 101), (1, 97), (2, 98), (3, 99), (4, 102)]), p(67, 64, 200, &[(0, 9, 1), (1, 9, 1), (2, 9, 1), (3, 9, 1), (4, 9, 1), (5, 9, 1), (6, 9, 1), (0, 9, 9)], -32., 0.).flags(80)]),
    (13460, BACKPACK, 34, &[p(67, 64, 0, &[(0, 9, 1)], -32., 0.).flags(80)]),
    (13460, BACKPACK, 4, &[p(62, 32, 200, &[(7, 26, 1), (8, 26, 1), (9, 26, 1), (10, 26, 1), (11, 26, 1), (12, 26, 1), (13, 26, 1), (14, 26, 1)], -25.6, -23.2).scale(1.1, 1.3).flags(48), p(62, 32, 200, &[(7, 26, 1), (8, 26, 1), (9, 26, 1), (10, 26, 1), (11, 26, 1), (12, 26, 1), (13, 26, 1), (14, 26, 1)], 0., 0.).scale(0., 0.).alpha(0).flags(36).moves(&[(0, 103), (1, 104), (2, 105), (3, 106), (4, 107)]), p(62, 32, 200, &[(7, 26, 1), (8, 26, 1), (9, 26, 1), (10, 26, 1), (11, 26, 1), (12, 26, 1), (13, 26, 1), (14, 26, 1)], 0., 0.).scale(0., 0.).alpha(0).flags(37).moves(&[(0, 108), (1, 104), (2, 105), (3, 106), (4, 107)]), p(67, 64, 0, &[(0, 9, 1)], -32., 0.).flags(80)]),
    (13460, BACKPACK, 216, &[p(67, 64, 0, &[(3, 10, 1)], -32., 0.).flags(80)]),
    (13498, SHOES, 1, &[p(56, 32, 0, &[(28, 6, 1)], -15., 5.).flags(6), p(56, 32, 0, &[(28, 7, 1)], 17., 5.).flags(6), p(62, 32, 0, &[(18, 29, 1)], -17., -9.).flags(6)]),
    (13498, SHOES, 26, &[p(56, 32, 100, &[(28, 6, 1), (29, 6, 1)], -15., 5.).flags(6), p(56, 32, 100, &[(28, 7, 1), (29, 7, 1)], 17., 5.).flags(6), p(62, 32, 0, &[(18, 29, 1)], -17., -9.).flags(6)]),
    (13498, SHOES, 4, &[p(56, 32, 0, &[(28, 6, 1)], -15., 5.).flags(6), p(56, 32, 0, &[(28, 7, 1)], 17., 5.).flags(6), p(62, 32, 25, &[(18, 29, 4), (19, 29, 5), (18, 29, 3), (19, 29, 5), (18, 29, 3), (19, 29, 5), (18, 29, 3), (19, 29, 5), (18, 29, 3), (19, 29, 5), (18, 29, 3), (19, 29, 5), (18, 29, 3), (19, 29, 5), (18, 29, 3), (19, 29, 5), (18, 29, 3), (19, 29, 5), (18, 29, 3), (19, 29, 4)], -17., -9.).flags(6)]),
    (13498, SHOES, 224, &[p(56, 32, 100, &[(28, 6, 1), (29, 6, 1)], -15., 5.).flags(6), p(56, 32, 100, &[(28, 7, 1), (29, 7, 1)], 17., 5.).flags(6), p(62, 32, 25, &[(18, 29, 4), (19, 29, 5), (18, 29, 3), (19, 29, 5), (18, 29, 3), (19, 29, 5), (18, 29, 3), (19, 29, 5), (18, 29, 3), (19, 29, 5), (18, 29, 3), (19, 29, 5), (18, 29, 3), (19, 29, 5), (18, 29, 3), (19, 29, 5), (18, 29, 3), (19, 29, 5), (18, 29, 3), (19, 29, 4)], -17., -9.).flags(6)]),
    (13500, HAT, 3, &[p(67, 64, 200, &[(7, 2, 1), (8, 2, 1), (9, 2, 1), (10, 2, 1), (11, 2, 1), (12, 2, 1), (13, 2, 1), (14, 2, 1), (7, 2, 1), (8, 2, 1), (9, 2, 1), (10, 2, 1), (11, 2, 1), (12, 2, 1), (13, 2, 1), (14, 2, 1), (7, 3, 1), (8, 3, 1), (9, 3, 1), (10, 3, 1), (11, 3, 1), (12, 3, 1), (13, 3, 1), (14, 3, 1), (7, 2, 1), (8, 2, 1), (9, 2, 1), (10, 2, 1), (11, 2, 1), (12, 2, 1), (13, 2, 1), (14, 2, 1)], 0., -16.).flags(2)]),
    (13500, HAT, 4, &[p(67, 64, 200, &[(7, 2, 1), (8, 2, 1), (9, 2, 1), (10, 2, 1), (11, 2, 1), (12, 2, 1), (13, 2, 1), (14, 2, 1)], 0., -16.).flags(2)]),
    (13500, HAT, 216, &[p(67, 64, 0, &[(10, 4, 1), (9, 4, 1), (8, 4, 1), (7, 4, 1)], 0., -16.).flags(2)]),
    (13564, SHOES, 31, &[p(56, 32, 0, &[(30, 8, 1)], -16., 2.).flags(6), p(56, 32, 0, &[(30, 9, 1)], 16., 2.).flags(6)]),
    (13566, SHIRT, 3, &[p(66, 32, 100, &[(14, 1, 1), (15, 1, 1), (16, 1, 1), (17, 1, 1), (18, 1, 1), (14, 1, 20)], 0., 0.).flags(2)]),
    (13566, SHIRT, 28, &[p(66, 32, 100, &[(14, 1, 11), (15, 1, 1), (16, 1, 1), (17, 1, 1), (18, 1, 1), (14, 1, 4)], 0., 0.).flags(2)]),
    (13580, HAT, 31, &[p(66, 32, 0, &[(20, 1, 1)], 0., -16.).flags(2)]),
    (13604, BEHIND, 31, &[p(67, 64, 0, &[(15, 5, 1)], 0., 5.).flags(2)]),
    (13604, SHOES, 7, &[p(56, 32, 0, &[(31, 7, 1)], 3., 5.).flags(6), p(56, 32, 0, &[(31, 6, 1)], 3., 5.).flags(6), p(67, 64, 200, &[(7, 5, 1), (8, 5, 1), (9, 5, 1), (10, 5, 1), (11, 5, 1), (12, 5, 1), (13, 5, 1), (14, 5, 1)], 0., 5.).flags(2)]),
    (13604, SHOES, 216, &[p(56, 32, 0, &[(31, 7, 1)], 3., 5.).flags(6), p(56, 32, 0, &[(31, 6, 1)], 3., 5.).flags(6)]),
    (13608, BACKPACK, 7, &[p(67, 64, 0, &[(10, 7, 1)], -32., 0.).flags(16)]),
    (13608, BACKPACK, 216, &[p(67, 64, 0, &[(14, 7, 1), (13, 7, 1), (12, 7, 1), (11, 7, 1)], -32., 0.).flags(16)]),
    (13610, HAT, 7, &[p(67, 64, 0, &[(7, 6, 1)], 0., 0.).flags(2)]),
    (13610, HAT, 144, &[p(67, 64, 100, &[(8, 7, 1), (9, 7, 1)], 0., 0.).flags(2)]),
    (13610, HAT, 72, &[p(67, 64, 0, &[(15, 6, 1)], 0., 0.).flags(2)]),
    (13610, HAT, 768, &[p(67, 64, 50, &[(8, 6, 1), (9, 6, 1), (10, 6, 1), (11, 6, 1), (12, 6, 1), (13, 6, 1), (14, 6, 1)], 0., 0.).flags(2)]),
    (13632, CHEST_BACK, 31, &[p(66, 32, 0, &[(15, 3, 1)], 0., 0.).flags(2), p(66, 32, 0, &[(16, 3, 1)], 0., 0.).alpha(0).flags(2).moves(&[(4, 83)])]),
    (13632, CHEST, 31, &[p(66, 32, 0, &[(15, 3, 1)], 0., 0.).flags(2), p(66, 32, 0, &[(16, 3, 1)], 0., 0.).alpha(0).flags(2).moves(&[(4, 83)])]),
    (13642, SHOES, 5, &[p(56, 32, 200, &[(6, 10, 1), (7, 10, 1), (8, 10, 1), (9, 10, 1)], -16., 12.).flags(6), p(56, 32, 200, &[(6, 11, 1), (7, 11, 1), (8, 11, 1), (9, 11, 1)], 16., 12.).flags(6)]),
    (13642, SHOES, 2, &[p(56, 32, 100, &[(10, 10, 1), (11, 10, 1), (12, 10, 1), (13, 10, 1)], -16., 12.).flags(6), p(56, 32, 100, &[(10, 11, 1), (11, 11, 1), (12, 11, 1), (13, 11, 1)], 16., 12.).flags(6)]),
    (13642, SHOES, 72, &[p(56, 32, 0, &[(18, 10, 1)], -16., 12.).flags(6), p(56, 32, 0, &[(18, 11, 1)], 16., 12.).flags(6)]),
    (13642, SHOES, 144, &[p(56, 32, 0, &[(19, 10, 1)], -16., 12.).flags(6), p(56, 32, 0, &[(19, 11, 1)], 16., 12.).flags(6)]),
    (13642, IN_FRONT, 5, &[p(62, 32, 200, &[(20, 28, 1), (21, 28, 1), (22, 28, 1), (23, 28, 1)], -6., 5.).flags(6)]),
    (13642, IN_FRONT, 2, &[p(62, 32, 0, &[(20, 28, 1)], -6., 5.).flags(6)]),
    (13642, IN_FRONT, 72, &[p(62, 32, 0, &[(23, 28, 1)], -6., 5.).flags(6)]),
    (13642, IN_FRONT, 144, &[p(62, 32, 100, &[(24, 28, 1), (25, 28, 1)], -6., 5.).flags(6)]),
    (13644, BEHIND, 5, &[p(56, 32, 0, &[(20, 10, 1)], -16., 9.).flags(6)]),
    (13644, BEHIND, 34, &[p(56, 32, 100, &[(21, 10, 1), (22, 10, 1), (23, 10, 1), (24, 10, 1)], -16., 9.).flags(6)]),
    (13644, BEHIND, 144, &[p(56, 32, 100, &[(25, 10, 1), (26, 10, 1), (27, 10, 1), (28, 10, 1)], -16., 9.).flags(6)]),
    (13644, BEHIND, 72, &[p(56, 32, 0, &[(25, 10, 1)], -16., 9.).flags(6)]),
    (13644, PANTS, 5, &[p(56, 32, 0, &[(20, 11, 1)], 15., 9.).flags(6), p(56, 32, 0, &[(29, 10, 1)], 0., 1.).flags(2)]),
    (13644, PANTS, 34, &[p(56, 32, 100, &[(21, 11, 1), (22, 11, 1), (23, 11, 1), (24, 11, 1)], 15., 9.).flags(6), p(56, 32, 0, &[(29, 10, 1)], 0., 1.).flags(2)]),
    (13644, PANTS, 144, &[p(56, 32, 100, &[(25, 11, 1), (26, 11, 1), (27, 11, 1), (28, 11, 1)], 15., 9.).flags(6), p(56, 32, 0, &[(29, 10, 1)], 0., 1.).flags(2)]),
    (13644, PANTS, 72, &[p(56, 32, 0, &[(25, 11, 1)], 15., 9.).flags(6), p(56, 32, 0, &[(29, 10, 1)], 0., 1.).flags(2)]),
    (13644, IN_FRONT, 34, &[p(67, 64, 50, &[(3, 11, 1), (4, 11, 1), (5, 11, 1), (6, 11, 1), (7, 11, 1), (8, 11, 1), (9, 11, 1), (10, 11, 1)], -2., 9.)]),
    (13644, IN_FRONT, 216, &[p(67, 64, 50, &[(3, 11, 1), (4, 11, 1), (5, 11, 1), (6, 11, 1), (7, 11, 1), (8, 11, 1), (9, 11, 1), (10, 11, 1)], 2., -25.).turned(-15., 0., 0.).flags(32)]),
    (13684, BEHIND, 29, &[p(56, 32, 0, &[(0, 12, 1)], -20., 6.).flags(6), p(56, 32, 0, &[(0, 13, 1)], 11.5, 6.).flags(6)]),
    (13684, BEHIND, 34, &[p(56, 32, 400, &[(0, 12, 1), (1, 12, 1)], -20., 6.).flags(6), p(56, 32, 400, &[(0, 13, 1), (1, 13, 1)], 11.5, 6.).flags(6)]),
    (13686, CHEST_BACK, 27, &[p(66, 32, 200, &[(0, 4, 1), (1, 4, 1), (2, 4, 1), (3, 4, 1), (4, 4, 1), (5, 4, 1), (6, 4, 1), (7, 4, 1)], -14., 0.).flags(6), p(68, 64, 200, &[(0, 0, 1), (1, 0, 1), (2, 0, 1), (3, 0, 1), (4, 0, 1), (5, 0, 1), (6, 0, 1), (7, 0, 1)], -4., 0.).flags(6)]),
    (13686, CHEST_BACK, 4, &[p(66, 32, 200, &[(8, 4, 1), (9, 4, 1), (10, 4, 1), (11, 4, 1), (12, 4, 1), (13, 4, 1), (14, 4, 1), (15, 4, 1)], -14., 0.).flags(6), p(68, 64, 200, &[(8, 0, 1), (9, 0, 1), (10, 0, 1), (11, 0, 1), (12, 0, 1), (13, 0, 1), (14, 0, 1), (15, 0, 1)], -4., 0.).flags(6)]),
    (13686, CHEST, 27, &[p(66, 32, 200, &[(0, 4, 1), (1, 4, 1), (2, 4, 1), (3, 4, 1), (4, 4, 1), (5, 4, 1), (6, 4, 1), (7, 4, 1)], -14., 0.).flags(6)]),
    (13686, CHEST, 4, &[p(66, 32, 200, &[(8, 4, 1), (9, 4, 1), (10, 4, 1), (11, 4, 1), (12, 4, 1), (13, 4, 1), (14, 4, 1), (15, 4, 1)], -14., 0.).flags(6)]),
    (13688, BACKPACK, 31, &[p(66, 32, 0, &[(28, 3, 1)], 0., 0.).flags(2)]),
    (13688, FRONTPACK, 31, &[p(66, 32, 0, &[(29, 3, 1)], 0., 0.).flags(2)]),
    (13692, BACKPACK, 7, &[p(67, 64, 100, &[(0, 15, 1), (1, 15, 1), (2, 15, 1), (3, 15, 1), (4, 15, 1), (5, 15, 1), (6, 15, 1), (7, 15, 1)], -36., 0.).flags(16)]),
    (13692, BACKPACK, 216, &[p(67, 64, 0, &[(11, 15, 1), (10, 15, 1), (9, 15, 1), (8, 15, 1)], -36., 0.).flags(16)]),
    (13708, HAT, 3, &[p(66, 32, 0, &[(16, 4, 1)], 0., 16.).flags(2).moves(&[(1, 109)]), p(66, 32, 0, &[(17, 4, 1)], 0., 16.).alpha(0).flags(2).moves(&[(1, 109), (4, 110)])]),
    (13708, HAT, 28, &[p(66, 32, 0, &[(16, 4, 1)], 0., 16.).flags(2).moves(&[(1, 109)]), p(66, 32, 0, &[(17, 4, 1)], 0., 16.).alpha(0).flags(2).moves(&[(1, 109), (4, 111)])]),
    (13714, BACKPACK, 31, &[p(62, 32, 0, &[(29, 30, 1)], 0., 0.).flags(2), p(62, 32, 0, &[(30, 30, 1)], 26., -15.).turned(-20., 0., 0.).flags(33), p(62, 32, 0, &[(30, 30, 1)], -26., -15.).turned(20., 0., 0.).flags(32)]),
    (13714, BACKPACK, 1024, &[p(62, 32, 0, &[(29, 30, 1)], 0., 0.).flags(2), p(62, 32, 200, &[(31, 30, 1), (30, 30, 1)], 26., -15.).turned(-20., 0., 0.).flags(33), p(62, 32, 200, &[(31, 30, 1), (30, 30, 1)], -26., -15.).turned(20., 0., 0.).flags(32)]),
    (13716, HAT, 27, &[p(66, 32, 0, &[(18, 4, 1)], 0., -16.).flags(2)]),
    (13716, HAT, 4, &[p(66, 32, 0, &[(18, 4, 1)], 0., -16.).flags(2), p(66, 32, 0, &[(19, 4, 1)], 0., -16.).flags(2)]),
    (13716, AURA, 3, &[p(67, 64, 100, &[(0, 12, 1), (1, 12, 1), (2, 12, 1), (3, 12, 1), (4, 12, 1), (5, 12, 1), (6, 12, 1), (7, 12, 1)], 0., 14.).flags(2)]),
    (13716, AURA, 4, &[p(67, 64, 50, &[(0, 14, 1), (1, 14, 1), (2, 14, 1), (3, 14, 1), (4, 14, 1), (5, 14, 1), (6, 14, 1), (7, 14, 1)], 0., -18.).scale(1., 0.).flags(34)]),
    (13716, AURA, 24, &[p(67, 64, 50, &[(0, 13, 1), (1, 13, 1), (2, 13, 1), (3, 13, 1), (4, 13, 1), (5, 13, 1), (6, 13, 1), (7, 13, 1)], 0., 14.).flags(2)]),
    (13716, AURA, 1024, &[p(67, 64, 50, &[(0, 14, 1), (1, 14, 1), (2, 14, 1), (3, 14, 1), (4, 14, 1), (5, 14, 1), (6, 14, 1), (7, 14, 1)], 0., 14.).flags(2)]),
    (13718, HAT, 27, &[p(66, 32, 0, &[(20, 4, 1)], 0., -16.).flags(2)]),
    (13718, HAT, 4, &[p(66, 32, 0, &[(20, 4, 1)], 0., -16.).flags(2), p(66, 32, 0, &[(21, 4, 1)], 0., -16.).flags(2)]),
    (13718, AURA, 3, &[p(67, 64, 100, &[(0, 12, 1), (1, 12, 1), (2, 12, 1), (3, 12, 1), (4, 12, 1), (5, 12, 1), (6, 12, 1), (7, 12, 1)], 0., 14.).flags(2)]),
    (13718, AURA, 4, &[p(67, 64, 50, &[(0, 14, 1), (1, 14, 1), (2, 14, 1), (3, 14, 1), (4, 14, 1), (5, 14, 1), (6, 14, 1), (7, 14, 1)], 0., -18.).scale(1., 0.).flags(34)]),
    (13718, AURA, 24, &[p(67, 64, 50, &[(0, 13, 1), (1, 13, 1), (2, 13, 1), (3, 13, 1), (4, 13, 1), (5, 13, 1), (6, 13, 1), (7, 13, 1)], 0., 14.).flags(2)]),
    (13718, AURA, 1024, &[p(67, 64, 50, &[(0, 14, 1), (1, 14, 1), (2, 14, 1), (3, 14, 1), (4, 14, 1), (5, 14, 1), (6, 14, 1), (7, 14, 1)], 0., 14.).flags(2)]),
    (13824, SHOES, 31, &[p(56, 32, 0, &[(5, 13, 1)], 0., 0.).flags(2)]),
    (13824, PANTS, 1, &[p(69, 64, 200, &[(0, 1, 1), (1, 1, 1), (2, 1, 1), (3, 1, 1), (4, 1, 1), (5, 1, 1), (6, 1, 1), (7, 1, 1)], 32., 24.).flags(6), p(69, 64, 200, &[(0, 0, 1), (1, 0, 1), (2, 0, 1), (3, 0, 1), (4, 0, 1), (5, 0, 1), (6, 0, 1), (7, 0, 1)], -32., 24.).flags(6), p(56, 32, 0, &[(5, 12, 1)], 0., 0.).flags(2)]),
    (13824, PANTS, 2, &[p(69, 64, 200, &[(8, 1, 1), (9, 1, 1), (10, 1, 1), (11, 1, 1), (12, 1, 1), (13, 1, 1)], 32., 24.).flags(6), p(69, 64, 200, &[(8, 0, 1), (9, 0, 1), (10, 0, 1), (11, 0, 1), (12, 0, 1), (13, 0, 1)], -32., 24.).flags(6), p(56, 32, 0, &[(5, 12, 1)], 0., 0.).flags(2)]),
    (13824, PANTS, 4, &[p(69, 64, 0, &[(0, 5, 1)], 35., 24.).flags(6), p(69, 64, 0, &[(0, 4, 1)], -29., 24.).flags(6), p(56, 32, 0, &[(5, 12, 1)], 0., 0.).flags(2)]),
    (13824, PANTS, 16, &[p(69, 64, 0, &[(15, 1, 1)], 32., 24.).flags(6), p(69, 64, 0, &[(15, 0, 1)], -32., 24.).flags(6), p(56, 32, 0, &[(5, 12, 1)], 0., 0.).flags(2)]),
    (13824, PANTS, 8, &[p(69, 64, 0, &[(14, 1, 1)], 32., 24.).flags(6), p(69, 64, 0, &[(14, 0, 1)], -32., 24.).flags(6), p(56, 32, 0, &[(5, 12, 1)], 0., 0.).flags(2)]),
    (13826, SHOES, 31, &[p(56, 32, 0, &[(6, 13, 1)], 0., 0.).flags(2)]),
    (13826, PANTS, 1, &[p(69, 64, 200, &[(0, 3, 1), (1, 3, 1), (2, 3, 1), (3, 3, 1), (4, 3, 1), (5, 3, 1), (6, 3, 1), (7, 3, 1)], 32., 24.).flags(6), p(69, 64, 200, &[(0, 2, 1), (1, 2, 1), (2, 2, 1), (3, 2, 1), (4, 2, 1), (5, 2, 1), (6, 2, 1), (7, 2, 1)], -32., 24.).flags(6), p(56, 32, 0, &[(6, 12, 1)], 0., 0.).flags(2)]),
    (13826, PANTS, 2, &[p(69, 64, 200, &[(8, 3, 1), (9, 3, 1), (10, 3, 1), (11, 3, 1), (12, 3, 1), (13, 3, 1)], 32., 24.).flags(6), p(69, 64, 200, &[(8, 2, 1), (9, 2, 1), (10, 2, 1), (11, 2, 1), (12, 2, 1), (13, 2, 1)], -32., 24.).flags(6), p(56, 32, 0, &[(6, 12, 1)], 0., 0.).flags(2)]),
    (13826, PANTS, 4, &[p(69, 64, 0, &[(1, 5, 1)], 35., 24.).flags(6), p(69, 64, 0, &[(1, 4, 1)], -29., 24.).flags(6), p(56, 32, 0, &[(6, 12, 1)], 0., 0.).flags(2)]),
    (13826, PANTS, 16, &[p(69, 64, 0, &[(15, 3, 1)], 32., 24.).flags(6), p(69, 64, 0, &[(15, 2, 1)], -32., 24.).flags(6), p(56, 32, 0, &[(6, 12, 1)], 0., 0.).flags(2)]),
    (13826, PANTS, 8, &[p(69, 64, 0, &[(14, 3, 1)], 32., 24.).flags(6), p(69, 64, 0, &[(14, 2, 1)], -32., 24.).flags(6), p(56, 32, 0, &[(6, 12, 1)], 0., 0.).flags(2)]),
    (13836, BACKPACK, 5, &[p(66, 32, 0, &[(5, 7, 1)], 0., 0.).flags(2), p(68, 64, 0, &[(0, 2, 1)], 0., 16.).flags(2)]),
    (13836, BACKPACK, 34, &[p(66, 32, 0, &[(5, 7, 1)], 0., 0.).flags(2), p(68, 64, 200, &[(1, 2, 1), (2, 2, 1), (3, 2, 1), (4, 2, 1), (5, 2, 1), (6, 2, 1), (7, 2, 1), (8, 2, 1)], 0., 16.).flags(2)]),
    (13836, BACKPACK, 144, &[p(66, 32, 0, &[(5, 7, 1)], 0., 0.).flags(2), p(68, 64, 200, &[(10, 2, 1), (11, 2, 1)], 0., 16.).flags(2)]),
    (13836, BACKPACK, 72, &[p(66, 32, 0, &[(5, 7, 1)], 0., 0.).flags(2), p(68, 64, 0, &[(9, 2, 1)], 0., 16.).flags(2)]),
    (13838, BACKPACK, 5, &[p(66, 32, 0, &[(3, 7, 1)], 0., 0.).flags(2), p(68, 64, 0, &[(0, 1, 1)], 0., 16.).flags(2)]),
    (13838, BACKPACK, 34, &[p(66, 32, 0, &[(3, 7, 1)], 0., 0.).flags(2), p(68, 64, 200, &[(1, 1, 1), (2, 1, 1), (3, 1, 1), (4, 1, 1), (5, 1, 1), (6, 1, 1), (7, 1, 1), (8, 1, 1)], 0., 16.).flags(2)]),
    (13838, BACKPACK, 144, &[p(66, 32, 0, &[(3, 7, 1)], 0., 0.).flags(2), p(68, 64, 200, &[(10, 1, 1), (11, 1, 1)], 0., 16.).flags(2)]),
    (13838, BACKPACK, 72, &[p(66, 32, 0, &[(3, 7, 1)], 0., 0.).flags(2), p(68, 64, 0, &[(9, 1, 1)], 0., 16.).flags(2)]),
    (13840, BACKPACK, 5, &[p(66, 32, 0, &[(7, 7, 1)], 0., 0.).flags(2), p(68, 64, 0, &[(0, 3, 1)], 0., 16.).flags(2)]),
    (13840, BACKPACK, 34, &[p(66, 32, 0, &[(7, 7, 1)], 0., 0.).flags(2), p(68, 64, 200, &[(1, 3, 1), (2, 3, 1), (3, 3, 1), (4, 3, 1), (5, 3, 1), (6, 3, 1), (7, 3, 1), (8, 3, 1)], 0., 16.).flags(2)]),
    (13840, BACKPACK, 144, &[p(66, 32, 0, &[(7, 7, 1)], 0., 0.).flags(2), p(68, 64, 200, &[(10, 3, 1), (11, 3, 1)], 0., 16.).flags(2)]),
    (13840, BACKPACK, 72, &[p(66, 32, 0, &[(7, 7, 1)], 0., 0.).flags(2), p(68, 64, 0, &[(9, 3, 1)], 0., 16.).flags(2)]),
    (13898, AURA, 223, &[p(70, 32, 0, &[(15, 1, 1)], 0., -56.).scale(0.8, 0.8).flags(32), p(70, 32, 0, &[(15, 1, 1)], -28., -34.).scale(0.8, 0.8).turned(-60.3, 0., 0.).flags(32), p(70, 32, 0, &[(15, 1, 1)], 28., -34.).scale(0.8, 0.8).turned(60.3, 0., 0.).flags(32), p(70, 32, 0, &[(15, 3, 1)], -26., 4.).scale(0.8, 0.8).turned(-130.2, 0., 0.).flags(32), p(70, 32, 0, &[(15, 3, 1)], 26., 4.).scale(0.8, 0.8).turned(130.2, 0., 0.).flags(32)]),
    (13900, AURA, 223, &[p(70, 32, 0, &[(15, 2, 1)], 0., -56.).scale(0.8, 0.8).flags(32), p(70, 32, 0, &[(15, 2, 1)], -28., -34.).scale(0.8, 0.8).turned(-60.3, 0., 0.).flags(32), p(70, 32, 0, &[(15, 2, 1)], 28., -34.).scale(0.8, 0.8).turned(60.3, 0., 0.).flags(32), p(70, 32, 0, &[(15, 4, 1)], -26., 4.).scale(0.8, 0.8).turned(-130.2, 0., 0.).flags(32), p(70, 32, 0, &[(15, 4, 1)], 26., 4.).scale(0.8, 0.8).turned(130.2, 0., 0.).flags(32)]),
    (13930, FACE, 31, &[p(66, 32, 100, &[(9, 7, 1), (10, 7, 1), (11, 7, 1), (12, 7, 2), (13, 7, 1), (14, 7, 1)], 0., 0.).flags(2)]),
    (13932, BEHIND, 31, &[p(68, 64, 100, &[(0, 8, 1), (1, 8, 1), (2, 8, 1), (3, 8, 1), (4, 8, 1), (5, 8, 1), (6, 8, 1), (7, 8, 1)], -28., 0.).flags(6), p(68, 64, 100, &[(0, 8, 1), (1, 8, 1), (2, 8, 1), (3, 8, 1), (4, 8, 1), (5, 8, 1), (6, 8, 1), (7, 8, 1)], 29., 0.).flags(7)]),
    (13932, HAT, 31, &[p(66, 32, 0, &[(15, 7, 1)], 0., -16.).flags(2)]),
    (13932, AURA, 4, &[p(70, 32, 200, &[(8, 5, 1), (9, 5, 1), (10, 5, 1), (11, 5, 1), (12, 5, 1), (13, 5, 1), (14, 5, 1), (15, 5, 1)], 1., -57.).scale(0.5, 0.5).rgb(98, 0, 0).alpha(0).turned(1.5, 0., 0.).flags(32).moves(&[(4, 112)]), p(70, 32, 200, &[(8, 5, 1), (9, 5, 1), (10, 5, 1), (11, 5, 1), (12, 5, 1), (13, 5, 1), (14, 5, 1), (15, 5, 1)], -26.5, -47.).scale(0.5, 0.5).rgb(98, 0, 0).alpha(0).turned(-42.4, 0., 0.).flags(32).moves(&[(4, 112)]), p(70, 32, 200, &[(8, 5, 1), (9, 5, 1), (10, 5, 1), (11, 5, 1), (12, 5, 1), (13, 5, 1), (14, 5, 1), (15, 5, 1)], 28., -46.).scale(0.5, 0.5).rgb(98, 0, 0).alpha(0).turned(45., 0., 0.).flags(32).moves(&[(4, 112)]), p(70, 32, 200, &[(8, 5, 1), (9, 5, 1), (10, 5, 1), (11, 5, 1), (12, 5, 1), (13, 5, 1), (14, 5, 1), (15, 5, 1)], -36.5, -19.5).scale(0.5, 0.5).rgb(98, 0, 0).alpha(0).turned(-87.6, 0., 0.).flags(32).moves(&[(4, 112)]), p(70, 32, 200, &[(8, 5, 1), (9, 5, 1), (10, 5, 1), (11, 5, 1), (12, 5, 1), (13, 5, 1), (14, 5, 1), (15, 5, 1)], 38., -19.).scale(0.5, 0.5).rgb(98, 0, 0).alpha(0).turned(88.5, 0., 0.).flags(32).moves(&[(4, 112)]), p(70, 32, 200, &[(8, 5, 1), (9, 5, 1), (10, 5, 1), (11, 5, 1), (12, 5, 1), (13, 5, 1), (14, 5, 1), (15, 5, 1)], -26., 7.5).scale(0.5, 0.5).rgb(98, 0, 0).alpha(0).turned(-134.4, 0., 0.).flags(32).moves(&[(4, 112)]), p(70, 32, 200, &[(8, 5, 1), (9, 5, 1), (10, 5, 1), (11, 5, 1), (12, 5, 1), (13, 5, 1), (14, 5, 1), (15, 5, 1)], 26., 7.5).scale(0.5, 0.5).rgb(98, 0, 0).alpha(0).turned(134.4, 0., 0.).flags(32).moves(&[(4, 112)]), p(70, 32, 200, &[(8, 5, 1), (9, 5, 1), (10, 5, 1), (11, 5, 1), (12, 5, 1), (13, 5, 1), (14, 5, 1), (15, 5, 1)], 1., 18.5).scale(0.5, 0.5).rgb(98, 0, 0).alpha(0).turned(178.4, 0., 0.).flags(32).moves(&[(4, 112)])]),
    (13938, BACKPACK, 3, &[p(68, 64, 400, &[(8, 8, 1), (9, 8, 1), (10, 8, 1), (11, 8, 1), (12, 8, 1), (13, 8, 1), (14, 8, 1), (15, 8, 1)], -32., 0.).flags(16)]),
    (13938, BACKPACK, 4, &[p(68, 64, 400, &[(10, 8, 1), (11, 8, 1), (12, 8, 1), (13, 8, 1), (14, 8, 1)], -32., 0.).flags(16)]),
    (13938, BACKPACK, 216, &[p(68, 64, 0, &[(13, 7, 1), (12, 7, 1), (11, 7, 1), (10, 7, 1)], -32., 0.).flags(16)]),
    (13940, BEHIND, 31, &[p(68, 64, 100, &[(0, 13, 1), (1, 13, 1), (2, 13, 1), (3, 13, 1), (4, 13, 1), (5, 13, 1), (6, 13, 1), (7, 13, 1)], 0., 3.).flags(2)]),
    (13942, SHOES, 31, &[p(56, 32, 100, &[(10, 12, 1), (11, 12, 1), (12, 12, 2)], -16., 5.).flags(6), p(56, 32, 100, &[(10, 13, 1), (11, 13, 1), (12, 13, 2)], 16., 5.).flags(6)]),
    (13960, BACKPACK, 7, &[p(70, 32, 0, &[(22, 3, 1)], 4., -8.).turned(-10., 14., 8.).flags(32), p(70, 32, 0, &[(22, 3, 1)], -4., -8.).turned(10., -14., 8.).flags(33)]),
    (13960, BACKPACK, 216, &[p(70, 32, 0, &[(22, 3, 1)], -10., -16.).turned(0., 14., 8.).flags(1), p(70, 32, 0, &[(22, 3, 1)], 10., -16.).turned(0., -14., 8.)]),
    (13964, HAT, 3, &[p(66, 32, 0, &[(29, 6, 1)], 0., -16.).flags(2)]),
    (13964, HAT, 28, &[p(66, 32, 0, &[(29, 6, 1)], 0., -16.).flags(2), p(66, 32, 0, &[(30, 6, 1)], 0., -16.).flags(2)]),
    (14004, BACKPACK, 15, &[p(71, 64, 150, &[(0, 0, 1), (1, 0, 1), (2, 0, 1), (3, 0, 1), (4, 0, 1), (5, 0, 1), (6, 0, 1)], 34., 0.).flags(17)]),
    (14004, BACKPACK, 144, &[p(71, 64, 100, &[(7, 0, 1), (8, 0, 1)], 34., 0.).flags(17)]),
    (14006, BACKPACK, 15, &[p(71, 64, 150, &[(0, 1, 1), (1, 1, 1), (2, 1, 1), (3, 1, 1), (4, 1, 1), (5, 1, 1), (6, 1, 1)], 34., 0.).flags(17)]),
    (14006, BACKPACK, 144, &[p(71, 64, 100, &[(7, 1, 1), (8, 1, 1)], 34., 0.).flags(17)]),
    (14010, FACE, 31, &[p(68, 64, 0, &[(9, 9, 1)], -14., 0.).flags(6)]),
    (14022, BEHIND, 5, &[p(68, 64, 0, &[(9, 11, 1)], 15., 2.).flags(6)]),
    (14022, BEHIND, 34, &[p(68, 64, 200, &[(10, 11, 1), (11, 11, 1), (12, 11, 1), (13, 11, 1), (14, 11, 1)], 15., 2.).flags(6)]),
    (14022, BEHIND, 72, &[p(68, 64, 0, &[(9, 13, 1)], 15., 2.).flags(6)]),
    (14022, BEHIND, 144, &[p(68, 64, 200, &[(10, 13, 1), (11, 13, 1)], 15., 2.).flags(6)]),
    (14022, IN_FRONT, 5, &[p(68, 64, 0, &[(9, 10, 1)], -16., 2.).flags(6)]),
    (14022, IN_FRONT, 34, &[p(68, 64, 200, &[(10, 10, 1), (11, 10, 1), (12, 10, 1), (13, 10, 1), (14, 10, 1)], -16., 2.).flags(6)]),
    (14022, IN_FRONT, 72, &[p(68, 64, 0, &[(9, 12, 1)], -16., 2.).flags(6)]),
    (14022, IN_FRONT, 144, &[p(68, 64, 200, &[(10, 12, 1), (11, 12, 1)], -16., 2.).flags(6)]),
    (14024, IN_FRONT, 24, &[p(65, 32, 0, &[(20, 12, 1)], -3., 8.)]),
    (14052, CHEST_BACK, 1, &[p(71, 64, 100, &[(0, 3, 1), (1, 3, 1), (2, 3, 1), (3, 3, 1), (4, 3, 1), (5, 3, 1), (6, 3, 1), (7, 3, 1)], -2., 16.).flags(6), p(66, 32, 0, &[(31, 7, 1)], 0., 0.).flags(2)]),
    (14052, CHEST_BACK, 34, &[p(71, 64, 100, &[(0, 3, 1), (1, 3, 1), (2, 3, 1), (3, 3, 1), (4, 3, 1), (5, 3, 1), (6, 3, 1), (7, 3, 1)], -2., -16.).flags(38).moves(&[(5, 90)]), p(66, 32, 0, &[(31, 7, 1)], 0., 0.).flags(2)]),
    (14052, CHEST_BACK, 4, &[p(71, 64, 100, &[(0, 3, 1), (1, 3, 1), (2, 3, 1), (3, 3, 1), (4, 3, 1), (5, 3, 1), (6, 3, 1), (7, 3, 1)], -2., -16.).flags(38).moves(&[(5, 91)]), p(66, 32, 0, &[(31, 7, 1)], 0., 0.).flags(2)]),
    (14052, CHEST_BACK, 216, &[p(71, 64, 100, &[(0, 3, 1), (1, 3, 1), (2, 3, 1), (3, 3, 1), (4, 3, 1), (5, 3, 1), (6, 3, 1), (7, 3, 1)], -2., -16.).turned(15., 0., 0.).flags(38), p(66, 32, 0, &[(31, 7, 1)], 0., 0.).flags(2)]),
    (14052, CHEST, 1, &[p(71, 64, 100, &[(0, 3, 1), (1, 3, 1), (2, 3, 1), (3, 3, 1), (4, 3, 1), (5, 3, 1), (6, 3, 1), (7, 3, 1)], -2., 16.).flags(6), p(66, 32, 0, &[(31, 7, 1)], 0., 0.).flags(2)]),
    (14052, CHEST, 34, &[p(71, 64, 100, &[(0, 3, 1), (1, 3, 1), (2, 3, 1), (3, 3, 1), (4, 3, 1), (5, 3, 1), (6, 3, 1), (7, 3, 1)], -2., -16.).flags(38).moves(&[(5, 90)]), p(66, 32, 0, &[(31, 7, 1)], 0., 0.).flags(2)]),
    (14052, CHEST, 4, &[p(71, 64, 100, &[(0, 3, 1), (1, 3, 1), (2, 3, 1), (3, 3, 1), (4, 3, 1), (5, 3, 1), (6, 3, 1), (7, 3, 1)], -2., -16.).flags(38).moves(&[(5, 91)]), p(66, 32, 0, &[(31, 7, 1)], 0., 0.).flags(2)]),
    (14052, CHEST, 216, &[p(71, 64, 100, &[(0, 3, 1), (1, 3, 1), (2, 3, 1), (3, 3, 1), (4, 3, 1), (5, 3, 1), (6, 3, 1), (7, 3, 1)], -2., -16.).turned(15., 0., 0.).flags(38), p(66, 32, 0, &[(31, 7, 1)], 0., 0.).flags(2)]),
    (14088, CHEST_BACK, 27, &[p(71, 64, 0, &[(10, 0, 1)], 0., 0.).flags(2)]),
    (14088, CHEST_BACK, 4, &[p(71, 64, 0, &[(10, 0, 1)], 0., 0.).flags(2), p(71, 64, 0, &[(10, 1, 1)], 0., 0.).alpha(254).flags(2)]),
    (14088, CHEST, 27, &[p(71, 64, 0, &[(9, 0, 1)], 1., 0.).flags(6)]),
    (14088, CHEST, 4, &[p(71, 64, 0, &[(9, 0, 1)], 1., 0.).flags(6), p(71, 64, 0, &[(9, 1, 1)], 1., 0.).alpha(254).flags(6)]),
    (14156, HAIR, 31, &[p(66, 32, 0, &[(30, 12, 1)], 0., -8.).flags(2)]),
    (14194, HAT, 31, &[p(66, 32, 0, &[(8, 11, 1)], 0., -16.).flags(2), p(66, 32, 0, &[(10, 11, 1)], 0., -16.).flags(2)]),
    (14230, BEHIND, 7, &[p(70, 32, 0, &[(15, 14, 1)], -14., 0.).flags(6)]),
    (14230, BEHIND, 72, &[p(70, 32, 0, &[(15, 14, 1)], -14., -16.).turned(-20., 0., 0.).flags(38)]),
    (14230, BEHIND, 144, &[p(70, 32, 0, &[(15, 14, 1)], -14., -16.).flags(38).moves(&[(5, 113)])]),
    (14230, SHIRT, 31, &[p(66, 32, 0, &[(13, 10, 1)], 0., 0.).flags(2)]),
    (14288, BACKPACK, 3, &[p(72, 64, 0, &[(0, 0, 1)], 16., -12.).scale(0.5, 0.5).flags(54)]),
    (14288, BACKPACK, 4, &[p(72, 64, 0, &[(0, 0, 1)], 0., -12.).scale(0., 0.).flags(38).moves(&[(0, 114), (2, 115), (3, 115)]), p(72, 64, 0, &[(0, 0, 1)], 0., -12.).scale(0., 0.).flags(39).moves(&[(0, 116), (2, 115), (3, 115)])]),
    (14288, BACKPACK, 8, &[p(72, 64, 0, &[(0, 0, 1)], 0., -12.).scale(0., 0.).flags(38).moves(&[(0, 117), (2, 118), (3, 118)]), p(72, 64, 0, &[(0, 0, 1)], 0., -12.).scale(0., 0.).flags(39).moves(&[(0, 119), (2, 118), (3, 118)])]),
    (14288, BACKPACK, 16, &[p(72, 64, 0, &[(0, 0, 1)], 0., -12.).scale(0., 0.).flags(38).moves(&[(0, 120), (2, 121), (3, 121)]), p(72, 64, 0, &[(0, 0, 1)], 0., -12.).scale(0., 0.).flags(39).moves(&[(0, 122), (2, 121), (3, 121)])]),
    (14290, BACKPACK, 3, &[p(72, 64, 0, &[(0, 0, 1)], 16., -12.).scale(0.5, 0.5).flags(54)]),
    (14290, BACKPACK, 4, &[p(72, 64, 0, &[(0, 0, 1)], 0., -12.).scale(0., 0.).flags(38).moves(&[(0, 114), (2, 115), (3, 115)]), p(72, 64, 0, &[(0, 0, 1)], 0., -12.).scale(0., 0.).flags(39).moves(&[(0, 116), (2, 115), (3, 115)])]),
    (14290, BACKPACK, 8, &[p(72, 64, 0, &[(0, 0, 1)], 0., -12.).scale(0., 0.).flags(38).moves(&[(0, 117), (2, 118), (3, 118)]), p(72, 64, 0, &[(0, 0, 1)], 0., -12.).scale(0., 0.).flags(39).moves(&[(0, 119), (2, 118), (3, 118)])]),
    (14290, BACKPACK, 16, &[p(72, 64, 0, &[(0, 0, 1)], 0., -12.).scale(0., 0.).flags(38).moves(&[(0, 120), (2, 121), (3, 121)]), p(72, 64, 0, &[(0, 0, 1)], 0., -12.).scale(0., 0.).flags(39).moves(&[(0, 122), (2, 121), (3, 121)])]),
];

#[cfg(test)]
#[path = "classes_tests.rs"]
mod tests;
