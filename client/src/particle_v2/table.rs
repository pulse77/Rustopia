// SPDX-License-Identifier: MIT
//! What each emitter kind sets, read from `kinds.txt`. That file holds the formulas of 5.63
//! ParticleEmitter::Init `140862b80` and SetInitParticleInfo_Part1..4 (`14086ac20`, `1408c8110`,
//! `14091e1c0`, `14096b390`); `tools/analysis/particle_v2/table.py` writes it and explains the
//! format.
use super::settings::Field;
use crate::emotes::Rand;
use std::sync::{Arc, OnceLock};

/// The last kind.
pub const LAST: u32 = 0x71a;

/// These throw the picture of one of three hats at the target.
pub const MAD_HATTER: u32 = 0x7d;
pub const BUNNY_HAT: u32 = 0xe0;
/// Throws the picture of the item whose number is the emitter's angle (5.63 `140922854`).
pub const THROWN_ITEM: u32 = 0xde;
/// Draws the avatar a second time (5.43 `RenderDuplicatedAvatar` 140fed1e0).
pub const AVATAR: u32 = 0x1dd;
/// These two add a particle to the older system (5.63 `140924e73` and `140963859`).
pub const PAINT_SPLASH: u32 = 0xd2;
pub const OLDER: u32 = 0xfe;

const TEXT: &str = include_str!("kinds.txt");
/// The stars of the Starfire Crown. The tracer cannot follow the particle that three of four copy
/// from the first, so this line is written by hand and the engine's `stars` does the rest. 5.63
/// confirms the emitter, sheet, life, blending and scale; the alpha is from 5.43 only.
pub const STARS: u32 = 0x589;
/// The tracer stops at the item catalogue; the engine's `picture` adds the rest.
const THROWN_ITEM_LINE: &str = "222 num= 1 life= 1 | scale.x= .5 scale.y= .5 spin= 760";
const STARS_LINE: &str = "1417 num= 1 inf= 1 life= .4 every= .2 per= 32 check= 1 | $ + 1 rem i 4 \
    blend= 0 life= .75 scale.x= + .2 * .2 t0 scale.y= + .2 * .2 t0 sheet= game/particles10.rttex 32 \
    curve= alpha 2 0 + .4 * .15 t0 1 0";
/// The inputs of the formulas, by their names in the file.
const INPUTS: [&str; 29] = [
    "px", "py", "ox", "oy", "angle", "tr", "tg", "tb", "tx", "ty", "sx", "sy", "variant", "spx", "spy", "fx", "fy",
    "bm", "count", "net", "elapsed", "toggle", "left", "i", "slot", "tick", "life", "num", "every",
];

/// The state a kind's formulas read.
#[derive(Clone, Debug, Default)]
pub struct Inputs {
    values: [f64; INPUTS.len()],
    /// Milliseconds of the system's clock, for pulses and rainbow colours.
    pub clock: f64,
    rolls: Vec<f64>,
    shared: Vec<f64>,
}
impl Inputs {
    pub fn set(&mut self, name: &str, value: impl Into<f64>) {
        if let Some(i) = INPUTS.iter().position(|n| *n == name) {
            self.values[i] = value.into();
        }
    }
}

