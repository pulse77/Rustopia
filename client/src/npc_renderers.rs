//! NPCs that are described by the installed `GameData/NPCRenderers` files: their sprites, the
//! animation of each state, the health bar and the box others bump into.
//!
//! 5.63 sets their state in `140a010c0`. The numbering of the states (`141016a40`) and the health
//! bar (`1410b2ae0`) were read in 5.43 only, unverified in 5.63. The files' particle systems,
//! `ItemIdRender` and the line between a crystal and its shield are not drawn.
use crate::item_renderer::{Layer, Node, flag, number, numbers, parse};
use std::{collections::BTreeMap, ffi::OsString, io::Read as _, path::Path, sync::OnceLock};

const WHITE: [u8; 4] = [255; 4];
const HEALTH: &str = "interface/large/gui_event_npchealth_bar.rttex";

#[derive(Debug)]
struct Sprite {
    name: String,
    file: String,
    size: [f32; 2],
    cell: [i32; 2],
}
#[derive(Debug)]
enum Track {
    Cells(usize, Vec<[i32; 2]>),
    Alpha(usize, Vec<[f32; 2]>),
    /// The variable `position`: time, x and y.
    Move(Vec<[f32; 3]>),
    /// The variable `rotation`: time and degrees.
    Turn(Vec<[f32; 2]>),
}
#[derive(Debug)]
struct Clip {
    track: Track,
    milliseconds: f32,
    looped: bool,
    /// The states it plays in; none for one that always plays.
    on: Vec<u8>,
}
#[derive(Debug)]
enum Rule {
    Translate([f32; 2]),
    /// By the variable `position`.
    Move,
    /// By the variable `rotation`.
    Turn,
    Sprite { sprite: usize, offset: [f32; 2], scale: [f32; 2], tint: [u8; 4], on: Vec<u8> },
    Health(Vec<u8>),
}
/// One file.
#[derive(Debug, Default)]
pub struct Look {
    sprites: Vec<Sprite>,
    clips: Vec<Clip>,
    /// Drawn behind the avatars, and in front of them.
    rules: [Vec<Rule>; 2],
    /// The state it begins in.
    pub start: u8,
    /// `CollisionBox`.
    pub size: Option<[f32; 2]>,
    /// `WORLD_TILES`: it blocks the way.
    pub solid: bool,
    /// `CollisionType` and `CollisionFlag`: what it is, and what it meets.
    pub kind: u8,
    pub meets: u8,
    pub must_kill: bool,
    /// The name a boss has over the timer.
    pub boss: Option<String>,
    /// The block whose pieces fly when it dies.
    pub pieces: Option<u16>,
    /// It hangs on another NPC.
    pub attached: bool,
}
/// What the clips made of a look: cell and alpha of each sprite, and the two variables.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Show {
    pub sprites: Vec<([i32; 2], f32)>,
    pub moved: [f32; 2],
    pub angle: f32,
}

/// The text of a `<Set name="...">` in `node`, without its quotes.
pub(crate) fn setting(node: &Node, name: &str) -> Option<String> {
    let set = node.children.iter().find(|s| s.tag == "Set" && s.get("name") == Some(name))?;
    Some(set.text.trim().trim_matches('"').to_owned())
}
fn curve<const N: usize>(keys: &[[f32; N]], time: f32) -> [f32; N] {
    let next = keys.iter().position(|k| k[0] >= time).unwrap_or(keys.len() - 1);
    let (a, b) = (keys[next.saturating_sub(1)], keys[next]);
    let share = if b[0] > a[0] { ((time - a[0]) / (b[0] - a[0])).clamp(0., 1.) } else { 1. };
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * share)
}
fn keys<const N: usize>(clip: &Node) -> Vec<[f32; N]> {
    let read = |key: &Node| {
        let values: Vec<f32> = key.text.split(',').map(number).collect();
        values.first_chunk::<N>().copied()
    };
    clip.child("Curve").iter().flat_map(|c| &c.children).filter_map(read).collect()
}

