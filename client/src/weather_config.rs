//! The weathers 5.63 describes in `GameData/WeatherRenderers/*.xml`. Each is an `ItemRenderer`
//! whose rules run on the whole screen (`Background_ConfigRenderObject`); which number a file has
//! comes from its root name and `GameData/Configs/WeatherTypes.yaml`. The files are read from the
//! installed game, never copied.
use super::{
    View,
    layers::{Sizes, blit},
};
use crate::{
    assets::TextureData,
    emotes::Rand,
    item_particles::{Context, Systems},
    item_renderer::{Key, Node, curve, flag, keys, number, numbers, parse, pulse},
    npc_renderers::setting,
    particle_v2::{self, Emit},
    render::{Canvas, Rect},
};
use std::{
    collections::HashMap,
    sync::{Arc, OnceLock},
};

#[derive(Debug)]
struct Sprite {
    file: &'static str,
    /// Size of one cell of a sheet, and which one.
    cell: Option<[f32; 2]>,
    frame: [i32; 2],
}
#[derive(Clone, Copy, Debug, PartialEq)]
enum Property {
    Alpha,
    X,
    Y,
    Rotation,
}
#[derive(Debug)]
enum Track {
    Frames(Vec<[i32; 2]>),
    Curves(Vec<(Property, Vec<Key>)>),
    /// offset, scale, period in milliseconds
    Pulse([f32; 3]),
}
#[derive(Debug)]
struct Clip {
    sprite: usize,
    track: Track,
    milliseconds: f32,
    repeats: bool,
}
#[derive(Clone, Copy, Debug, PartialEq)]
enum Attached {
    Left,
    Middle,
    Right,
}
#[derive(Debug)]
struct Picture {
    sprite: usize,
    offset: [f32; 2],
    scale: [f32; 2],
    anchor: [f32; 2],
    flip: [bool; 2],
    /// A place on the screen in pixels of the picture that set the scale.
    pivot: [f32; 2],
    angle: f32,
    tint: Option<[u8; 4]>,
    additive: bool,
}
#[derive(Debug)]
enum Rule {
    /// `ScaleScreenHeight`: sprite and padding.
    Height(usize, f32),
    /// `ScaleScreenSize`, and whether both sides get the larger scale.
    Size(usize, f32, bool),
    /// `PositionParallax`
    Place { scale: f32, wrap: bool, attached: Attached },
    Flip([bool; 2]),
    Tint([u8; 4]),
    Draw(Picture),
    /// Runs a particle system, and draws its particles.
    Run(usize),
    Show(usize),
}
#[derive(Debug)]
pub(super) struct Config {
    sprites: Vec<Sprite>,
    clips: Vec<Clip>,
    systems: Arc<Systems>,
    /// Behind and in front of the world.
    rules: [Vec<Rule>; 2],
}

fn anchor(name: &str) -> [f32; 2] {
    match name {
        "UPPER_LEFT" => [0., 0.],
        "UPPER_CENTER" => [0.5, 0.],
        "UPPER_RIGHT" => [1., 0.],
        "LEFT_CENTER" => [0., 0.5],
        "RIGHT_CENTER" => [1., 0.5],
        "DOWN_LEFT" => [0., 1.],
        "DOWN_CENTER" => [0.5, 1.],
        "DOWN_RIGHT" => [1., 1.],
        _ => [0.5, 0.5],
    }
}
fn colour(text: &str) -> Option<[u8; 4]> {
    let parts: Vec<_> = text.split(',').map(|v| number(v).clamp(0., 255.) as u8).collect();
    match parts[..] {
        [r, g, b] => Some([r, g, b, 255]),
        [r, g, b, a] => Some([r, g, b, a]),
        _ => None,
    }
}
fn pair(node: &Node, name: &str, otherwise: [f32; 2]) -> Result<[f32; 2], String> {
    node.get(name).map_or(Ok(otherwise), numbers)
}
fn cell(text: &str) -> Result<[i32; 2], String> {
    Ok(numbers::<2>(text)?.map(|v| v as i32))
}
/// Only exactly 1 turns a side; 5.63 has a file that says 1.1.
fn sides(text: &str) -> Result<[bool; 2], String> {
    Ok(numbers::<2>(text)?.map(|v| v == 1.))
}

