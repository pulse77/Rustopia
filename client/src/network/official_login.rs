//! Minimal Grow ID HTTPS token flow: discovery request, dashboard redirect
//! chain, and the opaque-token validate exchange.
//!
//! The password is submitted only to the official Grow ID validate endpoint.
//! The returned opaque token is kept in memory and is never printed.
use reqwest::blocking::Client;
use reqwest::header::{HeaderMap, HeaderName, HeaderValue, LOCATION, SET_COOKIE};
use serde_json::Value;
use std::net::{SocketAddr, ToSocketAddrs};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const UBI_AGENT: &str = "UbiServices_SDK_2022.Release.9_PC64_ansi_static";
const BROWSER_AGENT: &str = "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko)";
const VAL_KEY: &str = "40db4045f2d8c572efe8c4a060605726";
const VALIDATE_URL: &str = "https://login.growtopiagame.com/player/growid/login/validate";
use crate::protocol::ProtocolVersion;
const FHASH: i32 = -716_928_004;

pub struct OfficialLogin {
    pub endpoint: SocketAddr,
    pub login_url: String,
    pub meta: String,
    pub maintenance: Option<String>,
    pub token: String,
    pub account: String,
}

#[derive(Clone)]
struct Cookie {
    domain: String,
    name: String,
    value: String,
}

#[derive(Default)]
struct Jar(Vec<Cookie>);

impl Jar {
    fn absorb(&mut self, host: &str, headers: &HeaderMap) {
        for value in headers.get_all(SET_COOKIE) {
            let Ok(text) = value.to_str() else { continue };
            let mut parts = text.split(';');
            let Some(pair) = parts.next() else { continue };
            let Some((name, value)) = pair.trim().split_once('=') else { continue };
            let mut domain = host.to_ascii_lowercase();
            let mut expired = false;
            for attribute in parts {
                let attribute = attribute.trim();
                let Some((key, value)) = attribute.split_once('=') else { continue };
                if key.eq_ignore_ascii_case("domain") {
                    domain = value.trim_start_matches('.').to_ascii_lowercase();
                } else if key.eq_ignore_ascii_case("max-age") {
                    expired = value.parse::<i64>().map_or(false, |age| age <= 0);
                }
            }
            self.0.retain(|cookie| !(cookie.domain == domain && cookie.name == name));
            if !expired && !value.is_empty() && value != "deleted" {
                self.0.push(Cookie {
                    domain,
                    name: name.to_string(),
                    value: value.to_string(),
                });
            }
        }
    }

    fn header(&self, host: &str) -> Option<String> {
        let host = host.to_ascii_lowercase();
        let values: Vec<String> = self
            .0
            .iter()
            .filter(|cookie| {
                host == cookie.domain
                    || (host.ends_with(&cookie.domain)
                        && host.as_bytes().get(host.len().saturating_sub(cookie.domain.len() + 1)) == Some(&b'.'))
            })
            .map(|cookie| format!("{}={}", cookie.name, cookie.value))
            .collect();
        (!values.is_empty()).then(|| values.join("; "))
    }
}

struct HttpResponse {
    status: reqwest::StatusCode,
    body: String,
    final_url: String,
}

struct Http<'a> {
    cancel: &'a std::sync::atomic::AtomicBool,
    client: Client,
    jar: Jar,
    /// Every `Set-Cookie` received, with its URL, for a browser to take over.
    set_cookies: Vec<(String, String)>,
}

impl<'a> Http<'a> {
    fn new(cancel: &'a std::sync::atomic::AtomicBool) -> Result<Self, String> {
        let client = Client::builder()
            .timeout(Duration::from_secs(20))
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .map_err(|error| error.to_string())?;
        Ok(Self { cancel, client, jar: Jar::default(), set_cookies: Vec::new() })
    }

    fn get(&mut self, url: &str, agent: &str) -> Result<HttpResponse, String> {
        self.send("GET", url, agent, "", &[])
    }

    fn post(
        &mut self,
        url: &str,
        agent: &str,
        body: String,
        headers: &[(&str, &str)],
    ) -> Result<HttpResponse, String> {
        self.send("POST", url, agent, &body, headers)
    }

