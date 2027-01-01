//! The layered weathers of 5.63: `Background_Customizable` with its `RenderObject`s, and the
//! scenes its subclasses set up. Names are from 5.43, the setups were checked in the 5.63 dump;
//! docs/research/weather-render.md lists both places for every scene.
use super::View;
use crate::{
    assets::TextureData,
    item_renderer::turned,
    render::{Canvas, Rect},
};

/// Draws a picture that may be turned about `pivot` and mirrored within its own place.
pub(super) fn blit(c: &mut Canvas, t: &TextureData, src: Rect, dst: Rect, tint: [u8; 4], flip: [bool; 2], angle: f32, pivot: [f32; 2]) {
    let (mut dst, mut left, mut angle) = (dst, flip[0], angle);
    if flip[1] {
        // Upside down is mirrored and half a turn about the pivot, from the opposite place.
        dst.x = 2. * pivot[0] - dst.x - dst.w;
        dst.y = 2. * pivot[1] - dst.y - dst.h;
        (left, angle) = (!left, angle + 180.);
    }
    if angle.rem_euclid(360.) == 0. {
        c.blit_oriented(t, src, dst, tint, true, left);
    } else {
        c.blit_rotated(t, src, dst, tint, left, angle, pivot);
    }
}
/// A value between keys of time and value.
fn blend(keys: &[[f32; 2]], time: f32) -> f32 {
    let next = keys.iter().position(|k| k[0] >= time).unwrap_or(keys.len() - 1).max(1);
    let ([t0, a], [t1, b]) = (keys[next - 1], keys[next]);
    a + (b - a) * ((time - t0) / (t1 - t0)).clamp(0., 1.)
}

/// The picture size of a texture, or nothing when it is not loaded.
pub(super) type Sizes<'a> = &'a dyn Fn(&str) -> Option<[f32; 2]>;

const UPPER_LEFT: [f32; 2] = [0., 0.];
const UPPER: [f32; 2] = [0.5, 0.];
const CENTER: [f32; 2] = [0.5, 0.5];
const DOWN: [f32; 2] = [0.5, 1.];
const DOWN_LEFT: [f32; 2] = [0., 1.];
const DOWN_RIGHT: [f32; 2] = [1., 1.];
const LEFT: [f32; 2] = [0., 0.5];
const RIGHT: [f32; 2] = [1., 0.5];

#[derive(Clone, Copy, Debug, PartialEq)]
enum Mode {
    Once,
    /// `SCROLL_HORIZONTAL`: repeated over the screen, the copies this much closer together.
    Across(f32),
    /// `SCROLL_HORIZONTAL_SMALL_OBJECT`: repeated with this gap.
    Spaced(f32),
    /// `SCROLL_HORIZONTAL_WORLD_POSITION`: stands at an x of the world, a height above the
    /// bottom of the screen, and keeps its size when the camera zooms.
    World,
}
/// What a scene's own `Update` does to one layer.
#[derive(Clone, Debug, PartialEq)]
enum Life {
    Still,
    /// Rises ten pixels from `home` and back, `turns` half circles a second.
    Bob { home: f32, phase: f32, turns: f32 },
    /// Is pushed up and down; pixels per 60th of a second.
    Sway { push: f32, clock: f32 },
    /// The glow of the black hole.
    Glow,
    /// Fades on its way up.
    Spark,
    Bird(Bird),
    /// Flies along the ring of the layer with this texture; seconds until it starts.
    Comet { wait: f32 },
}
#[derive(Clone, Debug, Default, PartialEq)]
struct Bird {
    from: [f32; 2],
    speed: f32,
    /// On the layer's own clock.
    leaves: f32,
}

/// `Background_Customizable::RenderObject`.
#[derive(Clone, Debug)]
struct Layer {
    texture: &'static str,
    sheet: [f32; 2],
    frame: [i32; 2],
    /// Frames played in turn and the seconds each one stays.
    frames: (&'static [i32], f32),
    depth: i32,
    at: [f32; 2],
    anchor: [f32; 2],
    scale: [f32; 2],
    tint: [u8; 4],
    /// Of the camera's way, per second; the second number for up and down.
    parallax: [f32; 2],
    mode: Mode,
    width: f32,
    /// left, top, right, bottom
    bounds: [f32; 4],
    wrap: [bool; 2],
    /// Lowest and highest y.
    limit: Option<[f32; 2]>,
    velocity: [f32; 2],
    /// Degrees, and degrees a second.
    angle: f32,
    turn: f32,
    pivot: [f32; 2],
    clock: f32,
    life: Life,
}
impl Layer {
    fn new(texture: &'static str, depth: i32, at: [f32; 2], anchor: [f32; 2], scale: f32) -> Self {
        Self {
            texture,
            sheet: [1.; 2],
            frame: [0; 2],
            frames: (&[], 0.),
            depth,
            at,
            anchor,
            scale: [scale; 2],
            tint: [255; 4],
            parallax: [0.; 2],
            mode: Mode::Once,
            width: 0.,
            bounds: [0.; 4],
            wrap: [false; 2],
            limit: None,
            velocity: [0.; 2],
            angle: 0.,
            turn: 0.,
            pivot: [0.; 2],
            clock: 0.,
            life: Life::Still,
        }
    }
    fn follow(mut self, rate: f32) -> Self {
        self.parallax[0] = rate;
        self
    }
    /// Repeats over the screen and starts again at the other edge.
    fn across(mut self, width: f32, overlap: f32, left: f32, right: f32) -> Self {
        (self.mode, self.width) = (Mode::Across(overlap), width);
        (self.bounds[0], self.bounds[2], self.wrap[0]) = (left, right, true);
        self
    }
    fn living(mut self, life: Life) -> Self {
        self.life = life;
        self
    }

