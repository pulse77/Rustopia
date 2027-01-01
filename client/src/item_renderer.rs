//! Reader and player for the installed game's `GameData/ItemRenderers` XML files, which describe
//! how worn items and some pets look: sprites, animations, state machines, variables, options
//! and one list of rules per part of the avatar. The files are read in place and never copied.
//! `clothing/render.rs` applies them to an avatar. Which particle systems run is reported as
//! `Emission`; `item_particles.rs` reads the systems themselves.
//!
//! Evidence. Read in 5.63: `ItemRenderDataInfoCache::LoadData` 140a1d000 (ItemInfo +0x700 is the
//! file name, below `GameData/ItemRenderers/`), `ItemRenderData::Update` 140a14280 and
//! `UpdateState` 140a15030, `RenderActionsSet::Execute` 1401ebc70, `RenderHandItem` 14021f270,
//! `SpriteRenderAction` 140aa8370, `StateMachine::EvaluateStateTransition` 1404bd990,
//! `SetPetFlyWalk` 140a97920 and `SetPetWalkRunJump` 140a98040. The other actions, conditions,
//! animations and defaults are from 5.43 and not checked in 5.63.
use crate::{
    assets::TextureData,
    avatar::Camera,
    emotes::Rand,
    item_particles::{Shared, Systems},
    render::{Canvas, Rect},
};
use std::{
    collections::HashMap,
    path::Path,
    sync::{Arc, Mutex, OnceLock},
};

// ---------------------------------------------------------------- xml

#[derive(Debug, Default)]
pub(crate) struct Node {
    pub(crate) tag: String,
    attributes: Vec<(String, String)>,
    pub(crate) text: String,
    pub(crate) children: Vec<Node>,
}
impl Node {
    pub(crate) fn get(&self, name: &str) -> Option<&str> {
        self.attributes.iter().find(|(n, _)| n == name).map(|(_, v)| v.as_str())
    }
    pub(crate) fn need(&self, name: &str) -> Result<&str, String> {
        self.get(name).ok_or_else(|| format!("{} without {name}", self.tag))
    }
    pub(crate) fn child(&self, tag: &str) -> Option<&Node> {
        self.children.iter().find(|n| n.tag == tag)
    }
    /// Every element of this name below here.
    fn all<'a>(&'a self, tag: &str, out: &mut Vec<&'a Node>) {
        for child in &self.children {
            if child.tag == tag {
                out.push(child);
            }
            child.all(tag, out);
        }
    }
    pub(crate) fn found(&self, tag: &str) -> Vec<&Node> {
        let mut out = Vec::new();
        self.all(tag, &mut out);
        out
    }
}
fn unescape(text: &str) -> String {
    text.replace("&apos;", "'").replace("&quot;", "\"").replace("&lt;", "<").replace("&gt;", ">").replace("&amp;", "&")
}
/// Elements, attributes, text and comments: all these files use.
pub(crate) fn parse(xml: &str) -> Result<Node, String> {
    const DEPTH: usize = 64;
    let mut rest = xml.trim_start_matches('\u{feff}');
    let mut open = vec![Node::default()];
    while let Some(at) = rest.find('<') {
        open.last_mut().ok_or("unbalanced")?.text.push_str(&unescape(&rest[..at]));
        rest = &rest[at + 1..];
        if rest.starts_with("!--") {
            rest = rest.split_once("-->").ok_or("open comment")?.1;
            continue;
        }
        if rest.starts_with('?') {
            rest = rest.split_once("?>").ok_or("open declaration")?.1;
            continue;
        }
        if let Some(close) = rest.strip_prefix('/') {
            let (tag, after) = close.split_once('>').ok_or("open closing tag")?;
            let node = open.pop().ok_or("unbalanced")?;
            if node.tag != tag.trim() {
                return Err(format!("{} closed by {tag}", node.tag));
            }
            open.last_mut().ok_or("unbalanced")?.children.push(node);
            rest = after;
            continue;
        }
        let end = rest.find(|c: char| c.is_whitespace() || c == '>' || c == '/').ok_or("open tag")?;
        let mut node = Node { tag: rest[..end].to_owned(), ..Node::default() };
        if node.tag.is_empty() || node.tag.starts_with('!') {
            return Err("unsupported markup".into());
        }
        rest = rest[end..].trim_start();
        let empty = loop {
            if let Some(after) = rest.strip_prefix("/>") {
                rest = after;
                break true;
            }
            if let Some(after) = rest.strip_prefix('>') {
                rest = after;
                break false;
            }
            let (name, after) = rest.split_once('=').ok_or("attribute without a value")?;
            let after = after.trim_start();
            let quote = after.chars().next().filter(|c| matches!(c, '"' | '\'')).ok_or("unquoted attribute")?;
            let (value, after) = after[1..].split_once(quote).ok_or("open attribute")?;
            node.attributes.push((name.trim().to_owned(), unescape(value)));
            rest = after.trim_start();
        };
        if empty {
            open.last_mut().ok_or("unbalanced")?.children.push(node);
        } else if open.len() > DEPTH {
            return Err("nested too deeply".into());
        } else {
            open.push(node);
        }
    }
    let mut root = open.pop().filter(|_| open.is_empty()).ok_or("unclosed element")?;
    if root.children.len() != 1 {
        return Err("needs one root element".into());
    }
    Ok(root.children.remove(0))
}
/// The number a text starts with, or 0, as `atof` reads it.
pub(crate) fn number(text: &str) -> f32 {
    let text = text.trim();
    let part = |c: char| c.is_ascii_digit() || matches!(c, '.' | '-' | '+' | 'e' | 'E');
    let mut end = text.find(|c| !part(c)).unwrap_or(text.len());
    while end > 0 {
        if let Some(value) = text[..end].parse::<f32>().ok().filter(|v| v.is_finite()) {
            return value;
        }
        end -= 1;
    }
    0.
}
pub(crate) fn numbers<const N: usize>(text: &str) -> Result<[f32; N], String> {
    let values: Vec<_> = text.split(',').map(number).collect();
    values.try_into().map_err(|_| format!("{text} needs {N} numbers"))
}
/// pugixml's `as_bool`: only the first letter counts.
pub(crate) fn flag(text: &str) -> bool {
    text.trim().starts_with(['1', 't', 'T', 'y', 'Y'])
}
fn plain(text: &str) -> bool {
    let text = text.trim();
    text.starts_with(|c: char| c.is_ascii_digit() || matches!(c, '-' | '+' | '.'))
        || text.eq_ignore_ascii_case("true")
        || text.eq_ignore_ascii_case("false")
}
/// One to four numbers; a flag is 0 or 1.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Value {
    pub(crate) v: [f32; 4],
    pub(crate) len: usize,
}
impl Value {
    pub(crate) fn read(text: &str) -> Self {
        let text = text.trim();
        if text.starts_with(['t', 'T']) {
            return Self::of(&[1.]);
        }
        let mut out = Self { v: [0.; 4], len: 0 };
        for part in text.split(',').take(4) {
            out.v[out.len] = number(part);
            out.len += 1;
        }
        out
    }
    pub(crate) fn of(values: &[f32]) -> Self {
        let mut out = Self { v: [0.; 4], len: values.len().min(4) };
        out.v[..out.len].copy_from_slice(&values[..out.len]);
        out
    }
    /// Component `i`; a single number stands for every one.
    pub(crate) fn at(&self, i: usize) -> f32 {
        if self.len == 1 { self.v[0] } else { self.v[i] }
    }
}

// ---------------------------------------------------------------- names

/// `eAvatarAction`, by value.
const ACTIONS: [&str; 36] = [
    "IDLE", "WALK", "JUMPSTART", "JUMP", "JUMPEND", "JUMPDOUBLE", "FALL", "OUCH", "PUNCH", "BUILD", "DIE", "SITTING",
    "WAVE", "DANCE", "SLEEP", "NOD", "SHAKEHEAD", "CHEER", "SHOWER", "SWIM", "FACEPALM", "SHAKEMYHEAD", "OMG",
    "FISHING", "SHRUG", "WALLHANG", "BURP", "ROLLEYES", "FURIOUS", "EAT_POPCORN", "FOLDARMS", "DANCE_DAB", "SASSY",
    "DANCE_FLOSS", "SQUISH", "DANCE_MARCH",
];
/// An unknown name is IDLE: the native converter adds it with the value 0.
pub fn action(name: &str) -> u8 {
    ACTIONS.iter().position(|a| *a == name.trim()).unwrap_or(0) as u8
}
const FACES: [&str; 9] =
    ["NORMAL", "JUMP_UP", "JUMP_DOWN", "PAINED", "MAD", "DEAD", "BLANK1", "FACE_MAKEUP", "E_HAPPY"];
const EMOTIONS: [&str; 31] = [
    "UNCONCERNED", "HAPPY", "SAD", "TONGUE", "SURPRISED", "ANGRY", "TALKING", "TALKING2", "ECSTATIC", "CRYING", "WRY",
    "SLEEPING", "SLEEPING2", "WINKY", "LOVE", "TROLL", "VAMPIRE", "SABERTOOTH", "MANNEQUIN", "CHILLED", "CHILLED2",
    "SWIMMING", "EYES_SHUT", "ROLLEYES1", "ROLLEYES2", "WORRIED", "NEUTRAL", "SHY", "GRUMPY", "LOOKLEFT", "LOOKRIGHT",
];
const SLOTS: [&str; 9] =
    ["HAT", "SHIRT", "PANTS", "SHOES", "FACEITEM", "HAND", "BACKPACK", "HAIR", "CHESTITEM"];
/// The avatar's slot of this name.
pub fn slot(name: &str) -> Option<usize> {
    SLOTS.iter().position(|s| *s == name)
}
/// `eAvatarRendererMods`, whose bits `Input::mods` holds.
const MODS: [&str; 9] = [
    "NONE", "PLAYER_SHADOW", "SPIRIT_GUIDE", "MINI_YOU", "RAINBOW_GUY", "MANNEQUIN", "COLORED_SHADOW", "PORTRAIT",
    "RENDER_TARGET",
];
pub const PLAYER_SHADOW: u16 = 1 << 1;
pub const MANNEQUIN: u16 = 1 << 5;
const FLAGS: [&str; 10] = [
    "NO_FEET", "NO_LEGS", "HOVER", "NO_FACE", "TRANSPARENT_SKIN", "NO_ARMS", "FRONT_ARM_PUNCH", "REPLACEMENT_SPRITE",
    "NO_HEAD", "NO_SHADOWS",
];
/// The items that conditions name.
const ITEMS: [(&str, u16); 11] = [
    ("ITEM_ID_HAUNTED", 6064),
    ("ITEM_ID_TACTICAL_STEALTH_DEVICE", 10048),
    ("ITEM_ID_ENCHANTED_ROBE", 7584),
    ("ITEM_ID_WINGS_OF_INFINITY", 15826),
    ("ITEM_ID_MERMAID_TAIL", 3464),
    ("ITEM_ID_RAPTOR_LEGS", 6294),
    ("ITEM_ID_STAR_FIGHTER_IMPERIAL_ENFORCER", 9138),
    ("ITEM_ID_STAR_FIGHTER_REBEL_RAIDER", 9136),
    ("ITEM_ID_MUSICAL_MAESTRO", 14886),
    ("ITEM_ID_ROYAL_MUSICAL_MAESTRO", 14888),
    ("ITEM_ID_PORTABLE_PARTY", 15894),
];
const THEATER_SEAT: u16 = 1604;
fn item(name: &str) -> Result<u16, String> {
    match name.trim() {
        "ITEM_ID_THEATER_SEAT" => Ok(THEATER_SEAT),
        name => ITEMS.iter().find(|i| i.0 == name).map(|i| i.1).ok_or(format!("unknown item {name}")),
    }
}
fn index(list: &[&str], name: &str, what: &str) -> Result<usize, String> {
    list.iter().position(|n| *n == name.trim()).ok_or(format!("unknown {what} {}", name.trim()))
}
/// The options that are on when a file does not name them.
const ON: [&str; 9] = [
    "IsToRenderPants",
    "RenderShoesWithMermaidTail",
    "RenderWhenZombie",
    "RenderBackArmBuild",
    "PlayDefaultPunchAudio",
    "DefaultRenderMannequinHandItem",
    "IgnoreParticlesInShadowMods",
    "UsePetForceFaceTime",
    "CarCastSmokeParticle",
];

// ---------------------------------------------------------------- definition

