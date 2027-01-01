//! Things that circle the wearer of some auras, charms and hats: for half of the round they are
//! drawn before the body, for the other half after it, and they are smaller at the back.
//!
//! 5.43 `ShamrockShieldsRenderObject::RenderShamrockOrbit`, `PineappleChakramRenderObject::
//! DrawRing`, `EnchantedCharmRenderObject::DrawOrb`, `CrystalAuraRenderObject::CrystalsRender`,
//! `PlanetarySovereignRenderObject::RenderCrystal`, `CauldronOfDagdaRenderObject::RenderCauldron`.
//! The numbers were checked against the draws of the 5.63 classes, run from the memory image.
//! Here the rounds follow the clock; in the original those of the shamrocks, the chakram and the
//! Soulbinder start when the item is put on.
//!
//! Missing: the Soulbinder's orbs fly to a punched tile, and the cauldron circles four times as
//! fast while punching.
use crate::clothing::effects::{Figure, Motion, Sprite};
use std::f32::consts::TAU;

/// A round: its milliseconds, and how far ahead of the clock it is.
type Round = (i64, i64);

struct Orb {
    id: u16,
    sheet: &'static str,
    /// The first cell, how many there are in the row and how long each stays.
    cell: [u32; 2],
    cells: u64,
    step: u64,
    /// From the middle of the feet.
    middle: [f32; 2],
    reach: [f32; 2],
    rounds: [Round; 2],
    /// The one of the depth, and so of the size.
    depth: Round,
    size: [f32; 2],
    /// It stays on whole pixels and changes its colour like a rainbow.
    crystal: bool,
}

const fn shamrock(reach: f32, y: f32, start: i64) -> Orb {
    Orb {
        id: 11714,
        sheet: "game/particles9.rttex",
        cell: [18, 10],
        cells: 8,
        step: 100,
        middle: [0., y],
        reach: [reach, 0.],
        rounds: [(2500, 0); 2],
        depth: (2500, start),
        size: [0.4, 0.95],
        crystal: false,
    }
}
const fn ring(column: u32, y: f32, reach: [f32; 2], start: i64, size: [f32; 2]) -> Orb {
    Orb {
        id: 10886,
        sheet: "game/particles7.rttex",
        cell: [column, 11],
        cells: 4,
        step: 200,
        middle: [0., y],
        reach,
        rounds: [(2500, start); 2],
        depth: (2500, start),
        size,
        crystal: false,
    }
}
const fn soul(row: u32, y: f32, reach: [f32; 2], start: i64) -> Orb {
    Orb {
        id: 13632,
        sheet: "game/particles11.rttex",
        cell: [0, row],
        cells: 7,
        step: 200,
        middle: [0., y],
        reach,
        rounds: [(2500, start); 2],
        depth: (2500, start),
        size: [0.3, 0.5],
        crystal: false,
    }
}
const fn crystal(id: u16, sheet: &'static str, cell: [u32; 2], reach: f32) -> Orb {
    Orb {
        id,
        sheet,
        cell,
        cells: 4,
        step: 200,
        middle: [0., -16.],
        reach: [reach, 12.],
        rounds: [(2400, -600), (4000, -1000)],
        depth: (2400, -600),
        size: [0.5, 1.],
        crystal: true,
    }
}

static ORBS: &[Orb] = &[
    crystal(9712, "game/particles5.rttex", [0, 3], 20.),
    crystal(9712, "game/particles5.rttex", [0, 3], -20.),
    crystal(10496, "game/particles6.rttex", [7, 11], -20.),
    ring(4, -16., [30., 7.], 0, [0.3, 0.75]),
    ring(0, -4., [38., 0.], 100, [0.5, 0.9]),
    ring(0, -26., [22., 1.], -100, [0.5, 0.9]),
    shamrock(24., -28., 0),
    shamrock(-24., -4., -1000),
    Orb {
        id: 11724,
        sheet: "game/particles9.rttex",
        cell: [16, 10],
        cells: 1,
        step: 1,
        middle: [0., -16.],
        reach: [20., 12.],
        rounds: [(6000, -1500), (4000, -1000)],
        depth: (6000, -1500),
        size: [0.5, 0.9],
        crystal: false,
    },
    soul(7, -38., [30., 3.], -1500),
    soul(6, -30., [26., 0.], 0),
    soul(7, -14., [28., -6.], -1300),
];

