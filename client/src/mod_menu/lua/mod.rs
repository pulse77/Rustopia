//! Lua script executor. Scripts are Luau files in `<data folder>/scripts`; each runs in
//! its own sandboxed VM (vm.rs) and reaches the game only through [`Host`], which the
//! runtime implements with the shared commands in `runtime/commands.rs`.
pub mod editor;
pub mod editor_view;
mod events;
mod vm;

use serde_json::Value;
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::SystemTime;
use vm::Vm;

pub use events::Event;

/// Commands that only read. They work on any server.
const READS: &[&str] = &[
    "status", "net_status", "console", "inventory", "player", "players", "tiles", "find_tiles",
    "ready_trees", "objects", "can_edit", "item", "find_items", "dialog", "trade", "mods",
    "route_status", "waypoints",
];

/// Commands that act on the game.
const ACTIONS: &[&str] = &[
    "move", "jump", "stop", "join", "leave", "select", "use_tile", "activate", "chat", "hud",
    "set_skin", "wrench_player", "collect", "dialog_set", "dialog_check", "dialog_click",
    "dialog_submit", "dialog_close", "net_text", "net_raw", "net_packet", "net_inject", "teleport",
    "route_start", "route_cancel", "grab", "hop", "mod_set", "knob_set", "farm", "waypoint_add",
    "waypoint_remove", "recorder",
];

/// Whether a command only reads, so the screen needs no redraw after it.
pub fn is_read(cmd: &str) -> bool {
    READS.contains(&cmd)
}

/// A script may only run a read or one of the known [`ACTIONS`].
fn script_command(cmd: &str) -> Result<(), String> {
    if is_read(cmd) || ACTIONS.contains(&cmd) {
        return Ok(());
    }
    Err(format!("unknown command {cmd}"))
}

/// The game, as scripts reach it.
pub trait Host {
    fn call(&mut self, request: &Value) -> Result<Value, String>;
    /// Undoes what a stopped script left behind.
    fn release(&mut self, undo: &Undo);
}

/// What a script changed: held movement or a route, and the values its toggles and
/// sliders had before.
#[derive(Clone, Debug, Default)]
pub struct Undo {
    pub moved: bool,
    pub flags: BTreeMap<String, bool>,
    pub settings: BTreeMap<String, f32>,
}

/// A request from the Lua tab.
#[derive(Clone, Debug, PartialEq)]
pub enum Request {
    Run(String),
    Stop(String),
    StopAll,
    Line(String),
    /// Opens a script in the program Windows has for it.
    #[cfg_attr(not(windows), allow(dead_code))]
    Edit(String),
    OpenFolder,
    ClearLog,
}

/// What the menu hands over each frame.
#[derive(Default)]
pub struct Input {
    pub requests: Vec<Request>,
    pub keys: Vec<String>,
    pub autorun: BTreeSet<String>,
}

#[derive(Clone, Debug)]
pub struct Line {
    pub text: String,
    pub error: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub file: String,
    pub running: bool,
    pub failed: bool,
}

/// The Lua tab's side: what it shows, and what it asks for.
#[derive(Default)]
pub struct Panel {
    pub rows: Vec<Row>,
    pub log: Vec<Line>,
    pub requests: Vec<Request>,
    pub keys: Vec<String>,
    pub editor: editor::Editor,
    revision: u64,
}

/// Bounded log shared by every script.
#[derive(Clone, Default)]
pub(crate) struct Log(Rc<RefCell<(VecDeque<Line>, u64)>>);

impl Log {
    const LIMIT: usize = 500;
    fn push(&self, source: &str, text: &str, error: bool) {
        let mut log = self.0.borrow_mut();
        for line in text.lines().take(12) {
            let line: String = line.chars().filter(|c| !c.is_control()).take(1000).collect();
            if log.0.len() >= Self::LIMIT {
                log.0.pop_front();
            }
            log.0.push_back(Line { text: format!("[{source}] {line}"), error });
        }
        log.1 += 1;
    }
    fn clear(&self) {
        let mut log = self.0.borrow_mut();
        log.0.clear();
        log.1 += 1;
    }
}

enum State {
    Idle,
    Running(Vm),
    Finished,
    Failed,
}

struct Entry {
    file: String,
    modified: Option<SystemTime>,
    state: State,
}

