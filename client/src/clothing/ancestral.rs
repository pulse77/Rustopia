//! The tenth clothing value: the ancestral artifacts and the Ancient Shards.
//!
//! `OnSetClothing` carries it in the x of its last vector; the session keeps it in
//! `player.custom.other`. An artifact does up to three things: it gives one matching worn item
//! a better look (levels 2 to 4), it lets a stone circle the wearer (levels 5 and 6), and the
//! Orb of Time changes the Soul Orb held in the hand.
//!
//! 5.63 functions: `CheckForResonanceWithArtifact` 14065a320, `GetResonantItem` 140488c80,
//! robes 1400b2e10 and 1400b2f70, visors 1400b40f0 and 1400b4210, monocles 14018b000 and
//! 14018b120, whips 140072060 and 140072210, stones 1400b19b0, 1400b16b0, 1400aefb0, 1401873a0
//! and 14035c2b0, shards 1400af510 and 1400bbf40, orb pictures 140413af4. The cells, places and
//! sizes were measured by running those classes from the 5.63 memory dump, except the Soul
//! Orb's, which were read from the code. Not compared with the running game.
//!
//! `clothing::emitters` runs the sparkles every artifact gives off, with `sparkles` for the shards.

use crate::avatar::Player;
use crate::clothing::effects::{Figure, Sprite};
use crate::emotes::Rand;
use crate::particle_v2::Emit;
use std::f32::consts::TAU;

const FACE: usize = 4;
const HAND: usize = 5;
const CHEST: usize = 8;
pub const SHARDS: u16 = 9236;
const SOUL_ORB: u16 = 3124;
const THEATER_SEAT: u16 = 1604;

const CHESTS: &str = "game/player_chestitem2.rttex";
const FACES: &str = "game/player_faceitem5.rttex";
const HANDS: &str = "game/player_handitem4.rttex";
const ORBS: &str = "game/player_handitem6.rttex";
const BACKS: &str = "game/player_back2.rttex";
const PARTICLES: &str = "game/particles.rttex";
const PARTICLES2: &str = "game/particles2.rttex";
const PARTICLES4: &str = "game/particles4.rttex";
const TILES: &str = "game/tiles_page1.rttex";

fn wave(ms: u64, period: u64) -> f32 {
    ((ms % period) as f32 / period as f32 * TAU).sin()
}
fn sprite<'a>(asset: &'a str, cell: [u32; 2], anchor: [f32; 2], alignment: u8, tint: [u8; 4]) -> Sprite<'a> {
    Sprite {
        asset,
        cell,
        size: [32; 2],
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

// ---- Matching items ----

/// The artifact whose look the worn item `item` takes on next to `artifact`.
pub fn resonance(artifact: u16, item: u16) -> Option<u16> {
    Some(match (item, artifact) {
        // Totem of Wisdom and Winter Robe.
        (3236, 5126 | 5128) => 5126,
        (3236, 5130 | 5132 | 5134) => 5130,
        // Tesseract of Dimensions and Techno Visor.
        (3790, 5144 | 5146) => 5144,
        (3790, 5148 | 5150 | 5152) => 5148,
        // Seed of Life and Adventurer's Whip.
        (4778, 5162 | 5164) => 5162,
        (4778, 5166 | 5168 | 5170) => 5166,
        // Lens of Riches and Monocle.
        (310, 5180 | 5182) => 5180,
        (310, 5184 | 5186 | 5188) => 5184,
        // Orb of Time and Soul Orb.
        (SOUL_ORB, 7168 | 7170) => 7168,
        (SOUL_ORB, 7172 | 7174 | 9212) => 7172,
        _ => return None,
    })
}
fn look(player: &Player, slot: usize) -> Option<u16> {
    resonance(player.custom.other, player.looks()[slot])
}

/// Whether the ordinary picture of the item in `slot` is not drawn. The hand item is not one of
/// them: `whip` and `soul_orb` change its picture instead.
pub fn replaces(player: &Player, slot: usize) -> bool {
    matches!(slot, FACE | CHEST) && look(player, slot).is_some()
}

/// Sheet and cell of the upgraded whip, held like the ordinary one.
pub fn whip(player: &Player) -> Option<(&'static str, [u32; 2])> {
    if !matches!(look(player, HAND), Some(5162 | 5166)) {
        return None;
    }
    let punching = player.pose.interaction.as_ref().is_some_and(|a| !a.build);
    Some((HANDS, [u32::from(punching), 7]))
}

/// The floating Soul Orb next to an Orb of Time: other pictures, and from level 3 on a second
/// orb. `pictures` is the ordinary orb.
pub fn soul_orb<'a>(player: &Player, item: u16, ms: u64, mut pictures: Vec<Sprite<'a>>) -> Vec<Sprite<'a>> {
    let artifact = look(player, HAND).filter(|_| item == SOUL_ORB);
    let (Some(artifact), Some(orb)) = (artifact, pictures.first_mut()) else {
        return pictures;
    };
    let frame = (ms / 160 & 1) as u32;
    (orb.asset, orb.cell) = (ORBS, [frame, 6]);
    if artifact == 7168 {
        return pictures;
    }
    let side = if player.facing_left { -1. } else { 1. };
    let (sin, cos) = (side * player.pose.angles[1] + 90.).to_radians().sin_cos();
    let (slow, fast) = (wave(ms, 3000) * 4., wave(ms, 2753) * 4.);
    let hand = [orb.anchor[0] - slow - cos * 8., orb.anchor[1] - fast - sin * 8. + 3.];
    let mut second = *orb;
    second.anchor = [hand[0] + fast + sin * 8. - 3., hand[1] - (slow + cos * 8. - 4.)];
    orb.cell = [frame + 2, 6];
    pictures.insert(0, second);
    pictures
}