impl Config {
    fn read(root: &Node) -> Result<Self, String> {
        let data = root.child("Data").ok_or("no Data")?;
        let mut names = Vec::new();
        let mut sprites = Vec::new();
        for n in data.found("Sprite") {
            let cell_size = match n.get("textureSize").map(|t| t.split(',').map(number).collect::<Vec<_>>()) {
                Some(v) if v.len() == 1 => Some([v[0]; 2]),
                Some(v) if v.len() == 2 => Some([v[0], v[1]]),
                _ => None,
            };
            names.push(n.need("name")?.trim().to_owned());
            sprites.push(Sprite {
                // Read once for the whole run of the game.
                file: Box::leak(n.need("fileName")?.trim().to_owned().into_boxed_str()),
                cell: cell_size.filter(|v| v.iter().all(|v| *v > 0.)),
                frame: n.get("frame").map_or(Ok([0; 2]), cell)?,
            });
        }
        let sprite = |name: &str| {
            names.iter().position(|n| n == name.trim()).ok_or_else(|| format!("no sprite {name}"))
        };
        let mut clips = Vec::new();
        for n in data.child("Animations").iter().flat_map(|a| &a.children) {
            let track = match n.tag.as_str() {
                "SpriteAnimation" => {
                    let frames = n.found("Frame").iter().map(|f| cell(&f.text)).collect::<Result<Vec<_>, _>>()?;
                    if frames.is_empty() {
                        return Err("an animation without frames".into());
                    }
                    Track::Frames(frames)
                }
                "SpriteCurveAnimation" => Track::Curves(
                    n.found("Curve")
                        .into_iter()
                        .map(|c| Ok((property(c.need("name")?)?, keys(c)?)))
                        .collect::<Result<_, String>>()?,
                ),
                "SpriteSinPulseAnimation" => {
                    let p = n.child("Parameter").ok_or("a pulse of nothing")?;
                    if property(p.need("name")?)? != Property::Alpha {
                        return Err("a pulse of something else than alpha".into());
                    }
                    Track::Pulse(["offset", "scale", "period"].map(|v| setting(p, v).map_or(0., |t| number(&t))))
                }
                other => return Err(format!("unknown animation {other}")),
            };
            if n.get("autoPlay").is_some_and(flag) {
                clips.push(Clip {
                    sprite: sprite(n.need("sprite")?)?,
                    track,
                    milliseconds: n.get("animTime").map_or(0., number),
                    repeats: n.get("isLoop").is_some_and(flag),
                });
            }
        }
        let systems = Arc::new(Systems::of(data)?);
        let variables: HashMap<_, _> = data
            .found("VariableMap")
            .iter()
            .flat_map(|m| m.found("Set"))
            .filter_map(|s| Some((s.get("name")?.trim().to_owned(), colour(&s.text)?)))
            .collect();
        let system = |n: &Node| {
            let name = n.need("name")?;
            systems.find(name).ok_or_else(|| format!("no particle system {name}"))
        };
        let rule = |n: &Node| -> Result<Rule, String> {
            let set = |name: &str| setting(n, name);
            let value = |name: &str, otherwise: f32| set(name).map_or(otherwise, |t| number(&t));
            Ok(match n.tag.as_str() {
                "SpriteRender" => Rule::Draw(Picture {
                    sprite: sprite(n.need("name")?)?,
                    offset: pair(n, "offset", [0.; 2])?,
                    scale: pair(n, "scale", [1.; 2])?,
                    anchor: anchor(n.get("alignment").unwrap_or_default().trim()),
                    flip: n.get("flip").map_or(Ok([false; 2]), sides)?,
                    pivot: pair(n, "rotationPoint", [0.; 2])?,
                    angle: if n.get("useFixedRotation").is_some_and(flag) {
                        n.get("fixedRotation").map_or(0., number)
                    } else {
                        0.
                    },
                    tint: n.get("tintOverride").and_then(colour),
                    additive: n.get("blend").is_some_and(|b| b.trim() == "ADDITIVE"),
                }),
                "ParticleSystemUpdate" => Rule::Run(system(n)?),
                "ParticleSystemRender" => Rule::Show(system(n)?),
                "ContextUpdate" => match n.need("type")? {
                    "ScaleScreenHeight" => {
                        Rule::Height(sprite(&set("sprite").unwrap_or_default())?, value("padding", 0.))
                    }
                    "ScaleScreenSize" => Rule::Size(
                        sprite(&set("sprite").unwrap_or_default())?,
                        value("padding", 0.),
                        set("uniformScaling").is_some_and(|t| flag(&t)),
                    ),
                    "PositionParallax" => Rule::Place {
                        scale: value("scale", 1.),
                        wrap: set("wrapHorizontal").is_none_or(|t| flag(&t)),
                        attached: match set("worldAttachmentType").as_deref() {
                            Some("Left") => Attached::Left,
                            Some("Right") => Attached::Right,
                            _ => Attached::Middle,
                        },
                    },
                    "SetFlip" if set("flipPeriod").or(set("period")).is_none() => {
                        Rule::Flip(sides(&set("flip").ok_or("SetFlip without flip")?)?)
                    }
                    "SetTint" => {
                        let text = set("tint").unwrap_or_default();
                        let known = variables.get(text.as_str()).copied().or_else(|| colour(&text));
                        Rule::Tint(known.ok_or_else(|| format!("no tint {text}"))?)
                    }
                    other => return Err(format!("unknown context update {other}")),
                },
                other => return Err(format!("unknown rule {other}")),
            })
        };
        let rules = root.child("RenderRules").ok_or("no RenderRules")?;
        let list = |name: &str| -> Result<Vec<Rule>, String> {
            let own = rules.child(name).map_or(&[][..], |n| &n.children).iter().map(rule);
            // `updateStage` puts a system at the end of that list.
            let staged = systems.list.iter().enumerate().filter(|(_, s)| s.update_stage.as_deref() == Some(name));
            own.chain(staged.map(|(i, _)| Ok(Rule::Run(i)))).collect()
        };
        let rules = [list("RenderBackground")?, list("RenderForeground")?];
        Ok(Self { sprites, clips, rules, systems: systems.clone() })
    }
    /// Whether all of its art is loaded.
    pub fn ready(&self, sizes: Sizes) -> bool {
        self.files().all(|f| sizes(f).is_some())
    }
    fn files(&self) -> impl Iterator<Item = &'static str> {
        self.sprites.iter().map(|s| s.file)
    }
}
fn property(name: &str) -> Result<Property, String> {
    Ok(match name.trim() {
        "alpha" => Property::Alpha,
        "pos.x" => Property::X,
        "pos.y" => Property::Y,
        "rotation" => Property::Rotation,
        other => return Err(format!("unknown property {other}")),
    })
}

