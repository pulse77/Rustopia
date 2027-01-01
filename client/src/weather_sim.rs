//! Moving weather state: the particle systems that integrate over time.
use super::{Settings, View, config, effective, layers, refreshes, settings};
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
    /// Draw slot of an object scene: 1..4 clouds between hills, then 8 or 9.
    pub group: u8,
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
    maw: u8,
    /// World size in pixels.
    area: [f32; 2],
    /// Native RenderObject layers follow walking, not the absolute camera: pixels moved
    /// per unit of layer speed.
    pub(super) scroll: f32,
    pub(super) parts: Vec<P>,
    pub(super) texts: [Vec<Text>; 2],
    /// Digital rain shares its 16-pixel columns; a string without a free one stays empty.
    columns: std::collections::HashSet<i32>,
    pub(super) party: PartyState,
    modern: Option<Modern>,
    /// Canvas size the layered scene was set up for.
    fitted: [f32; 2],
    /// The camera's way in the last frame times its seconds; a jump leaves it as it was.
    drift: [f32; 2],
}
/// The weathers of the 5.x client, which keep their own state.
pub(super) enum Modern {
    Layers(layers::Scene),
    Config(config::Scene),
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
        7 => [255, 128, 128, a],
        16 => [r(21, 0., 128.), r(22, 200., 255.), r(23, 0., 128.), a / 2],
        17 => [r(21, 0., 128.), r(22, 128., 255.), r(23, 200., 255.), a / 2],
        22 => [0, 200, 255, 255],
        _ => {
            let [r, g, b] = [[200, 255, 255], [200, 255, 200], [200, 200, 255], [255, 255, 200]][i % 4];
            [r, g, b, a]
        }
    }
}

const FOG: [u8; 3] = [180, 230, 240];
/// `NightStar` states beyond the seven glyphs.
pub(super) const COMET: u8 = 10;
const WAITING: u8 = 11;
/// Wolf faces (22) wait, rise and fade in the three states from here.
pub(super) const WOLF: u8 = 20;

/// Comet centre and tail direction. The orbit takes a day for 16 and two minutes for 17,
/// in whole seconds of the game clock. Native starts that clock at zero with the game and
/// lets the server set it (00991128, 0098f4f0); the message that does so is not identified.
pub(super) fn comet(id: u16, [w, h]: [f32; 2]) -> ([f32; 2], f32) {
    static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
    let day = START.get_or_init(std::time::Instant::now).elapsed().as_secs() % 86_400;
    let turn = if id == 16 { day as f32 / 86400. } else { (day % 120) as f32 / 120. };
    let angle = turn * 180. + 180.;
    let (sin, cos) = angle.to_radians().sin_cos();
    ([0.5 * w * (cos + 1.), h / 3. + 0.25 * h * sin], (angle - 90.).rem_euclid(360.))
}

impl Sim {
    fn r(&mut self, lo: f32, hi: f32) -> f32 {
        self.seed = self.seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        lo + (hi - lo) * ((self.seed >> 33) as f32 / (1u64 << 31) as f32)
    }
    /// Native particle budgets shrink with graphic detail and camera zoom.
    fn count(v: &View, n: f32) -> usize {
        (n * v.detail * (2. / v.zoom).min(1.)) as usize
    }

    /// The running scene of a layered or XML weather, if that is the current one.
    pub(super) fn scene(&self, id: u16) -> Option<&Modern> {
        self.modern.as_ref().filter(|_| self.key.as_ref().is_some_and(|k| k.1 == id))
    }
    fn modern(&mut self, id: u16, dt: f32, v: &View, sizes: layers::Sizes) {
        if matches!(self.modern, Some(Modern::Layers(_))) && self.fitted != v.size {
            self.modern = None;
        }
        let width = self.area[0];
        if self.modern.is_none() {
            self.seed = self.seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            self.fitted = v.size;
            let config = || config::find(id).filter(|c| c.ready(sizes)).map(|c| Modern::Config(config::Scene::new(c)));
            self.modern = layers::Scene::build(id, v, width, sizes, self.seed).map(Modern::Layers).or_else(config);
        }
        match &mut self.modern {
            Some(Modern::Layers(scene)) => scene.step(dt, self.drift, v),
            Some(Modern::Config(scene)) => scene.step(dt, v, width, sizes),
            None => {}
        }
    }

