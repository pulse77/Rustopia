//! Packet viewer text, raw and fake packet builders, and the native trace ghost.
use crate::network::wire::{self, Message, Variant};
use crate::protocol::ProtocolVersion;

/// Text fields that carry credentials or device identity. Their values never reach the
/// viewer or an export.
const SECRET_KEYS: &[&str] = &[
    "tankIDPass", "password", "pass", "token", "ltoken", "rid", "mac", "wk", "zf", "fz", "klv",
    "hash", "hash2", "fhash", "meta", "gid", "vid", "aid", "sid", "doorID", "UUIDToken", "user",
    "tankIDName", "email", "deviceVersion", "fingerprint",
];

pub fn redact(text: &str) -> String {
    text.split('\n')
        .map(|line| match line.split_once('|') {
            Some((key, _)) if SECRET_KEYS.iter().any(|k| k.eq_ignore_ascii_case(key)) => format!("{key}|<redacted>"),
            _ => line.to_string(),
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn printable(bytes: &[u8]) -> String {
    let text = String::from_utf8_lossy(bytes);
    redact(text.trim_end_matches('\0')).replace('\n', " | ").replace('\r', "")
}

fn variant(v: &Variant) -> String {
    match v {
        Variant::Float(f) => format!("{f}"),
        Variant::String(s) => format!("\"{}\"", printable(s)),
        Variant::Vec2([a, b]) => format!("({a}, {b})"),
        Variant::Vec3([a, b, c]) => format!("({a}, {b}, {c})"),
        Variant::UInt(u) => format!("{u}u"),
        Variant::Rect(r) => format!("rect{r:?}"),
        Variant::Int(i) => format!("{i}"),
        Variant::UInt64(u) => format!("{u}u64"),
    }
}

pub fn update_name(subtype: u8) -> &'static str {
    match subtype {
        0 => "state",
        1 => "call",
        3 => "tile-change",
        4 => "world",
        5 => "tile-extra",
        7 => "activate",
        8 => "damage",
        9 => "inventory",
        12 => "tile-damage",
        13 => "item-change",
        14 => "object",
        16 => "items",
        18 => "ping",
        20 => "character",
        22 => "keepalive",
        24 => "hash",
        34 => "tracks",
        _ => "update",
    }
}

/// One-line description of an application packet.
pub fn summary(bytes: &[u8], profile: ProtocolVersion) -> (String, bool) {
    // Text packets in either direction; the session decoder knows only incoming kinds.
    if let Some(kind @ (2 | 3)) = bytes.first().copied()
        && bytes.len() >= 4
        && bytes[1..4] == [0, 0, 0]
    {
        return (format!("text{kind} {}", printable(&bytes[4..])), false);
    }
    match wire::decode_for_profile(bytes, profile) {
        Ok(Message::Hello) => ("hello".into(), false),
        Ok(Message::Text(t)) => (format!("text3 {}", printable(t)), false),
        Ok(Message::Generic(t)) => (format!("text2 {}", printable(t)), false),
        Ok(Message::Tracking(t)) => (format!("track6 {}", printable(t)), false),
        Ok(Message::ClientLogRequest) => ("log-request".into(), false),
        Ok(Message::Unknown(kind)) => (format!("type{kind} {} bytes", bytes.len()), false),
        Ok(Message::Update(u)) => {
            let movement = u.subtype == 0;
            let mut text = format!("{} net {} ", update_name(u.subtype), u.net_id);
            if u.subtype == 1 {
                match wire::variants_for_profile(u.extension, profile) {
                    Ok(slots) => {
                        let args: Vec<String> = slots.iter().flatten().map(variant).collect();
                        text.push_str(&args.join(", "));
                        if u.delay != 0 {
                            text.push_str(&format!(" delay {}", u.delay));
                        }
                    }
                    Err(e) => text.push_str(&format!("<{e}>")),
                }
            } else {
                let f = |o: usize| f32::from_le_bytes(u.payload[o..o + 4].try_into().unwrap());
                let i = |o: usize| i32::from_le_bytes(u.payload[o..o + 4].try_into().unwrap());
                text.push_str(&format!(
                    "flags {:#x} value {} pos ({:.0},{:.0}) v ({:.0},{:.0}) tile ({},{})",
                    i(12),
                    i(20),
                    f(24),
                    f(28),
                    f(32),
                    f(36),
                    i(44),
                    i(48)
                ));
                if !u.extension.is_empty() {
                    text.push_str(&format!(" +{} bytes", u.extension.len()));
                }
            }
            (text, movement)
        }
        Err(e) => (format!("undecodable ({e}) {} bytes", bytes.len()), false),
    }
}

fn unescape(text: &str) -> String {
    text.replace("\\n", "\n").replace("\\t", "\t")
}

fn hex(text: &str) -> Result<Vec<u8>, String> {
    let digits: String = text.chars().filter(|c| !c.is_whitespace()).collect();
    if digits.len() % 2 != 0 {
        return Err("hex needs an even number of digits".into());
    }
    (0..digits.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&digits[i..i + 2], 16).map_err(|_| "invalid hex".to_string()))
        .collect()
}

fn number<T: std::str::FromStr>(text: Option<&str>, what: &str) -> Result<T, String> {
    text.ok_or(format!("missing {what}"))?.parse().map_err(|_| format!("invalid {what}"))
}

pub const RAW_HELP: &str = "action respawn | text 2 action|x\\nkey|v | tile <sub> <value> <x> <y> | hex 04..";

/// Builds an outgoing packet from the raw-send syntax.
pub fn raw_packet(command: &str) -> Result<(Vec<u8>, bool), String> {
    let command = command.trim();
    let (verb, rest) = command.split_once(' ').unwrap_or((command, ""));
    match verb {
        "action" => {
            let mut body = format!("action|{}", unescape(rest.trim()));
            if !body.ends_with('\n') {
                body.push('\n');
            }
            Ok((wire::text_packet(2, &body), true))
        }
        "text" => {
            let (kind, body) = rest.trim().split_once(' ').ok_or("text <type> <body>")?;
            Ok((wire::text_packet(number(Some(kind), "text type")?, &unescape(body)), true))
        }
        "tile" => {
            let mut words = rest.split_whitespace();
            let subtype: u8 = number(words.next(), "subtype")?;
            let value: u32 = number(words.next(), "value")?;
            let x: i32 = number(words.next(), "x")?;
            let y: i32 = number(words.next(), "y")?;
            Ok((crate::interaction::request(subtype, value, [0.; 2], [x, y]), true))
        }
        "hex" => Ok((hex(rest)?, true)),
        _ => Err(format!("unknown command; {RAW_HELP}")),
    }
}

pub const INJECT_HELP: &str = "call [@me|@N] Name args (\"s\" 5 1.5 u:5 v2:x,y v3:a,b,c) | text 3 body | hex ..";

fn split_args(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut current = String::new();
    let mut quoted = false;
    for c in text.chars() {
        match c {
            '"' => {
                quoted = !quoted;
                if !quoted {
                    out.push(format!("\"{current}"));
                    current.clear();
                }
            }
            ' ' if !quoted => {
                if !current.is_empty() {
                    out.push(std::mem::take(&mut current));
                }
            }
            c => current.push(c),
        }
    }
    if !current.is_empty() {
        out.push(if quoted { format!("\"{current}") } else { current });
    }
    out
}

fn parse_variant(arg: &str) -> Result<Variant, String> {
    let floats = |s: &str, n: usize| -> Result<Vec<f32>, String> {
        let v: Vec<f32> = s.split(',').map(|x| x.trim().parse().map_err(|_| format!("invalid number in {arg}"))).collect::<Result<_, _>>()?;
        if v.len() != n {
            return Err(format!("{arg} needs {n} numbers"));
        }
        Ok(v)
    };
    Ok(if let Some(s) = arg.strip_prefix('"') {
        Variant::String(unescape(s).into_bytes())
    } else if let Some(v) = arg.strip_prefix("v2:") {
        let v = floats(v, 2)?;
        Variant::Vec2([v[0], v[1]])
    } else if let Some(v) = arg.strip_prefix("v3:") {
        let v = floats(v, 3)?;
        Variant::Vec3([v[0], v[1], v[2]])
    } else if let Some(v) = arg.strip_prefix("u:") {
        Variant::UInt(v.parse().map_err(|_| format!("invalid {arg}"))?)
    } else if let Some(v) = arg.strip_prefix("i:") {
        Variant::Int(v.parse().map_err(|_| format!("invalid {arg}"))?)
    } else if let Some(v) = arg.strip_prefix("f:") {
        Variant::Float(v.parse().map_err(|_| format!("invalid {arg}"))?)
    } else if let Ok(i) = arg.parse::<i32>() {
        Variant::Int(i)
    } else if let Ok(f) = arg.parse::<f32>() {
        Variant::Float(f)
    } else {
        Variant::String(arg.as_bytes().to_vec())
    })
}

fn encode(slots: &[Variant]) -> Vec<u8> {
    let mut out = vec![slots.len() as u8];
    for (i, v) in slots.iter().enumerate() {
        out.push(i as u8);
        match v {
            Variant::Float(f) => {
                out.push(1);
                out.extend(f.to_le_bytes());
            }
            Variant::String(s) => {
                out.push(2);
                out.extend((s.len() as u32).to_le_bytes());
                out.extend(s);
            }
            Variant::Vec2(v) => {
                out.push(3);
                v.iter().for_each(|f| out.extend(f.to_le_bytes()));
            }
            Variant::Vec3(v) => {
                out.push(4);
                v.iter().for_each(|f| out.extend(f.to_le_bytes()));
            }
            Variant::UInt(u) => {
                out.push(5);
                out.extend(u.to_le_bytes());
            }
            Variant::Rect(r) => {
                out.push(8);
                r.iter().for_each(|f| out.extend(f.to_le_bytes()));
            }
            Variant::Int(i) => {
                out.push(9);
                out.extend(i.to_le_bytes());
            }
            Variant::UInt64(u) => {
                out.push(10);
                out.extend(u.to_le_bytes());
            }
        }
    }
    out
}

/// A type-4 subtype-1 callback packet, as the server sends it.
pub fn callback_packet(net_id: i32, delay: i32, slots: &[Variant]) -> Vec<u8> {
    let extension = encode(slots);
    let mut b = vec![0u8; 60];
    b[0] = 4;
    b[4] = 1;
    b[8..12].copy_from_slice(&net_id.to_le_bytes());
    b[16..20].copy_from_slice(&8u32.to_le_bytes());
    b[24..28].copy_from_slice(&delay.to_le_bytes());
    b[56..60].copy_from_slice(&(extension.len() as u32).to_le_bytes());
    b.extend(extension);
    b
}

/// Builds a fake incoming packet. `@me` names the local avatar's net ID.
pub fn fake_packet(command: &str, local: Option<i32>, profile: ProtocolVersion) -> Result<Vec<u8>, String> {
    let command = command.trim();
    let (verb, rest) = command.split_once(' ').unwrap_or((command, ""));
    match verb {
        "call" => {
            let mut args = split_args(rest).into_iter().peekable();
            let mut net_id = -1;
            let mut delay = 0;
            while let Some(word) = args.peek() {
                if word == "@me" {
                    net_id = local.ok_or("no local avatar")?;
                } else if let Some(n) = word.strip_prefix('@') {
                    net_id = n.parse().map_err(|_| "invalid @net id")?;
                } else if let Some(d) = word.strip_prefix("delay=") {
                    delay = d.parse().map_err(|_| "invalid delay")?;
                } else {
                    break;
                }
                args.next();
            }
            let name = args.next().ok_or("missing callback name")?;
            let mut slots = vec![Variant::String(name.trim_start_matches('"').as_bytes().to_vec())];
            for arg in args {
                slots.push(parse_variant(&arg)?);
            }
            let limit = if profile == ProtocolVersion::Modern562 { 7 } else { 6 };
            if slots.len() > limit {
                return Err(format!("at most {} arguments", limit - 1));
            }
            Ok(callback_packet(net_id, delay, &slots))
        }
        "text" => {
            let (kind, body) = rest.trim().split_once(' ').ok_or("text <type> <body>")?;
            Ok(wire::text_packet(number(Some(kind), "text type")?, &unescape(body)))
        }
        "hex" => hex(rest),
        _ => Err(format!("unknown command; {INJECT_HELP}")),
    }
}

/// A native trajectory loaded from a native-parity trace file.
pub struct Trace {
    pub name: String,
    /// Start position, then (dt seconds, input, native position after the update).
    pub start: [f32; 2],
    pub rows: Vec<(f32, crate::avatar::Input, [f32; 2])>,
}

pub fn load_traces(path: &std::path::Path) -> Result<Vec<Trace>, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let json: serde_json::Value = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
    let traces = json["traces"].as_object().ok_or("no \"traces\" object in the file")?;
    let f = |v: &serde_json::Value, i: usize| v[i].as_f64().unwrap_or(0.) as f32;
    let mut out = Vec::new();
    for (name, trace) in traces {
        let start = &trace["start"];
        let Some(rows) = trace["rows"].as_array() else { continue };
        let on = |row: &serde_json::Value, i: usize| row[i].as_u64().unwrap_or(0) != 0;
        out.push(Trace {
            name: name.clone(),
            start: [f(start, 0) + f(start, 4), f(start, 1) + f(start, 5)],
            rows: rows
                .iter()
                .map(|row| {
                    (
                        f(row, 0) / 1000.,
                        crate::avatar::Input { left: on(row, 1), right: on(row, 2), jump: on(row, 3), jump_pressed: on(row, 4) },
                        [f(row, 6) + f(row, 10), f(row, 7) + f(row, 11)],
                    )
                })
                .collect(),
        });
    }
    if out.is_empty() {
        return Err("the file has no traces".into());
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn credentials_never_reach_the_viewer() {
        let packet = wire::text_packet(2, "protocol|1\ntankIDName|someone\ntankIDPass|secret\nltoken|abc\naction|join\n");
        let (text, _) = summary(&packet, ProtocolVersion::Legacy2994);
        assert!(!text.contains("secret") && !text.contains("abc") && !text.contains("someone"));
        assert!(text.contains("action|join"), "{text}");
    }

    #[test]
    fn fake_callback_round_trips_through_the_session_decoder() {
        let bytes = fake_packet("call @me OnSetPos v2:96,128", Some(7), ProtocolVersion::Legacy2994).unwrap();
        let Message::Update(update) = wire::decode(&bytes).unwrap() else { panic!() };
        assert_eq!((update.subtype, update.net_id), (1, 7));
        let slots = wire::variants(update.extension).unwrap();
        assert_eq!(slots[0], Some(Variant::String(b"OnSetPos".to_vec())));
        assert_eq!(slots[1], Some(Variant::Vec2([96., 128.])));
        let console = fake_packet("call OnConsoleMessage \"hello there\" 5 u:3", None, ProtocolVersion::Legacy2994).unwrap();
        let Message::Update(update) = wire::decode(&console).unwrap() else { panic!() };
        let slots = wire::variants(update.extension).unwrap();
        assert_eq!(slots[1], Some(Variant::String(b"hello there".to_vec())));
        assert_eq!(slots[2], Some(Variant::Int(5)));
        assert_eq!(slots[3], Some(Variant::UInt(3)));
        assert!(fake_packet("call @me OnSetPos", None, ProtocolVersion::Legacy2994).is_err());
    }

    #[test]
    fn raw_commands() {
        let (bytes, _) = raw_packet("action respawn").unwrap();
        assert_eq!(bytes, wire::text_packet(2, "action|respawn\n"));
        let (tile, _) = raw_packet("tile 3 18 4 5").unwrap();
        assert_eq!(tile, crate::interaction::request(3, 18, [0.; 2], [4, 5]));
        assert_eq!(raw_packet("hex 0a ff").unwrap().0, vec![10, 255]);
        assert!(raw_packet("bogus").is_err());
    }
}
