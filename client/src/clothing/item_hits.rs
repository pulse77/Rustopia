// SPDX-License-Identifier: MIT
//! What an item with a class of its own leaves on a tile its punch hits or breaks
//! (`OnDamagedTile` 5.63 `1403bd030`, `OnDestroyedTile` `1403bf840`). Such an item only answers
//! to its own punch type, which is one per clothing slot. It may also keep every other effect of
//! the hit away: ShouldIgnoreOtherDamagedTileEffect and its twin for broken tiles.
//!
//! In 5.63 the four functions are at +0x368, +0x370, +0x3a8 and +0x3b0 of the item's class.
//! Read there, with the same kinds as in 5.43: Altair `1403453d0` and the Red Panda Spirit
//! `14010d5a0` (standing for the shared `TransformItemsRenderObject`), Mallet of Sucelles
//! `14017a1a0`, Pearl Bracelet `14017ac20`, Neon Manta Ray `14017a9a0`, Lightning Horns
//! `14017a140`, Arm Blades `14034f050`, the Bussin' Swords `1402e5510`, Ethereal Chains
//! `1402e5a80`, Mighty Anchor `14034ecc0`, Mythical Lembuswana `1401163e0`, Alpha Wolf
//! `14017b2e0`, Aztec Crown `14034f290`, Great Ball of Fire `1401fb590`, Phoenix Sickles
//! `140115df0`, Pineapple Warrior Charm `140116010` and Freezing Fists `1401fafd0`. Every other
//! item, and everything in [`Look`], is 5.43 only, unverified in 5.63. Nothing here was compared
//! with the running game.
use crate::{
    avatar::Player,
    clothing::{self, effects::Spawn, weapons},
    emotes::Rand,
    items::ItemDatabase,
    particle_v2::{Birth, Curve, Emit, Field, ParticleSettings, Recipe},
    particles::Add,
    weapon_feedback::Struck,
};
use std::sync::Arc;

/// The older particles some items add.
const SMOKE: i32 = 1;
const SHRAPNEL: i32 = 0x61;
/// ALIGNMENT_UPPER_CENTER.
const UPPER_CENTER: i32 = 5;

const ALPHA_WOLF_ROYAL: u16 = 0x2dba;
/// 14960 is the Stealth one.
const MECH_ROBOT: u16 = 0x37a0;
const AURORASAURUS_ROYAL: u16 = 0x3602;

/// The item flags of `charFlagsMay2019` that stand for a transformed avatar
/// (GetTransformedCharFlag2019 of every class that has one).
pub(super) const FORMS: u32 = 1 << 10 | 1 << 11 | 1 << 18 | 1 << 19 | 1 << 20 | 1 << 21 | 1 << 23 | 0xf << 25;

const P10: &str = "game/particles10.rttex";
const P11: &str = "game/particles11.rttex";
const L10: &str = "game/particles_large10.rttex";
const L11: &str = "game/particles_large11.rttex";

/// `m_variantId`.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Variant {
    Fixed(i32),
    /// The id of the worn item.
    Item,
    /// It follows the number of the punch.
    Punch,
}

