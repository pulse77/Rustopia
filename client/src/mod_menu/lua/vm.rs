//! One sandboxed Luau VM per script, with a cooperative scheduler.
//!
//! A script's code runs in coroutines. `wait(seconds)` yields the wake-up delay and the
//! scheduler resumes the coroutine once it has passed. The game is reachable only while a
//! tick runs: `bridge.call` is a scoped function that borrows the host and expires with it.
use super::{Event, Host, Log, Undo, allowed_command, module_source};
use mlua::chunk::ChunkMode;
use mlua::serde::SerializeOptions;
use mlua::{Function, Lua, LuaSerdeExt, MultiValue, Table, Thread, Value as LuaValue, VmState};
use serde_json::{Value, json};
use std::cell::{Cell, RefCell};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::{Duration, Instant};

const MEMORY_LIMIT: usize = 64 * 1024 * 1024;
/// Lua time a script may use per frame. Time spent inside game calls is not counted.
const TIME_LIMIT: Duration = Duration::from_millis(50);
const MAX_TASKS: usize = 1024;
const STORAGE_LIMIT: usize = 1024 * 1024;

const PRELUDE: &str = include_str!("prelude.luau");

struct Handler {
    id: u32,
    event: &'static str,
    function: Function,
}

/// State the VM's Rust functions share with the scheduler.
#[derive(Default)]
struct Shared {
    spawned: RefCell<Vec<(Thread, MultiValue)>>,
    handlers: RefCell<Vec<Handler>>,
    next_handler: Cell<u32>,
    deadline: Cell<Option<Instant>>,
    undo: RefCell<Undo>,
    /// Commands already reported as private-server only.
    refused: RefCell<BTreeSet<String>>,
}

enum Resume {
    /// First run, with the arguments.
    Start(MultiValue),
    /// Waiting since this time; `wait` returns how long it took.
    Waiting(f64),
}

struct Task {
    thread: Thread,
    resume: Resume,
    wake: f64,
    /// Log the returned values (console lines).
    echo: bool,
}

pub struct Vm {
    name: String,
    tasks: Vec<Task>,
    bridge: Table,
    shared: Rc<Shared>,
    log: Log,
    lua: Lua,
}

fn options() -> SerializeOptions {
    // JSON null becomes nil, so an absent value reads as absent.
    SerializeOptions::new().set_array_metatable(false).serialize_none_to_null(false).serialize_unit_to_null(false)
}

/// Luau has one number type; whole numbers go back to integers for the commands.
fn whole_numbers(value: &mut Value) {
    match value {
        Value::Number(n) => {
            if let Some(f) = n.as_f64().filter(|_| n.is_f64())
                && f.fract() == 0.
                && f.abs() < 9e15
            {
                *value = json!(f as i64);
            }
        }
        Value::Array(list) => list.iter_mut().for_each(whole_numbers),
        Value::Object(map) => map.values_mut().for_each(whole_numbers),
        _ => {}
    }
}

fn to_json(lua: &Lua, value: LuaValue) -> Result<Value, String> {
    let mut json: Value = lua.from_value(value).map_err(|e| e.to_string())?;
    whole_numbers(&mut json);
    Ok(json)
}

impl Vm {
    pub fn new(name: &str, root: &Path, log: Log) -> Result<Self, String> {
        Self::build(name, root, log).map_err(|e| e.to_string())
    }