    /// Port of `Net::HttpClient::Send`: retain cookies and follow up to eight
    /// Location redirects. 301/302/303 become GET; 307/308 preserve the body.
    fn send(
        &mut self,
        method: &str,
        url: &str,
        agent: &str,
        body: &str,
        headers: &[(&str, &str)],
    ) -> Result<HttpResponse, String> {
        let credential_request = url == VALIDATE_URL;
        let mut method = method.to_string();
        let mut url = url.to_string();
        let mut body = body.to_string();
        for _ in 0..8 {
            if self.cancel.load(std::sync::atomic::Ordering::Relaxed) {
                return Err("Sign-in cancelled.".into());
            }
            let host = trusted_host(&url)?;
            if method == "POST" && credential_request
                && url != VALIDATE_URL
            {
                return Err("Refusing to forward account details on redirect.".into());
            }
            let mut request = self
                .client
                .request(method.parse().map_err(|_| "invalid HTTP method")?, &url)
                .header("User-Agent", agent)
                .header("Accept", "*/*");
            if let Some(cookies) = self.jar.header(&host) {
                request = request.header("Cookie", cookies);
            }
            for (name, value) in headers {
                request = request.header(
                    HeaderName::from_bytes(name.as_bytes()).map_err(|_| "invalid HTTP header name")?,
                    HeaderValue::from_str(value).map_err(|_| "invalid HTTP header value")?,
                );
            }
            if method == "POST" {
                request = request
                    .header("Content-Type", "application/x-www-form-urlencoded")
                    .body(body.clone());
            }
            let response = request.send().map_err(|error| {
                if error.is_timeout() { "timeout" }
                else if error.is_connect() { "connection" }
                else { "HTTPS request failed" }
            })?;
            self.jar.absorb(&host, response.headers());
            self.set_cookies.extend(response.headers().get_all(SET_COOKIE).iter()
                .filter_map(|value| value.to_str().ok())
                .map(|value| (url.clone(), value.to_owned())));
            let status = response.status();
            let location = response.headers().get(LOCATION).and_then(|value| value.to_str().ok()).map(str::to_string);
            if matches!(status.as_u16(), 301 | 302 | 303 | 307 | 308) {
                if let Some(location) = location {
                    url = resolve_url(&url, &location)?;
                    if status.as_u16() != 307 && status.as_u16() != 308 {
                        method = "GET".into();
                        body.clear();
                    }
                    continue;
                }
            }
            let text = read_response(response)?;
            return Ok(HttpResponse { status, body: text, final_url: url });
        }
        Err("too many HTTP redirects".into())
    }
}

fn read_response(reader: impl std::io::Read) -> Result<String, String> {
    use std::io::Read;
    const LIMIT: u64 = 4 * 1024 * 1024;
    let mut bytes = Vec::new();
    reader.take(LIMIT + 1).read_to_end(&mut bytes).map_err(|_| "Response read failed")?;
    if bytes.len() as u64 > LIMIT {
        return Err("Sign-in response too large".into());
    }
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}

#[test]
fn oversized_response_is_rejected() {
    assert!(read_response(std::io::repeat(0)).is_err());
}

pub(crate) fn trusted_host(url: &str) -> Result<String, String> {
    let parsed = reqwest::Url::parse(url).map_err(|_| "Invalid sign-in URL")?;
    if parsed.scheme() != "https" || parsed.port().is_some()
        || !parsed.username().is_empty() || parsed.password().is_some()
        || !matches!(parsed.host_str(), Some("www.growtopia1.com" | "www.growtopia2.com" | "login.growtopiagame.com"))
    {
        return Err("Unexpected sign-in destination.".into());
    }
    Ok(parsed.host_str().unwrap().to_owned())
}

fn resolve_url(base: &str, location: &str) -> Result<String, String> {
    if location.starts_with("https://") || location.starts_with("http://") {
        return Ok(location.to_string());
    }
    let scheme_end = base.find("://").ok_or("invalid redirect base URL")?;
    let authority_start = scheme_end + 3;
    let path_start = base[authority_start..]
        .find(['/', '?'])
        .map(|at| authority_start + at)
        .unwrap_or(base.len());
    let origin = &base[..path_start];
    if location.starts_with('/') {
        return Ok(format!("{origin}{location}"));
    }
    let path = &base[path_start..];
    let directory = path.rsplit_once('/').map_or("/", |(directory, _)| directory);
    Ok(format!("{origin}{directory}/{location}"))
}

