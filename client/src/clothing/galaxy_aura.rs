//! Galaxy Aura (9408), a class that draws itself: turning galaxies and mist that grow and fade,
//! and twenty stars that circle the wearer, half of the time behind the body.
//!
//! 5.63: constructor 1401c7b90 (sheets, sizes, stars), `RenderAura` 1402057a0, `RenderGalaxies`
//! 14021c190, `RenderInFront` 140221b50, fade 140215b90, `RenderStars` 140229710; names from 5.43.
//! Mannequins draw both passes too (140462903), but run none of the emitters. Not compared with
//! the running game; the blend mode of the sheets was not established.
//!
//! `clothing::classes` was recorded with the random numbers at their lowest value, which put all
//! stars on one spot, and has no `RenderAura` of this item, so it is not in that table.
use crate::clothing::effects::{Figure, Sprite};
use std::{
    f32::consts::{FRAC_PI_2, TAU},
    sync::LazyLock,
};

pub const ITEM: u16 = 9408;
const GALAXIES: &str = "game/io_gax.rttex";
const MIST: &str = "game/io_wav.rttex";
const STARS: &str = "game/particles4.rttex";
pub const SHEETS: [&str; 3] = [GALAXIES, MIST, STARS];

/// Milliseconds a galaxy or a mist takes to grow and fade.
const PERIOD: u64 = 6000;
/// The size of a picture at scale 1, in cells of 64 px.
const GALAXY: [f32; 2] = [102. / 64., 51. / 64.];
const CLOUD: [f32; 2] = [77. / 64., 102. / 64.];
/// Where the pictures and the middle of the orbits are, from the middle of the feet.
const MIDDLE: [f32; 2] = [0., -14.];
const ORBITS: [f32; 2] = [-2., -16.];

/// Several copies of one picture, evenly spread over the period.
struct Group {
    sheet: &'static str,
    column: u32,
    size: [f32; 2],
    /// It turns from `angle - turn` to `angle + turn` degrees.
    turn: f32,
    angle: f32,
    alpha: f32,
    grows: [f32; 2],
    copies: u32,
    phase: f32,
}
const fn mist(angle: f32, grows: [f32; 2], phase: f32) -> Group {
    Group {
        sheet: MIST,
        column: 0,
        size: CLOUD,
        turn: 30.,
        angle,
        alpha: 255.,
        grows,
        copies: 2,
        phase,
    }
}
const BEHIND: [Group; 4] = [
    Group {
        sheet: GALAXIES,
        column: 0,
        size: GALAXY,
        turn: 45.,
        angle: 30.,
        alpha: 255.,
        grows: [1., 1.2],
        copies: 3,
        phase: 0.,
    },
    Group {
        sheet: GALAXIES,
        column: 1,
        size: GALAXY,
        turn: 30.,
        angle: 30.,
        alpha: 100.,
        grows: [0.6, 0.8],
        copies: 2,
        phase: 0.,
    },
    mist(195., [0.2, 0.4], 2. / 3.),
    mist(105., [0.3, 0.6], 0.25),
];
const FRONT: [Group; 2] = [mist(285., [0.3, 0.6], 0.5), mist(15., [0.2, 0.4], 1. / 3.)];

impl Group {
    fn draw(&self, fig: Figure, out: &mut Vec<Sprite<'static>>) {
        for copy in 0..self.copies {
            let phase = copy as f32 / self.copies as f32 + self.phase;
            let t = ((fig.ms % PERIOD) as f32 / PERIOD as f32 + phase).fract();
            let fade = if t < 0.5 {
                (t * 2. * FRAC_PI_2).sin()
            } else {
                1. - ((t * 2. - 1.) * FRAC_PI_2).sin()
            };
            let grown = self.grows[0] + (self.grows[1] - self.grows[0]) * t;
            sprite(
                self.sheet,
                [self.column, 0],
                64,
                fig,
                MIDDLE,
                self.size.map(|v| v * grown),
                self.angle + self.turn * (2. * t - 1.),
                [255, 255, 255, (self.alpha * fade) as u8],
                out,
            );
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn sprite(
    asset: &'static str,
    cell: [u32; 2],
    px: u32,
    fig: Figure,
    at: [f32; 2],
    scale: [f32; 2],
    angle: f32,
    own: [u8; 4],
    out: &mut Vec<Sprite<'static>>,
) {
    let tint: [u8; 4] =
        std::array::from_fn(|i| (u16::from(fig.tint[i]) * u16::from(own[i]) / 255) as u8);
    if tint[3] == 0 {
        return;
    }
    out.push(Sprite {
        asset,
        cell,
        size: [px; 2],
        anchor: [fig.center + at[0], fig.bottom + at[1]],
        alignment: 1,
        scale,
        tint,
        angle,
        pivot: [0.; 2],
        flipped: false,
        additive: false,
    });
}

struct Star {
    orbit: [f32; 2],
    /// Milliseconds of one round, and of one turn about itself.
    period: u64,
    spin: u64,
    start: f32,
    red: u8,
    column: u32,
}
/// The original rolls these when the item is put on; here everybody has the same stars.
static ORBITING: LazyLock<Vec<Star>> = LazyLock::new(|| {
    let mut seed = u32::from(ITEM);
    // The upper end is never rolled (140d0a440).
    let mut roll = |low: u32, high: u32| {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        low + seed % (high - low)
    };
    (0..20)
        .map(|_| Star {
            red: roll(50, 255) as u8,
            period: roll(20_000, 25_000).into(),
            orbit: [roll(14, 44) as f32, roll(4, 22) as f32],
            start: roll(0, 1000) as f32 / 1000.,
            column: roll(8, 10),
            spin: roll(2000, 3000).into(),
        })
        .collect()
});

fn stars(behind: bool, fig: Figure, out: &mut Vec<Sprite<'static>>) {
    let (tilt_sin, tilt_cos) = 30_f32.to_radians().sin_cos();
    for star in ORBITING.iter() {
        let (sin, cos) =
            (((fig.ms % star.period) as f32 / star.period as f32 + star.start) * TAU).sin_cos();
        if (sin < 0.) != behind {
            continue;
        }
        let [x, y] = [cos * star.orbit[0], sin * star.orbit[1]];
        let at = [
            ORBITS[0] + x * tilt_cos - y * tilt_sin,
            ORBITS[1] + x * tilt_sin + y * tilt_cos,
        ];
        let angle = (fig.ms % star.spin) as f32 / star.spin as f32 * 360.;
        sprite(
            STARS,
            [star.column, 13],
            32,
            fig,
            at,
            [0.4 + 0.2 * sin; 2],
            angle,
            [star.red, 255, 255, 255],
            out,
        );
    }
}

/// `RenderAura`, before anything of the body. It has no shadow.
pub fn behind(fig: Figure, out: &mut Vec<Sprite<'static>>) {
    if !fig.shadow {
        BEHIND.iter().for_each(|group| group.draw(fig, out));
        stars(true, fig, out);
    }
}

/// `RenderInFront`. The shadow pass draws it once more, at the same place and in full colour.
pub fn in_front(mut fig: Figure, out: &mut Vec<Sprite<'static>>) {
    if fig.shadow {
        fig = Figure { center: fig.center + 4., bottom: fig.bottom - 4., tint: [255; 4], ..fig };
    }
    FRONT.iter().for_each(|group| group.draw(fig, out));
    stars(false, fig, out);
}

#[cfg(test)]
#[path = "galaxy_aura_tests.rs"]
mod tests;