    fn build(name: &str, root: &Path, log: Log) -> mlua::Result<Self> {
        let lua = Lua::new();
        lua.set_memory_limit(MEMORY_LIMIT)?;
        let shared = Rc::new(Shared::default());
        let limit = shared.clone();
        lua.set_interrupt(move |_| match limit.deadline.get() {
            // The deadline stays in the past, so a surrounding pcall fails as well.
            Some(deadline) if Instant::now() > deadline => {
                Err(mlua::Error::runtime("script ran too long without wait()"))
            }
            _ => Ok(VmState::Continue),
        });
        let bridge = lua.create_table()?;
        let (out, source) = (log.clone(), name.to_string());
        bridge.set(
            "log",
            lua.create_function(move |_, (text, error): (mlua::LuaString, Option<bool>)| {
                out.push(&source, &text.to_string_lossy(), error.unwrap_or(false));
                Ok(())
            })?,
        )?;
        let queue = shared.clone();
        bridge.set(
            "spawn",
            lua.create_function(move |lua, (function, args): (Function, MultiValue)| {
                let mut spawned = queue.spawned.borrow_mut();
                if spawned.len() >= MAX_TASKS {
                    return Err(mlua::Error::runtime("too many tasks"));
                }
                spawned.push((lua.create_thread(function)?, args));
                Ok(())
            })?,
        )?;
        let on = shared.clone();
        bridge.set(
            "on",
            lua.create_function(move |_, (event, function): (String, Function)| {
                let event = *super::events::NAMES
                    .iter()
                    .find(|name| **name == event)
                    .ok_or_else(|| mlua::Error::runtime(format!("unknown event {event}")))?;
                let id = on.next_handler.get();
                on.next_handler.set(id + 1);
                on.handlers.borrow_mut().push(Handler { id, event, function });
                Ok(id)
            })?,
        )?;
        let off = shared.clone();
        bridge.set(
            "off",
            lua.create_function(move |_, id: u32| {
                off.handlers.borrow_mut().retain(|h| h.id != id);
                Ok(())
            })?,
        )?;
        let modules = root.to_path_buf();
        bridge.set(
            "load",
            lua.create_function(move |lua, name: String| {
                let source = module_source(&modules, &name).map_err(mlua::Error::runtime)?;
                lua.load(source).set_name(format!("={name}")).set_mode(ChunkMode::Text).into_function()
            })?,
        )?;
        let storage = Rc::new(Storage::new(root, name));
        let read = storage.clone();
        bridge.set(
            "storage_get",
            lua.create_function(move |lua, key: String| {
                let data = read.load().map_err(mlua::Error::runtime)?;
                lua.to_value_with(data.get(&key).unwrap_or(&Value::Null), options())
            })?,
        )?;
        bridge.set(
            "storage_set",
            lua.create_function(move |lua, (key, value): (String, LuaValue)| {
                let value = to_json(lua, value).map_err(mlua::Error::runtime)?;
                storage.set(key, value).map_err(mlua::Error::runtime)
            })?,
        )?;
        lua.load(PRELUDE).set_name("=api").set_mode(ChunkMode::Text).call::<()>(bridge.clone())?;
        // From here the library and API tables are read-only; a script's own globals are not.
        lua.sandbox(true)?;
        Ok(Self { name: name.into(), tasks: Vec::new(), bridge, shared, log, lua })
    }

    /// Queues source code as a new task. Only source text is accepted, never bytecode.
    pub fn run(&mut self, source: &str, echo: bool) -> Result<(), String> {
        let start = || -> mlua::Result<Thread> {
            let function =
                self.lua.load(source).set_name(format!("={}", self.name)).set_mode(ChunkMode::Text).into_function()?;
            self.lua.create_thread(function)
        };
        let thread = start().map_err(|e| e.to_string())?;
        self.tasks.push(Task { thread, resume: Resume::Start(MultiValue::new()), wake: 0., echo });
        Ok(())
    }

    /// Nothing is waiting and nothing listens: the script is done.
    pub fn idle(&self) -> bool {
        self.tasks.is_empty() && self.shared.spawned.borrow().is_empty() && self.shared.handlers.borrow().is_empty()
    }