    /// `RenderObject::Update`, then what `Render` does before it draws.
    fn step(&mut self, dt: f32, drift: [f32; 2]) {
        for i in 0..2 {
            self.at[i] += self.velocity[i] * dt + drift[i] * self.parallax[i];
        }
        self.angle = (self.angle + self.turn * dt) % 360.;
        self.clock += dt;
        let (frames, seconds) = self.frames;
        if !frames.is_empty() {
            self.frame[0] = frames[(self.clock / seconds) as usize % frames.len()];
        }
        match &mut self.life {
            Life::Bob { home, phase, turns } => {
                let wave = ((self.clock + *phase) * *turns * std::f32::consts::PI).sin();
                self.at[1] = *home - (wave + 1.) * 5.;
            }
            Life::Sway { push, clock } => {
                *clock = (*clock + dt) % std::f32::consts::TAU;
                self.at[1] += clock.sin() * *push * dt * 60.;
            }
            Life::Glow => {
                const GLOW: [[f32; 2]; 5] = [[0., 0.], [0.18, 0.], [0.36, 1.], [0.82, 1.], [1., 0.]];
                self.tint[3] = (blend(&GLOW, self.clock / 11. % 1.) * 255.) as u8;
            }
            Life::Spark => {
                let half = (self.bounds[3] - self.bounds[1]) * 0.5;
                let over = (self.bounds[1] + half - self.at[1]).max(0.);
                self.tint[3] = ((1. - over / half).clamp(0., 1.) * 255.) as u8;
            }
            Life::Still | Life::Bird(_) | Life::Comet { .. } => {}
        }
        // ViewPortWrapCheck and PositionLimitCheck.
        for i in 0..2 {
            if self.wrap[i] {
                let (low, high) = (self.bounds[i], self.bounds[i + 2]);
                if self.at[i] > high && self.velocity[i] >= 0. {
                    self.at[i] = low;
                } else if self.at[i] < low && self.velocity[i] <= 0. {
                    self.at[i] = high;
                }
            }
        }
        if let Some([low, high]) = self.limit {
            self.at[1] = self.at[1].clamp(low, high);
        }
    }

