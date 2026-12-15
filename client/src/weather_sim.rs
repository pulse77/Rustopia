//! Moving weather state: the particle systems that integrate over time.
use super::{Settings, View, effective, refreshes, settings};
use crate::world::World;

#[derive(Clone, Copy, Debug, Default)]
pub(super) struct P {
    pub p: [f32; 2],
    pub v: [f32; 2],
    pub s: [f32; 2],
    pub rot: f32,
    pub spin: f32,
    pub a: f32,
    pub va: f32,
    pub t: f32,
    pub depth: f32,
    pub state: u8,
    pub flip: bool,
    pub tint: [u8; 4],
}
pub(super) struct Text {
    pub p: [f32; 2],
    speed: f32,
    pub text: Vec<u8>,
}
#[derive(Default)]
pub(super) struct PartyState {
    pub cols: usize,
    pub rows: usize,
    /// RGB plus remaining brightness.
    pub cells: Vec<[f32; 4]>,
    pub back: [f32; 3],
    target: [f32; 3],
    pub amp: [f32; 2],
    rate: f32,
    pattern: u8,
    step: f32,
    cursor: i32,
    pattern_time: f32,
    recolor: bool,
    life: f32,
}

#[derive(Default)]
pub(crate) struct Sim {
    key: Option<(Vec<u8>, u16, Option<Settings>)>,
    view: Option<View>,
    seed: u64,
    pub(super) time: f32,
    pub(super) fade: f32,
    spawn: f32,
    pub(super) parts: Vec<P>,
    pub(super) texts: [Vec<Text>; 2],
    pub(super) party: PartyState,
}

/// Stable per-index random value for particles whose motion has a closed form.
pub(super) fn hash(i: usize, salt: u32) -> f32 {
    let mut x = (i as u32).wrapping_mul(0x9e37_79b9) ^ salt.wrapping_mul(0x85eb_ca6b);
    x = (x ^ (x >> 15)).wrapping_mul(0x2c1b_3c6d);
    x = (x ^ (x >> 12)).wrapping_mul(0x297a_2d39);
    (x ^ (x >> 15)) as f32 / u32::MAX as f32
}
pub(super) fn span(i: usize, salt: u32, lo: f32, hi: f32) -> f32 {
    lo + (hi - lo) * hash(i, salt)
}
pub(super) fn wrap(v: f32, lo: f32, hi: f32) -> f32 {
    lo + (v - lo).rem_euclid(hi - lo)
}
/// Night-star colour families selected by the owning background's variant byte.
pub(super) fn star_tint(variant: u8, i: usize, scale: f32) -> [u8; 4] {
    let a = (scale * 255.).min(255.) as u8;
    let r = |salt, lo, hi| span(i, salt, lo, hi) as u8;
    match variant {
        16 => [r(21, 0., 128.), r(22, 200., 255.), r(23, 0., 128.), a / 2],
        17 => [r(21, 0., 128.), r(22, 128., 255.), r(23, 200., 255.), a / 2],
        22 => [200, 255, 254, a],
        _ => {
            let [r, g, b] = [[199, 255, 255], [199, 255, 200], [199, 200, 255], [254, 255, 200], [254, 255, 255]][i % 5];
            [r, g, b, a]
        }
    }
}

const FOG: [u8; 3] = [180, 230, 240];

impl Sim {
    fn r(&mut self, lo: f32, hi: f32) -> f32 {
        self.seed = self.seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        lo + (hi - lo) * ((self.seed >> 33) as f32 / (1u64 << 31) as f32)
    }
    /// Native particle budgets shrink with graphic detail and camera zoom.
    fn count(v: &View, n: f32) -> usize {
        (n * v.detail * (2. / v.zoom).min(1.)) as usize
    }