#[derive(Debug)]
struct SpriteDef {
    name: String,
    file: String,
    size: [f32; 2],
    cell: [i32; 2],
}
/// What an animation changes on a sprite.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Property {
    Position,
    X,
    Y,
    Scale,
    Width,
    Height,
    Rotation,
    Alpha,
}
impl Property {
    fn read(name: &str) -> Result<Self, String> {
        Ok(match name.trim() {
            "pos" => Self::Position,
            "pos.x" => Self::X,
            "pos.y" => Self::Y,
            "scale" => Self::Scale,
            "scale.x" => Self::Width,
            "scale.y" => Self::Height,
            "rotation" => Self::Rotation,
            "alpha" => Self::Alpha,
            other => return Err(format!("unknown curve {other}")),
        })
    }
}
/// Time and values.
pub(crate) type Key = (f32, Value);
#[derive(Debug)]
struct Pulse {
    property: Property,
    period: f32,
    scale: f32,
    offset: Value,
}
#[derive(Debug)]
enum Track {
    Cells(Vec<[i32; 2]>),
    Curves(Vec<(Property, Vec<Key>)>),
    Variable(Ref, Vec<Key>),
    Approach { variable: Ref, target: Operand, offset: Option<Ref> },
    Pulses(Vec<Pulse>),
    /// Animations that run one after another.
    Sequence(Vec<usize>),
    Delay,
    Visible(bool),
}
#[derive(Debug)]
struct Clip {
    name: String,
    sprite: Option<usize>,
    track: Track,
    milliseconds: Operand,
    looped: bool,
    auto: bool,
    /// Part of a sequence, which alone starts it.
    child: bool,
    on: Vec<StateRef>,
    acts: Vec<u8>,
    /// Plays only for an owner facing left, or right.
    left: Option<bool>,
}
/// A machine and one of its states. A state that does not exist never matches.
type StateRef = (usize, usize);
const NOWHERE: StateRef = (usize::MAX, 0);
#[derive(Debug)]
struct State {
    name: String,
    exit_time: f32,
    temporary: bool,
}
#[derive(Debug)]
struct Machine {
    name: String,
    start: usize,
    states: Vec<State>,
    moves: Vec<Transition>,
}
#[derive(Debug)]
struct Transition {
    to: usize,
    from: Vec<usize>,
    when: Condition,
}
#[derive(Clone, Copy, Debug, PartialEq)]
enum Operator {
    Less,
    LessOrEqual,
    Equal,
    NotEqual,
    GreaterOrEqual,
    Greater,
}
impl Operator {
    fn read(node: &Node) -> Result<Self, String> {
        Ok(match node.get("operatorType").or(node.get("operator")).unwrap_or("Equal") {
            "Less" => Self::Less,
            "LessOrEqual" => Self::LessOrEqual,
            "Equal" => Self::Equal,
            "NotEqual" => Self::NotEqual,
            "GreaterOrEqual" => Self::GreaterOrEqual,
            "Greater" => Self::Greater,
            other => return Err(format!("unknown operator {other}")),
        })
    }
    fn holds(self, a: f32, b: f32) -> bool {
        match self {
            Self::Less => a < b,
            Self::LessOrEqual => a <= b,
            Self::Equal => a == b,
            Self::NotEqual => a != b,
            Self::GreaterOrEqual => a >= b,
            Self::Greater => a > b,
        }
    }
}
/// A declared variable, or one component of it.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Ref {
    variable: usize,
    part: Option<usize>,
}
#[derive(Clone, Copy, Debug, PartialEq)]
enum Operand {
    Fixed(Value),
    Variable(Ref),
}
/// Yes or no questions about the owner.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Question {
    FacesLeft,
    Transformed,
    ItemTransformed,
    Zombified,
    InBed,
    Dancing,
    DarkTile,
    JumpKey,
    Sitting,
    /// Over this item.
    SittingOn(u16),
    /// This render mod or render object flag.
    Mod(u16),
    Flag(u32),
    State(StateRef),
}
#[derive(Debug)]
enum Condition {
    All(Vec<Condition>),
    Any(Vec<Condition>),
    Action(u8, bool),
    Number { name: String, operator: Operator, absolute: bool, value: f32 },
    Compare(Option<Ref>, Operator, Operand),
    Finished(String, bool),
    Chance { from: i32, below: i32, operator: Operator, value: f32 },
    Wears { slot: usize, item: u16, wanted: bool },
    Tag(String, bool),
    Is(Question, bool),
}
#[derive(Clone, Copy, Debug, PartialEq)]
enum Dye {
    Context,
    Skin,
    Pants,
    SkinOrPants,
    Fixed([u8; 4]),
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Turn {
    #[default]
    Context,
    Fixed(f32),
    ToTarget,
}
#[derive(Clone, Debug)]
struct SpriteRule {
    sprite: usize,
    offset: [f32; 2],
    scale: [f32; 2],
    flip: [bool; 2],
    /// Where on the sprite its point lies, for an owner facing left and right.
    anchors: [[f32; 2]; 2],
    pivot: [f32; 2],
    dye: Dye,
    turn: Turn,
    rotate_offset: bool,
    additive: bool,
    shadow: bool,
    stretch: bool,
}
#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    Translate,
    Rotate,
    Scale,
}
#[derive(Clone, Copy, Debug, PartialEq)]
enum Sum {
    Set,
    Multiply,
    Add,
    Subtract,
    Divide,
    Normalize,
}
#[derive(Debug)]
struct Arm {
    front: bool,
    angle: f32,
    additive: bool,
    to_target: bool,
    /// The arms trade places when the owner faces left.
    switch: bool,
    pulse: [f32; 2],
    offset: f32,
    /// Index of its clock, milliseconds and keys.
    curve: Option<(usize, f32, Vec<Key>)>,
}
/// `AvatarTransform`.
#[derive(Debug)]
enum Pose {
    Arm(Arm),
    Face(u8, bool),
    /// Emotions, milliseconds each and the index of the clock.
    Emotion(Vec<u8>, f32, usize),
    /// Both feet's height, then their speed; right foot first.
    Feet([Operand; 4]),
    Scale([f32; 2]),
    /// Saturation, brightness and contrast.
    Colours([Option<Operand>; 3]),
    Action(Option<u8>),
    Gesture(u8),
}
/// The file name of a sprite that is a picture of the wearer (`PlayerSpriteRender`): without shoes
/// and pants, facing right, its feet in the middle.
pub const PORTRAIT: &str = "picture-of-the-wearer";
/// The wearer drawn again in one colour.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Copied {
    /// Behind the wearer and a little larger. The tone is saturation, brightness and contrast.
    Outline { scale: f32, colour: [u8; 4], tone: [f32; 3] },
    /// Left behind once every so many milliseconds.
    Trail { colour: [u8; 4], every: u64 },
    /// With its feet here.
    Beside { feet: [f32; 2], colour: [u8; 4] },
}
/// Music that a worn item plays while its rule holds (5.43 `MusicSourceRenderActionInfo`):
/// a file, or else the song of an item.
#[derive(Debug, PartialEq)]
pub struct Tune {
    pub file: String,
    pub item: u16,
    pub fade_ms: i32,
    pub range: i32,
    pub looping: bool,
}
#[derive(Debug)]
enum Rule {
    Sprite(SpriteRule),
    Matrix { kind: Kind, by: Operand, forced: bool, add: bool },
    Group(Vec<Gated>),
    StopIf(Condition),
    /// Without its variable an operation ends the list.
    Calculate(Option<Ref>, Sum, Operand),
    Random(Ref, Operand, Operand),
    Flip([bool; 2], Option<f32>),
    Tint(Operand, bool),
    SlotTint { slot: usize, overlay: bool },
    Alpha(Operand),
    Pulse { period: f32, scale: f32, clamp: bool },
    FootHeight,
    Aim([f32; 2]),
    Line { ends: [Ref; 2], world: [bool; 2], color: [u8; 4] },
    Pose(Pose),
    /// Without colours it takes the pen's. Sizes from and to, and the milliseconds between.
    Outline { colours: Vec<[u8; 4]>, scales: [f32; 2], period: u64 },
    Trail([u8; 4], u64),
    Beside([f32; 2]),
    /// Runs a system of `Renderer::systems`, and what ends it.
    Emit(usize),
    EmitOff(usize),
    Legacy(i32),
    Music(Tune),
    /// Understood but not drawn: see `Renderer::missing`.
    Nothing,
}
/// A rule with the states and actions it needs.
#[derive(Debug)]
struct Gated {
    on: Vec<StateRef>,
    acts: Vec<u8>,
    rule: Rule,
}
/// The `value` of a list of rules: where it is drawn.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Place {
    #[default]
    Part,
    /// `playerCenter` and `playerGround`.
    Center,
    Ground,
    /// World coordinates instead of the part's own.
    World,
    Shoulder,
    Offset([f32; 2]),
}
#[derive(Debug)]
struct Set {
    name: String,
    place: Place,
    /// Draws the item's ordinary sprite first.
    generic: bool,
    rules: Vec<Gated>,
}
/// `SetPetFlyWalk`'s parameters.
#[derive(Debug, Default, PartialEq)]
pub struct FlyWalk {
    pub landing_speed: f32,
    pub walk_speed: f32,
    pub fly_speed: f32,
    pub warp_distance: f32,
    pub duration: f32,
    pub landing: f32,
    pub takeoff: f32,
    pub fly_offset: [f32; 2],
    pub walk_offset: [f32; 2],
}
#[derive(Debug, PartialEq)]
pub enum Motion {
    /// The pet's class moves it.
    Class,
    /// `SetPetWalkRunJump`: least speed, and speed per pixel of distance.
    WalkRunJump { least: f32, per_pixel: f32 },
    FlyWalk(FlyWalk),
    /// `SetPetFlySit`: speed, offset from the owner and seconds of idling before it sits.
    FlySit { speed: f32, offset: [f32; 2], fly_time: f32 },
}
type Options = Vec<(String, String)>;

/// One file, checked.
#[derive(Debug)]
pub struct Renderer {
    sprites: Vec<SpriteDef>,
    clips: Vec<Clip>,
    machines: Vec<Machine>,
    variables: Vec<(String, Value)>,
    sets: Vec<Set>,
    options: Options,
    on_action: Vec<(u8, Options)>,
    on_state: Vec<(StateRef, Options)>,
    /// How many arm curves and emotion clocks a player needs.
    clocks: usize,
    /// Kinds of rules this client reads but does not draw.
    pub missing: Vec<&'static str>,
    pub motion: Motion,
    /// Where the twin hat's second pet stands, for an owner facing right.
    pub twin: [f32; 2],
    pub force_face: bool,
    /// `PetUpdatesFacing`: `RenderPet` mirrors its movements by the pet's side, not its owner's.
    pub pet_faces: bool,
    /// The states `motion` works in; any if there are none.
    moves_on: Vec<StateRef>,
    /// The file's own particle systems, and the variables they share with the rules.
    pub systems: Arc<Systems>,
    shared: Vec<(String, Ref)>,
    /// Each `ParticleSystemRender` and its list.
    drawing: Vec<(String, String)>,
    /// What it leaves on a tile it damages.
    pub stamp: Option<TileStamp>,
}

/// `TileStampData`. Without a picture or an object there is no stamp.
#[derive(Debug, Default, PartialEq)]
pub struct TileStamp {
    /// The ordinary cracks stay below it.
    pub cracks: bool,
    pub file: Option<String>,
    pub size: [f32; 2],
    /// The cell of the most damaged tile, and how many cells before it belong to less damage.
    pub cell: [i32; 2],
    pub count: i32,
    pub offset: [f32; 2],
    /// A file in `GameData/WorldRenderers` that runs on the tile.
    pub object: Option<String>,
    /// Animations, from hardly damaged to almost broken (new in 5.63, `1409f8f24`).
    pub sprites: Vec<StampSprite>,
}
#[derive(Debug, Default, PartialEq)]
pub struct StampSprite {
    pub file: String,
    pub size: [f32; 2],
    pub scale: [f32; 2],
    pub ms: u64,
    pub frames: Vec<[i32; 2]>,
}
impl TileStamp {
    fn read(node: &Node) -> Option<Self> {
        let set = |name: &str| {
            let found = node.children.iter().find(|n| n.tag == "Set" && n.get("name") == Some(name));
            found.map(|n| n.text.trim()).filter(|t| !t.is_empty())
        };
        let pair = |text: Option<&str>, other: [f32; 2]| text.and_then(|t| numbers::<2>(t).ok()).unwrap_or(other);
        let sheet = |text: &str| crate::media::validate_relative(text).is_ok().then(|| text.to_owned());
        let size = |v: [f32; 2]| v.map(|v| v.clamp(1., 2048.));
        let cell = |v: [f32; 2]| v.map(|v| v as i32);
        let sprites = node.found("Sprite").into_iter().filter_map(|n| {
            let animation = n.child("Animation")?;
            Some(StampSprite {
                file: n.get("fname").and_then(sheet)?,
                size: size(pair(n.get("frameSize"), [32.; 2])),
                scale: pair(n.get("scale"), [1.; 2]),
                ms: animation.get("animTime").map_or(0., number) as u64,
                frames: animation.found("Frame").iter().map(|f| cell(pair(Some(&f.text), [0.; 2]))).collect(),
            })
        });
        let stamp = Self {
            cracks: set("RenderDefaultCracks").is_some_and(flag),
            file: set("FileName").and_then(sheet),
            size: size(pair(set("FrameSize"), [32.; 2])),
            cell: cell(pair(set("EndFrame"), [0.; 2])),
            count: set("FrameCount").map_or(1, |t| number(t) as i32),
            offset: pair(set("Offset"), [0.; 2]),
            object: set("RenderObjectName").map(str::to_owned),
            sprites: sprites.collect(),
        };
        (stamp.file.is_some() || stamp.object.is_some()).then_some(stamp)
    }
}

// ---------------------------------------------------------------- reader