impl Look {
    /// The type a file is for, and its look.
    pub fn read(xml: &str) -> Result<(String, Self), String> {
        let root = parse(xml)?;
        let name = root.get("NPCType").ok_or("an NPC without a type")?.to_owned();
        let data = root.child("Data").ok_or("an NPC without data")?;
        let mut look = Self::default();
        // The states of all machines share one row of numbers.
        let mut states = Vec::new();
        for machine in data.found("StateMachine") {
            let Some(list) = machine.child("States") else { continue };
            if states.is_empty() {
                let first = list.get("start").unwrap_or_default();
                let at = list.children.iter().position(|s| s.get("name") == Some(first));
                look.start = at.and_then(|at| u8::try_from(at).ok()).unwrap_or(0);
            }
            let machine = machine.get("name").unwrap_or_default();
            states.extend(list.children.iter().map(|s| format!("{machine}.{}", s.get("name").unwrap_or_default())));
        }
        let on = |node: &Node, name: &str| -> Vec<u8> {
            // A state that does not exist never matches.
            let find = |n: &str| states.iter().position(|s| s == n).and_then(|at| u8::try_from(at).ok());
            let names = node.get(name).unwrap_or_default().split('|').map(str::trim).filter(|n| !n.is_empty());
            names.map(|n| find(n).unwrap_or(u8::MAX)).collect()
        };
        for s in data.found("Sprite") {
            let (Some(name), Some(file)) = (s.get("name"), s.get("fileName")) else { continue };
            let size = s.get("textureSize").unwrap_or("32");
            let size = numbers::<2>(size).unwrap_or([number(size); 2]);
            let cell = s.get("frame").and_then(|f| numbers::<2>(f).ok()).unwrap_or_default().map(|v| v as i32);
            if size.iter().all(|v| (1. ..=1024.).contains(v)) && crate::media::validate_relative(file).is_ok() {
                look.sprites.push(Sprite { name: name.to_owned(), file: file.to_owned(), size, cell });
            }
        }
        let sprites = &look.sprites;
        let find = |name: Option<&str>| sprites.iter().position(|s| Some(s.name.as_str()) == name);
        let mut clips = Vec::new();
        for clip in data.child("Animations").iter().flat_map(|a| &a.children) {
            let changes = clip.child("Curve").and_then(|c| c.get("name"));
            let track = match (clip.tag.as_str(), changes, find(clip.get("sprite"))) {
                ("SpriteAnimation", _, Some(sprite)) => {
                    let cells = clip.children.iter().filter_map(|f| numbers::<2>(&f.text).ok());
                    Track::Cells(sprite, cells.map(|c| c.map(|v| v as i32)).collect())
                }
                ("SpriteCurveAnimation", Some("alpha"), Some(sprite)) => Track::Alpha(sprite, keys(clip)),
                ("CurveAnimationVec3", Some("position"), _) => Track::Move(keys(clip)),
                ("CurveAnimationVec4", Some("rotation"), _) => Track::Turn(keys(clip)),
                _ => continue,
            };
            let empty = match &track {
                Track::Cells(_, cells) => cells.is_empty(),
                Track::Alpha(_, keys) | Track::Turn(keys) => keys.is_empty(),
                Track::Move(keys) => keys.is_empty(),
            };
            let on = on(clip, "playOnState");
            if empty || on.is_empty() && !clip.get("autoPlay").is_some_and(flag) {
                continue;
            }
            let milliseconds = clip.get("animTime").map_or(0., number);
            clips.push(Clip { track, milliseconds, looped: clip.get("isLoop").is_some_and(flag), on });
        }
        let mut lists = [Vec::new(), Vec::new()];
        let rules = root.child("RenderRules");
        for (list, tag) in lists.iter_mut().zip(["Render", "RenderInFront"]) {
            for rule in rules.and_then(|r| r.child(tag)).iter().flat_map(|r| &r.children) {
                let pair = |name: &str, other| rule.get(name).and_then(|t| numbers::<2>(t).ok()).unwrap_or(other);
                list.push(match rule.tag.as_str() {
                    "Translate" if rule.text.trim() == "position" => Rule::Move,
                    "Rotate" if rule.text.trim() == "rotation" => Rule::Turn,
                    "Translate" => Rule::Translate(numbers::<3>(&rule.text).map(|[x, y, _]| [x, y])?),
                    // The line of a crystal ends at a computed place.
                    "SpriteRender" if rule.get("stretchToTarget").is_some_and(flag) => continue,
                    "SpriteRender" => {
                        let Some(sprite) = find(rule.get("name")) else { continue };
                        let tint = rule.get("tintOverride").and_then(|t| numbers::<4>(t).ok());
                        Rule::Sprite {
                            sprite,
                            offset: pair("offset", [0.; 2]),
                            scale: pair("scale", [1.; 2]),
                            tint: tint.map_or(WHITE, |t| t.map(|v| v as u8)),
                            on: on(rule, "onState"),
                        }
                    }
                    "NPCHealthBarRender" => Rule::Health(on(rule, "onState")),
                    _ => continue,
                });
            }
        }
        (look.clips, look.rules) = (clips, lists);
        let parts = data.child("Components");
        let part = |tag: &str| parts.and_then(|p| p.child(tag));
        if let Some(shape) = part("CollisionBox") {
            let size = setting(shape, "size").and_then(|t| numbers::<2>(&t).ok());
            look.size = size.filter(|s| s.iter().all(|v| (1. ..=1024.).contains(v)));
            look.solid = setting(shape, "CollisionType").as_deref() == Some("WORLD_TILES");
            let flags = |name| setting(shape, name).map_or(0, |t| crate::dungeon_shots::flags(t.split('|')));
            (look.kind, look.meets) = (flags("CollisionType"), flags("CollisionFlag"));
        }
        look.must_kill = part("MustKillNPC").is_some();
        look.boss = part("IsBossNPC").map(|b| setting(b, "displayName").unwrap_or_else(|| "Boss".into()));
        look.attached = part("AttachmentCmp").is_some();
        let block = part("Enemy").and_then(|e| setting(e, "destroyTileId"));
        look.pieces = block.map(|t| number(&t) as u16).filter(|&id| id != 0);
        Ok((name, look))
    }
    fn first(&self) -> Show {
        let mut show = Show { sprites: self.sprites.iter().map(|s| (s.cell, 1.)).collect(), ..Show::default() };
        self.animate(self.start, 0., &mut show);
        show
    }
    /// The clips of a state after `age` milliseconds in it. What no clip touches stays.
    fn animate(&self, state: u8, age: f32, show: &mut Show) {
        for clip in self.clips.iter().filter(|c| c.on.is_empty() || c.on.contains(&state)) {
            let share = match clip.milliseconds {
                whole if whole <= 0. => 0.,
                whole if clip.looped => (age / whole).fract(),
                whole => (age / whole).min(1.),
            };
            match &clip.track {
                Track::Cells(sprite, cells) => {
                    let at = (share * cells.len() as f32) as usize;
                    show.sprites[*sprite].0 = cells[at.min(cells.len() - 1)];
                }
                Track::Alpha(sprite, keys) => show.sprites[*sprite].1 = curve(keys, share)[1].clamp(0., 1.),
                Track::Move(keys) => {
                    let [_, x, y] = curve(keys, share);
                    show.moved = [x, y];
                }
                Track::Turn(keys) => show.angle = curve(keys, share)[1],
            }
        }
    }
}

