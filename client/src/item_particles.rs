// SPDX-License-Identifier: MIT
//! The `<ParticleSystems>` of the installed game's XML files (`GameData/ItemRenderers`, and the
//! same elements in `GameData/TileRenderers`): emitters described by data. [`Systems::read`]
//! parses them and [`Systems::recipe`] turns one into a `particle_v2::Recipe` for the values its
//! owner has this frame. `item_renderer.rs` decides which of them run.
//!
//! Evidence. Read in 5.63: `UpdateEmitterVars` 140aa3030 (position, orbit, tile tint and the order
//! copy, random, select), `UpdateEmitterCallback` 140aa1a30 (everything a new particle gets, in
//! this order) and 140a9e2d0 (what a secondary emitter takes from its particle). The loader
//! (`CreateParticleSystemInfo` 14107ea40), the single `VariableUpdateData` functions and the
//! defaults are 5.43 only, unverified in 5.63.
use crate::{
    emotes::Rand,
    item_renderer::{flag, keys, number, numbers, parse, pulse, towards, turned, Emission, Key, Node, Play, Value, Wish},
    particle_v2::{Birth, Curve, Emit, EmitterVars, Field as Driven, Outbox, ParticleSettings, Recipe},
};
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};

/// How a value is drawn at random.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    Number,
    Whole,
    Flag,
}
type Field = (&'static str, Kind, &'static [f32]);
use Kind::{Flag, Number, Whole};

/// The names an `<Emitter>` may set, with what they are otherwise.
const EMITTER: [Field; 20] = [
    ("offset", Number, &[0., 0.]),
    ("rgbTint", Number, &[1., 1., 1.]),
    ("enable", Flag, &[1.]),
    ("offsetFacing", Flag, &[1.]),
    ("useCharacterPos", Flag, &[0.]),
    ("forceXScaling", Flag, &[0.]),
    ("forceYScaling", Flag, &[0.]),
    ("useTargetTileColorForTint", Flag, &[0.]),
    ("randomizeInterval", Flag, &[0.]),
    ("intervalMin", Number, &[0.]),
    ("intervalMax", Number, &[0.]),
    ("emissionInterval", Number, &[0.]),
    ("lifeTime", Number, &[0.]),
    ("infParticles", Flag, &[0.]),
    ("infLifeTime", Flag, &[0.]),
    ("checkParticleNumToEmit", Flag, &[0.]),
    ("particlesPerEmission", Whole, &[0.]),
    ("particlesToEmit", Whole, &[0.]),
    ("delayTimer", Number, &[0.]),
    ("variantId", Whole, &[0.]),
];
/// The names a `<Particle>` may set. `initalRGB` is spelled as in the files.
const PARTICLE: [Field; 47] = [
    ("offset", Number, &[0., 0.]),
    ("targetPosOffset", Number, &[0., 0.]),
    ("targetPos", Number, &[0., 0.]),
    ("worldPos", Number, &[0., 0.]),
    ("relativeToEmitter", Flag, &[0.]),
    ("angRelativeToEmitter", Flag, &[0.]),
    ("isBackgroundParticle", Flag, &[0.]),
    ("inSpecificOrder", Flag, &[0.]),
    ("isBeamParticle", Flag, &[0.]),
    ("rainbowShift", Flag, &[0.]),
    ("useAvatarShadow", Flag, &[0.]),
    ("initalRGB", Number, &[1., 1., 1.]),
    ("finalRGB", Number, &[1., 1., 1.]),
    ("interpolateRGB", Flag, &[0.]),
    ("initialAlpha", Number, &[1.]),
    ("finalAlpha", Number, &[0.]),
    ("interpolateAlpha", Flag, &[0.]),
    ("initialScale", Number, &[1., 1.]),
    ("finalScale", Number, &[0., 0.]),
    ("interpolateScale", Flag, &[0.]),
    ("initialVelocity", Number, &[0., 0.]),
    ("finalVelocity", Number, &[0., 0.]),
    ("interpolateVelocity", Flag, &[0.]),
    ("rotateWithVelocity", Flag, &[0.]),
    ("useGravity", Flag, &[0.]),
    ("gravityVector", Number, &[0., 0.]),
    ("initialAngle", Number, &[0.]),
    ("finalAngle", Number, &[0.]),
    ("interpolateAngle", Flag, &[0.]),
    ("initialRotationRate", Number, &[0.]),
    ("finalRotationRate", Number, &[0.]),
    ("interpolateRotationRate", Flag, &[0.]),
    ("flipX", Flag, &[0.]),
    ("flipY", Flag, &[0.]),
    ("lifeTime", Number, &[1.]),
    ("variantId", Whole, &[0.]),
    ("applyOrbit", Flag, &[0.]),
    ("orbit", Number, &[1., 1.]),
    ("orbitPeriod", Number, &[2.]),
    ("orbitScaleVariation", Number, &[0.3]),
    ("orbitSkew", Number, &[0.]),
    ("orbitStart", Number, &[0.]),
    // Where the particle is within its emission; only read by other names.
    ("particleIndex", Whole, &[0.]),
    ("useTargetDir", Flag, &[0.]),
    // Named by files or by the original's list, without an effect here.
    ("posOffset", Number, &[0., 0.]),
    ("inScreenSpace", Flag, &[0.]),
    ("destroyOnCollision", Flag, &[0.]),
];

/// The values of one emitter or particle, by the names above.
#[derive(Clone, Debug, PartialEq)]
pub struct Vars {
    fields: &'static [Field],
    values: Vec<Value>,
}
impl Vars {
    fn new(fields: &'static [Field]) -> Self {
        Self { fields, values: fields.iter().map(|f| Value::of(f.2)).collect() }
    }
    fn find(&self, name: &str) -> Option<usize> {
        self.fields.iter().position(|f| f.0 == name)
    }
    fn value(&self, name: &str) -> Value {
        self.find(name).map_or(Value::of(&[0.]), |i| self.values[i])
    }
    pub fn get(&self, name: &str) -> f32 {
        self.value(name).at(0)
    }
    pub fn on(&self, name: &str) -> bool {
        self.get(name) != 0.
    }
    pub fn pair(&self, name: &str) -> [f32; 2] {
        let v = self.value(name);
        [v.at(0), v.at(1)]
    }
    pub fn rgb(&self, name: &str) -> [f32; 3] {
        let v = self.value(name);
        [v.at(0), v.at(1), v.at(2)]
    }
    /// Keeps the field's own number of components.
    fn put(&mut self, i: usize, value: Value) {
        let len = self.fields[i].2.len();
        self.values[i] = Value::of(&[0, 1, 2, 3].map(|c| value.at(c))[..len]);
    }
    fn set(&mut self, name: &str, values: &[f32]) {
        if let Some(i) = self.find(name) {
            self.put(i, Value::of(values));
        }
    }
}