struct Reader {
    sprites: Vec<SpriteDef>,
    machines: Vec<Machine>,
    variables: Vec<(String, Value)>,
    clocks: usize,
    missing: Vec<&'static str>,
    motion: Motion,
    moves_on: Vec<StateRef>,
    systems: Systems,
}
fn colour(text: &str) -> Option<[u8; 4]> {
    let parts: Vec<_> = text.split(',').map(|v| number(v).clamp(0., 255.) as u8).collect();
    match parts[..] {
        [r, g, b] => Some([r, g, b, 255]),
        [r, g, b, a] => Some([r, g, b, a]),
        _ => None,
    }
}
pub(crate) fn keys(node: &Node) -> Result<Vec<Key>, String> {
    let list: Vec<Key> = node
        .children
        .iter()
        .map(|k| {
            let values: Vec<_> = k.text.split(',').map(number).collect();
            match values[..] {
                [time, ref rest @ ..] if (1..=4).contains(&rest.len()) => Ok((time, Value::of(rest))),
                _ => Err(format!("bad key {}", k.text.trim())),
            }
        })
        .collect::<Result<_, _>>()?;
    if list.is_empty() { Err("an empty curve".into()) } else { Ok(list) }
}
fn acts(node: &Node, name: &str) -> Vec<u8> {
    node.get(name).filter(|t| !t.trim().is_empty()).map_or(Vec::new(), |t| t.split('|').map(action).collect())
}
fn facing(node: &Node) -> Option<bool> {
    match node.get("useFacing").map(str::to_ascii_uppercase).as_deref() {
        Some("LEFT") => Some(true),
        Some("RIGHT") => Some(false),
        _ => None,
    }
}
fn setting<'a>(node: &'a Node, name: &str) -> Option<&'a str> {
    node.children.iter().find(|s| s.get("name") == Some(name)).map(|s| s.text.trim())
}
impl Reader {
    fn note(&mut self, what: &'static str) {
        if !self.missing.contains(&what) {
            self.missing.push(what);
        }
    }
    fn states(&self, node: &Node, name: &str) -> Vec<StateRef> {
        let text = node.get(name).unwrap_or_default();
        text.split('|').filter(|n| !n.trim().is_empty()).map(|n| self.state(n)).collect()
    }
    fn state(&self, name: &str) -> StateRef {
        let Some((machine, state)) = name.trim().split_once('.') else { return NOWHERE };
        let found = self.machines.iter().enumerate().find(|(_, m)| m.name == machine);
        found.and_then(|(i, m)| Some((i, m.states.iter().position(|s| s.name == state)?))).unwrap_or(NOWHERE)
    }
    fn variable(&self, name: &str) -> Option<Ref> {
        let find = |name: &str| self.variables.iter().position(|v| v.0 == name);
        let name = name.trim();
        if let Some(variable) = find(name) {
            return Some(Ref { variable, part: None });
        }
        let (base, part) = name.rsplit_once('.')?;
        let part = ["x", "y", "z", "w"].iter().position(|p| *p == part)?;
        Some(Ref { variable: find(base)?, part: Some(part) })
    }
    fn needed(&self, node: &Node, name: &str) -> Result<Ref, String> {
        let name = node.need(name)?;
        self.variable(name).ok_or(format!("unknown variable {name}"))
    }
    fn operand(&self, text: &str) -> Result<Operand, String> {
        if let Some(variable) = self.variable(text) {
            return Ok(Operand::Variable(variable));
        }
        if !plain(text) {
            return Err(format!("unknown variable {}", text.trim()));
        }
        Ok(Operand::Fixed(Value::read(text)))
    }
    fn group(&self, node: &Node) -> Result<Condition, String> {
        let list = node.children.iter().map(|n| self.condition(n)).collect::<Result<Vec<_>, _>>()?;
        // Only "and" in small letters is one; it is "or" without a type.
        Ok(if node.get("type") == Some("and") { Condition::All(list) } else { Condition::Any(list) })
    }
    fn condition(&self, node: &Node) -> Result<Condition, String> {
        let text = node.text.trim();
        let ask = |question| Ok(Condition::Is(question, flag(text)));
        let equal = || -> Result<bool, String> { match Operator::read(node)? {
            Operator::Equal => Ok(true),
            Operator::NotEqual => Ok(false),
            other => Err(format!("{} with {other:?}", node.tag)),
        } };
        match node.tag.as_str() {
            "SubCondition" | "Condition" => self.group(node),
            "IsAction" => Ok(Condition::Action(action(text), equal()?)),
            "IsVariableFloat" | "IsVariableBool" => Ok(Condition::Number {
                name: known(node.need("name")?)?.to_owned(),
                operator: if node.tag == "IsVariableBool" { Operator::Equal } else { Operator::read(node)? },
                absolute: node.get("abs").is_some_and(flag),
                value: if node.tag == "IsVariableBool" { f32::from(u8::from(flag(text))) } else { number(text) },
            }),
            "CompareCustomVariable" => Ok(Condition::Compare(
                self.variable(node.need("VariableNameToCompare")?),
                Operator::read(node)?,
                match node.get("RightHSVariableNameToCompare").and_then(|n| self.variable(n)) {
                    Some(variable) => Operand::Variable(variable),
                    None => Operand::Fixed(Value::read(text)),
                },
            )),
            "IsAnimationFinished" => Ok(Condition::Finished(text.to_owned(), equal()?)),
            "CheckRandomRangeNumber" => Ok(Condition::Chance {
                from: node.get("StartNumber").map_or(0, |t| number(t) as i32),
                below: node.get("EndNumber").map_or(0, |t| number(t) as i32),
                operator: Operator::read(node)?,
                value: number(text),
            }),
            "IsWearing" => Ok(Condition::Wears {
                slot: index(&SLOTS, node.need("slot")?, "slot")?,
                item: item(text)?,
                wanted: equal()?,
            }),
            "ItemHasTag" => Ok(Condition::Tag(text.to_owned(), equal()?)),
            "IsFacingLeft" => ask(Question::FacesLeft),
            "IsTrnsformed" => ask(Question::Transformed),
            "IsItemTransformed" => ask(Question::ItemTransformed),
            "IsZombified" => ask(Question::Zombified),
            "IsSleepingOnaBed" => ask(Question::InBed),
            "IsDancing" => ask(Question::Dancing),
            "IsDarkTile" => ask(Question::DarkTile),
            "IsHoldingJumpKey" => ask(Question::JumpKey),
            "IsSitting" => ask(match node.get("ItemID").filter(|t| !t.is_empty()) {
                Some(name) => Question::SittingOn(item(name)?),
                None => Question::Sitting,
            }),
            "IsInState" => ask(Question::State(self.state(node.need("name")?))),
            "IsRenderMod" => {
                let name = text.strip_prefix("RENDER_MOD_").unwrap_or(text);
                Ok(Condition::Is(Question::Mod(1 << index(&MODS, name, "render mod")?), equal()?))
            }
            "IsRenderObjectFlag" => {
                let name = text.strip_prefix("RENDER_OBJECT_FLAG_").unwrap_or(text);
                Ok(Condition::Is(Question::Flag(1 << index(&FLAGS, name, "render flag")?), equal()?))
            }
            other => Err(format!("unknown condition {other}")),
        }
    }
    fn rules(&mut self, node: &Node) -> Result<Vec<Gated>, String> {
        let mut out = Vec::new();
        for n in &node.children {
            let rule = self.rule(n)?;
            out.push(Gated { on: self.states(n, "onState"), acts: acts(n, "onAction"), rule });
        }
        Ok(out)
    }
    fn rule(&mut self, n: &Node) -> Result<Rule, String> {
        let matrix = |kind| -> Result<Rule, String> {
            Ok(Rule::Matrix {
                kind,
                by: self.operand(&n.text)?,
                forced: n.get("forceValue").is_some_and(flag),
                add: kind == Kind::Rotate && n.get("incrementRotate").is_some_and(flag),
            })
        };
        Ok(match n.tag.as_str() {
            "SpriteRender" => match self.sprite_rule(n)? {
                Some(rule) => Rule::Sprite(rule),
                None => Rule::Nothing,
            },
            "Translate" => matrix(Kind::Translate)?,
            "Rotate" => matrix(Kind::Rotate)?,
            "Scale" => matrix(Kind::Scale)?,
            "Alpha" => Rule::Alpha(self.operand(&n.text)?),
            "Group" => Rule::Group(self.rules(n)?),
            "StopIf" => Rule::StopIf(self.group(n)?),
            "ArithmethicOperation" => {
                let sum = match n.need("OperationType")? {
                    "Set" => Sum::Set,
                    "Multiply" => Sum::Multiply,
                    "Add" => Sum::Add,
                    "Substract" => Sum::Subtract,
                    "Divide" => Sum::Divide,
                    "Normalize" => Sum::Normalize,
                    // The native table has no function for it.
                    "Randomize" => return Ok(Rule::Nothing),
                    other => return Err(format!("unknown operation {other}")),
                };
                let right = n.get("RightHandVariableName").unwrap_or_default();
                let right = if sum == Sum::Normalize && right.is_empty() {
                    Operand::Fixed(Value::default())
                } else {
                    self.operand(right)?
                };
                Rule::Calculate(self.variable(n.need("LeftHandVariableName")?), sum, right)
            }
            "RandomValueOperation" => Rule::Random(
                self.needed(n, "LeftHandVariableName")?,
                self.operand(n.need("MinVariableName")?)?,
                self.operand(n.need("MaxVariableName")?)?,
            ),
            "ContextUpdate" => self.context(n)?,
            "AvatarTransform" => Rule::Pose(self.pose(n)?),
            "LineRender" => Rule::Line {
                ends: [self.needed(n, "StartPointVariableName")?, self.needed(n, "EndPointVariableName")?],
                world: ["StartIsWorldPos", "EndIsWorldPos"].map(|a| n.get(a).is_some_and(flag)),
                color: colour(n.need("color")?).ok_or("bad line colour")?,
            },
            // A system the file does not have does nothing.
            "ParticleSystemUpdate" => self.systems.find(n.need("name")?).map_or(Rule::Nothing, Rule::Emit),
            "ParticleSystemOff" => self.systems.find(n.need("name")?).map_or(Rule::Nothing, Rule::EmitOff),
            "ParticleSystemLegacy" => Rule::Legacy(number(n.need("type")?) as i32),
            // Where the particles lie among the parts; `Renderer::behind` keeps the layer.
            "ParticleSystemRender" => Rule::Nothing,
            "MusicSource" => Rule::Music(Tune {
                file: setting(n, "MusicFile").unwrap_or_default().to_owned(),
                item: setting(n, "ItemID").map_or(Ok(0), item)?,
                fade_ms: setting(n, "FadeOutTimeMs").map_or(1500., number) as i32,
                range: setting(n, "Range").map_or(250., number) as i32,
                looping: setting(n, "Loop").is_none_or(flag),
            }),
            "AvatarOutline" => {
                let scale = |name: &str| n.get(name).map_or(Ok(1.), |t| numbers::<2>(t).map(|s| s[0]));
                let colours = n.child("Colours").map_or(&[][..], |all| &all.children);
                Rule::Outline {
                    colours: colours.iter().map(|one| colour(&one.text).ok_or("bad outline")).collect::<Result<_, _>>()?,
                    scales: [scale("startScale")?, scale("endScale")?],
                    period: number(n.need("duration")?).max(1.) as u64,
                }
            }
            "AvatarSilhouetteRender" => Rule::Trail(
                colour(n.need("color")?).ok_or("bad silhouette colour")?,
                (number(n.need("emissionInterval")?) * 1000.) as u64,
            ),
            "RenderClone" => Rule::Beside(n.get("offset").map_or(Ok([0.; 2]), numbers::<2>)?),
            "PlayerSpriteRender" => {
                let name = n.need("name")?;
                let sprite = self.sprites.iter_mut().find(|s| s.name == name);
                sprite.ok_or("no sprite for the picture of the wearer")?.file = PORTRAIT.to_owned();
                // The only file that has one; `avatar_render` takes it for granted.
                if n.get("hiddenParts") != Some("SHOES|PANTS") {
                    self.note("parts of the wearer's picture");
                }
                Rule::Nothing
            }
            other => return Err(format!("unknown rule {other}")),
        })
    }
    fn context(&mut self, n: &Node) -> Result<Rule, String> {
        if n.get("type").is_some_and(|t| t.starts_with("SetPet")) {
            self.moves_on = self.states(n, "onState");
        }
        let get = |name: &str| setting(n, name);
        let need = |name: &str| setting(n, name).ok_or(format!("ContextUpdate without {name}"));
        Ok(match n.need("type")? {
            "SetFlip" => {
                // One file says "false".
                let [x, y] = numbers::<2>(need("flip")?).unwrap_or_default();
                let period = get("flipPeriod").or(get("period")).map(number).filter(|p| *p != 0.);
                Rule::Flip([x == 1., y == 1.], period)
            }
            "SetTint" => {
                let text = need("tint")?;
                let tint = match self.variable(text) {
                    Some(variable) => Operand::Variable(variable),
                    None => {
                        let tint = colour(text).ok_or(format!("bad tint {text}"))?;
                        Operand::Fixed(Value::of(&tint.map(f32::from)))
                    }
                };
                Rule::Tint(tint, get("forceTint").is_some_and(flag))
            }
            "SetTintFromSlot" => Rule::SlotTint {
                slot: index(&SLOTS, need("slot")?, "slot")?,
                // The base colour otherwise.
                overlay: get("seedFG").is_some_and(flag),
            },
            "PositionSinPulse" => Rule::Pulse {
                period: number(need("period")?),
                scale: number(need("scale")?),
                clamp: get("clamp").is_some_and(flag),
            },
            "PositionFootY" => Rule::FootHeight,
            "PositionTargetOffset" => Rule::Aim(numbers(need("targetOffsetRange")?)?),
            "SetPetWalkRunJump" => {
                let get = |name: &str| need(name).map(number);
                self.motion = Motion::WalkRunJump {
                    least: get("PetWalkRunJump.minSpeed")?,
                    per_pixel: get("PetWalkRunJump.distSpeedMult")?,
                };
                Rule::Nothing
            }
            "SetPetFlySit" => {
                self.motion = Motion::FlySit {
                    speed: number(need("PetFlySit.speed")?),
                    offset: numbers(need("PetFlySit.offset")?)?,
                    fly_time: number(need("PetFlySit.flyTime")?),
                };
                Rule::Nothing
            }
            "SetPetFlyWalk" => {
                let get = |name: &str| need(name).map(number);
                self.motion = Motion::FlyWalk(FlyWalk {
                    landing_speed: get("PetFlyWalk.LandingSpeed")?,
                    walk_speed: get("PetFlyWalk.WalkSpeed")?,
                    fly_speed: get("PetFlyWalk.FlySpeed")?,
                    warp_distance: get("PetFlyWalk.WarpDistance")?,
                    duration: get("PetFlyWalk.FlightDuration")?,
                    landing: get("PetFlyWalk.LandingTimeStart")?,
                    takeoff: get("PetFlyWalk.FlightTimeStart")?,
                    fly_offset: numbers(need("PetFlyWalk.FlyingOffset")?)?,
                    walk_offset: numbers(need("PetFlyWalk.WalkOffset")?)?,
                });
                Rule::Nothing
            }
            other => return Err(format!("unknown context update {other}")),
        })
    }
    fn clock(&mut self) -> usize {
        self.clocks += 1;
        self.clocks - 1
    }
    fn pose(&mut self, n: &Node) -> Result<Pose, String> {
        let get = |name: &str| setting(n, name);
        let need = |name: &str| get(name).ok_or(format!("AvatarTransform without {name}"));
        let value = |name: &str, or: f32| get(name).map_or(or, number);
        Ok(match n.need("class")? {
            "ArmAngle" => {
                let curve = n.children.iter().find(|c| c.get("name") == Some("Curve"));
                let curve = match curve {
                    Some(curve) => {
                        let keys = keys(curve)?;
                        Some((self.clock(), value("animTime", 0.), keys))
                    }
                    None => None,
                };
                Pose::Arm(Arm {
                    front: match need("armName")? {
                        "arm1Angle" => false,
                        "arm2Angle" => true,
                        other => return Err(format!("unknown arm {other}")),
                    },
                    angle: value("armAngle", 0.),
                    additive: get("isAdditive").is_some_and(flag),
                    to_target: get("pointTowardsPunchTarget").is_some_and(flag),
                    switch: get("useFacingToSwitchArm").is_some_and(flag),
                    pulse: [value("pulseArmRate", 1000.), value("pulseArmScale", 0.)],
                    offset: value("angleOffset", 0.),
                    curve,
                })
            }
            "Face" => Pose::Face(
                index(&FACES, need("face")?, "face")? as u8,
                get("shakeFace").is_some_and(flag),
            ),
            "Emotion" => {
                let list = need("emotion")?.split('|').map(|e| index(&EMOTIONS, e, "emotion").map(|e| e as u8));
                Pose::Emotion(list.collect::<Result<_, _>>()?, value("interval", 0.), self.clock())
            }
            "FootPosition" => {
                let height = |name: &str| get(name).map_or(Ok(Operand::Fixed(Value::of(&[0.]))), |t| self.operand(t));
                Pose::Feet([height("foot1y")?, height("foot2y")?, height("foot1dy")?, height("foot2dy")?])
            }
            // Only the outline changes and restores these.
            "Scale" => match need("targetScale")? {
                "getCurrent" | "reset" => Pose::Colours([None; 3]),
                text => Pose::Scale(numbers(text)?),
            },
            "RenderData" => {
                let mut out = [None; 3];
                for (slot, name) in out.iter_mut().zip(["saturation", "brightness", "contrast"]) {
                    *slot = match get(name) {
                        None | Some("" | "getCurrent") => None,
                        // What an avatar has before any file changes it.
                        Some("reset") => Some(Operand::Fixed(Value::of(&[f32::from(u8::from(name != "contrast"))]))),
                        Some(text) => Some(self.operand(text)?),
                    };
                }
                Pose::Colours(out)
            }
            "ActionUpdate" => match need("action")? {
                "CLEAR" => Pose::Action(None),
                name => Pose::Action(Some(index(&ACTIONS, name, "action")? as u8)),
            },
            "NetAvatarAction" => Pose::Gesture(index(&ACTIONS, need("action")?, "action")? as u8),
            other => return Err(format!("unknown avatar change {other}")),
        })
    }
    /// `None` for a sprite the file does not have.
    fn sprite_rule(&mut self, n: &Node) -> Result<Option<SpriteRule>, String> {
        let pair = |name: &str, default| n.get(name).filter(|t| !t.is_empty()).map_or(Ok(default), numbers::<2>);
        let anchor = |name: &str| -> Result<[f32; 2], String> {
            Ok(match n.get(name).or(n.get("alignment")).unwrap_or("CENTER") {
                "CENTER" => [0.5; 2],
                "LEFT_CENTER" => [0., 0.5],
                "RIGHT_CENTER" => [1., 0.5],
                "UPPER_LEFT" => [0.; 2],
                "UPPER_CENTER" => [0.5, 0.],
                "UPPER_RIGHT" => [1., 0.],
                "DOWN_LEFT" => [0., 1.],
                "DOWN_CENTER" => [0.5, 1.],
                "DOWN_RIGHT" => [1.; 2],
                other => return Err(format!("unknown alignment {other}")),
            })
        };
        let name = n.need("name")?;
        let Some(sprite) = self.sprites.iter().position(|s| s.name == name) else {
            self.note("missing sprites");
            return Ok(None);
        };
        let flip = pair("flip", [0.; 2])?;
        let is = |name: &str| n.get(name).is_some_and(flag);
        Ok(Some(SpriteRule {
            sprite,
            offset: pair("offset", [0.; 2])?,
            scale: pair("scale", [1.; 2])?,
            // -1 is no flip.
            flip: flip.map(|v| v == 1.),
            anchors: [anchor("alignmentLeft")?, anchor("alignmentRight")?],
            pivot: pair("rotationPoint", [0.; 2])?,
            dye: match n.get("tintOverride").unwrap_or_default().to_ascii_uppercase().as_str() {
                "" => Dye::Context,
                "SKIN" => Dye::Skin,
                "PANTS" => Dye::Pants,
                "SKINORPANTS" => Dye::SkinOrPants,
                text => Dye::Fixed(colour(text).ok_or(format!("bad tint {text}"))?),
            },
            turn: if is("useFixedRotation") {
                Turn::Fixed(n.get("fixedRotation").map_or(0., number))
            } else if is("rotateToTarget") {
                Turn::ToTarget
            } else {
                Turn::Context
            },
            rotate_offset: is("rotateOffset"),
            additive: n.get("blend") == Some("ADDITIVE"),
            shadow: n.get("drawShadow").is_none_or(flag),
            stretch: is("stretchToTarget"),
        }))
    }
    /// Adds the animation, after those it consists of.
    fn clip(&mut self, n: &Node, child: bool, out: &mut Vec<Clip>) -> Result<Option<usize>, String> {
        let sprite = match n.get("sprite") {
            Some(name) => match self.sprites.iter().position(|s| s.name == name) {
                Some(sprite) => Some(sprite),
                None => {
                    self.note("missing sprites");
                    return Ok(None);
                }
            },
            None => None,
        };
        let variable = |name: &str| self.needed(n, name);
        let track = match n.tag.as_str() {
            "SpriteAnimation" => {
                let cells = n.children.iter().map(|f| numbers::<2>(&f.text).map(|v| v.map(|v| v as i32)));
                let cells = cells.collect::<Result<Vec<_>, _>>()?;
                if cells.is_empty() {
                    return Err("an animation without frames".into());
                }
                Track::Cells(cells)
            }
            "SpriteCurveAnimation" => {
                // One file has frames among its curves; they name nothing to change.
                let curves = n.children.iter().filter(|c| c.get("name").is_some());
                Track::Curves(curves.map(|c| Ok((Property::read(c.need("name")?)?, keys(c)?))).collect::<Result<_, String>>()?)
            }
            "CurveAnimationFloat" | "CurveAnimationVec2" | "CurveAnimationVec3" | "CurveAnimationVec4" => {
                let [curve] = n.children.as_slice() else { return Err("needs one curve".into()) };
                Track::Variable(self.needed(curve, "name")?, keys(curve)?)
            }
            "InterpolationFloatAnimation" | "InterpolationVec2Animation" | "InterpolationVec3Animation"
            | "InterpolationVec4Animation" => Track::Approach {
                variable: variable("variableName")?,
                target: match n.get("targetVariableName").filter(|t| !t.is_empty()) {
                    Some(_) => Operand::Variable(variable("targetVariableName")?),
                    None => Operand::Fixed(Value::read(n.need("targetValue")?)),
                },
                offset: n.get("offsetVariableName").and_then(|name| self.variable(name)),
            },
            "SpriteSinPulseAnimation" => {
                let mut pulses = Vec::new();
                for p in &n.children {
                    pulses.push(Pulse {
                        property: Property::read(p.need("name")?)?,
                        period: setting(p, "period").map_or(1000., number),
                        scale: setting(p, "scale").map_or(1., number),
                        offset: setting(p, "offset").map_or(Value::of(&[0.]), Value::read),
                    });
                }
                Track::Pulses(pulses)
            }
            "SequenceAnimation" => {
                let mut parts = Vec::new();
                for part in &n.children {
                    parts.extend(self.clip(part, true, out)?);
                }
                if parts.is_empty() {
                    return Err("an empty sequence".into());
                }
                Track::Sequence(parts)
            }
            "DelayAnimation" => Track::Delay,
            "VisibilityAnimation" => Track::Visible(n.get("visibility").is_some_and(flag)),
            other => return Err(format!("unknown animation {other}")),
        };
        let time = n.get(if n.tag == "DelayAnimation" { "delayTime" } else { "animTime" }).unwrap_or("0");
        out.push(Clip {
            name: n.get("name").unwrap_or_default().to_owned(),
            sprite,
            track,
            milliseconds: self.operand(time).unwrap_or(Operand::Fixed(Value::of(&[0.]))),
            looped: n.get("isLoop").is_some_and(flag),
            auto: n.get("autoPlay").is_some_and(flag),
            child,
            on: self.states(n, "playOnState"),
            acts: acts(n, "playOnAction"),
            left: facing(n),
        });
        Ok(Some(out.len() - 1))
    }
    fn machine(&mut self, n: &Node) -> Result<(), String> {
        let name = n.need("name")?.to_owned();
        let mut states = Vec::new();
        for s in n.found("State") {
            states.push(State {
                name: s.need("name")?.trim().to_owned(),
                exit_time: s.get("ExitTime").map_or(0., number),
                temporary: s.get("IsTemporary").is_some_and(flag),
            });
        }
        if states.is_empty() {
            return Err(format!("{name} has no states"));
        }
        let state = |text: &str| states.iter().position(|s| s.name == text.trim());
        let start = n.found("States").iter().find_map(|s| s.get("start")).and_then(state).unwrap_or(0);
        self.machines.push(Machine { name, start, states, moves: Vec::new() });
        Ok(())
    }
    /// The conditions may name states of any machine, so all are known by now.
    fn moves(&self, n: &Node, machine: &Machine) -> Result<Vec<Transition>, String> {
        let state = |text: &str| machine.states.iter().position(|s| s.name == text.trim());
        let mut out = Vec::new();
        for t in n.found("Transition") {
            let when = t.child("Condition").map_or(Ok(Condition::All(Vec::new())), |c| self.group(c))?;
            if let Some(to) = state(t.need("to")?) {
                out.push(Transition { to, from: t.need("from")?.split('|').filter_map(state).collect(), when });
            }
        }
        Ok(out)
    }
}
/// The names `IsVariableFloat` and `IsVariableBool` know about an avatar.
fn known(name: &str) -> Result<&str, String> {
    match name {
        "speed.x" | "speed.y" | "speed.length" | "pet.velocity.x" | "pet.velocity.y" | "pet.velocity.length"
        | "distanceToPet" | "pet.facingLeft" | "onGround" | "onIce" | "onMud" | "underWater" | "facingLeft"
        | "isMannequin" | "isSurfing" | "isInvisible" | "isBattleLeash" | "isInPetBattle" => Ok(name),
        other => Err(format!("unknown property {other}")),
    }
}
fn options(node: &Node) -> Options {
    let sets = node.children.iter().filter(|s| s.tag == "Set");
    sets.filter_map(|s| Some((s.get("name")?.to_owned(), s.text.trim().trim_matches('"').to_owned()))).collect()
}
fn place(node: &Node) -> Result<Place, String> {
    Ok(match node.get("value").map(str::trim) {
        None | Some("") => Place::Part,
        Some("playerCenter") => Place::Center,
        Some("playerGround") => Place::Ground,
        Some("useWorldPos") => Place::World,
        Some("shoulder") => Place::Shoulder,
        Some(text) => Place::Offset(numbers(text)?),
    })
}