/// `  83: SOUTH_POLE_WINTERFEST` and so on.
fn numbered(yaml: &str) -> HashMap<String, u16> {
    let line = |l: &str| {
        let (id, name) = l.split_once(':')?;
        Some((name.trim().to_owned(), id.trim().parse().ok()?))
    };
    yaml.lines().filter_map(line).collect()
}
fn installed() -> &'static HashMap<u16, Config> {
    static FILES: OnceLock<HashMap<u16, Config>> = OnceLock::new();
    FILES.get_or_init(|| {
        let mut out = HashMap::new();
        let read = |path| std::fs::read_to_string(path).ok();
        let Some(ids) = crate::storage::game_files("GameData/Configs/WeatherTypes.yaml").find_map(read) else {
            return out;
        };
        let ids = numbered(&ids);
        for folder in crate::storage::game_folders("GameData/WeatherRenderers") {
            let files = std::fs::read_dir(folder).into_iter().flatten().flatten().map(|f| f.path());
            for path in files.filter(|p| p.extension().is_some_and(|e| e == "xml")) {
                let Some(root) = read(path.clone()).and_then(|xml| parse(&xml).ok()) else { continue };
                let Some(&id) = root.get("name").and_then(|n| ids.get(n.trim())) else { continue };
                // The newest copy comes first.
                if !out.contains_key(&id) {
                    match Config::read(&root) {
                        Ok(config) => {
                            out.insert(id, config);
                        }
                        Err(e) => eprintln!("weather {id}: {e}"),
                    }
                }
            }
        }
        out
    })
}
pub(super) fn find(id: u16) -> Option<&'static Config> {
    installed().get(&id)
}
pub(super) fn textures(id: u16) -> Vec<&'static str> {
    find(id).map_or(Vec::new(), |c| c.files().collect())
}