/// Rewrite limits on a folder. The parser itself stops at 64 nested elements.
const MAX_FILES: usize = 1024;
const MAX_BYTES: u64 = 1 << 20;

/// An XML file of the game. One that is too large is cut off, so that reading it fails.
pub(crate) struct Source {
    stem: String,
    pub(crate) text: String,
}
impl Source {
    /// What the root calls itself in `attribute`, also in a file that cannot be read as a whole:
    /// numbers count every installed file, so a rejected one must keep its place.
    pub(crate) fn name(&self, attribute: &str) -> String {
        if let Some(name) = parse(&self.text).ok().and_then(|root| root.get(attribute).map(str::to_owned)) {
            return name;
        }
        let found = self.text.split_once(&format!("{attribute}=")).and_then(|(_, rest)| {
            let quote = rest.chars().next().filter(|c| matches!(c, '"' | '\''))?;
            Some(rest[1..].split_once(quote)?.0)
        });
        found.filter(|name| !name.is_empty() && name.len() <= 64).unwrap_or(&self.stem).to_owned()
    }
}
/// The XML files of a folder below the game, an updated copy in place of the shipped one.
/// Folders inside it are not entered.
pub(crate) fn folder(name: &str) -> Vec<Source> {
    let mut files = BTreeMap::new();
    for folder in crate::storage::game_folders(name) {
        read_folder(&folder, &mut files);
    }
    files.into_values().collect()
}
fn read_folder(folder: &Path, files: &mut BTreeMap<OsString, Source>) {
    for entry in std::fs::read_dir(folder).into_iter().flatten().flatten() {
        let (path, name) = (entry.path(), entry.file_name());
        if path.extension().is_none_or(|e| e != "xml") || !path.is_file() || files.contains_key(&name) {
            continue;
        }
        if files.len() >= MAX_FILES {
            return;
        }
        let mut bytes = Vec::new();
        // What was read before an error stays, and the parser rejects it.
        if let Ok(file) = std::fs::File::open(&path) {
            let _ = file.take(MAX_BYTES).read_to_end(&mut bytes);
        }
        let stem = path.file_stem().unwrap_or_default().to_string_lossy().into_owned();
        files.insert(name, Source { stem, text: String::from_utf8_lossy(&bytes).into_owned() });
    }
}
/// A file that cannot be read has an empty look, which draws nothing.
fn read_all(files: &[Source]) -> BTreeMap<String, Look> {
    files.iter().map(|f| Look::read(&f.text).unwrap_or_else(|_| (f.name("NPCType"), Look::default()))).collect()
}
/// All installed looks by type, read once; empty without an installed game.
pub fn looks() -> &'static BTreeMap<String, Look> {
    static FILES: OnceLock<BTreeMap<String, Look>> = OnceLock::new();
    FILES.get_or_init(|| read_all(&folder("GameData/NPCRenderers")))
}
pub fn look(name: &str) -> Option<&'static Look> {
    looks().get(name)
}
/// The sheets of all looks and of the health bar.
pub fn sheets() -> impl Iterator<Item = &'static str> {
    let files = looks().values().flat_map(|l| &l.sprites).map(|s| s.file.as_str());
    files.collect::<std::collections::BTreeSet<_>>().into_iter().chain([HEALTH])
}