/// The picture and motion an item's own callback gives its particles.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Look {
    None,
    /// Tumbling pieces that shrink: the sheet, the cells `x0..x1` and `y`, life and first scale.
    Shards(&'static str, [i32; 2], i32, f32, f32),
    /// The same in the colours of the tile's seed.
    TileShards,
    AddedShards,
    /// Sparks flying apart in any direction, turned along their path: sheet, cells, row.
    Sparks(&'static str, [i32; 2], i32),
    /// Counts through the cells instead of picking one.
    CountedSparks(&'static str, i32, i32),
    /// Six cells in a row chosen by the item's id.
    Aurorasaurus,
    /// Sparks that spin: cells and rows.
    Spinning([i32; 2], [i32; 2]),
    /// A picture at a random angle that grows and fades: sheet, cell, life, scale from and to,
    /// blending.
    Flash(&'static str, [i32; 2], f32, [f32; 2], i32),
    /// The short flash that stays bright for half its life.
    Burst(&'static str, [i32; 2], f32),
    /// Like `Flash`, but upright.
    Stamp(&'static str, [i32; 2], f32, [f32; 2], i32),
    /// Pictures of a sheet one after the other at a random angle: first cell, number, interval.
    Film(&'static str, [i32; 2], i32, f32, f32),
    Beast,
    /// Drops of the Bussin' Swords and the Wholly Egg Grenades: first cell, number, row.
    Drops(&'static str, [i32; 2], i32),
    Ghosts,
    Flames,
    Cross,
    /// A pair of wings that carry the block away: the first of two cells.
    Wings([i32; 2]),
    SpookyFlash,
    SpookyDrops,
    BeastFlash,
    BeastSparks,
    /// The fruit of five that was thrown.
    FruitSplash(i32),
    FruitPieces(i32),
    Explosion,
    Fireball,
    MechBlast,
    MechShrapnel,
    /// Painted by `clothing::weapons`.
    Weapon,
}

/// One AddEmitter call at the centre of the tile.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Part {
    kind: u32,
    /// `m_particlesPerEmission`; the upper bound is exclusive.
    number: Option<(i32, i32)>,
    twice: bool,
    /// `m_particlesToEmit` is 1.
    once: bool,
    /// `m_CheckParticleNumToEmit`.
    check: bool,
    life: Option<f32>,
    interval: Option<f32>,
    delay: f32,
    endless: bool,
    variant: Variant,
    frames: Option<[i32; 2]>,
    down: f32,
    sound: bool,
    look: Look,
}
const fn v2(kind: u32) -> Part {
    Part {
        kind,
        number: None,
        twice: false,
        once: false,
        check: false,
        life: None,
        interval: None,
        delay: 0.,
        endless: false,
        variant: Variant::Fixed(0),
        frames: None,
        down: 0.,
        sound: false,
        look: Look::None,
    }
}
impl Part {
    const fn number(self, n: i32) -> Self {
        Self { number: Some((n, n + 1)), ..self }
    }
    const fn between(self, low: i32, high: i32) -> Self {
        Self { number: Some((low, high)), ..self }
    }
    const fn twice(self) -> Self {
        Self { twice: true, ..self }
    }
    const fn once(self) -> Self {
        Self { once: true, ..self }
    }
    const fn checked(self) -> Self {
        Self { once: true, check: true, ..self }
    }
    const fn life(self, life: f32) -> Self {
        Self { life: Some(life), ..self }
    }
    const fn every(self, interval: f32) -> Self {
        Self { interval: Some(interval), ..self }
    }
    const fn delay(self, delay: f32) -> Self {
        Self { delay, ..self }
    }
    const fn endless(self) -> Self {
        Self { endless: true, ..self }
    }
    const fn variant(self, n: i32) -> Self {
        Self { variant: Variant::Fixed(n), ..self }
    }
    const fn of_item(self) -> Self {
        Self { variant: Variant::Item, ..self }
    }
    const fn of_punch(self) -> Self {
        Self { variant: Variant::Punch, ..self }
    }
    const fn frames(self, x: i32, y: i32) -> Self {
        Self { frames: Some([x, y]), ..self }
    }
    const fn look(self, look: Look) -> Self {
        Self { look, ..self }
    }
    /// The single short flash several classes share.
    const fn blink(self) -> Self {
        self.life(0.24).number(1).once().every(2.)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Older {
    None,
    Smoke,
    /// Shrapnel of the broken tile's item.
    TileShrapnel,
    /// Shrapnel of a lump of gold.
    Gold,
}

/// When an item answers at all.
#[derive(Clone, Copy, Debug, PartialEq)]
enum When {
    Always,
    /// Not while an item has transformed the avatar.
    Plain,
    /// Not with bit 0x80000 of the second flag word.
    Bright,
    /// Only while the item itself has transformed the avatar: its flag.
    Form(u32),
    /// Only while the item flies beside its wearer, who is no ghost.
    OwnPet,
}

#[derive(Clone, Copy, Debug)]
struct Hit {
    items: &'static [u16],
    when: When,
    damaged: &'static [Part],
    broken: &'static [Part],
    older: Older,
    /// No other effect of a hit, and of a broken tile.
    alone: [bool; 2],
}
const BOTH: [bool; 2] = [true; 2];
const HITS: [bool; 2] = [true, false];
const BREAKS: [bool; 2] = [false, true];
const NEITHER: [bool; 2] = [false; 2];

const fn hit(items: &'static [u16], damaged: &'static [Part], broken: &'static [Part], alone: [bool; 2]) -> Hit {
    Hit { items, when: When::Always, damaged, broken, older: Older::None, alone }
}
impl Hit {
    const fn when(self, when: When) -> Self {
        Self { when, ..self }
    }
    const fn older(self, older: Older) -> Self {
        Self { older, ..self }
    }
}

/// `TransformItemsRenderObject`: shards and a stamp for a hit; big shards and the older smoke,
/// or a smoke of its own, for a broken tile. The Ubisoft guests add a stamp to that.
const fn form(items: &'static [u16], flag: u32, damaged: &'static [Part], broken: &'static [Part]) -> Hit {
    hit(items, damaged, broken, BOTH).when(When::Form(flag)).older(Older::Smoke)
}
const GUEST: u32 = 1 << 23;
const BUDDY: u32 = 1 << 20;
/// Its emitter is given the tile as a target.
const SAM_FISHER_STAMP: u32 = 0x453;
const SPRING_HIT: u32 = 0x49d;
/// The full crack of the colour that the yo-yo had.
const YOYO_STAMP: u32 = 0x42b;
const PICKAXE_STAMP: u32 = 0x4e6;

const CARROT: &[Part] = &[
    v2(0x648).look(Look::Flash("game/particles_large9.rttex", [15, 13], 0.5, [1., 1.3], 2)),
    v2(0x649).number(8).look(Look::CountedSparks(P10, 20, 20)),
];
const EGG: Look = Look::Drops("game/particles9.rttex", [16, 18], 0);
const CHARM_SPARKS: Part = v2(0x68e).once().life(0.25).look(Look::Spinning([1, 3], [9, 10]));
const CRAB_SPARKS: Part = v2(0x703).once().life(0.25).look(Look::Spinning([0, 6], [14, 16]));
const ANCHOR: Part = v2(0x686).checked().look(Look::TileShards);
const RAGNAROK: &[Part] =
    &[v2(0x6f6).number(1).checked().every(0.05).delay(0.15).look(Look::Burst("game/particles_large12.rttex", [8, 4], 0.182))];
const BEAST: Part = v2(0x6cd).look(Look::BeastFlash);
const BEAST_SPARKS: Part = v2(0x6cd).look(Look::BeastSparks);
const LEAVES: Part = v2(0x660).checked().look(Look::Shards(P10, [18, 22], 21, 1., 0.8));
const SPLASH: Part = v2(0x6da).once().life(0.5).look(Look::SpookyDrops);
/// The Fruit Brigade shows these as it throws, if there is a block.
const FRUIT: &[Part] = &[
    v2(0x674).number(1).once().look(Look::FruitSplash(0)),
    v2(0x673).number(8).once().life(1.).look(Look::FruitPieces(0)),
];
const MECH: &[Part] = &[
    v2(0x710).number(1).life(0.).of_item().look(Look::MechBlast),
    v2(0x70f).between(3, 6).life(0.).of_item().look(Look::MechShrapnel),
];

macro_rules! sword {
    ($id:literal, $n:literal) => {
        hit(&[$id], &[v2(0x66f).number(8).once().look(Look::Drops(P10, [6, 7], 22 + $n))], &[], HITS)
    };
}

#[rustfmt::skip]
const TABLE: &[Hit] = &[
    // The shared class of items that transform the avatar.
    form(&[12646], GUEST, &[v2(0x56d), v2(0x56e).loud()], &[v2(0x56c), v2(0x571)]),
    form(&[12650], GUEST, &[v2(0x575), v2(0x576).loud()], &[v2(0x574), v2(0x579)]),
    form(&[12648], GUEST, &[v2(0x57c), v2(0x57d).loud()], &[v2(0x57b), v2(0x580)]),
    form(&[13896], GUEST, &[v2(0x6aa), v2(0x6ac).loud()], &[v2(0x6ab),
        v2(0x6ad).number(1).once().look(Look::Stamp(L10, [11, 9], 2., [1., 1.5], 2))]),
    form(&[13894], GUEST, &[v2(0x6b6), v2(0x6b7).loud()], &[v2(0x6b5), v2(0x6ba)]),
    form(&[11560], BUDDY, &[v2(0x44d), v2(0x44f).loud()], &[v2(0x44e), v2(0x450)]),
    form(&[13892], GUEST, &[
        v2(0x6b1).number(8).once().life(2.).look(Look::Shards(P11, [22, 24], 0, 1., 1.)),
        v2(0x6b0).number(1).life(0.5).delay(0.1).look(Look::Flash(L10, [8, 9], 0.5, [1., 1.3], 2)),
    ], &[v2(0x44e), v2(0x6b2).number(1).once().look(Look::Stamp(L10, [9, 9], 2., [1., 1.5], 2))]),
    form(&[11554], BUDDY, &[v2(0x442), v2(0x444).loud()], &[v2(0x443)]),
    form(&[11556], BUDDY, &[v2(0x447)], &[v2(0x448)]),
    form(&[13220], BUDDY, &[v2(0x61d), v2(0x61f).loud()], &[v2(0x621), v2(0x622), v2(0x620)]).older(Older::None),
    form(&[11558], BUDDY, &[v2(SAM_FISHER_STAMP).loud()], &[]).older(Older::None).alone(HITS),
    form(&[14068, 14070], 1 << 28, &[v2(0x6f4).look(Look::Beast)], &[]).older(Older::None).alone(HITS),
    // These answer without the transformation too.
    hit(&[12176], &[v2(0x4e6).of_punch()], &[], BOTH).older(Older::Smoke),
    hit(&[12412], &[v2(0x55f), v2(0x560)], &[v2(0x561)], HITS),
    hit(&[12850], &[v2(0x5aa).of_punch()], &[], HITS),
    hit(&[12014], &[v2(0x4ca).loud()], &[], HITS),
    hit(&[12016], &[v2(0x4c6), v2(0x4c5).loud()], &[], HITS),
    hit(&[12018], &[v2(0x4d0), v2(0x4cf).loud()], &[], HITS),
    hit(&[12866], &[v2(0x5a4)], &[v2(0x5a3), v2(0x5a5)], BREAKS),
    hit(&[12868], &[v2(0x5b6), v2(0x5b4).loud()], &[v2(0x5b7), v2(0x5b5)], BOTH).older(Older::Smoke),
    hit(&[12872, 12874],
        &[v2(0x5c8).number(2).of_item(), v2(0x5c9).number(8).of_item(), v2(0x5c7).of_item()],
        &[v2(0x5c8).number(10).of_item(), v2(0x5c9).number(20).of_item(), v2(0x5c7).of_item()], BOTH),
    hit(&[14028],
        &[v2(0x6ec).look(Look::Flash(L11, [13, 3], 0.5, [1., 1.3], 2)), v2(0).number(8).look(Look::Sparks(P11, [2, 6], 10))],
        &[v2(0x6ec).look(Look::Flash(L11, [13, 3], 0.5, [1., 1.3], 2)), v2(0).number(16).look(Look::Sparks(P11, [2, 6], 10))], BOTH),
    hit(&[12020], &[v2(0x4cc).blink()], &[], HITS),

    // Hands.
    hit(&[11358], &[v2(0x3e3)], &[], HITS),
    hit(&[11464], &[v2(0x40c)], &[], NEITHER),
    hit(&[11542, 12860], &[], &[v2(0x42c).of_item(), v2(YOYO_STAMP).of_item()], NEITHER),
    hit(&[11716], &[v2(0x47d), v2(0x47e)], &[v2(0x47f)], HITS).when(When::Plain),
    hit(&[11718], &[v2(0x479), v2(0x47a)], &[], HITS),
    hit(&[11762], &[v2(0x4b0).blink()], &[], HITS),
    hit(&[11786], &[v2(0x491), v2(0x48f), v2(0x490)], &[v2(0x491), v2(0x48f).number(8), v2(0x490).number(8)], HITS),
    hit(&[11872], &[v2(0x4bb), v2(0x4bc)], &[v2(0x4bb), v2(0x4bc)], HITS),
    hit(&[11994], &[], &[v2(0x4d9)], HITS).when(When::Plain),
    hit(&[12024], &[v2(0x4df)], &[], HITS),
    hit(&[12172], &[v2(0x4e9).blink(), v2(0x4ea).life(0.25).number(15)], &[], HITS),
    hit(&[12184], &[v2(0x4f4), v2(0x4f5)], &[v2(0x4f6)], HITS),
    hit(&[12230], &[v2(0x50a)], &[v2(0x50a)], HITS),
    hit(&[12242], &[v2(0x4fa)], &[v2(0x4fa).twice(), v2(0x4fb)], BREAKS),
    hit(&[12246, 12248], &[v2(0x506)], &[], HITS),
    hit(&[12300], &[v2(0x52b)], &[], NEITHER),
    hit(&[12350], &[v2(0x530)], &[], HITS),
    hit(&[12356], &[], &[v2(0x52a)], NEITHER),
    hit(&[12374], &[v2(0x532), v2(0x533)], &[], HITS),
    hit(&[12384], &[v2(0x556)], &[], HITS),
    hit(&[12402], &[v2(0x54f).delay(0.25)], &[v2(0x54f).number(1)], HITS),
    hit(&[12658], &[v2(0x586)], &[], HITS),
    hit(&[11622], &[v2(0x461).delay(0.25)], &[v2(0x461).delay(0.25)], BREAKS),
    hit(&[12846], &[v2(0x593).number(8).frames(10, 4), v2(0x54b).variant(1)],
        &[v2(0x593).number(16).frames(10, 4), v2(0x54b).variant(1)], BOTH),
    hit(&[13578], &[v2(0x593).number(8).frames(9, 13), v2(0x54b).variant(1)],
        &[v2(0x593).number(16).frames(9, 13), v2(0x54b).variant(1)], BOTH),
    hit(&[12862], &[v2(0x59e), v2(0x59c)], &[v2(0x59e), v2(0x59f)], BOTH),
    hit(&[12870], &[], &[v2(0x5bb)], HITS).when(When::Plain),
    hit(&[12880], &[v2(0x5cf)], &[v2(0x5cf)], HITS),
    hit(&[12886], &[], &[v2(0x5db)], HITS).when(When::Plain),
    hit(&[12990], &[v2(0x5df)], &[v2(0x5e0)], BOTH),
    hit(&[12992], &[v2(0x5e6), v2(0x5e7)], &[], HITS),
    hit(&[13114, 13136], &[v2(0x5fb), v2(0x5fc).number(8)], &[v2(0x5fc).number(16)], HITS),
    hit(&[13188], &[v2(0x62d), v2(0x62c)], &[], HITS),
    hit(&[13190], &[v2(0x612).down(-8.)], &[v2(0x610).frames(22, 16)], BOTH),
    hit(&[13332], &[v2(0x63e), v2(0x63f)], &[], HITS),
    hit(&[13366], CARROT, CARROT, BOTH),
    hit(&[13368], &[
        v2(0x64d),
        v2(0x64c).number(4).once().look(Look::Drops("game/particles9.rttex", [14, 16], 0)),
        v2(0x64b).number(4).once().look(EGG),
        v2(0x64b).number(4).once().variant(1).look(Look::Drops(P10, [16, 18], 1)),
        v2(0x2cb),
    ], &[], HITS),
    hit(&[13410], &[
        v2(0x658).look(Look::Flash("game/particles_large9.rttex", [15, 5], 0.5, [0.75, 1.1], 1)),
        v2(0x65a).endless().number(1).every(0.05).life(0.25).look(Look::Cross),
    ], &[v2(0x65b).look(Look::Wings([4, 21]))], HITS),
    hit(&[13412, 13414], &[], &[v2(0x65d).look(Look::Explosion), v2(0).number(8).look(Look::Fireball)], BREAKS)
        .older(Older::TileShrapnel),
    sword!(13486, 0),
    sword!(13488, 1),
    sword!(13490, 4),
    sword!(13492, 3),
    sword!(13494, 2),
    hit(&[13552], &[ANCHOR.between(5, 8)], &[ANCHOR.between(10, 16)], HITS),
    hit(&[13554], &[ANCHOR.between(5, 8), v2(0x685).number(1).checked().every(0.05).look(Look::Burst(L10, [15, 2], 0.185))],
        &[ANCHOR.between(10, 16)], HITS),
    hit(&[13572], &[v2(0x681).number(10).checked().delay(0.2).look(Look::Flames)],
        &[v2(0x660).number(20).checked().delay(0.2).look(Look::Flames)], HITS).when(When::Bright),
    hit(&[13638], &[v2(0x68a).look(Look::Film(L10, [7, 10], 7, 0.05, 0.35))], &[], HITS),
    hit(&[13828], &[], &[v2(0x6a1).look(Look::Wings([2, 29]))], NEITHER),
    hit(&[13934], &[v2(0x6c9).number(8).once().life(2.).look(Look::AddedShards)],
        &[v2(0x6ca).look(Look::Stamp(L11, [8, 9], 1.25, [0.5, 1.2], 2))], HITS),
    hit(&[13936], &[BEAST, BEAST_SPARKS.number(8)], &[BEAST, BEAST_SPARKS.number(16)], HITS),
    hit(&[13962], &[], &[], HITS),
    // `clothing::weapons`: 1402e5280 and 1402e6320, 1401fb8f0, 14017a580 and 14017b0b0, 1400a3770, 1400a1630.
    hit(&[weapons::KATANA], &[v2(weapons::KATANA_FIRE).endless().look(Look::Weapon)],
        &[v2(0x69e).life(0.5).look(Look::Weapon)], NEITHER),
    hit(&[12410], &[v2(0x558)], &[], HITS),
    hit(&[13330], &[v2(0x63c).endless().life(0.3).every(0.2).look(Look::Weapon)],
        &[v2(0x63a).number(8).look(Look::Weapon)], HITS).older(Older::Gold),
    hit(&[13606, 14026], &[], &[v2(0x689).look(Look::Weapon), v2(0x688).number(16).checked().look(Look::Weapon)], BOTH),
    hit(&[weapons::SPEAR], &[v2(0x54b).variant(1)], &[], HITS),
    hit(&[13970], &[v2(0x6d9).number(1).look(Look::SpookyFlash), SPLASH], &[SPLASH.number(16)], HITS),
    hit(&[14072], RAGNAROK, RAGNAROK, HITS),
    hit(&[14082], &[], &[v2(0x434)], HITS),
    hit(&[14154], &[], &[v2(0x705).number(8).once().variant(1).look(Look::Shards(P11, [6, 9], 15, 0.5, 1.))], HITS),
    hit(&[14158], &[v2(0x702).look(Look::Flash(P11, [0, 12], 0.5, [1., 1.3], 2)), CRAB_SPARKS.number(8)],
        &[CRAB_SPARKS.number(16)], HITS),
    hit(&[14220, 14222], &[v2(0x70a).number(8).look(Look::Sparks("game/particles9.rttex", [15, 18], 0))],
        &[v2(0x70a).number(16).look(Look::Sparks("game/particles9.rttex", [15, 18], 0))], NEITHER),

    // Worn elsewhere.
    hit(&[11384], &[v2(0x401).number(15)], &[v2(0x401).number(25), v2(0x402)], HITS),
    hit(&[11548], &[v2(0x438).frames(6, 13)], &[], HITS),
    hit(&[11552], &[v2(0x438).frames(6, 14), v2(0x43b)], &[], HITS),
    hit(&[11594], &[v2(0x44b)], &[], HITS),
    hit(&[11704], &[v2(0x486)], &[v2(0x488), v2(0x487)], HITS),
    hit(&[ALPHA_WOLF_ROYAL], &[v2(0x486).variant(1)], &[v2(0x488).variant(1), v2(0x487).variant(1)], HITS),
    hit(&[12640], &[v2(0x58f)], &[v2(0x58f)], HITS).when(When::OwnPet),
    hit(&[11720], &[v2(0x476)], &[], HITS),
    // Spring; the other seasons follow five apart.
    hit(&[11818], &[v2(SPRING_HIT)], &[v2(SPRING_HIT + 1)], HITS).when(When::Plain),
    hit(&[11814], &[], &[v2(0x493), v2(0x494)], BREAKS),
    hit(&[11876], &[v2(0x4b9), v2(0x2cb).loud()], &[], HITS),
    hit(&[12000], &[v2(0x4d7), v2(0x4d6)], &[v2(0x4d7), v2(0x4d6)], BOTH),
    hit(&[12180], &[v2(0x4ee), v2(0x4ec)], &[], HITS),
    hit(&[12232], &[v2(0x502), v2(0x503)], &[], HITS),
    hit(&[12240], &[v2(0x516)], &[v2(0x515), v2(0x516)], BOTH),
    hit(&[12302], &[v2(0x526), v2(0x527)], &[v2(0x528)], BOTH).when(When::Bright),
    hit(&[12344, 12346], &[v2(0x522).of_item(), v2(0x521).of_item()],
        &[v2(0x523).of_item(), v2(0x522).of_item().twice()], BOTH),
    hit(&[12432, 12434], &[v2(0x548).of_item()], &[], HITS).when(When::Bright),
    hit(&[12642], &[v2(0x569).number(15).frames(2, 8)], &[v2(0x569).number(25).frames(2, 8), v2(0x56a).frames(0, 9)], HITS),
    hit(&[12644], &[v2(0x569).number(15).frames(2, 11)], &[v2(0x569).number(25).frames(2, 11), v2(0x56a).frames(0, 12)], HITS),
    hit(&[12842], &[], &[v2(0x5b0)], NEITHER),
    hit(&[13022, 13024], &[v2(0x5ef).of_item(), v2(0x5f0).of_item()], &[v2(0x5f1).of_item()], HITS),
    hit(&[13058], &[v2(0x5f3).frames(0, 0)], &[v2(0x5f4)], HITS),
    hit(&[13116], &[v2(0x60b), v2(0x60c).number(8)], &[v2(0x60b), v2(0x60c).number(16)], HITS),
    hit(&[13268], &[v2(0x629)], &[], HITS),
    hit(&[13322], &[v2(0x631), v2(0x632)], &[v2(0x633)], HITS),
    hit(&[13396, 13398], &[v2(0x651).of_item()], &[v2(0x651).of_item()], HITS),
    hit(&[13424], &[LEAVES.number(4)], &[LEAVES.number(16)], NEITHER),
    hit(&[13498], FRUIT, FRUIT, HITS),
    hit(&[13630], &[v2(0x68d).blink().look(Look::Film(P11, [0, 8], 7, 0., 0.22)), CHARM_SPARKS.number(8)],
        &[CHARM_SPARKS.number(16)], HITS),
    hit(&[13642], &[v2(0x691).look(Look::Film(P10, [20, 29], 7, 0.1, 0.7))],
        &[v2(0x693).look(Look::Stamp(L10, [1, 11], 1.5, [0.5, 1.3], 2))], BOTH),
    hit(&[13824, AURORASAURUS_ROYAL], &[], &[v2(0x6a6).number(8).of_item().look(Look::Aurorasaurus)], HITS),
    hit(&[13964], &[], &[v2(0).number(4).checked().every(1.).look(Look::Ghosts)], BOTH),
    hit(&[13968], &[], &[], HITS),
    hit(&[14146, 14148], &[], &[], HITS),
    hit(&[14240, 14960], MECH, MECH, BOTH),
];
impl Part {
    const fn loud(self) -> Self {
        Self { sound: true, ..self }
    }
    const fn down(self, down: f32) -> Self {
        Self { down, ..self }
    }
}
impl Hit {
    const fn alone(self, alone: [bool; 2]) -> Self {
        Self { alone, ..self }
    }
}

/// What a hit adds, and whether that is all of it.
#[derive(Debug, Default)]
pub struct Shown {
    pub emits: Vec<(Arc<Recipe>, Emit)>,
    pub older: Vec<Spawn>,
    pub alone: bool,
    /// A kind of which a hit adds only one to a tile, and which ends when the tile breaks.
    pub lasting: Option<u32>,
}

/// The item whose punch this is. `m_avroPunchType` of the classes: 237 for the hand, 241 to 248
/// for the other slots, and two with a type of their own.
pub fn puncher(player: &Player) -> Option<u16> {
    let looks = player.looks();
    let item = match player.extra.punch_type {
        239 if looks[4] == 11384 => return Some(11384),
        111 if looks[5] == 11358 => return Some(11358),
        kind => crate::clothing::own_punches::puncher(player, kind),
    };
    // Those two do not answer to the type of their slot.
    (!matches!(item, 0 | 11384 | 11358)).then_some(item)
}

/// To be shown before every other effect of the hit, and instead of them when it is `alone`.
pub fn shown(player: &Player, items: &ItemDatabase, struck: &Struck, broken: bool, rand: &mut Rand) -> Shown {
    let mut out = Shown::default();
    // An avatar disguised as a block shows no particles (`m_bNoParticles`).
    if player.extra.disguise != 0 {
        return out;
    }
    if broken && struck.foreground == 0 && struck.background == 0 || player.state[0] & 0x10000 != 0 {
        return out;
    }
    let Some((item, hit)) = puncher(player).and_then(|id| Some((id, TABLE.iter().find(|h| h.items.contains(&id))?)))
    else {
        return out;
    };
    let may = player.body.may_2019;
    let answers = match hit.when {
        When::Always => true,
        When::Plain => may & FORMS == 0,
        When::Bright => player.state[1] & 1 << 19 == 0,
        When::Form(flag) => may & flag != 0,
        When::OwnPet => player.pet.item == item && player.state[0] & 1 << 16 == 0,
    };
    // An untransformed avatar does not use the class; the others answer without showing much.
    if !answers && matches!(hit.when, When::Form(_)) {
        return out;
    }
    out.alone = hit.alone[usize::from(broken)];
    if !answers {
        return out;
    }
    let count = player.clothing_punches.count();
    let tile = if struck.foreground != 0 { struck.foreground } else { struck.background };
    out.lasting = (item == weapons::KATANA).then_some(weapons::KATANA_FIRE);
    // `HandOfTheMummyRenderObject` 1401fb8f0.
    let corner = if item == 12410 { player.clothing_punches.weapons.corner() } else { [0.; 2] };
    let colours = items.records.get(usize::from(tile) + 1).map(|seed| [seed.seed_color, seed.seed_overlay_color]);
    for &(mut part) in if broken { hit.broken } else { hit.damaged } {
        if part.kind == weapons::KATANA_FIRE {
            part.life = Some(items.records.get(usize::from(tile)).map_or(0., |i| i.reset_time as f32) + 0.5);
        }
        if item == 11818 {
            part.kind += 5 * Some(player.custom.scarf[1]).filter(|s| *s < 4).unwrap_or(0);
        }
        let fruit = count.rem_euclid(5) + 24;
        part.look = match part.look {
            Look::FruitSplash(_) => Look::FruitSplash(fruit),
            Look::FruitPieces(_) => Look::FruitPieces(fruit),
            look => look,
        };
        let variant = match part.variant {
            Variant::Fixed(n) => n,
            Variant::Item => item.into(),
            Variant::Punch => clothing::own_punches::dish(count),
        };
        // `PoppinPopsiclePickaxeRenderObject` 140116040: two cracks in turn, towards the wearer.
        let pickaxe = part.kind == PICKAXE_STAMP;
        let frames = if pickaxe { Some([9 + count.rem_euclid(2), 25]) } else { part.frames };
        let frames = if part.kind == YOYO_STAMP {
            let cells = if item == 11542 { [[30, 7], [27, 8], [31, 8]] } else { [[11, 5], [15, 5], [19, 5]] };
            Some(cells[usize::from(weapons::yoyo(player))])
        } else {
            frames
        };
        let middle = player.position[0] + player.size[0] * 0.5;
        let angle = if pickaxe { struck.at[0] - middle } else { 0. };
        let number = part.number.map(|(low, high)| if high > low + 1 { rand.int(low, high) } else { low });
        let emit = Emit {
            offset: [0., part.down],
            variant,
            delay: part.delay,
            frames,
            angle,
            sound: part.sound,
            net_id: player.net_id,
            target: if part.kind == SAM_FISHER_STAMP { struck.at } else { [0.; 2] },
            ..Emit::new(part.kind, [struck.at[0] + corner[0], struck.at[1] + corner[1]])
        };
        let scale = clothing::area_items::scale(player)[0];
        out.emits.push((Arc::new(recipe(part, number, item, colours, scale)), emit));
    }
    // The scythe's wings carry the block away.
    if let Some(block) = items.records.get(usize::from(tile)).filter(|_| broken && item == 13828 && tile != 0) {
        let sheet: Arc<str> = format!("game/{}", String::from_utf8_lossy(&block.texture)).into();
        let cell = crate::tile_visuals::icon_frame(block).map(|v| v as i32);
        let rises = Recipe {
            particle: Box::new(move |p, _, _| {
                (p.life_time, p.initial_scale, p.initial_velocity) = (3., [0.5; 2], [0., -35.]);
                curve(p, Field::Alpha, &[(0., 1.), (0.1, 0.85), (0.9, 0.4), (1., 0.)]);
                (p.texture, p.cell, p.anim_frames) = (Some(sheet.clone()), [32.; 2], vec![cell]);
            }),
            ..Recipe::new(0x6a2)
        };
        out.emits.push((Arc::new(rises), Emit::new(0x6a2, struck.at)));
    }
    let older = |kind, value| Spawn { kind, at: struck.at, add: Add { value, ..Add::default() } };
    if broken {
        match hit.older {
            Older::None => {}
            Older::Smoke => out.older.push(older(SMOKE, 2.)),
            Older::Gold => out.older.push(older(SHRAPNEL, 260.)),
            Older::TileShrapnel => out.older.push(older(SHRAPNEL, tile.into())),
        }
    }
    out
}

fn recipe(part: Part, number: Option<i32>, item: u16, colours: Option<[u32; 2]>, scale: f32) -> Recipe {
    Recipe {
        emitter: Box::new(move |vars, _| {
            if let Some(n) = number {
                vars.particles_per_emission = n;
            }
            if part.twice {
                vars.particles_per_emission *= 2;
            }
            if part.once {
                vars.particles_to_emit = 1;
            }
            if part.check {
                vars.check_particle_num_to_emit = true;
            }
            if part.endless {
                vars.inf_particles = true;
            }
            if let Some(life) = part.life {
                vars.life_time = life;
            }
            if let Some(interval) = part.interval {
                vars.emission_interval = interval;
            }
        }),
        particle: Box::new(move |p, birth, rand| match part.look {
            Look::Weapon => weapons::hit(part.kind, p, rand, item, scale),
            look => paint(look, p, birth, rand, item, colours),
        }),
        ..Recipe::new(part.kind)
    }
}

fn picture(p: &mut ParticleSettings, sheet: &'static str, cells: impl IntoIterator<Item = [i32; 2]>) {
    p.texture = Some(sheet.into());
    p.cell = if sheet.contains("_large") { [64.; 2] } else { [32.; 2] };
    p.anim_frames = cells.into_iter().collect();
}
/// Down, turned by a random angle.
fn away(rand: &mut Rand, turn: [f32; 2], speed: [f32; 2]) -> [f32; 2] {
    let (sin, cos) = rand.float(turn[0], turn[1]).to_radians().sin_cos();
    let speed = rand.float(speed[0], speed[1]);
    [-sin * speed, cos * speed]
}
fn curve(p: &mut ParticleSettings, field: Field, keys: &[(f32, f32)]) {
    p.curves.push(Curve { field, keys: keys.iter().map(|&(t, v)| (t, [v, v, 0., 0.])).collect() });
}
fn fall(p: &mut ParticleSettings) {
    (p.gravity_vector, p.use_gravity) = ([0., 100.], true);
}
fn fade(p: &mut ParticleSettings) {
    curve(p, Field::Alpha, &[(0., 1.), (1., 0.)]);
}
fn scatter(p: &mut ParticleSettings, rand: &mut Rand) {
    p.pos_offset = [rand.float(0., 16.), rand.float(0., 16.)];
}
pub(super) fn shard(p: &mut ParticleSettings, rand: &mut Rand, life: f32, scale: f32) {
    p.life_time = life;
    p.initial_velocity = away(rand, [30., 330.], [80., 200.]);
    fall(p);
    curve(p, Field::RotationRate, &[(0., 15.), (1., 5.)]);
    let (from, to) = (rand.float(0., 360.), rand.float(0., 360.));
    curve(p, Field::Angle, &[(0., from), (1., to)]);
    let small = rand.float(0.1, 0.4);
    curve(p, Field::Scale, &[(0., scale), (1., small)]);
    fade(p);
    scatter(p, rand);
}
fn spark(p: &mut ParticleSettings, rand: &mut Rand) {
    p.life_time = 1.;
    p.initial_velocity = away(rand, [0., 360.], [80., 200.]);
    fall(p);
    p.rotate_with_velocity = true;
    curve(p, Field::Scale, &[(0., 1.), (1., 0.3)]);
    fade(p);
}
fn film(first: [i32; 2], number: i32) -> impl Iterator<Item = [i32; 2]> {
    (0..number).map(move |i| [first[0] + i, first[1]])
}

fn paint(look: Look, p: &mut ParticleSettings, birth: &Birth, rand: &mut Rand, item: u16, colours: Option<[u32; 2]>) {
    match look {
        Look::None | Look::Weapon => {}
        Look::Shards(sheet, x, y, life, scale) => {
            shard(p, rand, life, scale);
            picture(p, sheet, [[rand.int(x[0], x[1]), y]]);
        }
        Look::TileShards => {
            if let Some([base, overlay]) = colours {
                let c = if rand.int(0, 4) == 0 { overlay } else { base };
                p.initial_rgb = [c >> 8, c >> 16, c >> 24].map(|v| (v & 0xff) as f32 / 255.);
            }
            shard(p, rand, 1., 0.8);
            picture(p, P10, [[rand.int(4, 7), 27]]);
        }
        Look::AddedShards => {
            shard(p, rand, 1., 1.);
            p.blending_mode = 1;
            picture(p, P11, [[rand.int(8, 11), 4]]);
        }
        Look::Sparks(sheet, x, y) => {
            spark(p, rand);
            picture(p, sheet, [[rand.int(x[0], x[1]), y]]);
        }
        Look::CountedSparks(sheet, x, y) => {
            spark(p, rand);
            picture(p, sheet, [[birth.index % 4 + x, y]]);
        }
        Look::Aurorasaurus => {
            spark(p, rand);
            let i = birth.index;
            picture(p, P11, [[i + 3 * (4 - i / 3), if item == AURORASAURUS_ROYAL { 2 } else { 1 }]]);
        }
        Look::Spinning(x, y) => {
            p.life_time = 1.;
            p.initial_velocity = away(rand, [45., 315.], [80., 200.]);
            fall(p);
            p.initial_rotation_rate = rand.float(5., 15.);
            curve(p, Field::Scale, &[(0., 1.), (1., 0.25)]);
            fade(p);
            scatter(p, rand);
            picture(p, P11, [[rand.int(x[0], x[1]), rand.int(y[0], y[1])]]);
        }
        Look::Flash(sheet, cell, life, scale, blending) => {
            p.initial_angle = rand.float(0., 360.);
            paint(Look::Stamp(sheet, cell, life, scale, blending), p, birth, rand, item, colours);
        }
        Look::Stamp(sheet, cell, life, scale, blending) => {
            (p.life_time, p.blending_mode) = (life, blending);
            curve(p, Field::Scale, &[(0., scale[0]), (1., scale[1])]);
            fade(p);
            picture(p, sheet, [cell]);
        }
        Look::Burst(sheet, cell, life) => {
            (p.life_time, p.initial_angle) = (life, rand.float(0., 360.));
            curve(p, Field::Scale, &[(0., 0.4), (1., 1.)]);
            curve(p, Field::Alpha, &[(0., 1.), (0.5, 1.), (1., 0.)]);
            picture(p, sheet, [cell]);
        }
        Look::Film(sheet, first, number, interval, life) => {
            (p.life_time, p.initial_angle) = (life, rand.float(0., 360.));
            (p.anim_loop, p.anim_frame_interval) = (false, interval);
            picture(p, sheet, film(first, number));
        }
        Look::Beast => {
            (p.life_time, p.initial_scale) = (0.4, [1.5; 2]);
            curve(p, Field::Alpha, &[(0., 1.), (0.3, 1.), (1., 0.)]);
            p.initial_angle = rand.float(0., 360.);
            p.world_pos = p.world_pos.map(|v| v + rand.float(-5., 5.));
            p.anim_frame_interval = 0.1;
            picture(p, P11, [[31, 9], [28, 9], [29, 9], [30, 9]]);
        }
        Look::Drops(sheet, x, y) => {
            p.life_time = 0.5;
            p.initial_velocity = away(rand, [0., 359.], [80., 150.]);
            fall(p);
            p.initial_scale = [rand.float(0.4, 0.8); 2];
            fade(p);
            picture(p, sheet, [[rand.int(x[0], x[1]), y]]);
        }
        Look::Ghosts => {
            p.life_time = 1.;
            p.initial_velocity = away(rand, [-45., 45.], [80., 200.]);
            curve(p, Field::RotationRate, &[(0., 15.), (1., 5.)]);
            let small = rand.float(0.1, 0.4);
            curve(p, Field::Scale, &[(0., 0.6), (1., small)]);
            fade(p);
            scatter(p, rand);
            picture(p, P11, [[8, 6]]);
        }
        Look::Flames => {
            p.life_time = 0.8;
            fade(p);
            let turn = rand.float(0., 360.);
            let (sin, cos) = turn.to_radians().sin_cos();
            let (way, speed) = ([-sin, cos], rand.float(60., 90.));
            p.initial_velocity = way.map(|v| v * speed);
            p.initial_angle = turn + 180.;
            let out = rand.float(0., 4.) + 16.;
            p.world_pos = [p.world_pos[0] + way[0] * out, p.world_pos[1] + way[1] * out];
            p.render_alignment = UPPER_CENTER;
            p.anim_frame_interval = 0.1;
            picture(p, P10, film([20, 27], 4));
        }
        Look::Cross => {
            p.life_time = 1.;
            p.world_pos = [p.world_pos[0] + rand.float(-16., 16.), p.world_pos[1] + rand.float(-16., 0.)];
            p.initial_scale = [rand.float(0.5, 1.); 2];
            p.initial_velocity = [0., -30.];
            fade(p);
            picture(p, P10, [[3, 21]]);
        }
        Look::Wings(first) => {
            (p.life_time, p.initial_scale, p.initial_velocity) = (3., [1.2; 2], [0., -35.]);
            curve(p, Field::Alpha, &[(0., 1.), (0.1, 0.85), (0.9, 0.4), (1., 0.)]);
            p.anim_frame_interval = 0.2;
            picture(p, P10, film(first, 2));
        }
        // `FruitBrigadeRenderObject::UpdatePunchSplashParticle`.
        Look::FruitSplash(row) => {
            p.world_pos = p.world_pos.map(|v| v + rand.float(-2., 2.));
            (p.life_time, p.initial_angle, p.blending_mode) = (0.55, rand.float(0., 360.), 2);
            fade(p);
            curve(p, Field::Scale, &[(0., 1.), (1., 1.2)]);
            picture(p, P10, [[19, row]]);
        }
        // `UpdatePunchSparklesParticle`.
        Look::FruitPieces(row) => {
            shard(p, rand, 1., 1.);
            p.blending_mode = 2;
            picture(p, P10, [[rand.int(16, 19), row]]);
        }
        Look::SpookyFlash => {
            let by = rand.float(-1.5, 1.5);
            p.world_pos = p.world_pos.map(|v| v + by);
            (p.life_time, p.initial_angle, p.anim_frame_interval) = (0.5, rand.float(0., 360.), 0.2);
            fade(p);
            picture(p, P11, film([22, 4], 2));
        }
        Look::SpookyDrops => {
            p.life_time = 0.5;
            curve(p, Field::Alpha, &[(0., 1.), (1., 0.3)]);
            p.world_pos = p.world_pos.map(|v| v + rand.float(-2., 2.));
            p.initial_velocity = away(rand, [0., 360.], [40., 60.]);
            p.anim_frame_interval = 0.5 / 3.;
            picture(p, P11, film([20, 5], 3));
        }
        Look::BeastFlash => {
            (p.life_time, p.blending_mode, p.initial_angle) = (0.5, 1, rand.int(0, 360) as f32);
            curve(p, Field::Alpha, &[(0., 1.), (0.75, 1.), (1., 0.)]);
            curve(p, Field::Scale, &[(0., 1.), (0.75, 1.5), (1., 1.5)]);
            picture(p, L11, [[8, 11]]);
        }
        Look::BeastSparks => {
            (p.life_time, p.blending_mode, p.initial_angle) = (0.75, 1, rand.float(-75., 75.));
            p.initial_velocity = away(rand, [30., 330.], [60., 100.]);
            fall(p);
            fade(p);
            p.initial_scale = [rand.float(0.5, 1.5); 2];
            p.anim_frame_interval = 0.1;
            picture(p, P10, film([18, 19], 3));
        }
        Look::Explosion => {
            fade(p);
            (p.life_time, p.anim_frame_interval) = (0.8, 0.1);
            picture(p, "game/particles_large9.rttex", film([3, 15], 8));
        }
        Look::Fireball => {
            p.life_time = 1.;
            fade(p);
            curve(p, Field::Scale, &[(0., 1.), (1., 0.5)]);
            p.initial_velocity = away(rand, [30., 330.], [80., 200.]);
            fall(p);
            scatter(p, rand);
            picture(p, P10, [[31, 19]]);
        }
        Look::MechBlast => {
            p.life_time = 0.5;
            fade(p);
            let (sheet, cell) =
                if item == MECH_ROBOT { ("game/particles_large12.rttex", [10, 11]) } else { (L11, [15, 7]) };
            picture(p, sheet, [cell]);
        }
        Look::MechShrapnel => {
            p.life_time = 0.3;
            p.initial_velocity = away(rand, [0., 360.], [50., 80.]);
            p.rotate_with_velocity = true;
            curve(p, Field::Alpha, &[(0., 1.), (0.5, 1.), (1., 0.)]);
            picture(p, P11, [if item == MECH_ROBOT { [26, 14] } else { [19, 26] }]);
        }
    }
}

#[cfg(test)]
#[path = "item_hits_tests.rs"]
mod tests;