    fn draw(&self, c: &mut Canvas, t: &TextureData, view: &View) {
        if self.tint[3] == 0 {
            return;
        }
        let [w, h] = [t.original_width as f32 / self.sheet[0], t.original_height as f32 / self.sheet[1]];
        let src = Rect { x: self.frame[0] as f32 * w, y: self.frame[1] as f32 * h, w, h };
        let size = [w * self.scale[0], h * self.scale[1]];
        let pivot = [0, 1].map(|i| self.at[i] + self.pivot[i]);
        let mut put = |x: f32, y: f32| {
            let dst = Rect { x: x - self.anchor[0] * size[0], y: y - self.anchor[1] * size[1], w: size[0], h: size[1] };
            blit(c, t, src, dst, self.tint, [false; 2], self.angle, pivot);
        };
        let [mut x, y] = self.at;
        let edge = self.bounds[2];
        match self.mode {
            Mode::Once => put(x, y),
            Mode::World => put((x - view.origin[0]) * view.zoom, view.size[1] - y * view.zoom),
            Mode::Across(overlap) => {
                if x > 0. {
                    x -= self.width;
                }
                let step = (self.width - overlap).max(1.);
                while x < edge {
                    x = x.floor();
                    put(x, y);
                    x += step;
                }
            }
            Mode::Spaced(gap) => {
                let step = (self.width + gap).max(1.);
                while x > -step {
                    x -= step;
                }
                while x < edge {
                    put(x, y);
                    x += step;
                }
            }
        }
    }
}

/// One of the 100 gems of weather 71, in the world.
#[derive(Clone, Debug)]
struct Gem {
    column: i32,
    at: [f32; 2],
    velocity: [f32; 2],
    angle: f32,
    turn: f32,
}
/// The birds of weather 69 leave together and wait for each other.
#[derive(Clone, Debug, Default)]
struct Flock {
    count: usize,
    since: f32,
    active: bool,
}

/// A running layered weather.
#[derive(Clone, Debug)]
pub(super) struct Scene {
    fill: [u8; 4],
    /// Drawn from the furthest to the nearest.
    layers: Vec<Layer>,
    front: Vec<Layer>,
    gems: Vec<Gem>,
    flock: Flock,
    seed: u64,
}

pub(super) const GEMS: &str = "game/particles11.rttex";

/// Every texture of a layered weather. Empty for the other weathers.
pub(super) fn textures(id: u16) -> &'static [&'static str] {
    match id {
        49 => &[
            "game/st_asec_bg.rttex",
            "game/st_asec_backsky.rttex",
            "game/st_asec_back.rttex",
            "game/st_asec_mid2.rttex",
            "game/st_asec_mid1.rttex",
            "game/st_asec_front.rttex",
        ],
        50 => &[
            "game/mtn_skybg.rttex",
            "game/st_dsec_backsky.rttex",
            "game/st_dsec_back.rttex",
            "game/st_dsec_mid2.rttex",
            "game/st_dsec_mid1.rttex",
            "game/st_dsec_front.rttex",
        ],
        53 => &[
            "game/ld_ctybg.rttex",
            "game/ld_ctyrer.rttex",
            "game/ld_ctymid2.rttex",
            "game/ld_ctydogn.rttex",
            "game/ld_ctymid.rttex",
            "game/ld_ctywisp1.rttex",
            "game/ld_ctywisp2.rttex",
            "game/ld_ctyfro.rttex",
        ],
        54 => &[
            "game/bg_bdfc_gradient_sky.rttex",
            "game/bg_bdfc_sun.rttex",
            "game/bg_bdfc_mountain3.rttex",
            "game/bg_bdfc_grid.rttex",
            "game/bg_bdfc_mountain1.rttex",
        ],
        55 => &[
            "game/bg_pp_sky.rttex",
            "game/bg_pp_cloudsmoonstars.rttex",
            "game/bg_pp_mountains2.rttex",
            "game/bg_pp_cityfront1.rttex",
        ],
        58 => &[
            "game/bg_vd_radsky.rttex",
            "game/bg_vd_radrow3.rttex",
            "game/bg_vd_radrow2.rttex",
            "game/bg_vd_radrow1a.rttex",
            "game/bg_vd_radrow1b.rttex",
        ],
        59 => &[
            "game/bg_cin_sky.rttex",
            "game/bg_cin_sunhouses3.rttex",
            "game/bg_cin_houses2.rttex",
            "game/bg_cin_houses1.rttex",
        ],
        60 => &[
            "game/bg_nb_sky.rttex",
            "game/bg_nb_layer3.rttex",
            "game/bg_nb_layer2.rttex",
            "game/bg_nb_layer1.rttex",
        ],
        61 => &[
            "game/bg_stp_sky.rttex",
            "game/bg_stp_layer4.rttex",
            "game/bg_stp_layer3.rttex",
            "game/bg_stp_layer2_1.rttex",
            "game/bg_stp_layer2_2.rttex",
            "game/bg_stp_layer1.rttex",
        ],
        62 => &[
            "game/bg_dm_sky.rttex",
            "game/bg_dm_layer4.rttex",
            "game/bg_dm_layer3.rttex",
            "game/bg_dm_layer2.rttex",
            "game/bg_dm_layer1.rttex",
        ],
        63 => &[
            "game/bg_a1c5_sky.rttex",
            "game/bg_a1c5_layer4.rttex",
            "game/bg_a1c5_layer3.rttex",
            "game/bg_a1c5_layer2_1.rttex",
            "game/bg_a1c5_layer2_2.rttex",
            "game/bg_a1c5_layer1.rttex",
        ],
        64 => &[
            "game/bg_mg_sky.rttex",
            "game/bg_mg_layer3.rttex",
            "game/bg_mg_layer2_1.rttex",
            "game/bg_mg_layer2_2.rttex",
            "game/bg_mg_layer1.rttex",
        ],
        65 => &[
            "game/bg_cir_layer1.rttex",
            "game/bg_cir_layer2.rttex",
            "game/bg_cir_layer3.rttex",
            "game/bg_cir_layer4.rttex",
            "game/bg_cir_layer5.rttex",
            "game/bg_cir_layer6.rttex",
            "game/bg_cir_layer7.rttex",
            "game/bg_cir_layer8.rttex",
        ],
        66 => &[
            "game/bg_lnynn_sky.rttex",
            "game/bg_lnynn_layer3.rttex",
            "game/bg_lnynn_layer2.rttex",
            "game/bg_lnynn_layer1.rttex",
            "game/bg_lnynn_cloud1.rttex",
            "game/bg_lnynn_cloud2.rttex",
            "game/bg_lnynn_cloud3.rttex",
        ],
        67 => &[
            "game/bg_rm_sky.rttex",
            "game/bg_rm_layer4.rttex",
            "game/bg_rm_layer3.rttex",
            "game/bg_rm_layer2.rttex",
            "game/bg_rm_layer1.rttex",
        ],
        68 => &[
            "game/bg_vd_stpk_layer7.rttex",
            "game/bg_vd_stpk_layer6.rttex",
            "game/bg_vd_stpk_layer5.rttex",
            "game/bg_vd_stpk_layer4a.rttex",
            "game/bg_vd_stpk_layer4b.rttex",
            "game/bg_vd_stpk_layer3.rttex",
            "game/bg_vd_stpk_layer2a.rttex",
            "game/bg_vd_stpk_layer2b.rttex",
            "game/bg_vd_stpk_layer1.rttex",
        ],
        69 => &[
            "game/bg_rlm_sky.rttex",
            "game/bg_rlm_layer8.rttex",
            "game/bg_rlm_layer7.rttex",
            "game/bg_rlm_layer6.rttex",
            "game/bg_rlm_layer5.rttex",
            "game/bg_rlm_layer4.rttex",
            "game/bg_rlm_layer3.rttex",
            "game/bg_rlm_layer2.rttex",
            "game/bg_rlm_sparkle.rttex",
            "game/bg_rlm_layer1.rttex",
        ],
        70 => &[
            "game/bg_bh_sky.rttex",
            "game/bg_bh_sta.rttex",
            "game/bg_bh_pivot.rttex",
            "game/bg_bh_ring1.rttex",
            "game/bg_bh_ring2-4.rttex",
            "game/bg_bh_ring3.rttex",
            "game/bg_bh_hal.rttex",
            "game/bg_bh_fx.rttex",
        ],
        71 => &[GEMS],
        72 => &[
            "game/bg_hhvn_sky.rttex",
            "game/bg_hhvn_layer1.rttex",
            "game/bg_hhvn_layer2.rttex",
            "game/bg_hhvn_layer3.rttex",
            "game/bg_hhvn_layer4.rttex",
            "game/bg_hhvn_car_a.rttex",
            "game/bg_hhvn_car_b.rttex",
        ],
        73 => &[
            "game/bg_im_sky.rttex",
            "game/bg_im_cloud01.rttex",
            "game/bg_im_cloud02.rttex",
            "game/bg_im_hill.rttex",
            "game/bg_im_smalltemple.rttex",
            "game/bg_im_foreground3.rttex",
            "game/bg_im_foreground2.rttex",
            "game/bg_im_cornerleft.rttex",
            "game/bg_im_cornerright.rttex",
            "game/bg_im_fog.rttex",
        ],
        _ => &[],
    }
}

/// How wide one of `SetupScrollingBackground`'s layers is drawn.
#[derive(Clone, Copy)]
enum Fit {
    Screen,
    Height,
    /// Its own size times the scale it was given.
    Scale,
}
/// The arguments of `SetupScrollingBackground` that most scenes leave alone.
#[derive(Clone, Copy)]
struct Strip {
    fit: Fit,
    overlap: f32,
    /// Moves down on screens wider than 4:3.
    aspect: bool,
    gap: Option<f32>,
    /// Pixels a second by itself.
    speed: f32,
}
const PLAIN: Strip = Strip { fit: Fit::Screen, overlap: 0., aspect: false, gap: None, speed: 0. };
const SIZED: Strip = Strip { fit: Fit::Scale, ..PLAIN };