/// An NPC in the world.
#[derive(Clone, Debug)]
pub struct Npc {
    pub look: &'static Look,
    /// Net id of what it hangs on; 255 for nothing.
    pub parent: u8,
    /// Its middle.
    pub at: [f32; 2],
    pub left: bool,
    /// 0 to 1.
    pub health: f32,
    pub state: u8,
    /// Milliseconds in this state.
    age: f32,
    pub show: Show,
}
impl Npc {
    pub fn new(look: &'static Look, at: [f32; 2], left: bool) -> Self {
        Self { look, parent: u8::MAX, at, left, health: 1., state: look.start, age: 0., show: look.first() }
    }
    pub fn set_state(&mut self, state: u8) {
        if self.state != state {
            (self.state, self.age) = (state, 0.);
        }
    }
    pub fn advance(&mut self, ms: f32) {
        self.age += ms;
        self.look.animate(self.state, self.age, &mut self.show);
    }
    /// The box others bump into, when it blocks: corner and size.
    pub fn wall(&self) -> Option<[f32; 4]> {
        let [w, h] = self.look.size.filter(|_| self.look.solid)?;
        Some([self.at[0] - w * 0.5, self.at[1] - h * 0.5, w, h])
    }
    /// The box shots can hit.
    pub fn target(&self) -> Option<crate::dungeon_shots::Target> {
        let Look { kind, meets, .. } = *self.look;
        Some(crate::dungeon_shots::Target { at: self.at, size: self.look.size?, kind, meets })
    }
    /// Its sprites, behind or in front of the avatars.
    pub fn layers(&self, front: bool) -> Vec<Layer> {
        let look = self.look;
        let side = if self.left { -1. } else { 1. };
        let (mut at, mut angle) = (self.at, 0.);
        let mut out = Vec::new();
        let shown = |on: &[u8]| on.is_empty() || on.contains(&self.state);
        for rule in &look.rules[usize::from(front)] {
            match rule {
                Rule::Translate(by) => at = [at[0] + by[0] * side, at[1] + by[1]],
                Rule::Move => at = [at[0] + self.show.moved[0] * side, at[1] + self.show.moved[1]],
                Rule::Turn => angle = self.show.angle * side,
                Rule::Sprite { sprite, offset, scale, tint, on } if shown(on) => {
                    let (cell, alpha) = self.show.sprites[*sprite];
                    if alpha <= 0. {
                        continue;
                    }
                    let [r, g, b, a] = *tint;
                    let s = &look.sprites[*sprite];
                    out.push(Layer {
                        at: [at[0] + offset[0] * side, at[1] + offset[1]],
                        cell,
                        scale: *scale,
                        angle,
                        left: self.left,
                        tint: [r, g, b, (f32::from(a) * alpha) as u8],
                        ..layer(&s.file, s.size)
                    });
                }
                Rule::Health(on) if shown(on) => out.extend(self.health_bar(at)),
                _ => {}
            }
        }
        out
    }
    /// `NPCHealthBarRender`: black, then red over the health that is left.
    fn health_bar(&self, at: [f32; 2]) -> Vec<Layer> {
        let Some([w, h]) = self.look.size else { return Vec::new() };
        let bar = |share: f32, tint| Layer {
            at: [at[0] - w * 0.5, at[1] - h * 0.5],
            anchor: [0.; 2],
            scale: [w / 32. * 1.88 * share, 0.3],
            tint,
            ..layer(HEALTH, [17., 9.])
        };
        vec![bar(1., [0, 0, 0, 255]), bar(self.health.max(0.01), [255, 0, 0, 255])]
    }
}
fn layer(file: &'static str, size: [f32; 2]) -> Layer {
    Layer {
        file,
        size,
        cell: [0; 2],
        at: [0.; 2],
        anchor: [0.5; 2],
        pivot: [0.; 2],
        scale: [1.; 2],
        angle: 0.,
        left: false,
        upside: false,
        tint: WHITE,
        additive: false,
        darkens: false,
        line: None,
        fixed: true,
    }
}

#[cfg(test)]
#[path = "npc_renderers_tests.rs"]
pub(crate) mod tests;