// ---- Circling stones ----

struct Stone {
    asset: &'static str,
    cell: [u32; 2],
    /// Pictures shown for 200 ms each.
    frames: u32,
    reach: f32,
    up: f32,
    size: f32,
    alignment: u8,
    alpha: u8,
    /// Degrees at the end of its way.
    turn: f32,
}
fn stone(artifact: u16) -> Option<Stone> {
    let plain = Stone {
        asset: PARTICLES,
        cell: [9, 13],
        frames: 1,
        reach: 24.,
        up: 26.,
        size: 0.4,
        alignment: 2,
        alpha: 255,
        turn: 0.,
    };
    Some(match artifact {
        5132 | 5134 => Stone { alpha: 225, ..plain },
        5150 | 5152 => {
            Stone { cell: [12, 13], reach: 20., up: 32., size: 0.5, alignment: 1, turn: 45., ..plain }
        }
        5168 | 5170 => Stone { cell: [10, 13], frames: 2, up: 16., size: 0.75, ..plain },
        5186 | 5188 => Stone { asset: TILES, cell: [24, 1], reach: 20., up: 24., size: 0.25, ..plain },
        7174 | 9212 => Stone { asset: PARTICLES2, cell: [5, 5], alpha: 225, ..plain },
        _ => return None,
    })
}
/// Where a circling thing is: from -1 to 1 across, whether it is in front of the wearer, and
/// how much larger than its middle size.
fn circle(ms: u64, period: u64, swell: f32) -> (f32, bool, f32) {
    let at = wave(ms, period);
    let turn = ms % period * 4;
    let front = turn <= period || turn > period * 3;
    let grow = (1. - at * at) * swell;
    (at, front, if front { 1. + grow } else { 1. - grow })
}
fn circling<'a>(player: &Player, fig: Figure, front: bool) -> Option<Sprite<'a>> {
    let stone = stone(player.custom.other)?;
    let (at, in_front, size) = circle(fig.ms, 2000, 0.25);
    if in_front != front || fig.tint[3] <= 0xe0 {
        return None;
    }
    let mut root = [fig.center, fig.bottom];
    let seat = &player.extra.seat;
    if seat.sitting {
        let middle = (player.position[0] + player.size[0] * 0.5).floor();
        root[0] += seat.tile[0] as f32 * 32. + 16. - middle;
        root[1] -= if seat.item == THEATER_SEAT { 4. } else { 8. };
    }
    let cell = [stone.cell[0] + (fig.ms / 200 % u64::from(stone.frames)) as u32, stone.cell[1]];
    let anchor = [root[0] + at * stone.reach, root[1] - stone.up];
    let mut s = sprite(stone.asset, cell, anchor, stone.alignment, [255, 255, 255, stone.alpha]);
    s.scale = [stone.size * size; 2];
    s.angle = at * stone.turn;
    Some(s)
}

// ---- Ancient Shards ----

