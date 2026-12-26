//! Developer and admin tools for the rewrite: movement modes, contact rules, physics
//! sliders, overlays, routes, automation and network debugging.
//!
//! The game code knows nothing about this module. It reads neutral settings
//! (`avatar::controls::Controls`, `diagnostics::InteractionTuning`, `LinkConditions`) and
//! offers neutral hooks (traffic log, journal, corrections, camera focus); the runtime
//! wires this menu to them. The menu runs against any game server, live or private.
mod api;
pub mod automation;
mod blink;
pub mod farm_cycle;
pub mod keys;
#[cfg(feature = "lua")]
pub mod lua;
pub mod netdebug;
pub mod overlay;
pub mod pathfind;
pub mod walk;
pub mod settings;
pub mod ui;

use crate::avatar::controls::{Controls, HurtResponse, UNLIMITED_AIR_JUMPS};
use crate::avatar::{Camera, Input, Player, Script};
use crate::network::{Connection, Mirror};
use crate::protocol::ProtocolVersion;
use crate::render::{Canvas, Rect, Resources};
use crate::world::World;
use bevy::input::keyboard::KeyCode;
use bevy::prelude::Resource;
use settings::{Bind, FarmMode, Flag, Knob, ModSettings, PathMode, Waypoint};
use std::borrow::Cow;
use std::path::PathBuf;
use std::time::Duration;
use ui::{Cmd, FieldId, Tab, Widget};

pub enum TextEvent {
    Char(String),
    Backspace,
    Enter,
    Escape,
}

/// What the runtime saw this frame. Screen positions are canvas pixels.
#[derive(Default)]
pub struct FrameInput {
    pub cursor: Option<[f32; 2]>,
    pub left_down: bool,
    pub left_pressed: bool,
    pub left_released: bool,
    pub right_pressed: bool,
    pub wheel: f32,
    pub ctrl: bool,
    pub shift: bool,
    pub alt: bool,
    /// Keys pressed this frame.
    pub keys: Vec<KeyCode>,
    /// Held left, right, up, down (arrows, WASD, Space for up).
    pub held: [bool; 4],
    pub text: Vec<TextEvent>,
    /// The world is shown and no dialog, message or chat line has the input.
    pub in_world: bool,
    /// Another text box (chat) has the keyboard.
    pub typing_elsewhere: bool,
    pub camera: Option<Camera>,
    pub dt: f32,
    pub time: f32,
}

#[derive(Default, Clone, Copy)]
pub struct Consumed {
    pub pointer: bool,
    pub keyboard: bool,
    pub wheel: bool,
}

#[derive(Default)]
struct Route {
    target: Option<[i32; 2]>,
    mode: PathMode,
    flight: pathfind::Flight,
    walk: Option<walk::Walk>,
    /// The tile asked for is one the avatar cannot stand in, nor right above it.
    aside: bool,
    replans: u32,
    /// The avatar's `placements` when the route started.
    placements: u32,
    /// An instant flight is sent; until this time the server may still refuse it.
    settles_at: Option<f32>,
    /// An instant flight counts as arrived once it is sent.
    no_wait: bool,
    /// The flight is planned as hops from here, where the server had the avatar.
    hops_from: Option<[f32; 2]>,
}

/// Copying a player's movement. `network::session::mirror` does the copying; the menu brings the
/// avatar to the player first, with the pathfinder's mode.
struct Follow {
    id: i32,
    name: String,
    head: bool,
    /// When a new route to the player may start.
    next_route: f32,
}

/// Seconds between routes to a followed player who keeps moving away.
const FOLLOW_REROUTE: f32 = 1.5;

/// How long an instant flight waits for the server to send the avatar back, in seconds.
const BLINK_SETTLE: f32 = 1.;

/// An instant flight that is ready to be sent.
struct Blink {
    /// Where the server has the avatar before it.
    start: [f32; 2],
    size: [f32; 2],
    hops: Vec<[f32; 2]>,
    packets: Vec<Vec<u8>>,
}

impl Route {
    fn active(&self) -> bool {
        self.target.is_some()
    }
}

struct TracePlay {
    trace: usize,
    row: usize,
    drive: bool,
    anchor: [f32; 2],
    clock: f32,
    expect: Option<[f32; 2]>,
    diff: f32,
    max_diff: f32,
    ghost: [f32; 2],
}

#[derive(Resource)]
pub struct ModMenu {
    pub settings: ModSettings,
    open: bool,
    tab: Tab,
    scroll: [f32; Tab::COUNT],
    content: [f32; Tab::COUNT],
    /// Section heights of the last frame, which decide the columns of the next one.
    sections: [Vec<f32>; Tab::COUNT],
    /// The panel as last drawn, and the canvas size then.
    rect: Rect,
    screen: [f32; 2],
    /// Dragged border or corner, with the panel and pointer at the start.
    resize: Option<([i8; 2], Rect, [f32; 2])>,
    /// Scroll bar track (top, height), thumb height, and where the thumb is held.
    scroll_track: [f32; 3],
    drag_scroll: Option<f32>,
    title_pressed: f32,
    hits: Vec<ui::Hit>,
    hover: Option<Widget>,
    focus: Option<FieldId>,
    fields: std::collections::HashMap<FieldId, String>,
    capture_bind: Option<Bind>,
    drag_panel: Option<[f32; 2]>,
    drag_knob: Option<(Knob, Rect)>,
    area_drag: Option<[i32; 2]>,
    held: [bool; 4],
    route: Route,
    follow: Option<Follow>,
    /// Counts started routes, so a script can tell its own route from a later one.
    route_id: u32,
    /// How the last route ended: arrived, closest, cancelled, or why it failed.
    route_end: String,
    /// The usual length of a frame, in seconds.
    frame: f32,
    /// What the Lua tab shows and asks for.
    #[cfg(feature = "lua")]
    pub lua: lua::Panel,
    auto: automation::Automation,
    /// The route the farming cycle started last.
    farm_route: Option<u32>,
    password: automation::PasswordGuesser,
    recorder: automation::Recorder,
    found: Vec<[i32; 2]>,
    traffic_paused: Option<Vec<String>>,
    traffic_scroll: usize,
    paused: bool,
    step_once: bool,
    traces: Vec<netdebug::Trace>,
    trace_index: usize,
    trace_play: Option<TracePlay>,
    freecam: Option<[f32; 2]>,
    status: String,
    status_until: f32,
    time: f32,
    world_name: Vec<u8>,
    cursor: Option<[f32; 2]>,
}

fn settings_path(slot: Option<u8>) -> PathBuf {
    crate::storage::root().join(match slot {
        None => "mods.json".to_string(),
        Some(n) => format!("mods-preset{n}.json"),
    })
}

fn load_settings(slot: Option<u8>) -> Option<ModSettings> {
    serde_json::from_slice(&std::fs::read(settings_path(slot)).ok()?).ok()
}

fn write_file(name: &str, bytes: &[u8]) -> Result<PathBuf, String> {
    let dir = crate::storage::root();
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let path = dir.join(name);
    std::fs::write(&path, bytes).map_err(|e| e.to_string())?;
    Ok(path)
}

fn unix_time() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

impl Default for ModMenu {
    fn default() -> Self {
        Self::with_settings(ModSettings::default())
    }
}

impl ModMenu {
    /// Loads saved settings, if any.
    pub fn load() -> Self {
        Self::with_settings(load_settings(None).unwrap_or_default())
    }
    fn with_settings(settings: ModSettings) -> Self {
        Self {
            settings,
            open: false,
            tab: Tab::Movement,
            scroll: [0.; Tab::COUNT],
            content: [0.; Tab::COUNT],
            sections: Default::default(),
            rect: Rect { x: 0., y: 0., w: 0., h: 0. },
            screen: [0.; 2],
            resize: None,
            scroll_track: [0.; 3],
            drag_scroll: None,
            title_pressed: -1.,
            hits: Vec::new(),
            hover: None,
            focus: None,
            fields: Default::default(),
            capture_bind: None,
            drag_panel: None,
            drag_knob: None,
            area_drag: None,
            held: [false; 4],
            route: Route::default(),
            follow: None,
            route_id: 0,
            route_end: String::new(),
            frame: 1. / 60.,
            #[cfg(feature = "lua")]
            lua: Default::default(),
            auto: Default::default(),
            farm_route: None,
            password: Default::default(),
            recorder: Default::default(),
            found: Vec::new(),
            traffic_paused: None,
            traffic_scroll: 0,
            paused: false,
            step_once: false,
            traces: Vec::new(),
            trace_index: 0,
            trace_play: None,
            freecam: None,
            status: String::new(),
            status_until: 0.,
            time: 0.,
            world_name: Vec::new(),
            cursor: None,
        }
    }

    pub fn is_open(&self) -> bool {
        self.open
    }

    /// Drops a deleted script from the ones that start with the game.
    #[cfg(feature = "lua")]
    pub fn forget_script(&mut self, file: &str) {
        if self.settings.lua_autorun.remove(file) {
            self.save();
        }
    }

    pub fn save(&self) {
        if let Ok(bytes) = serde_json::to_vec_pretty(&self.settings) {
            let _ = write_file("mods.json", &bytes);
        }
    }

    fn say(&mut self, text: impl Into<String>) {
        self.status = text.into();
        self.status_until = self.time + 6.;
    }

    fn on(&self, flag: Flag) -> bool {
        self.settings.on(flag)
    }

    /// The controls for the local avatar this frame.
    pub fn controls(&self) -> Controls {
        let s = &self.settings;
        let mut c = Controls { tuning: s.tuning, ..Controls::default() };
        c.contact.lethal = !s.on(Flag::GodMode);
        c.contact.hurt = if !s.on(Flag::AntiKnockback) {
            HurtResponse::Apply
        } else if s.on(Flag::ReportHurt) {
            HurtResponse::Absorb
        } else {
            HurtResponse::Ignore
        };
        c.contact.bumpers = !s.on(Flag::AntiBumpers);
        c.contact.springs = !s.on(Flag::AntiSprings);
        c.surfaces.ignore_water = s.on(Flag::IgnoreWater);
        c.surfaces.ignore_slippery = s.on(Flag::IgnoreSlippery);
        c.surfaces.ignore_sticky = s.on(Flag::IgnoreSticky);
        c.surfaces.ignore_conveyors = s.on(Flag::IgnoreConveyors);
        c.surfaces.ignore_reversed_controls = s.on(Flag::IgnoreReversed);
        c.surfaces.ignore_freeze = s.on(Flag::IgnoreFreeze);
        c.noclip = s.on(Flag::Noclip);
        c.fly = s.on(Flag::Fly).then_some(s.fly_speed);
        c.air_jumps = if s.on(Flag::InfiniteJumps) { UNLIMITED_AIR_JUMPS } else { s.air_jumps as u8 };
        c
    }

    fn sync(&mut self, connection: &mut Connection) {
        connection.conditions = self.settings.link;
        let capture = self.settings.on(Flag::CaptureTraffic);
        if capture && connection.traffic.is_none() {
            connection.traffic = Some(crate::network::diagnostics::TrafficLog::new(3000));
        } else if !capture {
            connection.traffic = None;
        }
        let name = connection.session.world.as_ref().map(|w| w.name.clone()).unwrap_or_default();
        if name != self.world_name {
            self.world_name = name;
            self.cancel_route();
            self.found.clear();
            self.auto.left_world();
            self.trace_play = None;
        }
    }

