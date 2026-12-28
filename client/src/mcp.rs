//! `growtopia-rs mcp`: a Model Context Protocol server on stdio that drives a client
//! started with `--control` (see control.rs). It can launch that client, sign in with
//! the saved Live login or as a guest of a private server, join worlds,
//! move, use tiles, read state and take screenshots.
use crate::control::request;
use serde_json::{json, Value};
use std::ffi::OsString;
use std::io::{BufRead, Write};
use std::net::SocketAddr;
use std::time::{Duration, Instant};

const VERSION: &str = "2025-06-18";

fn tools() -> Value {
    let tile = json!({
        "x": { "type": "integer", "description": "tile column" },
        "y": { "type": "integer", "description": "tile row, 0 at the top" },
    });
    let none = json!({ "type": "object", "properties": {} });
    let tool = |name: &str, description: &str, schema: Value| {
        json!({ "name": name, "description": description, "inputSchema": schema })
    };
    let with = |props: Value, required: &[&str]| {
        json!({ "type": "object", "properties": props, "required": required })
    };
    let mut use_tile = tile.clone();
    use_tile["item"] = json!({ "type": "integer", "description": "item to select first; 18 is the fist (punch), 32 the wrench" });
    json!([
        tool("launch", "Start the Rust client in Live mode with --control and no audio, and wait until it answers. With `server` it is a guest of that private server instead. Fails if one is already running.", with(json!({
            "server": { "type": "string", "description": "private server as IP:PORT, for example 127.0.0.1:17236; default Live" },
        }), &[])),
        tool("status", "Page, connection state, world, local player position and tile, selected item and the last hint.", none.clone()),
        tool("connect", "Press Play Online and Connect with the login saved in Windows Credential Manager (a client launched with `server` connects as a guest), then wait for world selection (up to 60 s). Never enters a password.", none.clone()),
        tool("join_world", "Enter a world from the world selector and wait until it has loaded (up to 30 s).", with(json!({ "world": { "type": "string" } }), &["world"])),
        tool("leave_world", "Leave the current world for the world selector.", none.clone()),
        tool("move", "Hold left or right for some seconds, optionally jumping. Works while the window is in the background.", with(json!({
            "direction": { "type": "string", "enum": ["left", "right"] },
            "seconds": { "type": "number", "description": "0.05 to 10, default 0.5" },
            "jump": { "type": "boolean" },
        }), &["direction"])),
        tool("jump", "Hold jump for some seconds (default 0.5).", with(json!({ "seconds": { "type": "number" } }), &[])),
        tool("stop", "Release any held movement.", none.clone()),
        tool("script", "Play inputs on exact game updates and record the avatar after each one (tools/parity-563/FORMAT.md). Starts on the next update and returns at once; read it with script_result. The keyboard is ignored meanwhile.", with(json!({
            "inputs": {
                "type": "array",
                "items": { "type": "array" },
                "description": "[update, key, value], sorted by update from 0. left, right and jump take 1 or 0, select an item ID, punch [x, y], place [item, x, y]",
            },
            "updates": { "type": "integer", "description": "1 to 20000" },
        }), &["inputs", "updates"])),
        tool("script_result", "{done: false} while the script runs, then {done: true, trace}. An error if leaving the world or a lost connection ended it.", none.clone()),
        tool("select_item", "Select an inventory item by id, as clicking it would.", with(json!({ "item": { "type": "integer" } }), &["item"])),
        tool("use_tile", "Punch or place at a tile with the selected item (or `item`), exactly as a click would. Placing spends the item.", with(use_tile, &["x", "y"])),
        tool("activate_tile", "Activate a tile: enter a door, open a sign or other wrench target.", with(tile.clone(), &["x", "y"])),
        tool("read_tile", "Foreground, background, parent lock index, flags and extra data of one tile.", with(tile, &["x", "y"])),
        tool("inventory", "Inventory items with names and amounts, and the selected item.", none.clone()),
        tool("console", "The last lines of the in-game console.", with(json!({ "lines": { "type": "integer" } }), &[])),
        tool("chat", "Send a chat line or slash command. Other players see chat.", with(json!({ "text": { "type": "string" } }), &["text"])),
        tool("screenshot", "Save a PNG of the client window and return it.", with(json!({ "path": { "type": "string", "description": "new .png file; default under %LOCALAPPDATA%\\GrowtopiaRewrite\\screenshots" } }), &[])),
        tool("quit", "Close the client.", none),
    ])
}