    pub fn advance(&mut self, dt: f32, world: &World, active: u16, v: View) {
        let id = effective(world, active);
        let set = settings(world, id);
        let kept = refreshes(id).then_some(set);
        if !self.key.as_ref().is_some_and(|(n, i, s)| *n == world.name && *i == id && *s == kept) {
            *self = Self {
                key: Some((world.name.clone(), id, kept)),
                seed: self.seed ^ 0x2994,
                fade: 1.,
                ..Default::default()
            };
        }
        // Resizing, zooming or a door jump would otherwise leave holes in the field.
        let reseed = self.view.is_none_or(|o| {
            o.size != v.size
                || o.zoom != v.zoom
                || o.detail != v.detail
                || (0..2).any(|i| (o.origin[i] - v.origin[i]).abs() > v.size[i] / v.zoom)
        });
        self.view = Some(v);
        if reseed {
            self.populate(id, &v, &set);
        }
        let dt = dt.clamp(0., 0.1);
        self.time += dt;
        self.fade = (self.fade - dt).max(0.);
        self.step(id, dt, &v, &set);
    }

    fn populate(&mut self, id: u16, v: &View, set: &Settings) {
        self.parts.clear();
        self.texts = Default::default();
        let [w, h] = v.size;
        let area = [w / v.zoom, h / v.zoom];
        let s = w / 1024.;
        match id {
            5 => {
                for i in 0..200 {
                    let depth = i as f32 / 200.;
                    let k = self.r(0.5, 2.) * depth;
                    let p = [v.origin[0] * depth + self.r(0., w * 1.3), self.r(-32., h)];
                    self.parts.push(P { p, s: [k; 2], depth, ..Default::default() });
                }
            }
            8 => self.spawn = self.r(2., 8.),
            11 | 12 | 13 | 20 => {
                for _ in 0..Self::count(v, 250.) {
                    let p = [v.origin[0] + self.r(0., area[0]), v.origin[1] + self.r(0., area[1])];
                    let vel = [self.r(-30., 30.), self.r(30., 50.)];
                    self.parts.push(P { p, v: vel, ..Default::default() });
                }
            }
            15 => {
                for i in 0..(200. * v.detail) as usize {
                    let k = self.r(0.2, 2.);
                    let p = [self.r(0., w), self.r(0., h)];
                    let (rot, spin) = (self.r(0., 360.), self.r(-90., 90.));
                    self.parts.push(P {
                        p,
                        s: [k * s; 2],
                        rot,
                        spin,
                        state: (i % 7 + 1) as u8,
                        tint: star_tint(2, i, k),
                        ..Default::default()
                    });
                }
            }
            18 => self.start_party(v),
            19 | 29 | 41 | 71 => {
                for i in 0..Self::count(v, 100.) {
                    let mut q = self.stuff(set);
                    q.p = [v.origin[0] + self.r(0., area[0]), v.origin[1] + self.r(0., area[1])];
                    q.s = [i as f32 / 100. * 1.4 + 0.1; 2];
                    q.state = (i % 2) as u8;
                    self.parts.push(q);
                }
            }
            22 => {
                for _ in 0..3 {
                    let q = self.wolf();
                    self.parts.push(q);
                }
            }
            24..=28 | 31 | 44 => {
                let (n, color, groups) = if id == 44 { (30., FOG, 3) } else { (20., set.color, 2) };
                for i in 0..(n * v.detail) as usize {
                    let mut q = self.haze(v, color);
                    q.a = self.r(0., 0.4);
                    q.state = (i % groups) as u8;
                    self.parts.push(q);
                }
            }
            42 | 82 => {
                for front in [false, true] {
                    for _ in 0..if front { 30 } else { Self::count(v, 200.) } {
                        let p = [v.origin[0] + self.r(0., area[0]), v.origin[1] + self.r(0., area[1] * 1.4)];
                        let t = self.digits(p, front);
                        self.texts[front as usize].push(t);
                    }
                }
            }
            _ => {}
        }
    }
    fn stuff(&mut self, set: &Settings) -> P {
        let g = set.gravity;
        let (a, b) = (3. * g / 5. - 5., g + 5.);
        let v = [self.r(-20., 20.), self.r(a.min(b), a.max(b))];
        let spin = if set.spin { self.r(-720., 720.) } else { 0. };
        P { v, spin, flip: v[0] <= 0., ..Default::default() }
    }
    fn wolf(&mut self) -> P {
        let x = self.r(0., 1024.);
        P {
            p: [x, self.r(256., 1024.)],
            s: [self.r(0.5, 1.); 2],
            t: self.r(0., 5.),
            flip: x < 512.,
            ..Default::default()
        }
    }
    fn haze(&mut self, v: &View, base: [u8; 3]) -> P {
        let [w, h] = v.size;
        let s = w / 512. * self.r(0.5, 1.);
        let k = self.r(0.5, 1.);
        let [r, g, b] = base.map(|c| (c as f32 * k) as u8);
        P {
            p: [self.r(0., w), self.r(-0.25 * h, h)],
            v: [self.r(-50., 50.), self.r(-10., 10.)],
            s: [s; 2],
            t: self.r(2., 10.),
            tint: [r, g, b, 255],
            ..Default::default()
        }
    }
    /// The first byte is the falling head, so the greeting is stored reversed.
    fn digits(&mut self, p: [f32; 2], front: bool) -> Text {
        let text = if self.r(0., 1.) < 0.05 {
            b"!NAIPOTWORG OLLEH".to_vec()
        } else {
            (0..self.r(15., 25.) as usize).map(|_| b'0' + self.r(0., 9.99) as u8).collect()
        };
        let speed = self.r(20., 60.) * if front { 2. } else { 1. };
        Text { p: [(p[0] / 16.).floor() * 16., p[1]], speed, text }
    }
    fn start_party(&mut self, v: &View) {
        let cols = self.r(5., 13.99) as usize;
        let cell = v.size[0] / cols as f32 + 2.;
        let rows = (v.size[1] / cell) as usize + 1;
        self.party = PartyState {
            cols,
            rows,
            life: self.r(20., 60.),
            amp: [self.r(0., cell / 4.), self.r(0., cell / 4.)],
            cells: (0..cols * rows)
                .map(|_| [self.r(64., 255.), self.r(64., 255.), self.r(64., 255.), 0.])
                .collect(),
            back: std::array::from_fn(|_| self.r(0., 255.)),
            target: std::array::from_fn(|_| self.r(0., 255.)),
            ..Default::default()
        };
    }
    fn step_party(&mut self, dt: f32, v: &View) {
        self.party.life -= dt;
        if self.party.life <= 0. || self.party.cells.is_empty() {
            self.start_party(v);
        }
        let mut p = std::mem::take(&mut self.party);
        for k in 0..3 {
            let d = p.target[k] - p.back[k];
            p.back[k] += d.clamp(-25.5 * dt, 25.5 * dt);
            if d.abs() < 1. {
                p.target[k] = self.r(0., 255.);
            }
        }
        p.pattern_time -= dt;
        if p.pattern_time <= 0. {
            p.pattern = self.r(0., 10.99) as u8;
            p.pattern_time = self.r(1., 10.);
            p.rate = self.r(0.5, 2.);
            p.recolor = self.r(0., 1.) < 0.5;
            (p.cursor, p.step) = (0, 0.);
        }
        for c in &mut p.cells {
            c[3] = (c[3] - dt * p.rate).max(0.);
        }
        p.step -= dt;
        if p.step <= 0. {
            let (cols, rows) = (p.cols as i32, p.rows as i32);
            let steps = match p.pattern {
                1 | 3 => cols,
                2 | 4 => rows,
                6 | 7 => cols.max(rows) / 2 + 1,
                _ => 2,
            };
            let at = if matches!(p.pattern, 3 | 4 | 7) { steps - 1 - p.cursor } else { p.cursor };
            let one = [self.r(64., 255.), self.r(64., 255.), self.r(64., 255.)];
            for y in 0..rows {
                for x in 0..cols {
                    let hit = match p.pattern {
                        0 | 5 => self.r(0., 1.) < 0.1,
                        1 | 3 => x == at,
                        2 | 4 => y == at,
                        6 | 7 => (x - cols / 2).abs().max((y - rows / 2).abs()) == at,
                        9 | 10 => (x + y) & 1 == at,
                        _ => false,
                    };
                    if hit {
                        let c = &mut p.cells[(y * cols + x) as usize];
                        c[3] = 1.;
                        if p.pattern == 5 || p.recolor {
                            c[..3].copy_from_slice(&one);
                        }
                    }
                }
            }
            p.cursor = (p.cursor + 1) % steps;
            p.step = match p.pattern {
                0 | 5 => 0.1,
                9 | 10 => 1. / p.rate,
                _ => 1. / p.rate / steps as f32,
            };
        }
        self.party = p;
    }