struct Builder<'a> {
    w: f32,
    h: f32,
    sizes: Sizes<'a>,
    out: Scene,
    /// Something it needs is not installed.
    missing: bool,
}
impl Builder<'_> {
    fn size(&mut self, name: &str) -> [f32; 2] {
        (self.sizes)(name).unwrap_or_else(|| {
            self.missing = true;
            [1.; 2]
        })
    }
    fn add(&mut self, layer: Layer) {
        self.size(layer.texture);
        self.out.layers.push(layer);
    }
    /// A picture over the whole screen.
    fn stretched(&mut self, texture: &'static str, depth: i32) {
        let [tw, th] = self.size(texture);
        let mut layer = Layer::new(texture, depth, [0.; 2], UPPER_LEFT, 1.);
        layer.scale = [self.w / tw, self.h / th];
        self.add(layer);
    }
    fn sky(&mut self, texture: &'static str) {
        self.stretched(texture, 99999);
    }
    /// `SetupScrollingBackground`.
    fn strip(&mut self, depth: i32, texture: &'static str, scale: f32, rate: f32, at: [f32; 2], how: Strip) {
        let (w, h) = (self.w, self.h);
        let [tw, th] = self.size(texture);
        let size = match how.fit {
            Fit::Screen => w / tw,
            Fit::Height => h / th,
            Fit::Scale => scale,
        };
        let down = if how.aspect { th * (w / h - 4. / 3.) } else { 0. };
        let mut layer = Layer::new(texture, depth, [at[0], at[1] + down], DOWN_LEFT, size).follow(scale * rate);
        layer = layer.across(tw * size, how.overlap, -w, w);
        if let Some(gap) = how.gap {
            (layer.mode, layer.wrap[0]) = (Mode::Spaced(gap), false);
        }
        layer.velocity[0] = how.speed;
        self.add(layer);
    }
    /// A picture as wide as the screen at its top left corner.
    fn top(&mut self, texture: &'static str, depth: i32) {
        let scale = self.w / self.size(texture)[0];
        self.add(Layer::new(texture, depth, [0.; 2], UPPER_LEFT, scale));
    }
    /// In front of the world, along the bottom.
    fn nearest(&mut self, texture: &'static str, below: f32) {
        let scale = self.w / self.size(texture)[0];
        self.out.front.push(Layer::new(texture, 0, [0., self.h + below], DOWN_LEFT, scale));
    }
    /// Two pictures at the edges of the world.
    fn edges(&mut self, [left, right]: [&'static str; 2], depth: i32, scale: f32, [out, up]: [f32; 2], width: f32) {
        for (texture, x, anchor) in [(left, -out, DOWN_LEFT), (right, width + out, DOWN_RIGHT)] {
            let mut layer = Layer::new(texture, depth, [x, up], anchor, scale);
            layer.mode = Mode::World;
            self.add(layer);
        }
    }
    /// Weathers 62 and 67: three copies side by side.
    fn trio(&mut self, texture: &'static str, depth: i32, rate: f32, overlap: f32, y: f32, anchor: [f32; 2]) {
        let width = self.size(texture)[0];
        let k = self.w / width;
        for i in 0..3 {
            let at = [(i - 1) as f32 * (width - overlap) * k, self.h * y];
            self.add(Layer::new(texture, depth, at, anchor, k).follow(k * rate));
        }
    }
    /// Weathers 61 and 64: one picture in the middle and another at both sides.
    fn ships(&mut self, middle: &'static str, side: &'static str, s: f32) {
        let off = (self.size(middle)[0] + self.size(side)[0]) * s * 0.5 - 1.;
        let (x, y) = (self.w * 0.5, self.h * 0.05);
        for (texture, x) in [(middle, x), (side, x - off), (side, x + off)] {
            self.add(Layer::new(texture, 400, [x, y], UPPER, s).follow(5. * s));
        }
    }
}

impl Scene {
    fn r(&mut self, lo: f32, hi: f32) -> f32 {
        self.seed = self.seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        lo + (hi - lo) * ((self.seed >> 33) as f32 / (1u64 << 31) as f32)
    }
    /// A whole number from `lo` up to but not including `hi`.
    fn whole(&mut self, lo: i32, hi: i32) -> i32 {
        (self.r(lo as f32, hi as f32) as i32).min(hi - 1)
    }