const CONSOLE: &str = "console";
const DEFINITIONS: &str = include_str!("growtopia.d.luau");
const TEMPLATE: &str = "-- See growtopia.d.luau in this folder for every function.\nprint(\"Hello\")\n";
const EXAMPLES: &[(&str, &str)] = &[
    ("example_walk.luau", include_str!("examples/example_walk.luau")),
    ("example_break_area.luau", include_str!("examples/example_break_area.luau")),
    ("example_auto_reply.luau", include_str!("examples/example_auto_reply.luau")),
    ("example_place_and_break.luau", include_str!("examples/example_place_and_break.luau")),
    ("example_harvest.luau", include_str!("examples/example_harvest.luau")),
    ("example_farm_cycle.luau", include_str!("examples/example_farm_cycle.luau")),
    ("example_collect_drops.luau", include_str!("examples/example_collect_drops.luau")),
    ("example_count_blocks.luau", include_str!("examples/example_count_blocks.luau")),
    ("example_chat_log.luau", include_str!("examples/example_chat_log.luau")),
    ("example_packet_log.luau", include_str!("examples/example_packet_log.luau")),
];

/// Every script and its VM. Lives on the main thread: a VM is not `Send`.
pub struct Scripts {
    root: PathBuf,
    entries: Vec<Entry>,
    console: Option<Vm>,
    watch: events::Watch,
    log: Log,
    next_scan: f64,
    started: bool,
}

impl Scripts {
    pub fn new(root: PathBuf) -> Self {
        Self {
            root,
            entries: Vec::new(),
            console: None,
            watch: Default::default(),
            log: Default::default(),
            next_scan: 0.,
            started: false,
        }
    }

    fn vms(&mut self) -> impl Iterator<Item = &mut Vm> {
        self.entries
            .iter_mut()
            .filter_map(|e| match &mut e.state {
                State::Running(vm) => Some(vm),
                _ => None,
            })
            .chain(self.console.as_mut())
    }

    /// The events running scripts listen to, from what changed since the last frame.
    pub fn events(
        &mut self,
        connection: Option<&mut crate::network::Connection>,
        keys: &[String],
        dt: f32,
    ) -> Vec<Event> {
        let wanted: BTreeSet<&'static str> = self.vms().flat_map(|vm| vm.wanted()).collect();
        self.watch.collect(connection, &wanted, keys, dt)
    }

    /// One frame: menu requests, changed files, then every script that is due.
    pub fn frame(&mut self, host: &mut dyn Host, input: Input, events: &[Event], now: f64) {
        if !self.started {
            self.prepare();
        }
        if now >= self.next_scan {
            self.next_scan = now + 1.;
            self.scan(host);
        }
        if !std::mem::replace(&mut self.started, true) {
            for file in &input.autorun {
                self.start(file, host);
            }
        }
        for request in input.requests {
            match request {
                Request::Run(file) => self.start(&file, host),
                Request::Stop(file) => self.stop(&file, host),
                Request::StopAll => self.stop_all(host),
                Request::Line(line) => self.line(&line),
                Request::Edit(file) => self.open(&self.root.join(file)),
                Request::OpenFolder => self.open(&self.root),
                Request::ClearLog => self.log.clear(),
            }
        }
        for entry in &mut self.entries {
            let State::Running(vm) = &mut entry.state else { continue };
            match vm.tick(&mut *host, now, events) {
                Ok(()) if vm.idle() => entry.state = State::Finished,
                Ok(()) => {}
                Err(error) => {
                    self.log.push(&entry.file, &error, true);
                    host.release(&vm.undo());
                    entry.state = State::Failed;
                }
            }
        }
        if let Some(vm) = &mut self.console
            && let Err(error) = vm.tick(&mut *host, now, events)
        {
            // The console keeps its variables after an error.
            self.log.push(CONSOLE, &error, true);
        }
    }

    /// Updates what the Lua tab shows. Returns whether anything changed.
    pub fn show(&self, panel: &mut Panel) -> bool {
        let rows: Vec<Row> = self
            .entries
            .iter()
            .map(|e| Row {
                file: e.file.clone(),
                running: matches!(e.state, State::Running(_)),
                failed: matches!(e.state, State::Failed),
            })
            .collect();
        let log = self.log.0.borrow();
        let changed = panel.rows != rows || panel.revision != log.1;
        if panel.revision != log.1 {
            panel.revision = log.1;
            panel.log = log.0.iter().cloned().collect();
        }
        panel.rows = rows;
        changed
    }