pub(crate) fn md5_hex(text: &str) -> String {
    use md5::{Digest, Md5};
    Md5::digest(text.as_bytes()).iter().map(|byte| format!("{byte:02X}")).collect()
}

pub(crate) fn hash_string(text: &str) -> i32 {
    let mut hash = 0x5555_5555u32;
    let step = |hash: &mut u32, byte: u8| {
        *hash = hash.rotate_left(5).wrapping_add(byte as u32);
    };
    for byte in text.bytes() { step(&mut hash, byte); }
    step(&mut hash, 0);
    hash as i32
}

/// Native `HashString(data, len)` with an explicit length (5.63 0x140d076d0): the
/// same rotate-and-add as [`hash_string`] but without the trailing NUL step. Packet
/// 24, `fhash` and `zf` use this form; [`hash_string`] gives a different value.
pub(crate) fn hash_bytes(data: &[u8]) -> u32 {
    data.iter()
        .fold(0x5555_5555u32, |hash, &byte| hash.rotate_left(5).wrapping_add(byte as u32))
}

pub(crate) fn klv(version: &str, protocol: &str, rid: &str, hash: i32) -> String {
    const K1: &str = "832aac071ffbcfc15bfe1d0a7ad15221";
    const K2: &str = "709296ddd04fc4074a7b443ecc0799aa";
    const K3: &str = "623de1e8fff22a2b3e0d7e01593e7c22";
    const K4: &str = "bb835e5a57e6c88e2449499ca487ced2";
    const K5: &str = "ea76e4d6009282186063fe9465f2d9ab";
    let combined = format!(
        "{}{K1}{}{K2}{K3}{}{K4}{}{K5}",
        md5_hex(&md5_hex(version)),
        md5_hex(&md5_hex(&md5_hex(protocol))),
        md5_hex(&md5_hex(rid)),
        md5_hex(&md5_hex(&hash.to_string()))
    );
    md5_hex(&combined)
}

pub(crate) fn make_rid() -> String {
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos();
    format!("{:016X}{:016X}", 0u64, nanos as u64)
}

fn html_decode(text: &str) -> String {
    text.replace("&amp;", "&")
        .replace("&quot;", "\"")
        .replace("&#039;", "'")
        .replace("&#39;", "'")
        .replace("&#x27;", "'")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
}

fn enclosing_tag(html: &str, position: usize) -> Option<&str> {
    let open = html[..position].rfind('<')?;
    let close = html[position..].find('>')? + position;
    Some(&html[open..=close])
}

fn attribute(tag: &str, name: &str) -> Option<String> {
    for quote in ['"', '\''] {
        let needle = format!("{name}={quote}");
        let mut search = tag;
        while let Some(at) = search.find(&needle) {
            if at > 0 && !search.as_bytes()[at - 1].is_ascii_whitespace() {
                search = &search[at + needle.len()..];
                continue;
            }
            let rest = &search[at + needle.len()..];
            let end = rest.find(quote)?;
            return Some(html_decode(&rest[..end]));
        }
    }
    None
}

fn grow_link(html: &str) -> Option<String> {
    // Dashboard variants use different quote styles and HTML entities.
    html.match_indices("optionChose").find_map(|(at, _)| {
        let tag = enclosing_tag(html, at)?;
        let handler = html_decode(tag);
        let call = handler.split_once("optionChose")?.1.trim_start().strip_prefix('(')?;
        let argument = call.split_once(')')?.0.trim();
        if !matches!(argument, "'Grow'" | "\"Grow\"") {
            return None;
        }
        attribute(tag, "href").filter(|link| !link.trim().is_empty())
    })
}

fn csrf_token(html: &str) -> Option<String> {
    for marker in ["name=\"_token\"", "name='_token'"] {
        if let Some(at) = html.find(marker) {
            if let Some(token) = attribute(enclosing_tag(html, at)?, "value").filter(|token| !token.is_empty()) {
                return Some(token);
            }
        }
    }
    None
}

fn danger_text(html: &str) -> Option<String> {
    let at = html.find("text-danger-wrapper")?;
    let start = html[at..].find('>')? + at;
    let end = html[start + 1..].find('<')? + start + 1;
    let text = html_decode(html[start + 1..end].trim());
    (!text.is_empty()).then_some(text)
}

