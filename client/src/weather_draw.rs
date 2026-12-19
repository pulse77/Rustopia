//! Draws the scene tables and particles onto the world canvas.
use super::{
    Settings, View, effective,
    scenes::{self, ISLANDS, Kind, Op, SHARDS, kind_textures, recipe},
    settings,
    sim::{COMET, P, WOLF, Sim, comet, hash, line_height, span, wrap},
    textures,
};
use crate::{
    assets::TextureData,
    items::ItemDatabase,
    render::{Canvas, Rect, Resources, WHITE},
    tile_visuals::item_color,
    world::World,
};
use Kind::*;
use std::{collections::HashMap, f32::consts::TAU};

/// Proton SinPulse: -1..1 over a period in milliseconds.
fn pulse(time: f32, ms: f32) -> f32 {
    (time * 1000. / ms * TAU).sin()
}
fn byte(v: f32) -> u8 {
    (v.clamp(0., 1.) * 255.) as u8
}
fn fade(a: f32) -> [u8; 4] {
    [255, 255, 255, byte(a)]
}
/// `ConvertToValidSky`: avoid near-black channels, optionally invert.
pub(super) fn sky_color(color: u32, invert: bool) -> [f32; 3] {
    let c = item_color(color);
    std::array::from_fn(|i| {
        let v = c[i].max(20);
        (if invert { 255 - v } else { v }) as f32
    })
}
/// Left edge of a hill or cloud strip, floored as in Windows 14012d6dc. Measured in
/// native 2.994: only the snow scenes scale parallax by zoom.
pub(super) fn strip_x(id: u16, camera: f32, par: f32, zoom: f32, drift: f32) -> f32 {
    let follow = if matches!(id, 11 | 12 | 13 | 20) { zoom } else { 1. };
    -(camera * par * follow + drift).ceil()
}
fn cell(x: usize, y: usize, size: f32) -> Rect {
    Rect { x: x as f32 * size, y: y as f32 * size, w: size, h: size }
}
fn size(t: &TextureData) -> [f32; 2] {
    [t.original_width as f32, t.original_height as f32]
}
fn whole(t: &TextureData) -> Rect {
    let [w, h] = size(t);
    Rect { x: 0., y: 0., w, h }
}

/// Borrowed inputs shared by every scene primitive.
pub(crate) struct Draw<'a> {
    pub sim: &'a Sim,
    pub world: &'a World,
    pub db: &'a ItemDatabase,
    pub res: &'a Resources,
    pub textures: &'a HashMap<String, TextureData>,
    pub sky: &'a crate::render::WorldSky,
    pub view: View,
}