    /// Nothing for other weathers, or when art is missing. `world` is the width of the world in
    /// pixels.
    pub fn build(id: u16, view: &View, world: f32, sizes: Sizes, seed: u64) -> Option<Self> {
        let names = textures(id);
        if names.is_empty() {
            return None;
        }
        let [w, h] = view.size;
        let out = Self {
            fill: [0, 0, 0, 255],
            layers: Vec::new(),
            front: Vec::new(),
            gems: Vec::new(),
            flock: Flock::default(),
            seed,
        };
        let mut b = Builder { w, h, sizes, out, missing: false };
        let s = w / 1024.;
        match id {
            49 | 50 => {
                b.out.fill = [0xf2, 0x82, 0x24, 255];
                let near = (w / h + s) * 0.5;
                let small = Strip { gap: Some(s * 750.), ..SIZED };
                let soft = Strip { overlap: 0.5, ..PLAIN };
                b.sky(names[0]);
                let (sky, fit, back) = if id == 49 { (0.8, Fit::Scale, 1.) } else { (1., Fit::Height, 1.1) };
                b.strip(1000, names[1], s, 2.5, [0., h * sky], Strip { fit, ..soft });
                b.strip(900, names[2], s, 3.75, [0., h * back], soft);
                b.strip(800, names[3], 0.75, 12.5, [near * 666. * 0.75, h * 1.02], small);
                b.strip(700, names[4], 0.75, 12.5, [0., h * 1.02], small);
                b.nearest(names[5], 4.);
            }
            53 => {
                b.sky(names[0]);
                b.top(names[1], 10000);
                b.strip(9000, names[2], s, 10., [0., h], Strip { aspect: true, ..PLAIN });
                let mut starts = [0.; 3];
                for v in &mut starts {
                    *v = b.out.r(0., std::f32::consts::TAU);
                }
                let sway = |clock| Life::Sway { push: s * 0.2, clock };
                let at = [-128. * s + 0.75 * (w + 256. * s), (h + 128. * s) * 0.1];
                let mut dragon = Layer::new(names[3], 800, at, CENTER, 0.9 * s).follow(5. * s);
                dragon.sheet = [5., 1.];
                dragon.frames = (&[0, 1, 2, 3, 4, 3, 2, 1], 0.15);
                b.add(dragon.living(sway(starts[0])));
                let scale = h / b.size(names[4])[1];
                b.add(Layer::new(names[4], 200, [w * 0.5, h], DOWN, scale).follow(5. * s));
                let (one, two) = (b.size(names[5])[0] * s, b.size(names[6])[0] * s * 0.55);
                let wisp = Layer::new(names[5], 100, [one, h * 0.25], RIGHT, s).follow(2. * s);
                b.add(wisp.living(sway(starts[1])));
                let wisp = Layer::new(names[6], 100, [two, h * 0.3], LEFT, s).follow(2. * s);
                b.add(wisp.living(sway(starts[2])));
                b.nearest(names[7], 2.);
            }
            54 => {
                let tall = h / 768.;
                b.sky(names[0]);
                let scale = h * 0.8 / b.size(names[1])[1];
                b.add(Layer::new(names[1], 99999, [w * 0.5, 0.], UPPER, scale));
                let width = b.size(names[2])[0] * s * 1.15;
                let mut far = Layer::new(names[2], 1000, [w * -0.15, h * 0.65], DOWN_LEFT, 1.).follow(s * 0.8);
                far.scale = [s * 1.15, tall * 1.15];
                b.add(far.across(width, 0., -w * 1.15, w * 1.15));
                let width = b.size(names[3])[0] * s;
                let mut grid = Layer::new(names[3], 900, [w * 0.5, h * 1.3], DOWN, 1.).follow(3. * s);
                grid.scale = [s, tall];
                b.add(grid.across(width, 0., 0., w));
                let scale = w / b.size(names[4])[0];
                let near = Layer::new(names[4], 200, [w * 0.5, h], DOWN_LEFT, scale).follow(6. * s);
                b.add(near.across(w, 0., -w, w));
            }
            55 => {
                b.sky(names[0]);
                b.strip(90, names[1], s, 0., [0., h * 0.75], PLAIN);
                b.strip(9000, names[2], s, 10., [0., h], Strip { overlap: 2., aspect: true, ..PLAIN });
                b.add(Layer::new(names[3], -1, [w * 0.5, h], DOWN, s).follow(5. * s));
            }
            58 => {
                b.sky(names[0]);
                b.strip(9000, names[1], s, 0., [0., h], PLAIN);
                b.strip(90, names[2], s, 10., [0., h], Strip { overlap: 2., aspect: true, ..PLAIN });
                b.edges([names[3], names[4]], 10, s, [0.; 2], world);
            }
            59 => {
                b.sky(names[0]);
                b.strip(9000, names[1], s, 0., [0., h * 0.75], PLAIN);
                b.strip(90, names[2], s, 5., [0., h], Strip { overlap: 2., aspect: true, ..PLAIN });
                let scale = w / b.size(names[3])[0];
                let city = Layer::new(names[3], 0, [0., (h - h * (h / 1080.)) * 0.5], UPPER_LEFT, scale);
                b.add(city.follow(10. * s).across(w, 0.1, -w, w));
            }
            60 => {
                b.sky(names[0]);
                b.sky(names[1]);
                b.strip(0, names[2], s, 1., [0., h - 60.], PLAIN);
                b.strip(0, names[3], s, 0.2, [0., h], PLAIN);
            }
            61 => {
                b.sky(names[0]);
                b.add(Layer::new(names[1], 9000, [w * 0.5, h * -0.1], UPPER, s));
                let width = b.size(names[2])[0] * s;
                let hills = Layer::new(names[2], 900, [0., h * 0.25], UPPER_LEFT, s).follow(2. * s);
                b.add(hills.across(width, 1., -w, w));
                b.ships(names[3], names[4], s);
                b.strip(0, names[5], s, 10., [0., h * 1.5], Strip { overlap: 1., ..SIZED });
            }
            64 => {
                b.sky(names[0]);
                b.add(Layer::new(names[1], 9000, [w * 0.5, h * -0.1], UPPER, s));
                b.ships(names[2], names[3], s);
                b.strip(0, names[4], s, 10., [0., h * 1.3], Strip { overlap: 1., aspect: true, ..PLAIN });
            }
            62 => {
                b.sky(names[0]);
                b.top(names[1], 9000);
                for (name, depth, rate, overlap) in
                    [(names[2], 900, 2., 90.), (names[3], 400, 5., 20.), (names[4], 0, 10., 20.)]
                {
                    b.trio(name, depth, rate, overlap, 1., DOWN_LEFT);
                }
            }
            67 => {
                b.sky(names[0]);
                b.top(names[1], 9000);
                for (name, depth, rate, overlap, y) in
                    [(names[2], 900, 2., 90., 0.05), (names[3], 400, 5., 20., 0.05), (names[4], 0, 10., 20., 0.175)]
                {
                    b.trio(name, depth, rate, overlap, y, UPPER_LEFT);
                }
            }
            63 => {
                b.sky(names[0]);
                let scale = w / b.size(names[1])[0];
                b.add(Layer::new(names[1], 9000, [0.; 2], UPPER_LEFT, scale).across(w, 0., -w, w));
                b.strip(900, names[2], s * 0.5, 10., [0., h * 0.6], SIZED);
                let (middle, side) = (b.size(names[3])[0], b.size(names[4])[0]);
                let off = (middle + side) * s * 0.5 - 1.;
                let (x, y) = (w * 0.5, h * 0.05);
                let mut sides = Layer::new(names[4], 100, [x - off, y], UPPER, s).follow(15. * s);
                sides = sides.across(side * s, 0., 0., w + off);
                sides.wrap[0] = false;
                b.add(sides);
                b.add(Layer::new(names[3], 90, [x, y], UPPER, s).follow(15. * s));
                b.strip(9, names[5], s, 25., [0., h], PLAIN);
            }
            65 => {
                let k = s * 0.75;
                let [tw, th] = b.size(names[7]);
                for i in -4..4 {
                    let at = [-2. * tw * k, (th * k - 2.) * i as f32];
                    let mut stars = Layer::new(names[7], 9999, at, UPPER_LEFT, k);
                    stars.parallax = [10. * k; 2];
                    stars = stars.across(tw * k, 2., -2. * tw * k, w);
                    b.add(stars);
                }
                for (i, name) in [names[0], names[1]].into_iter().enumerate() {
                    let [tw, th] = b.size(name);
                    let k = h / th;
                    let x = if i == 0 { 0. } else { w - tw * k };
                    b.add(Layer::new(name, 400, [x, 0.], UPPER_LEFT, k));
                }
                let k = s * 0.6;
                let cracks = [[-450., 60., 0.], [-650., -200., 1.1], [100., -140., 0.7], [90., -410., 1.3], [-470., -440., 2.27]];
                for (i, [x, y, phase]) in cracks.into_iter().enumerate() {
                    let at = [w * 0.5 + k * x, h * 0.5 + k * y];
                    let layer = Layer::new(names[2 + i], 398 - i as i32, at, UPPER_LEFT, k);
                    b.add(layer.living(Life::Bob { home: at[1], phase, turns: 1. }));
                }
            }
            66 => {
                b.sky(names[0]);
                for (p, name) in [(1, names[1]), (2, names[2]), (3, names[3])] {
                    let [tw, th] = b.size(name);
                    let mut k = w / tw;
                    if p == 2 {
                        k = k.max(0.8);
                    }
                    let mut layer = Layer::new(name, (8 - p) * 50, [0., h], DOWN_LEFT, k).follow(p as f32);
                    if p == 2 {
                        (layer.at, layer.anchor) = ([w * 0.5, h * k], DOWN);
                        layer.limit = Some([h, (th * k).max(h)]);
                    } else {
                        // The right bound is the height of the screen in the original too.
                        layer = layer.across(tw * k, 0., 0., h);
                        layer.velocity[0] = if p == 1 { -20. } else { 20. };
                        layer.at[1] = if p == 1 { h * 0.9 } else { h };
                    }
                    b.add(layer);
                }
                for _ in 0..8 {
                    let name = names[b.out.whole(4, 7) as usize];
                    let far = b.out.whole(0, 2) == 0;
                    let reach = b.size(name)[0] * s;
                    let scale = [0; 2].map(|_| s * b.out.r(0.75, 1.1) * 0.5);
                    let at = [b.out.r(-reach, w + reach), b.out.r(h * 0.05, h * 0.5)];
                    let mut cloud = Layer::new(name, if far { 350 } else { 250 }, at, LEFT, 1.);
                    cloud.scale = scale;
                    (cloud.bounds, cloud.wrap[0]) = ([-reach, 0., w + reach, h], true);
                    cloud.velocity[0] = -s * b.out.r(20., 50.);
                    let alpha = b.out.whole(200, 255) as u8;
                    cloud.tint = if far { [0xfe, 0xe8, 0xd8, alpha] } else { [255, 255, 255, alpha] };
                    b.add(cloud);
                }
            }
            68 => {
                b.sky(names[0]);
                b.strip(9000, names[1], s, 8., [0., h * 0.28], SIZED);
                b.strip(8000, names[2], s, 12., [0., h * 1.15], Strip { fit: Fit::Height, ..PLAIN });
                let (middle, side) = (b.size(names[3])[0] * s, b.size(names[4])[0] * s);
                let off = (middle + side) * 0.5;
                let (x, y) = (w * 0.5, h * 0.28);
                let docks = [(3, 0.), (4, -off), (4, off), (4, -off - side), (4, off + side)];
                for (name, off) in docks {
                    b.add(Layer::new(names[name], 7000, [x + off, y], UPPER, s).follow(20. * s));
                }
                let ship = Layer::new(names[5], 6000, [x, h * 0.1], UPPER, s * 0.75).follow(25. * 0.75 * s);
                b.add(ship.living(Life::Sway { push: s * 0.25, clock: 0. }));
                b.edges([names[6], names[7]], 5000, s, [2., 25.], world);
                b.strip(4000, names[8], s, 60., [0., h], Strip { aspect: true, ..SIZED });
            }
            69 => b.spirits(names, s),
            70 => b.black_hole(names, s),
            71 => {
                b.size(GEMS);
                b.out.fill = [0x32, 0x2c, 0x27, 255];
                let area = [0, 1].map(|i| view.size[i] / view.zoom);
                for _ in 0..100 {
                    let at = [0, 1].map(|i| view.origin[i] + b.out.r(0., area[i]));
                    let gem = b.out.gem(at);
                    b.out.gems.push(gem);
                }
            }
            72 => {
                let k = s * 0.75;
                let wide = Strip { overlap: 0.5, ..SIZED };
                b.sky(names[0]);
                for (name, x, y, depth, rate) in [
                    (names[1], 0., 1., 900, 25.),
                    (names[2], 0., 0.83, 1000, 6.),
                    (names[3], -0.15, 0.64, 1100, 0.),
                    (names[4], 0., 0.67, 1200, 0.),
                ] {
                    b.strip(depth, name, k, rate, [w * x, h * y], wide);
                }
                b.strip(950, names[5], k, 9., [0., h * 0.41], Strip { speed: 10., ..wide });
                b.strip(1050, names[6], k, 3., [0., h * 0.33], Strip { speed: -5., ..wide });
            }
            73 => {
                let k = h / 1080.;
                b.sky(names[0]);
                let plain = Strip { overlap: 0.5, ..SIZED };
                let small = |speed: f32| Strip { gap: Some(0.), speed, ..plain };
                for (name, depth, rate, how) in [
                    (names[1], 8000, 0., small(-10.)),
                    (names[2], 7000, 0., small(-20.)),
                    (names[3], 6000, 10., plain),
                    (names[4], 5000, 20., plain),
                    (names[5], 4000, 0., small(-30.)),
                    (names[6], 3000, 30., plain),
                ] {
                    b.strip(depth, name, k, rate, [0., h], how);
                }
                b.edges([names[7], names[8]], 10, k, [0.; 2], world);
                b.stretched(names[9], 5);
            }
            _ => {}
        }
        if b.missing {
            return None;
        }
        b.out.layers.sort_by_key(|l| std::cmp::Reverse(l.depth));
        Some(b.out)
    }