    fn world_key(&self) -> String {
        String::from_utf8_lossy(&self.world_name).into_owned()
    }

    // ---- input ---------------------------------------------------------------------

    fn widget_at(&self, p: [f32; 2]) -> Option<Widget> {
        let mut body = None;
        for hit in self.hits.iter().rev() {
            if ui::contains(hit.rect, p) {
                if hit.widget == Widget::Body {
                    body = Some(Widget::Body);
                } else {
                    return Some(hit.widget);
                }
            }
        }
        body
    }

    fn run_bind(&mut self, bind: Bind, connection: Option<&mut Connection>) {
        match bind {
            Bind::Menu => {
                self.open = !self.open;
                self.focus = None;
            }
            Bind::Flag(flag) => self.flip(flag),
            Bind::Pause => self.run(Cmd::Pause, connection),
            Bind::StepOnce => self.run(Cmd::StepOnce, connection),
            Bind::Record => self.run(Cmd::Record, connection),
            Bind::Play => self.run(Cmd::Play, connection),
            Bind::CancelRoute => self.run(Cmd::CancelRoute, connection),
        }
    }

    fn flip(&mut self, flag: Flag) {
        let on = !self.settings.on(flag);
        self.settings.set(flag, on);
        if flag == Flag::Freecam && !on {
            self.freecam = None;
        }
        if flag == Flag::AutoFarm {
            self.stop_farm_route();
            if on {
                self.auto.reset_farm();
            }
        }
        self.say(format!("{}: {}", Bind::Flag(flag).label(), if on { "on" } else { "off" }));
    }

    /// Handles the pointer, keys and text before the game sees them.
    pub fn handle_input(&mut self, f: &FrameInput, mut connection: Option<&mut Connection>) -> Consumed {
        self.time = f.time;
        self.held = f.held;
        self.cursor = f.cursor;
        if let Some(c) = connection.as_deref_mut() {
            self.sync(c);
        }
        let mut consumed = Consumed::default();
        // Keyboard: bind capture, then a focused field, then bindings.
        if let Some(bind) = self.capture_bind {
            if let Some(key) = f.keys.first() {
                if *key == KeyCode::Escape {
                    self.settings.set_bind(bind, None);
                } else if keys::bindable(*key) {
                    self.settings.set_bind(bind, Some(keys::name(*key)));
                }
                self.capture_bind = None;
            }
            consumed.keyboard = true;
        } else if let Some(field) = self.focus {
            for event in &f.text {
                match event {
                    TextEvent::Char(s) => {
                        let text = self.fields.entry(field).or_default();
                        if text.chars().count() < 400 {
                            text.push_str(s);
                        }
                    }
                    TextEvent::Backspace => {
                        self.fields.entry(field).or_default().pop();
                    }
                    TextEvent::Enter => {
                        let cmd = match field {
                            FieldId::Teleport => Some(Cmd::TeleportField),
                            FieldId::WaypointName => Some(Cmd::SaveWaypoint),
                            FieldId::Search => Some(Cmd::Search),
                            FieldId::Raw => Some(Cmd::SendRaw),
                            FieldId::Inject => Some(Cmd::Inject),
                            FieldId::TracePath => Some(Cmd::TraceLoad),
                            FieldId::PasswordFrom | FieldId::PasswordTo => Some(Cmd::PasswordToggle),
                            FieldId::Filter => None,
                            #[cfg(feature = "lua")]
                            FieldId::LuaLine => Some(Cmd::LuaLine),
                        };
                        if let Some(cmd) = cmd {
                            self.run(cmd, connection.as_deref_mut());
                        }
                    }
                    TextEvent::Escape => self.focus = None,
                }
            }
            consumed.keyboard = true;
        } else if !f.typing_elsewhere {
            for key in &f.keys {
                if *key == KeyCode::Escape && self.open {
                    self.open = false;
                    consumed.keyboard = true;
                    continue;
                }
                let name = keys::name(*key);
                #[cfg(feature = "lua")]
                self.lua.keys.push(name.clone());
                let binds: Vec<Bind> =
                    self.settings.binds.iter().filter(|(_, k)| *k == name).map(|(b, _)| *b).collect();
                for bind in binds {
                    self.run_bind(bind, connection.as_deref_mut());
                }
            }
        }
        // Freecam moves the camera with the held keys.
        if self.on(Flag::Freecam) && f.in_world && !consumed.keyboard && !f.typing_elsewhere {
            if let Some(c) = connection.as_deref_mut()
                && let Some(p) = c.session.avatars.local()
            {
                let focus = self.freecam.get_or_insert([p.position[0] + p.size[0] * 0.5, p.position[1] + p.size[1] * 0.5]);
                let speed = self.settings.freecam_speed * f.dt;
                let [l, r, u, d] = f.held;
                focus[0] += (r as i32 - l as i32) as f32 * speed;
                focus[1] += (d as i32 - u as i32) as f32 * speed;
            }
        }
        if let Some(c) = connection.as_deref_mut() {
            c.session.avatars.camera_focus = self.freecam.filter(|_| self.on(Flag::Freecam));
        }
        // Pointer over the panel.
        let over = self.open && f.cursor.and_then(|p| self.widget_at(p)).is_some();
        self.hover = if self.open { f.cursor.and_then(|p| self.widget_at(p)) } else { None };
        if let Some((edge, ..)) = self.resize {
            // Keep the border lit while the pointer runs ahead of it.
            self.hover = Some(Widget::Resize(edge));
        }
        if over && f.wheel != 0. {
            let i = self.tab.index();
            self.scroll[i] = (self.scroll[i] - f.wheel * 44.).clamp(0., self.content[i].max(0.));
            consumed.wheel = true;
        }
        if let Some(p) = f.cursor {
            if f.left_down {
                if let Some(offset) = self.drag_panel {
                    self.settings.panel = [(p[0] - offset[0]).max(0.), (p[1] - offset[1]).max(0.)];
                }
                if let Some((edge, from, start)) = self.resize {
                    let r = ui::resized(from, edge, [p[0] - start[0], p[1] - start[1]], self.screen);
                    if edge[0] != 0 {
                        self.settings.panel[0] = r.x;
                        self.settings.panel_size[0] = r.w;
                    }
                    if edge[1] != 0 {
                        self.settings.panel_size[1] = r.h;
                    }
                }
                if let Some(grab) = self.drag_scroll {
                    let [top, track, thumb] = self.scroll_track;
                    let i = self.tab.index();
                    let along = (p[1] - grab - top) / (track - thumb).max(1.);
                    self.scroll[i] = along.clamp(0., 1.) * self.content[i];
                }
                if let Some((knob, track)) = self.drag_knob {
                    let spec = knob.spec();
                    let value = spec.min + (p[0] - track.x) / track.w * (spec.max - spec.min);
                    self.settings.set_knob(knob, value);
                }
            }
            if f.left_pressed && over {
                consumed.pointer = true;
                self.press(self.hover, p, connection.as_deref_mut());
            } else if f.left_pressed && self.open {
                self.focus = None;
            }
            if (f.left_pressed || f.right_pressed) && over {
                consumed.pointer = true;
            }
        }
        if f.left_released || !f.left_down {
            if self.drag_panel.take().is_some() | self.resize.take().is_some() {
                self.save();
            }
            self.drag_knob = None;
            self.drag_scroll = None;
        }
        // World gestures: Ctrl+click routes, Shift+click teleports, Alt+drag marks the farm area.
        if !over
            && f.in_world
            && let (Some(p), Some(camera)) = (f.cursor, f.camera)
        {
            let world = [p[0] / camera.zoom + camera.origin[0], p[1] / camera.zoom + camera.origin[1]];
            let tile = [(world[0] / 32.).floor() as i32, (world[1] / 32.).floor() as i32];
            if f.left_pressed && (f.ctrl || f.shift || f.alt) {
                consumed.pointer = true;
                if f.alt {
                    self.area_drag = Some(tile);
                    self.auto.area = Some([tile[0], tile[1], tile[0], tile[1]]);
                } else if let Some(c) = connection.as_deref_mut() {
                    if f.shift {
                        self.teleport_tile(c, tile);
                    } else {
                        self.start_route(c, tile);
                    }
                }
            }
            if let Some(start) = self.area_drag {
                if f.left_down {
                    self.auto.area = Some([start[0], start[1], tile[0], tile[1]]);
                } else {
                    self.area_drag = None;
                    self.auto.reset_farm();
                    if let Some([a, b, c, d]) = self.auto.area {
                        self.say(format!("Farm area {a},{b} to {c},{d}"));
                    }
                }
            }
        }
        consumed
    }

    fn press(&mut self, widget: Option<Widget>, p: [f32; 2], connection: Option<&mut Connection>) {
        match widget {
            Some(Widget::Title) => {
                // A double click folds the panel to its title bar and back.
                if self.time - self.title_pressed < 0.35 {
                    self.title_pressed = -1.;
                    self.run(Cmd::Collapse, connection);
                } else {
                    self.title_pressed = self.time;
                    self.drag_panel = Some([p[0] - self.rect.x, p[1] - self.rect.y]);
                }
            }
            Some(Widget::Resize(edge)) => self.resize = Some((edge, self.rect, p)),
            Some(Widget::ScrollBar) => {
                let [top, track, thumb] = self.scroll_track;
                let i = self.tab.index();
                let at = top + self.scroll[i] / self.content[i].max(1.) * (track - thumb);
                // A press beside the thumb brings its middle to the pointer.
                let inside = p[1] >= at && p[1] < at + thumb;
                self.drag_scroll = Some(if inside { p[1] - at } else { thumb * 0.5 });
            }
            Some(Widget::Tab(tab)) => {
                self.tab = tab;
                self.focus = None;
            }
            Some(Widget::Flag(flag)) => self.flip(flag),
            Some(Widget::Knob(knob)) => {
                if let Some(hit) = self.hits.iter().find(|h| h.widget == Widget::Knob(knob)) {
                    let track = hit.rect;
                    self.drag_knob = Some((knob, track));
                    let spec = knob.spec();
                    self.settings.set_knob(knob, spec.min + (p[0] - track.x) / track.w * (spec.max - spec.min));
                }
            }
            Some(Widget::KnobReset(knob)) => {
                let value = ModSettings::default_knob(knob);
                self.settings.set_knob(knob, value);
            }
            Some(Widget::Cmd(cmd)) => self.run(cmd, connection),
            Some(Widget::Field(field)) => self.focus = Some(field),
            Some(Widget::Bind(bind)) => self.capture_bind = Some(bind),
            Some(Widget::Body) | None => self.focus = None,
        }
    }

    // ---- commands ------------------------------------------------------------------

    fn field(&self, id: FieldId) -> String {
        self.fields.get(&id).cloned().unwrap_or_default()
    }

    fn teleport_to(&mut self, connection: &mut Connection, position: [f32; 2]) {
        self.cancel_route();
        if let Some(player) = connection.session.avatars.local_mut() {
            match player.correct(position) {
                Ok(()) => {
                    let at = pathfind::key(position, player.size);
                    self.say(format!("Teleported to {},{}", at[0], at[1]));
                }
                Err(e) => self.say(e),
            }
        }
    }

