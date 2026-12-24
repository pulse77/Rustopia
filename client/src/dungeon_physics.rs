//! How the local avatar moves in a dungeon. The server runs the same simulation, so this keeps
//! its order, its constants and its whole-pixel moves; ordinary movement stays in `avatar.rs`.
//!
//! 5.63: constants `140525fd0`, jump `1404ebc20`, walk `1404ebda0`, gliding `1404ed270`, move
//! `1404f03d0`, drag `1404f09a0`, forces `1404ee780`, physics `1404f0dd0`, collision `1404ee910`,
//! tiles `1404efbf0`, fire `1404efa10`, bumpers `1404ef780`, death `1404e74b0`. The order inside
//! one step (`1404ec170`) was read in 5.43 (`140b5c4c0`).
use crate::{
    avatar::{CollisionQuery, blocked, floor_tile},
    dungeon::PlayerState,
    items::ItemDatabase,
    world::World,
};

/// Seconds in a step.
const DT: f32 = 0.033;
const MASS: f32 = 1.7;
const DRAG: [f32; 2] = [10., 0.1];
const JUMP: f32 = 6300.;
const TERMINAL: f32 = 400.;
const MAX_JUMPS: u32 = 1;
/// The block that throws a jumping avatar along (5.63 0x4072).
const BOOST_TILE: u16 = 0x4072;
/// Longest move of one step in pixels. The speeds above never reach it.
const MAX_MOVE: f32 = 256.;

/// The keys of one input.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Keys {
    pub left: bool,
    pub right: bool,
    pub jump: bool,
    pub down: bool,
}
impl Keys {
    pub fn bits(self) -> u8 {
        [self.left, self.right, self.jump, self.down].iter().rev().fold(0, |bits, &key| bits << 1 | u8::from(key))
    }
}

/// What the body moves through and what it wears.
#[derive(Clone, Copy, Debug)]
pub struct Scene<'a> {
    pub world: &'a World,
    pub items: &'a ItemDatabase,
    pub user_id: Option<i32>,
    pub size: [f32; 2],
    /// Highest running speed and gravity.
    pub pace: [f32; 2],
    pub clothes: [u16; 9],
    /// Bit 0 of the avatar's state.
    pub ghost: bool,
    /// Bit 18 of its second state word.
    pub slow_fall: bool,
}

/// What a step did that can be seen or that the server must hear.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Touch {
    Jump,
    /// Fire, lava, acid or thorns.
    Hurt,
    /// The tile that threw the avatar.
    Bounce(usize),
    /// A checkpoint not used before.
    Checkpoint(usize),
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Body {
    /// Middle of the box.
    pub at: [f32; 2],
    pub velocity: [f32; 2],
    pub left: bool,
    pub grounded: bool,
    /// Hand item (0x40000), back item (0x80000), jump (0x80) and double jump (0x4000000).
    pub flags: u32,
    on_ice: bool,
    in_water: bool,
    ground_speed: f32,
    /// Force and the seconds it still acts.
    forces: Vec<([f32; 2], f32)>,
    jumps: u32,
    /// Seconds the jump key has been held.
    up: f32,
    /// Seconds without control after a tile's push.
    cooldown: f32,
    boosting: bool,
    boost: f32,
    /// The boost of the tile the avatar is in: -1, 0 or 1.
    boost_tile: f32,
    checkpoint: Option<usize>,
    /// Seconds without input after a deadly tile, and without a second death.
    stunned: f32,
    immune: f32,
}