impl Renderer {
    pub fn read(xml: &str) -> Result<Self, String> {
        let root = parse(xml)?;
        if root.tag != "ItemRenderer" {
            return Err("not an ItemRenderer".into());
        }
        let nothing = Node::default();
        let data = root.child("Data").unwrap_or(&nothing);
        let rules = root.child("RenderRules").unwrap_or(&nothing);
        let mut reader = Reader {
            sprites: Vec::new(),
            machines: Vec::new(),
            variables: Vec::new(),
            clocks: 0,
            missing: Vec::new(),
            motion: Motion::Class,
            moves_on: Vec::new(),
            systems: Systems::default(),
        };
        // An effect nobody understands does not cost the item its look.
        match Systems::of(data) {
            Ok(systems) => reader.systems = systems,
            Err(_) => reader.note("particle systems"),
        }
        for n in data.found("Sprite") {
            // Those with `fname` belong to tile stamps.
            let (Some(name), Some(size)) = (n.get("name"), n.get("textureSize")) else { continue };
            // A picture of the wearer has no file.
            let pictures = || rules.found("PlayerSpriteRender");
            let Some(file) = n.get("fileName").or_else(|| pictures().iter().any(|p| p.get("name") == Some(name)).then_some(PORTRAIT))
            else {
                continue;
            };
            let size = numbers::<2>(size).unwrap_or([number(size); 2]);
            if size.iter().any(|v| !(1. ..=2048.).contains(v)) || crate::media::validate_relative(file).is_err() {
                return Err(format!("bad sprite {name}"));
            }
            let cell = n.get("frame").map_or(Ok([0.; 2]), numbers::<2>)?.map(|v| v as i32);
            reader.sprites.push(SpriteDef { name: name.to_owned(), file: file.to_owned(), size, cell });
        }
        for n in data.found("VariableMap").iter().flat_map(|n| n.found("Set")) {
            reader.variables.push((n.need("name")?.trim().to_owned(), Value::read(&n.text)));
        }
        let machines = data.found("StateMachine");
        for n in &machines {
            reader.machine(n)?;
        }
        for (i, n) in machines.iter().enumerate() {
            let moves = reader.moves(n, &reader.machines[i])?;
            reader.machines[i].moves = moves;
        }
        let mut clips = Vec::new();
        for n in data.children.iter().filter(|n| n.tag == "Animations").flat_map(|n| &n.children) {
            reader.clip(n, false, &mut clips)?;
        }
        let mut sets: Vec<Set> = Vec::new();
        for n in &rules.children {
            let set = Set {
                name: n.tag.clone(),
                place: place(n)?,
                generic: n.get("preApplyGenericRender").is_some_and(flag),
                rules: reader.rules(n)?,
            };
            sets.push(set);
        }
        // `updateStage` puts a system at the end of that list by itself (5.43
        // `ItemRenderDataInfo::LoadData` 14103a530).
        for (i, system) in reader.systems.list.iter().enumerate() {
            let Some(stage) = &system.update_stage else { continue };
            let on = system.update_state.iter().map(|s| reader.state(s)).collect();
            let gated = Gated { on, acts: Vec::new(), rule: Rule::Emit(i) };
            match sets.iter_mut().find(|s| s.name == *stage) {
                Some(set) => set.rules.push(gated),
                None => sets.push(Set { name: stage.clone(), place: Place::Part, generic: false, rules: vec![gated] }),
            }
        }
        let shared = reader.systems.customs().into_iter();
        let shared = shared.filter_map(|name| Some((name.to_owned(), reader.variable(name)?))).collect();
        let (mut always, mut on_action, mut on_state) = (Options::new(), Vec::new(), Vec::new());
        for n in data.found("RenderOptions").iter().flat_map(|n| &n.children) {
            match n.tag.as_str() {
                "Default" => always.extend(options(n)),
                "Override" => {
                    on_action.extend(acts(n, "overrideOnAction").into_iter().map(|a| (a, options(n))));
                    on_state.extend(reader.states(n, "overrideOnState").into_iter().map(|s| (s, options(n))));
                }
                _ => {}
            }
        }
        let find = |name: &str| always.iter().find(|o| o.0 == name).map(|o| o.1.as_str());
        let twin = find("PetOffsetDuplication").map_or(Ok([32., 0.]), numbers::<2>)?;
        let force_face = find("UsePetForceFaceTime").is_none_or(flag);
        let pet_faces = find("PetUpdatesFacing").is_some_and(flag);
        Ok(Self {
            sprites: reader.sprites,
            clips,
            machines: reader.machines,
            variables: reader.variables,
            sets,
            options: always,
            on_action,
            on_state,
            clocks: reader.clocks,
            missing: reader.missing,
            motion: reader.motion,
            moves_on: reader.moves_on,
            twin,
            force_face,
            pet_faces,
            systems: Arc::new(reader.systems),
            shared,
            stamp: data.child("TileStampData").and_then(TileStamp::read),
            drawing: rules
                .children
                .iter()
                .flat_map(|list| list.found("ParticleSystemRender").into_iter().map(move |n| (n, list)))
                .filter_map(|(n, list)| Some((n.get("name")?.trim().to_owned(), list.tag.clone())))
                .collect(),
        })
    }
    pub fn load(path: &Path) -> Result<Self, String> {
        const LIMIT: u64 = 1 << 20;
        let size = std::fs::metadata(path).map_err(|e| e.to_string())?.len();
        if size > LIMIT {
            return Err("file too large".into());
        }
        Self::read(&std::fs::read_to_string(path).map_err(|e| e.to_string())?)
    }
    /// The sheets its sprites use, such as `game/pets.rttex`.
    pub fn files(&self) -> impl Iterator<Item = &str> {
        self.sprites.iter().map(|s| s.file.as_str()).filter(|f| *f != PORTRAIT)
    }
    /// Whether it replaces a pet (`NeedRenderPet`).
    pub fn draws_pet(&self) -> bool {
        self.options.iter().any(|o| o.0 == "NeedRenderPet" && flag(&o.1))
    }
    /// Whether the particles of a system with a place of their own among the parts lie behind the
    /// avatar: in the original they are drawn by the list that names them.
    pub fn behind(&self, system: usize) -> bool {
        const BEHIND: [&str; 8] = [
            "RenderAura",
            "RenderBehind",
            "RenderBackpack",
            "RenderBackHat",
            "RenderBackHair",
            "RenderChestBackItem",
            "RenderBackArm",
            "RenderBackHandItem",
        ];
        let system = &self.systems.list[system];
        system.render_stage.as_deref().or(self.drawn_by(&system.name)).is_some_and(|list| BEHIND.contains(&list))
    }
    fn drawn_by(&self, system: &str) -> Option<&str> {
        self.drawing.iter().find(|d| d.0 == system).map(|d| d.1.as_str())
    }
    fn set(&self, name: &str) -> Option<&Set> {
        self.sets.iter().find(|s| s.name == name)
    }
    pub fn has(&self, name: &str) -> bool {
        self.set(name).is_some()
    }
    pub fn place(&self, name: &str) -> Place {
        self.set(name).map_or(Place::Part, |s| s.place)
    }
    /// Whether the ordinary sprite of the part is drawn below the rules (`preApplyGenericRender`).
    pub fn keeps_generic(&self, name: &str) -> bool {
        self.set(name).is_some_and(|s| s.generic)
    }
}
/// The installed game's file of this name, read once; `None` when it is missing or has parts this
/// reader does not know.
pub fn installed(name: &[u8]) -> Option<&'static Renderer> {
    type Files = Mutex<HashMap<String, Option<&'static Renderer>>>;
    static FILES: OnceLock<Files> = OnceLock::new();
    let name = std::str::from_utf8(name).ok().filter(|n| n.ends_with(".xml") && !n.contains(['/', '\\', ':']))?;
    let mut files = FILES.get_or_init(Files::default).lock().unwrap_or_else(|e| e.into_inner());
    if let Some(known) = files.get(name) {
        return *known;
    }
    let path = crate::storage::game_files(&format!("GameData/ItemRenderers/{name}")).next();
    let read = path.and_then(|p| Renderer::load(&p).ok()).map(|r| &*Box::leak(Box::new(r)));
    files.insert(name.to_owned(), read);
    read
}