    fn teleport_tile(&mut self, connection: &mut Connection, tile: [i32; 2]) {
        let Some((world, size)) = connection.session.world.as_ref().zip(connection.session.avatars.local().map(|p| p.size)) else {
            return;
        };
        if tile[0] < 0 || tile[1] < 0 || tile[0] >= world.width as i32 || tile[1] >= world.height as i32 {
            self.say("That tile is outside the world.");
            return;
        }
        self.teleport_to(connection, pathfind::place(tile, size));
    }

    /// Ends the route, and following a player.
    fn cancel_route(&mut self) {
        self.follow = None;
        self.end_route("cancelled");
    }

    fn farm_routing(&self) -> bool {
        self.route.active() && self.farm_route == Some(self.route_id)
    }

    /// Ends the route if the farming cycle started it.
    fn stop_farm_route(&mut self) {
        if self.farm_routing() {
            self.cancel_route();
        }
        self.farm_route = None;
    }

    fn end_route(&mut self, result: impl Into<String>) {
        if self.route.active() {
            self.route_end = result.into();
        }
        self.route = Route::default();
    }

    fn arrive(&mut self) {
        self.say("Arrived.");
        self.end_route("arrived");
    }

    fn start_route(&mut self, connection: &mut Connection, target: [i32; 2]) {
        self.follow = None;
        self.start_route_as(connection, target, self.settings.path_mode);
    }

    fn start_route_as(&mut self, connection: &mut Connection, target: [i32; 2], mode: PathMode) {
        let placements = connection.session.avatars.local().map_or(0, |player| player.placements());
        self.route = Route { target: Some(target), mode, placements, ..Route::default() };
        self.route_id = self.route_id.wrapping_add(1);
        self.route_end.clear();
        self.plan_route(connection);
    }

    fn follow_player(&mut self, connection: &Connection, id: i32, head: bool) {
        let Some(player) = connection.session.avatars.actors.get(&id).filter(|p| !p.local) else { return };
        let name = player.name.clone();
        self.cancel_route();
        self.say(format!("{} {name}.", if head { "Head walking on" } else { "Following" }));
        self.follow = Some(Follow { id, name, head, next_route: 0. });
    }

    /// Hands the followed player to the session, and walks or flies there while it is too far
    /// away to copy.
    fn follow_step(&mut self, connection: &mut Connection, taken_over: bool) {
        let Some(follow) = &mut self.follow else {
            connection.session.mirror = None;
            return;
        };
        let session = &mut connection.session;
        let mirror = match &mut session.mirror {
            Some(mirror) if mirror.target == follow.id => mirror,
            other => other.insert(Mirror::new(follow.id, follow.head)),
        };
        mirror.head = follow.head;
        let ended = if taken_over { Some("You moved; following stopped.") } else { mirror.ended };
        let locked = mirror.locked;
        if let Some(reason) = ended {
            session.mirror = None;
            self.cancel_route();
            self.say(reason);
            return;
        }
        if locked {
            follow.next_route = 0.;
            self.end_route("arrived");
            return;
        }
        if self.time < follow.next_route || session.avatars.local().is_none_or(|p| p.dead) {
            return;
        }
        let Some(tile) = session.avatars.actors.get(&follow.id).map(|p| pathfind::key(p.position, p.size)) else { return };
        // A route that still ends near the player goes on.
        let near = |to: [i32; 2]| (to[0] - tile[0]).abs() <= 2 && (to[1] - tile[1]).abs() <= 2;
        if !self.route.target.is_some_and(near) {
            follow.next_route = self.time + FOLLOW_REROUTE;
            self.start_route_as(connection, tile, self.settings.path_mode);
        }
    }

    fn plan_route(&mut self, connection: &mut Connection) {
        let Some(target) = self.route.target else { return };
        let session = &connection.session;
        let ready = session.world.as_ref().zip(session.items.as_ref()).zip(session.avatars.local());
        let Some(((world, items), player)) = ready else {
            self.say("You are not in a world yet.");
            self.end_route(self.status.clone());
            return;
        };
        let position = player.position;
        let noclip = self.on(Flag::Noclip);
        self.route.hops_from = (self.route.mode == PathMode::Fly && self.on(Flag::InstantPathfinder) && !noclip)
            .then(|| player.server_position().unwrap_or(position));
        match self.route.mode {
            PathMode::Fly => {
                let result = {
                    let terrain = pathfind::Terrain {
                        world,
                        items,
                        user: player.user_id,
                        size: player.size,
                        avoid_hazards: !self.on(Flag::GodMode),
                    };
                    match self.route.hops_from {
                        Some(start) => blink::route(&terrain, start, target),
                        None => pathfind::fly_route(&terrain, position, target, noclip),
                    }
                };
                match result {
                    Ok(points) => {
                        let unit = if self.route.hops_from.is_some() { "hops" } else { "blocks" };
                        self.say(format!("Flying to {},{} ({} {unit})", target[0], target[1], points.len()));
                        self.route.flight.follow(position, points);
                    }
                    Err(e) => {
                        self.say(e);
                        self.end_route(self.status.clone());
                    }
                }
            }
            PathMode::Walk => {
                let Some(goal) = walk::goal(world, items, player, target) else {
                    self.say("There is no place to stand near it.");
                    self.end_route(self.status.clone());
                    return;
                };
                // A click on a block means standing on top of it.
                self.route.aside = goal != target && goal != [target[0], target[1] - 1];
                self.route.target = Some(goal);
                self.route.walk = Some(walk::Walk::new(goal));
                self.say(format!("Planning a walk to {},{}...", goal[0], goal[1]));
            }
        }
    }