fn form_encode(value: &str) -> String {
    let mut out = String::new();
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            out.push(char::from(byte));
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

fn json_message(body: &str, fallback: &str) -> String {
    serde_json::from_str::<Value>(body)
        .ok()
        .and_then(|json| json.get("message").and_then(|value| value.as_str()).map(str::to_string))
        .unwrap_or_else(|| fallback.to_string())
}

pub fn probe(account: &str, password: &str) -> Result<OfficialLogin, String> {
    sign_in(account, password, &std::sync::atomic::AtomicBool::new(false))
        .map_err(|failure| failure.message())
}

// Only fixed labels and numeric response codes can reach the UI or disk.
// Never pass through service text, request errors, URLs or headers.
#[derive(Debug)]
pub(crate) struct Failure {
    stage: &'static str,
    reason: &'static str,
    status: Option<u16>,
}

impl Failure {
    fn at(stage: &'static str) -> Self {
        Self { stage, reason: "request failed", status: None }
    }

    fn response(&mut self, response: &HttpResponse, reason: &'static str) {
        self.status = Some(response.status.as_u16());
        self.reason = if response.status.is_success() { reason } else { "HTTP error" };
    }

    fn classify(mut self, error: &str) -> Self {
        match error {
            "Unexpected sign-in destination." => self.reason = "untrusted destination blocked",
            "Refusing to forward account details on redirect." => self.reason = "unsafe redirect blocked",
            "too many HTTP redirects" => self.reason = "redirect limit reached",
            "timeout" => self.reason = "request timed out",
            "connection" => self.reason = "could not establish HTTPS connection",
            _ => {}
        }
        self
    }

    pub(crate) fn message(&self) -> String {
        let code = self.status.map(|s| format!(" (HTTP {s})")).unwrap_or_default();
        format!("Grow ID - {}{}: {}.", self.stage, code, self.reason)
    }

    pub(crate) fn retryable(&self) -> bool {
        matches!(self.status, Some(408 | 500 | 502 | 503 | 504))
            || matches!(self.reason, "request timed out" | "could not establish HTTPS connection")
            || (self.status.is_none() && self.stage == "server address lookup" && self.reason == "request failed")
            || (self.stage == "account selection" && self.status == Some(200)
                && matches!(self.reason, "missing Grow ID option" | "dashboard unavailable"))
    }

    pub(crate) fn record(&self) {
        super::auth::diagnostics::record_failure(self);
    }
}

pub(crate) fn sign_in(account: &str, password: &str, cancel: &std::sync::atomic::AtomicBool) -> Result<OfficialLogin, Failure> {
    let mut failure = Failure::at("HTTPS setup");
    try_sign_in(account, password, cancel, &mut failure).map_err(|error| failure.classify(&error))
}

/// A page fetched for a browser that cannot POST a navigation itself.
#[cfg(target_os = "linux")]
pub(crate) struct Posted {
    pub body: String,
    pub final_url: String,
    pub set_cookies: Vec<(String, String)>,
}

#[cfg(target_os = "linux")]
pub(crate) fn post_page(url: &str, agent: &str, body: String) -> Result<Posted, String> {
    let cancel = std::sync::atomic::AtomicBool::new(false);
    let mut http = Http::new(&cancel)?;
    let response = http.post(url, agent, body, &[])?;
    if !response.status.is_success() {
        return Err(format!("HTTP {}", response.status.as_u16()));
    }
    Ok(Posted { body: response.body, final_url: response.final_url, set_cookies: http.set_cookies })
}

/// Where the login page and game server are for this attempt. One discovery
/// response supplies both, so a token is never sent to another route.
pub(crate) struct Route {
    pub endpoint: SocketAddr,
    pub login_url: String,
    pub meta: String,
    pub maintenance: Option<String>,
}

#[cfg(any(windows, target_os = "linux"))]
pub(crate) fn route(cancel: &std::sync::atomic::AtomicBool) -> Result<Route, Failure> {
    let mut failure = Failure::at("HTTPS setup");
    Http::new(cancel)
        .and_then(|mut http| discover(&mut http, &mut failure))
        .map_err(|error| failure.classify(&error))
}

fn discovery_text(http: &mut Http, failure: &mut Failure) -> Result<String, String> {
    let profile = ProtocolVersion::Modern562;
    let game_version = profile.version();
    let protocol = profile.number().to_string();
    let discovery_body = format!("platform=0&protocol={protocol}&version={game_version}");
    let mut discovery = None;
    let mut last_error = String::new();
    for host in ["www.growtopia1.com", "www.growtopia2.com"] {
        let url = format!("https://{host}/growtopia/server_data.php");
        *failure = Failure::at("server discovery");
        match http.post(&url, UBI_AGENT, discovery_body.clone(), &[]) {
            Ok(response) if response.status.is_success() && (response.body.contains("server|") || active_maintenance(&response.body).is_some()) => {
                failure.response(&response, "invalid server information");
                discovery = Some(response.body);
                break;
            }
            Ok(response) => {
                failure.response(&response, "missing game server");
                last_error = "invalid discovery response".into();
            }
            Err(error) => last_error = error,
        }
    }
    discovery.ok_or_else(|| {
        if last_error.is_empty() { "server_data.php did not return a server".into() } else { last_error }
    })
}

fn fields(text: &str) -> impl Iterator<Item = (&str, &str)> {
    text.lines().take_while(|line| !line.starts_with("RTENDMARKERBS1001"))
        .filter_map(|line| line.split_once('|'))
        .map(|(key, value)| (key.trim(), value.trim()))
}

fn active_maintenance(text: &str) -> Option<&str> {
    fields(text).find_map(|(key, value)| (key == "maint" && !value.is_empty()).then_some(value))
}

fn discover(http: &mut Http, failure: &mut Failure) -> Result<Route, String> {
    let discovery = discovery_text(http, failure)?;
    if active_maintenance(&discovery).is_some() {
        failure.reason = "server under maintenance";
        return Err("Server maintenance".into());
    }
    let mut server = None;
    let mut port = None;
    let mut login_url = None;
    let mut meta = String::new();
    let maintenance = None;
    for (key, value) in fields(&discovery) {
        match key.trim() {
            "server" => server = Some(value.trim().to_string()),
            "port" => port = Some(value.trim().parse::<u16>().map_err(|_| "invalid discovery port")?),
            "loginurl" => login_url = Some(value.trim().to_string()),
            "meta" => meta = value.trim().to_string(),
            _ => {}
        }
    }
    let server = server.filter(|value| !value.is_empty()).ok_or("discovery did not name a server")?;
    let port = port.filter(|port| *port != 0).ok_or("discovery did not name a valid port")?;
    let login_url = login_url.filter(|value| !value.is_empty()).ok_or("discovery did not name a loginurl")?;
    *failure = Failure::at("server address lookup");
    let endpoint = format!("{server}:{port}")
        .to_socket_addrs()
        .map_err(|error| format!("resolve game endpoint: {error}"))?
        .next()
        .ok_or("game endpoint resolved to no address")?;
    Ok(Route { endpoint, login_url, meta, maintenance })
}

/// Exact LegacyToken dashboard field shape: pipe/newline records, not an
/// ampersand-separated form despite the historical Content-Type header.
pub(crate) fn dashboard_body(meta: &str, platform: u8) -> String {
    let profile = ProtocolVersion::Modern562;
    let game_version = profile.version();
    let protocol = profile.number().to_string();
    let rid = make_rid();
    let hash = hash_string("RT");
    let klv = klv(game_version, &protocol, &rid, hash);
    format!(
        "tankIDName|\ntankIDPass|\nrequestedName|\nf|1\nprotocol|{protocol}\ngame_version|{game_version}\ncbits|0\nplayer_age|22\nGDPR|1\nFCMToken|\ncategory|_-5100\ntotalPlaytime|0\nklv|{klv}\nmeta|{meta}\nfhash|{FHASH}\nrid|{rid}\nplatformID|{platform}\ndeviceVersion|0\ncountry|us\nhash|{hash}\nmac|02:00:00:00:00:00\nwk|NONE0\n"
    )
}

pub(crate) fn dashboard_url(login_url: &str) -> String {
    format!("https://{login_url}/player/login/dashboard?valKey={VAL_KEY}")
}

fn try_sign_in(account: &str, password: &str, cancel: &std::sync::atomic::AtomicBool, failure: &mut Failure) -> Result<OfficialLogin, String> {
    if account.is_empty() || password.is_empty() {
        return Err("account and password are required".into());
    }
    let mut http = Http::new(cancel)?;
    let Route { endpoint, login_url, meta, maintenance } = discover(&mut http, failure)?;
    let dashboard_body = dashboard_body(&meta, 2);
    let dashboard_url = dashboard_url(&login_url);
    *failure = Failure::at("account selection");
    let dashboard = http.post(&dashboard_url, BROWSER_AGENT, dashboard_body, &[])?;
    failure.response(&dashboard, "dashboard unavailable");
    if dashboard.body.trim_start().starts_with('{') {
        return Err(format!("dashboard returned an error: {}", json_message(&dashboard.body, "unknown dashboard error")));
    }
    failure.response(&dashboard, "missing Grow ID option");
    let grow_url = grow_link(&dashboard.body).ok_or_else(|| {
        format!("dashboard (HTTP {}) has no GrowID login link", dashboard.status)
    })?;
    failure.response(&dashboard, "invalid sign-in link");
    let grow_url = resolve_url(&dashboard.final_url, &grow_url)?;

    *failure = Failure::at("sign-in page");
    let page = http.get(&grow_url, BROWSER_AGENT)?;
    failure.response(&page, "missing form data");
    let csrf = csrf_token(&page.body).ok_or_else(|| {
        format!("login page (HTTP {}) has no CSRF token", page.status)
    })?;
    if cancel.load(std::sync::atomic::Ordering::Relaxed) {
        return Err("Sign-in cancelled.".into());
    }
    let validate_body = format!(
        "_token={}&growId={}&password={}",
        form_encode(&csrf),
        form_encode(account),
        form_encode(password)
    );
    *failure = Failure::at("account validation");
    let validate = http.post(
        VALIDATE_URL,
        BROWSER_AGENT,
        validate_body,
        &[("Origin", "https://login.growtopiagame.com"), ("Referer", &grow_url)],
    )?;

    failure.response(&validate, "unexpected response");
    if validate.body.trim_start().starts_with('{') {
        let json: Value = serde_json::from_str(&validate.body).map_err(|_| "login response was not valid JSON")?;
        failure.response(&validate, "no usable session returned");
        let token = json.get("token").and_then(|value| value.as_str()).unwrap_or("").to_string();
        if validate.status.is_success() && !token.is_empty() && !token.contains(['|', '\n', '\r', '\0']) {
            return Ok(OfficialLogin {
                endpoint,
                login_url,
                meta,
                maintenance,
                token,
                account: account.to_string(),
            });
        }
        return Err(format!("login response has no token: {}", json_message(&validate.body, "unknown login error")));
    }
    if let Some(danger) = danger_text(&validate.body) {
        return Err(danger);
    }
    Err(format!("login failed: unexpected response (HTTP {})", validate.status))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn diagnostics_exclude_response_body_and_url() {
        let mut failure = Failure::at("account validation");
        let response = HttpResponse {
            status: reqwest::StatusCode::TOO_MANY_REQUESTS,
            body: "sensitive response".into(),
            final_url: "https://example.invalid/?token=secret".into(),
        };
        failure.response(&response, "unexpected response");
        assert_eq!(failure.message(), "Grow ID - account validation (HTTP 429): HTTP error.");
    }

    #[test]
    fn sign_in_destinations_are_restricted() {
        assert!(trusted_host(VALIDATE_URL).is_ok());
        for url in ["http://login.growtopiagame.com/", "https://login.growtopiagame.com.evil.invalid/",
                    "https://login.growtopiagame.com@localhost/", "https://login.growtopiagame.com:444/"] {
            assert!(trusted_host(url).is_err());
        }
    }

    #[test]
    fn dashboard_variants_and_retry_classification() {
        for call in ["optionChose('Grow')", "optionChose( &quot;Grow&quot; )", "optionChose (&#39;Grow&#39;)"] {
            assert_eq!(grow_link(&format!("<a onclick=\"{call}\" href='/grow'>")).as_deref(), Some("/grow"));
        }
        assert!(grow_link("<a onclick=\"optionChose('Other')\" href='/other'>").is_none());
        let mut f = Failure::at("account selection");
        f.status = Some(200);
        f.reason = "missing Grow ID option";
        assert!(f.retryable());
        f.reason = "invalid sign-in link";
        assert!(!f.retryable());
        f.stage = "account validation";
        for status in [200, 400, 401, 403, 429] {
            f.status = Some(status);
            assert!(!f.retryable());
        }
    }

    #[test]
    fn hashes_have_reference_shape() {
        assert_eq!(hash_string("RT"), -1_431_569_110);
        assert_eq!(klv("5.62", "228", "00000000000000000000000000000001", 1).len(), 32);
    }

    #[test]
    fn redirects_resolve_like_the_reference_client() {
        assert_eq!(resolve_url("https://example.com/a/b?x=1", "/c").unwrap(), "https://example.com/c");
        assert_eq!(resolve_url("https://example.com/a/b?x=1", "c").unwrap(), "https://example.com/a/c");
    }
}

// Only accept the official dashboard's provider launch links. Never forward
// custom schemes, arbitrary hosts, or a return URL supplied by the user.
#[cfg(any(test, target_os = "ios"))]
fn provider_link(html: &str, apple: bool) -> Option<String> {
    let path = if apple { "/apple/redirect" } else { "/google/redirect" };
    html.match_indices("<a").find_map(|(at, _)| {
        if !html.as_bytes().get(at + 2)?.is_ascii_whitespace() {
            return None;
        }
        let tag = html[at..].split_once('>')?.0;
        let href = attribute(tag, "href")?;
        let url = reqwest::Url::parse(&href).ok()?;
        if trusted_host(&href).ok()? != "login.growtopiagame.com"
            || url.path() != path || url.fragment().is_some() {
            return None;
        }
        let mut pairs = url.query_pairs();
        let (key, value) = pairs.next()?;
        (key == "token" && !value.is_empty() && pairs.next().is_none()).then_some(href)
    })
}

/// One dashboard request and the cookies that belong to it, kept for the
/// exchange after the provider returns.
#[cfg(any(test, target_os = "ios"))]
pub(crate) struct ProviderLogin<'a> {
    pub route: Route,
    pub google: Option<String>,
    pub apple: Option<String>,
    http: Http<'a>,
}