impl Body {
    pub fn new(at: [f32; 2], left: bool) -> Self {
        Self { at, left, ..Self::default() }
    }
    fn direction(&self) -> f32 {
        if self.left { -1. } else { 1. }
    }
    /// True for a step the avatar sits out. 5.63 only shows that both times are set by
    /// `1404e74b0` and tested; that they run down with the steps is an inference.
    pub fn rest(&mut self) -> bool {
        let resting = self.stunned > 0.;
        self.stunned = (self.stunned - DT).max(0.);
        self.immune = (self.immune - DT).max(0.);
        resting
    }
    /// `140abd7b0`: takes over the server's state.
    pub fn restore(&mut self, state: &PlayerState) {
        self.at = state.at.map(f32::from);
        self.velocity = state.velocity.map(f32::from);
        self.left = state.flags & 0x10 != 0;
        self.grounded = state.flags & 0x20 != 0;
        self.on_ice = state.flags & 0x20000 != 0;
        self.up = f32::from(state.jump) / 255.;
        self.jumps = state.jumps.into();
        self.cooldown = f32::from(state.cooldown) / 255.;
    }

    pub fn step(&mut self, keys: Keys, scene: &Scene, walls: &[[f32; 4]], touched: &mut Vec<Touch>) {
        self.flags = 0;
        let (slick, grip) = crate::avatar::swimming::traction(scene.items, &scene.clothes);
        let slick = slick && !grip;
        if self.cooldown <= 0. {
            self.jump(keys.jump, scene, touched);
        }
        self.walk(keys, scene, slick);
        let mut gravity = scene.pace[1];
        if keys.jump && scene.slow_fall && self.velocity[1] > 0. {
            gravity = scene.pace[1] * 0.3;
        }
        if keys.jump && !self.grounded && self.velocity[1] > 0. {
            let glide = glider(&scene.clothes);
            if glide != 0 {
                gravity = scene.pace[1] * 0.3;
                self.flags |= glide;
            }
        }
        self.travel(keys, scene, walls, slick, touched);
        self.settle(scene, walls, slick, gravity);
    }
    fn jump(&mut self, held: bool, scene: &Scene, touched: &mut Vec<Touch>) {
        if !held || !(scene.ghost || self.in_water || self.jumps <= MAX_JUMPS) {
            self.up = 0.;
            if self.grounded {
                self.jumps = 0;
            }
            return;
        }
        if self.up <= 0.01 {
            let first = self.jumps == 0;
            if first || scene.ghost {
                self.flags |= 0x80;
                touched.push(Touch::Jump);
            } else {
                self.flags |= 0x400_0000;
            }
            if first && self.boost_tile != 0. && !scene.ghost {
                (self.boosting, self.boost) = (true, self.boost_tile);
                self.velocity[0] = scene.pace[0] * self.boost * 1.5;
            }
            self.jumps = self.jumps.saturating_add(1);
            if self.jumps <= MAX_JUMPS || scene.ghost {
                self.velocity[1] = 0.;
            }
        }
        if self.up < 0.1 {
            self.forces.push(([0., -JUMP * if self.boosting { 1.5 } else { 1. }], 0.));
        }
        self.up += DT;
    }
    fn walk(&mut self, keys: Keys, scene: &Scene, slick: bool) {
        if keys.left == keys.right {
            return;
        }
        self.left = keys.left;
        let direction = self.direction();
        let limit = scene.pace[0] * if self.boosting && self.boost * direction > 0. { 1.5 } else { 1. };
        let speed = self.velocity[0].abs();
        let turning = self.boosting && self.velocity[0] * direction <= 0.;
        if self.cooldown <= 0. && limit > 0. && (speed <= limit || turning) {
            let grip = if self.on_ice || slick { 5. } else { 26. };
            let share = (speed / limit).clamp(0., 1.).powf(0.3).max(0.05);
            self.forces.push(([share * grip * scene.pace[0] * direction, 0.], 0.));
        }
    }
    /// The first call of a step takes only the forces of an instant, the second all others.
    fn push(&mut self, instant: bool) {
        let velocity = &mut self.velocity;
        self.forces.retain_mut(|(force, left)| {
            if instant && left.abs() > 0.0001 {
                return true;
            }
            for axis in 0..2 {
                velocity[axis] += force[axis] / MASS * DT;
            }
            *left -= DT;
            *left >= 0.
        });
    }
    fn drag(&self, slick: bool) -> [f32; 2] {
        let [mut x, mut y] = DRAG;
        if self.in_water {
            (x, y) = (x * 1.4, y * 20.);
        } else if self.on_ice || slick {
            x *= 0.01;
        }
        if self.boosting && self.boost * self.velocity[0] > 0. {
            x *= 0.75;
        }
        [x, y]
    }
    fn travel(&mut self, keys: Keys, scene: &Scene, walls: &[[f32; 4]], slick: bool, touched: &mut Vec<Touch>) {
        self.push(true);
        self.in_water = false;
        let drag = self.drag(slick);
        let [vx, vy] = self.velocity;
        let ground = if scene.ghost { 0. } else { self.ground_speed };
        let ahead = [(vx - vx * drag[0] * DT + ground) * DT, (vy - vy * drag[1] * DT) * DT];
        let half = scene.size.map(|v| v * 0.5);
        let from = [self.at[0] - half[0], self.at[1] - half[1]];
        let (to, hits) = self.sweep(from, ahead, keys, scene, walls);
        self.at = [to[0] + half[0], to[1] + half[1]];
        if !scene.ghost {
            self.touch_tiles(from, ahead, scene, touched);
            self.pass_tiles(to, scene, touched);
            if hits[0] {
                if (self.on_ice || slick) && self.grounded {
                    self.velocity[0] = -self.velocity[0];
                } else if !keys.left && !keys.right {
                    self.velocity[0] = 0.;
                }
            }
        }
        if hits[1] && self.velocity[1] > 0. {
            self.velocity[1] = 0.;
        }
        if !keys.jump && self.velocity[1] < 0. && (scene.ghost || self.cooldown < 0.) {
            self.velocity[1] = 0.;
        }
        self.cooldown -= DT;
        self.push(false);
    }
    /// `CheckMove`: whole pixels, sideways first. The rest of a pixel is lost.
    fn sweep(
        &self,
        from: [f32; 2],
        ahead: [f32; 2],
        keys: Keys,
        scene: &Scene,
        walls: &[[f32; 4]],
    ) -> ([f32; 2], [bool; 2]) {
        let (mut at, mut hits) = (from, [false; 2]);
        let limit = [scene.world.width, scene.world.height].map(|v| v as f32 * 32.);
        for axis in 0..2 {
            let steps = (ahead[axis] + 0.5).floor().clamp(-MAX_MOVE, MAX_MOVE) as i32;
            let mut offset = [0.; 2];
            offset[axis] = steps.signum() as f32;
            if scene.ghost && axis == 0 {
                // A ghost passes everything sideways and stops only on a floor (5.43 `140b5d600`).
                at[0] += steps as f32;
                continue;
            }
            for _ in 0..steps.abs() {
                let next = at[axis] + offset[axis];
                if next.trunc() < 0. || next.trunc() + scene.size[axis] > limit[axis] {
                    break;
                }
                let solid = if scene.ghost && (steps < 0 || keys.down) {
                    false
                } else {
                    let query = CollisionQuery::Sweep(axis);
                    blocked(scene.world, scene.items, at, scene.size, offset, query, scene.user_id).unwrap_or(true)
                };
                if solid || !scene.ghost && self.meets(at, offset, scene, walls) {
                    hits[axis] = true;
                    break;
                }
                at[axis] = next;
            }
        }
        (at, hits)
    }
    /// The solid NPCs within 64 pixels, seen by the box moved on by a twentieth of its size.
    fn meets(&self, at: [f32; 2], ahead: [f32; 2], scene: &Scene, walls: &[[f32; 4]]) -> bool {
        let size = scene.size;
        let p = [0, 1].map(|i| at[i] + ahead[i] * size[i] * 0.05);
        walls.iter().any(|&[x, y, w, h]| {
            let middle = [x + w * 0.5, y + h * 0.5];
            (middle[0] - self.at[0]).hypot(middle[1] - self.at[1]) <= 64.
                && p[0] < x + w
                && x < p[0] + size[0]
                && p[1] < y + h
                && y < p[1] + size[1]
        })
    }
    /// `PlayerPhysicsSystem::Update`: the floor, gravity, drag and the speed limits.
    fn settle(&mut self, scene: &Scene, walls: &[[f32; 4]], slick: bool, gravity: f32) {
        let half = scene.size.map(|v| v * 0.5);
        let at = [self.at[0] - half[0], self.at[1] - half[1]];
        let floor = match floor_tile(scene.world, scene.items, at, scene.size, scene.user_id) {
            Ok(Some((index, through))) => {
                let top = (index / scene.world.width as usize) as f32 * 32.;
                !through || at[1].trunc() + scene.size[1].trunc() == top
            }
            _ => false,
        };
        self.grounded = (floor || self.meets(at, [0., 1.], scene, walls)) && !(scene.ghost && self.velocity[1] < -0.5);
        if self.grounded && self.velocity[1] >= 0. {
            self.boosting = false;
        }
        let mut drag = self.drag(slick);
        if self.cooldown >= 0. {
            drag[0] *= 0.025;
        }
        self.velocity[1] += gravity * DT;
        for axis in 0..2 {
            self.velocity[axis] -= self.velocity[axis] * drag[axis] * DT;
        }
        let boost = if self.boosting { 1.5 } else { 1. };
        if self.cooldown < 0. {
            let side = |sign: f32| scene.pace[0] * if self.boosting && self.boost * sign > 0. { 1.5 } else { 1. };
            self.velocity[0] = self.velocity[0].max(-side(-1.)).min(side(1.));
            self.velocity[1] = self.velocity[1].max(-boost * TERMINAL);
        }
        self.velocity[1] = self.velocity[1].min(TERMINAL * if self.in_water { 0.4 } else { 1. });
    }