    fn run(&mut self, cmd: Cmd, mut connection: Option<&mut Connection>) {
        let now = connection.as_ref().map_or(Duration::ZERO, |c| c.clock());
        match cmd {
            Cmd::Close => self.open = false,
            Cmd::Collapse => {
                self.settings.panel_collapsed = !self.settings.panel_collapsed;
                self.focus = None;
                self.save();
            }
            Cmd::CyclePathMode => {
                self.settings.path_mode = match self.settings.path_mode {
                    PathMode::Fly => PathMode::Walk,
                    PathMode::Walk => PathMode::Fly,
                }
            }
            Cmd::StopFollow => {
                self.cancel_route();
                self.say("Following stopped.");
            }
            Cmd::CancelRoute => {
                self.cancel_route();
                self.say("Route cancelled.");
            }
            Cmd::ResetPhysics => {
                self.settings.tuning = Default::default();
                self.settings.interaction = Default::default();
                self.say("Physics reset to native values.");
            }
            Cmd::CycleFarmMode => {
                self.settings.farm_mode = match self.settings.farm_mode {
                    FarmMode::Break => FarmMode::Place,
                    FarmMode::Place => FarmMode::Plant,
                    FarmMode::Plant => FarmMode::Cycle,
                    FarmMode::Cycle => FarmMode::Break,
                };
                self.stop_farm_route();
                self.auto.reset_farm();
            }
            Cmd::FarmAnySelected => {
                self.settings.farm_crop = None;
                self.auto.reset_farm();
            }
            Cmd::ClearFarmArea => {
                self.auto.area = None;
                self.auto.reset_farm();
            }
            Cmd::Pause => {
                self.paused = !self.paused;
                self.say(if self.paused { "Simulation paused." } else { "Simulation resumed." });
            }
            Cmd::StepOnce => {
                self.paused = true;
                self.step_once = true;
            }
            Cmd::SearchClear => self.found.clear(),
            Cmd::TrafficPause => {
                self.traffic_paused = match self.traffic_paused.take() {
                    Some(_) => None,
                    None => Some(connection.as_deref().map(|c| self.traffic_lines(c)).unwrap_or_default()),
                };
            }
            Cmd::TrafficScroll(d) => self.traffic_scroll = (self.traffic_scroll as i32 + d).max(0) as usize,
            Cmd::TraceLoad => {
                let text = self.field(FieldId::TracePath);
                let path = if text.trim().is_empty() { self.settings.trace_path.clone() } else { text.trim().to_string() };
                match netdebug::load_traces(std::path::Path::new(&path)) {
                    Ok(traces) => {
                        self.say(format!("Loaded {} traces.", traces.len()));
                        self.traces = traces;
                        self.trace_index = 0;
                        self.settings.trace_path = path;
                    }
                    Err(e) => self.say(e),
                }
            }
            Cmd::TraceCycle(d) => {
                if !self.traces.is_empty() {
                    self.trace_index = (self.trace_index as i32 + d).rem_euclid(self.traces.len() as i32) as usize;
                }
            }
            Cmd::TraceStop => self.trace_play = None,
            Cmd::PresetSave(n) => {
                match serde_json::to_vec_pretty(&self.settings).map_err(|e| e.to_string()).and_then(|b| write_file(&format!("mods-preset{n}.json"), &b)) {
                    Ok(_) => self.say(format!("Saved preset {n}.")),
                    Err(e) => self.say(e),
                }
            }
            Cmd::PresetLoad(n) => match load_settings(Some(n)) {
                Some(settings) => {
                    self.settings = settings;
                    self.say(format!("Loaded preset {n}."));
                }
                None => self.say(format!("Preset {n} is empty.")),
            },
            Cmd::ResetAll => {
                let waypoints = std::mem::take(&mut self.settings.waypoints);
                self.settings = ModSettings { waypoints, ..ModSettings::default() };
                self.cancel_route();
                self.paused = false;
                self.say("All mods reset.");
            }
            #[cfg(feature = "lua")]
            Cmd::LuaToggle(i) => {
                if let Some(row) = self.lua.rows.get(i) {
                    let request =
                        if row.running { lua::Request::Stop(row.file.clone()) } else { lua::Request::Run(row.file.clone()) };
                    self.lua.requests.push(request);
                }
            }
            #[cfg(feature = "lua")]
            Cmd::LuaAuto(i) => {
                if let Some(file) = self.lua.rows.get(i).map(|row| row.file.clone()) {
                    if !self.settings.lua_autorun.remove(&file) {
                        self.settings.lua_autorun.insert(file);
                    }
                    self.save();
                }
            }
            #[cfg(feature = "lua")]
            Cmd::LuaLine => {
                let line = self.fields.remove(&FieldId::LuaLine).unwrap_or_default();
                if !line.trim().is_empty() {
                    self.lua.requests.push(lua::Request::Line(line));
                }
            }
            #[cfg(feature = "lua")]
            Cmd::LuaEdit(i) => {
                if let Some(row) = self.lua.rows.get(i) {
                    self.lua.editor.request(row.file.clone());
                }
            }
            #[cfg(feature = "lua")]
            Cmd::LuaEditor => self.lua.editor.show(),
            #[cfg(feature = "lua")]
            Cmd::LuaNew => self.lua.editor.new_script(),
            #[cfg(feature = "lua")]
            Cmd::LuaStopAll => self.lua.requests.push(lua::Request::StopAll),
            #[cfg(feature = "lua")]
            Cmd::LuaFolder => self.lua.requests.push(lua::Request::OpenFolder),
            #[cfg(feature = "lua")]
            Cmd::LuaClear => self.lua.requests.push(lua::Request::ClearLog),
            _ => {}
        }
        let Some(c) = connection.as_deref_mut() else { return };
        match cmd {
            Cmd::TeleportField => {
                let text = self.field(FieldId::Teleport);
                let numbers: Vec<i32> = text.split(|ch: char| ch == ',' || ch.is_whitespace()).filter_map(|v| v.parse().ok()).collect();
                if numbers.len() == 2 {
                    self.teleport_tile(c, [numbers[0], numbers[1]]);
                } else {
                    self.say("Type tile coordinates: x y");
                }
            }
            Cmd::TeleportDoor => {
                let door = c.session.world.as_ref().and_then(|w| {
                    w.tiles.iter().position(|t| t.foreground == 6).map(|i| [(i as u32 % w.width) as i32, (i as u32 / w.width) as i32])
                });
                match door {
                    Some(t) => self.teleport_tile(c, t),
                    None => self.say("No main door in this world."),
                }
            }
            Cmd::TeleportPlayer(id) | Cmd::RoutePlayer(id) => {
                let Some(p) = c.session.avatars.actors.get(&id).map(|p| (p.position, p.size)) else { return };
                if matches!(cmd, Cmd::TeleportPlayer(_)) {
                    self.teleport_to(c, p.0);
                } else {
                    self.start_route(c, pathfind::key(p.0, p.1));
                }
            }
            Cmd::FollowPlayer(id, head) => self.follow_player(c, id, head),
            Cmd::SaveWaypoint => {
                let Some(position) = c.session.avatars.local().map(|p| p.position) else { return };
                let key = self.world_key();
                let list = self.settings.waypoints.entry(key).or_default();
                let mut name = self.fields.remove(&FieldId::WaypointName).unwrap_or_default().trim().to_string();
                if name.is_empty() {
                    name = format!("Point {}", list.len() + 1);
                }
                list.push(Waypoint { name: name.clone(), position });
                self.say(format!("Saved waypoint {name}."));
            }
            Cmd::GotoWaypoint(i) | Cmd::RouteWaypoint(i) | Cmd::DeleteWaypoint(i) => {
                let key = self.world_key();
                let Some(wp) = self.settings.waypoints.get(&key).and_then(|l| l.get(i)).cloned() else { return };
                match cmd {
                    Cmd::GotoWaypoint(_) => self.teleport_to(c, wp.position),
                    Cmd::RouteWaypoint(_) => {
                        let size = c.session.avatars.local().map_or([20., 30.], |p| p.size);
                        self.start_route(c, pathfind::key(wp.position, size));
                    }
                    _ => {
                        if let Some(list) = self.settings.waypoints.get_mut(&key) {
                            list.remove(i);
                        }
                    }
                }
            }
            Cmd::FarmSelected => {
                let selected = c.session.inventory.selected;
                let Some(items) = c.session.items.clone() else { return };
                match farm_cycle::Crop::of(&items, selected) {
                    Ok(crop) => {
                        self.settings.farm_crop = Some(crop.block);
                        self.auto.reset_farm();
                        self.say(format!("Farming {}.", overlay::item_name(&items, crop.block)));
                    }
                    Err(e) => self.say(e),
                }
            }
            Cmd::Record => self.recorder.toggle_record(c),
            Cmd::Play => self.recorder.toggle_play(c),
            Cmd::SaveRecording => {
                match serde_json::to_vec_pretty(&self.recorder.recording).map_err(|e| e.to_string()).and_then(|b| write_file("mods-recording.json", &b)) {
                    Ok(path) => self.say(format!("Saved to {}", path.display())),
                    Err(e) => self.say(e),
                }
            }
            Cmd::LoadRecording => {
                match std::fs::read(crate::storage::root().join("mods-recording.json"))
                    .map_err(|e| e.to_string())
                    .and_then(|b| serde_json::from_slice::<automation::Recording>(&b).map_err(|e| e.to_string()))
                {
                    Ok(r) => {
                        self.say(format!("Loaded {} actions.", r.actions.len()));
                        self.recorder.recording = r;
                    }
                    Err(e) => self.say(e),
                }
            }
            Cmd::Search => {
                let query = self.field(FieldId::Search);
                if let (Some(world), Some(items)) = (c.session.world.as_ref(), c.session.items.as_ref()) {
                    match automation::search(world, items, &query) {
                        Ok(found) => {
                            self.say(format!("Found {} tiles.", found.len()));
                            self.found = found;
                        }
                        Err(e) => self.say(e),
                    }
                }
            }
            Cmd::SearchGo(i) => {
                if let Some(t) = self.found.get(i).copied() {
                    self.teleport_tile(c, t);
                }
            }
            Cmd::SearchRoute(i) => {
                if let Some(t) = self.found.get(i).copied() {
                    self.start_route(c, t);
                }
            }
            Cmd::TrafficClear => {
                if let Some(log) = &mut c.traffic {
                    log.entries.clear();
                }
                self.traffic_paused = None;
            }
            Cmd::TrafficExport => {
                let lines = self.traffic_lines(c).join("\n");
                match write_file(&format!("packets-{}.txt", unix_time()), lines.as_bytes()) {
                    Ok(path) => self.say(format!("Exported to {}", path.display())),
                    Err(e) => self.say(e),
                }
            }
            Cmd::SendRaw => {
                match netdebug::raw_packet(&self.field(FieldId::Raw)) {
                    Ok((bytes, reliable)) => {
                        c.send_raw(bytes, reliable);
                        self.say("Sent.");
                    }
                    Err(e) => self.say(e),
                }
            }
            Cmd::Inject => {
                let local = c.session.avatars.local_id;
                match netdebug::fake_packet(&self.field(FieldId::Inject), local, c.session.profile)
                    .and_then(|bytes| c.inject_incoming(&bytes))
                {
                    Ok(()) => self.say("Injected."),
                    Err(e) => self.say(format!("Inject failed: {e}")),
                }
            }
            Cmd::PasswordToggle => {
                if self.password.active {
                    self.password.stop();
                    self.say("Password guesser stopped.");
                } else {
                    let Some(dialog) = c.session.dialog.as_ref() else {
                        self.say("Open a Password Door first.");
                        return;
                    };
                    if dialog.name != "password_reply" {
                        self.say("The open dialog isn't a password door.");
                        return;
                    }
                    let tile = dialog.embedded_value("tilex").and_then(|v| v.parse().ok()).zip(
                        dialog.embedded_value("tiley").and_then(|v| v.parse().ok()),
                    );
                    let Some((x, y)) = tile else {
                        self.say("The password door has no tile position.");
                        return;
                    };
                    let from: u32 = self.field(FieldId::PasswordFrom).trim().parse().unwrap_or(1);
                    let to: u32 = self.field(FieldId::PasswordTo).trim().parse().unwrap_or(9999);
                    if from > to {
                        self.say("The minimum is greater than the maximum.");
                        return;
                    }
                    self.password.start([x, y], from, to);
                }
            }
            Cmd::CorrectionsClear => c.session.corrections.clear(),
            Cmd::TraceGhost | Cmd::TraceDrive => {
                let drive = cmd == Cmd::TraceDrive;
                if self.traces.is_empty() {
                    self.run(Cmd::TraceLoad, Some(c));
                }
                let Some(p) = c.session.avatars.local() else { return };
                if self.traces.is_empty() {
                    return;
                }
                self.trace_play = Some(TracePlay {
                    trace: self.trace_index,
                    row: 0,
                    drive,
                    anchor: [p.position[0] + p.remainder[0], p.position[1] + p.remainder[1]],
                    clock: 0.,
                    expect: None,
                    diff: 0.,
                    max_diff: 0.,
                    ghost: p.position,
                });
            }
            Cmd::WorldDump => {
                if let Some(world) = &c.session.world {
                    let json = serde_json::json!({
                        "name": String::from_utf8_lossy(&world.name),
                        "width": world.width,
                        "height": world.height,
                        "tiles": world.tiles.iter().map(|t| [t.foreground as u32, t.background as u32, t.flags as u32]).collect::<Vec<_>>(),
                        "objects": world.objects.iter().map(|o| serde_json::json!({"item": o.item, "x": o.x, "y": o.y, "amount": o.amount, "uid": o.uid})).collect::<Vec<_>>(),
                    });
                    let name = format!("world-{}-{}.json", self.world_key(), unix_time());
                    match write_file(&name, json.to_string().as_bytes()) {
                        Ok(path) => self.say(format!("Saved {}", path.display())),
                        Err(e) => self.say(e),
                    }
                }
            }
            _ => {}
        }
        let _ = now;
    }

    fn traffic_lines(&self, c: &Connection) -> Vec<String> {
        let Some(log) = &c.traffic else { return vec![] };
        let filter = self.field(FieldId::Filter).to_lowercase();
        let hide_movement = self.settings.on(Flag::HideMovement);
        log.entries
            .iter()
            .rev()
            .filter_map(|e| {
                let (text, movement) = netdebug::summary(&e.bytes, c.session.profile);
                if movement && hide_movement {
                    return None;
                }
                let line = format!(
                    "{:>8.2} {} {}",
                    e.at.as_secs_f32(),
                    if e.injected { "FAKE" } else if e.outbound { "OUT " } else { "IN  " },
                    text
                );
                (filter.is_empty() || line.to_lowercase().contains(&filter)).then_some(line)
            })
            .take(500)
            .collect()
    }

    // ---- simulation ----------------------------------------------------------------