#[cfg(any(test, target_os = "ios"))]
impl<'a> ProviderLogin<'a> {
    pub(crate) fn start(cancel: &'a std::sync::atomic::AtomicBool) -> Result<Self, Failure> {
        let mut failure = Failure::at("HTTPS setup");
        Self::open(cancel, &mut failure).map_err(|error| failure.classify(&error))
    }

    fn open(cancel: &'a std::sync::atomic::AtomicBool, failure: &mut Failure) -> Result<Self, String> {
        let mut http = Http::new(cancel)?;
        let route = discover(&mut http, failure)?;
        *failure = Failure::at("account selection");
        let page = http.post(&dashboard_url(&route.login_url), BROWSER_AGENT,
            dashboard_body(&route.meta, 0), &[])?;
        trusted_host(&page.final_url)?;
        let google = provider_link(&page.body, false);
        let apple = provider_link(&page.body, true);
        if google.is_none() && apple.is_none() {
            // Includes the intermittent "Please try login again." reply, which
            // clears on a later attempt.
            failure.response(&page, "dashboard unavailable");
            return Err("no provider link".into());
        }
        Ok(Self { route, google, apple, http })
    }

    /// Open a page in the dashboard's HTTP session and return its final text.
    pub(crate) fn get(&mut self, url: &str) -> Result<String, Failure> {
        let mut failure = Failure::at("sign-in result");
        let page = self.http.get(url, BROWSER_AGENT)
            .map_err(|error| Failure::at("sign-in result").classify(&error))?;
        if !page.status.is_success() {
            failure.response(&page, "HTTP error");
            return Err(failure);
        }
        Ok(page.body)
    }
}

