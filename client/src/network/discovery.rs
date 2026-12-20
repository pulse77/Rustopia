//! Unauthenticated endpoint discovery used by the Windows 2.994 Connect path.
//!
//! Recovered from the supplied reference evidence:
//! - `InitConnection` posts `version`, `platform` and `protocol` 63 through an
//!   `HTTPComponent`; the normal path is `growtopia/server_data.php`.
//! - Live loopback sessions with the native client recorded
//!   `POST /growtopia/server_data.php HTTP/1.0`, `Host: growtopia1.com`,
//!   `Content-Type: application/x-www-form-urlencoded`,
//!   `Content-Length: 38` and body `version=2%2E994&platform=0&protocol=63`.
//! - `ServerInfoHTTPFinish` reads pipe-separated `server`, `port`, `maint`,
//!   `type`, `beta_*` and `meta` values and refuses to connect while a
//!   maintenance message is present.
//!
//! The modern private path uses the same form as official_login, over local HTTP.
//! Public HTTPS discovery and web authentication stay in official_login.

use std::{
    io::{Read, Write},
    net::{SocketAddr, TcpStream, ToSocketAddrs},
    sync::mpsc::{self, Receiver, TryRecvError},
    time::Duration,
};

pub const DEFAULT_HOST: &str = "growtopia1.com";
pub const DEFAULT_PORT: u16 = 80;
pub const PATH: &str = "/growtopia/server_data.php";
/// Recovered discovery protocol word; distinct from `NetGame` login protocol
/// only in that the reference uses the same value 63 for 2.994.
pub const DISCOVERY_PROTOCOL: u32 = 63;
const MAX_RESPONSE: usize = 64 * 1024;

/// Where the Connect action should obtain its game endpoint.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Target {
    /// The configured field already names a game endpoint.
    Direct(SocketAddr),
    /// Run `server_data.php` against this HTTP endpoint first.
    Discover { host: String, port: u16 },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Located {
    pub endpoint: SocketAddr,
    pub server: String,
    pub port: u16,
    pub server_type: i32,
    /// Server-supplied metadata forwarded to the login payload, if printable.
    pub meta: Option<String>,
    /// `proto` key (5.63 code at 140b08c6c stores it at NetGame+0xdc0); 0 when absent.
    pub proto: u32,
}

