use crate::network::State;
use std::io::Write;
use std::time::{SystemTime, UNIX_EPOCH};

// Never format State directly. Failures may contain server-provided text.
pub(crate) fn stage(state: &State) -> &'static str {
    match state {
        State::Connecting => "connecting",
        State::AwaitHello => "awaiting hello",
        State::AwaitAcceptance => "awaiting admission",
        State::AwaitItems { .. } => "awaiting items",
        State::ItemsValidated { .. } => "items validated",
        State::CheckingMedia => "checking media",
        State::AwaitWorldSelect => "awaiting world selection",
        State::WorldSelectReady => "world selection ready",
        State::JoiningWorld => "joining world",
        State::WorldLoaded => "world loaded",
        State::Disconnected => "disconnected",
        State::Failed(_) => "failed",
    }
}

pub(crate) fn transition(previous: &'static str, current: &State) {
    let next = stage(current);
    if previous != next {
        record(next);
    }
}

pub(crate) fn admission_summary(traffic: &crate::network::session::AdmissionTraffic) {
    let summary = traffic.summary();
    if !summary.is_empty() {
        write_entry(&format!("admission traffic: {summary}"));
    }
}

pub(crate) fn record(label: &'static str) {
    write_entry(label);
}

pub(crate) fn record_failure(failure: &crate::network::official_login::Failure) {
    write_entry(&failure.message());
}

// Only internally constructed counters and static categories belong here.
// Never pass UI strings, server payloads, local paths, account or URL data.
pub(in crate::network) fn update(summary: &str) {
    write_entry(summary);
}

/// Sign-in window progress. Callers pass fixed words, host names and counts.
#[cfg(any(windows, target_os = "linux"))]
pub(crate) fn record_web(label: &str) {
    write_entry(&format!("sign-in window: {label}"));
}

fn write_entry(label: &str) {
    #[cfg(target_os="ios")]
    let Some(dir) = std::env::home_dir().map(|home| home.join("Documents/Diagnostics")) else {return;};
    #[cfg(not(target_os="ios"))]
    let base = std::env::var_os("LOCALAPPDATA")
        .map(|root| std::path::PathBuf::from(root).join("GrowtopiaRewrite"));
    #[cfg(target_os="linux")]
    let base = base.or_else(super::web_login::linux_data_dir);
    #[cfg(not(target_os="ios"))]
    let Some(dir) = base.map(|base| base.join("logs")) else {
        return;
    };
    if std::fs::create_dir_all(&dir).is_err() {
        return;
    }
    #[cfg(target_os="ios")]
    if dir.join("sign-in.log").metadata().is_ok_and(|m|m.len()>512*1024) {
        let _ = std::fs::rename(dir.join("sign-in.log"),dir.join("sign-in.previous.log"));
    }
    if let Ok(mut file) = std::fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(dir.join("sign-in.log"))
    {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis();
        #[cfg(not(target_os="ios"))]
        let _ = writeln!(file, "{now}ms pid={} game: {label}", std::process::id());
        #[cfg(target_os="ios")]
        let _ = writeln!(file, "{now}ms game: {label}");
    }
}

#[test]
fn labels_never_include_server_text() {
    assert_eq!(stage(&State::Failed("sensitive detail".into())), "failed");
    assert_ne!(stage(&State::Connecting), stage(&State::AwaitHello));
    assert_ne!(stage(&State::AwaitHello), stage(&State::AwaitAcceptance));
}