    /// `sizes` tells the picture sizes of loaded textures, which the modern scenes are laid out by.
    pub fn advance(&mut self, dt: f32, world: &World, active: u16, v: View, sizes: layers::Sizes) {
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
        let way = self.view.map_or([0.; 2], |o| [0, 1].map(|i| o.origin[i] - v.origin[i]));
        let jumped = way[0].hypot(way[1]) > 100.;
        let moved = if jumped { 0. } else { way[0] };
        self.view = Some(v);
        self.area = [world.width, world.height].map(|v| v as f32 * 32.);
        // Black hole particles live in the world, so the view does not disturb them.
        if reseed && id != 9 {
            self.populate(id, &v, &set);
        }
        let dt = dt.clamp(0., 0.1);
        self.scroll += moved * dt;
        for q in &mut self.parts {
            if q.group > 0 {
                q.p[0] += moved * dt * q.depth;
            }
        }
        self.time += dt;
        self.fade = (self.fade - dt).max(0.);
        if !jumped {
            self.drift = way.map(|d| d * dt);
        }
        self.step(id, dt, &v, &set);
        self.modern(id, dt, &v, sizes);
    }

    fn populate(&mut self, id: u16, v: &View, set: &Settings) {
        self.parts.clear();
        self.texts = Default::default();
        self.columns.clear();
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
            2 | 7 | 16 | 17 | 22 | 30 | 47 => {
                let variant = if id > 46 { 17 } else { id as u8 };
                for i in 0..200 {
                    if matches!(variant, 16 | 17) && i >= 100 {
                        let t = self.r(0., 1.2);
                        self.parts.push(P { t, state: WAITING, ..Default::default() });
                        continue;
                    }
                    let state = self.r(0., 6.99) as u8;
                    if state == 0 && id != 7 {
                        continue;
                    }
                    let k = self.r(0.2, 2.);
                    let p = [self.r(-8., w + 8.), self.r(-8., h + 8.)];
                    let (rot, spin) = (self.r(0., 360.), self.r(-30., 30.));
                    let tint = star_tint(variant, i, k);
                    self.parts.push(P { p, s: [k * s; 2], rot, spin, state, tint, ..Default::default() });
                }
                if id == 22 {
                    for _ in 0..3 {
                        let q = self.wolf();
                        self.parts.push(q);
                    }
                }
            }
            33 | 35..=37 | 39 => self.objects(id, v),
            15 | 48 => {
                for i in 0..(200. * v.detail) as usize {
                    let k = self.r(0.2, 2.);
                    let p = [self.r(0., w), self.r(0., h)];
                    let (rot, spin) = (self.r(0., 360.), self.r(-90., 90.));
                    self.parts.push(P {
                        p,
                        s: [k * s; 2],
                        rot,
                        spin,
                        state: (i % 7) as u8,
                        tint: star_tint(2, i, k),
                        ..Default::default()
                    });
                }
            }
            18 => self.start_party(v),
            19 | 29 | 41 => {
                for i in 0..Self::count(v, 100.) {
                    let mut q = self.stuff(set);
                    q.p = [v.origin[0] + self.r(0., area[0]), v.origin[1] + self.r(0., area[1])];
                    q.s = [i as f32 / 100. * 1.4 + 0.1; 2];
                    q.state = (i % 2) as u8;
                    self.parts.push(q);
                }
            }
            24..=28 | 31 | 44 => {
                let (n, color, groups) = if id == 44 { (30., FOG, 3) } else { (20., set.color, 2) };
                for i in 0..(n * v.detail) as usize {
                    let state = if id == 44 { i / 10 } else { i % groups } as u8;
                    let mut q = self.haze(v, color, id, state);
                    q.a = self.r(0., 1.).min(haze_top(id, state));
                    self.parts.push(q);
                }
            }
            42 | 82 => {
                // Front strings claim their columns first, as in native.
                for front in [true, false] {
                    for _ in 0..if front { 30 } else { Self::count(v, 200.) } {
                        let y = v.origin[1] + self.r(0., area[1]);
                        let t = self.digits([v.origin[0], v.origin[0] + area[0]], y, front);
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
    fn step_wolf(&mut self, q: &mut P, dt: f32) {
        match q.state - WOLF {
            0 => {
                q.t -= dt;
                if q.t <= 0. {
                    q.state = WOLF + 1;
                }
            }
            1 => {
                q.p[1] -= 7. * dt;
                q.a += dt / 3.;
                if q.a >= 1. {
                    (q.a, q.state) = (1., WOLF + 2);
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
    fn wolf(&mut self) -> P {
        let x = self.r(0., 1024.);
        P {
            p: [x, self.r(256., 1024.)],
            s: [self.r(0.5, 1.); 2],
            state: WOLF,
            t: self.r(0., 5.),
            flip: x < 512.,
            ..Default::default()
        }
    }
    /// Balloons, hearts, autumn, St Patrick and volcano. Counts, sizes and speeds come
    /// from the recorded native draw lists.
    fn objects(&mut self, id: u16, v: &View) {
        let [w, h] = v.size;
        let k = w / 1024.;
        let cloud_slot = match id {
            35 => [1, 2, 3, 4, 4, 4, 4, 4],
            37 => [1, 1, 1, 2, 2, 3, 3, 4],
            _ => [1; 8],
        };
        for (i, group) in cloud_slot.into_iter().enumerate().filter(|_| id != 39) {
            let (size, alpha, drift, depth, low) = match id {
                35 => (0.1, self.r(0.5, 1.), self.r(10., 15.), 15. + i as f32 * 0.5, 0.5),
                37 => (0.25, self.r(0.745, 1.), self.r(-50., -12.), if i % 2 == 0 { 20. } else { 22.5 }, 0.55),
                _ => (0.25, 1., self.r(-50., -10.), 17. - i as f32, 0.9),
            };
            let s = [self.r(1. - size, 1. + size) * k, self.r(1. - size, 1. + size) * k];
            let p = [self.r(-64. * k, w + 64. * k), self.r(0.05, low) * h];
            self.parts.push(P { p, v: [drift * k, 0.], s, a: alpha, depth, group, ..Default::default() });
        }
        let y = |sim: &mut Self| sim.r(-64. * k, h + 64. * k);
        match id {
            33 | 36 => {
                for i in 0..64 {
                    let x = -64. * k + (i + 1) as f32 * (w + 128. * k) / 64.;
                    let (p, up) = ([x, y(self)], if id == 33 { -10. } else { -20. });
                    let v = [0., self.r(-50., up) * k];
                    let size = 2. * self.r(0.1, 0.4) * k;
                    let (rot, depth) = (self.r(-30., 30.), self.r(0., 64.).floor() * 0.25 + 33.25);
                    let (t, state) = (self.r(2250., 3000.), self.r(0., 5.99) as u8);
                    self.parts.push(P { p, v, s: [size; 2], rot, depth, t, state, group: 8, ..Default::default() });
                }
            }
            35 => {
                for i in 0..32 {
                    let p = [self.r(0., w), y(self)];
                    let v = [0., self.r(12., 38.) * k];
                    let (t, state) = (self.r(2250., 3000.), self.r(1., 4.99) as u8);
                    self.parts.push(P { p, v, s: [k; 2], depth: i as f32 * 0.25 + 40., t, state, group: 9, ..Default::default() });
                }
            }
            37 => {
                for i in 0..40 {
                    let front = i >= 32;
                    let p = [self.r(0., w), y(self)];
                    let v = [0., self.r(25., 50.) * k];
                    let size = self.r(0.2, 0.3) * k;
                    let depth = if front { (40 - i) as f32 * 0.275 + 35.2 } else { self.r(32.5, 36.4) };
                    let (rot, t) = (self.r(0., 57.), self.r(2250., 3000.));
                    let (state, group) = (self.r(0., 5.99) as u8, 8 + front as u8);
                    self.parts.push(P { p, v, s: [size; 2], rot, spin: 45., depth, t, state, group, ..Default::default() });
                }
            }
            _ => {
                for i in 0..128 {
                    let v = [self.r(-96., 96.) * k, 0.];
                    let t = i as f32 / 128. * -9.;
                    self.parts.push(P { s: [0.62 * k; 2], v, t, ..Default::default() });
                }
                for i in 0..256 {
                    let p = [self.r(0., w), self.r(-16., h + 16.)];
                    let v = [self.r(5., 10.) * if i % 2 == 0 { 1. } else { -1. } * k, self.r(25., 50.) * k];
                    let (size, rot, spin) = (self.r(0.5, 1.) * k, self.r(0., 360.), self.r(-180., 180.));
                    self.parts.push(P { p, v, s: [size; 2], rot, spin, depth: 60., group: 9, ..Default::default() });
                }
            }
        }
    }
    /// Colours vary per channel; the dark city (31) keeps green and blue below red.
    fn haze(&mut self, v: &View, base: [u8; 3], id: u16, state: u8) -> P {
        let [w, h] = v.size;
        let s = w / 512. * self.r(0.5, 1.);
        let [r, mut g, mut b] = base.map(|c| (c as f32 * self.r(0.5, 1.)) as u8);
        if id == 31 {
            (g, b) = (g.min(r), b.min(r));
        }
        let y = match (id, state) {
            (44, 0) => self.r(h - h / 3., h - h / 6.),
            (44, 1) => self.r(h - h / 4., h - h / 12.),
            (44, _) => self.r(h - h / 6., h),
            _ => self.r(-0.25 * h, h),
        };
        let [r, g, b] = match (id, state) {
            (44, 1) => FOG,
            (44, _) => [255; 3],
            _ => [r, g, b],
        };
        P {
            p: [self.r(0., w), y],
            state,
            flip: self.r(0., 1.) < 0.5,
            v: [self.r(-50., 50.), self.r(-10., 10.)],
            s: [s; 2],
            t: self.r(2., 10.),
            tint: [r, g, b, 255],
            ..Default::default()
        }
    }
    /// The first byte is the falling head, so the greeting is stored reversed.
    fn digits(&mut self, x: [f32; 2], y: f32, front: bool) -> Text {
        let at = self.r(column(x[0]) as f32, column(x[1]) as f32).floor() as i32;
        let p = [at as f32 * 16., y];
        if !self.columns.insert(at) {
            return Text { p, speed: 0., text: vec![] };
        }
        let text = if self.r(0., 1.) < 0.05 {
            b"!NAIPOTWORG OLLEH".to_vec()
        } else {
            (0..self.r(15., 25.) as usize).map(|_| b'0' + self.r(0., 9.99) as u8).collect()
        };
        let speed = self.r(20., 60.) * if front { 2. } else { 1. };
        Text { p, speed, text }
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
            15 | 48 => {
                // Background_Warp::Update (5.43 140919340): only type 15 drifts the stars.
                let drift = if id == 15 { 1. } else { 0. };
                for q in &mut parts {
                    q.p[0] -= drift * 10. * q.s[0] * 60. * dt;
                    q.rot += q.spin * dt;
                    if q.p[0] < -100. {
                        q.p = [q.p[0] + w + 200., self.r(0., h)];
                    }
                }
            }
            9 => {
                // World particles 0x36 and 0x38 (Android 00951b24, 009561d8): swirls spiral
                // into a point a quarter down the world, where tentacles grow and shrink.
                let [ww, wh] = self.area;
                self.spawn += dt;
                while self.spawn > 0.05 {
                    self.spawn -= 0.05;
                    self.maw = (self.maw + 1) % 5;
                    parts.push(P { depth: self.r(0., 1.), rot: self.r(0., 360.), s: [0.01; 2], t: 5., ..Default::default() });
                    if self.maw == 0 {
                        let (state, t) = (self.r(1., 4.99) as u8, self.r(1.25, 2.));
                        let (rot, spin) = (self.r(0., 360.), self.r(-360., 360.));
                        parts.push(P { p: [ww * 0.5, wh * 0.25], rot, spin, s: [0.1; 2], t, state, ..Default::default() });
                    }
                }
                for q in &mut parts {
                    q.t -= dt;
                    if q.state == 0 {
                        q.rot = (q.rot + dt * (5. - q.t) * 30.).rem_euclid(360.);
                        if q.depth < 0. {
                            q.t = q.t.min(2.);
                        }
                        let (sin, cos) = q.rot.to_radians().sin_cos();
                        let r = q.depth.max(0.) * ww * 0.5;
                        q.p = [ww * 0.5 + r * cos, wh * 0.25 + r * sin];
                        q.s = [q.s[0] + dt / 3.; 2];
                        q.depth -= dt / 5.;
                    } else {
                        q.rot += dt * q.spin;
                        q.spin = (q.spin + dt * self.r(-100., 100.)).clamp(-360., 360.);
                        q.s = [q.s[0] + dt * if q.t > 1. { 3. } else { -3. }; 2];
                    }
                }
                parts.retain(|q| q.t > 0. && q.s[0] >= 0.);
            }
            18 => self.step_party(dt, v),
            2 | 7 | 16 | 17 | 22 | 30 | 47 => {
                let (head, turn) = comet(id, v.size);
                let (sin, cos) = turn.to_radians().sin_cos();
                let pull = [head[0] + w * 0.25 * cos, head[1] + w * 0.25 * sin];
                for q in &mut parts {
                    if q.state >= WOLF {
                        self.step_wolf(q, dt);
                        continue;
                    }
                    if q.state < COMET {
                        // A star spinning backwards stops at zero in native.
                        q.rot = (q.rot + q.spin * dt).max(0.);
                        if q.rot >= 360. {
                            q.rot -= 360.;
                        }
                        continue;
                    }
                    if q.state == COMET {
                        let to = (pull[1] - q.p[1]).atan2(pull[0] - q.p[0]).to_degrees();
                        let gap = (to - q.rot + 540.).rem_euclid(360.) - 180.;
                        q.rot += gap.clamp(-120. * dt, 120. * dt);
                        let (sin, cos) = q.rot.to_radians().sin_cos();
                        q.p = [q.p[0] + w / 5. * dt * cos, q.p[1] + w / 5. * dt * sin];
                        q.s = [q.s[0] - 3. * dt; 2];
                    } else {
                        q.t -= dt;
                    }
                    if q.state == WAITING && q.t <= 0. || q.state == COMET && (q.s[0] <= 0. || q.p[0] < w / -10.) {
                        q.state = COMET;
                        q.p = [head[0] + self.r(-20., 20.), head[1] + self.r(-5., 5.)];
                        q.s = [self.r(3., 4.) * s; 2];
                        q.rot = turn + self.r(-70., 70.);
                        let (a, b) = if id == 16 { ([200., 255.], [0., 128.]) } else { ([128., 255.], [200., 255.]) };
                        q.tint = [self.r(0., 128.) as u8, self.r(a[0], a[1]) as u8, self.r(b[0], b[1]) as u8, 255];
                    }
                }
            }
            33 | 35..=37 | 39 => {
                let edge = 64. * s;
                for q in &mut parts {
                    if q.group == 0 {
                        // Volcano puffs rise from the crater and grow to 600 pixels.
                        q.t += dt;
                        if q.t >= 0. {
                            let grow = dt * 127. / 128. * s;
                            q.p = [q.p[0] + q.v[0] * dt, q.p[1] - 100. * s * dt];
                            q.s = [(q.s[0] + grow).min(4.69 * s); 2];
                        }
                        // Native recycles one puff in a thousand per frame once it is high.
                        if q.p[1] < -380. * s && self.r(0., 1.) < dt * 0.06 {
                            (q.p, q.s, q.t) = ([0.; 2], [0.62 * s; 2], 0.);
                            q.v[0] = self.r(-96., 96.) * s;
                        }
                        continue;
                    }
                    q.p = [q.p[0] + q.v[0] * dt, q.p[1] + q.v[1] * dt];
                    q.rot += q.spin * dt;
                    let side = if q.group < 8 { 2. * edge } else { edge };
                    q.p[0] = wrap(q.p[0], -side, w + side);
                    q.p[1] = wrap(q.p[1], -edge, h + edge);
                }
            }
            19 | 29 | 41 => {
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
            24..=28 | 31 | 44 => {
                for q in &mut parts {
                    let top = haze_top(id, q.state);
                    q.p = [q.p[0] + q.v[0] * dt, q.p[1] + q.v[1] * dt];
                    q.t -= dt;
                    q.a = (q.a + if q.t > 0. { 0.25 } else { -0.25 } * dt).min(top);
                    if q.a <= 0. && q.t <= 0. || q.p[1] > h || q.p[1] < h * if id == 44 { -0.25 } else { -0.5 } {
                        *q = self.haze(v, set.color, id, q.state);
                    }
                }
            }
            42 | 82 => {
                let mut texts = std::mem::take(&mut self.texts);
                for (front, list) in texts.iter_mut().enumerate().rev() {
                    let front = front == 1;
                    let line = line_height(front);
                    for t in list {
                        if t.text.is_empty() {
                            *t = self.digits([lo[0], hi[0]], lo[1], front);
                            continue;
                        }
                        t.p[1] += t.speed * dt;
                        if self.r(0., 1.) < 0.05 && t.text[0].is_ascii_digit() {
                            let at = self.r(0., t.text.len() as f32 - 0.01) as usize;
                            t.text[at] = b'0' + self.r(0., 9.99) as u8;
                        }
                        if t.p[1] - t.text.len() as f32 * line > hi[1] || t.p[1] < lo[1] - 400. {
                            self.columns.remove(&column(t.p[0]));
                            *t = self.digits([lo[0], hi[0]], lo[1], front);
                            continue;
                        }
                        // A column leaving the view reappears at the nearest free one.
                        let margin = (hi[0] - lo[0]) / 32.;
                        if t.p[0] < lo[0] - margin || t.p[0] > hi[0] + margin {
                            let step = if t.p[0] < lo[0] { 1 } else { -1 };
                            let old = column(t.p[0]);
                            let mut at = old;
                            while self.columns.contains(&at) {
                                at += step;
                            }
                            self.columns.remove(&old);
                            self.columns.insert(at);
                            t.p[0] = at as f32 * 16.;
                        }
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
    if front { 21. } else { 12. }
}
fn column(x: f32) -> i32 {
    (x / 16.).floor() as i32
}
/// Highest opacity of a haze: the front half of 24..28 and 31, and the groups of 44.
fn haze_top(id: u16, state: u8) -> f32 {
    match (id, state) {
        (44, 0) | (24..=31, 1) => 0.5,
        (44, _) => 0.3,
        _ => 1.,
    }
}