    /// Creates the scripts folder with examples, and refreshes the type definitions.
    fn prepare(&mut self) {
        let fresh = !self.root.exists();
        if let Err(error) = std::fs::create_dir_all(&self.root) {
            self.log.push("lua", &format!("cannot create the scripts folder: {error}"), true);
            return;
        }
        let write = |name: &str, text: &str| {
            let path = self.root.join(name);
            if std::fs::read(&path).ok().as_deref() != Some(text.as_bytes())
                && let Err(error) = std::fs::write(&path, text)
            {
                self.log.push("lua", &format!("cannot write {name}: {error}"), true);
            }
        };
        write("growtopia.d.luau", DEFINITIONS);
        if fresh {
            for (name, text) in EXAMPLES {
                write(name, text);
            }
        }
    }

    /// Lists the scripts folder and restarts running or failed scripts whose file changed.
    fn scan(&mut self, host: &mut dyn Host) {
        let mut found: BTreeMap<String, Option<SystemTime>> = BTreeMap::new();
        for file in std::fs::read_dir(&self.root).into_iter().flatten().flatten() {
            let Ok(name) = file.file_name().into_string() else { continue };
            let script = (name.ends_with(".luau") || name.ends_with(".lua")) && !name.ends_with(".d.luau");
            if script && file.path().is_file() {
                found.insert(name, file.metadata().ok().and_then(|m| m.modified().ok()));
            }
        }
        let gone: Vec<String> =
            self.entries.iter().filter(|e| !found.contains_key(&e.file)).map(|e| e.file.clone()).collect();
        for file in gone {
            self.stop(&file, host);
            self.entries.retain(|e| e.file != file);
        }
        let mut restart = Vec::new();
        for (file, modified) in found {
            match self.entries.iter_mut().find(|e| e.file == file) {
                Some(entry) => {
                    if entry.modified != modified {
                        entry.modified = modified;
                        if matches!(entry.state, State::Running(_) | State::Failed) {
                            restart.push(file);
                        }
                    }
                }
                None => self.entries.push(Entry { file, modified, state: State::Idle }),
            }
        }
        self.entries.sort_by(|a, b| a.file.cmp(&b.file));
        for file in restart {
            self.log.push(&file, "changed on disk, restarting", false);
            self.start(&file, host);
        }
    }

    fn start(&mut self, file: &str, host: &mut dyn Host) {
        self.stop(file, host);
        let Some(entry) = self.entries.iter_mut().find(|e| e.file == file) else { return };
        let started = std::fs::read_to_string(self.root.join(file))
            .map_err(|e| e.to_string())
            .and_then(|source| {
                let mut vm = Vm::new(file, &self.root, self.log.clone())?;
                vm.run(&source, false)?;
                Ok(vm)
            });
        entry.state = match started {
            Ok(vm) => State::Running(vm),
            Err(error) => {
                self.log.push(file, &error, true);
                State::Failed
            }
        };
    }

    fn stop(&mut self, file: &str, host: &mut dyn Host) {
        if let Some(entry) = self.entries.iter_mut().find(|e| e.file == file)
            && let State::Running(vm) = &mut entry.state
        {
            host.release(&vm.undo());
            entry.state = State::Idle;
        }
    }

    fn stop_all(&mut self, host: &mut dyn Host) {
        for vm in self.vms() {
            host.release(&vm.undo());
        }
        for entry in &mut self.entries {
            if matches!(entry.state, State::Running(_)) {
                entry.state = State::Idle;
            }
        }
        self.console = None;
    }

    fn line(&mut self, line: &str) {
        self.log.push(">", line, false);
        if self.console.is_none() {
            match Vm::new(CONSOLE, &self.root, self.log.clone()) {
                Ok(vm) => self.console = Some(vm),
                Err(error) => return self.log.push(CONSOLE, &error, true),
            }
        }
        if let Some(vm) = &mut self.console {
            // Show the value of an expression; anything else runs as a statement.
            let result = vm.run(&format!("return {line}"), true).or_else(|_| vm.run(line, true));
            if let Err(error) = result {
                self.log.push(CONSOLE, &error, true);
            }
        }
    }

    // The editor's side of the folder.

    pub fn read(&self, file: &str) -> Result<String, String> {
        std::fs::read_to_string(self.script_path(file)?).map_err(|e| e.to_string())
    }