    /// `drift` is the way of the camera since the last frame, times `dt`.
    pub fn step(&mut self, dt: f32, drift: [f32; 2], view: &View) {
        for layer in self.layers.iter_mut().chain(&mut self.front) {
            layer.step(dt, drift);
        }
        self.fly(dt, view);
        self.orbit(view);
        self.fall(dt, view);
    }

    /// One half of the scene; only the colour at the lowest detail.
    pub fn draw<'t>(&self, c: &mut Canvas, view: &View, front: bool, texture: &dyn Fn(&str) -> Option<&'t TextureData>) {
        if !front {
            c.fill(self.fill);
        }
        if view.detail <= 0.1 {
            return;
        }
        for layer in if front { &self.front } else { &self.layers } {
            if let Some(t) = texture(layer.texture) {
                layer.draw(c, t, view);
            }
        }
        if let Some(t) = texture(GEMS).filter(|_| !front) {
            for (i, gem) in self.gems.iter().enumerate() {
                let at = [0, 1].map(|i| (gem.at[i] - view.origin[i]) * view.zoom);
                // They keep their size when the camera zooms.
                let size = 32. * (i as f32 / 100. * 2.8 + 0.2);
                let src = Rect { x: gem.column as f32 * 32., y: 96., w: 32., h: 32. };
                let dst = Rect { x: at[0] - size * 0.5, y: at[1] - size * 0.5, w: size, h: size };
                blit(c, t, src, dst, [255; 4], [false; 2], gem.angle, at);
            }
        }
    }
}

