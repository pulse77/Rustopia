//! Opt-in local control channel for automated testing (`--control`).
//!
//! The client listens on 127.0.0.1 with a random port and token, written to
//! `%LOCALAPPDATA%\GrowtopiaRewrite\control.json`. Each connection sends one JSON
//! request per line, `{"token": "...", "cmd": "...", ...}`, and gets one JSON line
//! back. The commands live in `runtime/commands.rs` and use the same calls as the menus and keys. None of them
//! reads or enters a password, and connect uses only the saved Live login.
//! `growtopia-rs mcp` (see `mcp.rs`) exposes these commands as MCP tools.
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, Sender};

pub struct Pending {
    pub request: Value,
    pub reply: Sender<Value>,
}

#[derive(bevy::prelude::Resource)]
pub struct Channel {
    pub requests: std::sync::Mutex<Receiver<Pending>>,
}

pub fn info_path() -> Option<PathBuf> {
    Some(crate::storage::root().join("control.json"))
}

fn token() -> String {
    use std::hash::{BuildHasher, Hasher};
    let mut out = String::new();
    for _ in 0..2 {
        let mut h = std::collections::hash_map::RandomState::new().build_hasher();
        h.write_u128(
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0),
        );
        h.write_u32(std::process::id());
        out.push_str(&format!("{:016x}", h.finish()));
    }
    out
}

/// Bind the listener and publish its port and token. Requests reach the game loop
/// through the returned channel; the loop answers each one on its own sender.
pub fn start() -> Result<Channel, String> {
    let listener = TcpListener::bind("127.0.0.1:0").map_err(|e| format!("control listener: {e}"))?;
    let port = listener.local_addr().map_err(|e| e.to_string())?.port();
    let token = token();
    let path = info_path().ok_or("no local data folder for control.json")?;
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let info = json!({ "port": port, "token": token, "pid": std::process::id() });
    std::fs::write(&path, info.to_string()).map_err(|e| format!("{}: {e}", path.display()))?;
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let tx = tx.clone();
            let token = token.clone();
            std::thread::spawn(move || serve(stream, &token, tx));
        }
    });
    Ok(Channel { requests: std::sync::Mutex::new(rx) })
}

fn serve(stream: TcpStream, token: &str, tx: Sender<Pending>) {
    let Ok(mut out) = stream.try_clone() else { return };
    for line in BufReader::new(stream).lines() {
        let Ok(line) = line else { return };
        let answer = match serde_json::from_str::<Value>(&line) {
            Err(e) => json!({ "ok": false, "error": format!("bad JSON: {e}") }),
            Ok(request) if request["token"].as_str() != Some(token) => {
                json!({ "ok": false, "error": "bad token" })
            }
            Ok(request) => {
                let (reply, answer) = mpsc::channel();
                if tx.send(Pending { request, reply }).is_err() {
                    return;
                }
                answer
                    .recv_timeout(std::time::Duration::from_secs(30))
                    .unwrap_or_else(|_| json!({ "ok": false, "error": "client did not answer" }))
            }
        };
        // In one piece: small writes would wait for each other.
        if out.write_all(format!("{answer}\n").as_bytes()).is_err() {
            return;
        }
    }
}

/// Synthetic movement held by `move` and `jump` until `until` (seconds of app time).
/// Shared by `--control` and Lua scripts.
#[derive(bevy::prelude::Resource, Default, Clone, Copy)]
pub struct Held {
    pub input: crate::avatar::Input,
    pub until: f32,
}

impl Held {
    pub fn input(&mut self, now: f32) -> crate::avatar::Input {
        if now >= self.until {
            return Default::default();
        }
        let input = self.input;
        // A jump press is one frame; holding continues the jump.
        self.input.jump_pressed = false;
        input
    }
}

/// Connect to a running client's control channel. Used by the MCP bridge.
pub fn request(cmd: Value) -> Result<Value, String> {
    let path = info_path().ok_or("no local data folder")?;
    let info: Value = serde_json::from_slice(
        &std::fs::read(&path).map_err(|_| "no running client with --control (control.json missing)")?,
    )
    .map_err(|e| e.to_string())?;
    let port = info["port"].as_u64().ok_or("control.json has no port")? as u16;
    let mut cmd = cmd;
    cmd["token"] = info["token"].clone();
    let stream = TcpStream::connect(("127.0.0.1", port))
        .map_err(|_| "the client is not running or was started without --control")?;
    stream
        .set_read_timeout(Some(std::time::Duration::from_secs(35)))
        .map_err(|e| e.to_string())?;
    let mut writer = stream.try_clone().map_err(|e| e.to_string())?;
    writeln!(writer, "{cmd}").map_err(|e| e.to_string())?;
    let mut line = String::new();
    BufReader::new(stream).read_line(&mut line).map_err(|e| e.to_string())?;
    serde_json::from_str(&line).map_err(|e| format!("bad reply: {e}"))
}
