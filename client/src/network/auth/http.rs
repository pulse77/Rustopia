//! Loopback HTTP authentication provider for the controlled private fixture.
use super::provider::{AuthError, AuthJob, AuthProvider, spawn_job, validate_credentials};
use super::state::{AccountInfo, AuthSession, SessionToken};
use reqwest::Url;
use serde::Deserialize;
use std::sync::{
    Arc,
    atomic::{AtomicBool, AtomicU64, Ordering},
};
use std::time::Duration;

const DEFAULT_TIMEOUT: Duration = Duration::from_secs(8);
static NEXT_JOB: AtomicU64 = AtomicU64::new(1);

#[derive(Clone)]
pub struct HttpAuthProvider {
    base: Url,
    timeout: Duration,
    client: reqwest::blocking::Client,
}

#[derive(Debug, Deserialize)]
struct AccountResponse {
    name: String,
    #[serde(rename = "type")]
    account_type: Option<String>,
    age: Option<i32>,
}
#[derive(Debug, Deserialize)]
struct AuthResponse {
    status: String,
    code: Option<String>,
    message: Option<String>,
    token: Option<String>,
    expires_in: Option<u64>,
    account: Option<AccountResponse>,
}

impl HttpAuthProvider {
    pub fn new(base: &str) -> Result<Self, String> {
        Self::with_timeout(base, DEFAULT_TIMEOUT)
    }
    pub fn with_timeout(base: &str, timeout: Duration) -> Result<Self, String> {
        let base = Url::parse(base).map_err(|error| format!("invalid auth server URL: {error}"))?;
        let loopback = base.host_str().is_some_and(|host| {
            host.eq_ignore_ascii_case("localhost")
                || host == "127.0.0.1"
                || host == "::1"
                || host == "[::1]"
        });
        if !loopback {
            return Err(
                "This milestone only permits a loopback authentication provider (127.0.0.1, ::1 or localhost)."
                    .into(),
            );
        }
        if !matches!(base.scheme(), "http" | "https") {
            return Err("authentication provider must use http:// or https://".into());
        }
        let client = reqwest::blocking::Client::builder()
            .timeout(timeout)
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .map_err(|error| error.to_string())?;
        Ok(Self {
            base,
            timeout,
            client,
        })
    }
    fn endpoint(&self, name: &str) -> Result<Url, String> {
        let mut base = self.base.clone();
        let path = format!("{}/{}", base.path().trim_end_matches('/'), name);
        base.set_path(&path);
        base.set_query(None);
        Ok(base)
    }
    fn post(&self, name: &str, form: &[(&str, &str)]) -> Result<AuthResponse, AuthError> {
        let url = self.endpoint(name).map_err(AuthError::Failed)?;
        let encoded = form
            .iter()
            .map(|(key, value)| format!("{}={}", form_encode(key), form_encode(value)))
            .collect::<Vec<_>>()
            .join("&");
        let response = self
            .client
            .post(url)
            .header(
                reqwest::header::CONTENT_TYPE,
                "application/x-www-form-urlencoded",
            )
            .body(encoded)
            .send()
            .map_err(|error| {
                if error.is_timeout() {
                    AuthError::Timeout
                } else {
                    AuthError::Unavailable(format!("Authentication service unavailable: {error}"))
                }
            })?;
        let status = response.status();
        let bytes = response.bytes().map_err(|error| {
            AuthError::Unavailable(format!(
                "Authentication response could not be read: {error}"
            ))
        })?;
        if !status.is_success() {
            return Err(classify_failure(
                status.as_u16(),
                &String::from_utf8_lossy(&bytes),
            ));
        }
        parse_response(&bytes)
    }
    /// Blocking validation used by tests and explicit reconnect checks. It
    /// returns a fresh expiry window based on the response.
    pub fn validate_now(&self, token: &SessionToken) -> Result<AuthSession, AuthError> {
        self.response_session(self.post("validate", &[("token", token.as_str())])?)
    }
    pub fn logout_now(&self, token: &SessionToken) -> Result<(), AuthError> {
        let response = self.post("logout", &[("token", token.as_str())])?;
        if response.status.eq_ignore_ascii_case("success") {
            Ok(())
        } else {
            Err(AuthError::Failed(
                response
                    .message
                    .unwrap_or_else(|| "Logout was not accepted.".into()),
            ))
        }
    }
    fn response_session(&self, response: AuthResponse) -> Result<AuthSession, AuthError> {
        if response.status.eq_ignore_ascii_case("success") {
            let token = response
                .token
                .filter(|token| !token.is_empty())
                .ok_or_else(|| AuthError::Failed("Authentication response has no token.".into()))?;
            let account = response.account.ok_or_else(|| {
                AuthError::Failed("Authentication response has no account.".into())
            })?;
            if account.name.is_empty()
                || account.name.len() > 18
                || !account
                    .name
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric())
            {
                return Err(AuthError::Failed(
                    "Identity provider returned an account name that is not 1..18 ASCII letters or digits."
                        .into(),
                ));
            }
            if response.expires_in == Some(0) {
                return Err(AuthError::Expired("Session already expired.".into()));
            }
            Ok(AuthSession {
                token: SessionToken::new(token),
                account: AccountInfo::new(
                    account.name,
                    account.account_type.unwrap_or_else(|| "growtopia".into()),
                    account.age.unwrap_or(0),
                ),
                expires_in: Duration::from_secs(
                    response.expires_in.unwrap_or(120).clamp(1, 86_400),
                ),
            })
        } else {
            Err(classify_code(
                response.code.as_deref(),
                response
                    .message
                    .unwrap_or_else(|| "Authentication was rejected.".into()),
            ))
        }
    }
}

