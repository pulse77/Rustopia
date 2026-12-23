use super::*;
use serde_json::json;

/// Records calls and answers with a fixed reply.
#[derive(Default)]
struct FakeHost {
    private: bool,
    reply: Value,
    calls: Vec<Value>,
    released: Vec<Undo>,
}

impl Host for FakeHost {
    fn allowed(&self) -> bool {
        self.private
    }
    fn call(&mut self, request: &Value) -> Result<Value, String> {
        self.calls.push(request.clone());
        Ok(self.reply.clone())
    }
    fn release(&mut self, undo: &Undo) {
        self.released.push(undo.clone());
    }
}

fn root(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("growtopia-lua-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn lines(log: &Log) -> Vec<String> {
    log.0.borrow().0.iter().map(|l| l.text.clone()).collect()
}

/// Runs `source` for a few frames and returns the first error.
fn run(host: &mut FakeHost, name: &str, source: &str) -> (Result<(), String>, Vec<String>) {
    let log = Log::default();
    let mut vm = Vm::new("test", &root(name), log.clone()).unwrap();
    let mut result = vm.run(source, false);
    for frame in 0..5 {
        if result.is_ok() {
            result = vm.tick(host, frame as f64, &[]);
        }
    }
    (result, lines(&log))
}

#[test]
fn actions_need_a_private_server_and_reads_do_not() {
    for cmd in ACTIONS {
        assert!(allowed_command(cmd, false).is_err(), "{cmd}");
        assert!(allowed_command(cmd, true).is_ok(), "{cmd}");
    }
    for cmd in READS {
        assert!(allowed_command(cmd, false).is_ok(), "{cmd}");
    }
    for cmd in ["quit", "connect", "screenshot", ""] {
        assert!(allowed_command(cmd, true).is_err(), "{cmd} is not for scripts");
    }
}

#[test]
fn a_refused_action_never_reaches_the_game() {
    let mut host = FakeHost { reply: json!({ "ok": true, "sent": true }), ..Default::default() };
    let source = "print(chat.send('hi')) print(chat.send('hi'))";
    let (result, log) = run(&mut host, "refused", source);
    assert_eq!(result, Ok(()));
    assert!(host.calls.is_empty());
    assert_eq!(log.iter().filter(|l| l.contains("chat: private server only")).count(), 1, "{log:?}");
    host.private = true;
    let (_, log) = run(&mut host, "permitted", source);
    assert_eq!(host.calls.len(), 2);
    assert_eq!(host.calls[0], json!({ "cmd": "chat", "text": "hi" }));
    assert!(log.iter().any(|l| l.ends_with("true")), "{log:?}");
}

#[test]
fn endless_loops_stop_even_inside_pcall() {
    let mut host = FakeHost::default();
    for source in ["while true do end", "while true do pcall(function() while true do end end) end"] {
        let (result, _) = run(&mut host, "endless", source);
        assert!(result.unwrap_err().contains("too long"), "{source}");
    }
}

#[test]
fn memory_is_limited() {
    let (result, _) = run(&mut FakeHost::default(), "memory", "local s = 'x' while true do s = s .. s end");
    assert!(result.is_err());
}

#[test]
fn scripts_have_no_files_programs_or_bytecode() {
    let source = "assert(io == nil) assert(os.execute == nil) assert(os.getenv == nil) assert(os.remove == nil)
        assert(loadstring('\\27Lua') == nil or not pcall(loadstring, '\\27Lua'))
        assert(not pcall(function() player.move = nil end), 'the API is read-only')";
    let (result, _) = run(&mut FakeHost::default(), "sandbox", source);
    // loadstring reports bad source by raising, which is just as good.
    if let Err(error) = result {
        assert!(!error.contains("assertion"), "{error}");
    }
}

#[test]
fn modules_stay_in_the_folder() {
    let dir = root("modules");
    std::fs::write(dir.join("util.luau"), "return { two = 2 }").unwrap();
    assert!(module_source(&dir, "util").is_ok());
    for name in ["../util", "..", "", "/etc/passwd", "C:/x", "a//b", ".hidden", "a\\b", "missing"] {
        assert!(module_source(&dir, name).is_err(), "{name}");
    }
}

#[test]
fn wait_resumes_after_its_delay() {
    let log = Log::default();
    let mut vm = Vm::new("test", &root("wait"), log.clone()).unwrap();
    let mut host = FakeHost::default();
    vm.run("print('a') local t = wait(2) print('b', t)", false).unwrap();
    vm.tick(&mut host, 10., &[]).unwrap();
    vm.tick(&mut host, 11., &[]).unwrap();
    assert_eq!(lines(&log), ["[test] a"]);
    vm.tick(&mut host, 12.5, &[]).unwrap();
    assert_eq!(lines(&log), ["[test] a", "[test] b 2.5"]);
    assert!(vm.idle());
}

#[test]
fn events_reach_their_listeners() {
    let log = Log::default();
    let mut vm = Vm::new("test", &root("events"), log.clone()).unwrap();
    let mut host = FakeHost::default();
    vm.run("off = script.on('chat', function(line) print(line) off() end)", false).unwrap();
    vm.tick(&mut host, 0., &[]).unwrap();
    assert_eq!(vm.wanted(), ["chat"]);
    let chat = Event { name: "chat", args: vec![json!("hello")] };
    let other = Event { name: "key", args: vec![json!("K")] };
    vm.tick(&mut host, 1., &[chat, other]).unwrap();
    assert_eq!(lines(&log), ["[test] hello"]);
    assert!(vm.idle(), "the listener removed itself");
}

#[test]
fn stopping_restores_what_the_script_changed() {
    let mut host = FakeHost { private: true, reply: json!({ "ok": true, "previous": false }), ..Default::default() };
    let mut vm = Vm::new("test", &root("undo"), Log::default()).unwrap();
    vm.run("mods.set('Fly', true) player.move('left', 5) wait(99)", false).unwrap();
    vm.tick(&mut host, 0., &[]).unwrap();
    // Losing the private server lets go of the movement at once.
    host.private = false;
    vm.tick(&mut host, 1., &[]).unwrap();
    assert!(host.released.len() == 1 && host.released[0].moved);
    let undo = vm.undo();
    assert!(!undo.moved);
    assert_eq!(undo.flags.get("Fly"), Some(&false));
}

#[test]
fn whole_numbers_reach_commands_as_integers() {
    let mut host = FakeHost { private: true, reply: json!({ "ok": true }), ..Default::default() };
    let (result, _) = run(&mut host, "numbers", "player.teleport(6 / 2, 4) mods.set_value('Gravity', 0.5)");
    assert_eq!(result, Ok(()));
    assert_eq!(host.calls[0]["x"].as_i64(), Some(3));
    assert_eq!(host.calls[1]["value"].as_f64(), Some(0.5));
}

#[test]
fn storage_survives_a_new_vm() {
    let dir = root("storage");
    let log = Log::default();
    for source in ["script.storage.set('n', { 1, 2 })", "print(script.storage.get('n')[2], script.storage.get('m', 'none'))"] {
        let mut vm = Vm::new("test", &dir, log.clone()).unwrap();
        vm.run(source, false).unwrap();
        vm.tick(&mut FakeHost::default(), 0., &[]).unwrap();
    }
    assert_eq!(lines(&log), ["[test] 2 none"]);
}

#[test]
fn every_described_function_exists() {
    let mut checks = String::new();
    let mut table = String::new();
    for line in DEFINITIONS.lines() {
        if let Some(name) = line.strip_prefix("declare ").and_then(|l| l.strip_suffix(": {")) {
            table = name.to_string();
        } else if line == "}" {
            table.clear();
        } else if !table.is_empty()
            && let Some((name, rest)) = line.trim().split_once(": ")
            && rest.starts_with('(')
        {
            checks.push_str(&format!("assert(type({table}.{name}) == 'function', '{table}.{name}')\n"));
        }
    }
    assert!(checks.lines().count() > 60, "the definitions were not read");
    let (result, _) = run(&mut FakeHost::default(), "definitions", &checks);
    assert_eq!(result, Ok(()));
}

#[test]
fn examples_compile() {
    for (name, source) in EXAMPLES {
        let mut vm = Vm::new(name, &root(name), Log::default()).unwrap();
        assert_eq!(vm.run(source, false), Ok(()), "{name}");
    }
}

#[test]
fn scripts_load_run_and_reload_from_the_folder() {
    let dir = root("folder").join("scripts");
    let mut host = FakeHost { private: true, reply: json!({ "ok": true }), ..Default::default() };
    let mut scripts = Scripts::new(dir.clone());
    let mut panel = Panel::default();
    scripts.frame(&mut host, Input::default(), &[], 0.);
    scripts.show(&mut panel, true);
    assert_eq!(panel.rows.len(), EXAMPLES.len(), "a new folder has the examples");
    assert!(dir.join("growtopia.d.luau").exists());

    std::fs::write(dir.join("mine.luau"), "print('one') wait(99)").unwrap();
    let run = || Input { requests: vec![Request::Run("mine.luau".into())], ..Default::default() };
    scripts.frame(&mut host, run(), &[], 2.);
    let state = |scripts: &Scripts, panel: &mut Panel| {
        scripts.show(panel, true);
        let row = panel.rows.iter().find(|r| r.file == "mine.luau").unwrap();
        (row.running, row.failed)
    };
    assert_eq!(state(&scripts, &mut panel), (true, false));

    // Saving the file restarts it; a mistake shows as failed; fixing it runs it again.
    let save = |text: &str, age: u64| {
        std::fs::write(dir.join("mine.luau"), text).unwrap();
        let file = std::fs::File::options().write(true).open(dir.join("mine.luau")).unwrap();
        file.set_modified(SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(age)).unwrap();
    };
    save("print('two') oops(", 1000);
    scripts.frame(&mut host, Input::default(), &[], 4.);
    assert_eq!(state(&scripts, &mut panel), (false, true));
    save("print('three') wait(99)", 2000);
    scripts.frame(&mut host, Input::default(), &[], 6.);
    assert_eq!(state(&scripts, &mut panel), (true, false));
    let log = lines(&scripts.log);
    assert!(log.contains(&"[mine.luau] one".into()) && log.contains(&"[mine.luau] three".into()), "{log:?}");

    let stop = Input { requests: vec![Request::Stop("mine.luau".into())], ..Default::default() };
    scripts.frame(&mut host, stop, &[], 7.);
    assert_eq!(state(&scripts, &mut panel), (false, false));

    let line = |text: &str| Input { requests: vec![Request::Line(text.into())], ..Default::default() };
    scripts.frame(&mut host, line("x = 5"), &[], 8.);
    scripts.frame(&mut host, line("x * 2"), &[], 9.);
    assert_eq!(lines(&scripts.log).last().unwrap(), "[console] 10");
}