// ---------------------------------------------------------------- 69, Realm of Spirits

const BIRDS: usize = 12;
impl Builder<'_> {
    fn spirits(&mut self, names: &[&'static str], s: f32) {
        let (w, h) = (self.w, self.h);
        let tall = h / 768.;
        self.stretched(names[0], 9000);
        self.stretched(names[1], 1000);
        for (name, depth, rate, overlap, y, anchor) in [
            (names[2], 800, 4., 1., 0., UPPER),
            (names[3], 600, 5., 1.5, 0., UPPER),
            (names[4], 400, 10., 0., 0., UPPER),
            (names[9], 0, 30., 1., h, DOWN),
        ] {
            let k = w / self.size(name)[0];
            let gap = w - overlap;
            let left = w * 0.5 - 2.5 * gap;
            for i in 0..5 {
                let mut layer = Layer::new(name, depth, [left + i as f32 * gap, y], anchor, k).follow(k * rate);
                (layer.bounds, layer.wrap[0]) = ([left, 0., left + 5. * gap, h], true);
                self.add(layer);
            }
        }
        let bob = |home, phase| Life::Bob { home, phase, turns: 0.5 };
        self.add(Layer::new(names[6], 200, [w * 0.5, 0.], UPPER, tall).living(bob(0., 0.)));
        let y = 200. * tall;
        self.add(Layer::new(names[7], 100, [w * 0.5, y], UPPER_LEFT, tall).living(bob(y, 1.)));
        let [tw, th] = self.size(names[8]);
        for i in 0..32 {
            let bounds = [-tw * s, h * 0.3 - th * tall, w + tw * s, h + th * tall];
            let at = [self.out.r(bounds[0], bounds[2]), bounds[3]];
            let scale = self.out.whole(1, 5) as f32 * tall;
            let mut spark = Layer::new(names[8], 50 + i, at, CENTER, scale).follow(40. + 0.25 * i as f32);
            (spark.bounds, spark.wrap) = (bounds, [true; 2]);
            spark.velocity[1] = -self.out.r(25., 50.) * tall;
            self.add(spark.living(Life::Spark));
        }
        for i in 0..BIRDS {
            let sheet = self.size(names[5]).map(|v| (v / 32.).max(1.));
            let mut bird = Layer::new(names[5], 300 + i as i32, [0.; 2], UPPER, 0.);
            bird.sheet = sheet;
            bird.frames = (&[0, 1, 2], 0.1);
            bird.tint[3] = 0;
            let life = self.out.perch([s, tall], 0.);
            (bird.at, bird.life) = (life.from, Life::Bird(life));
            self.add(bird);
        }
    }
}
impl Scene {
    const FAR: [f32; 2] = [125., 25.];
    /// Where a bird starts next; it leaves ten to eleven seconds later.
    fn perch(&mut self, k: [f32; 2], clock: f32) -> Bird {
        let from = [450. * k[0], 150. * k[1] + self.r(0., 100.)];
        let way = [0, 1].map(|i| Self::FAR[i] * k[i] - from[i]);
        Bird { from, speed: way[0].hypot(way[1]) / 5., leaves: clock + 10. + self.r(0., 1.) }
    }
    fn fly(&mut self, dt: f32, view: &View) {
        let k = [view.size[0] / 1024., view.size[1] / 768.];
        if !self.layers.iter().any(|l| matches!(l.life, Life::Bird(_))) {
            return;
        }
        self.flock.since += dt;
        self.flock.active |= self.flock.since > 10.;
        if !self.flock.active {
            return;
        }
        let (count, mut done) = (self.flock.count, true);
        let birds = self.layers.iter_mut().filter(|l| matches!(l.life, Life::Bird(_)));
        for layer in birds.take(count) {
            let Life::Bird(bird) = &layer.life else { continue };
            if layer.clock < bird.leaves {
                done = false;
                continue;
            }
            let way = [0, 1].map(|i| Self::FAR[i] * k[i] - bird.from[i]);
            let length = way[0].hypot(way[1]).max(1.);
            for i in 0..2 {
                layer.at[i] += way[i] / length * bird.speed * dt;
            }
            let flown = (layer.at[0] - bird.from[0]).hypot(layer.at[1] - bird.from[1]);
            let left = 1. - (flown / length).clamp(0., 1.);
            layer.tint[3] = (left * 255.) as u8;
            layer.scale = k.map(|k| k * left);
            done &= left <= 0.;
        }
        if done {
            for i in 0..self.layers.len() {
                if matches!(self.layers[i].life, Life::Bird(_)) {
                    let bird = self.perch(k, self.layers[i].clock);
                    let layer = &mut self.layers[i];
                    (layer.at, layer.tint[3], layer.life) = (bird.from, 0, Life::Bird(bird));
                }
            }
            self.flock = Flock { count: self.whole(6, 13) as usize, ..Flock::default() };
        }
    }
}