/// The variables of a file that its particle systems read and write while they run.
pub type Shared = Arc<Mutex<HashMap<String, Value>>>;

/// What picks the item of a `<Select>`.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Pick {
    PunchCount,
    Variant,
    Random,
    Index,
    Counter,
    /// The game clock in steps of so many milliseconds.
    Every(u64),
}
#[derive(Clone, Debug, PartialEq)]
enum Item {
    Fixed(Value),
    /// A colour variable of the file, 0 to 255.
    Colour(String),
}
/// A number, or the name of the value that holds it.
#[derive(Clone, Debug, PartialEq)]
enum Amount {
    Fixed(f32),
    Named(usize),
}
#[derive(Clone, Debug, PartialEq)]
enum Step {
    /// `<Set name source>`: the file's variable replaces the value.
    Copy(usize, String),
    Random { to: usize, low: Value, high: Value },
    Radial { to: usize, angles: [f32; 2], radii: [f32; 2], target: Option<[f32; 2]> },
    Multiply { to: usize, from: usize, by: Value },
    Select { to: usize, pick: Pick, items: Vec<Item> },
    Sprite { pick: Pick, items: Vec<Option<usize>> },
    Increment { to: usize, from: usize, by: Value },
    /// `<SetVar>`: the file's variable takes the value.
    Tell(String, usize),
}
impl Step {
    /// The original keeps one list for each kind and runs them in this order.
    fn turn(&self) -> u8 {
        match self {
            Self::Copy(..) => 0,
            Self::Random { .. } => 1,
            Self::Radial { .. } => 2,
            Self::Multiply { .. } => 3,
            Self::Select { .. } | Self::Sprite { .. } => 4,
            Self::Increment { .. } => 5,
            Self::Tell(..) => 6,
        }
    }
}
/// `<VectorTo>`: a velocity that reaches a place within a time.
#[derive(Clone, Debug, PartialEq)]
struct Toward {
    to: usize,
    source: usize,
    offset: Option<usize>,
    duration: usize,
    share: Amount,
    angle: Amount,
    up: f32,
    tell: Option<String>,
}
/// `<OrbitOffset>`: the emitter circles its place; periods and times in milliseconds.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Orbit {
    amplitude: [f32; 2],
    period: [f32; 2],
    offset: [f32; 2],
    scale: [f32; 2],
}
impl Orbit {
    /// Where it is, and how near: -1 behind to 1 in front (5.43 `OrbitAnimation::Update`).
    fn at(&self, ms: u64) -> [f32; 3] {
        let time = |i: usize, back: f32| (ms as i64 + (self.offset[i] - back) as i64).max(0) as u64;
        [
            pulse(time(0, 0.), self.period[0]) * self.amplitude[0],
            pulse(time(1, 0.), self.period[1]) * self.amplitude[1],
            pulse(time(0, self.period[0] * 0.25), self.period[0]),
        ]
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Attachment {
    #[default]
    Owner,
    Hand,
    Target,
    /// The target without the owner's scale.
    Target2,
    /// The owner's place; new particles turn with it.
    Rotation,
}
/// The owner's other colour of the tile hit, for new particles.
#[derive(Clone, Copy, Debug, PartialEq)]
enum TileTint {
    Base,
    Overlay,
    Either,
}
/// The yes or no attributes of `<Particle>`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Traits {
    random_frame: bool,
    frame_by_index: bool,
    frame_by_punch: bool,
    life_to_target: bool,
    angle_by_speed: bool,
    velocity_by_speed: bool,
    velocity_by_angle: bool,
    facing: bool,
    parent_angle: bool,
    parent_variant: bool,
    parent_scale: bool,
    /// Flies only sideways, or only up and down.
    level: bool,
    upright: bool,
}
#[derive(Clone, Debug, PartialEq)]
struct Sheet {
    name: String,
    file: Arc<str>,
    size: [f32; 2],
    cells: Vec<[i32; 2]>,
    /// All frames together.
    milliseconds: f32,
}

/// One `<ParticleSystem>`.
#[derive(Clone, Debug)]
pub struct Definition {
    pub name: String,
    /// The list of rules that runs it by itself, and the state it needs there.
    pub update_stage: Option<String>,
    pub update_state: Option<String>,
    /// The list that draws particles with a place of their own in the drawing order.
    pub render_stage: Option<String>,
    secondary: Option<String>,
    on_finish: Vec<String>,
    attachment: Attachment,
    /// Runs only while the hand item is active.
    pub needs_hand: bool,
    /// Runs only on odd, or only on even punches.
    pub odd: Option<bool>,
    orbit: Option<Orbit>,
    emitter: Vars,
    emitter_steps: Vec<Step>,
    particle: Vars,
    steps: Vec<Step>,
    toward: Vec<Toward>,
    curves: Vec<(usize, Vec<Key>)>,
    sprite: Option<usize>,
    /// `eBlendingMode` and `eAlignment`.
    blending: i32,
    alignment: i32,
    tile_tint: Option<TileTint>,
    traits: Traits,
}
/// Every particle system of one file.
#[derive(Clone, Debug, Default)]
pub struct Systems {
    pub list: Vec<Definition>,
    sheets: Vec<Sheet>,
}

/// What the owner of the systems is doing this frame.
#[derive(Clone, Debug)]
pub struct Context {
    /// Where the rules put the system, and the owner's own place.
    pub at: [f32; 2],
    pub own: [f32; 2],
    /// Degrees.
    pub angle: f32,
    pub scale: [f32; 2],
    pub left: bool,
    pub target: [f32; 2],
    /// `mTargetDir`: one long towards the target, for shots; nothing else has one.
    pub aim: [f32; 2],
    /// Where the hand holds something, and the arm's angle on the screen.
    pub hand: ([f32; 2], f32),
    pub hand_active: bool,
    /// Punches since the item was put on.
    pub punches: i32,
    pub speed: [f32; 2],
    /// Seed colours, base and overlay, of the item after the one on the target tile.
    pub tile: Option<[[f32; 3]; 2]>,
    pub tint: [f32; 3],
    pub ms: u64,
    pub custom: Shared,
}
impl Default for Context {
    fn default() -> Self {
        Self {
            at: [0.; 2],
            own: [0.; 2],
            angle: 0.,
            scale: [1.; 2],
            left: false,
            target: [0.; 2],
            aim: [0.; 2],
            hand: ([0.; 2], 0.),
            hand_active: false,
            punches: 0,
            speed: [0.; 2],
            tile: None,
            tint: [1.; 3],
            ms: 0,
            custom: Shared::default(),
        }
    }
}

// ---------------------------------------------------------------- reader

fn quoted(text: &str) -> &str {
    text.trim().trim_matches('"').trim()
}
fn fit(field: Field, text: &str) -> Value {
    if field.1 == Flag {
        return Value::of(&[f32::from(u8::from(flag(text)))]);
    }
    let read = Value::read(text);
    // Text without any number is zero.
    if read.len == 0 { Value::of(&[0.]) } else { read }
}
/// Four files give one number for both ends.
fn range(text: &str) -> [f32; 2] {
    let value = Value::read(text);
    [value.at(0), value.at(1)]
}
fn pick(node: &Node) -> Result<Pick, String> {
    Ok(match node.need("input")? {
        "punchCount" => Pick::PunchCount,
        "variantId" => Pick::Variant,
        "randomNumber" => Pick::Random,
        "particleIndex" => Pick::Index,
        "particleCounter" => Pick::Counter,
        "intervalMS" => {
            let config = node.child("InputConfig").map(|c| c.found("Set")).unwrap_or_default();
            let time = config.iter().find(|s| s.get("name") == Some("timeMS")).map_or(0., |s| number(&s.text));
            Pick::Every(time.max(0.) as u64)
        }
        other => return Err(format!("unknown input {other}")),
    })
}
/// `eAlignment`; the centre for a name nobody knows.
fn alignment(text: &str) -> i32 {
    match text {
        "UPPER_LEFT" => 0,
        "DOWN_CENTER" => 2,
        "UPPER_RIGHT" => 3,
        "DOWN_LEFT" => 4,
        "UPPER_CENTER" => 5,
        "LEFT_CENTER" => 6,
        "DOWN_RIGHT" => 7,
        "RIGHT_CENTER" => 8,
        _ => 1,
    }
}
/// Steps of an element. A name nobody knows changes nothing, as in the original.
fn steps(node: &Node, vars: &mut Vars, sheets: &[Sheet]) -> Result<Vec<Step>, String> {
    let sheet = |text: &str| sheets.iter().position(|s| s.name == quoted(text));
    let mut out = Vec::new();
    for n in &node.children {
        let name = n.get("name").unwrap_or_default().trim();
        if n.tag == "Select" && name == "sprite" {
            let items: Vec<_> = n.children.iter().filter(|i| i.tag == "Item").map(|i| sheet(&i.text)).collect();
            if !items.is_empty() {
                out.push(Step::Sprite { pick: pick(n)?, items });
            }
            continue;
        }
        if n.tag == "SetVar" {
            if let Some(from) = vars.find(n.need("source")?.trim()) {
                out.push(Step::Tell(name.to_owned(), from));
            }
            continue;
        }
        let Some(to) = vars.find(name) else { continue };
        let field = vars.fields[to];
        let named = |name: &str| n.get(name).and_then(|name| vars.find(name.trim()));
        match n.tag.as_str() {
            "Set" => match n.get("source").map(str::trim).filter(|s| !s.is_empty()) {
                Some(source) => out.push(Step::Copy(to, source.to_owned())),
                None => vars.put(to, fit(field, &n.text)),
            },
            "Random" => out.push(Step::Random {
                to,
                low: fit(field, n.need("min")?),
                high: fit(field, n.need("max")?),
            }),
            "RandomRadial" => {
                let base = n.get("baseOffset").map_or(Ok([0.; 2]), numbers::<2>)?;
                out.push(Step::Radial {
                    to,
                    angles: range(n.need("angleRange")?),
                    radii: range(n.need("radiusRange")?),
                    target: (n.get("baseAnglePosition").map(str::trim) == Some("targetPos")).then_some(base),
                });
            }
            "Multiply" => {
                if let Some(from) = named("source") {
                    out.push(Step::Multiply { to, from, by: Value::read(n.need("scale")?) });
                }
            }
            "Increment" => {
                if let Some(from) = named("source") {
                    out.push(Step::Increment { to, from, by: Value::read(n.need("multiplier")?) });
                }
            }
            "Select" => {
                let items = n.children.iter().filter(|i| i.tag == "Item").map(|i| {
                    let text = quoted(&i.text);
                    let name = text.starts_with(|c: char| c.is_ascii_alphabetic()) && field.1 != Flag;
                    if name { Item::Colour(text.to_owned()) } else { Item::Fixed(fit(field, text)) }
                });
                let items: Vec<_> = items.collect();
                if !items.is_empty() {
                    out.push(Step::Select { to, pick: pick(n)?, items });
                }
            }
            _ => {}
        }
    }
    out.sort_by_key(Step::turn);
    Ok(out)
}
fn orbit(node: &Node) -> Option<Orbit> {
    let get = |name: &str| node.children.iter().find(|s| s.get("name") == Some(name)).map(|s| s.text.trim());
    let value = |name: &str, or: f32| get(name).map_or(or, number);
    get("hasOrbit").is_some_and(flag).then(|| Orbit {
        amplitude: [value("hAmplitude", 0.), value("vAmplitude", 0.)],
        period: [value("hOrbitPeriod", 0.), value("vOrbitPeriod", 0.)],
        offset: [value("hTimeOffset", 0.), value("vTimeOffset", 0.)],
        scale: [value("minScale", 1.), value("maxScale", 1.)],
    })
}
fn sheets(data: &Node) -> Result<Vec<Sheet>, String> {
    let mut out = Vec::new();
    for n in data.found("Sprite") {
        let (Some(name), Some(file), Some(size)) = (n.get("name"), n.get("fileName"), n.get("textureSize")) else {
            continue;
        };
        let size = numbers::<2>(size).unwrap_or([number(size); 2]);
        if size.iter().any(|v| !(1. ..=2048.).contains(v)) || crate::media::validate_relative(file).is_err() {
            return Err(format!("bad sprite {name}"));
        }
        let cell = n.get("frame").map_or(Ok([0.; 2]), numbers::<2>)?.map(|v| v as i32);
        out.push(Sheet {
            name: name.to_owned(),
            file: file.into(),
            size,
            cells: vec![cell],
            milliseconds: 1.,
        });
    }
    // The last animation of a sprite gives its frames.
    for n in data.found("SpriteAnimation") {
        let Some(sheet) = n.get("sprite").and_then(|name| out.iter_mut().find(|s| s.name == name)) else { continue };
        let cells = n.children.iter().map(|f| numbers::<2>(&f.text).map(|v| v.map(|v| v as i32)));
        let cells = cells.collect::<Result<Vec<_>, _>>()?;
        if !cells.is_empty() {
            sheet.cells = cells;
            sheet.milliseconds = n.get("animTime").map_or(1., number);
        }
    }
    Ok(out)
}
fn definition(node: &Node, sheets: &[Sheet]) -> Result<Definition, String> {
    let text = |name: &str| node.get(name).map(str::trim).filter(|t| !t.is_empty()).map(str::to_owned);
    let nothing = Node::default();
    let emitter = node.child("Emitter").unwrap_or(&nothing);
    let particle = node.child("Particle").unwrap_or(&nothing);
    let is = |name: &str| particle.get(name).is_some_and(flag);
    let set = |name: &str| {
        let mut all = particle.children.iter().filter(|s| s.tag == "Set");
        all.find(|s| s.get("name") == Some(name)).map(|s| quoted(&s.text))
    };
    let (mut emitter_vars, mut vars) = (Vars::new(&EMITTER), Vars::new(&PARTICLE));
    let emitter_steps = steps(emitter, &mut emitter_vars, &[])?;
    let steps = steps(particle, &mut vars, sheets)?;
    let mut curves = Vec::new();
    for n in particle.children.iter().filter(|n| n.tag == "Curve") {
        if let Some(to) = n.get("name").and_then(|name| vars.find(name.trim())) {
            curves.push((to, keys(n)?));
        }
    }
    let mut toward = Vec::new();
    for n in particle.children.iter().filter(|n| n.tag == "VectorTo") {
        let find = |name: &str| n.get(name).and_then(|name| vars.find(name.trim()));
        let amount = |name: &str, or: f32| match (find(name), n.get(name)) {
            (Some(i), _) => Amount::Named(i),
            (None, text) => Amount::Fixed(text.map_or(or, number)),
        };
        if let (Some(to), Some(source), Some(duration)) = (find("name"), find("source"), find("duration")) {
            toward.push(Toward {
                to,
                source,
                offset: find("offset"),
                duration,
                share: amount("x", 1.),
                angle: amount("angle", 0.),
                up: n.get("upSpeed").map_or(0., number),
                tell: n.get("angleOutVar").map(|t| t.trim().to_owned()).filter(|t| !t.is_empty()),
            });
        }
    }
    let constraint = particle.get("moveConstraint").unwrap_or_default().to_owned();
    Ok(Definition {
        name: node.need("name")?.trim().to_owned(),
        update_stage: text("updateStage"),
        update_state: text("updateState"),
        render_stage: text("renderStage"),
        secondary: text("secondary"),
        on_finish: particle
            .child("OnFinish")
            .map(|f| f.found("ParticleSystemName").iter().map(|n| quoted(&n.text).to_owned()).collect())
            .unwrap_or_default(),
        attachment: match emitter.get("attachment").unwrap_or_default().trim() {
            "handspotRoot" => Attachment::Hand,
            "targetPos" => Attachment::Target,
            "targetPos2" => Attachment::Target2,
            "contextRotation" => Attachment::Rotation,
            _ => Attachment::Owner,
        },
        needs_hand: emitter.get("needsHandItemActive").is_some_and(flag),
        odd: emitter.get("onPunchCount").map(str::trim).filter(|t| !t.is_empty()).map(|t| t == "odd"),
        orbit: emitter.child("OrbitOffset").and_then(orbit),
        emitter: emitter_vars,
        emitter_steps,
        particle: vars,
        steps,
        toward,
        curves,
        sprite: set("sprite").and_then(|name| sheets.iter().position(|s| s.name == name)),
        // Any other name is the ordinary mode (5.43 `ParseBlendingMode` 140b24800).
        blending: match set("blendingMode") {
            Some("ADDITIVE") => 1,
            Some("PREMULTIPLIED_ALPHA") => 2,
            Some("MULTIPLY") => 3,
            Some("DARKEN") => 4,
            _ => 0,
        },
        alignment: set("renderAlignment").map_or(1, alignment),
        tile_tint: set("TintTargetTileColorVariable").filter(|t| !t.is_empty()).map(|t| match t {
            "overlay" => TileTint::Overlay,
            "random" => TileTint::Either,
            _ => TileTint::Base,
        }),
        traits: Traits {
            random_frame: is("randomSpriteFrame"),
            frame_by_index: is("particleIndexSpriteFrame"),
            frame_by_punch: is("alternateSpriteFrameWithPunch"),
            life_to_target: is("autoLifeTimeToTarget"),
            angle_by_speed: is("angleRelativeToPlayerSpeed"),
            velocity_by_speed: is("velocityRelativeToPlayerSpeed"),
            velocity_by_angle: is("VelocityRelativeToParticleAngle"),
            facing: is("usePlayerFacing"),
            parent_angle: is("UseParentEmitterAngle"),
            parent_variant: is("UseParentVariantId"),
            parent_scale: is("UseParentScale"),
            level: constraint == "Horizontal",
            upright: constraint == "Vertical",
        },
    })
}

impl Systems {
    /// The systems of a whole file, of whichever kind.
    pub fn read(xml: &str) -> Result<Self, String> {
        let root = parse(xml)?;
        root.child("Data").map_or(Ok(Self::default()), Self::of)
    }
    /// The systems below a file's `<Data>`.
    pub(crate) fn of(data: &Node) -> Result<Self, String> {
        let nodes: Vec<_> = data.found("ParticleSystems").iter().flat_map(|n| n.found("ParticleSystem")).collect();
        if nodes.is_empty() {
            return Ok(Self::default());
        }
        let sheets = sheets(data)?;
        let list = nodes.into_iter().map(|n| definition(n, &sheets)).collect::<Result<_, _>>()?;
        Ok(Self { list, sheets })
    }
    /// The sheets of its sprites.
    pub fn files(&self) -> impl Iterator<Item = &str> {
        self.sheets.iter().map(|s| &*s.file)
    }
    pub fn find(&self, name: &str) -> Option<usize> {
        self.list.iter().position(|s| s.name == name.trim())
    }
    /// The file's own variables that some system reads or writes.
    pub fn customs(&self) -> Vec<&str> {
        let mut out: Vec<&str> = Vec::new();
        for system in &self.list {
            for step in system.emitter_steps.iter().chain(&system.steps) {
                match step {
                    Step::Copy(_, name) | Step::Tell(name, _) => out.push(name),
                    Step::Select { items, .. } => {
                        out.extend(items.iter().filter_map(|i| match i {
                            Item::Colour(name) => Some(name.as_str()),
                            Item::Fixed(_) => None,
                        }));
                    }
                    _ => {}
                }
            }
            out.extend(system.toward.iter().filter_map(|t| t.tell.as_deref()));
        }
        out.sort_unstable();
        out.dedup();
        out
    }
    /// The values of the emitter for this frame, its place in the world and whether it may run.
    pub fn emitter(&self, index: usize, context: &Context, rand: &mut Rand) -> Emitter {
        let system = &self.list[index];
        let mut vars = system.emitter.clone();
        run(&system.emitter_steps, &mut vars, context, 0, rand, &mut None);
        let orbit = system.orbit.map(|o| (o, o.at(context.ms)));
        let mut tint = vars.rgb("rgbTint");
        if vars.on("useTargetTileColorForTint") {
            if let Some([base, _]) = context.tile {
                tint = [0, 1, 2].map(|i| tint[i] * base[i]);
            }
        }
        let odd = context.punches & 1 != 0;
        let active = match system.odd {
            // Replaces every other condition.
            Some(wanted) => odd == wanted,
            None => vars.on("enable") && (!system.needs_hand || context.hand_active),
        };
        Emitter { at: system.place(&vars, orbit.map(|o| o.1), context), tint, active, orbit: orbit.map(|(o, [.., z])| (z, o.near(z))), vars }
    }
    /// One system with this frame's values, for `particle_v2::System::hold_recipe`.
    /// `behind` places particles that have a place of their own among the parts.
    pub fn recipe(self: &Arc<Self>, index: usize, emitter: &Emitter, behind: bool, context: &Arc<Context>, rand: &mut Rand) -> Arc<Recipe> {
        // A system may name itself or one that names it.
        const DEPTH: usize = 3;
        self.nested(index, emitter, behind, context, rand, DEPTH)
    }
    fn nested(self: &Arc<Self>, index: usize, emitter: &Emitter, behind: bool, context: &Arc<Context>, rand: &mut Rand, depth: usize) -> Arc<Recipe> {
        let system = &self.list[index];
        let mut follow = |name: &String| {
            let next = self.find(name).filter(|_| depth > 0)?;
            let emitter = self.emitter(next, context, rand);
            Some(self.nested(next, &emitter, behind, context, rand, depth - 1))
        };
        let secondary = system.secondary.as_ref().and_then(&mut follow);
        let on_finish = system.on_finish.iter().filter_map(&mut follow).collect();
        let vars = emitter.vars.clone();
        let (systems, owner, orbit, tint) = (self.clone(), context.clone(), emitter.orbit, emitter.tint);
        Arc::new(Recipe {
            kind: 0,
            emitter: Box::new(move |out: &mut EmitterVars, _: &mut Rand| fill(&vars, out)),
            particle: Box::new(move |out: &mut ParticleSettings, birth: &Birth, rand: &mut Rand| {
                systems.born(index, birth, &owner, orbit, tint, rand).settle(&systems, index, behind, out);
            }),
            secondary,
            on_finish,
            runs_on: true,
        })
    }
    /// Whether its particles live only as long as the rules that run it.
    pub fn tied(&self, index: usize) -> bool {
        let particle = &self.list[index].particle;
        particle.on("relativeToEmitter") || particle.on("inSpecificOrder")
    }
}

/// An emitter's values in one frame.
#[derive(Clone, Debug, PartialEq)]
pub struct Emitter {
    pub at: [f32; 2],
    pub tint: [f32; 3],
    pub active: bool,
    /// How near its orbit has it, and the size that gives.
    orbit: Option<(f32, f32)>,
    pub vars: Vars,
}
impl Orbit {
    fn near(&self, z: f32) -> f32 {
        (z + 1.) * 0.5 * (self.scale[1] - self.scale[0]) + self.scale[0]
    }
}
impl Definition {
    /// 5.63 `UpdateEmitterVars` 140aa3030.
    fn place(&self, vars: &Vars, orbit: Option<[f32; 3]>, context: &Context) -> [f32; 2] {
        let [x, y] = vars.pair("offset");
        let scale = context.scale;
        match self.attachment {
            Attachment::Hand => {
                let ([hx, hy], angle) = context.hand;
                let side = if context.left { -1. } else { 1. };
                let [x, y] = turned([side * x * scale[0], y * scale[1]], angle);
                [hx + x, hy + y]
            }
            Attachment::Target => [context.target[0] + x * scale[0], context.target[1] + y * scale[1]],
            Attachment::Target2 => [context.target[0] + x, context.target[1] + y],
            Attachment::Owner | Attachment::Rotation => {
                let side = if vars.on("offsetFacing") && context.left { -1. } else { 1. };
                let [ox, oy, _] = orbit.unwrap_or_default();
                // Each axis can be told to use the other's scale.
                let (by_x, by_y) = match (vars.on("forceXScaling"), vars.on("forceYScaling")) {
                    (true, _) => (scale[0], scale[0]),
                    (false, true) => (scale[1], scale[1]),
                    (false, false) => (scale[0], scale[1]),
                };
                let from = if vars.on("useCharacterPos") { context.own } else { context.at };
                [from[0] + (side * x + ox) * by_x, from[1] + (y + oy) * by_y]
            }
        }
    }
}

fn picked(pick: Pick, count: usize, vars: &Vars, context: &Context, counter: i32, rand: &mut Rand) -> usize {
    let number = match pick {
        Pick::PunchCount => context.punches,
        Pick::Variant => vars.get("variantId") as i32,
        Pick::Random => rand.int(0, count.max(1) as i32),
        Pick::Index => vars.get("particleIndex") as i32,
        Pick::Counter => counter,
        Pick::Every(0) => 0,
        Pick::Every(time) => (context.ms / time % count.max(1) as u64) as i32,
    };
    number.rem_euclid(count.max(1) as i32) as usize
}
/// Runs the steps in order. `sprite` changes when a `<Select>` names one.
fn run(steps: &[Step], vars: &mut Vars, context: &Context, counter: i32, rand: &mut Rand, sprite: &mut Option<usize>) {
    for step in steps {
        match step {
            Step::Copy(to, name) => {
                let value = context.custom.lock().unwrap_or_else(|e| e.into_inner()).get(name).copied();
                if let Some(value) = value {
                    vars.put(*to, value);
                }
            }
            Step::Random { to, low, high } => {
                let (_, kind, default) = vars.fields[*to];
                let value = match kind {
                    Kind::Flag => Value::of(&[rand.int(0, 2) as f32]),
                    Kind::Whole => {
                        let (low, high) = (low.at(0) as i32, high.at(0) as i32);
                        Value::of(&[if high > low { rand.int(low, high) } else { low } as f32])
                    }
                    // One number for a pair is drawn once and used for both.
                    Kind::Number if low.len == 1 => Value::of(&[rand.float(low.at(0), high.at(0))]),
                    Kind::Number => {
                        let mut value = Value::of(default);
                        for (i, v) in value.v.iter_mut().enumerate().take(value.len) {
                            *v = rand.float(low.at(i), high.at(i));
                        }
                        value
                    }
                };
                vars.put(*to, value);
            }
            Step::Radial { to, angles, radii, target } => {
                let mut angle = rand.float(angles[0], angles[1]);
                if let Some(base) = target {
                    let aim = [context.target[0] + base[0], context.target[1] + base[1]];
                    angle += towards(context.at, aim);
                }
                let radius = rand.float(radii[0], radii[1]);
                vars.put(*to, Value::of(&turned([radius, 0.], angle)));
            }
            Step::Multiply { to, from, by } => {
                let from = vars.values[*from];
                vars.put(*to, Value::of(&[0, 1].map(|i| from.at(i) * by.at(i))));
            }
            Step::Select { to, pick, items } => {
                match &items[picked(*pick, items.len(), vars, context, counter, rand)] {
                    Item::Fixed(value) => vars.put(*to, *value),
                    Item::Colour(name) => {
                        let value = context.custom.lock().unwrap_or_else(|e| e.into_inner()).get(name).copied();
                        if let Some(value) = value.filter(|v| v.len > 0) {
                            vars.put(*to, Value::of(&[0, 1, 2].map(|i| value.at(i) / 255.)));
                        }
                    }
                }
            }
            Step::Sprite { pick, items } => {
                *sprite = items[picked(*pick, items.len(), vars, context, counter, rand)];
            }
            Step::Increment { to, from, by } => {
                let (old, from) = (vars.values[*to], vars.values[*from]);
                vars.put(*to, Value::of(&[0, 1].map(|i| old.at(i) + from.at(i) * by.at(i))));
            }
            Step::Tell(name, from) => tell(context, name, vars.values[*from]),
        }
    }
}
fn tell(context: &Context, name: &str, value: Value) {
    context.custom.lock().unwrap_or_else(|e| e.into_inner()).insert(name.to_owned(), value);
}

/// A new particle, before it is handed to the effects system.
#[derive(Clone, Debug, PartialEq)]
pub struct Born {
    pub vars: Vars,
    sprite: Option<usize>,
    cells: Vec<[i32; 2]>,
    /// Seconds each frame lasts.
    interval: f32,
}
impl Systems {
    /// 5.63 `UpdateEmitterCallback` 140aa1a30, in its order.
    fn born(&self, index: usize, birth: &Birth, context: &Context, orbit: Option<(f32, f32)>, tint: [f32; 3], rand: &mut Rand) -> Born {
        let system = &self.list[index];
        let traits = system.traits;
        let mut vars = system.particle.clone();
        let mut sprite = system.sprite;
        if let Some(parent) = &birth.parent {
            if traits.parent_angle {
                vars.set("initialAngle", &[parent.angle]);
            }
            if traits.parent_variant {
                vars.set("variantId", &[parent.variant as f32]);
            }
            if traits.parent_scale {
                vars.set("initialScale", &parent.scale);
            }
        }
        vars.set("particleIndex", &[birth.index as f32]);
        vars.set("worldPos", &birth.emitter);
        vars.set("targetPos", &context.target);
        for name in ["initalRGB", "finalRGB"] {
            let rgb = vars.rgb(name);
            vars.set(name, &[0, 1, 2].map(|i| rgb[i] * tint[i] * context.tint[i]));
        }
        if let Some((z, near)) = orbit {
            vars.set("isBackgroundParticle", &[f32::from(u8::from(z < 0.))]);
            for name in ["initialScale", "finalScale"] {
                vars.set(name, &vars.pair(name).map(|v| v * near));
            }
        }
        if system.attachment == Attachment::Hand {
            vars.set("initialAngle", &[vars.get("initialAngle") + context.hand.1]);
        }
        // What it tells the file comes after everything else.
        let (steps, told) = system.steps.split_at(system.steps.partition_point(|s| !matches!(s, Step::Tell(..))));
        run(steps, &mut vars, context, birth.counter, rand, &mut sprite);
        if system.attachment == Attachment::Rotation {
            vars.set("initialAngle", &[vars.get("initialAngle") + context.angle]);
            // An owner facing left has its angle measured the other way round.
            let by = context.angle + if context.left { 180. } else { 0. };
            vars.set("initialVelocity", &turned(vars.pair("initialVelocity"), by));
        }
        if vars.on("useTargetDir") {
            // The original multiplies by the life time as well.
            let [x, y] = vars.pair("initialVelocity");
            let speed = x.hypot(y) * vars.get("lifeTime");
            vars.set("initialVelocity", &context.aim.map(|v| v * speed));
        }
        let offset = vars.pair("offset");
        let offset = [offset[0] * context.scale[0], offset[1] * context.scale[1]];
        let mut world = vars.pair("worldPos");
        if !vars.on("relativeToEmitter") {
            world = [world[0] + offset[0], world[1] + offset[1]];
        }
        vars.set("offset", &offset);
        vars.set("worldPos", &world);
        let target = vars.pair("targetPos");
        if traits.level {
            vars.set("targetPos", &[target[0], world[1]]);
        } else if traits.upright {
            vars.set("targetPos", &[world[0], target[1]]);
        }
        if let (Some(which), Some([base, overlay])) = (system.tile_tint, context.tile) {
            let over = match which {
                TileTint::Base => false,
                TileTint::Overlay => true,
                TileTint::Either => rand.int(0, 2) == 0,
            };
            let rgb = if over { overlay } else { base };
            vars.set("initalRGB", &[0, 1, 2].map(|i| rgb[i] * tint[i]));
        }
        for toward in &system.toward {
            toward.apply(&mut vars, world, context);
        }
        run(told, &mut vars, context, birth.counter, rand, &mut sprite);
        // The attributes come last.
        let sheet = sprite.map(|i| &self.sheets[i]);
        let all = sheet.map_or(&[][..], |s| &s.cells);
        let one = |i: i32| vec![all[i.rem_euclid(all.len() as i32) as usize]];
        let (cells, interval) = match all.len() {
            0 => (Vec::new(), 100.),
            _ if traits.random_frame => (one(rand.int(0, all.len() as i32)), 100.),
            _ if traits.frame_by_index => (one(birth.counter), 100.),
            _ if traits.frame_by_punch => (one(context.punches), 100.),
            // Whole milliseconds for each frame.
            n => (all.to_vec(), (sheet.map_or(1., |s| s.milliseconds) as i64 / n as i64) as f32 / 1000.),
        };
        let mut velocity = vars.pair("initialVelocity");
        if traits.life_to_target {
            let speed = velocity[0].hypot(velocity[1]);
            let way = (context.target[0] - birth.emitter[0]).hypot(context.target[1] - birth.emitter[1]);
            // Never arriving particles would stay for ever.
            vars.set("lifeTime", &[if speed > 0. { way / speed } else { 0. }]);
        }
        if traits.angle_by_speed {
            vars.set("initialAngle", &[towards([0.; 2], context.speed)]);
        }
        let mut along = |by: [f32; 2]| velocity = [velocity[0] * by[0], velocity[1] * by[1]];
        if traits.velocity_by_speed {
            let length = context.speed[0].hypot(context.speed[1]);
            along(context.speed.map(|v| if length > 0. { v / length } else { 0. }));
        }
        if traits.velocity_by_angle {
            let (sin, cos) = vars.get("initialAngle").to_radians().sin_cos();
            along([cos, sin]);
        }
        vars.set("initialVelocity", &velocity);
        if traits.facing {
            let flip = vars.on("flipX") != context.left;
            vars.set("flipX", &[f32::from(u8::from(flip))]);
            if flip {
                for name in ["initialVelocity", "finalVelocity"] {
                    let [x, y] = vars.pair(name);
                    vars.set(name, &[-x, y]);
                }
                for name in ["initialAngle", "finalAngle"] {
                    vars.set(name, &[-vars.get(name)]);
                }
            }
        }
        Born { vars, sprite, cells, interval }
    }
}
impl Toward {
    /// 5.43 `ApplyVectorTo` 141061230.
    fn apply(&self, vars: &mut Vars, world: [f32; 2], context: &Context) {
        let amount = |a: &Amount| match a {
            Amount::Fixed(value) => *value,
            Amount::Named(i) => vars.values[*i].at(0),
        };
        let (share, turn) = (amount(&self.share), amount(&self.angle));
        let source = vars.values[self.source];
        let offset = self.offset.map_or(Value::of(&[0.]), |i| vars.values[i]);
        let way = [0, 1].map(|i| source.at(i) - world[i] + offset.at(i));
        let side = if way[0] < 0. { -1. } else { 1. };
        let time = vars.values[self.duration].at(0);
        let speed = if time > 0. { way[0].hypot(way[1]) * share / time } else { 0. };
        let mut velocity = turned([speed, 0.], towards([0.; 2], way) - turn * side);
        velocity[1] += self.up;
        vars.put(self.to, Value::of(&velocity));
        if let Some(name) = &self.tell {
            tell(context, name, Value::of(&[towards([0.; 2], velocity)]));
        }
    }
}

// ---------------------------------------------------------------- the effects system

/// The running systems of one file on one owner.
#[derive(Clone, Debug, Default)]
pub struct Runner {
    shared: Shared,
    punches: i32,
    /// The systems asked for since they were last stopped.
    started: Vec<usize>,
}
/// Slots of `particle_v2::Key` that no numbered effect uses: those are item ids times 16.
fn slot(owner: u16, system: usize) -> u32 {
    1 << 31 | u32::from(owner) << 12 | (system as u32 & 0xfff)
}
impl Runner {
    /// Before the rules run: what the particles told the file, and whether a punch began.
    pub fn before(&mut self, play: &mut Play, struck: bool) {
        self.punches = self.punches.wrapping_add(i32::from(struck));
        play.take_shared(&self.shared);
    }
    /// Carries out what the rules asked for, in their order (5.43 `ParticleSystemUpdateAction`
    /// `ExecuteOn` 1410b5800 and its counterparts). `context` holds what is the same for every
    /// system; `owner` is the item or whatever else tells two files of one avatar apart.
    pub fn after(&mut self, play: &Play, emissions: &[Emission], context: &Context, owner: u16, rand: &mut Rand, out: &mut Outbox) {
        play.give_shared(&self.shared);
        let systems = &play.renderer.systems;
        for e in emissions {
            let slot = slot(owner, e.system);
            let stop = match e.wish {
                Wish::Off => true,
                // Other systems run on until they end by themselves.
                Wish::Rest => systems.tied(e.system),
                Wish::Run => {
                    let context = Arc::new(Context {
                        at: e.at,
                        angle: e.angle,
                        left: e.left,
                        target: e.target,
                        tint: [0, 1, 2].map(|i| f32::from(e.tint[i]) / 255.),
                        punches: self.punches,
                        custom: self.shared.clone(),
                        ..context.clone()
                    });
                    let emitter = systems.emitter(e.system, &context, rand);
                    if emitter.active {
                        let recipe = systems.recipe(e.system, &emitter, play.renderer.behind(e.system), &context, rand);
                        // The particles have the tint already.
                        let emit = Emit { target: e.target, facing_left: e.left, ..Emit::new(0, emitter.at) };
                        out.hold_recipe(slot, &recipe, emit);
                        if !self.started.contains(&e.system) {
                            self.started.push(e.system);
                        }
                    }
                    !emitter.active
                }
            };
            if stop && self.started.contains(&e.system) {
                self.started.retain(|s| *s != e.system);
                out.stop(slot);
            }
        }
    }
    /// `SwitchOffClothingParticles`: living particles finish.
    pub fn stop(&mut self, owner: u16, out: &mut Outbox) {
        for system in self.started.drain(..) {
            out.stop(slot(owner, system));
        }
    }
}

/// `InitEmitterVars`: what the emitter starts with.
fn fill(vars: &Vars, out: &mut EmitterVars) {
    out.life_time = vars.get("lifeTime");
    out.particles_to_emit = vars.get("particlesToEmit") as i32;
    out.randomize_interval = vars.on("randomizeInterval");
    out.interval_min = vars.get("intervalMin");
    out.interval_max = vars.get("intervalMax");
    out.emission_interval = vars.get("emissionInterval");
    out.inf_particles = vars.on("infParticles");
    out.inf_life_time = vars.on("infLifeTime");
    out.check_particle_num_to_emit = vars.on("checkParticleNumToEmit");
    out.particles_per_emission = vars.get("particlesPerEmission") as i32;
    out.delay_timer = vars.get("delayTimer");
}
impl Born {
    fn settle(&self, systems: &Systems, index: usize, behind: bool, out: &mut ParticleSettings) {
        let (system, vars) = (&systems.list[index], &self.vars);
        out.shows_avatar = vars.on("useAvatarShadow");
        if let Some(sheet) = self.sprite.map(|i| &systems.sheets[i]) {
            out.texture = Some(sheet.file.clone());
            out.cell = sheet.size;
        } else if !out.shows_avatar {
            // The original has no surface to draw then.
            out.activation_time = f32::INFINITY;
            out.interpolate_alpha = true;
        }
        out.anim_frames.clone_from(&self.cells);
        out.anim_frame_interval = self.interval;
        out.blending_mode = system.blending;
        out.render_alignment = system.alignment;
        out.initial_velocity = vars.pair("initialVelocity");
        out.final_velocity = vars.pair("finalVelocity");
        out.interpolate_velocity = vars.on("interpolateVelocity");
        out.initial_angle = vars.get("initialAngle");
        out.final_angle = vars.get("finalAngle");
        out.interpolate_angle = vars.on("interpolateAngle");
        out.initial_rotation_rate = vars.get("initialRotationRate");
        out.final_rotation_rate = vars.get("finalRotationRate");
        out.interpolate_rotation_rate = vars.on("interpolateRotationRate");
        out.initial_scale = vars.pair("initialScale");
        out.final_scale = vars.pair("finalScale");
        out.interpolate_scale = vars.on("interpolateScale");
        out.initial_alpha = vars.get("initialAlpha");
        out.final_alpha = vars.get("finalAlpha");
        out.interpolate_alpha |= vars.on("interpolateAlpha");
        out.initial_rgb = vars.rgb("initalRGB");
        out.final_rgb = vars.rgb("finalRGB");
        out.interpolate_rgb = vars.on("interpolateRGB");
        out.rainbow_shift = vars.on("rainbowShift");
        out.use_gravity = vars.on("useGravity");
        out.gravity_vector = vars.pair("gravityVector");
        out.rotate_with_velocity = vars.on("rotateWithVelocity");
        out.flip_x = vars.on("flipX");
        out.flip_y = vars.on("flipY");
        out.life_time = vars.get("lifeTime");
        out.world_pos = vars.pair("worldPos");
        out.target_pos = vars.pair("targetPos");
        out.vel_relative_to_emitter = vars.on("relativeToEmitter");
        out.ang_relative_to_emitter = vars.on("angRelativeToEmitter");
        if out.vel_relative_to_emitter {
            out.parent_offset = vars.pair("offset");
        }
        out.is_beam_particle = vars.on("isBeamParticle");
        out.apply_orbit = vars.on("applyOrbit");
        out.orbit = vars.pair("orbit");
        out.orbit_period = vars.get("orbitPeriod");
        out.orbit_scale_variation = vars.get("orbitScaleVariation");
        out.orbit_skew = vars.get("orbitSkew");
        out.orbit_start = vars.get("orbitStart");
        // A particle with its own place among the parts is drawn before or after the whole
        // avatar here, by the list that draws it in the original.
        out.is_background_particle = vars.on("isBackgroundParticle") || behind && vars.on("inSpecificOrder");
        out.in_specific_order = false;
        out.curves.extend(system.curves.iter().filter_map(|(to, keys)| {
            let field = match PARTICLE[*to].0 {
                "initialVelocity" => Driven::Velocity,
                "initialAngle" => Driven::Angle,
                "initialRotationRate" => Driven::RotationRate,
                "initialScale" => Driven::Scale,
                "initialAlpha" => Driven::Alpha,
                "initalRGB" => Driven::Rgb,
                "worldPos" => Driven::WorldPos,
                "orbit" => Driven::Orbit,
                _ => return None,
            };
            Some(Curve { field, keys: keys.iter().map(|(time, value)| (*time, [0, 1, 2, 3].map(|i| value.at(i)))).collect() })
        }));
    }
}

#[cfg(test)]
#[path = "item_particles_tests.rs"]
mod tests;
