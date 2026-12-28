// SPDX-License-Identifier: MIT
//! One bounded, metadata-only log per connection, including its redirects.
//! Never log packet bodies, free-form server strings, credentials, or dialog values.
use super::State;
use std::{
    fs::File,
    io::Write,
    sync::atomic::{AtomicU64, Ordering},
    time::{Instant, SystemTime, UNIX_EPOCH},
};

#[derive(Default)]
pub(in crate::network) struct SessionLog {
    file: Option<File>,
    start: Option<Instant>,
    stage: &'static str,
    entries: usize,
}

impl SessionLog {
    pub(in crate::network) fn open() -> Self {
        if std::env::var_os("GT_SESSION_LOG").as_deref() == Some(std::ffi::OsStr::new("0")) {
            return Self::default();
        }
        // Tests keep their logs out of the user's folder.
        if cfg!(test) && std::env::var_os("LOCALAPPDATA").is_none() {
            return Self::default();
        }
        let dir = crate::storage::root().join("logs/sessions");
        if std::fs::create_dir_all(&dir).is_err() {
            return Self::default();
        }
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis();
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        let path = dir.join(format!("session-{ms}-pid{}-{id}.log", std::process::id()));
        let mut log = Self {
            file: File::create_new(path).ok(),
            start: Some(Instant::now()),
            ..Self::default()
        };
        log.event(format_args!(
            "start unix_ms={ms} debug={}",
            cfg!(debug_assertions)
        ));
        log
    }
    pub(in crate::network) fn event(&mut self, message: std::fmt::Arguments<'_>) {
        if let (Some(file), Some(start)) = (&mut self.file, self.start) {
            self.entries += 1;
            if writeln!(file, "+{}ms {message}", start.elapsed().as_millis()).is_err()
                || self.entries >= 20000
            {
                self.file = None;
            }
        }
    }
    pub(in crate::network) fn state(&mut self, state: &State) {
        let name = super::super::auth::diagnostics::stage(state);
        if self.stage != name {
            self.stage = name;
            self.event(format_args!("state={name}"));
        }
    }
}
impl Drop for SessionLog {
    fn drop(&mut self) {
        self.event(format_args!("end"));
    }
}