/// `RenderContext`, as far as weathers use it.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Pen {
    scale: [f32; 2],
    tile: [f32; 2],
    at: [f32; 2],
    wrap: bool,
    flip: [bool; 2],
    tint: [u8; 4],
}
#[derive(Clone, Copy, Debug, PartialEq)]
struct Shown {
    frame: [i32; 2],
    alpha: f32,
    moved: [f32; 2],
    angle: f32,
}
/// A running weather of the files.
pub(super) struct Scene {
    config: &'static Config,
    sprites: Vec<Shown>,
    /// Share of the animation that has passed, and the frame it shows.
    clocks: Vec<(f32, usize)>,
    particles: Vec<particle_v2::System>,
    rand: Rand,
    ms: u64,
    left: f32,
    /// In pixels.
    world: f32,
    start: Pen,
}
impl Scene {
    pub fn new(config: &'static Config) -> Self {
        Self {
            config,
            sprites: config
                .sprites
                .iter()
                .map(|s| Shown { frame: s.frame, alpha: 1., moved: [0.; 2], angle: 0. })
                .collect(),
            clocks: vec![(0., 0); config.clips.len()],
            particles: config.systems.list.iter().map(|_| Default::default()).collect(),
            rand: Rand::default(),
            ms: 0,
            left: 0.,
            world: 0.,
            start: Pen { scale: [1.; 2], tile: [1.; 2], at: [0.; 2], wrap: true, flip: [false; 2], tint: [255; 4] },
        }
    }
    /// The size of a sprite that decides the scale: one cell, or the whole picture.
    fn size(&self, sprite: usize, sizes: Sizes) -> [f32; 2] {
        let sprite = &self.config.sprites[sprite];
        sprite.cell.or_else(|| sizes(sprite.file)).unwrap_or([0.; 2])
    }
    fn apply(&self, rule: &Rule, pen: &mut Pen, view: &View, sizes: Sizes) {
        let [w, h] = view.size;
        match *rule {
            Rule::Height(sprite, padding) => {
                let [tw, th] = self.size(sprite, sizes);
                let tall = (th + padding).trunc();
                if tall > 0. {
                    pen.scale = [h / tall; 2];
                    pen.tile = [tw * pen.scale[0], h];
                }
            }
            Rule::Size(sprite, padding, uniform) => {
                let padding = (padding + 0.5).floor();
                let size = self.size(sprite, sizes).map(|v| v + padding);
                if size.iter().all(|v| *v > 0.) {
                    pen.scale = [w / size[0], h / size[1]];
                    if uniform {
                        pen.scale = [pen.scale[0].max(pen.scale[1]); 2];
                    }
                    pen.tile = [0, 1].map(|i| pen.scale[i] * size[i]);
                }
            }
            Rule::Place { scale, wrap, attached } => {
                let (wide, world) = (w / view.zoom, self.world.trunc());
                let way = match attached {
                    Attached::Left => view.origin[0],
                    Attached::Middle => view.origin[0] + wide * 0.5 - (world * 0.5).trunc(),
                    Attached::Right => view.origin[0] + wide - world,
                };
                (pen.at, pen.wrap) = ([-way * scale, 0.], wrap);
            }
            Rule::Flip(flip) => pen.flip = flip,
            Rule::Tint(tint) => pen.tint = tint,
            Rule::Draw(_) | Rule::Run(_) | Rule::Show(_) => {}
        }
    }
    /// Every rule of both lists with the state it finds. The second list goes on where the first
    /// one stopped.
    fn walk(&self, view: &View, sizes: Sizes, mut each: impl FnMut(bool, &Rule, &Pen)) -> Pen {
        let mut pen = self.start;
        for (front, rules) in [false, true].into_iter().zip(&self.config.rules) {
            pen.wrap = true;
            for rule in rules {
                self.apply(rule, &mut pen, view, sizes);
                each(front, rule, &pen);
            }
        }
        pen
    }

