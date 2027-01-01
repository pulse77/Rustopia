// SPDX-License-Identifier: MIT
//! Crack-a-lackin Kraken: a yo-yo on a string that circles the wearer with a wave behind it, lies
//! in the hand in the air, and flies to what is struck, where a dragon comes out of the block.
//!
//! `CrackLackinKrakenRenderObject`: numbers from 5.63 (1402d47e0, 140303a50, 1402b1d40,
//! 1402fd300, 140310b0c), the order of the states from 5.43. Not compared with the running game.
//! The string is two pixels of the world wide here, two of the screen in the game.
use super::{
    aimed::relative,
    effects::{Figure, Motion, Sprite},
    hands,
};
use crate::{
    avatar::Player,
    punch_effects::{Body, bearing},
};

pub const KRAKEN: u16 = 13934;
const PARTICLES11: &str = "game/particles11.rttex";
const LARGE11: &str = "game/particles_large11.rttex";
/// Its second row of eight by two pixels is white.
const WHITE: &str = "game/gui_box_white.rttex";
pub const SHEETS: [&str; 3] = [PARTICLES11, LARGE11, WHITE];

/// The middle of the circle, and how far the yo-yo and the wave are from it.
const MIDDLE: f32 = -18.;
const YOYO: f32 = 34.;
const WAVE: f32 = 10.;
const DRAGON: [u32; 7] = [8, 9, 10, 11, 12, 13, 12];