    /// Runs before the local avatar steps. Returns the input and time step to use, or
    /// None while the simulation is paused.
    pub fn before_step(&mut self, connection: &mut Connection, keyboard: Input, dt: f32) -> Option<(Input, f32)> {
        self.sync(connection);
        let mut controls = self.controls();
        let mut input = keyboard;
        let mut dt = dt * self.settings.time_scale;
        if self.paused {
            if !self.step_once {
                // Nothing may move, so nothing is copied either.
                connection.session.mirror = None;
                self.apply(connection, controls);
                return None;
            }
            self.step_once = false;
            dt = 0.017;
        } else {
            self.paused = false;
        }
        if self.on(Flag::Freecam) {
            input = Input::default();
        }
        // Flight keys, including S / Down to descend.
        if let Some(speed) = controls.fly {
            let [l, r, u, d] = if self.on(Flag::Freecam) { [false; 4] } else { self.held };
            let dir = [(r as i32 - l as i32) as f32, (d as i32 - u as i32) as f32];
            let length = dir[0].hypot(dir[1]).max(1.);
            controls.steer = Some([dir[0] / length * speed, dir[1] / length * speed]);
        }
        // Recorder playback replaces the keys.
        if let Some(recorded) = self.recorder.tick(connection, self.settings.on(Flag::RecordLoop)) {
            input = recorded;
        }
        // Native trace replay drives input and time step.
        let mut finished = None;
        if let Some(play) = &mut self.trace_play
            && let Some(trace) = self.traces.get(play.trace)
            && let Some(player) = connection.session.avatars.local()
        {
            let now = [player.position[0] + player.remainder[0], player.position[1] + player.remainder[1]];
            if let Some(expect) = play.expect.take() {
                play.diff = (now[0] - expect[0]).hypot(now[1] - expect[1]);
                play.max_diff = play.max_diff.max(play.diff);
            }
            let offset = |p: [f32; 2]| [play.anchor[0] + p[0] - trace.start[0], play.anchor[1] + p[1] - trace.start[1]];
            if play.drive {
                if let Some((row_dt, row_input, after)) = trace.rows.get(play.row) {
                    input = *row_input;
                    dt = *row_dt;
                    play.expect = Some(offset(*after));
                    play.ghost = offset(*after);
                    play.row += 1;
                } else {
                    finished = Some(play.max_diff);
                    play.drive = false;
                }
            } else {
                play.clock += dt;
                let mut elapsed = 0.;
                let mut row = 0;
                while row < trace.rows.len() && elapsed + trace.rows[row].0 <= play.clock {
                    elapsed += trace.rows[row].0;
                    row += 1;
                }
                play.row = row;
                play.ghost = offset(if row == 0 { trace.start } else { trace.rows[row - 1].2 });
            }
        }
        if let Some(max) = finished {
            self.say(format!("Trace done: max difference {max:.2}px"));
        }
        // Freecam uses the movement keys for the camera.
        let taken_over = keyboard != Input::default() && !self.on(Flag::Freecam);
        self.follow_step(connection, taken_over);
        // Routes.
        self.frame += (dt.min(0.1) - self.frame) * 0.1;
        if self.route.active() {
            if self.route.mode == PathMode::Walk {
                // The plan is made with the controls that it is carried out with.
                (controls.fly, controls.steer) = (None, None);
                self.apply(connection, controls);
            }
            match self.route_step(connection, dt) {
                Some(RouteControl::Hover) => {
                    // No gravity between the jumps, or the avatar would fall and report it.
                    controls.fly = Some(0.);
                    controls.steer = Some([0.; 2]);
                    input = Input::default();
                }
                Some(RouteControl::Walk(script)) => {
                    input = Input::default();
                    if let Some(player) = connection.session.avatars.local_mut() {
                        player.script = Some(script);
                    }
                }
                None => {}
            }
        }
        // Automation. The full cycle runs alone: auto-harvest would walk elsewhere.
        if self.settings.on(Flag::AutoFarm) && self.settings.farm_mode == FarmMode::Cycle {
            // Freecam uses the movement keys for the camera.
            let manual = keyboard != Input::default() && !self.on(Flag::Freecam) || self.recorder.playing();
            let routing = if self.farm_routing() {
                farm_cycle::Routing::Farm
            } else if self.route.active() || self.follow.is_some() {
                farm_cycle::Routing::Other
            } else {
                farm_cycle::Routing::Idle
            };
            let (area, crop, keep) = (self.auto.area, self.settings.farm_crop, self.settings.keep_seeds as u8);
            let act = self.auto.cycle.tick(connection, area, crop, keep, manual, routing);
            self.auto.status = self.auto.cycle.status.clone();
            match act {
                farm_cycle::Act::None => {}
                farm_cycle::Act::Walk(tile) => {
                    // Always on foot, whatever the pathfinder is set to.
                    self.start_route_as(connection, tile, PathMode::Walk);
                    self.farm_route = Some(self.route_id);
                }
                farm_cycle::Act::Halt => {
                    if manual {
                        self.stop_farm_route();
                        if let Some(player) = connection.session.avatars.local_mut() {
                            player.script = None;
                        }
                    } else if self.farm_routing() && let Some(walk) = &mut self.route.walk {
                        // It may be in the middle of a jump over something deadly.
                        walk.end_soon();
                        self.farm_route = None;
                    }
                    input = if self.on(Flag::Freecam) { Input::default() } else { keyboard };
                }
                farm_cycle::Act::Keys(keys) => {
                    controls.fly = None;
                    controls.steer = None;
                    input = keys;
                }
            }
        } else if self.settings.on(Flag::AutoHarvest) || self.settings.on(Flag::AutoFarm) {
            let farm = self.settings.on(Flag::AutoFarm).then_some((self.settings.farm_mode, self.settings.on(Flag::FarmMove)));
            let (now, harvest) = (connection.clock(), self.settings.on(Flag::AutoHarvest));
            if let Some(automation::Request::Route(tile)) =
                self.auto.tick(&mut connection.session, now, harvest, farm, self.route.active() || self.follow.is_some())
            {
                self.start_route(connection, tile);
            }
        }
        // Password Door brute-force.
        self.password.tick(connection, dt, self.settings.guess_rate.max(0.));
        self.apply(connection, controls);
        Some((input, dt))
    }

    fn apply(&self, connection: &mut Connection, controls: Controls) {
        connection.session.interaction = self.settings.interaction;
        if let Some(player) = connection.session.avatars.local_mut() {
            player.controls = controls;
        }
    }

    /// Plans again from where the avatar is now. After three times the route ends.
    fn replan(&mut self, connection: &mut Connection) -> bool {
        self.route.replans += 1;
        if self.route.replans > 3 {
            self.say("Route blocked; giving up.");
            self.end_route("blocked");
            return false;
        }
        self.plan_route(connection);
        self.route.active()
    }

    /// Puts the avatar in the centre of the next block of a flight when it is time to. Every
    /// jump is reported in the same frame, and that restarts the ordinary packet timer.
    fn fly_step(&mut self, connection: &mut Connection) -> Option<RouteControl> {
        let (noclip, avoid_hazards) = (self.on(Flag::Noclip), !self.on(Flag::GodMode));
        let gap = self.settings.path_step_ms.max(1.) / 1000.;
        let (now, profile) = (connection.clock(), connection.session.profile);
        let session = &mut connection.session;
        let (world, items) = session.world.as_ref().zip(session.items.as_ref())?;
        let player = session.avatars.local_mut()?;
        if player.placements() != self.route.placements {
            self.say("The server moved you; route stopped.");
            self.end_route("sent back");
            return None;
        }
        if let Some(at) = self.route.settles_at {
            if self.time >= at {
                self.arrive();
            }
            return None;
        }
        if player.dead || player.frozen || player.freeze_state != 0 {
            return Some(RouteControl::Hover);
        }
        if let Some(from) = self.route.hops_from {
            // A packet sent since the plan can have moved the start.
            if from != player.server_position().unwrap_or(from) {
                self.plan_route(connection);
                return Some(RouteControl::Hover);
            }
            let hops = std::mem::take(&mut self.route.flight.points);
            if let Some(blink) = self.blink_step(player, now, profile, from, hops) {
                Self::send_blink(connection, blink);
            }
            return None;
        }
        let terrain = pathfind::Terrain { world, items, user: player.user_id, size: player.size, avoid_hazards };
        let free = |p| noclip || terrain.free(p);
        let flight = &self.route.flight;
        let clear = !flight.displaced(player.position) && flight.points.iter().all(|&point| free(point));
        let start = player.server_position().unwrap_or(player.position);
        let instant = clear && noclip && self.on(Flag::InstantPathfinder);
        if instant && let Some(hops) = pathfind::blink_hops(start, &flight.points) {
            if let Some(blink) = self.blink_step(player, now, profile, start, hops) {
                Self::send_blink(connection, blink);
            }
            return None;
        }
        match self.route.flight.tick(self.time, gap, player.position, free) {
            pathfind::Hop::Wait => {}
            pathfind::Hop::To(next) => {
                let side = next[0] - player.position[0];
                if side.abs() > 1. {
                    player.facing_left = side < 0.;
                }
                if player.correct(next).is_ok() {
                    player.send_now();
                    let tile = pathfind::key(next, player.size);
                    session.note(format_args!("flight step tile={tile:?} to={next:?}"));
                }
            }
            pathfind::Hop::Displaced | pathfind::Hop::Blocked => {
                if !self.replan(connection) {
                    return None;
                }
            }
            pathfind::Hop::Arrived => self.arrive(),
        }
        Some(RouteControl::Hover)
    }

    /// Sends an instant flight and logs its hops.
    fn send_blink(connection: &mut Connection, blink: Blink) {
        Self::log_hops(connection, blink.start, blink.size, &blink.hops);
        connection.send_raw_many(blink.packets, false);
    }

    fn log_hops(connection: &mut Connection, mut from: [f32; 2], size: [f32; 2], hops: &[[f32; 2]]) {
        let count = hops.len();
        for (i, &to) in hops.iter().enumerate() {
            let (tile, far) = (pathfind::key(to, size), (to[0] - from[0]).hypot(to[1] - from[1]));
            let line = format_args!("flight hop {}/{count} tile={tile:?} to={to:?} distance={far:.0}", i + 1);
            connection.session.note(line);
            from = to;
        }
    }

    /// The movement packets for `hops`, turning the avatar the way it goes.
    fn hop_packets(player: &mut Player, now: Duration, hops: &[[f32; 2]], profile: ProtocolVersion) -> Vec<Vec<u8>> {
        let mut previous = player.position;
        let mut packets = Vec::with_capacity(hops.len());
        for &hop in hops {
            let side = hop[0] - previous[0];
            if side.abs() > 1. {
                player.facing_left = side < 0.;
            }
            packets.extend(player.blink_packet(now, hop, profile));
            previous = hop;
        }
        packets
    }

    /// Flies to the drops in a tile, picks them up and flies back to the same position, all sent
    /// at once. Without a way back the avatar stays there. Returns how many pickups were sent
    /// and whether the avatar came back.
    fn grab(&mut self, connection: &mut Connection, tile: [i32; 2]) -> Result<(usize, bool), String> {
        self.follow = None;
        self.cancel_route();
        let (now, profile) = (connection.clock(), connection.session.profile);
        let session = &mut connection.session;
        let ready = session.world.as_ref().zip(session.items.as_ref()).zip(session.avatars.local());
        let ((world, _), player) = ready.ok_or("You are not in a world yet.")?;
        let in_tile = |o: &&crate::world::WorldObject| [o.x, o.y].map(|v| ((v + 8.) / 32.).floor() as i32) == tile;
        let drops: Vec<u32> = world.objects.iter().filter(in_tile).take(16).map(|o| o.uid).collect();
        if drops.is_empty() {
            return Err("Nothing is dropped in that tile.".into());
        }
        let (size, home) = (player.size, player.position);
        let start = player.server_position().unwrap_or(home);
        // The quick check comes first: planning takes much longer.
        let drops = session.collectable_from(pathfind::centre(tile, size), &drops)?;
        if drops.is_empty() {
            return Err("You cannot pick that up now.".into());
        }
        let ready = session.world.as_ref().zip(session.items.as_ref()).zip(session.avatars.local());
        let ((world, items), player) = ready.ok_or("You are not in a world yet.")?;
        let avoid_hazards = !self.on(Flag::GodMode);
        let terrain = pathfind::Terrain { world, items, user: player.user_id, size, avoid_hazards };
        let trip = blink::round_trip(&terrain, start, home, tile)?;
        let landing = *trip.there.last().ok_or("No route to that tile.")?;

        let player = session.avatars.local_mut().ok_or("no local avatar")?;
        let there = Self::hop_packets(player, now, &trip.there, profile);
        player.correct(landing)?;
        session.collect_after(there, &drops)?;
        let player = session.avatars.local_mut().ok_or("no local avatar")?;
        let mut back = Vec::new();
        if let Some(hops) = &trip.back {
            back = Self::hop_packets(player, now, hops, profile);
            player.correct(home)?;
        }
        let count = drops.len();
        Self::log_hops(connection, start, size, &trip.there);
        connection.session.note(format_args!("grab tile={tile:?} pickups={count}"));
        Self::log_hops(connection, landing, size, trip.back.as_deref().unwrap_or_default());
        connection.send_raw_many(back, false);
        let returned = trip.back.is_some();
        self.say(if returned { "Grabbed and came back." } else { "Grabbed; there is no way back." });
        Ok((count, returned))
    }

