//! Explicit Growtopia 5.62 account-authentication state and providers.
//!
//! The native client hosts the Grow ID page in WebView2 and forwards an opaque
//! token to the game server. This module models that boundary: the identity
//! provider verifies credentials and issues a token; the game session receives
//! only the token. `HttpAuthProvider` talks to the loopback private fixture.
//! `mock` is test-only and never contacts a service.
pub(crate) mod controller;
pub(crate) mod diagnostics;
mod http;
pub mod interactive;
#[cfg(test)]
mod live_tests;
#[cfg(test)]
pub mod mock;
mod provider;
pub mod state;
#[cfg(test)]
mod tests;
#[cfg(any(test, target_os = "ios"))]
pub(crate) mod ios_login;
#[cfg(any(windows, target_os = "linux"))]
pub(crate) mod web_login;
#[cfg(any(windows, target_os = "linux", target_os = "ios"))]
mod web_result;

pub use http::HttpAuthProvider;
pub use provider::{AuthError, AuthJob, AuthProvider};
pub use state::{AccountInfo, AuthSession, AuthState, SessionToken};