/// The options of a launched client. A private server gets the installed game's files.
fn launch_args(server: Option<&str>) -> Result<Vec<OsString>, String> {
    let mut args: Vec<OsString> = ["--control", "--protocol", "5.62", "--no-audio"].map(OsString::from).into();
    let Some(server) = server else {
        args.push("--live".into());
        return Ok(args);
    };
    let address: SocketAddr = server.parse().map_err(|_| "server must be IP:PORT")?;
    if !crate::network::is_private_endpoint(address) {
        return Err("server must be a private address".into());
    }
    let base = std::env::var_os("LOCALAPPDATA").ok_or("LOCALAPPDATA is not set")?;
    let assets = std::path::PathBuf::from(base).join("Growtopia");
    let items = assets.join("cache").join("items.dat");
    if !items.is_file() {
        return Err(format!("{} is missing; start the installed game once", items.display()));
    }
    args.push("--server".into());
    args.push(address.to_string().into());
    args.push("--assets".into());
    args.push(assets.into());
    args.push("--items".into());
    args.push(items.into());
    Ok(args)
}

fn call(name: &str, args: &Value) -> Result<Vec<Value>, String> {
    let text = |v: Value| vec![json!({ "type": "text", "text": v.to_string() })];
    let send = |mut cmd: Value, which: &str| -> Result<Value, String> {
        cmd["cmd"] = json!(which);
        let reply = request(cmd)?;
        if reply["ok"] == json!(false) {
            return Err(reply["error"].as_str().unwrap_or("failed").to_string());
        }
        Ok(reply)
    };
    let wait = |limit: u64, done: &dyn Fn(&Value) -> Option<Result<(), String>>| -> Result<Value, String> {
        let start = Instant::now();
        loop {
            let status = send(json!({}), "status")?;
            if let Some(result) = done(&status) {
                return result.map(|_| status);
            }
            if start.elapsed() > Duration::from_secs(limit) {
                return Err(format!("timed out; last status {status}"));
            }
            std::thread::sleep(Duration::from_millis(250));
        }
    };
    Ok(match name {
        "launch" => {
            if request(json!({ "cmd": "status" })).is_ok() {
                return Err("a client with --control is already running".into());
            }
            let server = match &args["server"] {
                Value::Null => None,
                server => Some(server.as_str().ok_or("server must be IP:PORT")?),
            };
            let options = launch_args(server)?;
            if let Some(path) = crate::control::info_path() {
                let _ = std::fs::remove_file(path);
            }
            let exe = std::env::current_exe().map_err(|e| e.to_string())?;
            let child = std::process::Command::new(exe)
                .args(options)
                .stdin(std::process::Stdio::null())
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .spawn()
                .map_err(|e| format!("launch: {e}"))?;
            let start = Instant::now();
            loop {
                if let Ok(status) = request(json!({ "cmd": "status" })) {
                    break text(json!({ "pid": child.id(), "status": status }));
                }
                if start.elapsed() > Duration::from_secs(30) {
                    return Err("the client did not open its control channel within 30 s".into());
                }
                std::thread::sleep(Duration::from_millis(300));
            }
        }
        "connect" => {
            send(json!({}), "connect")?;
            text(wait(60, &|s| {
                if s["page"] == "WorldSelect" && (s["authenticated"] == true || s["guest"] == true) {
                    Some(Ok(()))
                } else if s["connected"] == false && s["signing_in"] == false && s["message"].is_string() {
                    Some(Err(format!("sign-in stopped: {}", s["message"])))
                } else {
                    None
                }
            })?)
        }
        "join_world" => {
            let world = args["world"].as_str().ok_or("world is required")?.to_uppercase();
            send(json!({ "world": world }), "join")?;
            text(wait(30, &|s| {
                (s["page"] == "World" && s["world"]["name"].as_str() == Some(&world)).then_some(Ok(()))
            })?)
        }
        "leave_world" => {
            send(json!({}), "leave")?;
            text(wait(20, &|s| (s["page"] == "WorldSelect").then_some(Ok(())))?)
        }
        "screenshot" => {
            let path = match args["path"].as_str() {
                Some(p) => std::path::PathBuf::from(p),
                None => {
                    let dir = crate::storage::root().join("screenshots");
                    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
                    let ms = std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .map(|d| d.as_millis())
                        .unwrap_or(0);
                    dir.join(format!("shot-{ms}.png"))
                }
            };
            send(json!({ "path": path }), "screenshot")?;
            let start = Instant::now();
            let bytes = loop {
                // The file appears after the next rendered frame and may still be filling.
                if let Ok(bytes) = std::fs::read(&path)
                    && bytes.ends_with(&[0xae, 0x42, 0x60, 0x82])
                {
                    break bytes;
                }
                if start.elapsed() > Duration::from_secs(10) {
                    return Err("the screenshot was not written within 10 s".into());
                }
                std::thread::sleep(Duration::from_millis(100));
            };
            vec![
                json!({ "type": "text", "text": path.display().to_string() }),
                json!({ "type": "image", "data": base64(&bytes), "mimeType": "image/png" }),
            ]
        }
        "status" | "leave" | "stop" | "inventory" | "script_result" | "quit" => text(send(json!({}), name)?),
        "move" | "jump" | "use_tile" | "read_tile" | "activate_tile" | "console" | "chat" | "select_item" | "script" => {
            let cmd = match name {
                "read_tile" => "tile",
                "activate_tile" => "activate",
                "select_item" => "select",
                other => other,
            };
            text(send(args.clone(), cmd)?)
        }
        other => return Err(format!("unknown tool {other}")),
    })
}