    /// Moves the avatar to the last of `hops`, which start where the server has it.
    fn blink_step(
        &mut self,
        player: &mut Player,
        now: Duration,
        profile: ProtocolVersion,
        start: [f32; 2],
        hops: Vec<[f32; 2]>,
    ) -> Option<Blink> {
        let end = *hops.last()?;
        let packets = Self::hop_packets(player, now, &hops, profile);
        player.correct(end).ok()?;
        self.route.flight.points.clear();
        self.route.settles_at = Some(self.time + if self.route.no_wait { 0. } else { BLINK_SETTLE });
        Some(Blink { start, size: player.size, hops, packets })
    }

    fn route_step(&mut self, connection: &mut Connection, dt: f32) -> Option<RouteControl> {
        if self.route.mode == PathMode::Fly {
            return self.fly_step(connection);
        }
        let session = &connection.session;
        let (world, items) = session.world.as_ref().zip(session.items.as_ref())?;
        match self.route.walk.as_mut()?.stride(session.avatars.local()?, world, items, dt, self.frame) {
            walk::Stride::Run(script) => return Some(RouteControl::Walk(script)),
            walk::Stride::Arrived if !self.route.aside => self.arrive(),
            walk::Stride::Arrived | walk::Stride::Closest => {
                self.say("As close as possible.");
                self.end_route("closest");
            }
            walk::Stride::Failed(reason) => {
                self.end_route(reason.clone());
                self.say(reason);
            }
        }
        None
    }

    // ---- drawing -------------------------------------------------------------------