    // ------------------------------------------------------------ tiles

    /// `1404f0170`: the tiles the whole move would reach, sideways and then up or down, until
    /// one of them ends the pass.
    fn touch_tiles(&mut self, from: [f32; 2], ahead: [f32; 2], scene: &Scene, touched: &mut Vec<Touch>) {
        self.ground_speed = 0.;
        // Standing still looks one pixel down.
        let down = if ahead[1] == 0. && self.grounded { 1. } else { ahead[1] };
        for (vertical, at) in [(false, [from[0] + ahead[0], from[1]]), (true, [from[0], from[1] + down])] {
            let size = [scene.world.width, scene.world.height].map(|v| v as i32);
            let first = at.map(|v| ((v / 32.).floor() as i32).max(0));
            let end = [0, 1].map(|i| (((at[i] + scene.size[i]) / 32.).ceil() as i32).min(size[i]));
            'tiles: for x in first[0]..end[0] {
                for y in first[1]..end[1] {
                    if !self.touch(y as usize * size[0] as usize + x as usize, vertical, scene, touched) {
                        break 'tiles;
                    }
                }
            }
        }
    }
    /// `1404efbf0`. False ends the pass.
    fn touch(&mut self, index: usize, vertical: bool, scene: &Scene, touched: &mut Vec<Touch>) -> bool {
        let tile = &scene.world.tiles[index];
        let Some(item) = scene.items.records.get(usize::from(tile.foreground)) else { return true };
        let fire = tile.flags & crate::tile_visuals::FIRE != 0;
        if tile.foreground == 0 && !fire {
            return true;
        }
        self.on_ice = vertical && item.action == 29 || tile.foreground == 5602;
        let active = tile.flags & 0x40 != 0;
        let trap = item.extension_v9.is_some_and(|words| words[0] & 0x8000 != 0);
        if item.action == 6 || active && (trap || item.action == 45) {
            if self.stunned <= 0. && self.immune <= 0. {
                (self.stunned, self.immune) = (1., 3.);
            }
            return true;
        }
        if fire || matches!(item.action, 16 | 25 | 136) || active && matches!(item.action, 70 | 126) {
            return self.burn(vertical, touched);
        }
        if item.action == 24 {
            return self.bounce(index, vertical, scene, touched);
        }
        if !vertical {
            return true;
        }
        if matches!(item.action, 7 | 108) || active && tile.foreground == crate::avatar::STEAM_LAUNCHER {
            if self.cooldown <= 0. {
                touched.push(Touch::Bounce(index));
                if self.velocity[1] < 0. {
                    return true;
                }
                self.cooldown = 0.1;
                self.forces.push(([0., -15000.], 0.1));
            }
            return false;
        }
        if item.action == 144 {
            if self.grounded {
                self.ground_speed = if tile.flags & 0x20 != 0 { -150. } else { 150. };
            }
            return false;
        }
        true
    }
    fn burn(&mut self, vertical: bool, touched: &mut Vec<Touch>) -> bool {
        if self.cooldown > 0. {
            return true;
        }
        touched.push(Touch::Hurt);
        self.cooldown = 0.1;
        let force = if vertical {
            [25000. * self.direction(), -11000.]
        } else {
            let back = -self.velocity[0] * 5.;
            [if back >= 0. { back.max(25000.) } else { back.min(-25000.) }, 0.]
        };
        self.forces.push((force, 0.15));
        false
    }
    fn bounce(&mut self, index: usize, vertical: bool, scene: &Scene, touched: &mut Vec<Touch>) -> bool {
        if self.cooldown > 0.15 {
            return true;
        }
        let width = scene.world.width as usize;
        let middle = [index % width, index / width].map(|v| v as f32 * 32. + 16.);
        let (sin, cos) = (self.at[1] - middle[1]).atan2(self.at[0] - middle[0]).sin_cos();
        self.cooldown = 0.2;
        self.forces.push((if vertical { [cos * 30000., sin * 5000.] } else { [cos * 20000., 0.] }, 0.05));
        touched.push(Touch::Bounce(index));
        false
    }
    /// The tiles the avatar is in: a boost, a checkpoint and water.
    fn pass_tiles(&mut self, corner: [f32; 2], scene: &Scene, touched: &mut Vec<Touch>) {
        let world = scene.world;
        let tile = |at: [f32; 2]| {
            let [x, y] = at.map(|v| (v / 32.).floor() as i64);
            let inside = x >= 0 && y >= 0 && x < i64::from(world.width) && y < i64::from(world.height);
            inside.then(|| y as usize * world.width as usize + x as usize)
        };
        let boost = tile(self.at).map(|i| &world.tiles[i]).filter(|t| t.foreground == BOOST_TILE);
        self.boost_tile = boost.map_or(0., |t| if t.flags & 0x20 != 0 { -1. } else { 1. });
        let Some(index) = tile(corner) else { return };
        let here = &world.tiles[index];
        self.in_water = here.flags & 0x400 != 0;
        let action = scene.items.records.get(usize::from(here.foreground)).map_or(0, |i| i.action);
        if (action == 27 || here.foreground == 410) && self.checkpoint != Some(index) {
            self.checkpoint = Some(index);
            touched.push(Touch::Checkpoint(index));
        }
    }
}

/// `UpdateGravityLegacy` (`1404ed270`): the clothes that slow a fall while jump is held, and the
/// flag they show. The hand items win over the back items.
fn glider(clothes: &[u16; 9]) -> u32 {
    let flags = crate::avatar::swimming::glide_flags(clothes, false);
    if flags & 0x40000 != 0 { 0x40000 } else { flags }
}

#[cfg(test)]
#[path = "dungeon_physics_tests.rs"]
mod tests;