#[derive(Debug)]
enum Expr {
    Number(f64),
    Input(usize),
    Roll(usize),
    Shared(usize),
    One(&'static str, Box<Expr>),
    Two(&'static str, Box<[Expr; 2]>),
}
const ONE: [&str; 13] =
    ["int", "sin", "cos", "tan", "sqrt", "abs", "acos", "floor", "sgn", "pulse", "paint", "rainbow", "neg"];
const TWO: [&str; 26] = [
    "+", "-", "*", "/", "&", "^", ">>", ">>>", "<<", "high", "div", "rem", "atan2", "fmod", "fmin", "fmax", ">", "<",
    ">=", "<=", "==", "!=", "u>", "u<", "u>=", "u<=",
];

fn whole(v: f64) -> i32 {
    // Like cvttss2si, except that 32-bit colours wrap.
    v as i64 as i32
}
impl Expr {
    fn value(&self, on: &Inputs) -> f64 {
        match self {
            Self::Number(v) => *v,
            Self::Input(i) => on.values[*i],
            Self::Roll(i) => on.rolls.get(*i).copied().unwrap_or(0.),
            Self::Shared(i) => on.shared.get(*i).copied().unwrap_or(0.),
            Self::One(op, a) => {
                let a = a.value(on);
                match *op {
                    "int" => {
                        let v = a.trunc();
                        if (-2147483648. ..2147483648.).contains(&v) { v } else { f64::from(i32::MIN) }
                    }
                    "sin" => a.sin(),
                    "cos" => a.cos(),
                    "tan" => a.tan(),
                    "sqrt" => a.max(0.).sqrt(),
                    "abs" => a.abs(),
                    "acos" => a.clamp(-1., 1.).acos(),
                    "floor" => a.floor(),
                    "sgn" => if a < 0. { -1. } else { 0. },
                    "pulse" => pulse(on.clock, a),
                    "paint" => f64::from(paint(whole(a))),
                    "rainbow" => f64::from(rainbow(on.clock, a)),
                    _ => 0.,
                }
            }
            Self::Two(op, ab) => {
                let (a, b) = (ab[0].value(on), ab[1].value(on));
                let truth = |v: bool| f64::from(u8::from(v));
                let (x, y) = (whole(a), whole(b));
                let (ux, uy) = (x as u32, y as u32);
                match *op {
                    "+" => a + b,
                    "-" => a - b,
                    "*" => a * b,
                    "/" => if b == 0. { 0. } else { a / b },
                    "&" => f64::from(x & y),
                    "^" => f64::from(x ^ y),
                    ">>" => f64::from(x >> (y & 31)),
                    ">>>" => f64::from(ux >> (uy & 31)),
                    "<<" => f64::from(x.wrapping_shl(uy)),
                    "high" => ((i64::from(x) * i64::from(y)) >> 32) as f64,
                    "div" => f64::from(x.checked_div(y).unwrap_or(0)),
                    "rem" => f64::from(x.checked_rem(y).unwrap_or(0)),
                    "atan2" => a.atan2(b),
                    "fmod" => if b == 0. { 0. } else { a % b },
                    "fmin" => a.min(b),
                    "fmax" => a.max(b),
                    ">" => truth(a > b),
                    "<" => truth(a < b),
                    ">=" => truth(a >= b),
                    "<=" => truth(a <= b),
                    "==" => truth(a == b),
                    "!=" => truth(a != b),
                    "u>" => truth(ux > uy),
                    "u<" => truth(ux < uy),
                    "u>=" => truth(ux >= uy),
                    "u<=" => truth(ux <= uy),
                    _ => 0.,
                }
            }
        }
    }
    /// The value for a field: always finite.
    fn number(&self, on: &Inputs) -> f32 {
        let v = self.value(on) as f32;
        if v.is_finite() { v } else { 0. }
    }
}

/// SinGamePulseByMS `140d0f9c0`.
pub fn pulse(clock: f64, ms: f64) -> f64 {
    if ms < 1. { 0. } else { (clock % ms / ms * 2. * 3.141592).sin() }
}
/// ParticleEmitter::GetPaintballColor `140862a30` as its two callers ask, without alpha: blue,
/// green and red from the highest byte down.
pub(super) fn paint(item: i32) -> u32 {
    match item {
        0xd96 => 0x171b_ef00,
        0xd98 => 0x27e8_ff00,
        0xd9a => 0x1ead_4200,
        0xd9c => 0x8bab_1e00,
        0xd9e => 0xff78_2d00,
        0xda0 => 0xff4b_a900,
        0xda2 => 0x2727_2700,
        0xda4 => 0xe6ff_c100,
        _ => 0,
    }
}
/// AvatarRenderer::CalculateRainbowShift `1403fd390`, packed like `paint`.
fn rainbow(clock: f64, speed: f64) -> u32 {
    let hue = (clock / 1000. * 20. % 360. * 0.005 * speed).rem_euclid(360.);
    let [r, g, b, _] = hue_color(hue as f32);
    u32::from_be_bytes([b, g, r, 255])
}
/// HSVToRGB `14046c1a0` at full saturation and value.
pub fn hue_color(hue: f32) -> [u8; 4] {
    let hue = hue.rem_euclid(360.);
    crate::tile_visuals::rainbow_color(0, 0, std::time::Duration::from_secs_f32(hue / 20.))
}

/// One cell's size: pixels, or the sheet divided into columns and rows.
#[derive(Debug)]
enum Cell {
    Pixels(Expr),
    Grid(Expr, Expr),
}
#[derive(Debug)]
struct NewEmitter {
    kind: Expr,
    at: [Expr; 2],
    angle: Expr,
    sound: bool,
    fields: Vec<(&'static str, Expr)>,
}
#[derive(Debug)]
enum Step {
    Roll { whole: bool, low: Expr, high: Expr },
    Share(Expr),
    Set(&'static str, Expr),
    Frames(Vec<[Expr; 2]>),
    Sheet(Arc<str>, Cell),
    Curve(Field, Vec<Vec<Expr>>),
    Add(NewEmitter),
    Sine(Vec<Expr>),
    ToTarget(Vec<Expr>),
}
#[derive(Debug)]
enum Branch {
    End,
    If(Expr, Box<[Node; 2]>),
    Of(Expr, Vec<(i32, Node)>),
}
#[derive(Debug)]
struct Node {
    steps: Vec<Step>,
    branch: Branch,
}

/// Another emitter a new particle starts.
#[derive(Clone, Debug, PartialEq)]
pub struct Child {
    pub kind: u32,
    pub at: [f32; 2],
    pub angle: f32,
    pub sound: bool,
    pub fields: Vec<(&'static str, f32)>,
}
/// Everything one evaluation gave.
#[derive(Clone, Debug, Default)]
pub struct Made {
    pub fields: Vec<(&'static str, f32)>,
    pub frames: Option<Vec<[i32; 2]>>,
    /// The sheet with its cell size in pixels, or its columns and rows.
    pub sheet: Option<(Arc<str>, Result<f32, [i32; 2]>)>,
    pub curves: Vec<(Field, Vec<(f32, [f32; 4])>)>,
    pub children: Vec<Child>,
    /// Direction, frequency, start, offset, amplitude.
    pub sine: Option<[f32; 6]>,
    pub to_target: Option<[f32; 2]>,
}
impl Made {
    pub fn get(&self, name: &str) -> Option<f32> {
        self.fields.iter().rev().find(|(n, _)| *n == name).map(|(_, v)| *v)
    }
}

impl Node {
    fn run(&self, on: &mut Inputs, rand: &mut Rand, out: &mut Made) {
        for step in &self.steps {
            match step {
                Step::Roll { whole: false, low, high } => {
                    let roll = rand.float(low.number(on), high.number(on));
                    on.rolls.push(f64::from(roll));
                }
                Step::Roll { low, high, .. } => {
                    let (low, high) = (whole(low.value(on)), whole(high.value(on)));
                    let roll = if i64::from(high) - i64::from(low) > i64::from(i32::MAX) || high <= low {
                        low
                    } else {
                        rand.int(low, high)
                    };
                    on.rolls.push(f64::from(roll));
                }
                Step::Share(e) => {
                    let value = e.value(on);
                    on.shared.push(value);
                }
                Step::Set(name, e) => out.fields.push((*name, e.number(on))),
                Step::Frames(list) => {
                    out.frames = Some(list.iter().map(|[x, y]| [x, y].map(|e| e.number(on) as i32)).collect());
                }
                Step::Sheet(file, cell) => {
                    let cell = match cell {
                        Cell::Pixels(e) => Ok(e.number(on)),
                        Cell::Grid(x, y) => Err([x, y].map(|e| e.number(on) as i32)),
                    };
                    out.sheet = Some((file.clone(), cell));
                }
                Step::Curve(field, keys) => {
                    let key = |k: &Vec<Expr>| {
                        let value = |i: usize| k.get(i).map_or(0., |e| e.number(on));
                        (value(0), [value(1), value(2), value(3), value(4)])
                    };
                    out.curves.push((*field, keys.iter().map(key).collect()));
                }
                Step::Add(new) => out.children.push(Child {
                    kind: new.kind.number(on) as u32,
                    at: [new.at[0].number(on), new.at[1].number(on)],
                    angle: new.angle.number(on),
                    sound: new.sound,
                    fields: new.fields.iter().map(|(name, e)| (*name, e.number(on))).collect(),
                }),
                Step::Sine(e) => out.sine = Some(std::array::from_fn(|i| e[i].number(on))),
                Step::ToTarget(e) => out.to_target = Some(std::array::from_fn(|i| e[i].number(on))),
            }
        }
        match &self.branch {
            Branch::End => {}
            Branch::If(test, sides) => sides[usize::from(test.value(on) == 0.)].run(on, rand, out),
            Branch::Of(value, list) => {
                let value = whole(value.value(on));
                if let Some((_, node)) = list.iter().find(|(v, _)| *v == value).or(list.last()) {
                    node.run(on, rand, out);
                }
            }
        }
    }
}

/// One emitter kind.
#[derive(Debug)]
pub struct Kind {
    start: Node,
    particle: Node,
    /// The sheets its particles can use besides the default one.
    pub sheets: Vec<Arc<str>>,
}
impl Kind {
    /// ParticleEmitter::Init.
    pub fn start(&self, angle: f32, rand: &mut Rand) -> Made {
        let (mut on, mut out) = (Inputs::default(), Made::default());
        on.set("angle", angle);
        self.start.run(&mut on, rand, &mut out);
        out
    }
    /// SetInitParticleInfo for one particle.
    pub fn particle(&self, mut on: Inputs, rand: &mut Rand) -> Made {
        let mut out = Made::default();
        on.rolls.clear();
        on.shared.clear();
        self.particle.run(&mut on, rand, &mut out);
        out
    }
    /// The kind has no settings of its own: in the original its caller supplies them.
    pub fn bare(&self) -> bool {
        self.particle.steps.is_empty() && matches!(self.particle.branch, Branch::End)
    }
}

struct Reader {
    words: std::iter::Peekable<std::str::Split<'static, char>>,
    sheets: Vec<Arc<str>>,
}
impl Reader {
    fn word(&mut self) -> Option<&'static str> {
        self.words.next()
    }
    fn count(&mut self) -> Option<usize> {
        self.word()?.parse().ok()
    }
    fn expect(&mut self, word: &str) -> Option<()> {
        (self.word()? == word).then_some(())
    }
    fn expr(&mut self) -> Option<Expr> {
        let word = self.word()?;
        if let Some(i) = INPUTS.iter().position(|n| *n == word) {
            return Some(Expr::Input(i));
        }
        if let Some(op) = TWO.iter().copied().find(|n| *n == word) {
            return Some(Expr::Two(op, Box::new([self.expr()?, self.expr()?])));
        }
        if let Some(op) = ONE.iter().copied().find(|n| *n == word) {
            return Some(Expr::One(op, Box::new(self.expr()?)));
        }
        if let Some(i) = word.strip_prefix('r').and_then(|n| n.parse().ok()) {
            return Some(Expr::Roll(i));
        }
        if let Some(i) = word.strip_prefix('t').and_then(|n| n.parse().ok()) {
            return Some(Expr::Shared(i));
        }
        word.parse().ok().map(Expr::Number)
    }
    fn exprs(&mut self, n: usize) -> Option<Vec<Expr>> {
        (0..n).map(|_| self.expr()).collect()
    }
    fn inner(&mut self) -> Option<Node> {
        self.expect("(")?;
        let node = self.node()?;
        self.expect(")")?;
        Some(node)
    }
    /// Up to the closing bracket, the bar or the end of the line.
    fn node(&mut self) -> Option<Node> {
        let (mut steps, mut branch) = (Vec::new(), Branch::End);
        while let Some(&word) = self.words.peek() {
            if matches!(word, ")" | "|") {
                break;
            }
            self.words.next();
            steps.push(match word {
                "R" | "I" => Step::Roll { whole: word == "I", low: self.expr()?, high: self.expr()? },
                "$" => Step::Share(self.expr()?),
                "?" => {
                    branch = Branch::If(self.expr()?, Box::new([self.inner()?, self.inner()?]));
                    break;
                }
                "#" => {
                    let value = self.expr()?;
                    let n = self.count()?;
                    let list = (0..n).map(|_| Some((self.word()?.parse().ok()?, self.inner()?)));
                    branch = Branch::Of(value, list.collect::<Option<_>>()?);
                    break;
                }
                "frames=" => {
                    let n = self.count()?;
                    Step::Frames((0..n).map(|_| Some([self.expr()?, self.expr()?])).collect::<Option<_>>()?)
                }
                "sheet=" | "sheet*" => {
                    let name = self.word()?;
                    let file = match self.sheets.iter().find(|s| &***s == name) {
                        Some(file) => file.clone(),
                        None => {
                            self.sheets.push(name.into());
                            self.sheets.last()?.clone()
                        }
                    };
                    let first = self.expr()?;
                    Step::Sheet(file, if word == "sheet=" { Cell::Pixels(first) } else { Cell::Grid(first, self.expr()?) })
                }
                "curve=" => {
                    let (field, values) = match self.word()? {
                        "velocity" => (Field::Velocity, 2),
                        "velocity.x" => (Field::VelocityX, 1),
                        "angle" => (Field::Angle, 1),
                        "spin" => (Field::RotationRate, 1),
                        "scale" => (Field::Scale, 2),
                        "alpha" => (Field::Alpha, 1),
                        "at" => (Field::WorldPos, 2),
                        _ => return None,
                    };
                    let n = self.count()?;
                    Step::Curve(field, (0..n).map(|_| self.exprs(values + 1)).collect::<Option<_>>()?)
                }
                "add=" => {
                    let kind = self.expr()?;
                    let at = [self.expr()?, self.expr()?];
                    let angle = self.expr()?;
                    let sound = self.count()? != 0;
                    let n = self.count()?;
                    let fields = (0..n).map(|_| Some((self.word()?.strip_suffix('=')?, self.expr()?)));
                    Step::Add(NewEmitter { kind, at, angle, sound, fields: fields.collect::<Option<_>>()? })
                }
                "sine=" => Step::Sine(self.exprs(6)?),
                "to_target=" => Step::ToTarget(self.exprs(2)?),
                name => Step::Set(name.strip_suffix('=')?, self.expr()?),
            });
        }
        Some(Node { steps, branch })
    }
}

fn read(line: &'static str) -> Option<Kind> {
    let (_, rest) = line.split_once(' ')?;
    let mut reader = Reader { words: rest.trim_end().split(' ').peekable(), sheets: Vec::new() };
    let start = if *reader.words.peek()? == "|" {
        Node { steps: Vec::new(), branch: Branch::End }
    } else {
        reader.node()?
    };
    reader.expect("|")?;
    let particle = reader.node()?;
    reader.words.next().is_none().then_some(Kind { start, particle, sheets: reader.sheets })
}

/// A supported kind. Each line is read when its kind is first used.
pub fn kind(id: u32) -> Option<&'static Kind> {
    static KINDS: OnceLock<Vec<(&'static str, OnceLock<Option<Kind>>)>> = OnceLock::new();
    if id == 0 || id > LAST {
        return None;
    }
    let all = KINDS.get_or_init(|| {
        let mut lines = vec![""; LAST as usize + 1];
        for line in TEXT.lines().filter(|l| !l.starts_with('#')).chain([STARS_LINE, THROWN_ITEM_LINE]) {
            let id = line.split(' ').next().and_then(|n| n.parse::<usize>().ok());
            if let Some(slot) = id.and_then(|id| lines.get_mut(id)) {
                *slot = line;
            }
        }
        lines.into_iter().map(|line| (line, OnceLock::new())).collect()
    });
    let (line, kind) = &all[id as usize];
    kind.get_or_init(|| read(*line)).as_ref()
}

/// Every field name the file uses, for a check that the engine knows them all.
#[cfg(test)]
pub fn names() -> [std::collections::BTreeSet<&'static str>; 2] {
    let mut out: [std::collections::BTreeSet<&'static str>; 2] = Default::default();
    fn walk(node: &Node, own: &mut std::collections::BTreeSet<&'static str>, new: &mut std::collections::BTreeSet<&'static str>) {
        for step in &node.steps {
            match step {
                Step::Set(name, _) => _ = own.insert(*name),
                Step::Add(e) => new.extend(e.fields.iter().map(|(name, _)| *name)),
                _ => {}
            }
        }
        match &node.branch {
            Branch::End => {}
            Branch::If(_, sides) => sides.iter().for_each(|n| walk(n, own, new)),
            Branch::Of(_, list) => list.iter().for_each(|(_, n)| walk(n, own, new)),
        }
    }
    for kind in (1..=LAST).filter_map(kind) {
        let [own, vars] = &mut out;
        walk(&kind.particle, own, vars);
        let mut none = Default::default();
        walk(&kind.start, vars, &mut none);
    }
    out
}