    /// The world as the overlays want it drawn: layers and weather may be hidden.
    pub fn view_world<'a>(&self, world: &'a World) -> Cow<'a, World> {
        let (fg, bg, weather) = (
            self.settings.on(Flag::HideForeground),
            self.settings.on(Flag::HideBackground),
            self.settings.on(Flag::HideWeather),
        );
        if !(fg || bg || weather) {
            return Cow::Borrowed(world);
        }
        let mut copy = world.clone();
        for tile in &mut copy.tiles {
            if fg {
                tile.foreground = 0;
                tile.extra = None;
            }
            if bg {
                tile.background = 0;
            }
        }
        if weather {
            if let Some(s) = &mut copy.serialization {
                s.base_weather = 0;
                s.current_weather = 0;
            }
            if let Some(env) = &mut copy.environment {
                env.fields[0] = 0;
                env.fields[2] = 0;
            }
        }
        Cow::Owned(copy)
    }

    pub fn draw_world(&mut self, c: &mut Canvas, res: &Resources, connection: &Connection, camera: Camera) {
        let session = &connection.session;
        let (Some(world), Some(items)) = (session.world.as_ref(), session.items.as_ref()) else { return };
        let corrections: Vec<_> = session.corrections.iter().copied().collect();
        let trace = self.trace_play.as_ref().map(|p| (p.ghost, p.diff));
        let key = self.world_key();
        let waypoints = self.settings.waypoints.get(&key).cloned().unwrap_or_default();
        let marks = overlay::Marks {
            route: &self.route.flight.points,
            walk: self.route.walk.as_ref().map_or(&[], |walk| walk.ahead()),
            target: self.route.target,
            corrections: &corrections,
            found: &self.found,
            area: self.auto.area,
            ghost: trace,
            waypoints: &waypoints,
        };
        let cursor = if self.open && self.cursor.is_some_and(|p| self.widget_at(p).is_some()) { None } else { self.cursor };
        overlay::draw(c, res, &self.settings, world, items, &session.avatars, camera, connection.clock(), cursor, &marks);
    }

    fn active_list(&self) -> Vec<&'static str> {
        let mut active = Vec::new();
        for (flag, name) in [
            (Flag::Fly, "Fly"),
            (Flag::Noclip, "Noclip"),
            (Flag::GodMode, "God"),
            (Flag::AntiKnockback, "Anti-knockback"),
            (Flag::AntiBumpers, "Anti-bumper"),
            (Flag::AntiSprings, "Anti-spring"),
            (Flag::InfiniteJumps, "Air jumps"),
            (Flag::IgnoreFreeze, "Anti-freeze"),
            (Flag::AutoHarvest, "Auto-harvest"),
            (Flag::AutoFarm, "Auto-farm"),
            (Flag::Freecam, "Freecam"),
        ] {
            if self.on(flag) {
                active.push(name);
            }
        }
        if self.settings.tuning != Default::default() || self.settings.interaction != Default::default() {
            active.push("Physics");
        }
        if self.settings.air_jumps > 0. && !self.settings.on(Flag::InfiniteJumps) {
            active.push("Air jumps");
        }
        if self.settings.time_scale != 1. {
            active.push("Time");
        }
        if [Flag::IgnoreWater, Flag::IgnoreSlippery, Flag::IgnoreSticky, Flag::IgnoreConveyors, Flag::IgnoreReversed]
            .iter()
            .any(|f| self.settings.on(*f))
        {
            active.push("Surfaces");
        }
        if !self.settings.link.is_clear() {
            active.push("Lag sim");
        }
        if let Some(follow) = &self.follow {
            active.push(if follow.head { "Head walk" } else { "Follow" });
        }
        if self.route.active() {
            active.push("Route");
        }
        if self.paused {
            active.push("PAUSED");
        }
        if self.recorder.recording() {
            active.push("REC");
        }
        if self.recorder.playing() {
            active.push("PLAY");
        }
        active
    }

    /// The panel, the active-mods badge and the status line, drawn last.
    pub fn draw_panel(&mut self, c: &mut Canvas, res: &Resources, connection: Option<&Connection>, in_world: bool) {
        let active = self.active_list();
        if in_world && !active.is_empty() {
            let text = format!("MODS: {}", active.join(", "));
            let (f, s) = res.font(ui::FONT);
            let w = f.text_width(&text, s);
            let x = (c.width as f32 - w) * 0.5;
            c.rect(Rect { x: x - 8., y: 4., w: w + 16., h: 22. }, [60, 10, 10, 200]);
            c.label(res, &text, x, 7., ui::FONT, ui::WARN, true);
        }
        if self.time < self.status_until && !self.status.is_empty() && (in_world || self.open) {
            let (f, s) = res.font(ui::FONT);
            let w = f.text_width(&self.status, s);
            let x = (c.width as f32 - w) * 0.5;
            let y = c.height as f32 - 120.;
            c.rect(Rect { x: x - 8., y: y - 3., w: w + 16., h: 22. }, [10, 14, 22, 220]);
            c.label(res, &self.status, x, y, ui::FONT, ui::TEXT, true);
        }
        self.hits.clear();
        if !self.open {
            return;
        }
        // The wanted place and size stay in the settings; a small window only limits what is shown.
        self.screen = [c.width as f32, c.height as f32];
        let ([want_x, want_y], [want_w, want_h]) = (self.settings.panel, self.settings.panel_size);
        let collapsed = self.settings.panel_collapsed;
        let y = want_y.min(self.screen[1] - 60.).max(0.);
        let w = want_w.min(self.screen[0] - 8.).max(ui::MIN_SIZE[0]);
        let h = if collapsed { ui::BAR } else { want_h.min(self.screen[1] - y - 8.).max(ui::MIN_SIZE[1]) };
        let panel = Rect { x: want_x.min(self.screen[0] - w).max(0.), y, w, h };
        self.rect = panel;
        let mut hits = std::mem::take(&mut self.hits);
        let title = "Admin menu";
        let Some(body) = ui::frame(c, res, &mut hits, panel, collapsed, self.tab, self.hover, title) else {
            self.hits = hits;
            return;
        };
        let i = self.tab.index();
        let previous_clip = c.clip;
        c.clip = Some(body);
        let mut p = ui::Painter::new(c, res, &mut hits, body, self.scroll[i], self.hover, &self.sections[i]);
        self.draw_tab(&mut p, connection);
        let (sections, height) = p.finish();
        self.sections[i] = sections;
        c.clip = previous_clip;
        self.content[i] = (height - body.h + 10.).max(0.);
        self.scroll[i] = self.scroll[i].min(self.content[i]);
        if self.content[i] > 0. {
            let track = body.h;
            let thumb = (body.h / (height + 1.) * track).clamp(20., track);
            let y = body.y + self.scroll[i] / self.content[i] * (track - thumb);
            let lit = self.hover == Some(Widget::ScrollBar) || self.drag_scroll.is_some();
            let bar = Rect { x: body.x + body.w + 2., y, w: 5., h: thumb };
            c.rect(bar, if lit { ui::ACCENT } else { [120, 150, 200, 180] });
            self.scroll_track = [body.y, track, thumb];
            hits.push(ui::Hit { rect: Rect { x: body.x + body.w, y: body.y, w: 7., h: track }, widget: Widget::ScrollBar });
        }
        ui::resize_handles(c, &mut hits, panel, self.hover);
        self.hits = hits;
    }

    fn draw_tab(&mut self, p: &mut ui::Painter, connection: Option<&Connection>) {
        let blink = (self.time * 2.) as i32 % 2 == 0;
        let toggles = |s: &Self, p: &mut ui::Painter, flags: &[Flag]| {
            for flag in flags {
                p.toggle(*flag, s.settings.on(*flag));
            }
        };
        let session = connection.map(|c| &c.session);
        let local = session.and_then(|s| s.avatars.local());
        match self.tab {
            Tab::Movement => {
                p.heading("Movement");
                toggles(self, p, &[Flag::Fly]);
                p.slider(Knob::FlySpeed, self.settings.fly_speed, 400.);
                toggles(self, p, &[Flag::Noclip, Flag::InfiniteJumps]);
                p.slider(Knob::AirJumps, self.settings.air_jumps, 0.);
                toggles(self, p, &[Flag::Freecam]);
                p.slider(Knob::FreecamSpeed, self.settings.freecam_speed, 900.);
                p.heading("Ignore surfaces");
                toggles(
                    self,
                    p,
                    &[Flag::IgnoreWater, Flag::IgnoreSlippery, Flag::IgnoreSticky, Flag::IgnoreConveyors, Flag::IgnoreReversed, Flag::IgnoreFreeze],
                );
                p.heading("Teleport  (Shift+click a tile)");
                p.field(FieldId::Teleport, &self.field(FieldId::Teleport), "tile x y, Enter to go", self.focus == Some(FieldId::Teleport), blink);
                p.buttons(&[(Cmd::TeleportField, "Go"), (Cmd::TeleportDoor, "Main door")]);
                p.heading("Pathfinder  (Ctrl+click a tile)");
                let mode = match self.settings.path_mode {
                    PathMode::Fly => "Mode: fly (block by block)",
                    PathMode::Walk => "Mode: walk and jump",
                };
                p.buttons(&[(Cmd::CyclePathMode, mode), (Cmd::CancelRoute, "Cancel route")]);
                p.slider(Knob::PathStep, self.settings.path_step_ms, 200.);
                toggles(self, p, &[Flag::InstantPathfinder]);
                if let Some(t) = self.route.target {
                    let state = match &self.route.walk {
                        Some(walk) => match (walk.looked(), walk.progress()) {
                            (Some(places), _) => format!("planning ({places} places looked at)"),
                            (None, [done, all]) => format!("{done:.0} of {all:.0} s"),
                        },
                        None => format!("{} blocks left", self.route.flight.points.len()),
                    };
                    p.line(&format!("Route to {},{}: {state}", t[0], t[1]), ui::ON);
                }
                if let Some(s) = session {
                    p.heading("Players");
                    if let Some(follow) = &self.follow {
                        let locked = s.mirror.as_ref().is_some_and(|m| m.locked);
                        let what = if follow.head { "Head walk" } else { "Following" };
                        let state = if locked { "in sync" } else { "getting there" };
                        let color = if locked { ui::ON } else { ui::WARN };
                        p.item(&format!("{what}: {} ({state})", follow.name), color, &[(Cmd::StopFollow, "Stop")]);
                    }
                    for (id, player) in &s.avatars.actors {
                        if player.local {
                            continue;
                        }
                        let k = pathfind::key(player.position, player.size);
                        p.item(
                            &format!("{} ({},{}){}", player.name, k[0], k[1], if player.invisible { " invisible" } else { "" }),
                            ui::TEXT,
                            &[
                                (Cmd::TeleportPlayer(*id), "TP"),
                                (Cmd::RoutePlayer(*id), "Route"),
                                (Cmd::FollowPlayer(*id, false), "Follow"),
                                (Cmd::FollowPlayer(*id, true), "Head walk"),
                            ],
                        );
                    }
                }
                p.heading("Waypoints (this world)");
                p.field(FieldId::WaypointName, &self.field(FieldId::WaypointName), "name, Enter saves here", self.focus == Some(FieldId::WaypointName), blink);
                p.buttons(&[(Cmd::SaveWaypoint, "Save current spot")]);
                let key = self.world_key();
                for (i, wp) in self.settings.waypoints.get(&key).cloned().unwrap_or_default().iter().enumerate() {
                    let k = pathfind::key(wp.position, local.map_or([20., 30.], |l| l.size));
                    p.item(
                        &format!("{} ({},{})", wp.name, k[0], k[1]),
                        ui::TEXT,
                        &[(Cmd::GotoWaypoint(i), "TP"), (Cmd::RouteWaypoint(i), "Route"), (Cmd::DeleteWaypoint(i), "X")],
                    );
                }
            }
            Tab::Combat => {
                p.heading("Damage");
                toggles(self, p, &[Flag::GodMode]);
                p.line("Server kills still apply: the server decides those.", ui::DIM);
                toggles(self, p, &[Flag::AntiKnockback]);
                p.toggle(Flag::ReportHurt, self.settings.on(Flag::ReportHurt));
                p.heading("Anti-bounce");
                toggles(self, p, &[Flag::AntiBumpers, Flag::AntiSprings]);
            }
            Tab::Physics => {
                p.heading("Movement constants");
                p.buttons(&[(Cmd::ResetPhysics, "Reset all to native")]);
                for knob in Knob::PHYSICS {
                    let value = self.settings.knob(knob);
                    p.slider(knob, value, ModSettings::default_knob(knob));
                }
                p.line("Ranges count blocks beyond your hitbox: punch for the fist,", ui::DIM);
                p.line("build for placing, wrench and other items (native 2).", ui::DIM);
                p.line("Pickup radius: extra margin for collecting dropped items.", ui::DIM);
                if let (Some(s), Some(l)) = (session, local) {
                    p.heading("Live state");
                    if let Some(v) = s.parameter_blocks.get(&l.net_id) {
                        p.line(&format!("Server block: accel {} speed {} swim {} gravity {}", v[1], v[3], v[0], v[4]), ui::TEXT);
                    } else {
                        p.line("No character-state block yet (native defaults).", ui::DIM);
                    }
                    let names = [(0, 0, "ghost"), (0, 1, "double jump"), (0, 9, "hurt immune"), (0, 10, "death immune"), (0, 11, "no control"), (0, 16, "no glide"), (1, 11, "reversed"), (1, 18, "glide")];
                    let set: Vec<&str> = names.iter().filter(|(w, b, _)| l.state[*w] & (1 << b) != 0).map(|n| n.2).collect();
                    p.line(&format!("State {:#x} / {:#x}  {}", l.state[0], l.state[1], set.join(", ")), ui::TEXT);
                    p.line(
                        &format!(
                            "pos {:.1},{:.1}  v {:.1},{:.1}  {}{}",
                            l.position[0],
                            l.position[1],
                            l.velocity[0],
                            l.velocity[1],
                            if l.grounded { "grounded" } else { "airborne" },
                            if l.frozen { "  frozen" } else { "" }
                        ),
                        ui::TEXT,
                    );
                }
            }
            Tab::Vision => {
                p.heading("Overlays");
                toggles(
                    self,
                    p,
                    &[Flag::Inspector, Flag::CollisionView, Flag::HazardView, Flag::PlayerInfo, Flag::ItemInfo, Flag::EditRights, Flag::Grid, Flag::Minimap, Flag::PathView, Flag::DesyncView],
                );
                p.heading("Layers");
                toggles(self, p, &[Flag::HideForeground, Flag::HideBackground, Flag::HideWeather]);
            }
            Tab::Auto => {
                p.heading("Harvest");
                toggles(self, p, &[Flag::AutoHarvest]);
                if let (Some(s), Some(c)) = (session, connection)
                    && let (Some(w), Some(items)) = (&s.world, &s.items)
                {
                    p.line(&format!("{} ready trees in this world.", automation::ready_trees(w, items, c.clock()).len()), ui::DIM);
                }
                p.heading("Farm  (Alt+drag to mark the area)");
                let mode = match self.settings.farm_mode {
                    FarmMode::Break => "Mode: break",
                    FarmMode::Place => "Mode: place selected item",
                    FarmMode::Plant => "Mode: plant selected seed",
                    FarmMode::Cycle => "Mode: full cycle",
                };
                p.buttons(&[(Cmd::CycleFarmMode, mode), (Cmd::ClearFarmArea, "Clear area")]);
                toggles(self, p, &[Flag::AutoFarm, Flag::FarmMove]);
                if let Some([a, b, c2, d]) = self.auto.area {
                    p.line(&format!("Area {a},{b} to {c2},{d}"), ui::TEXT);
                }
                if self.settings.farm_mode == FarmMode::Cycle {
                    p.buttons(&[(Cmd::FarmSelected, "Farm selected item"), (Cmd::FarmAnySelected, "Choose at start")]);
                    let crop = self.settings.farm_crop.or(self.auto.cycle.crop.map(|crop| crop.block));
                    let crop = match (crop, session.and_then(|s| s.items.as_ref())) {
                        (Some(id), Some(items)) => format!("Crop: {} and its seed", overlay::item_name(items, id)),
                        _ => "Crop: the block or seed selected at the start".into(),
                    };
                    p.line(&crop, ui::TEXT);
                    p.slider(Knob::KeepSeeds, self.settings.keep_seeds, 0.);
                    for text in [
                        "Harvests, collects, places, breaks and replants by itself.",
                        "Every free tile above solid ground in the area is used for",
                        "blocks first, then for a tree. Other blocks and trees stay.",
                        "Seeds kept back are planted only when nothing is growing.",
                        "Moving yourself pauses it; it goes on 3 seconds after.",
                    ] {
                        p.line(text, ui::DIM);
                    }
                    let n = self.auto.cycle.counts();
                    p.line(
                        &format!("{} harvested, {} broken, {} planted, {} collected", n.harvested, n.broken, n.planted, n.collected),
                        ui::TEXT,
                    );
                }
                if !self.auto.status.is_empty() {
                    p.line(&self.auto.status.clone(), ui::ON);
                }
                p.heading("Action recorder");
                let rec = if self.recorder.recording() { "Stop recording" } else { "Record" };
                let play = if self.recorder.playing() { "Stop playback" } else { "Play" };
                p.buttons(&[(Cmd::Record, rec), (Cmd::Play, play), (Cmd::SaveRecording, "Save"), (Cmd::LoadRecording, "Load")]);
                toggles(self, p, &[Flag::RecordLoop]);
                p.line(
                    &format!(
                        "{} actions, {:.1}s. Records moves, punches, builds, doors and chat.",
                        self.recorder.recording.actions.len(),
                        self.recorder.recording.duration()
                    ),
                    ui::DIM,
                );
                if let (Some(c), Some((t, total))) = (connection, connection.and_then(|c| self.recorder.progress(c.clock()))) {
                    let _ = c;
                    p.line(&format!("{t:.1}s / {total:.1}s"), ui::ON);
                }
                if !self.recorder.status.is_empty() {
                    p.line(&self.recorder.status.clone(), ui::TEXT);
                }
                p.heading("Tile search");
                p.field(FieldId::Search, &self.field(FieldId::Search), "item name or ID, Enter", self.focus == Some(FieldId::Search), blink);
                p.buttons(&[(Cmd::Search, "Find"), (Cmd::SearchClear, "Clear")]);
                if let Some(s) = session
                    && let (Some(w), Some(items)) = (&s.world, &s.items)
                {
                    for (i, t) in self.found.iter().enumerate().take(200) {
                        let tile = &w.tiles[(t[1] * w.width as i32 + t[0]) as usize];
                        let id = if tile.foreground != 0 { tile.foreground } else { tile.background };
                        p.item(
                            &format!("{},{}  {}", t[0], t[1], overlay::item_name(items, id)),
                            ui::TEXT,
                            &[(Cmd::SearchGo(i), "TP"), (Cmd::SearchRoute(i), "Route")],
                        );
                    }
                    if self.found.len() > 200 {
                        p.line(&format!("... {} more highlighted on the map", self.found.len() - 200), ui::DIM);
                    }
                }
            }
            Tab::Network => {
                p.heading("Packets");
                toggles(self, p, &[Flag::CaptureTraffic, Flag::HideMovement]);
                p.field(FieldId::Filter, &self.field(FieldId::Filter), "filter", self.focus == Some(FieldId::Filter), blink);
                let pause = if self.traffic_paused.is_some() { "Resume" } else { "Pause" };
                p.buttons(&[(Cmd::TrafficPause, pause), (Cmd::TrafficClear, "Clear"), (Cmd::TrafficExport, "Export"), (Cmd::TrafficScroll(-20), "Newer"), (Cmd::TrafficScroll(20), "Older")]);
                if let Some(c) = connection {
                    let lines = match &self.traffic_paused {
                        Some(lines) => lines.clone(),
                        None => self.traffic_lines(c),
                    };
                    let total = c.traffic.as_ref().map_or(0, |t| t.total);
                    p.line(&format!("{} shown, {total} captured. Credentials are redacted.", lines.len()), ui::DIM);
                    self.traffic_scroll = self.traffic_scroll.min(lines.len().saturating_sub(1));
                    for line in lines.iter().skip(self.traffic_scroll).take(40) {
                        let color = if line.contains(" OUT ") { ui::ACCENT } else if line.contains(" FAKE ") { ui::WARN } else { ui::TEXT };
                        p.line(line, color);
                    }
                }
                p.heading("Send raw packet");
                p.line(netdebug::RAW_HELP, ui::DIM);
                p.field(FieldId::Raw, &self.field(FieldId::Raw), "command, Enter sends", self.focus == Some(FieldId::Raw), blink);
                p.buttons(&[(Cmd::SendRaw, "Send")]);
                p.heading("Password Door guesser");
                p.line("Open a Password Door, then set a range and start. Reopens the door and submits each number in turn.", ui::DIM);
                p.field(FieldId::PasswordFrom, &self.field(FieldId::PasswordFrom), "min (1)", self.focus == Some(FieldId::PasswordFrom), blink);
                p.field(FieldId::PasswordTo, &self.field(FieldId::PasswordTo), "max (9999)", self.focus == Some(FieldId::PasswordTo), blink);
                p.slider(Knob::GuessRate, self.settings.guess_rate, 0.3);
                p.buttons(&[(Cmd::PasswordToggle, if self.password.active { "Stop" } else { "Start" })]);
                if !self.password.status.is_empty() {
                    p.line(&self.password.status.clone(), if self.password.active { ui::ON } else { ui::TEXT });
                }
                p.heading("Inject fake incoming packet (local only)");
                p.line(netdebug::INJECT_HELP, ui::DIM);
                p.field(FieldId::Inject, &self.field(FieldId::Inject), "e.g. call OnConsoleMessage \"hi\"", self.focus == Some(FieldId::Inject), blink);
                p.buttons(&[(Cmd::Inject, "Inject")]);
                p.heading("Simulated bad network");
                p.slider(Knob::Latency, self.settings.link.latency_ms as f32, 0.);
                p.slider(Knob::Jitter, self.settings.link.jitter_ms as f32, 0.);
                p.slider(Knob::Loss, self.settings.link.loss_percent, 0.);
                p.heading("Desync (server position corrections)");
                toggles(self, p, &[Flag::DesyncView]);
                p.buttons(&[(Cmd::CorrectionsClear, "Clear")]);
                if let Some(s) = session {
                    let count = s.corrections.len();
                    let worst = s.corrections.iter().map(|k| k.distance()).fold(0., f32::max);
                    p.line(&format!("{count} corrections, largest {worst:.1}px"), ui::TEXT);
                    for k in s.corrections.iter().rev().take(12) {
                        p.line(
                            &format!("{:>8.2}s  {:.0},{:.0} -> {:.0},{:.0}  ({:.1}px)", k.at.as_secs_f32(), k.from[0], k.from[1], k.to[0], k.to[1], k.distance()),
                            ui::DIM,
                        );
                    }
                }
            }
            Tab::Debug => {
                p.heading("Time");
                p.slider(Knob::TimeScale, self.settings.time_scale, 1.);
                let pause = if self.paused { "Resume" } else { "Pause" };
                p.buttons(&[(Cmd::Pause, pause), (Cmd::StepOnce, "Step one update")]);
                p.heading("Native trace overlay");
                p.field(FieldId::TracePath, &self.field(FieldId::TracePath), &self.settings.trace_path.clone(), self.focus == Some(FieldId::TracePath), blink);
                p.buttons(&[(Cmd::TraceLoad, "Load"), (Cmd::TraceCycle(-1), "<"), (Cmd::TraceCycle(1), ">"), (Cmd::TraceGhost, "Ghost"), (Cmd::TraceDrive, "Drive inputs"), (Cmd::TraceStop, "Stop")]);
                if let Some(trace) = self.traces.get(self.trace_index) {
                    p.line(&format!("Trace {}/{}: {} ({} updates)", self.trace_index + 1, self.traces.len(), trace.name, trace.rows.len()), ui::TEXT);
                    p.line("Matches only in a world laid out like the trace's fixture.", ui::DIM);
                }
                if let Some(play) = &self.trace_play {
                    p.line(&format!("update {}  difference {:.2}px  max {:.2}px", play.row, play.diff, play.max_diff), ui::ON);
                }
                p.heading("World");
                if let Some(s) = session
                    && let (Some(w), Some(items)) = (&s.world, &s.items)
                {
                    p.line(
                        &format!("{} {}x{}  {} objects  {} players", String::from_utf8_lossy(&w.name), w.width, w.height, w.objects.len(), s.avatars.actors.len()),
                        ui::TEXT,
                    );
                    let mut counts = std::collections::BTreeMap::<u16, usize>::new();
                    for t in &w.tiles {
                        for id in [t.foreground, t.background] {
                            if id != 0 {
                                *counts.entry(id).or_default() += 1;
                            }
                        }
                    }
                    let mut counts: Vec<_> = counts.into_iter().collect();
                    counts.sort_by(|a, b| b.1.cmp(&a.1));
                    for (id, n) in counts.iter().take(12) {
                        p.line(&format!("{n:>6}  {} ({id})", overlay::item_name(items, *id)), ui::DIM);
                    }
                }
                p.buttons(&[(Cmd::WorldDump, "Dump world to JSON")]);
                p.heading("Key bindings");
                for bind in Bind::ALL {
                    p.bind_row(bind, self.settings.bind(bind), self.capture_bind == Some(bind));
                }
                p.heading("Presets");
                p.buttons(&[(Cmd::PresetSave(1), "Save 1"), (Cmd::PresetSave(2), "Save 2"), (Cmd::PresetSave(3), "Save 3")]);
                p.buttons(&[(Cmd::PresetLoad(1), "Load 1"), (Cmd::PresetLoad(2), "Load 2"), (Cmd::PresetLoad(3), "Load 3"), (Cmd::ResetAll, "Reset everything")]);
                p.line(&format!("Settings file: {}", settings_path(None).display()), ui::DIM);
            }
            #[cfg(feature = "lua")]
            Tab::Lua => {
                p.heading("Scripts");
                if self.lua.rows.is_empty() {
                    p.line("No scripts yet. Put .lua or .luau files in the scripts folder.", ui::DIM);
                }
                for (i, row) in self.lua.rows.iter().enumerate() {
                    let color = match (row.running, row.failed) {
                        (true, _) => ui::ON,
                        (_, true) => ui::BAD,
                        _ => ui::TEXT,
                    };
                    let auto = if self.settings.lua_autorun.contains(&row.file) { "Auto: on" } else { "Auto: off" };
                    let run = if row.running { "Stop" } else { "Run" };
                    p.item(&row.file, color, &[(Cmd::LuaToggle(i), run), (Cmd::LuaEdit(i), "Edit"), (Cmd::LuaAuto(i), auto)]);
                }
                p.buttons(&[(Cmd::LuaNew, "New script"), (Cmd::LuaEditor, "Editor"), (Cmd::LuaStopAll, "Stop all"), (Cmd::LuaFolder, "Open folder"), (Cmd::LuaClear, "Clear log")]);
                p.heading("Console");
                p.field(FieldId::LuaLine, &self.field(FieldId::LuaLine), "one line of Lua, Enter to run", self.focus == Some(FieldId::LuaLine), blink);
                p.heading("Log (newest first)");
                for line in self.lua.log.iter().rev().take(200) {
                    p.line(&line.text, if line.error { ui::BAD } else { ui::TEXT });
                }
            }
        }
        p.gap(8.);
    }
}