impl AuthProvider for HttpAuthProvider {
    fn begin(&self, username: &str, password: &str) -> Result<AuthJob, String> {
        validate_credentials(username, password)?;
        let provider = self.clone();
        let username = username.trim().to_string();
        let password = password.to_string();
        let cancel = Arc::new(AtomicBool::new(false));
        let id = NEXT_JOB.fetch_add(1, Ordering::Relaxed);
        Ok(spawn_job(id, self.timeout, cancel, move |cancel| {
            if cancel.load(Ordering::Relaxed) {
                return Err(AuthError::Cancelled);
            }
            let response = provider.post(
                "login",
                &[
                    ("username", username.as_str()),
                    ("password", password.as_str()),
                ],
            )?;
            provider.response_session(response)
        }))
    }
    fn logout(&self, token: &SessionToken) {
        if token.is_empty() {
            return;
        }
        let provider = self.clone();
        let token = token.clone();
        std::thread::spawn(move || {
            let _ = provider.logout_now(&token);
        });
    }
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

fn parse_response(bytes: &[u8]) -> Result<AuthResponse, AuthError> {
    serde_json::from_slice(bytes)
        .map_err(|error| AuthError::Failed(format!("Malformed authentication response: {error}")))
}
fn classify_code(code: Option<&str>, message: String) -> AuthError {
    match code.unwrap_or("") {
        "invalid_credentials" => AuthError::InvalidCredentials(message),
        "unknown_account" => AuthError::UnknownAccount(message),
        "expired" => AuthError::Expired(message),
        "revoked" => AuthError::Revoked(message),
        "maintenance" => AuthError::Maintenance(message),
        _ => AuthError::Failed(message),
    }
}
fn classify_failure(status: u16, body: &str) -> AuthError {
    if let Ok(response) = serde_json::from_str::<AuthResponse>(body) {
        return classify_code(
            response.code.as_deref(),
            response
                .message
                .unwrap_or_else(|| format!("Authentication service returned HTTP {status}.")),
        );
    }
    match status {
        503 => AuthError::Maintenance("Authentication service is under maintenance.".into()),
        408 | 504 => AuthError::Timeout,
        _ => AuthError::Unavailable(format!("Authentication service returned HTTP {status}.")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::net::TcpListener;

    fn serve_once(body: &'static str, delay: Duration) -> u16 {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        std::thread::spawn(move || {
            if let Ok((mut stream, _)) = listener.accept() {
                let mut buffer = [0u8; 4096];
                let _ = stream.read(&mut buffer);
                std::thread::sleep(delay);
                let response = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                    body.len(),
                    body
                );
                let _ = stream.write_all(response.as_bytes());
            }
        });
        port
    }

    #[test]
    fn rejects_non_loopback_provider() {
        assert!(HttpAuthProvider::new("http://192.0.2.1:8080/mock-auth").is_err());
        assert!(HttpAuthProvider::new("http://127.0.0.1:8080/mock-auth").is_ok());
        assert!(HttpAuthProvider::new("http://localhost:8080/mock-auth").is_ok());
    }

    #[test]
    fn parses_success_and_failure_without_leaking_tokens() {
        let success = parse_response(br#"{"status":"success","token":"secret-token","expires_in":30,"account":{"name":"TestOne","type":"growtopia","age":2}}"#).unwrap();
        let session = HttpAuthProvider::new("http://127.0.0.1:1/mock-auth")
            .unwrap()
            .response_session(success)
            .unwrap();
        assert_eq!(session.account.name, "TestOne");
        assert_eq!(session.expires_in, Duration::from_secs(30));
        let expired = parse_response(br#"{"status":"success","token":"fixture","expires_in":0,"account":{"name":"TestOne"}}"#).unwrap();
        assert!(matches!(
            HttpAuthProvider::new("http://127.0.0.1:1/mock-auth").unwrap().response_session(expired),
            Err(AuthError::Expired(_))
        ));
        assert!(!format!("{session:?}").contains("secret-token"));
        let failure = parse_response(
            br#"{"status":"failed","code":"invalid_credentials","message":"Invalid password."}"#,
        )
        .unwrap();
        let error = HttpAuthProvider::new("http://127.0.0.1:1/mock-auth")
            .unwrap()
            .response_session(failure)
            .unwrap_err();
        assert!(matches!(error, AuthError::InvalidCredentials(_)));
        assert_eq!(error.message(), "Invalid password.");
    }

    #[test]
    fn loopback_login_and_timeout() {
        let port = serve_once(
            r#"{"status":"success","token":"t","expires_in":10,"account":{"name":"A","age":2}}"#,
            Duration::ZERO,
        );
        let provider =
            HttpAuthProvider::new(&format!("http://127.0.0.1:{port}/mock-auth")).unwrap();
        let mut job = provider.begin("A", "pw").unwrap();
        let result = loop {
            if let Some(result) = job.poll() {
                break result;
            }
            std::thread::sleep(Duration::from_millis(5));
        };
        assert_eq!(result.unwrap().token.as_str(), "t");

        let port = serve_once("{}", Duration::from_millis(400));
        let provider = HttpAuthProvider::with_timeout(
            &format!("http://127.0.0.1:{port}/mock-auth"),
            Duration::from_millis(100),
        )
        .unwrap();
        let mut job = provider.begin("A", "pw").unwrap();
        let result = loop {
            if let Some(result) = job.poll() {
                break result;
            }
            std::thread::sleep(Duration::from_millis(5));
        };
        assert!(matches!(result, Err(AuthError::Timeout)));
    }
}