// ---------------------------------------------------------------- state

/// What the conditions and rules can ask about the owner.
#[derive(Clone, Debug, Default)]
pub struct Input {
    /// Game clock and seconds since the last update.
    pub ms: u64,
    pub dt: f32,
    /// Bottom centre of the avatar, and the same moved to where it sits or sleeps.
    pub feet: [f32; 2],
    pub center: [f32; 2],
    /// Shoulder of the front arm.
    pub shoulder: [f32; 2],
    /// `eAvatarAction`; see `action`.
    pub action: u8,
    /// The punch's target while the owner punches.
    pub punch: Option<[f32; 2]>,
    /// A punch began since the last update, even if one was still going on.
    pub struck: bool,
    /// The punch under way is not this item's: its punch lists rest.
    pub other_punch: bool,
    /// Something held is open or running, such as an umbrella.
    pub hand_open: bool,
    pub speed: [f32; 2],
    /// The pet's.
    pub velocity: [f32; 2],
    pub grounded: bool,
    pub wet: bool,
    pub owner_left: bool,
    pub pet_left: bool,
    pub distance: f32,
    pub leash: bool,
    pub battling: bool,
    pub surfing: bool,
    pub invisible: bool,
    pub zombie: bool,
    /// In the ship of a star fighter's shoes.
    pub fighter: bool,
    pub transformed: bool,
    pub item_transformed: bool,
    /// Item sat on, or 0 while sitting on nothing known.
    pub sitting: Option<u16>,
    pub in_bed: bool,
    pub dark_tile: bool,
    pub jump_key: bool,
    /// One bit for each `eAvatarRendererMods`.
    pub mods: u16,
    /// `eRenderObjectFlags`.
    pub flags: u32,
    pub worn: [u16; 9],
    /// Base and overlay seed colour of each worn item.
    pub seeds: [[[u8; 4]; 2]; 9],
    pub skin: [u8; 4],
    pub pants_skin: [u8; 4],
    /// Back and front arm, degrees as the pose has them.
    pub arms: [f32; 2],
    /// Height of the right and left foot.
    pub bob: [f32; 2],
    pub respawn: [f32; 2],
    /// What the server's settings change on named sprites, without and in a shadow pass.
    pub gates: Vec<(&'static str, [crate::clothing::custom::Gate; 2])>,
}
impl Input {
    fn side(&self) -> f32 {
        if self.owner_left { -1. } else { 1. }
    }
    fn dances(&self) -> bool {
        ACTIONS[usize::from(self.action).min(ACTIONS.len() - 1)].starts_with("DANCE")
    }
    /// Shadow passes have no tints, lines or additive arms.
    fn shadow(&self) -> bool {
        self.mods & (PLAYER_SHADOW | 1 << 6) != 0
    }
    fn property(&self, name: &str) -> f32 {
        let flag = |v: bool| f32::from(u8::from(v));
        match name {
            "speed.x" => self.speed[0],
            "speed.y" => self.speed[1],
            "speed.length" => self.speed[0].hypot(self.speed[1]),
            "pet.velocity.x" => self.velocity[0],
            "pet.velocity.y" => self.velocity[1],
            "pet.velocity.length" => self.velocity[0].hypot(self.velocity[1]),
            "distanceToPet" => self.distance,
            "pet.facingLeft" => flag(self.pet_left),
            "onGround" => flag(self.grounded),
            "underWater" => flag(self.wet),
            "facingLeft" => flag(self.owner_left),
            "isMannequin" => flag(self.mods & MANNEQUIN != 0),
            "isSurfing" => flag(self.surfing),
            "isInvisible" => flag(self.invisible),
            "isBattleLeash" => flag(self.leash),
            "isInPetBattle" => flag(self.battling),
            // onIce and onMud are not tracked.
            _ => 0.,
        }
    }
}
#[derive(Clone, Copy, Debug, Default)]
struct Running {
    playing: bool,
    finished: bool,
    /// Current frame, or part of a sequence.
    frame: usize,
    /// Share of the frame, or of the whole time.
    clock: f32,
}
#[derive(Clone, Copy, Debug)]
struct Shown {
    cell: [i32; 2],
    moved: [f32; 2],
    scale: [f32; 2],
    angle: f32,
    alpha: f32,
    visible: bool,
}
/// The animations, states and variables of one file for one owner.
#[derive(Clone, Debug)]
pub struct Play {
    pub renderer: &'static Renderer,
    /// The tags its item has, for `ItemHasTag`.
    pub tags: Vec<String>,
    pub flight: f32,
    /// Each machine's state and what is left of its `ExitTime`.
    states: Vec<(usize, f32)>,
    clips: Vec<Running>,
    sprites: Vec<Shown>,
    variables: Vec<Value>,
    /// Arm curves and emotions: progress and when it last advanced.
    clocks: Vec<(f32, u64)>,
    /// Angles the rules gave the arms in this and the last update.
    arms: [Option<f32>; 2],
    turned: [bool; 2],
    target: [f32; 2],
    /// Facing and action the animations were last chosen for.
    chosen: Option<(bool, u8)>,
    punching: bool,
}
/// A sprite to draw, or a line.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layer {
    pub file: &'static str,
    pub size: [f32; 2],
    pub cell: [i32; 2],
    pub at: [f32; 2],
    /// The point of the sprite that lies on `at`.
    pub anchor: [f32; 2],
    /// The point it turns about, from `at`.
    pub pivot: [f32; 2],
    pub scale: [f32; 2],
    pub angle: f32,
    pub left: bool,
    pub upside: bool,
    pub tint: [u8; 4],
    pub additive: bool,
    /// The other end of a line two pixels wide.
    pub line: Option<[f32; 2]>,
    /// Placed in the world and not on the avatar.
    pub fixed: bool,
}
/// What the rules ask of one of the file's particle systems this frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wish {
    /// `ParticleSystemUpdate`.
    Run,
    /// The same rule while its states and actions do not hold.
    Rest,
    /// `ParticleSystemOff`.
    Off,
}
/// One of `Renderer::systems` and where the rules have it.
#[derive(Clone, Debug, PartialEq)]
pub struct Emission {
    pub system: usize,
    pub wish: Wish,
    pub at: [f32; 2],
    pub angle: f32,
    pub left: bool,
    pub target: [f32; 2],
    pub tint: [u8; 4],
}
/// What `AvatarTransform` asks of the avatar's own pose.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Changes {
    /// Back and front arm.
    pub arms: [Option<f32>; 2],
    /// `eFaces`, and whether it shakes.
    pub face: Option<(u8, bool)>,
    /// `eAvatarEmotion`.
    pub emotion: Option<u8>,
    /// Height of the right and left foot, then their speed.
    pub feet: Option<[f32; 4]>,
    pub scale: Option<[f32; 2]>,
    /// Saturation, brightness and contrast.
    pub colours: [Option<f32>; 3],
    /// An action that replaces the avatar's, or none to end that.
    pub action: Option<Option<u8>>,
    /// An emote to start.
    pub gesture: Option<u8>,
}
impl Changes {
    pub fn merge(&mut self, other: Self) {
        let Self { arms, face, emotion, feet, scale, colours, action, gesture } = other;
        for (mine, theirs) in self.arms.iter_mut().zip(arms) {
            *mine = theirs.or(*mine);
        }
        for (mine, theirs) in self.colours.iter_mut().zip(colours) {
            *mine = theirs.or(*mine);
        }
        self.face = face.or(self.face);
        self.emotion = emotion.or(self.emotion);
        self.feet = feet.or(self.feet);
        self.scale = scale.or(self.scale);
        self.action = action.or(self.action);
        self.gesture = gesture.or(self.gesture);
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Output {
    pub layers: Vec<Layer>,
    pub emissions: Vec<Emission>,
    /// `ParticleSystem` types and where to add them.
    pub legacy: Vec<(i32, [f32; 2])>,
    pub copies: Vec<Copied>,
    pub tunes: Vec<&'static Tune>,
    pub changes: Changes,
}
/// Where a list of rules starts and what it draws with.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pen {
    pub at: [f32; 2],
    pub angle: f32,
    pub scale: [f32; 2],
    pub flip: [bool; 2],
    pub tint: [u8; 4],
    /// `at` is a place in the world and nothing is mirrored.
    pub world: bool,
    /// The owner's side, which mirrors every movement.
    left: bool,
    target: [f32; 2],
    matrix: Matrix,
}
/// Columns x, y and the translation.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Matrix([f32; 6]);
impl Matrix {
    fn new(at: [f32; 2], angle: f32, scale: [f32; 2]) -> Self {
        let (sin, cos) = angle.to_radians().sin_cos();
        Self([cos * scale[0], sin * scale[0], -sin * scale[1], cos * scale[1], at[0], at[1]])
    }
    fn then(self, next: Self) -> Self {
        let ([a, b, c, d, x, y], n) = (self.0, next.0);
        let turn = |v: f32, w: f32| [a * v + c * w, b * v + d * w];
        let ([e, f], [g, h], [p, q]) = (turn(n[0], n[1]), turn(n[2], n[3]), turn(n[4], n[5]));
        Self([e, f, g, h, p + x, q + y])
    }
}
impl Pen {
    pub fn new(input: &Input, at: [f32; 2], angle: f32, world: bool) -> Self {
        let mut pen = Self {
            at,
            angle,
            scale: [1.; 2],
            flip: [input.owner_left, false],
            tint: [255; 4],
            world,
            left: input.owner_left && !world,
            target: input.punch.unwrap_or([input.center[0] + 32. * input.side(), input.center[1]]),
            matrix: Matrix([0.; 6]),
        };
        pen.rebuild();
        pen
    }
    fn rebuild(&mut self) {
        self.matrix = Matrix::new(self.at, self.angle, self.scale);
        if self.left {
            self.matrix = self.matrix.then(Matrix([-1., 0., 0., 1., 0., 0.]));
        }
    }
    /// 5.43 `MatrixRenderAction` 1410b1d90.
    fn change(&mut self, kind: Kind, by: Value, forced: bool, add: bool) {
        let pair = [by.at(0), by.at(1)];
        match (kind, forced, add) {
            (Kind::Rotate, _, true) => self.angle += pair[0],
            (Kind::Translate, true, _) => self.at = pair,
            (Kind::Rotate, true, _) => self.angle = pair[0],
            (Kind::Scale, true, _) => self.scale = pair,
            _ => {
                self.matrix = self.matrix.then(match kind {
                    Kind::Translate => Matrix::new(pair, 0., [1.; 2]),
                    Kind::Rotate => Matrix::new([0.; 2], pair[0], [1.; 2]),
                    Kind::Scale => Matrix::new([0.; 2], 0., pair),
                });
                let [a, b, c, d, x, y] = self.matrix.0;
                self.at = [x, y];
                // A mirrored x axis points the other way.
                self.angle = b.atan2(a).to_degrees() + if self.left { 180. } else { 0. };
                self.scale = [a.hypot(b), c.hypot(d)];
                return;
            }
        }
        self.rebuild();
    }
}
/// 5.43 `SinPulseByMS`.
pub(crate) fn pulse(ms: u64, period: f32) -> f32 {
    let whole = period.abs() as u64;
    if whole == 0 {
        return 0.;
    }
    ((ms % whole) as f32 / period * std::f32::consts::TAU).sin()
}
pub(crate) fn curve(keys: &[Key], time: f32) -> Value {
    let next = keys.iter().position(|k| k.0 >= time).unwrap_or(keys.len() - 1);
    let (a, b) = (keys[next.saturating_sub(1)], keys[next]);
    let share = if b.0 > a.0 { ((time - a.0) / (b.0 - a.0)).clamp(0., 1.) } else { 1. };
    let mut out = b.1;
    for (i, v) in out.v.iter_mut().enumerate() {
        *v = a.1.v[i] + (b.1.v[i] - a.1.v[i]) * share;
    }
    out
}
pub(crate) fn turned([x, y]: [f32; 2], degrees: f32) -> [f32; 2] {
    let (sin, cos) = degrees.to_radians().sin_cos();
    [cos * x - sin * y, sin * x + cos * y]
}
fn unwind(degrees: f32) -> f32 {
    (degrees + 180.).rem_euclid(360.) - 180.
}
/// `AngleBetweenPointsInDegrees`.
pub(crate) fn towards(from: [f32; 2], to: [f32; 2]) -> f32 {
    (to[1] - from[1]).atan2(to[0] - from[0]).to_degrees()
}

impl Play {
    pub fn new(renderer: &'static Renderer) -> Self {
        let shown = |s: &SpriteDef| Shown {
            cell: s.cell,
            moved: [0.; 2],
            scale: [1.; 2],
            angle: 0.,
            alpha: 1.,
            visible: true,
        };
        let mut play = Self {
            renderer,
            tags: Vec::new(),
            flight: 0.,
            states: renderer.machines.iter().map(|m| (m.start, m.states[m.start].exit_time)).collect(),
            clips: vec![Running::default(); renderer.clips.len()],
            sprites: renderer.sprites.iter().map(shown).collect(),
            variables: renderer.variables.iter().map(|v| v.1).collect(),
            clocks: vec![(0., 0); renderer.clocks],
            arms: [None; 2],
            turned: [false; 2],
            target: [0.; 2],
            chosen: None,
            punching: false,
        };
        for (i, clip) in renderer.clips.iter().enumerate() {
            if clip.auto && !clip.child {
                play.start(i);
            }
        }
        play
    }
    fn find(&self, name: &str) -> Option<usize> {
        self.renderer.variables.iter().position(|v| v.0 == name)
    }
    /// Sets a variable the game itself fills, such as `PetFlyWalk.IsFlying`.
    pub fn set(&mut self, name: &str, value: bool) {
        if let Some(i) = self.find(name) {
            self.variables[i] = Value::of(&[f32::from(u8::from(value))]);
        }
    }
    /// Sets a variable from the text the server sends (`OnItemVariablesHasChanged`).
    pub fn set_text(&mut self, name: &str, text: &str) {
        if let Some(i) = self.find(name) {
            self.variables[i] = Value::read(text);
        }
    }
    fn put(&mut self, name: &str, values: &[f32]) {
        if let Some(i) = self.find(name) {
            self.variables[i] = Value::of(values);
        }
    }
    fn get(&self, r: Ref) -> Value {
        let value = self.variables[r.variable];
        r.part.map_or(value, |part| Value::of(&[value.at(part)]))
    }
    fn value(&self, operand: Operand) -> Value {
        match operand {
            Operand::Fixed(value) => value,
            Operand::Variable(r) => self.get(r),
        }
    }
    fn change(&mut self, r: Ref, by: impl Fn(usize, f32) -> f32) {
        let value = &mut self.variables[r.variable];
        match r.part {
            Some(part) => value.v[part] = by(0, value.v[part]),
            None => (0..value.len).for_each(|i| value.v[i] = by(i, value.v[i])),
        }
    }
    fn within(&self, on: &[StateRef]) -> bool {
        on.iter().any(|&(m, s)| self.states.get(m).is_some_and(|state| state.0 == s))
    }
    /// An option of the file for the current action and states, as text.
    pub fn option(&self, action: u8, name: &str) -> Option<&'static str> {
        let r = self.renderer;
        let special = r
            .on_action
            .iter()
            .find(|o| o.0 == action)
            .map(|o| &o.1)
            .or_else(|| r.on_state.iter().find(|o| self.within(&[o.0])).map(|o| &o.1));
        let find = |list: &'static Options| list.iter().find(|o| o.0 == name).map(|o| o.1.as_str());
        special.and_then(find).or_else(|| find(&r.options))
    }
    pub fn allows(&self, action: u8, name: &str) -> bool {
        self.option(action, name).map_or(ON.contains(&name), flag)
    }
    /// An option as it is without regard to actions and states.
    pub fn always(&self, name: &str) -> bool {
        let own = self.renderer.options.iter().find(|o| o.0 == name);
        own.map_or(ON.contains(&name), |o| flag(&o.1))
    }
    /// The text of such an option, without what is empty.
    pub fn default_text(&self, name: &str) -> Option<&'static str> {
        let own = self.renderer.options.iter().find(|o| o.0 == name)?;
        Some(own.1.trim()).filter(|t| !t.is_empty())
    }
    /// The file's `eAvatarAction` for the avatar's `raw` one (5.63 `AvROState::GetAction`
    /// 1401ec280). A punch counts only when it is `own`; most files know few actions.
    pub fn action(&self, raw: u8, own: bool, input: &Input, double_jump: bool) -> u8 {
        let is = |name| raw == action(name);
        let all = self.always("IncludeAllActions");
        if all && is("DIE") {
            return raw;
        }
        if is("PUNCH") && own {
            return raw;
        }
        if double_jump {
            return action("JUMPDOUBLE");
        }
        if is("JUMP") || is("FALL") {
            let speed = input.speed[1];
            let near = self.renderer.options.iter().find(|o| o.0 == "JumpEndStateRange").map_or(0., |o| number(&o.1));
            if speed.abs() < near {
                return action("JUMPEND");
            } else if speed < -0.5 {
                return action("JUMP");
            } else if speed > 0.5 {
                return action("FALL");
            }
        } else if is("WALK") || is("DANCE") || is("SWIM") {
            return raw;
        }
        match all {
            true if input.sitting.is_some() => action("SITTING"),
            true if is("FALL") => action("JUMP"),
            true if !is("PUNCH") => raw,
            _ => action("IDLE"),
        }
    }
    /// A number option plus the variable of that name (`AdditionalClothingOffset`).
    pub fn amount(&self, action: u8, name: &str) -> f32 {
        let variable = self.find(name).map_or(0., |i| self.variables[i].at(0));
        self.option(action, name).map_or(0., number) + variable
    }

    fn start(&mut self, clip: usize) {
        self.clips[clip] = Running { playing: true, ..Running::default() };
        let c = &self.renderer.clips[clip];
        match &c.track {
            Track::Sequence(parts) => self.start(parts[0]),
            Track::Cells(cells) => {
                if let Some(sprite) = c.sprite {
                    self.sprites[sprite].cell = cells[0];
                }
            }
            _ => {}
        }
    }
    fn stop(&mut self, clip: usize) {
        self.clips[clip].playing = false;
        self.clips[clip].finished = false;
        if let Track::Sequence(parts) = &self.renderer.clips[clip].track {
            parts.iter().for_each(|&part| self.stop(part));
        }
    }
    /// 5.63 `UpdateState` 140a15030 and `UpdateAction` 140a14d00: starts the animations of new
    /// states or actions and stops the others.
    fn choose(&mut self, changed: bool, input: &Input) {
        let now = (input.owner_left, input.action);
        let (turned, acted) = match self.chosen.replace(now) {
            Some((left, action)) => (left != now.0, action != now.1),
            None => (true, true),
        };
        let fresh = changed || (turned && acted);
        let by_action = self.renderer.machines.is_empty() || self.allows(input.action, "UseActionsWithStates");
        for (i, clip) in self.renderer.clips.iter().enumerate() {
            let sided = turned && clip.left.is_some();
            let side = clip.left.is_none_or(|left| left == input.owner_left);
            if clip.child {
                continue;
            }
            if !clip.on.is_empty() && (fresh || sided) {
                if side && self.within(&clip.on) { self.start(i) } else { self.stop(i) }
            } else if by_action && !clip.acts.is_empty() && (acted || sided) {
                if side && clip.acts.contains(&input.action) { self.start(i) } else { self.stop(i) }
            }
        }
    }
    fn animate(&mut self, i: usize, input: &Input) {
        if !self.clips[i].playing {
            return;
        }
        let clip = &self.renderer.clips[i];
        let whole = self.value(clip.milliseconds).at(0);
        let passed = |parts: usize| if whole > 0. { input.dt * 1000. * parts as f32 / whole } else { f32::INFINITY };
        let mut running = self.clips[i];
        let mut done = false;
        match &clip.track {
            Track::Cells(cells) => {
                running.clock += passed(cells.len());
                if whole <= 0. {
                    done = true;
                } else if running.clock > 1. {
                    running.clock = 0.;
                    done = running.frame + 1 == cells.len();
                    running.frame = (running.frame + 1).min(cells.len() - 1);
                }
                if let Some(sprite) = clip.sprite {
                    self.sprites[sprite].cell = cells[running.frame];
                }
            }
            Track::Sequence(parts) => {
                let part = parts[running.frame];
                self.animate(part, input);
                if !self.clips[part].playing || self.clips[part].finished {
                    done = running.frame + 1 == parts.len();
                    if !done {
                        running.frame += 1;
                        self.start(parts[running.frame]);
                    }
                }
            }
            Track::Visible(visible) => {
                if let Some(sprite) = clip.sprite {
                    self.sprites[sprite].visible = *visible;
                }
                done = true;
            }
            Track::Pulses(pulses) => {
                for p in pulses {
                    let v = pulse(input.ms, p.period) * p.scale;
                    self.show(clip.sprite, p.property, Value::of(&[v + p.offset.at(0), v + p.offset.at(1)]));
                }
                // Without a time it goes on until it is stopped.
                running.clock += if whole > 0. { passed(1) } else { 0. };
                done = running.clock >= 1.;
            }
            Track::Curves(_) | Track::Variable(..) | Track::Approach { .. } | Track::Delay => {
                running.clock += passed(1);
                done = running.clock >= 1.;
                running.clock = running.clock.min(1.);
                // A loop shows its first key again and never its last.
                let clock = if done && clip.looped { 0. } else { running.clock };
                match &clip.track {
                    Track::Curves(curves) => {
                        for (property, keys) in curves {
                            self.show(clip.sprite, *property, curve(keys, clock));
                        }
                    }
                    Track::Variable(variable, keys) => {
                        let value = curve(keys, clock);
                        self.change(*variable, |i, _| value.at(i));
                    }
                    Track::Approach { variable, target, offset } => {
                        let target = self.value(*target);
                        let offset = offset.map_or(Value::of(&[0.]), |o| self.get(o));
                        self.change(*variable, |i, v| v - (v - target.at(i) - offset.at(i)) * clock);
                    }
                    _ => {}
                }
            }
        }
        if done {
            running.playing = false;
            running.finished = true;
        }
        self.clips[i] = running;
        if done && clip.looped {
            self.start(i);
        }
    }
    fn show(&mut self, sprite: Option<usize>, property: Property, value: Value) {
        let Some(sprite) = sprite.map(|s| &mut self.sprites[s]) else { return };
        let (x, y) = (value.at(0), value.at(1));
        match property {
            Property::Position => sprite.moved = [x, y],
            Property::X => sprite.moved[0] = x,
            Property::Y => sprite.moved[1] = x,
            Property::Scale => sprite.scale = [x, y],
            Property::Width => sprite.scale[0] = x,
            Property::Height => sprite.scale[1] = x,
            Property::Rotation => sprite.angle = x,
            Property::Alpha => sprite.alpha = x,
        }
    }

    fn holds(&self, condition: &Condition, input: &Input, rand: &mut Rand) -> bool {
        match condition {
            Condition::All(list) => list.iter().all(|c| self.holds(c, input, rand)),
            Condition::Any(list) => list.iter().any(|c| self.holds(c, input, rand)),
            Condition::Action(action, wanted) => (input.action == *action) == *wanted,
            Condition::Number { name, operator, absolute, value } => {
                let number = input.property(name);
                operator.holds(if *absolute { number.abs() } else { number }, *value)
            }
            Condition::Compare(None, ..) => false,
            Condition::Compare(Some(left), operator, right) => {
                let (left, right) = (self.get(*left), self.value(*right));
                match operator {
                    Operator::Equal => (0..left.len).all(|i| left.at(i) == right.at(i)),
                    Operator::NotEqual => (0..left.len).any(|i| left.at(i) != right.at(i)),
                    _ => operator.holds(left.at(0), right.at(0)),
                }
            }
            Condition::Finished(name, wanted) => {
                let clip = self.renderer.clips.iter().position(|c| c.name == *name);
                clip.is_some_and(|i| self.clips[i].finished) == *wanted
            }
            Condition::Chance { from, below, operator, value } => {
                operator.holds(rand.int(*from, (*below).max(from + 1)) as f32, *value)
            }
            Condition::Wears { slot, item, wanted } => (input.worn[*slot] == *item) == *wanted,
            Condition::Tag(tag, wanted) => self.tags.contains(tag) == *wanted,
            Condition::Is(question, wanted) => {
                let is = match question {
                    Question::FacesLeft => input.owner_left,
                    Question::Transformed => input.transformed,
                    Question::ItemTransformed => input.item_transformed,
                    Question::Zombified => input.zombie,
                    Question::InBed => input.in_bed,
                    Question::Dancing => input.dances(),
                    Question::DarkTile => input.dark_tile,
                    Question::JumpKey => input.jump_key,
                    Question::Sitting => input.sitting.is_some(),
                    Question::SittingOn(item) => input.sitting == Some(*item),
                    Question::Mod(bit) => input.mods & bit != 0,
                    Question::Flag(bit) => input.flags & bit != 0,
                    Question::State(state) => self.within(&[*state]),
                };
                is == *wanted
            }
        }
    }
    /// 5.63 `StateMachine::OnUpdate` 1404bdaf0. Returns whether any state changed.
    fn advance(&mut self, input: &Input, rand: &mut Rand) -> bool {
        const TEMPORARY: usize = 16;
        let mut changed = false;
        for (i, machine) in self.renderer.machines.iter().enumerate() {
            for _ in 0..TEMPORARY {
                let (state, left) = &mut self.states[i];
                let state = *state;
                if *left > 0. {
                    *left -= input.dt.clamp(0., 0.033);
                    if *left > 0. {
                        break;
                    }
                }
                let next = machine.moves.iter().find(|t| t.from.contains(&state) && self.holds(&t.when, input, rand));
                let Some(next) = next else { break };
                let to = &machine.states[next.to];
                self.states[i] = (next.to, to.exit_time);
                changed = true;
                if !to.temporary {
                    break;
                }
            }
        }
        changed
    }
    /// The variables the game fills when a file declares them (5.43 `UpdateVariables`
    /// 1408b7240, 5.63 14023e6f0).
    fn fill(&mut self, input: &Input, at: [f32; 2]) {
        if self.variables.is_empty() {
            return;
        }
        let side = input.side();
        let [x, y] = input.center;
        if let Some(punch) = input.punch {
            self.target = punch;
        } else {
            self.target = [input.feet[0] + 32. * side, input.feet[1]];
        }
        let target = self.target;
        let origin = self.find("target.origin.offset").map_or([0.; 2], |i| {
            let v = self.variables[i];
            [v.at(0) * side, v.at(1)]
        });
        let from = [x + origin[0], y + origin[1]];
        let angle = towards(from, target);
        let distance = (target[0] - from[0]).hypot(target[1] - from[1]);
        // Measured in the owner's mirrored space.
        let angle = if input.owner_left { unwind(180. - angle) } else { angle };
        let arm = |shoulder: f32, angle: f32| {
            let hand = turned([0., 8.], side * angle);
            [at[0] + shoulder * side + hand[0], at[1] - 14. + hand[1], 0.]
        };
        let [back, front] = input.arms;
        let filled: &[(&str, &[f32])] = &[
            ("DeltaTime", &[input.dt]),
            ("target.angle", &[angle]),
            ("target.direction", &[angle, 0., 0., 1.]),
            ("Punch.GetRotation", &[angle, 0., 0., 1.]),
            ("target.distance", &[distance]),
            ("Punch.GetDistance", &[distance]),
            ("target.pos", &target),
            ("TargetPos", &[target[0], target[1], 0.]),
            ("target.pos.3f", &[target[0], target[1], 0.]),
            ("Punch.GetPosition", &[target[0], target[1], 0.]),
            ("context.pos", &at),
            ("context.pos.3f", &[at[0], at[1], 0.]),
            ("Context.GetPosition", &[at[0], at[1], 0.]),
            ("playerPositionVariable", &[x, y, 0.]),
            ("Player.GetPosition", &[x, y, 0.]),
            ("Player.GetRespawnPos", &input.respawn),
            ("sittingOffset", &[input.feet[0] - x, input.feet[1] - y, 0.]),
            ("Player.GetSittingOffset", &[input.feet[0] - x, input.feet[1] - y, 0.]),
            ("localScale", &[1., 1., 1.]),
            ("facingVariable", &[side, 1., 1.]),
            ("facingVariable.2f", &[side, 1.]),
            ("Player.GetFacing", &[side]),
            ("punchFacing", &[if target[0] < x { -1. } else { 1. }, 1., 1.]),
            ("leftFootYPos", &[0., input.bob[1], 0.]),
            ("rightFootYPos", &[0., input.bob[0], 0.]),
            ("shoulder.back.pos", &[8., -14., 0.]),
            ("Player.BackArm.GetShoulderPosition", &[8., -14., 0.]),
            ("shoulder.front.pos", &[-8., -14., 0.]),
            ("Player.FrontArm.GetShoulderPosition", &[-8., -14., 0.]),
            ("arm.back.rotation", &[back, 0., 0., 1.]),
            ("Player.BackArm.GetRotation", &[back, 0., 0., 1.]),
            ("arm.front.rotation", &[front, 0., 0., 1.]),
            ("Player.FrontArm.GetRotation", &[front, 0., 0., 1.]),
            ("arm.back.position", &arm(8., back)),
            ("arm.front.position", &arm(-8., front)),
        ];
        for (name, values) in filled {
            self.put(name, values);
        }
    }
    /// One frame of the file's own time: states, animations, `Update` and the punch lists.
    pub fn step(&mut self, input: &Input, rand: &mut Rand) -> Output {
        let mut out = Output::default();
        for i in 0..2 {
            if !std::mem::take(&mut self.turned[i]) {
                self.arms[i] = None;
            }
        }
        self.fill(input, input.feet);
        let changed = self.advance(input, rand);
        self.choose(changed, input);
        for i in 0..self.clips.len() {
            if !self.renderer.clips[i].child {
                self.animate(i, input);
            }
        }
        let punching = input.punch.is_some() && !input.other_punch;
        let before = std::mem::replace(&mut self.punching, punching);
        let mut lists = vec!["FixedUpdate", "Update"];
        // `isFirstPunch` is set again when a punch stops.
        if punching && !before {
            lists.push("OnPunchBegin");
        }
        if punching && (!before || input.struck) {
            lists.push("OnPunchStart");
        }
        // `UpdatePunch` leaves an item with this option to the ordinary fist.
        if !self.always("IgnorePunchTypeCheck") {
            if punching {
                lists.push("OnPunchUpdate");
            } else if before {
                lists.push("OnPunchStop");
            }
        }
        for name in lists {
            self.play_list(name, Pen::new(input, input.center, 0., false), input, rand, &mut out);
        }
        out
    }
    /// Runs one list of rules. Returns where its pen ended, or `None` without such a list.
    pub fn play_list(
        &mut self,
        name: &str,
        mut pen: Pen,
        input: &Input,
        rand: &mut Rand,
        out: &mut Output,
    ) -> Option<Pen> {
        let set = self.renderer.set(name)?;
        self.fill(input, pen.at);
        self.run(&set.rules, &mut pen, input, rand, out);
        Some(pen)
    }
    /// Takes over what the particle systems wrote to the file's variables.
    pub fn take_shared(&mut self, shared: &Shared) {
        if self.renderer.shared.is_empty() {
            return;
        }
        let shared = shared.lock().unwrap_or_else(|e| e.into_inner());
        for (name, r) in &self.renderer.shared {
            if let Some(value) = shared.get(name) {
                self.change(*r, |i, _| value.at(i));
            }
        }
    }
    /// Shows the particle systems the file's variables.
    pub fn give_shared(&self, shared: &Shared) {
        if self.renderer.shared.is_empty() {
            return;
        }
        let mut shared = shared.lock().unwrap_or_else(|e| e.into_inner());
        for (name, r) in &self.renderer.shared {
            shared.insert(name.clone(), self.get(*r));
        }
    }
    /// Tells the file where the hand holds something (`handSpotVariable`).
    pub fn hold(&mut self, at: [f32; 2]) {
        self.put("handSpotVariable", &[at[0], at[1], 0.]);
    }
    /// Returns false when a rule ended the list.
    fn run(&mut self, rules: &'static [Gated], pen: &mut Pen, input: &Input, rand: &mut Rand, out: &mut Output) -> bool {
        for Gated { on, acts, rule } in rules {
            // Any of the states or actions will do for a particle system (5.43
            // `StateRenderAction::Execute` 1410bc7a0).
            if let Rule::Emit(system) | Rule::EmitOff(system) = rule {
                let holds = on.is_empty() && acts.is_empty() || self.within(on) || acts.contains(&input.action);
                let wish = match (rule, holds) {
                    (Rule::Emit(_), true) => Wish::Run,
                    (Rule::Emit(_), false) => Wish::Rest,
                    (_, true) => Wish::Off,
                    (_, false) => continue,
                };
                if !input.shadow() {
                    let (at, angle, left, target) = (pen.at, pen.angle, input.owner_left, pen.target);
                    out.emissions.push(Emission { system: *system, wish, at, angle, left, target, tint: pen.tint });
                }
                continue;
            }
            if !(on.is_empty() || self.within(on)) || !(acts.is_empty() || acts.contains(&input.action)) {
                continue;
            }
            match rule {
                Rule::Sprite(s) => {
                    if s.shadow || !input.shadow() {
                        let name = &self.renderer.sprites[s.sprite].name;
                        let gate = input.gates.iter().find(|(n, _)| n == name);
                        let gate = gate.map(|(_, both)| both[usize::from(input.shadow())]);
                        if gate.is_some_and(|g| !g.on) {
                            continue;
                        }
                        out.layers.extend(self.layer(s, pen, input).map(|mut layer| {
                            if let Some(g) = gate {
                                if let Some(tint) = g.tint.filter(|_| !input.shadow()) {
                                    let alpha = u16::from(layer.tint[3]) * u16::from(tint[3]) / 255;
                                    layer.tint = [tint[0], tint[1], tint[2], alpha as u8];
                                }
                                layer.scale = layer.scale.map(|v| v * g.scale);
                                if g.jitter > 0. {
                                    layer.at = layer.at.map(|v| v + rand.float(-g.jitter, g.jitter));
                                }
                            }
                            layer
                        }));
                    }
                }
                Rule::Matrix { kind, by, forced, add } => pen.change(*kind, self.value(*by), *forced, *add),
                Rule::Group(rules) => {
                    let mut inner = *pen;
                    self.run(rules, &mut inner, input, rand, out);
                }
                Rule::StopIf(when) => {
                    if self.holds(when, input, rand) {
                        return false;
                    }
                }
                Rule::Calculate(None, ..) => return false,
                Rule::Calculate(Some(left), sum, right) => {
                    let right = self.value(*right);
                    let old = self.get(*left);
                    let length = old.v[..old.len].iter().map(|v| v * v).sum::<f32>().sqrt();
                    self.change(*left, |i, v| match sum {
                        Sum::Set => right.at(i),
                        Sum::Multiply => v * right.at(i),
                        Sum::Add => v + right.at(i),
                        Sum::Subtract => v - right.at(i),
                        Sum::Divide if right.at(i) == 0. => v,
                        Sum::Divide => v / right.at(i),
                        Sum::Normalize if length == 0. => v,
                        Sum::Normalize => v / length,
                    });
                }
                Rule::Random(left, low, high) => {
                    let (low, high) = (self.value(*low), self.value(*high));
                    let drawn = [0, 1, 2, 3].map(|i| {
                        if i < self.get(*left).len { rand.float(low.at(i), high.at(i)) } else { 0. }
                    });
                    self.change(*left, |i, _| drawn[i]);
                }
                Rule::Flip(flip, period) => {
                    if period.is_none_or(|p| pulse(input.ms, p) >= 0.) {
                        pen.flip = *flip;
                    }
                }
                Rule::Tint(tint, forced) => {
                    if !input.shadow() && (*forced || pen.tint == [255; 4]) {
                        let v = self.value(*tint);
                        let alpha = if v.len == 4 { v.v[3] } else { 255. };
                        pen.tint = [v.v[0], v.v[1], v.v[2], alpha].map(|v| v.clamp(0., 255.) as u8);
                    }
                }
                Rule::SlotTint { slot, overlay } => {
                    if !input.shadow() && input.worn[*slot] != 0 {
                        pen.tint = input.seeds[*slot][usize::from(*overlay)];
                    }
                }
                Rule::Alpha(alpha) => {
                    pen.tint[3] = (self.value(*alpha).at(0).clamp(0., 1.) * 255.) as u8;
                }
                Rule::Pulse { period, scale, clamp } => {
                    let mut by = pulse(input.ms, *period) * scale * input.side();
                    if *clamp {
                        by = by.clamp(scale.min(0.), scale.max(0.));
                    }
                    let [x, y] = turned([0., by], pen.angle * input.side());
                    pen.at = [pen.at[0] + x, pen.at[1] + y];
                    pen.rebuild();
                }
                Rule::FootHeight => {
                    pen.at[1] += input.bob[0] * pen.scale[1];
                    pen.rebuild();
                }
                Rule::Aim(range) => {
                    for i in 0..2 {
                        pen.target[i] += rand.float(-range[i], range[i]);
                    }
                }
                Rule::Line { ends, world, color } => {
                    if input.shadow() {
                        continue;
                    }
                    let side = if pen.flip[0] { -1. } else { 1. };
                    let end = |i: usize| {
                        let v = self.get(ends[i]);
                        if world[i] || pen.world {
                            [v.at(0), v.at(1)]
                        } else {
                            [pen.at[0] + side * v.at(0) * pen.scale[0], pen.at[1] + v.at(1) * pen.scale[1]]
                        }
                    };
                    out.layers.push(Layer {
                        file: "",
                        size: [0.; 2],
                        cell: [0; 2],
                        at: end(0),
                        anchor: [0.; 2],
                        pivot: [0.; 2],
                        scale: [1.; 2],
                        angle: 0.,
                        left: false,
                        upside: false,
                        tint: *color,
                        additive: false,
                        line: Some(end(1)),
                        fixed: pen.world,
                    });
                }
                Rule::Pose(pose) => self.pose(pose, pen, input, &mut out.changes),
                Rule::Outline { colours, scales: [from, to], period } => {
                    let [saturation, brightness, contrast] = out.changes.colours;
                    out.copies.push(Copied::Outline {
                        scale: from + (to - from) * (input.ms % period) as f32 / *period as f32,
                        colour: match colours.len() {
                            0 => pen.tint,
                            n => colours[(input.ms / period) as usize % n],
                        },
                        tone: [saturation.unwrap_or(1.), brightness.unwrap_or(1.), contrast.unwrap_or(0.)],
                    });
                }
                Rule::Trail(colour, every) => out.copies.push(Copied::Trail { colour: *colour, every: *every }),
                Rule::Beside([x, y]) => {
                    let x = if pen.flip[0] { -x } else { *x };
                    out.copies.push(Copied::Beside { feet: [pen.at[0] + x, pen.at[1] + y], colour: pen.tint });
                }
                Rule::Legacy(kind) => out.legacy.push((*kind, pen.at)),
                Rule::Music(tune) => out.tunes.push(tune),
                Rule::Emit(_) | Rule::EmitOff(_) | Rule::Nothing => {}
            }
        }
        true
    }
    /// 5.43 `AvatarTransform` strategies, 1410a9ed0 to 1410aaa10.
    fn pose(&mut self, pose: &'static Pose, pen: &Pen, input: &Input, out: &mut Changes) {
        match pose {
            Pose::Arm(arm) => {
                if arm.additive && input.shadow() {
                    return;
                }
                let side = usize::from(arm.front != (arm.switch && input.owner_left));
                let old = self.arms[side].unwrap_or(input.arms[side]);
                let mut angle = if arm.to_target {
                    unwind(towards(input.shoulder, pen.target) - 90.) * input.side()
                } else if let Some((clock, whole, keys)) = &arm.curve {
                    const GAP: u64 = 250;
                    let (share, last) = &mut self.clocks[*clock];
                    let passed = input.ms.saturating_sub(*last);
                    *last = input.ms;
                    *share = if passed > GAP || *share >= 1. { 0. } else { *share + passed as f32 / whole.max(1.) };
                    curve(keys, share.min(1.)).at(0)
                } else if arm.additive {
                    unwind(old + arm.angle * input.dt)
                } else {
                    arm.angle
                };
                if arm.pulse[1] > 0. {
                    angle += pulse(input.ms, arm.pulse[0]) * arm.pulse[1];
                }
                angle += arm.offset;
                self.arms[side] = Some(angle);
                self.turned[side] = true;
                out.arms[side] = Some(angle);
            }
            Pose::Face(face, shakes) => out.face = Some((*face, *shakes)),
            Pose::Emotion(list, interval, clock) => {
                let (at, last) = &mut self.clocks[*clock];
                if *interval > 0. && input.ms.saturating_sub(*last) as f32 > *interval {
                    *last = input.ms;
                    *at = (*at + 1.) % list.len() as f32;
                }
                out.emotion = Some(list[*at as usize]);
            }
            Pose::Feet(feet) => out.feet = Some(feet.map(|f| self.value(f).at(0))),
            Pose::Scale(scale) => out.scale = Some(*scale),
            Pose::Colours(colours) => {
                for (out, value) in out.colours.iter_mut().zip(colours) {
                    *out = value.map(|v| self.value(v).at(0)).or(*out);
                }
            }
            Pose::Action(action) => out.action = Some(*action),
            Pose::Gesture(action) => out.gesture = Some(*action),
        }
    }
    /// 5.63 `SpriteRenderAction` 140aa8370.
    fn layer(&self, s: &SpriteRule, pen: &Pen, input: &Input) -> Option<Layer> {
        let sprite = &self.renderer.sprites[s.sprite];
        let own = self.sprites[s.sprite];
        if !own.visible || own.alpha <= 0. {
            return None;
        }
        let x = if pen.flip[0] { -s.offset[0] } else { s.offset[0] };
        let mut offset = [x * pen.scale[0], s.offset[1] * pen.scale[1]];
        if s.rotate_offset {
            offset = turned(offset, pen.angle);
        }
        let at = [pen.at[0] + offset[0], pen.at[1] + offset[1]];
        let mut scale = [0, 1].map(|i| pen.scale[i] * s.scale[i] * own.scale[i]);
        let mut angle = pen.angle;
        if s.stretch {
            angle = towards(at, pen.target) - if input.owner_left { 0. } else { 180. };
            let length = (pen.target[0] - at[0]).hypot(pen.target[1] - at[1]);
            scale[0] *= ((length - 4. * pen.scale[0]) / (32. * pen.scale[0])).max(0.);
        }
        match s.turn {
            Turn::Context => {}
            Turn::Fixed(by) => angle = by,
            Turn::ToTarget => {
                angle = towards(pen.at, pen.target) - if input.owner_left { 180. } else { 0. };
            }
        }
        let mut tint = match s.dye {
            _ if input.shadow() => pen.tint,
            Dye::Context => pen.tint,
            Dye::Skin => input.skin,
            Dye::Pants if input.worn[2] == 0 => input.skin,
            Dye::Pants | Dye::SkinOrPants => input.pants_skin,
            Dye::Fixed(tint) => tint,
        };
        tint[3] = (f32::from(tint[3]) * own.alpha.min(1.)) as u8;
        Some(Layer {
            file: &sprite.file,
            size: sprite.size,
            cell: own.cell,
            at: [at[0] + own.moved[0], at[1] + own.moved[1]],
            anchor: s.anchors[usize::from(!input.owner_left)],
            pivot: [s.pivot[0] * pen.scale[0], s.pivot[1] * pen.scale[1]],
            scale,
            angle: (angle + own.angle).rem_euclid(360.),
            left: pen.flip[0] != s.flip[0],
            upside: pen.flip[1] != s.flip[1],
            tint,
            additive: s.additive,
            line: None,
            fixed: pen.world,
        })
    }

    // The pets' side: `at` is the pet's bottom centre.

    /// Whether the file's own `motion` works now.
    pub fn moves(&self) -> bool {
        self.renderer.moves_on.is_empty() || self.within(&self.renderer.moves_on)
    }
    /// One frame: the file's time, `UpdatePet` for a pet the file moves itself (class 38), and
    /// `RenderPet` for what it leaves in the world. What `Update` and the punch lists leave there
    /// is not in the output, since the wardrobe plays them for every worn item.
    pub fn step_pet(&mut self, input: &Input, at: [f32; 2], angle: f32, own: bool, rand: &mut Rand) -> Output {
        self.step(input, rand);
        let mut out = Output::default();
        if own {
            self.play_list("UpdatePet", Pen::new(input, input.center, 0., false), input, rand, &mut out);
        }
        let (input, pen) = self.pet_pen(input, at, angle);
        self.play_list("RenderPet", pen, &input, rand, &mut out);
        out
    }
    /// 5.63 `ItemConfigRenderObject::RenderPet` 1402246a0.
    fn pet_pen(&self, input: &Input, at: [f32; 2], angle: f32) -> (Input, Pen) {
        let mut input = input.clone();
        if self.renderer.pet_faces {
            input.owner_left = input.pet_left;
        }
        let mut pen = Pen::new(&input, at, angle, false);
        pen.flip[0] = input.pet_left;
        (input, pen)
    }
    /// The sprites of `RenderPet`, back to front, and the copies of the owner.
    pub fn layers(&self, input: &Input, at: [f32; 2], angle: f32) -> (Vec<Layer>, Vec<Copied>) {
        let (input, pen) = self.pet_pen(input, at, angle);
        let mut out = Output::default();
        self.clone().play_list("RenderPet", pen, &input, &mut Rand::seeded(input.ms as u32), &mut out);
        (out.layers, out.copies)
    }
}