/// `CalculateRainbowShift` 1403fd390 for an effect time of `time` ms.
pub fn rainbow(time: f32, ms: u64) -> [u8; 4] {
    let hue = ((ms % 18_000) as f32 * 0.02 * time * 0.005).rem_euclid(360.);
    crate::tile_visuals::rainbow_color(0, 0, std::time::Duration::from_secs_f32(hue / 20.))
}
/// Kind 0x135: each picture of the shards has a chance to give one off every frame it is drawn
/// (5.63 1400af510 and 1400bbf40). `feet` is the wearer's `center` and `bottom`.
pub fn sparkles(feet: [f32; 2], ms: u64, rand: &mut Rand) -> Vec<Emit> {
    let mut all = Vec::new();
    let mut give = |anchor: [f32; 2], reach: [f32; 2], angle, tint: [u8; 4], rand: &mut Rand| {
        let at = [0, 1].map(|i| anchor[i] + rand.float(-reach[i], reach[i]));
        let tint = [tint[0], tint[1], tint[2]].map(|v| f32::from(v) / 255.);
        // 180 puts it behind the wearer.
        all.push(Emit { angle, tint, ..Emit::new(0x135, at) });
    };
    if rand.int(0, 16) == 0 {
        give(big_shard(feet, ms), [4.; 2], 0., rainbow(2000., ms), rand);
    }
    let (at, front, _) = circle(ms, 3000, 0.5);
    for (side, time) in SMALL {
        if rand.int(0, 6) == 0 {
            let [x, y] = small_shard(feet, side * at, at);
            give([x, y - 6.], [1.; 2], if front { 0. } else { 180. }, rainbow(time, ms), rand);
        }
    }
    all
}
/// The two that circle: to which side, and the time of their rainbow.
const SMALL: [(f32, f32); 2] = [(1., 1500.), (-1., 2500.)];
fn big_shard([center, bottom]: [f32; 2], ms: u64) -> [f32; 2] {
    [center + wave(ms, 1800) * 2., bottom - 46. - wave(ms, 1000) * 4.]
}
fn small_shard([center, bottom]: [f32; 2], across: f32, at: f32) -> [f32; 2] {
    [center + across * 20., bottom - 6. + at * 5.]
}
fn shards<'a>(player: &Player, fig: Figure, front: bool) -> Vec<Sprite<'a>> {
    let ghost = player.state[0] & 1 << 16 != 0;
    if player.custom.other != SHARDS || ghost {
        return Vec::new();
    }
    let ms = fig.ms;
    let frame = (ms / 200 % 6) as u32;
    let mut all = Vec::new();
    if !front {
        let mut big = sprite(PARTICLES4, [6 + frame, 11], big_shard([fig.center, fig.bottom], ms), 1, rainbow(2000., ms));
        big.flipped = player.facing_left;
        all.push(big);
    }
    let (at, in_front, size) = circle(ms, 3000, 0.5);
    if in_front == front {
        for (side, time) in SMALL {
            let anchor = small_shard([fig.center, fig.bottom], side * at, at);
            let mut small = sprite(PARTICLES4, [frame, 11], anchor, 2, rainbow(time, ms));
            small.scale = [size * 0.5; 2];
            all.push(small);
        }
    }
    all
}

// ---- Drawing ----

/// What the tenth item draws in `list`, one of the renderer's lists.
pub fn layers<'a>(list: &str, player: &Player, fig: Figure) -> Vec<Sprite<'a>> {
    if player.custom.other == 0 {
        return Vec::new();
    }
    let step = (fig.ms / 200 & 1) as u32;
    let worn = |asset: &'a str, cell, shift: [f32; 2]| {
        let mut s = sprite(asset, cell, [fig.center + shift[0], fig.bottom + shift[1]], 2, fig.tint);
        s.flipped = player.facing_left;
        s
    };
    let in_bed = crate::furniture::sleeping_on_bed(player);
    match list {
        "RenderChestItem" => match look(player, CHEST) {
            Some(5126) => vec![worn(CHESTS, [3 + step, 0], [0.; 2])],
            Some(5130) => vec![worn(CHESTS, [5 + step, 0], [0.; 2])],
            _ => Vec::new(),
        },
        "RenderFaceItem" => {
            let cell = match look(player, FACE) {
                Some(5144) => [2, 1],
                Some(5148) if fig.ms / 300 & 1 == 1 => [0, 2],
                Some(5148) => [3, 1],
                Some(5180) => [1, 2],
                Some(5184) => [2 + step, 2],
                _ => return Vec::new(),
            };
            vec![worn(FACES, cell, player.pose.head)]
        }
        "RenderBehind" | "RenderInFront" if !in_bed => {
            let front = list == "RenderInFront";
            let mut all = Vec::new();
            let vine = !front && look(player, HAND) == Some(5166) && !crate::body_effects::fighter(player);
            if vine {
                all.push(worn(BACKS, [step, 4], [0.; 2]));
            }
            if !fig.shadow {
                all.extend(circling(player, fig, front));
                all.extend(shards(player, fig, front));
            }
            all
        }
        _ => Vec::new(),
    }
}

/// The sheets the tenth item `id` needs.
pub fn sheets(id: u16) -> &'static [&'static str] {
    match id {
        5126 | 5128 | 5130 => &[CHESTS],
        5132 | 5134 => &[CHESTS, PARTICLES],
        5144 | 5146 | 5148 | 5180 | 5182 | 5184 => &[FACES],
        5150 | 5152 => &[FACES, PARTICLES],
        5162 | 5164 => &[HANDS],
        5166 => &[HANDS, BACKS],
        5168 | 5170 => &[HANDS, BACKS, PARTICLES],
        5186 | 5188 => &[FACES, TILES],
        7168 | 7170 | 7172 => &[ORBS],
        7174 | 9212 => &[ORBS, PARTICLES2],
        SHARDS => &[PARTICLES4],
        _ => &[],
    }
}

#[cfg(test)]
#[path = "ancestral_tests.rs"]
mod tests;