/// Describes a sign-in callback by its field names and value lengths. Values
/// never appear: text that is not clearly a field name is only counted.
#[cfg(any(test, target_os = "ios"))]
pub(crate) fn callback_shape(url: &str) -> String {
    const ROUTE_WORDS: [&str; 16] = [
        "login", "logon", "token", "google", "apple", "callback", "auth", "success",
        "validate", "close", "player", "growid", "logon-name", "dashboard", "link", "app",
    ];
    fn name(text: &str) -> Option<&str> {
        (!text.is_empty() && text.len() <= 24
            && text.bytes().all(|b| b.is_ascii_alphabetic() || b == b'_' || b == b'-'))
            .then_some(text)
    }
    fn size(value: &str) -> String {
        match value.chars().count() {
            0 => "empty".into(),
            count => format!("{count} characters"),
        }
    }
    fn list(lines: &mut Vec<String>, label: &str, text: &str) {
        for part in text.split('&').filter(|part| !part.is_empty()) {
            let mut scratch = reqwest::Url::parse("http://x.invalid/").unwrap();
            scratch.set_query(Some(part));
            let (key, value) = scratch.query_pairs().next().unwrap_or_default();
            // Without '=' the whole part may be the secret itself.
            if !part.contains('=') {
                lines.push(format!("{label}: unnamed, {}", size(&key)));
                continue;
            }
            let key = name(&key).unwrap_or("(unrecognized name)");
            lines.push(format!("{label}: {key}, {}", size(&value)));
            if let Ok(Value::Object(fields)) = serde_json::from_str::<Value>(&value) {
                for (inner, value) in &fields {
                    let inner = name(inner).unwrap_or("(unrecognized name)");
                    let text = value.as_str().map_or_else(|| value.to_string(), str::to_owned);
                    lines.push(format!("  inside {key}: {inner}, {}", size(&text)));
                }
            }
        }
    }
    let Ok(url) = reqwest::Url::parse(url) else {
        return "Unreadable address".into();
    };
    let mut lines = vec![format!("Address type: {}", if url.scheme() == "grow" { "grow" } else { "other" })];
    let path = url.path().split('/');
    for part in url.host_str().into_iter().chain(path).filter(|part| !part.is_empty()) {
        lines.push(match ROUTE_WORDS.iter().find(|word| part.eq_ignore_ascii_case(word)) {
            Some(word) => format!("Path: {word}"),
            None => format!("Path: unnamed, {}", size(part)),
        });
    }
    list(&mut lines, "Field", url.query().unwrap_or_default());
    list(&mut lines, "Fragment", url.fragment().unwrap_or_default());
    if lines.len() == 1 {
        lines.push("Nothing else in the address".into());
    }
    lines.join("\n")
}