enum RouteControl {
    /// Stay in the air; `fly_step` moves the avatar.
    Hover,
    Walk(Script),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_menu_leaves_native_controls() {
        let mut menu = ModMenu::default();
        assert!(menu.controls().is_native());
        menu.settings.set(Flag::GodMode, true);
        menu.settings.set(Flag::Fly, true);
        let c = menu.controls();
        assert!(!c.contact.lethal && c.fly == Some(400.));
        menu.settings.set(Flag::GodMode, false);
        menu.settings.set(Flag::Fly, false);
        assert!(menu.controls().is_native(), "turning everything off restores native controls");
    }

    #[test]
    fn knobs_round_trip_and_clamp() {
        let mut s = ModSettings::default();
        for knob in
            Knob::PHYSICS.into_iter().chain([Knob::FlySpeed, Knob::Latency, Knob::Jitter, Knob::Loss, Knob::TimeScale, Knob::GuessRate, Knob::KeepSeeds])
        {
            let spec = knob.spec();
            s.set_knob(knob, spec.max + 1000.);
            assert_eq!(s.knob(knob), spec.max, "{knob:?}");
            s.set_knob(knob, ModSettings::default_knob(knob));
        }
        assert_eq!(s.tuning, Default::default());
    }

    #[test]
    fn settings_survive_json() {
        let mut s = ModSettings::default();
        s.set(Flag::Noclip, true);
        s.tuning.jump_speed = 900.;
        s.waypoints.insert("START".into(), vec![Waypoint { name: "a".into(), position: [1., 2.] }]);
        let back: ModSettings = serde_json::from_slice(&serde_json::to_vec(&s).unwrap()).unwrap();
        assert!(back.on(Flag::Noclip));
        assert_eq!(back.tuning.jump_speed, 900.);
        assert_eq!(back.waypoints["START"][0].position, [1., 2.]);
    }
}

#[cfg(test)]
mod render_tests {
    use super::*;

    /// Renders every tab with the original fonts when `GT_ASSETS` names the game folder.
    #[test]
    #[ignore = "needs original assets: set GT_ASSETS and GT_PANEL_OUT"]
    fn panel_tabs_render() {
        let assets = std::env::var("GT_ASSETS").unwrap();
        let out = PathBuf::from(std::env::var("GT_PANEL_OUT").unwrap());
        let res = Resources::load(std::path::Path::new(&assets)).unwrap();
        let mut menu = ModMenu::load();
        menu.settings = ModSettings::default();
        menu.open = true;
        #[cfg(feature = "lua")]
        {
            let row = |file: &str, running, failed| lua::Row { file: file.into(), running, failed };
            menu.lua.rows = vec![row("example_walk.luau", true, false), row("farm.luau", false, true), row("tour.luau", false, false)];
            menu.lua.log = vec![
                lua::Line { text: "[example_walk.luau] Walk to 12 20 done".into(), error: false },
                lua::Line { text: "[farm.luau] farm.luau:3: attempt to index nil".into(), error: true },
            ];
        }
        for (name, size) in [("", [480., 720.]), ("-wide", [1000., 600.]), ("-narrow", [270., 500.])] {
            menu.settings.panel_size = size;
            for (i, tab) in Tab::ALL.into_iter().enumerate() {
                menu.tab = tab;
                let mut canvas = Canvas::new(1280, 900);
                // The second frame has the section heights that decide the columns.
                for _ in 0..2 {
                    canvas.rect(Rect { x: 0., y: 0., w: 1280., h: 900. }, [60, 110, 160, 255]);
                    menu.draw_panel(&mut canvas, &res, None, true);
                }
                canvas.write_png(&out.join(format!("panel-{i}-{tab:?}{name}.png"))).unwrap();
            }
        }
    }
}