fn turn((period, start): Round, ms: u64) -> f32 {
    (ms as i64 + start).rem_euclid(period) as f32 / period as f32 * TAU
}

const AURA_GLOW: &str = "game/st_caura.rttex";

/// Crystal Aura's three glows, which grow for 3 seconds and fade. The original rolls one of two
/// pictures for each; here they take turns.
fn glows(fig: Figure, out: &mut Vec<Sprite<'static>>) {
    for nth in 0..3 {
        let ms = fig.ms + nth * 1000;
        let t = (ms % 3000) as f32 / 3000.;
        let column = ((ms / 3000 + nth) % 2) as u32;
        push(AURA_GLOW, [column, 0], 64, fig, [0., -18.], 1.75 * t, [1., 1., 1., 1. - t], out);
    }
}

#[allow(clippy::too_many_arguments)]
fn push(
    asset: &'static str,
    cell: [u32; 2],
    px: u32,
    fig: Figure,
    at: [f32; 2],
    scale: f32,
    own: [f32; 4],
    out: &mut Vec<Sprite<'static>>,
) {
    out.push(Sprite {
        asset,
        cell,
        size: [px; 2],
        anchor: [fig.center + at[0], fig.bottom + at[1]],
        alignment: 1,
        scale: [scale; 2],
        tint: std::array::from_fn(|i| (f32::from(fig.tint[i]) * own[i]) as u8),
        angle: 0.,
        pivot: [0.; 2],
        flipped: false,
        additive: false,
    });
}

/// What item `id` has behind the wearer, or in front. None of it has a shadow.
pub fn draw(id: u16, behind: bool, motion: Motion, fig: Figure, out: &mut Vec<Sprite<'static>>) {
    if fig.shadow || id == 0 {
        return;
    }
    if id == 9712 && behind {
        glows(fig, out);
    }
    for orb in ORBS.iter().filter(|orb| orb.id == id) {
        let depth = turn(orb.depth, fig.ms).sin();
        if (depth < 0.) != behind {
            continue;
        }
        let mut at = [0, 1].map(|i| orb.middle[i] - orb.reach[i] * turn(orb.rounds[i], fig.ms).cos());
        let mut own = [1.; 4];
        if orb.crystal {
            at = at.map(f32::trunc);
            own = crate::clothing::ancestral::rainbow(600., fig.ms).map(|v| f32::from(v) / 255.);
        }
        let size = orb.size[0] + (orb.size[1] - orb.size[0]) * (depth + 1.) / 2.;
        let cell = [orb.cell[0] + (fig.ms / orb.step % orb.cells) as u32, orb.cell[1]];
        push(orb.sheet, cell, 32, fig, at, size, own, out);
    }
    if id == 13632 && !behind {
        book(motion, fig, out);
    }
}

/// The Soulbinder's book floats in front of the wearer.
fn book(motion: Motion, fig: Figure, out: &mut Vec<Sprite<'static>>) {
    let side = if motion.left { -1. } else { 1. };
    let sway = if motion.velocity[0] == 0. { [2., 2.] } else { [0., 1.] };
    let at = [
        16. * side - sway[0] * turn((2800, 0), fig.ms).sin(),
        -10. - sway[1] * turn((2000, 0), fig.ms).sin(),
    ];
    let cell = [(fig.ms / 200 % 8) as u32, 3];
    push("game/particles11.rttex", cell, 32, fig, at, 0.75, [1.; 4], out);
}

/// The sheets of item `id`.
pub fn sheets(id: u16) -> impl Iterator<Item = &'static str> {
    let glow = (id == 9712).then_some(AURA_GLOW);
    ORBS.iter().filter(move |orb| orb.id == id).map(|orb| orb.sheet).chain(glow)
}

#[cfg(test)]
#[path = "orbits_tests.rs"]
mod tests;