// ---------------------------------------------------------------- 70, Black Hole

const HALO: &str = "game/bg_bh_hal.rttex";
impl Builder<'_> {
    fn black_hole(&mut self, names: &[&'static str], k: f32) {
        let (w, h) = (self.w, self.h);
        let hole = [w * 0.5, h * 0.5 * 0.575 * k];
        let halo = [w * 0.5, h * 0.5 * 0.42 * k];
        self.sky(names[0]);
        for (name, depth, turn, sheet, frame, glow) in [
            (names[1], 99990, 2., [1., 1.], [0, 0], false),
            (names[2], 9000, 0., [2., 1.], [1, 0], false),
            (names[2], 8500, 0., [2., 1.], [0, 0], true),
            (names[3], 8400, -6., [1., 1.], [0, 0], false),
            (names[4], 8300, 4., [1., 1.], [0, 0], false),
            (names[5], 8200, -2.4, [1., 1.], [0, 0], false),
            (names[6], 8100, 0., [1., 2.], [0, 0], false),
            (names[6], 8000, 0., [1., 2.], [0, 1], true),
        ] {
            let at = if name == HALO { halo } else { hole };
            let mut layer = Layer::new(name, depth, at, CENTER, k).follow(2.5);
            (layer.turn, layer.sheet, layer.frame) = (turn, sheet, frame);
            if glow {
                layer.life = Life::Glow;
            }
            self.add(layer);
        }
        for i in 0..2 {
            let mut comet = Layer::new(names[7], 7000 + i, [0.; 2], CENTER, k);
            (comet.sheet, comet.frame, comet.tint[3]) = ([2., 1.], [i, 0], 0);
            self.add(comet.living(Life::Comet { wait: 37.5 * i as f32 }));
        }
    }
}
impl Scene {
    /// The two lights that follow the front of the ring, from its left end to the right one.
    fn orbit(&mut self, view: &View) {
        let k = view.size[0] / 1024.;
        let Some([x, y]) = self.layers.iter().find(|l| l.texture == HALO).map(|l| l.at) else { return };
        let (left, right) = ([x - 256. * k, y + 24. * k], [x + 256. * k, y + 39. * k]);
        let bottom = [x, y + 80. * k];
        let middle = circle(left, bottom, right);
        let from = |p: [f32; 2]| [p[0] - middle[0], p[1] - middle[1]];
        let angle = |a: [f32; 2], b: [f32; 2]| {
            let cos = (a[0] * b[0] + a[1] * b[1]) / (a[0].hypot(a[1]) * b[0].hypot(b[1]));
            cos.clamp(-1., 1.).acos().to_degrees()
        };
        let start = angle(from(left), from(bottom)) * 1.4;
        let whole = angle(from(left), from(right));
        for layer in &mut self.layers {
            let Life::Comet { wait } = layer.life else { continue };
            let time = layer.clock - wait;
            let part = if time < 0. { 2. } else { time % 67.5 / 60. };
            const SHINE: [[f32; 2]; 6] = [[0., 0.], [0.075, 0.], [0.15, 1.], [0.5, 1.], [0.9, 1.], [1., 0.]];
            layer.tint[3] = if part > 1. { 0 } else { (blend(&SHINE, part) * 255.) as u8 };
            let [dx, dy] = turned(from(left), -start);
            layer.at = [middle[0] + dx, middle[1] + dy];
            layer.pivot = [-dx, -dy];
            layer.angle = start - whole * part;
        }
    }
}
/// The middle of the circle through three points.
fn circle(a: [f32; 2], b: [f32; 2], c: [f32; 2]) -> [f32; 2] {
    let [b, c] = [b, c].map(|p| [p[0] - a[0], p[1] - a[1]]);
    let d = 2. * (b[0] * c[1] - b[1] * c[0]);
    let (bb, cc) = (b[0] * b[0] + b[1] * b[1], c[0] * c[0] + c[1] * c[1]);
    [a[0] + (c[1] * bb - b[1] * cc) / d, a[1] + (b[0] * cc - c[0] * bb) / d]
}

// ---------------------------------------------------------------- 71, Epoch gems

impl Scene {
    fn gem(&mut self, at: [f32; 2]) -> Gem {
        const GRAVITY: f32 = 25.;
        Gem {
            column: self.whole(26, 30),
            at,
            velocity: [self.r(-10., 10.), self.r(GRAVITY * 0.6 - 5., GRAVITY + 5.)],
            angle: self.r(0., 360.),
            turn: self.r(-720., 720.),
        }
    }
    fn fall(&mut self, dt: f32, view: &View) {
        let area = [0, 1].map(|i| view.size[i] / view.zoom);
        let margin = area[0] * 0.0625;
        let low = view.origin.map(|v| v - margin);
        let high = [0, 1].map(|i| view.origin[i] + area[i] + margin);
        for i in 0..self.gems.len() {
            let gem = &mut self.gems[i];
            for axis in 0..2 {
                gem.at[axis] += gem.velocity[axis] * dt;
            }
            gem.angle = (gem.angle + gem.turn * dt) % 360.;
            let [x, y] = gem.at;
            let (across, down) = (self.r(0., area[0]) + view.origin[0], self.r(0., area[1]) + view.origin[1]);
            if x < low[0] {
                self.gems[i].at = [high[0], down];
            } else if x > high[0] {
                self.gems[i].at = [low[0], down];
            } else if y < low[1] {
                self.gems[i].at = [across, high[1]];
            } else if y > high[1] {
                self.gems[i] = self.gem([across, low[1]]);
            }
        }
    }
}

#[cfg(test)]
#[path = "weather_layers_tests.rs"]
mod tests;