fn dyed(a: [u8; 4], b: [u8; 4]) -> [u8; 4] {
    std::array::from_fn(|i| (u16::from(a[i]) * u16::from(b[i]) / 255) as u8)
}
impl Layer {
    pub fn moved(mut self, by: [f32; 2]) -> Self {
        let shift = |p: [f32; 2]| [p[0] + by[0], p[1] + by[1]];
        self.at = shift(self.at);
        self.line = self.line.map(shift);
        self
    }
    /// Drawn smaller toward a point, as a whole avatar is.
    pub fn shrunk(self, point: [f32; 2], scale: f32) -> Self {
        self.resized(point, [scale; 2])
    }
    /// Another width and height about `point`.
    pub fn resized(mut self, point: [f32; 2], scale: [f32; 2]) -> Self {
        let shrink = |p: [f32; 2]| [0, 1].map(|i| point[i] + (p[i] - point[i]) * scale[i]);
        self.at = shrink(self.at);
        self.line = self.line.map(shrink);
        self.scale = [0, 1].map(|i| self.scale[i] * scale[i]);
        self.pivot = [0, 1].map(|i| self.pivot[i] * scale[i]);
        self
    }
    /// Source, destination, angle, mirror and pivot of the sprite on the canvas.
    fn placed(&self, camera: &Camera) -> (Rect, Rect, f32, bool, [f32; 2]) {
        let [w, h] = self.size;
        let src = Rect { x: self.cell[0] as f32 * w, y: self.cell[1] as f32 * h, w, h };
        let at = camera.project(self.at);
        let pivot = [at[0] + self.pivot[0] * camera.zoom, at[1] + self.pivot[1] * camera.zoom];
        let [w, h] = [w * self.scale[0].abs() * camera.zoom, h * self.scale[1].abs() * camera.zoom];
        let mut dst = Rect { x: at[0] - w * self.anchor[0], y: at[1] - h * self.anchor[1], w, h };
        let left = self.left != (self.scale[0] < 0.);
        if self.upside == (self.scale[1] < 0.) {
            return (src, dst, self.angle, left, pivot);
        }
        // Upside down is mirrored and half a turn about the pivot, from the opposite place.
        dst.x = 2. * pivot[0] - dst.x - w;
        dst.y = 2. * pivot[1] - dst.y - h;
        (src, dst, (self.angle + 180.).rem_euclid(360.), !left, pivot)
    }
    pub fn draw(&self, c: &mut Canvas, textures: &HashMap<String, TextureData>, camera: &Camera, tint: [u8; 4]) {
        let tint = dyed(self.tint, tint);
        if let Some(end) = self.line {
            let (a, b) = (camera.project(self.at), camera.project(end));
            let length = (b[0] - a[0]).abs().max((b[1] - a[1]).abs());
            if !length.is_finite() || length > 4096. {
                return;
            }
            let steps = (length / 2.).ceil().max(1.) as u32;
            for i in 0..=steps {
                let share = i as f32 / steps as f32;
                let [x, y] = [0, 1].map(|i| a[i] + (b[i] - a[i]) * share);
                c.rect(Rect { x: x - 1., y: y - 1., w: 2., h: 2. }, tint);
            }
            return;
        }
        let Some(texture) = textures.get(self.file) else { return };
        let (src, dst, angle, left, pivot) = self.placed(camera);
        if src.x < 0. || src.y < 0. || src.x + src.w > texture.width as f32 || src.y + src.h > texture.height as f32 {
            return;
        }
        let before = std::mem::replace(&mut c.additive, self.additive);
        c.blit_rotated(texture, src, dst, tint, left, angle, pivot);
        c.additive = before;
    }
}

#[cfg(test)]
#[path = "item_renderer_tests.rs"]
mod tests;