impl Draw<'_> {
    fn tex(&self, name: &str) -> Option<&TextureData> {
        self.textures.get(name).or_else(|| self.res.textures.get(name))
    }
    /// Draw one half of a scene. Returns false when the ordinary sky should be used.
    pub fn render(&self, c: &mut Canvas, active: u16, front: bool) -> bool {
        let id = effective(self.world, active);
        let ops = recipe(id);
        let needed = textures(id);
        // Unknown ID, or art missing from this install: keep the world readable.
        if ops.is_empty() || !needed.is_empty() && needed.iter().all(|t| self.tex(t).is_none()) {
            return false;
        }
        let split = ops.iter().position(|o| matches!(o, Op::Front)).unwrap_or(ops.len());
        if !front {
            c.fill([0, 0, 0, 255]);
        }
        let mut set = settings(self.world, id);
        // An item this catalogue does not know becomes dirt (Windows 140145528).
        if id == 29 && self.db.records.get(set.items[0] as usize).is_none() {
            set.items[0] = 2;
        }
        for op in if front { &ops[split..] } else { &ops[..split] } {
            let essential = matches!(op, Op::Fill(_) | Op::Sky(..) | Op::Kind(Stuff(_) | Haze(_) | Party | Blocks));
            // The lowest detail keeps only the sky, as each native Render does.
            if self.view.detail > 0.1 || essential {
                self.op(c, op, id, &set);
            }
        }
        true
    }
    /// The one-second white fade that follows every background change.
    pub fn fade(&self, c: &mut Canvas) {
        if self.sim.fade > 0. {
            c.rect(self.frame(), fade(self.sim.fade));
        }
    }
    fn frame(&self) -> Rect {
        Rect { x: 0., y: 0., w: self.view.size[0], h: self.view.size[1] }
    }
    fn screen(&self, p: [f32; 2]) -> [f32; 2] {
        std::array::from_fn(|i| (p[i] - self.view.origin[i]) * self.view.zoom)
    }
    fn tiled(&self, c: &mut Canvas, t: &TextureData, at: [f32; 2], size: [f32; 2], tint: [u8; 4]) {
        if size[0] < 1. {
            return;
        }
        let mut x = at[0].rem_euclid(size[0]) - size[0];
        while x < self.view.size[0] {
            let (a, b) = (x.round(), (x + size[0]).round());
            c.texture(t, Rect { x: a, y: at[1], w: b - a, h: size[1] }, tint);
            x += size[0];
        }
    }
    fn full(&self, c: &mut Canvas, name: &str, tint: [u8; 4]) {
        if let Some(t) = self.tex(name) {
            c.texture(t, self.frame(), tint);
        }
    }
    /// Centre-anchored atlas cell or whole image.
    fn sprite(&self, c: &mut Canvas, t: &TextureData, src: Rect, at: [f32; 2], size: f32, rot: f32, tint: [u8; 4], flip: bool) {
        let (w, h) = (size, size * src.h / src.w);
        let reach = w + h;
        if tint[3] == 0 || (0..2).any(|i| at[i] < -reach || at[i] > self.view.size[i] + reach) {
            return;
        }
        c.blit_rotated(t, src, Rect { x: at[0] - w * 0.5, y: at[1] - h * 0.5, w, h }, tint, flip, rot, at);
    }
    fn image(&self, c: &mut Canvas, name: &str, at: [f32; 2], k: f32, rot: f32, tint: [u8; 4]) {
        let Some(t) = self.tex(name) else { return };
        let [w, h] = size(t).map(|v| v * k);
        if rot == 0. {
            c.texture(t, Rect { x: at[0] - w * 0.5, y: at[1] - h * 0.5, w, h }, tint);
        } else {
            self.sprite(c, t, whole(t), at, w, rot, tint, false);
        }
    }

    fn op(&self, c: &mut Canvas, op: &Op, id: u16, set: &Settings) {
        let View { size: [w, h], origin, zoom, detail } = self.view;
        let time = self.sim.time;
        let (s, k) = (w / 512., w / 1024.);
        // Modern art: a 16:9 design frame covering the screen, registered to its bottom.
        let frame = w.max(h * 16. / 9.);
        let top = |y: f32| h - frame * 9. / 16. * (1. - y);
        match *op {
            Op::Front => {}
            Op::Fill(color) => c.fill(item_color(color)),
            Op::Kind(kind) => self.kind(c, kind, id, set),
            Op::Sky(t, y, part, tint) => {
                if let Some(t) = self.tex(t) {
                    c.texture(t, Rect { x: 0., y: y * h, w, h: part * h }, item_color(tint));
                }
            }
            Op::Strip { t, span, off, par, drift, tint, top } => {
                let Some(t) = self.tex(t) else { return };
                let [tw, th] = size(t);
                let width = w * span;
                let height = th * width / tw;
                // Windows 14012d6dc floors the (negative) parallax shift before wrapping.
                let x = strip_x(id, origin[0], par, zoom, drift * s * time);
                let y = if top { off * s } else { h + 2. + off * s - height };
                // Half-width art (44) still repeats once per screen.
                let step = width.max(w);
                let mut x = x.rem_euclid(step) - step;
                while x < w {
                    c.texture(t, Rect { x, y, w: width, h: height }, item_color(tint));
                    x += step;
                }
            }
            Op::Ground(t, y, speed, tint) => {
                let Some(t) = self.tex(t) else { return };
                let [tw, th] = size(t);
                let height = th * w / tw;
                self.tiled(c, t, [self.sim.scroll * speed, y * h - height], [w, height], item_color(tint));
            }
            Op::Pic { t, at, k: scale, align, tint, spin } => {
                let Some(image) = self.tex(t) else { return };
                let q = size(image).map(|v| v * scale * k);
                let p = [at[0] * w + (0.5 - align[0]) * q[0], at[1] * h + (0.5 - align[1]) * q[1]];
                self.image(c, t, p, scale * k, if spin == 0. { 0. } else { spin * time + 0.01 }, item_color(tint));
            }
            Op::Slide(t, x, par, step) => {
                let Some(t) = self.tex(t) else { return };
                let height = size(t)[1] * w / size(t)[0];
                let mut x = x * k - origin[0] * par;
                if step > 0. {
                    x = x.rem_euclid(step * w) - step * w;
                }
                while x < w {
                    c.texture(t, Rect { x, y: h - height, w, h: height }, WHITE);
                    if step == 0. {
                        break;
                    }
                    x += step * w;
                }
            }
            Op::Wide(t) => {
                if let Some(t) = self.tex(t) {
                    c.texture(t, Rect { x: 0., y: -10. * k, w: 2. * w, h }, WHITE);
                }
            }
            Op::Alternate(t, base, y, par, odd) => {
                let Some(t) = self.tex(t) else { return };
                let [tw, th] = size(t).map(|v| v * frame / base);
                let mut x = (-origin[0] * par * zoom + if odd { tw } else { 0. }).rem_euclid(tw * 2.) - tw * 2.;
                while x < w {
                    c.texture(t, Rect { x: x.round(), y: top(y), w: (x + tw).round() - x.round(), h: th }, WHITE);
                    x += tw * 2.;
                }
            }
            Op::Art { t, base, y, par, drift } => {
                let Some(t) = self.tex(t) else { return };
                let [tw, th] = size(t).map(|v| v * frame / base);
                if par == 0. {
                    c.texture(t, Rect { x: (w - tw) * 0.5, y: top(y), w: tw, h: th }, WHITE);
                } else if tw < frame * 0.999 || drift > 0. {
                    self.tiled(c, t, [-origin[0] * par * zoom - drift * k * time, top(y)], [tw, th], WHITE);
                } else {
                    // Full paintings do not tile: pan inside an overscan instead.
                    let [gw, gh] = [tw, th].map(|v| v * (1. + par * 0.3));
                    let room = self.world.width as f32 * 32. - w / zoom;
                    let at = if room > 0. { (origin[0] / room).clamp(0., 1.) } else { 0.5 };
                    let x = (w - frame) * 0.5 - (gw - frame) * at;
                    c.texture(t, Rect { x, y: top(y) - (gh - th) * 0.5, w: gw, h: gh }, WHITE);
                }
            }
            Op::Clouds(lo, hi, t) => {
                let (Some(t), true) = (self.tex(t), detail > 0.4) else { return };
                let src = whole(t);
                for cloud in self.sky.clouds().iter().filter(|q| q.depth >= lo && q.depth < hi) {
                    let d = cloud.depth;
                    let dst = Rect {
                        x: (cloud.x * d - origin[0]).round(),
                        y: (cloud.y * d - origin[1]).round(),
                        w: src.w * d,
                        h: src.h * d,
                    };
                    if dst.x < w && dst.y < h && dst.x + dst.w > 0. && dst.y + dst.h > 0. {
                        c.blit_oriented(t, src, dst, fade(d), true, cloud.mirror);
                    }
                }
            }
        }
    }

    fn kind(&self, c: &mut Canvas, kind: Kind, id: u16, set: &Settings) {
        let View { size: [w, h], origin, zoom, detail } = self.view;
        let time = self.sim.time;
        let (s, k) = (w / 512., w / 1024.);
        let parts = &self.sim.parts;
        let names = kind_textures(kind);
        // Kinds without textures of their own draw items, text or rectangles.
        match kind {
            Stuff(front) => return self.stuff(c, id, set, front),
            Party => return self.party(c),
            Digits(front) => return self.digits(c, front),
            Blocks => return self.blocks(c, set),
            Haze(front) => return self.hazes(c, id, set, front),
            Growch(happy) => return self.growch(c, &names, happy),
            _ => {}
        }
        let Some(t) = names.first().and_then(|n| self.tex(n)) else { return };
        match kind {
            Stars => {
                for q in parts.iter().filter(|q| q.state < COMET) {
                    let f = q.state as usize;
                    self.sprite(c, t, cell(f % 4, f / 4, 16.), q.p, 16. * q.s[0], q.rot, q.tint, false);
                }
            }
            Comet => {
                let (at, _) = comet(id, [w, h]);
                let tint = item_color(if id == 16 { 0x64ff_0aff } else { 0xffff_32ff });
                self.image(c, names[1], at, w / 161. / 20., 0., tint);
                c.additive = true;
                for q in parts.iter().filter(|q| q.state == COMET) {
                    self.sprite(c, t, cell(3, 1, 16.), q.p, 16. * q.s[0], 0.01, q.tint, false);
                }
                c.additive = false;
            }
            SunsetWater => {
                let y = h * 0.5 - 4. * s;
                c.texture(t, Rect { x: 0., y, w, h: (size(t)[1] * s).max(h - y) }, WHITE);
            }
            Flakes => {
                let scale = if id == 12 { 0.5 } else { 0.3 } * zoom;
                for q in parts {
                    self.sprite(c, t, cell(15, 3, 32.), self.screen(q.p), 32. * scale, q.rot, WHITE, false);
                }
            }
            Rain(band) => {
                // Drops interleave with the skyline and cloud covers by depth.
                let edges = [0., 0.205, 0.405, 0.605, 2.];
                let (lo, hi) = (edges[band as usize], edges[band as usize + 1]);
                for q in parts.iter().filter(|q| q.depth >= lo && q.depth < hi) {
                    let at = [q.p[0] - origin[0] * q.depth, q.p[1]];
                    self.sprite(c, t, cell(1, 3, 32.), at, 32. * q.s[0], 20., WHITE, false);
                }
            }
            Warp => {
                for q in parts {
                    let f = q.state as usize;
                    self.sprite(c, t, cell(f % 4, f / 4, 16.), q.p, 16. * q.s[0], q.rot, q.tint, false);
                }
            }
            Bats => {
                for q in parts.iter().filter(|q| q.t >= 0.) {
                    let f = [3, 4, 5, 4][(q.t * 16.) as usize % 4];
                    self.sprite(c, t, cell(f, 3, 32.), q.p, 32. * q.s[0], 0., WHITE, q.v[0] < 0.);
                }
            }
            Fences => {
                for i in 0..2 {
                    let Some(t) = self.tex(names[i + if id == 8 { 2 } else { 0 }]) else { continue };
                    let [tw, th] = size(t);
                    let width = [1024., 512.][i] * k;
                    let height = th * width / tw;
                    let y = h + 2. - h * [0.25, 0.125][i];
                    let x = -(origin[0] * [0.2, 0.4][i]).ceil();
                    self.tiled(c, t, [x, y - height], [width, height], WHITE);
                    let color = [if id == 8 { 0x090b_08ff } else { 0xff }, 0x0c18_10ff][i];
                    c.rect(Rect { x: 0., y: (y - k).floor(), w, h }, item_color(color));
                }
            }
            House => {
                let q = w / 256. / 3.;
                let x = q * (128. - 0.03 * origin[0]);
                c.texture(t, Rect { x, y: h * 0.75 - 256. * q, w: 256. * q, h: 256. * q }, WHITE);
            }
            Rays => {
                for q in parts {
                    let [tw, th] = size(t);
                    let dst = Rect { x: q.p[0] - tw * q.s[0] * 0.5, y: q.p[1], w: tw * q.s[0], h: th * q.s[1] };
                    c.blit_rotated(t, whole(t), dst, fade(q.a), false, 350., q.p);
                }
            }
            Twirl => self.image(c, names[0], [w * 0.5, h * 0.5], w.max(h) / 512. * 1.25, time * 45. + 0.01, WHITE),
            Maw => {
                for q in parts {
                    let frame = if q.state == 0 { 8 } else { 10 + q.state as usize };
                    self.sprite(c, t, cell(frame, 3, 32.), self.screen(q.p), 32. * zoom * q.s[0], q.rot + 0.01, WHITE, false);
                }
            }
            Mist(band) => {
                for q in parts.iter().filter(|q| q.state == band) {
                    self.haze(c, t, q);
                }
            }
            Wolves => {
                for q in parts.iter().filter(|q| q.state >= WOLF) {
                    let at = [k * q.p[0], h / 1024. * q.p[1]];
                    self.sprite(c, t, whole(t), at, size(t)[0] * k * q.s[0], 0., fade(q.a), q.flip);
                }
            }
            Cloud(slot) => {
                let Some(t) = self.tex(if id == 37 || id == 33 { names[0] } else { names[1] }) else { return };
                let [tw, th] = size(t);
                for q in parts.iter().filter(|q| q.group == slot) {
                    c.texture(t, Rect { x: q.p[0], y: q.p[1] - th * q.s[1] * 0.5, w: tw * q.s[0], h: th * q.s[1] }, fade(q.a));
                }
            }
            Hearts | Balloons | Shamrocks(_) => {
                let group = if kind == Shamrocks(true) { 9 } else { 8 };
                for q in parts.iter().filter(|q| q.group == group) {
                    let sway = if kind == Balloons { 0. } else { pulse(time + q.depth, q.t) * 14. * k };
                    self.image(c, names[q.state as usize], [q.p[0] + sway, q.p[1]], q.s[0], q.rot + 0.01, WHITE);
                }
            }
            Leaves => {
                for q in parts.iter().filter(|q| q.group == 9) {
                    let x = q.p[0] + pulse(time + q.depth, q.t) * 20. * k;
                    let rot = pulse(time + q.depth * 1.7, q.t) * 15.;
                    self.sprite(c, t, cell(q.state as usize, 5, 32.), [x, q.p[1]], 32. * q.s[0], rot, WHITE, false);
                }
            }
            Ash => {
                for q in parts.iter().filter(|q| q.group == 9) {
                    self.sprite(c, t, cell(3, 0, 32.), q.p, 32. * q.s[0], q.rot, WHITE, false);
                }
            }
            Smoke => {
                // The crater belongs to the first mountain layer (speed 20).
                let crater = [(0.475 * w + self.sim.scroll * 20.).rem_euclid(w), 0.365 * h];
                for q in parts.iter().filter(|q| q.group == 0 && q.t >= 0.) {
                    let [tw, th] = size(t).map(|v| v * q.s[0]);
                    let [x, y] = [crater[0] + q.p[0], crater[1] + q.p[1]];
                    if y + th * 0.5 > 0. {
                        c.texture(t, Rect { x: x - tw * 0.5, y: y - th * 0.5, w: tw, h: th }, fade(0.5));
                    }
                }
            }
            Aurora => {
                // Strips alternate between the two halves; each has its own slow phase.
                for i in 0..60 {
                    let (n, odd) = ((i / 2) as f32, i % 2 == 1);
                    let phase = i as f32 * time / 100.;
                    let wave = 27. * ((n - 3.) * TAU / 16.).sin() + 6. * phase.sin();
                    let x = n * w / 60. + if odd { 0.5 * w } else { 0. };
                    let y = [-171., -97.][odd as usize] * k + wave * k;
                    let hue = pulse(time + span(i, 1, 0., 4.), span(i, 2, 1500., 4000.));
                    let tint = [0, byte(1. - 0.157 * hue.max(0.)), byte(1. + 0.12 * hue.min(0.)), (112. + 16. * phase.sin()) as u8];
                    let height = size(t)[1] * k;
                    c.texture(t, Rect { x: x - 64. * k, y: y - height * 0.5, w: 128. * k, h: height }, tint);
                }
            }
            Plants => {
                let place = |c: &mut Canvas, name: &str, size: [f32; 2], at: [f32; 2], follow: [f32; 2], flip: bool| {
                    let Some(t) = self.tex(name) else { return };
                    let dst = Rect { x: at[0] - origin[0] * follow[0], y: at[1] - origin[1] * follow[1], w: size[0], h: size[1] };
                    if dst.x < w && dst.x + dst.w > 0. && dst.y < h {
                        c.blit_oriented(t, whole(t), dst, WHITE, true, flip);
                    }
                };
                let hill = [w * 10. / 3., h * 1.875];
                place(c, "game/jungle_hills.rttex", hill, [0., -0.3375 * h], [0.4, 0.05], false);
                place(c, "game/jungle_hills2.rttex", hill, [0., -0.3367 * h], [0.4, 0.04], false);
                place(c, names[0], [497. * k; 2], [0.75 * w, 0.0966 * h], [0.4, 0.04], false);
                // 95 rows, nearer ones lower and faster; they do not repeat.
                for i in 0..95 {
                    let tree = if hash(i, 1) < 0.58 { (names[1], [271., 430.]) } else { (names[2], [374., 415.]) };
                    let y = (0.137 + 0.78 * (i as f32 + hash(i, 3)) / 95.) * h;
                    let par = 0.4 + 0.01 * i as f32;
                    place(c, tree.0, tree.1.map(|v| v * k), [hash(i, 2) * w * 4., y], [par, par * 0.1], hash(i, 4) < 0.5);
                }
            }
            JungleFog => {
                for i in 0..4 {
                    let scale = (3. + pulse(time + i as f32, 8000.) * 0.075) * k;
                    let tint = item_color(if i == 3 { 0xc8c8_c8af } else { 0xc8c8_c832 });
                    let [tw, th] = size(t).map(|v| v * scale);
                    c.texture(t, Rect { x: 0., y: i as f32 * 0.25 * h, w: tw, h: th }, tint);
                }
            }
            Ferns => {
                for i in 0..256 {
                    let tw = span(i, 1, 97., 223.) * k;
                    let x = (i as f32 * 128. - 512. + span(i, 3, -40., 40.)) * k - origin[0] * 2.9;
                    if x < w && x + tw > 0. {
                        let dst = Rect { x, y: h + span(i, 2, 0., 8.) * k - tw * 0.5, w: tw, h: tw * 0.5 };
                        c.blit_oriented(t, whole(t), dst, WHITE, true, hash(i, 4) < 0.5);
                    }
                }
            }
            Islands => {
                let q = 0.9 * k;
                let total = w + 256. * q;
                for (n, island) in ISLANDS.iter().enumerate() {
                    let Some(t) = self.tex(island.land) else { continue };
                    let [tw, th] = size(t).map(|v| v * q);
                    let left = -128. * q;
                    let x = wrap(left + island.at[0] * total + self.sim.scroll * 5., left - tw, left + total);
                    // Every island and cloud bobs on its own phase, 12 pixels each way.
                    let bob = |i: usize| {
                        let phase = hash(i, 9) * TAU;
                        12. * k * (phase.cos() - (time + phase).cos())
                    };
                    let y = island.at[1] * h + bob(n * 4);
                    c.texture(t, Rect { x, y, w: tw, h: th }, WHITE);
                    for (m, &(cloud, dx, dy)) in island.clouds.iter().enumerate() {
                        if let Some(t) = self.tex(cloud) {
                            let [cw, ch] = size(t).map(|v| v * q);
                            c.texture(t, Rect { x: x + dx * q, y: island.at[1] * h + bob(n * 4 + m + 1) + dy * th, w: cw, h: ch }, WHITE);
                        }
                    }
                }
            }
            Desert(0) => {
                let scale = (3. + pulse(time, 4000.) * 0.1) * k;
                self.image(c, names[0], [w, 0.05 * h], scale, 0., item_color(0x96c8_ffc8));
            }
            Desert(step) => {
                let Some(t) = self.tex(names[1]) else { return };
                let i = step as usize - 1;
                let scale = s * [0.5, 1.][i];
                let [tw, th] = size(t).map(|v| v * scale);
                let rot = if i == 0 { 195. - 6. * pulse(time, 11000.) } else { 5. * pulse(time, 7500.) };
                let tint = if i == 0 { [0, 0, 0, 255] } else { WHITE };
                let y = h + 2. + [-264., -206.][i] * s;
                let mut x = -(origin[0] * [0.2, 0.4][i]).rem_euclid(w) - w;
                while x < w * 2. {
                    let at = [x + [60., 490.][i] * s, y];
                    c.blit_rotated(t, whole(t), Rect { x: at[0] - tw * 0.6, y: at[1] - th, w: tw, h: th }, tint, false, rot, at);
                    x += w;
                }
            }
            // --- approximate modern sets ---
            Hole => {
                let at = [w * 0.5, h * 0.45];
                self.image(c, names[0], at, k * 1.2, 0., WHITE);
                for (name, spin) in [(names[2], 6.), (names[3], -9.), (names[1], 14.)] {
                    self.image(c, name, at, 0.7 * k, time * spin + 0.01, WHITE);
                }
                // Both sheets hold two animation frames.
                let f = (time * 2.) as usize % 2;
                for (name, grid) in [(names[4], [2, 1]), (names[5], [1, 2])] {
                    let Some(t) = self.tex(name) else { continue };
                    let [tw, th] = size(t);
                    let (fw, fh) = (tw / grid[0] as f32, th / grid[1] as f32);
                    let src = Rect { x: if grid[0] == 2 { f as f32 * fw } else { 0. }, y: if grid[1] == 2 { f as f32 * fh } else { 0. }, w: fw, h: fh };
                    let q = k * 0.55;
                    c.blit(t, src, Rect { x: at[0] - fw * q * 0.5, y: at[1] - fh * q * 0.5, w: fw * q, h: fh * q }, WHITE, true);
                }
            }
            Shards => {
                if let Some(t) = self.tex("game/bg_cir_layer8.rttex") {
                    let side = 480. * k;
                    let mut y = 0.;
                    while y < h {
                        self.tiled(c, t, [-origin[0] * 0.05, y], [side; 2], WHITE);
                        y += side;
                    }
                }
                let at = [[0.22, 0.28], [0.78, 0.25], [0.5, 0.5], [0.2, 0.74], [0.8, 0.74]];
                for (i, (name, [x, y])) in SHARDS.iter().zip(at).enumerate() {
                    let i = i as f32;
                    let p = [x * w - origin[0] * 0.02, y * h + pulse(time + i, 5000. + i * 400.) * 10. * k];
                    self.image(c, name, p, 0.5 * k, 0., WHITE);
                }
                for (name, right) in [("game/bg_cir_layer1.rttex", false), ("game/bg_cir_layer2.rttex", true)] {
                    if let Some(t) = self.tex(name) {
                        let width = 800. / 900. * h;
                        c.texture(t, Rect { x: if right { w - width } else { 0. }, y: 0., w: width, h }, WHITE);
                    }
                }
            }
            Beams => {
                let hue = |phase: f32, a: f32| -> [u8; 4] {
                    let q = |o: f32| byte(0.5 + 0.5 * ((time * 0.25 + phase + o) * TAU).sin());
                    [q(0.), q(0.33), q(0.66), byte(a)]
                };
                c.fill([16, 10, 32, 255]);
                let beat = pulse(time, 3000.);
                self.full(c, names[1], hue(0., 0.6));
                self.full(c, names[2], hue(0.2, 0.6 + 0.3 * beat));
                self.full(c, names[3], hue(0.5, 0.6 - 0.3 * beat));
                self.full(c, names[if (time * 2.) as u32 & 1 == 0 { 4 } else { 5 }], hue(0.7, 0.4));
                for x in [0.12, 0.88] {
                    self.image(c, names[6], [x * w, 0.92 * h], 0.6 * k, 0., hue(x, 0.85));
                }
            }
            Paws => {
                for i in 0..16 {
                    let y = wrap(hash(i, 1) * h + span(i, 2, 15., 35.) * k * time, -40., h + 40.);
                    let x = wrap(hash(i, 3) * w + pulse(time + i as f32, 5000.) * 20. * k - origin[0] * 0.5, -40., w + 40.);
                    self.image(c, names[0], [x, y], span(i, 4, 0.12, 0.25) * k, hash(i, 5) * 360. + 20. * time, fade(0.75));
                }
            }
            Waves => {
                let t = names[(time * 2.) as usize % 3];
                self.op(c, &Op::Art { t, base: 1920., y: -0.1, par: 0.1, drift: 0. }, id, set);
            }
            RlmBats => {
                for i in 0..8 {
                    let x = wrap(hash(i, 1) * w - span(i, 2, 20., 50.) * k * time, -40., w + 40.);
                    let y = span(i, 3, 0.1, 0.5) * h + pulse(time + i as f32, 2500.) * 12. * k;
                    let f = [0, 1, 2, 1][((time * 6.) as usize + i) % 4];
                    self.sprite(c, t, cell(f, 0, 32.), [x, y], 32. * k, 0., WHITE, false);
                }
            }
            Stuff(_) | Party | Digits(_) | Blocks | Haze(_) | Growch(_) => unreachable!("handled above"),
        }
        let _ = detail;
    }

    fn haze(&self, c: &mut Canvas, t: &TextureData, q: &P) {
        let mut tint = q.tint;
        tint[3] = byte(q.a);
        if tint[3] > 0 {
            let [w, h] = [size(t)[0] * q.s[0], size(t)[1] * q.s[1]];
            let mut x = q.p[0].rem_euclid(w) - w;
            while x < self.view.size[0] {
                let (a, b) = (x.round(), (x + w).round());
                c.blit_oriented(t, whole(t), Rect { x: a, y: q.p[1], w: b - a, h }, tint, true, q.flip);
                x += w;
            }
        }
    }
    /// The skyline stands halfway through the rear haze; half the haze covers the world.
    fn hazes(&self, c: &mut Canvas, id: u16, set: &Settings, front: bool) {
        let View { size: [w, h], origin, detail, .. } = self.view;
        if !front {
            let [r, g, b] = set.color.map(|v| v / 2);
            c.fill([r, g, b, 255]);
            if id == 31 {
                self.full(c, "game/sunset.rttex", WHITE);
            }
        }
        if detail <= 0.1 || front && detail < 0.6 {
            return;
        }
        let Some(t) = self.tex("game/haze.rttex") else { return };
        let list: Vec<_> = self.sim.parts.iter().filter(|q| (q.state == 1) == front).collect();
        let (far, near) = list.split_at(if front { 0 } else { list.len() / 2 });
        // Back hazes cover the sky; native pixels show the front ones adding light instead.
        c.additive = front;
        for q in far {
            self.haze(c, t, q);
        }
        if let (false, 31, Some(city)) = (front, id, self.tex("game/city2_skyline.rttex")) {
            let height = size(city)[1] * w / size(city)[0];
            let x = -(origin[0] * 0.8).ceil();
            self.tiled(c, city, [x, h + 2. - height], [w, height], WHITE);
        }
        for q in near {
            self.haze(c, t, q);
        }
        c.additive = false;
    }

    fn stuff(&self, c: &mut Canvas, id: u16, set: &Settings, front: bool) {
        if !front && id != 71 {
            // An item's seed is the following record; its two colours paint the sky.
            let seed = self.db.records.get(set.items[0] as usize | 1);
            let base = match seed {
                Some(seed) if id != 19 => {
                    let a = sky_color(seed.seed_color, set.invert);
                    let b = sky_color(seed.seed_overlay_color, set.invert);
                    let u = 0.5 - 0.5 * (self.sim.time / 10. * std::f32::consts::PI).cos();
                    std::array::from_fn(|i| (a[i] + (b[i] - a[i]) * u) as u8)
                }
                _ => {
                    let [r, g, b, _] = item_color(0xf2a4_5aff);
                    [r, g, b]
                }
            };
            c.fill([base[0], base[1], base[2], 255]);
        }
        if self.view.detail <= 0.1 {
            return;
        }
        let parts = &self.sim.parts;
        for (i, q) in parts.iter().enumerate() {
            if id == 41 && (i >= parts.len() / 2) != front {
                continue;
            }
            let second = id == 41 && q.state == 1 && set.items[1] != 0;
            self.item(c, set.items[second as usize], self.screen(q.p), 32. * q.s[0] * self.view.zoom, q.rot, q.flip);
        }
    }
    /// Rotatable counterpart of `tile_visuals::draw_icon`; `at` is the centre.
    fn item(&self, c: &mut Canvas, id: u16, at: [f32; 2], size: f32, rot: f32, flip: bool) {
        let Some(item) = self.db.records.get(id as usize) else { return };
        if item.action == 19 && !matches!(item.id, 0x263 | 0x1167) {
            let Some(t) = self.textures.get("game/seed.rttex") else { return };
            for (column, row, color, alpha) in [
                (item.seed_base, 0, item.seed_color, 1.),
                (item.seed_overlay, 1, item.seed_overlay_color, 0.6),
            ] {
                let mut tint = item_color(color);
                tint[3] = (tint[3] as f32 * alpha) as u8;
                self.sprite(c, t, cell(column as usize, row, 16.), at, size * 0.5, rot, tint, flip);
            }
        } else if let Some((t, src)) = crate::tile_visuals::icon_source(self.textures, item) {
            self.sprite(c, t, src, at, size, rot, WHITE, flip);
        }
    }

    fn party(&self, c: &mut Canvas) {
        let (p, time) = (&self.sim.party, self.sim.time);
        let [r, g, b] = p.back.map(|v| v as u8);
        c.fill([r, g, b, 255]);
        if p.cols == 0 || self.view.detail <= 0.1 {
            return;
        }
        let side = self.view.size[0] / p.cols as f32 + 2.;
        for (i, q) in p.cells.iter().enumerate().filter(|(_, q)| q[3] > 0.) {
            let (x, y) = ((i % p.cols) as f32, (i / p.cols) as f32);
            let dx = pulse(time, 1000. / p.cols as f32 * x + 2000.) * p.amp[0];
            let dy = pulse(time, 800. / p.rows as f32 * y + 1800.) * p.amp[1];
            let r = Rect { x: x * side + dx, y: y * side + dy, w: side - 2., h: side - 2. };
            c.rect(r, [q[0] as u8, q[1] as u8, q[2] as u8, byte(q[3])]);
        }
    }

    fn digits(&self, c: &mut Canvas, front: bool) {
        let scale = if front { 0.7 } else { 0.4 } * self.view.zoom;
        let [w, h] = self.view.size;
        for text in &self.sim.texts[front as usize] {
            for (i, ch) in text.text.iter().enumerate() {
                let p = self.screen([text.p[0], text.p[1] - i as f32 * line_height(front)]);
                if p[0] < -32. || p[0] > w || p[1] < -32. || p[1] > h {
                    continue;
                }
                let mut tint = match (front, i) {
                    (false, 0) => item_color(0x51bc_5bff),
                    (false, _) => item_color(0x0a5f_06ff),
                    (true, 0) => [240; 4],
                    (true, _) => [0, 218, 62, 255],
                };
                // Front strings fade as their head leaves the bottom, over their own length.
                if front {
                    let past = self.screen(text.p)[1] - h;
                    tint[3] = byte(1. - past / (text.text.len() as f32 * line_height(true) * self.view.zoom));
                }
                let mut buffer = [0; 4];
                let glyph = char::from(*ch).encode_utf8(&mut buffer);
                c.text(&self.res.normal, glyph, p[0], p[1], scale, tint, false);
            }
        }
    }

    /// One background item repeated on the world grid. Only background-like actions are legal.
    fn blocks(&self, c: &mut Canvas, set: &Settings) {
        let View { size: [w, h], origin, zoom, .. } = self.view;
        let side = 32. * zoom;
        let chosen = self.db.records.get(set.items[0] as usize).filter(|i| matches!(i.action, 18 | 22 | 23 | 28));
        let Some(item) = chosen.or_else(|| self.db.records.get(14)) else { return };
        let [left, top] = origin.map(|v| -(v * zoom).rem_euclid(side));
        let mut y = top;
        while y < h {
            let mut x = left;
            while x < w {
                let (a, b) = (x.round(), y.round());
                let dst = Rect { x: a, y: b, w: (x + side).round() - a, h: (y + side).round() - b };
                // Smart-edged items show their fully surrounded frame, so the sky is seamless.
                let sheet = self.textures.get(&format!("game/{}", String::from_utf8_lossy(&item.texture)));
                match sheet {
                    Some(t) if matches!(item.texture_type, 2 | 5) => {
                        c.blit(t, cell(item.texture_x as usize, item.texture_y as usize, 32.), dst, WHITE, false);
                    }
                    // 5.43 Background_Blocks::Render is empty and its real draw path is not
                    // recovered, so this keeps the main sheet rather than the `_icon` sheet.
                    Some(t) => {
                        let [x, y] = crate::tile_visuals::icon_frame(item);
                        c.blit(t, cell(x as usize, y as usize, 32.), dst, WHITE, false);
                    }
                    None => {}
                }
                x += side;
            }
            y += side;
        }
    }

    /// Growch 00b08880 and the happy variant 00b0a7c4, standing at the world centre.
    fn growch(&self, c: &mut Canvas, names: &[&str], happy: bool) {
        let (time, z) = (self.sim.time, self.view.zoom);
        let saw = |lo: f32, hi: f32, up: f32, down: f32, at: f32| {
            let (a, b) = ((hi - lo) / up, (hi - lo) / down);
            let u = (time + at).rem_euclid(a + b);
            if u < a { lo + u * up } else { hi - (u - a) * down }
        };
        let (arm, legs, head, lift);
        if happy {
            arm = saw(-50., 10., 120., 120., 0.);
            let hop = (arm + 20.).max(0.);
            legs = [hop * -0.25; 2];
            (head, lift) = (arm / 6., hop * -0.5);
        } else {
            arm = saw(-45., 45., 90., 90., 0.);
            legs = [saw(-8., 0., 60., 20., 0.), saw(-8., 0., 60., 20., 0.27)];
            (head, lift) = (saw(-6., 6., 34., 16., 0.), -legs[0].max(legs[1]));
        }
        let centre = [self.world.width as f32 * 16., self.world.height as f32 * 16. + 6. + lift];
        let base = self.screen(centre);
        // `grip` is the native rotation offset: the joint, relative to the aligned origin.
        let mut part = |name: &str, frames: f32, frame: f32, at: [f32; 2], align: [f32; 2], rot: f32, grip: [f32; 2]| {
            let Some(t) = self.tex(name) else { return };
            let [tw, th] = size(t);
            let src = Rect { x: frame * tw / frames, y: 0., w: tw / frames, h: th };
            let p = [base[0] + at[0] * z, base[1] + at[1] * z];
            let joint = [p[0] + grip[0] * z, p[1] + grip[1] * z];
            let dst = Rect { x: p[0] - src.w * z * align[0], y: p[1] - src.h * z * align[1], w: src.w * z, h: src.h * z };
            c.blit_rotated(t, src, dst, WHITE, false, rot, joint);
        };
        let flap = if happy { -legs[0] } else { 0. };
        part(names[1], 2., 0., [-48., legs[0] + 28.], [0.5, 0.], flap, [0.; 2]);
        part(names[1], 2., 1., [48., legs[1] + 28.], [0.5, 0.], -flap, [0.; 2]);
        part(names[0], 1., 0., [0.; 2], [0.5, 0.5], 0., [0.; 2]);
        if happy {
            part(names[2], 4., 2., [-10., -13.], [1., 1.], arm, [-32., -48.]);
            part(names[2], 4., 3., [40., -13.], [0., 1.], -arm, [32., -52.]);
        } else {
            part(names[2], 4., 0., [2., -93.], [1., 0.], arm, [-68., 39.]);
            part(names[2], 4., 1., [-2., -93.], [0., 0.], arm, [64., 40.]);
        }
        part(names[3], 2., happy as u8 as f32, [20., -100. + head], [0.5, 0.5], 0., [0.; 2]);
    }
}
#[allow(unused_imports)]
use scenes as _;