    pub fn exists(&self, file: &str) -> bool {
        self.script_path(file).is_ok_and(|path| path.exists())
    }

    /// Replaces a script's text. With `seen` the new time counts as already noticed, so
    /// [`Scripts::scan`] does not restart it.
    pub fn save(&mut self, file: &str, text: &str, seen: bool) -> Result<(), String> {
        let path = self.script_path(file)?;
        // Write through a link rather than replacing it with a file.
        let target = path.canonicalize().unwrap_or(path);
        let mut temporary = target.clone().into_os_string();
        temporary.push(".tmp");
        std::fs::write(&temporary, text)
            .and_then(|()| std::fs::rename(&temporary, &target))
            .map_err(|error| {
                let _ = std::fs::remove_file(&temporary);
                error.to_string()
            })?;
        if seen {
            self.seen(file)?;
        }
        self.next_scan = 0.;
        Ok(())
    }

    /// Lists `file` as it is on disk now.
    pub fn seen(&mut self, file: &str) -> Result<(), String> {
        let modified = std::fs::metadata(self.script_path(file)?).map_err(|e| e.to_string())?.modified().ok();
        match self.entries.iter_mut().find(|e| e.file == file) {
            Some(entry) => entry.modified = modified,
            None => {
                self.entries.push(Entry { file: file.into(), modified, state: State::Idle });
                self.entries.sort_by(|a, b| a.file.cmp(&b.file));
            }
        }
        Ok(())
    }

    /// Writes a new script and returns its file name; `.luau` is added to a bare name.
    pub fn create(&mut self, name: &str) -> Result<String, String> {
        let name = name.trim();
        let file = if name.ends_with(".lua") || name.ends_with(".luau") {
            name.to_string()
        } else {
            format!("{name}.luau")
        };
        let path = self.script_path(&file)?;
        match std::fs::File::create_new(path).and_then(|mut f| f.write_all(TEMPLATE.as_bytes())) {
            Ok(()) => {}
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => return Err(format!("{file} already exists")),
            Err(error) => return Err(format!("cannot create {file}: {error}")),
        }
        self.seen(&file)?;
        self.next_scan = 0.;
        Ok(file)
    }

    /// Removes a script's file; the next scan stops it.
    pub fn delete(&mut self, file: &str) -> Result<(), String> {
        std::fs::remove_file(self.script_path(file)?).map_err(|e| e.to_string())?;
        self.next_scan = 0.;
        Ok(())
    }

    /// The path of a script directly in the folder.
    fn script_path(&self, file: &str) -> Result<PathBuf, String> {
        let stem = file.strip_suffix(".luau").or_else(|| file.strip_suffix(".lua"));
        let valid = stem.is_some_and(|stem| !stem.is_empty())
            && !file.ends_with(".d.luau")
            && !file.starts_with('.')
            && !file.chars().any(|c| c.is_control() || matches!(c, '/' | '\\' | ':'));
        if !valid {
            return Err(format!("invalid script name {file}"));
        }
        Ok(self.root.join(file))
    }

    fn open(&self, path: &Path) {
        #[cfg(windows)]
        let opened = std::process::Command::new("explorer").arg(path).spawn().map(|_| ());
        #[cfg(not(windows))]
        let opened: std::io::Result<()> = Err(std::io::Error::other("open it by hand"));
        match opened {
            Ok(()) => {}
            Err(error) => self.log.push("lua", &format!("{}: {error}", path.display()), true),
        }
    }
}

/// The source of module `name` in the scripts folder, for `require`.
fn module_source(root: &Path, name: &str) -> Result<String, String> {
    let valid = !name.is_empty()
        && name.split('/').all(|part| {
            !part.is_empty()
                && !part.starts_with('.')
                && part.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.'))
        });
    if !valid {
        return Err(format!("invalid module name {name}"));
    }
    let base = root.canonicalize().map_err(|e| e.to_string())?;
    for path in [root.join(format!("{name}.luau")), root.join(format!("{name}.lua"))] {
        let Ok(path) = path.canonicalize() else { continue };
        // A link must not lead out of the folder.
        if !path.starts_with(&base) {
            return Err(format!("module {name} is outside the scripts folder"));
        }
        return std::fs::read_to_string(path).map_err(|e| e.to_string());
    }
    Err(format!("module {name} not found in the scripts folder"))
}

#[cfg(test)]
mod tests;