#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Yoyo {
    #[default]
    Circling,
    Held,
    Going,
    There,
    Returning,
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Dragon {
    #[default]
    Off,
    Active,
    Ending,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct State {
    yoyo: Yoyo,
    /// Degrees of the circle.
    turn: f32,
    /// How far the yo-yo is on its way, and how much of the move is over.
    way: f32,
    moved: f32,
    aim: [f32; 2],
    /// Where the last way began, from the place in the circle; and the last distance from there.
    start: [f32; 2],
    last: [f32; 2],
    dragon: Dragon,
    frame: usize,
    step: f32,
    struck: [f32; 2],
}

fn orbit(turn: f32, radius: f32) -> [f32; 2] {
    let (sin, cos) = turn.to_radians().sin_cos();
    [radius * sin, -radius * cos]
}
/// The middle of the circle in the world.
fn centre(player: &Player) -> [f32; 2] {
    let body = Body::of(player);
    let scale = body.scale;
    let low = crate::furniture::chair_position(player);
    let [x, y] = low.unwrap_or_else(|| body.at(0., body.lift));
    [x, y + MIDDLE * scale[1]]
}
fn in_circle(player: &Player, turn: f32, radius: f32) -> [f32; 2] {
    let ([x, y], [dx, dy], scale) = (centre(player), orbit(turn, radius), Body::of(player).scale);
    [x + dx * scale[0], y + dy * scale[1]]
}

/// Whether the yo-yo is on its way back, when the arm hangs as in the circle.
pub fn returns(player: &Player) -> bool {
    player.clothing_punches.kraken.yoyo == Yoyo::Returning
}

/// One frame; `block` tells whether there is a block at a point.
pub fn update(player: &mut Player, starts: bool, dt: f32, block: impl Fn([f32; 2]) -> bool) {
    if player.looks()[5] != KRAKEN {
        player.clothing_punches.kraken = State::default();
        return;
    }
    let mut state = player.clothing_punches.kraken;
    let punching = hands::own_punch(player);
    let target = player.pose.interaction.as_ref().filter(|a| !a.build).map(|a| a.target);
    if let Some(target) = target.filter(|_| starts && punching) {
        state.punch(target, block(target));
    }
    let fighter = crate::body_effects::fighter(player) && !player.extra.seat.sitting;
    let hidden = Motion::of(player).hidden;
    state.advance(punching, player.grounded || fighter && !hidden, dt);
    if hidden {
        state.yoyo = Yoyo::Circling;
    }
    let home = in_circle(player, state.turn, YOYO);
    state.last = [0, 1].map(|i| state.start[i] + (state.aim[i] - state.start[i] - home[i]) * state.way);
    player.clothing_punches.kraken = state;
}

impl State {
    fn punch(&mut self, target: [f32; 2], block: bool) {
        (self.start, self.aim, self.way) = (self.last, target, 0.);
        let at = target.map(|v| (v + 0.5).floor());
        match (block, self.dragon) {
            (true, now) if at != self.struck || now == Dragon::Off => {
                (self.step, self.frame, self.dragon, self.struck) = (0., 0, Dragon::Active, at);
            }
            (true, _) => {}
            (false, Dragon::Off) => (self.step, self.frame) = (0., 0),
            (false, _) => self.dragon = Dragon::Ending,
        }
    }
    fn advance(&mut self, punching: bool, low: bool, dt: f32) {
        use Yoyo::*;
        match self.yoyo {
            Circling | Held if punching => (self.yoyo, self.moved) = (Going, 0.),
            Circling | Held => self.yoyo = if low { Circling } else { Held },
            There if !punching => (self.yoyo, self.start) = (Returning, [0.; 2]),
            Going if self.moved >= 1. => (self.yoyo, self.moved) = (if punching { There } else { Going }, 1.),
            Returning if punching => {
                (self.yoyo, self.moved, self.way, self.start) = (Going, 0., 0., [0.; 2]);
            }
            Returning if self.moved <= 0. => (self.yoyo, self.moved) = (Circling, 0.),
            _ => {}
        }
        let by = dt / 0.2;
        match self.yoyo {
            Circling => self.turn = (self.turn + 300. * dt) % 360.,
            Going => (self.moved, self.way) = (self.moved + by, self.way + by),
            There => self.way += by,
            Returning => (self.moved, self.way) = (self.moved - by, self.way - by),
            Held => {}
        }
        self.way = self.way.clamp(0., 1.);
        if self.dragon == Dragon::Off {
            return;
        }
        self.step += dt / 0.1;
        if self.step > 1. {
            self.step = 0.;
            if punching && self.dragon != Dragon::Ending {
                self.frame += 1;
            } else {
                self.frame = self.frame.saturating_sub(1);
            }
            match self.frame {
                7.. => self.frame = 3,
                0 => self.dragon = Dragon::Off,
                _ => {}
            }
        }
    }
}

/// The string, the wave and the yo-yo under the front arm, or the dragon in front of all.
pub fn layers(list: &str, player: &Player, fig: Figure, arm: f32) -> Vec<Sprite<'static>> {
    let state = &player.clothing_punches.kraken;
    let (body, dir) = (Body::of(player), if player.facing_left { -1. } else { 1. });
    // From the world to the place of the figure.
    let place = |at: [f32; 2]| {
        let [x, y] = relative(player, at);
        [fig.center + x * dir, fig.bottom + y]
    };
    let sprite = |asset, cell, size: u32, at| Sprite { size: [size; 2], ..Sprite::new(asset, cell, at, 1, fig.tint) };
    if list == "RenderInFront" {
        if state.dragon == Dragon::Off || fig.shadow {
            return Vec::new();
        }
        let [x, y] = place(state.struck);
        return vec![Sprite { tint: [255; 4], ..sprite(PARTICLES11, [DRAGON[state.frame], 3], 32, [x - 6., y - 19.]) }];
    }
    if list != "HandUnderFrontArm" || player.state[0] & 4 != 0 {
        return Vec::new();
    }
    let (sin, cos) = arm.to_radians().sin_cos();
    let hand = [-7. - cos - 9.5 * sin, -14. - sin + 9.5 * cos];
    let hand = [fig.center + hand[0] * dir, fig.bottom + hand[1]];
    let home = in_circle(player, state.turn, YOYO);
    let (at, angle) = match state.yoyo {
        Yoyo::Circling => (place(home), state.turn),
        Yoyo::Held => (hand, arm * dir),
        _ => (place([home[0] + state.last[0], home[1] + state.last[1]]), (fig.ms % 720) as f32 * dir),
    };
    let long = (at[0] - hand[0]).hypot(at[1] - hand[1]);
    let mut out = Vec::new();
    if long > 0.5 {
        out.push(Sprite {
            size: [8, 2],
            scale: [long / 8., 1.],
            angle: bearing(hand, at),
            tint: if fig.shadow { fig.tint } else { [0, 205, 50, 255] },
            ..sprite(WHITE, [1, 4], 8, [(at[0] + hand[0]) / 2., (at[1] + hand[1]) / 2.])
        });
    }
    if state.yoyo == Yoyo::Circling && !fig.shadow {
        let cell = [(fig.ms / 100 & 7) as u32, 9];
        let wave = sprite(LARGE11, cell, 64, place(in_circle(player, state.turn, WAVE)));
        out.push(Sprite { angle: angle - 60., scale: body.scale, tint: [255; 4], ..wave });
    }
    let pivot = [0., if state.yoyo == Yoyo::Circling { 0. } else { 1. }];
    let scale = body.scale.map(|v| v * 0.5);
    out.push(Sprite { angle, pivot, scale, ..sprite(PARTICLES11, [14, 3], 32, at) });
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRAME: f32 = 1. / 60.;
    const TARGET: [f32; 2] = [1064., 485.];
    fn wearing() -> Player {
        let mut p = crate::avatar::tests::scene().2;
        (p.size, p.position, p.facing_left) = ([20., 30.], [990., 470.], false);
        (p.clothing, p.velocity, p.grounded) = ([0; 9], [0.; 2], true);
        p.clothing[5] = KRAKEN;
        p
    }
    fn figure() -> Figure {
        Figure { center: 1000., bottom: 500., tint: [255; 4], shadow: false, ms: 0 }
    }
    fn yoyo(p: &Player) -> [f32; 2] {
        layers("HandUnderFrontArm", p, figure(), 0.).last().unwrap().anchor
    }

    #[test]
    fn the_yoyo_circles_goes_and_returns() {
        let mut state = State::default();
        // A turn takes 1.2 seconds.
        for _ in 0..36 {
            state.advance(false, true, FRAME);
        }
        assert!((state.turn - 180.).abs() < 0.1);
        state.advance(false, false, FRAME);
        assert_eq!(state.yoyo, Yoyo::Held);
        state.punch(TARGET, true);
        let mut seen = vec![];
        for n in 0..60 {
            state.advance(n < 30, true, FRAME);
            if seen.last() != Some(&state.yoyo) {
                seen.push(state.yoyo);
            }
        }
        assert_eq!(seen, [Yoyo::Going, Yoyo::There, Yoyo::Returning, Yoyo::Circling]);
    }

    #[test]
    fn the_yoyo_reaches_the_target() {
        let mut p = wearing();
        update(&mut p, false, 1e-6, |_| false);
        let [x, y] = yoyo(&p);
        assert!((x - 1000.).abs() < 0.1 && (y - 448.).abs() < 0.1, "above the wearer: {x} {y}");
        let mut state = State { yoyo: Yoyo::There, way: 1., aim: TARGET, ..State::default() };
        let home = in_circle(&p, 0., YOYO);
        state.last = [0, 1].map(|i| TARGET[i] - home[i]);
        p.clothing_punches.kraken = state;
        let [x, y] = yoyo(&p);
        assert!((x - TARGET[0]).abs() < 0.1 && (y - TARGET[1]).abs() < 0.1);
    }

    #[test]
    fn the_dragon_stays_while_its_block_is_struck() {
        let mut state = State::default();
        state.punch(TARGET, false);
        assert_eq!(state.dragon, Dragon::Off);
        state.punch(TARGET, true);
        let mut frames = vec![];
        for _ in 0..1000 {
            state.advance(true, true, 0.11);
            frames.push(state.frame);
        }
        assert_eq!(frames[..10], [1, 2, 3, 4, 5, 6, 3, 4, 5, 6]);
        for _ in 0..8 {
            state.advance(false, true, 0.11);
        }
        assert_eq!(state.dragon, Dragon::Off);
    }
}