#[test]
fn ios_callback_shape_never_shows_values() {
    assert_eq!(callback_shape("grow://login?token=SECRET%2B1&status=success#code=SECRET"),
        "Address type: grow\nPath: login\nField: token, 8 characters\nField: status, 7 characters\nFragment: code, 6 characters");
    assert_eq!(callback_shape("grow://"), "Address type: grow\nNothing else in the address");
    let nested = callback_shape("grow://x?data=%7B%22token%22%3A%22SECRET%22%2C%22accountAge%22%3A2%7D");
    assert!(nested.contains("inside data: token, 6 characters"), "{nested}");
    for url in ["grow://SECRET", "grow://login/SECRET", "grow:SECRET", "grow://?SECRET", "grow://?SECRET=",
        "grow://login#SECRET", "grow://?SECRET9=x", "grow://SECRET@login", "SECRET://x", "SECRET",
        "grow://?SECRET&token=SECRET", "grow://?d=%7B%22a%22%3A%7B%22SECRET%22%3A1%7D%7D"] {
        let shape = callback_shape(url);
        // A short alphabetic key with '=' is a field name by definition.
        assert_eq!(shape.contains("SECRET"), url == "grow://?SECRET=", "{url}: {shape}");
        assert!(shape.is_ascii());
    }
}

#[test]
fn commented_maintenance_is_inactive() {
    for line in ["#maint|inactive", "maint|  ", "RTENDMARKERBS1001\nmaint|ignored"] {
        assert_eq!(active_maintenance(line), None);
    }
    assert_eq!(active_maintenance("maint|offline"), Some("offline"));
}

#[test]
fn ios_browser_links() {
    let root = "https://login.growtopiagame.com";
    for (name, apple) in [("google", false), ("apple", true)] {
        let good = format!("{root}/{name}/redirect?token=synthetic");
        let html = format!("<a class='provider' href='{good}'>Continue</a>");
        assert_eq!(provider_link(&html, apple), Some(good.clone()));
        assert_eq!(provider_link(&html, !apple), None);
        for bad in [good.replace("https:", "http:"), good.replace(".com", ".com.invalid"),
            good.replace("redirect", "callback"), good.replace("synthetic", ""),
            format!("{good}&amp;next=other"), format!("{good}#fragment")] {
            assert!(provider_link(&format!("<a href='{bad}'>"), apple).is_none());
        }
    }
}