/// Percent-encodes everything outside unreserved ASCII, matching the observed
/// `2%2E994` body rather than a permissive form encoder.
pub fn encode(value: &str) -> String {
    let mut out = String::new();
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_') {
            out.push(char::from(byte));
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

/// Observed discovery POST body for the 2.994 profile.
pub fn request_body(version: &str) -> String {
    format!(
        "version={}&platform=0&protocol={DISCOVERY_PROTOCOL}",
        encode(version)
    )
}

fn request_bytes(host: &str, body: &str) -> Vec<u8> {
    format!(
        "POST {PATH} HTTP/1.0\r\nAccept: */*\r\nHost: {host}\r\nContent-Type: application/x-www-form-urlencoded\r\nContent-Length: {}\r\n\r\n{body}",
        body.len()
    )
    .into_bytes()
}

/// Splits `HOST`, `HOST:PORT` or `[IPV6]:PORT`. A bare IPv4 literal is accepted
/// as a discovery host; use a port for a direct game endpoint.
pub fn parse_host_port(text: &str, default_port: u16) -> Result<(String, u16), String> {
    let text = text.trim();
    if text.is_empty() || text.len() > 300 || text.chars().any(|c| c.is_control() || c == ' ') {
        return Err("Enter a discovery host such as growtopia1.com".into());
    }
    if let Some(rest) = text.strip_prefix('[') {
        let (host, tail) = rest
            .split_once(']')
            .ok_or("IPv6 discovery host is missing its closing bracket")?;
        if host.is_empty() {
            return Err("IPv6 discovery host is empty".into());
        }
        let port = match tail.strip_prefix(':') {
            Some(port) => port.parse().map_err(|_| "discovery port must be numeric")?,
            None if tail.is_empty() => default_port,
            None => return Err("unexpected characters after IPv6 discovery host".into()),
        };
        return Ok((host.to_string(), port));
    }
    match text.rsplit_once(':') {
        Some((host, port)) if !host.is_empty() && !host.contains(':') => {
            let port = port.parse().map_err(|_| "discovery port must be numeric")?;
            Ok((host.to_string(), port))
        }
        _ => Ok((text.to_string(), default_port)),
    }
}

/// Chooses direct connection or discovery from the editable server field.
/// Hostnames must contain a dot or be `localhost`, so a short typo still
/// reports the IP:port guidance instead of being treated as DNS input.
pub fn target(text: &str, fallback: Option<(&str, u16)>) -> Result<Target, String> {
    let text = text.trim();
    if text.is_empty() {
        return Ok(match fallback {
            Some((host, port)) => Target::Discover {
                host: host.into(),
                port,
            },
            // The native client clears the field and relies on the discovery
            // host plus the documented hosts-file override.
            None => Target::Discover {
                host: DEFAULT_HOST.into(),
                port: DEFAULT_PORT,
            },
        });
    }
    if let Ok(endpoint) = text.parse::<SocketAddr>() {
        return Ok(Target::Direct(endpoint));
    }
    let (host, port) = parse_host_port(text, DEFAULT_PORT)?;
    if host == "localhost" || host.contains('.') {
        return Ok(Target::Discover { host, port });
    }
    Err(
        "Enter a server as IP:port (IPv6: [IP]:port) or a discovery host such as growtopia1.com"
            .into(),
    )
}

/// Parses the recovered `server_data.php` body. Unknown keys are ignored; the
/// maintenance text is reported instead of connecting, matching the native
/// completion handler.
pub fn parse_response(bytes: &[u8]) -> Result<Located, String> {
    let text = std::str::from_utf8(bytes).map_err(|_| "discovery response is not UTF-8")?;
    let text = text.trim_start_matches('\u{feff}');
    let mut server = None::<String>;
    let mut port = None::<u16>;
    let mut server_type = 0i32;
    let mut maint = None::<String>;
    let mut meta = None::<String>;
    let mut proto = 0u32;
    for line in text.lines() {
        let line = line.trim_end_matches('\r').trim();
        if line.is_empty() {
            continue;
        }
        let Some((key, value)) = line.split_once('|') else {
            continue;
        };
        match key {
            "server" => server = Some(value.trim().to_string()),
            "port" => {
                port = Some(
                    value
                        .trim()
                        .parse()
                        .map_err(|_| "discovery port is not numeric")?,
                )
            }
            "type" => server_type = value.trim().parse().unwrap_or(0),
            "maint" => maint = Some(value.to_string()),
            "meta" => meta = Some(value.trim().to_string()),
            "proto" => proto = value.trim().parse().unwrap_or(0),
            _ => {}
        }
    }
    if let Some(maint) = maint.filter(|text| !text.trim().is_empty()) {
        return Err(format!("Server maintenance: {maint}"));
    }
    let server = server
        .filter(|server| !server.is_empty())
        .ok_or("discovery response did not name a server")?;
    let port = port.ok_or("discovery response did not name a port")?;
    if port == 0 {
        return Err("discovery returned port 0".into());
    }
    let meta = meta.filter(|meta| {
        !meta.is_empty()
            && meta.len() <= 256
            && meta
                .bytes()
                .all(|b| b.is_ascii_graphic() && b != b'|' && b != b'\\')
    });
    let endpoint = resolve(&server, port)?;
    if !crate::network::is_private_endpoint(endpoint) {
        return Err(
            "discovery returned a public endpoint; private-fixture policy blocks it".into(),
        );
    }
    Ok(Located {
        endpoint,
        server,
        port,
        server_type,
        meta,
        proto,
    })
}

fn resolve(host: &str, port: u16) -> Result<SocketAddr, String> {
    if let Ok(ip) = host.parse() {
        return Ok(SocketAddr::new(ip, port));
    }
    let mut addresses = (host, port)
        .to_socket_addrs()
        .map_err(|error| format!("cannot resolve {host}: {error}"))?;
    addresses
        .next()
        .ok_or_else(|| format!("{host} resolved to no addresses"))
}

fn http_body(response: &[u8]) -> Result<&[u8], String> {
    let split = response
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .ok_or("discovery response has no header terminator")?;
    let header = &response[..split];
    let header = std::str::from_utf8(header).map_err(|_| "discovery header is not UTF-8")?;
    let mut lines = header.lines();
    let status = lines.next().unwrap_or_default();
    if !status.starts_with("HTTP/1.") || !status.split_whitespace().any(|word| word == "200") {
        return Err(format!(
            "discovery request failed: {}",
            status.chars().take(120).collect::<String>()
        ));
    }
    Ok(&response[split + 4..])
}

/// Performs one blocking discovery request. Bounded so a stalled HTTP endpoint
/// cannot hang the caller; the GUI runs this on a worker thread.
pub fn locate(host: &str, port: u16, version: &str) -> Result<Located, String> {
    if port == 0 {
        return Err("discovery port must be nonzero".into());
    }
    let endpoint = resolve(host, port)?;
    if version != "2.994" && !crate::network::is_private_endpoint(endpoint) {
        return Err("modern HTTP discovery requires a private endpoint".into());
    }
    let mut stream = TcpStream::connect_timeout(&endpoint, Duration::from_secs(4))
        .map_err(|error| format!("cannot reach discovery endpoint {endpoint}: {error}"))?;
    stream
        .set_read_timeout(Some(Duration::from_secs(4)))
        .map_err(|error| error.to_string())?;
    stream
        .set_write_timeout(Some(Duration::from_secs(4)))
        .map_err(|error| error.to_string())?;
    let body = if version == "2.994" {
        request_body(version)
    } else {
        format!("platform=0&protocol={}&version={version}", crate::protocol::ProtocolVersion::Modern562.number())
    };
    stream
        .write_all(&request_bytes(host, &body))
        .map_err(|error| format!("discovery request failed: {error}"))?;
    let mut response = Vec::new();
    let mut buffer = [0u8; 4096];
    loop {
        match stream.read(&mut buffer) {
            Ok(0) => break,
            Ok(count) => {
                if response.len() + count > MAX_RESPONSE {
                    return Err("discovery response exceeds 64 KiB".into());
                }
                response.extend_from_slice(&buffer[..count]);
            }
            Err(error) if error.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(error) => return Err(format!("discovery read failed: {error}")),
        }
    }
    parse_response(http_body(&response)?)
}

/// Off-thread discovery so a slow or unreachable HTTP endpoint cannot stall
/// title rendering or input.
pub struct Job {
    result: std::sync::Mutex<Receiver<Result<Located, String>>>,
}
impl Job {
    pub fn start(host: String, port: u16, version: String) -> Self {
        let (sender, result) = mpsc::channel();
        std::thread::spawn(move || {
            let _ = sender.send(locate(&host, port, &version));
        });
        Self {
            result: std::sync::Mutex::new(result),
        }
    }
    pub fn poll(&mut self) -> Option<Result<Located, String>> {
        let result = self
            .result
            .get_mut()
            .unwrap_or_else(|error| error.into_inner());
        match result.try_recv() {
            Ok(result) => Some(result),
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => Some(Err("discovery worker stopped".into())),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn observed_request_is_reproduced_exactly() {
        let body = request_body("2.994");
        assert_eq!(body, "version=2%2E994&platform=0&protocol=63");
        let request = String::from_utf8(request_bytes("growtopia1.com", &body)).unwrap();
        assert_eq!(
            request,
            "POST /growtopia/server_data.php HTTP/1.0\r\nAccept: */*\r\nHost: growtopia1.com\r\nContent-Type: application/x-www-form-urlencoded\r\nContent-Length: 38\r\n\r\nversion=2%2E994&platform=0&protocol=63"
        );
    }

    #[test]
    fn fixture_response_yields_the_loopback_endpoint() {
        let body = b"server|127.0.0.1\nport|17091\ntype|1\nbeta_server|127.0.0.1\nbeta_port|17091\nbeta_type|1\nmeta|localhost\nRTENDMARKERBS1001\n";
        let located = parse_response(body).unwrap();
        assert_eq!(located.endpoint, "127.0.0.1:17091".parse().unwrap());
        assert_eq!(located.server_type, 1);
        assert_eq!(located.meta.as_deref(), Some("localhost"));
    }

    #[test]
    fn maintenance_text_stops_connection() {
        let error =
            parse_response(b"server|127.0.0.1\nport|17091\nmaint|Back in an hour\n").unwrap_err();
        assert!(error.contains("maintenance"));
        assert!(error.contains("Back in an hour"));
    }

    #[test]
    fn missing_or_malformed_endpoint_fields_are_rejected() {
        assert!(parse_response(b"maint|\n").unwrap_err().contains("server"));
        assert!(
            parse_response(b"server|127.0.0.1\nport|abc\n")
                .unwrap_err()
                .contains("port")
        );
        assert!(
            parse_response(b"server|127.0.0.1\nport|0\n")
                .unwrap_err()
                .contains("port 0")
        );
    }

    #[test]
    fn public_discovered_endpoints_are_rejected() {
        let error = parse_response(b"server|8.8.8.8\nport|17091\n").unwrap_err();
        assert!(error.contains("public endpoint"), "{error}");
    }

    #[test]
    fn meta_is_forwarded_only_when_printable() {
        assert_eq!(
            parse_response(b"server|127.0.0.1\nport|17091\nmeta|local host\n")
                .unwrap()
                .meta,
            None
        );
        assert_eq!(
            parse_response(b"server|127.0.0.1\nport|17091\nmeta|a|b\n")
                .unwrap()
                .meta,
            None
        );
    }

    #[test]
    fn host_port_and_target_selection_keep_typos_actionable() {
        assert_eq!(
            parse_host_port("growtopia1.com", 80).unwrap(),
            ("growtopia1.com".into(), 80)
        );
        assert_eq!(
            parse_host_port("[::1]:17092", 80).unwrap(),
            ("::1".into(), 17092)
        );
        assert_eq!(parse_host_port("::1", 80).unwrap(), ("::1".into(), 80));
        assert!(matches!(
            target("127.0.0.1:17091", None).unwrap(),
            Target::Direct(_)
        ));
        assert_eq!(
            target("growtopia1.com", None).unwrap(),
            Target::Discover {
                host: "growtopia1.com".into(),
                port: 80
            }
        );
        assert_eq!(
            target("", Some(("127.0.0.1", 17092))).unwrap(),
            Target::Discover {
                host: "127.0.0.1".into(),
                port: 17092
            }
        );
        assert_eq!(
            target("", None).unwrap(),
            Target::Discover {
                host: DEFAULT_HOST.into(),
                port: DEFAULT_PORT
            }
        );
        let error = target("invalid", None).unwrap_err();
        assert!(error.contains("IP:port"));
    }
}