    pub fn step(&mut self, dt: f32, view: &View, world: f32, sizes: Sizes) {
        self.world = world;
        self.left += dt * 1000.;
        self.ms += self.left as u64;
        self.left = self.left.fract();
        for i in 0..self.config.clips.len() {
            self.animate(i, dt * 1000.);
        }
        let mut run = Vec::new();
        let end = self.walk(view, sizes, |_, rule, pen| {
            if let Rule::Run(system) = rule {
                run.push((*system, pen.at));
            }
        });
        // Nothing turns these back before the next frame.
        (self.start.flip, self.start.tint) = (end.flip, end.tint);
        for (system, at) in run {
            // A screen particle keeps its offset as its place, so the emitter stands at zero; what
            // reads the way to the target gets the same way from here.
            let context = Arc::new(Context { target: at, ms: self.ms, ..Context::default() });
            let systems = &self.config.systems;
            let emitter = systems.emitter(system, &context, &mut self.rand);
            if emitter.active {
                let recipe = systems.recipe(system, &emitter, false, &context, &mut self.rand);
                self.particles[system].hold_recipe((0, system as u32), &recipe, Emit::new(0, [0.; 2]));
            }
            self.particles[system].advance(dt);
        }
    }
    fn animate(&mut self, i: usize, ms: f32) {
        let clip = &self.config.clips[i];
        let (clock, frame) = &mut self.clocks[i];
        let sprite = &mut self.sprites[clip.sprite];
        let passed = if clip.milliseconds > 0. { ms / clip.milliseconds } else { 0. };
        match &clip.track {
            Track::Frames(frames) => {
                *clock += passed * frames.len() as f32;
                if *clock > 1. {
                    *clock = 0.;
                    *frame = if clip.repeats { (*frame + 1) % frames.len() } else { (*frame + 1).min(frames.len() - 1) };
                }
                sprite.frame = frames[*frame];
            }
            Track::Curves(curves) => {
                *clock += passed;
                if *clock >= 1. {
                    *clock = if clip.repeats { 0. } else { 1. };
                }
                for (property, keys) in curves {
                    let value = curve(keys, *clock).at(0);
                    match property {
                        Property::Alpha => sprite.alpha = value,
                        Property::X => sprite.moved[0] = value,
                        Property::Y => sprite.moved[1] = value,
                        Property::Rotation => sprite.angle = value,
                    }
                }
            }
            Track::Pulse([offset, scale, period]) => sprite.alpha = pulse(self.ms, *period) * scale + offset,
        }
    }

    pub fn draw(&self, c: &mut Canvas, view: &View, front: bool, textures: &HashMap<String, TextureData>) {
        if view.detail <= 0.1 {
            return;
        }
        let sizes = |name: &str| textures.get(name).map(super::draw::size);
        self.walk(view, &sizes, |side, rule, pen| {
            if side != front {
                return;
            }
            match rule {
                Rule::Draw(picture) => self.picture(c, view, picture, pen, textures),
                Rule::Show(system) => self.particles[*system].draw_tiled(c, textures, pen.tile, pen.at, view.size[0]),
                _ => {}
            }
        });
    }
    /// 5.43 `SpriteRenderAction::ExecuteOn` 1410bbf20 and `Sprite::Draw` 141007960.
    fn picture(&self, c: &mut Canvas, view: &View, p: &Picture, pen: &Pen, textures: &HashMap<String, TextureData>) {
        let sprite = &self.config.sprites[p.sprite];
        let shown = &self.sprites[p.sprite];
        let Some(t) = textures.get(sprite.file) else { return };
        let size = sprite.cell.unwrap_or_else(|| super::draw::size(t));
        let src = Rect { x: shown.frame[0] as f32 * size[0], y: shown.frame[1] as f32 * size[1], w: size[0], h: size[1] };
        let out = [0, 1].map(|i| size[i] * pen.scale[i] * p.scale[i]);
        let mut tint = p.tint.unwrap_or(pen.tint);
        tint[3] = (tint[3] as f32 * shown.alpha).clamp(0., 255.) as u8;
        if tint[3] == 0 {
            return;
        }
        let flip = [0, 1].map(|i| pen.flip[i] != p.flip[i]);
        let pivot = [0, 1].map(|i| pen.scale[i] * p.pivot[i]);
        let at = [0, 1].map(|i| pen.tile[i] * p.offset[i] + pen.at[i]);
        c.additive = p.additive;
        let mut put = |x: f32, y: f32| {
            let dst = Rect { x: x - p.anchor[0] * out[0], y: y - p.anchor[1] * out[1], w: out[0], h: out[1] };
            blit(c, t, src, dst, tint, flip, p.angle + shown.angle, pivot);
        };
        if pen.wrap && pen.tile[0] >= 1. {
            let mut x = at[0] + pen.tile[0] * shown.moved[0];
            while x > -pen.tile[0] {
                x -= pen.tile[0];
            }
            while x < view.size[0] {
                put(x, at[1] + pen.tile[1] * shown.moved[1]);
                x += pen.tile[0];
            }
        } else {
            put(at[0] + view.size[0] * shown.moved[0], at[1] + view.size[1] * shown.moved[1]);
        }
        c.additive = false;
    }
}

#[cfg(test)]
#[path = "weather_config_tests.rs"]
mod tests;