fn base64(bytes: &[u8]) -> String {
    const A: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let n = chunk.iter().enumerate().fold(0u32, |n, (i, b)| n | (*b as u32) << (16 - 8 * i));
        for i in 0..4 {
            if i <= chunk.len() {
                out.push(A[(n >> (18 - 6 * i) & 63) as usize] as char);
            } else {
                out.push('=');
            }
        }
    }
    out
}

pub fn serve() -> Result<(), String> {
    let stdin = std::io::stdin();
    let mut stdout = std::io::stdout();
    for line in stdin.lock().lines() {
        let line = line.map_err(|e| e.to_string())?;
        if line.trim().is_empty() {
            continue;
        }
        let Ok(message) = serde_json::from_str::<Value>(&line) else {
            let error = json!({ "jsonrpc": "2.0", "id": null, "error": { "code": -32700, "message": "parse error" } });
            writeln!(stdout, "{error}").map_err(|e| e.to_string())?;
            stdout.flush().map_err(|e| e.to_string())?;
            continue;
        };
        let Some(id) = message.get("id").cloned() else { continue }; // notification
        let method = message["method"].as_str().unwrap_or("");
        let result = match method {
            "initialize" => Ok(json!({
                "protocolVersion": message["params"]["protocolVersion"].as_str().unwrap_or(VERSION),
                "capabilities": { "tools": {} },
                "serverInfo": { "name": "growtopia-rs", "version": env!("CARGO_PKG_VERSION") },
                "instructions": "Drives the Growtopia: Rust client. Call launch (or start the client with --control), then connect, then join_world. Use status to see where the player is. Chat and placing items act on the live account.",
            })),
            "ping" => Ok(json!({})),
            "tools/list" => Ok(json!({ "tools": tools() })),
            "tools/call" => {
                let name = message["params"]["name"].as_str().unwrap_or("");
                let mut args = message["params"]["arguments"].clone();
                if args.is_null() {
                    args = json!({});
                }
                Ok(match call(name, &args) {
                    Ok(content) => json!({ "content": content }),
                    Err(error) => json!({ "content": [{ "type": "text", "text": error }], "isError": true }),
                })
            }
            _ => Err(json!({ "code": -32601, "message": format!("unknown method {method}") })),
        };
        let reply = match result {
            Ok(result) => json!({ "jsonrpc": "2.0", "id": id, "result": result }),
            Err(error) => json!({ "jsonrpc": "2.0", "id": id, "error": error }),
        };
        writeln!(stdout, "{reply}").map_err(|e| e.to_string())?;
        stdout.flush().map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn launch_is_live_unless_a_private_server_is_named() {
        assert_eq!(super::launch_args(None).unwrap(), ["--control", "--protocol", "5.62", "--no-audio", "--live"]);
        assert_eq!(super::launch_args(Some("localhost")).unwrap_err(), "server must be IP:PORT");
        assert_eq!(super::launch_args(Some("8.8.8.8:17091")).unwrap_err(), "server must be a private address");
    }

    #[test]
    fn base64_matches_reference_vectors() {
        assert_eq!(super::base64(b""), "");
        assert_eq!(super::base64(b"f"), "Zg==");
        assert_eq!(super::base64(b"fo"), "Zm8=");
        assert_eq!(super::base64(b"foo"), "Zm9v");
        assert_eq!(super::base64(b"foobar"), "Zm9vYmFy");
    }
}