    fn step(&mut self, id: u16, dt: f32, v: &View, set: &Settings) {
        let [w, h] = v.size;
        let s = w / 1024.;
        let (lo, hi) = (v.origin, [v.origin[0] + w / v.zoom, v.origin[1] + h / v.zoom]);
        let mut parts = std::mem::take(&mut self.parts);
        match id {
            5 => {
                for q in &mut parts {
                    q.p[0] -= 200. * (0.5 + 0.5 * q.depth) * dt;
                    q.p[1] += 600. * dt;
                    if q.p[1] > h + 32. {
                        q.p[1] = -32.;
                    }
                    let o = v.origin[0] * q.depth;
                    q.p[0] = wrap(q.p[0], o - 32., o + w * 1.3);
                }
            }
            8 => {
                self.spawn -= dt;
                if self.spawn <= 0. {
                    self.spawn = self.r(2., 40.);
                    let house = w / 256. / 3.;
                    for _ in 0..self.r(5., 50.) as usize {
                        let dir = (self.r(180., 360.) + self.r(-15., 15.)).to_radians();
                        let speed = self.r(5., 10.) * s * 60.;
                        let p = [
                            house * (128. - 0.03 * v.origin[0] + self.r(80., 176.)),
                            h * 0.75 - self.r(100., 180.) * house,
                        ];
                        let (t, k) = (-self.r(0., 0.2), self.r(0.5, 1.) * s);
                        if parts.len() < 50 {
                            let v = [dir.cos() * speed, dir.sin() * speed];
                            parts.push(P { p, v, s: [k; 2], t, ..Default::default() });
                        }
                    }
                }
                for q in &mut parts {
                    q.t += dt;
                    if q.t < 0. {
                        continue;
                    }
                    q.v[1] -= 2. * s * 60. * dt;
                    q.p = [q.p[0] + q.v[0] * dt, q.p[1] + q.v[1] * dt];
                    q.s = [q.s[0] + 0.25 * s * dt; 2];
                }
                parts.retain(|q| q.p[1] > -32. && q.p[1] < h + 64. && q.p[0] > -64. && q.p[0] < w + 64.);
            }
            11 | 12 | 13 | 20 => {
                let m = w / 32.;
                let wind = if id == 12 { -100. } else { 0. };
                for q in &mut parts {
                    q.v[0] += self.r(-20., 20.) * dt;
                    q.v[1] += self.r(-6., 12.) * dt;
                    q.p = [q.p[0] + (q.v[0] + wind) * dt, q.p[1] + q.v[1] * dt];
                    q.rot += dt * 10. * q.v[0];
                    if q.p[1] > hi[1] + m || q.p[1] < lo[1] - m {
                        q.v = [self.r(-30., 30.), self.r(30., 50.)];
                    }
                    q.p = [wrap(q.p[0], lo[0] - m, hi[0] + m), wrap(q.p[1], lo[1] - m, hi[1] + m)];
                }
            }
            14 => {
                self.spawn -= dt;
                if self.spawn <= 0. {
                    self.spawn = self.r(0.05, 0.5);
                    if parts.len() < 30 {
                        let sx = self.r(1., 4.);
                        let sy = sx * self.r(0.7, 3.);
                        let depth = self.r(0.2, 1.);
                        parts.push(P { p: [self.r(0., w), sy * -10.], s: [sx, sy], depth, ..Default::default() });
                    }
                }
                for q in &mut parts {
                    q.va += 0.5 * dt;
                    let d = q.va * dt;
                    if q.state == 0 {
                        q.a += d;
                        q.s = [q.s[0] + d * 0.5, q.s[1] + d];
                        if q.a >= q.depth {
                            (q.a, q.va, q.state) = (q.depth, 0., 1);
                        }
                    } else {
                        q.a -= d;
                        q.s = [q.s[0] - d * 0.5, q.s[1] - d * 0.5];
                    }
                }
                parts.retain(|q| q.state == 0 || q.a > 0.);
            }
            15 => {
                for q in &mut parts {
                    q.p[0] -= 10. * q.s[0] * 60. * dt;
                    q.rot += q.spin * dt;
                    if q.p[0] < -100. {
                        q.p = [q.p[0] + w + 200., self.r(0., h)];
                    }
                }
            }
            18 => self.step_party(dt, v),
            19 | 29 | 41 | 71 => {
                let m = w / 16.;
                for q in &mut parts {
                    q.v[1] = (q.v[1] + set.gravity * dt).clamp(-200., 200.);
                    let k = (q.s[0] + 0.5) * dt;
                    q.p = [q.p[0] + q.v[0] * k, q.p[1] + q.v[1] * k];
                    q.rot += q.spin * dt;
                    if q.p[1] > hi[1] + m || q.p[1] < lo[1] - m {
                        let n = self.stuff(set);
                        (q.v, q.spin, q.flip) = (n.v, n.spin, n.flip);
                        let edge = if set.gravity < 0. { hi[1] + m } else { lo[1] - m };
                        q.p = [self.r(lo[0] - m, hi[0] + m), edge];
                    }
                    q.p[0] = wrap(q.p[0], lo[0] - m, hi[0] + m);
                }
            }
            22 => {
                for q in &mut parts {
                    match q.state {
                        0 => {
                            q.t -= dt;
                            if q.t <= 0. {
                                q.state = 1;
                            }
                        }
                        1 => {
                            q.p[1] -= 7. * dt;
                            q.a += dt / 3.;
                            if q.a >= 1. {
                                (q.a, q.state) = (1., 2);
                            }
                        }
                        _ => {
                            q.p[1] += 5. * dt;
                            q.a -= 0.25 * dt;
                            if q.a <= 0. {
                                *q = self.wolf();
                            }
                        }
                    }
                }
            }
            24..=28 | 31 | 44 => {
                for q in &mut parts {
                    let top = match id {
                        44 => 0.4,
                        _ if q.state == 1 => 0.5,
                        _ => 1.,
                    };
                    q.p = [q.p[0] + q.v[0] * dt, q.p[1] + q.v[1] * dt];
                    q.t -= dt;
                    q.a = (q.a + if q.t > 0. { 0.25 } else { -0.25 } * dt).min(top);
                    if q.a <= 0. && q.t <= 0. {
                        let state = q.state;
                        *q = self.haze(v, if id == 44 { FOG } else { set.color });
                        q.state = state;
                    }
                }
            }
            42 | 82 => {
                let mut texts = std::mem::take(&mut self.texts);
                for (front, list) in texts.iter_mut().enumerate() {
                    let front = front == 1;
                    let line = line_height(front);
                    for t in list {
                        t.p[1] += t.speed * dt;
                        if self.r(0., 1.) < 0.05 && t.text[0].is_ascii_digit() {
                            let at = self.r(0., t.text.len() as f32 - 0.01) as usize;
                            t.text[at] = b'0' + self.r(0., 9.99) as u8;
                        }
                        if t.p[1] - t.text.len() as f32 * line > hi[1] || t.p[1] < lo[1] - 400. {
                            let x = self.r(lo[0], hi[0]);
                            *t = self.digits([x, lo[1]], front);
                        }
                        t.p[0] = wrap(t.p[0], lo[0] - 16., hi[0] + 16.);
                    }
                }
                self.texts = texts;
            }
            _ => {}
        }
        self.parts = parts;
    }
}
/// World pixels between digital-rain characters.
pub(super) fn line_height(front: bool) -> f32 {
    if front { 14. } else { 8. }
}