    /// The events this script listens to.
    pub fn wanted(&self) -> Vec<&'static str> {
        self.shared.handlers.borrow().iter().map(|h| h.event).collect()
    }

    /// What to undo when the script stops. Clears the record.
    pub fn undo(&self) -> Undo {
        self.shared.undo.take()
    }

    /// Delivers events and resumes every task that is due. The first error ends the tick.
    pub fn tick(&mut self, host: &mut dyn Host, now: f64, events: &[Event]) -> Result<(), String> {
        if !host.allowed() && self.shared.undo.borrow().moved {
            // The server changed under a moving script: let go of the keys and the route.
            self.shared.undo.borrow_mut().moved = false;
            host.release(&Undo { moved: true, ..Undo::default() });
        }
        self.queue(events).map_err(|e| e.to_string())?;
        if self.tasks.len() > MAX_TASKS {
            self.tasks.clear();
            return Err(format!("more than {MAX_TASKS} tasks are waiting"));
        }
        let (due, waiting): (Vec<Task>, Vec<Task>) =
            std::mem::take(&mut self.tasks).into_iter().partition(|t| t.wake <= now);
        self.tasks = waiting;
        if due.is_empty() {
            return Ok(());
        }
        self.shared.deadline.set(Some(Instant::now() + TIME_LIMIT));
        let result = self.resume(host, due, now);
        self.shared.deadline.set(None);
        result.map_err(|e| e.to_string())
    }

    /// Turns new events and spawned functions into tasks.
    fn queue(&mut self, events: &[Event]) -> mlua::Result<()> {
        for event in events {
            let functions: Vec<Function> = self
                .shared
                .handlers
                .borrow()
                .iter()
                .filter(|h| h.event == event.name)
                .map(|h| h.function.clone())
                .collect();
            for function in functions {
                let args =
                    event.args.iter().map(|v| self.lua.to_value_with(v, options())).collect::<mlua::Result<MultiValue>>()?;
                let thread = self.lua.create_thread(function)?;
                self.tasks.push(Task { thread, resume: Resume::Start(args), wake: 0., echo: false });
            }
        }
        for (thread, args) in self.shared.spawned.take() {
            self.tasks.push(Task { thread, resume: Resume::Start(args), wake: 0., echo: false });
        }
        Ok(())
    }

    fn resume(&mut self, host: &mut dyn Host, due: Vec<Task>, now: f64) -> mlua::Result<()> {
        let (lua, bridge) = (self.lua.clone(), self.bridge.clone());
        let (shared, log, name) = (self.shared.clone(), self.log.clone(), self.name.clone());
        let tasks = &mut self.tasks;
        let printer = lua.clone();
        lua.scope(move |scope| {
            let (state, out, source) = (shared.clone(), log.clone(), name.clone());
            let call = scope.create_function_mut(move |lua: &Lua, request: LuaValue| {
                let started = Instant::now();
                let reply = to_json(lua, request).and_then(|request| dispatch(&mut *host, &state, &out, &source, &request));
                let answer: (LuaValue, Option<String>) = match reply {
                    Ok(value) => (lua.to_value_with(&value, options())?, None),
                    Err(error) => (LuaValue::Nil, Some(error)),
                };
                // Only the script's own time counts against its limit.
                state.deadline.set(state.deadline.get().map(|d| d + started.elapsed()));
                Ok(answer)
            })?;
            bridge.raw_set("call", call)?;
            for mut task in due {
                let values: MultiValue = match task.resume {
                    Resume::Start(args) => task.thread.resume(args)?,
                    Resume::Waiting(since) => task.thread.resume(now - since)?,
                };
                if task.thread.is_resumable() {
                    let delay = match values.front() {
                        Some(LuaValue::Integer(n)) => *n as f64,
                        Some(LuaValue::Number(n)) if n.is_finite() => *n,
                        _ => 0.,
                    };
                    task.resume = Resume::Waiting(now);
                    task.wake = now + delay.max(0.);
                    tasks.push(task);
                } else if task.echo && !values.is_empty() {
                    let shown: Vec<String> = values.iter().map(|v| show(&printer, v)).collect();
                    log.push(&name, &shown.join("  "), false);
                }
            }
            bridge.raw_set("call", LuaValue::Nil)
        })
    }
}

/// A console result: tables as JSON, anything else as `tostring` gives it.
fn show(lua: &Lua, value: &LuaValue) -> String {
    if value.is_table()
        && let Ok(json) = to_json(lua, value.clone())
    {
        return json.to_string();
    }
    value.to_string().unwrap_or_else(|_| value.type_name().to_string())
}

/// Runs one command for a script: the gate, the call, then the undo record.
fn dispatch(host: &mut dyn Host, shared: &Shared, log: &Log, source: &str, request: &Value) -> Result<Value, String> {
    let cmd = request["cmd"].as_str().unwrap_or_default();
    if let Err(error) = allowed_command(cmd, host.allowed()) {
        if shared.refused.borrow_mut().insert(cmd.to_string()) {
            log.push(source, &format!("{cmd}: {error}"), true);
        }
        return Err(error);
    }
    let reply = host.call(request)?;
    let mut undo = shared.undo.borrow_mut();
    match cmd {
        "move" | "jump" | "route_start" => undo.moved = true,
        "stop" | "route_cancel" => {}
        "mod_set" => {
            if let (Some(name), Some(previous)) = (request["name"].as_str(), reply["previous"].as_bool()) {
                undo.flags.entry(name.into()).or_insert(previous);
            }
        }
        "knob_set" => {
            if let (Some(name), Some(previous)) = (request["name"].as_str(), reply["previous"].as_f64()) {
                undo.settings.entry(name.into()).or_insert(previous as f32);
            }
        }
        _ => {}
    }
    Ok(reply)
}

/// Small JSON file with a script's saved values: `scripts/data/<script>.json`.
struct Storage {
    path: PathBuf,
}

impl Storage {
    fn new(root: &Path, script: &str) -> Self {
        Self { path: root.join("data").join(format!("{script}.json")) }
    }
    fn load(&self) -> Result<serde_json::Map<String, Value>, String> {
        match std::fs::read(&self.path) {
            Ok(bytes) => serde_json::from_slice(&bytes).map_err(|e| format!("saved data is damaged: {e}")),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Default::default()),
            Err(e) => Err(e.to_string()),
        }
    }
    fn set(&self, key: String, value: Value) -> Result<(), String> {
        let mut data = self.load()?;
        if value.is_null() {
            data.remove(&key);
        } else {
            data.insert(key, value);
        }
        let bytes = serde_json::to_vec_pretty(&data).map_err(|e| e.to_string())?;
        if bytes.len() > STORAGE_LIMIT {
            return Err("a script can save at most 1 MB".into());
        }
        if let Some(dir) = self.path.parent() {
            std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        }
        std::fs::write(&self.path, bytes).map_err(|e| e.to_string())
    }
}
