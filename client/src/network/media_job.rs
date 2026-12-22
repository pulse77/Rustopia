//! Media work runs off the ENet/Bevy thread. Supplied assets are read-only.
use crate::{
    items::ItemDatabase,
    media::{self, MediaRequirement, MediaStatus},
};
use reqwest::{Url, blocking::Client};
use std::{
    fs,
    io::{Read, Write},
    path::PathBuf,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicU64, Ordering},
        mpsc::{self, Receiver},
    },
    time::Duration,
};

#[derive(Clone)]
pub struct MediaConfig {
    pub no_audio: bool,
    pub assets: PathBuf,
    pub cache: PathBuf,
}

impl MediaConfig {
    fn needs_file(&self, path: &str) -> bool {
        !self.no_audio
            || !path
                .split('/')
                .next()
                .unwrap_or_default()
                .eq_ignore_ascii_case("audio")
    }
}
#[derive(Debug, Clone, Default)]
pub struct MediaReport {
    pub files: usize,
    pub downloaded: usize,
}
#[derive(Clone, Default)]
struct Progress {
    phase: &'static str,
    done: usize,
    total: usize,
    file: String,
    changed: Option<std::time::Instant>,
    retries: usize,
    // No server-supplied names or paths are exported.
    issue: Option<(&'static str, u16)>,
}

type Shared = Mutex<Progress>;
impl Progress {
    fn begin(&mut self, phase: &'static str, total: usize) {
        self.phase = phase;
        self.total = total;
        self.done = 0;
        self.file.clear();
        self.changed = Some(std::time::Instant::now());
    }
    fn finished(&mut self) {
        self.done += 1;
        self.changed = Some(std::time::Instant::now());
    }
    fn stalled(&self, now: std::time::Instant) -> bool {
        self.changed
            .is_some_and(|then| now.saturating_duration_since(then) >= Duration::from_secs(75))
    }
}

pub struct MediaJob {
    progress: Arc<Shared>,
    cancel: Arc<AtomicBool>,
    result: Mutex<Receiver<Result<MediaReport, String>>>,
}
impl MediaJob {
    pub fn start(
        database: Arc<ItemDatabase>,
        config: MediaConfig,
        cdn: Option<(String, String)>,
    ) -> Self {
        let cancel = Arc::new(AtomicBool::new(false));
        let worker_cancel = cancel.clone();
        let progress = Arc::new(Shared::default());
        progress.lock().unwrap().begin("Collecting", 0);
        let worker_progress = progress.clone();
        let (sender, result) = mpsc::channel();
        std::thread::spawn(move || {
            let value = media::collect(&database).and_then(|mut requirements| {
                requirements.retain(|req| config.needs_file(&req.path));
                resolve(
                    &requirements,
                    &config,
                    cdn.as_ref(),
                    &worker_cancel,
                    database.version == 27,
                    &worker_progress,
                )
            });
            let _ = sender.send(value);
        });
        Self {
            cancel,
            progress,
            result: Mutex::new(result),
        }
    }
    pub fn status(&self) -> String {
        let p = self.progress.lock().unwrap();
        format!(
            "{} media: {}/{} ({} remaining) - retries {}\n{}",
            p.phase,
            p.done,
            p.total,
            p.total.saturating_sub(p.done),
            p.retries,
            p.file
        )
    }
    pub fn summary(&self) -> String {
        let p = self.progress.lock().unwrap();
        let (reason, code) = p.issue.unwrap_or(("none", 0));
        format!(
            "media phase={} completed={} total={} retries={} issue={} http={}",
            p.phase, p.done, p.total, p.retries, reason, code
        )
    }
    pub fn poll(&self) -> Option<Result<MediaReport, String>> {
        let Ok(receiver) = self.result.lock() else {
            return Some(Err("media worker result lock failed".into()));
        };
        match receiver.try_recv() {
            Ok(value) => Some(value),
            Err(mpsc::TryRecvError::Empty) => {
                let p = self.progress.lock().unwrap();
                p.stalled(std::time::Instant::now()).then(|| {
                    Err(format!(
                        "Media stalled for 75 seconds while {} {}/{}: {}",
                        p.phase, p.done, p.total, p.file
                    ))
                })
            }
            Err(mpsc::TryRecvError::Disconnected) => {
                Some(Err("media worker ended without a result".into()))
            }
        }
    }
}
impl Drop for MediaJob {
    fn drop(&mut self) {
        self.cancel.store(true, Ordering::Relaxed);
    }
}

pub fn default_cache() -> PathBuf {
    crate::storage::root().join("cache")
}
fn cancelled(cancel: &AtomicBool) -> Result<(), String> {
    if cancel.load(Ordering::Relaxed) {
        Err("media work cancelled".into())
    } else {
        Ok(())
    }
}
fn prepare_cache(config: &MediaConfig) -> Result<(), String> {
    let assets = config
        .assets
        .canonicalize()
        .map_err(|error| format!("resolve assets: {error}"))?;
    let cache = std::path::absolute(&config.cache).map_err(|error| error.to_string())?;
    if cache
        .components()
        .any(|part| matches!(part, std::path::Component::ParentDir))
    {
        return Err("media cache path must not contain parent traversal".into());
    }
    let existing = cache
        .ancestors()
        .find(|path| path.exists())
        .ok_or("media cache has no existing ancestor")?;
    let resolved = existing
        .canonicalize()
        .map_err(|error| error.to_string())?
        .join(
            cache
                .strip_prefix(existing)
                .map_err(|error| error.to_string())?,
        );
    if resolved.starts_with(&assets) || assets.starts_with(&resolved) {
        return Err("media cache and supplied assets must be separate directories".into());
    }
    fs::create_dir_all(&resolved).map_err(|error| format!("create media cache: {error}"))?;
    let final_root = config
        .cache
        .canonicalize()
        .map_err(|error| error.to_string())?;
    if final_root.starts_with(&assets) || assets.starts_with(&final_root) {
        return Err("media cache resolves into supplied assets".into());
    }
    Ok(())
}
fn asset_url(cdn: &(String, String), requirement: &MediaRequirement) -> Result<Url, String> {
    let host = &cdn.0;
    if host.is_empty() || host.len() > 512 {
        return Err("invalid CDN host".into());
    }
    let mut url = Url::parse(&if host.contains("://") {
        host.clone()
    } else {
        format!("http://{host}/")
    })
    .map_err(|_| "invalid CDN address")?;
    if !matches!(url.scheme(), "http" | "https")
        || url.host_str().is_none()
        || !url.username().is_empty()
        || url.password().is_some()
        || url.query().is_some()
        || url.fragment().is_some()
        || url.path() != "/"
    {
        return Err("CDN address must be an HTTP(S) origin without credentials".into());
    }
    let prefix = cdn.1.trim_matches('/');
    if !prefix.is_empty() {
        media::validate_relative(prefix)?;
    }
    media::validate_relative(&requirement.path)?;
    {
        let mut segments = url
            .path_segments_mut()
            .map_err(|_| "CDN URL cannot carry asset paths")?;
        segments.clear();
        if !prefix.is_empty() {
            segments.extend(prefix.split('/'));
        }
        segments.extend(requirement.path.split('/'));
    }
    Ok(url)
}
/// One picture of a captcha window, from the address the server names. The address follows the
/// same rules as the game's media: a plain HTTP(S) origin and a relative path, no redirects.
pub(super) fn fetch_picture(picture: &crate::login_prompts::Picture) -> Result<Vec<u8>, String> {
    let file = MediaRequirement { path: picture.path.trim_start_matches('/').into(), hash: 0 };
    let url = asset_url(&(picture.host.trim_end_matches('/').into(), String::new()), &file)?;
    let client = Client::builder()
        .no_proxy()
        .redirect(reqwest::redirect::Policy::none())
        .connect_timeout(Duration::from_secs(5))
        .timeout(Duration::from_secs(30))
        .build()
        .map_err(|_| "cannot create media HTTP client")?;
    let response = client.get(url).send().map_err(|_| "picture download failed")?;
    if !response.status().is_success() {
        return Err("picture download refused".into());
    }
    let mut bytes = Vec::new();
    let limit = media::MAX_MEDIA_BYTES as u64;
    response.take(limit + 1).read_to_end(&mut bytes).map_err(|_| "picture download interrupted")?;
    if bytes.len() as u64 > limit {
        return Err("picture exceeds the size limit".into());
    }
    Ok(bytes)
}
#[cfg(test)]
fn run(
    requirements: &[MediaRequirement],
    config: &MediaConfig,
    cdn: Option<&(String, String)>,
    cancel: &AtomicBool,
) -> Result<MediaReport, String> {
    resolve(requirements, config, cdn, cancel, false, &Shared::default())
}

fn resolve(
    requirements: &[MediaRequirement],
    config: &MediaConfig,
    cdn: Option<&(String, String)>,
    cancel: &AtomicBool,
    modern: bool,
    progress: &Shared,
) -> Result<MediaReport, String> {
    let installed = config.assets.join("cache");
    let try_installed = modern && installed.is_dir();
    let fixture = modern
        && cdn.is_some_and(|(host, _)| host == "127.0.0.1" || host.starts_with("127.0.0.1:"));
    let mut selected = Vec::with_capacity(requirements.len());
    cancelled(cancel)?;
    prepare_cache(config)?;
    let client = Client::builder()
        .no_proxy()
        .redirect(reqwest::redirect::Policy::none())
        .connect_timeout(Duration::from_secs(5))
        // Parallel files share the line, so a large one needs longer. Stay below
        // the 75-second stall watchdog.
        .timeout(Duration::from_secs(60))
        .build()
        .map_err(|_| "cannot create media HTTP client")?;
    let mut report = MediaReport::default();
    let mut missing = Vec::new();
    progress
        .lock()
        .unwrap()
        .begin("Checking", requirements.len());
    // Native consumes the update queue from the back. Local hashes remain exact.
    for requirement in requirements.iter().rev() {
        cancelled(cancel)?;
        progress.lock().unwrap().file.clone_from(&requirement.path);
        let status = media::validate_local(requirement, &config.assets, &config.cache)?;
        progress.lock().unwrap().finished();
        if !matches!(status, MediaStatus::Valid { .. }) {
            if try_installed {
                let path = media::safe_cache_path(&installed, &requirement.path)?;
                if path.is_file()
                    && fs::metadata(&path).map_err(|e| e.to_string())?.len()
                        <= media::MAX_MEDIA_BYTES as u64
                {
                    let bytes = fs::read(path).map_err(|e| e.to_string())?;
                    if media::validate_bytes(requirement, &bytes).is_ok() {
                        publish(config, requirement, &bytes, cancel)?;
                        selected.push(requirement);
                        continue;
                    }
                }
            }
            if fixture
                && matches!(status, MediaStatus::Missing)
                && requirement.path.starts_with("audio/mp3/")
                && requirement.path.ends_with(".mp3")
            {
                continue;
            }
        }
        if !matches!(status, MediaStatus::Valid { .. }) {
            missing.push(requirement);
        }
        selected.push(requirement);
    }
    if !missing.is_empty() {
        let cdn = cdn.ok_or_else(|| {
            format!(
                "No CDN for {} missing media files, starting with {}",
                missing.len(),
                missing[0].path
            )
        })?;
        progress.lock().unwrap().begin("Downloading", missing.len());
        download_all(&client, config, cdn, &missing, cancel, progress)?;
        report.downloaded = missing.len();
    }
    // Revalidate all selected paths after publication before reporting readiness.
    report.files = selected.len();
    progress.lock().unwrap().begin("Verifying", selected.len());
    for requirement in selected {
        progress.lock().unwrap().file.clone_from(&requirement.path);
        cancelled(cancel)?;
        if !matches!(
            media::validate_local(requirement, &config.assets, &config.cache)?,
            MediaStatus::Valid { .. }
        ) {
            return Err(format!(
                "Media changed during verification: {}",
                requirement.path
            ));
        }
        progress.lock().unwrap().finished();
    }
    Ok(report)
}
// Most files are small, so CDN latency dominates and overlapping requests pay
// off. Each worker holds one body, at most MAX_MEDIA_BYTES. collect()
// deduplicates confined paths before this queue is built.
const DOWNLOAD_WORKERS: usize = 8;
fn download_all(
    client: &Client,
    config: &MediaConfig,
    cdn: &(String, String),
    files: &[&MediaRequirement],
    cancel: &AtomicBool,
    progress: &Shared,
) -> Result<(), String> {
    let next = std::sync::atomic::AtomicUsize::new(0);
    let failure = Mutex::new(None);
    std::thread::scope(|scope| {
        for _ in 0..files.len().min(DOWNLOAD_WORKERS) {
            scope.spawn(|| {
                while !cancel.load(Ordering::Relaxed) && failure.lock().unwrap().is_none() {
                    let Some(&file) = files.get(next.fetch_add(1, Ordering::Relaxed)) else {
                        break;
                    };
                    progress.lock().unwrap().file.clone_from(&file.path);
                    match fetch(client, config, cdn, file, cancel, progress) {
                        Ok(()) => progress.lock().unwrap().finished(),
                        Err(error) => {
                            failure.lock().unwrap().get_or_insert(error);
                            break;
                        }
                    }
                }
            });
        }
    });
    if let Some(error) = failure.into_inner().unwrap() {
        return Err(error);
    }
    cancelled(cancel)
}

fn retry_http(code: u16) -> bool {
    matches!(code, 408 | 429 | 500 | 502 | 503 | 504)
}

fn fetch(
    client: &Client,
    config: &MediaConfig,
    cdn: &(String, String),
    file: &MediaRequirement,
    cancel: &AtomicBool,
    progress: &Shared,
) -> Result<(), String> {
    let url = asset_url(cdn, file)?;
    for attempt in 1..=3 {
        cancelled(cancel)?;
        let (kind, code, transient) = match client.get(url.clone()).send() {
            Err(e) => (
                if e.is_timeout() {
                    "timeout"
                } else {
                    "transport"
                },
                0,
                e.is_timeout() || e.is_connect() || e.is_request(),
            ),
            Ok(response) if !response.status().is_success() => {
                let code = response.status().as_u16();
                ("HTTP", code, retry_http(code))
            }
            Ok(response) => {
                if response
                    .content_length()
                    .is_some_and(|n| n > media::MAX_MEDIA_BYTES as u64)
                {
                    progress.lock().unwrap().issue = Some(("oversize", 0));
                    return Err(format!("Media body exceeds size limit: {}", file.path));
                }
                let mut bytes = Vec::new();
                if response
                    .take((media::MAX_MEDIA_BYTES + 1) as u64)
                    .read_to_end(&mut bytes)
                    .is_ok()
                {
                    cancelled(cancel)?;
                    media::validate_bytes(file, &bytes).inspect_err(|_| {
                        progress.lock().unwrap().issue = Some(("validation", 0))
                    })?;
                    return publish(config, file, &bytes, cancel).map_err(|e| {
                        progress.lock().unwrap().issue = Some(("publish", 0));
                        format!("Could not publish {}: {e}", file.path)
                    });
                }
                ("interrupted body", 0, true)
            }
        };
        progress.lock().unwrap().issue = Some((kind, code));
        if !transient || attempt == 3 {
            let status = if code == 0 {
                String::new()
            } else {
                format!(" {code}")
            };
            return Err(format!(
                "Media {kind}{status} for {} after {attempt} attempt(s)",
                file.path
            ));
        }
        progress.lock().unwrap().retries += 1;
        for _ in 0..(attempt * 5) {
            cancelled(cancel)?;
            std::thread::sleep(Duration::from_millis(50));
        }
    }
    unreachable!()
}

// Reuse only the exact server-requested catalog, never a version guess.
// Normal session parsing is still required before installing these bytes.
pub(super) fn catalog(config: &MediaConfig, hash: u32) -> Option<Vec<u8>> {
    let path = media::safe_cache_path(&config.cache, &format!("catalog/{hash:08x}.dat")).ok()?;
    let bytes = super::read_items(&path).ok()?;
    if crate::items::hash(&bytes) != hash {
        return None;
    }
    // Last use, not download time, decides which copies are kept.
    let _ = fs::File::options()
        .write(true)
        .open(&path)
        .and_then(|file| file.set_modified(std::time::SystemTime::now()));
    prune_catalogs(config, hash);
    Some(bytes)
}

const KEPT_CATALOGS: usize = 3;
/// Keeps the most recently used catalogs, always including `current`.
fn prune_catalogs(config: &MediaConfig, current: u32) {
    let Ok(entries) = fs::read_dir(config.cache.join("catalog")) else {
        return;
    };
    let mut others: Vec<_> = entries
        .flatten()
        .filter_map(|entry| {
            let name = entry.file_name();
            let digits = name.to_str()?.strip_suffix(".dat")?;
            let hash = u32::from_str_radix(digits, 16).ok()?;
            let data = entry.metadata().ok()?;
            if digits.len() != 8 || hash == current || !data.is_file() {
                return None;
            }
            Some((data.modified().ok()?, entry.path()))
        })
        .collect();
    others.sort();
    for (_, path) in others.iter().rev().skip(KEPT_CATALOGS - 1) {
        let _ = fs::remove_file(path);
    }
}

pub(super) fn save_catalog(config: &MediaConfig, hash: u32, bytes: &[u8]) -> Result<(), String> {
    prepare_cache(config)?;
    let file = MediaRequirement {
        path: format!("catalog/{hash:08x}.dat"),
        hash,
    };
    media::validate_bytes(&file, bytes)?;
    publish(config, &file, bytes, &AtomicBool::new(false))?;
    prune_catalogs(config, hash);
    Ok(())
}

static TEMP_SERIAL: AtomicU64 = AtomicU64::new(0);
fn publish(
    config: &MediaConfig,
    requirement: &MediaRequirement,
    bytes: &[u8],
    cancel: &AtomicBool,
) -> Result<(), String> {
    let destination = media::safe_cache_path(&config.cache, &requirement.path)?;
    fs::create_dir_all(destination.parent().ok_or("media output has no parent")?)
        .map_err(|error| error.to_string())?;
    let destination = media::safe_cache_path(&config.cache, &requirement.path)?;
    let temporary_relative = format!(
        "{}.part-{}-{}",
        requirement.path,
        std::process::id(),
        TEMP_SERIAL.fetch_add(1, Ordering::Relaxed)
    );
    let temporary = media::safe_cache_path(&config.cache, &temporary_relative)?;
    let mut created = false;
    let value = (|| {
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temporary)
            .map_err(|error| error.to_string())?;
        created = true;
        file.write_all(bytes).map_err(|error| error.to_string())?;
        file.sync_all().map_err(|error| error.to_string())?;
        drop(file);
        cancelled(cancel)?;
        let checked = media::safe_cache_path(&config.cache, &requirement.path)?;
        if checked != destination {
            return Err("media output path changed".into());
        }
        fs::rename(&temporary, &destination)
            .map_err(|error| format!("publish media cache: {error}"))
    })();
    if value.is_err() && created {
        let _ = fs::remove_file(temporary);
    }
    value
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cdn_url_preserves_origin_and_confined_relative_paths() {
        let req = MediaRequirement {
            path: "game/tiles.rttex".into(),
            hash: 1,
        };
        assert_eq!(
            asset_url(&("127.0.0.1:17092".into(), "/cdn/".into()), &req)
                .unwrap()
                .as_str(),
            "http://127.0.0.1:17092/cdn/game/tiles.rttex"
        );
        for host in [
            "file:///x",
            "http://user:pass@host",
            "http://host/other",
            "host?x",
            "host#x",
        ] {
            assert!(asset_url(&(host.into(), "/".into()), &req).is_err());
        }
        assert!(asset_url(&("host".into(), "../outside".into()), &req).is_err());
    }
    struct TestRoots {
        parent: PathBuf,
        config: MediaConfig,
    }
    impl TestRoots {
        fn new() -> Self {
            let parent = std::env::temp_dir().join(format!(
                "growtopia-media-{}-{}",
                std::process::id(),
                TEMP_SERIAL.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir(&parent).unwrap();
            let assets = parent.join("original");
            fs::create_dir(&assets).unwrap();
            let config = MediaConfig {
                no_audio: false,
                assets,
                cache: parent.join("overlay"),
            };
            Self { parent, config }
        }
    }
    impl Drop for TestRoots {
        fn drop(&mut self) {
            let resolved = self.parent.canonicalize().unwrap();
            assert!(resolved.starts_with(std::env::temp_dir().canonicalize().unwrap()));
            assert!(
                self.parent
                    .file_name()
                    .unwrap()
                    .to_string_lossy()
                    .starts_with("growtopia-media-")
            );
            fs::remove_dir_all(&self.parent).unwrap();
        }
    }
    fn server(body: Vec<u8>, status: &str) -> ((String, String), std::thread::JoinHandle<()>) {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let status = status.to_owned();
        let thread = std::thread::spawn(move || {
            let (mut socket, _) = listener.accept().unwrap();
            socket
                .set_read_timeout(Some(Duration::from_secs(5)))
                .unwrap();
            let mut headers = Vec::new();
            let mut byte = [0];
            while !headers.ends_with(b"\r\n\r\n") && headers.len() < 8192 {
                socket.read_exact(&mut byte).unwrap();
                headers.push(byte[0]);
            }
            assert!(headers.starts_with(b"GET /game/example.rttex HTTP/1.1"));
            write!(
                socket,
                "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                body.len()
            )
            .unwrap();
            socket.write_all(&body).unwrap();
        });
        ((address.to_string(), "/".into()), thread)
    }
    #[test]
    fn downloads_validate_publish_and_reuse_without_touching_original() {
        let roots = TestRoots::new();
        fs::create_dir(roots.config.assets.join("game")).unwrap();
        let original = roots.config.assets.join("game/example.rttex");
        fs::write(&original, b"old original asset").unwrap();
        let bytes = b"RTPACK\0\0valid raw fixture bytes".to_vec();
        let requirement = MediaRequirement {
            path: "game/example.rttex".into(),
            hash: crate::items::hash(&bytes),
        };
        let (cdn, server) = server(bytes.clone(), "200 OK");
        let report = run(
            std::slice::from_ref(&requirement),
            &roots.config,
            Some(&cdn),
            &AtomicBool::new(false),
        )
        .unwrap();
        server.join().unwrap();
        assert_eq!((report.files, report.downloaded), (1, 1));
        assert_eq!(
            fs::read(roots.config.cache.join(&requirement.path)).unwrap(),
            bytes
        );
        assert_eq!(fs::read(&original).unwrap(), b"old original asset");
        let report = run(&[requirement], &roots.config, None, &AtomicBool::new(false)).unwrap();
        assert_eq!(report.downloaded, 0);
    }
    #[test]
    fn wrong_hash_http_error_cancellation_and_overlapping_roots_cannot_publish() {
        for status in ["200 OK", "404 Not Found"] {
            let roots = TestRoots::new();
            let requirement = MediaRequirement {
                path: "game/example.rttex".into(),
                hash: crate::items::hash(b"wanted"),
            };
            let (cdn, server) = server(b"wrong".to_vec(), status);
            assert!(
                run(
                    &[requirement],
                    &roots.config,
                    Some(&cdn),
                    &AtomicBool::new(false)
                )
                .is_err()
            );
            server.join().unwrap();
            assert!(!roots.config.cache.join("game/example.rttex").exists());
        }
        let roots = TestRoots::new();
        assert!(run(&[], &roots.config, None, &AtomicBool::new(true)).is_err());
        assert!(!roots.config.cache.exists());
        let overlap = MediaConfig {
            no_audio: false,
            assets: roots.config.assets.clone(),
            cache: roots.config.assets.join("cache"),
        };
        assert!(prepare_cache(&overlap).is_err());
        assert!(!overlap.cache.exists());
    }

    #[test]
    fn silent_mode_only_excludes_audio_directory() {
        let mut roots = TestRoots::new();
        assert!(roots.config.needs_file("audio/mp3/choir2.mp3"));
        roots.config.no_audio = true;
        assert!(!roots.config.needs_file("audio/mp3/choir2.mp3"));
        assert!(!roots.config.needs_file("Audio/ogg/choir2.ogg"));
        assert!(roots.config.needs_file("game/audio.rttex"));
        assert!(roots.config.needs_file("audiofx/icon.rttex"));
    }

    #[test]
    fn catalog_overlay_is_hash_bound_and_rejects_corruption() {
        let roots = TestRoots::new();
        let data = b"validated wire catalog";
        let hash = crate::items::hash(data);
        assert!(save_catalog(&roots.config, hash, b"bad").is_err());
        save_catalog(&roots.config, hash, data).unwrap();
        assert_eq!(
            catalog(&roots.config, hash).as_deref(),
            Some(data.as_slice())
        );
        assert!(catalog(&roots.config, hash ^ 1).is_none());
        fs::write(
            roots.config.cache.join(format!("catalog/{hash:08x}.dat")),
            b"broken",
        )
        .unwrap();
        assert!(catalog(&roots.config, hash).is_none());
    }

    #[test]
    fn catalog_cleanup_keeps_three_recent_copies_and_the_one_in_use() {
        let roots = TestRoots::new();
        let folder = roots.config.cache.join("catalog");
        let blobs: Vec<_> = (0..5u8).map(|i| vec![i; 8]).collect();
        let hashes: Vec<_> = blobs.iter().map(|b| crate::items::hash(b)).collect();
        let path = |i: usize| folder.join(format!("{:08x}.dat", hashes[i]));
        let set_time = |i: usize, time| {
            let file = fs::File::options().write(true).open(path(i)).unwrap();
            file.set_modified(time).unwrap();
        };
        let kept = || (0..5).filter(|&i| path(i).exists()).collect::<Vec<_>>();
        let now = std::time::SystemTime::now();
        for i in 0..3 {
            save_catalog(&roots.config, hashes[i], &blobs[i]).unwrap();
            set_time(i, now - Duration::from_secs(1000 - i as u64));
        }
        fs::write(folder.join("notes.dat"), b"unrelated").unwrap();
        // Reading the oldest copy makes it the most recent one.
        assert!(catalog(&roots.config, hashes[0]).is_some());
        save_catalog(&roots.config, hashes[3], &blobs[3]).unwrap();
        assert_eq!(kept(), [0, 2, 3]);
        // The copy in use survives even when every other file looks newer.
        for i in [0, 2, 3] {
            set_time(i, now + Duration::from_secs(1000 + i as u64));
        }
        save_catalog(&roots.config, hashes[4], &blobs[4]).unwrap();
        assert_eq!(kept(), [2, 3, 4]);
        assert!(folder.join("notes.dat").exists());
    }

    #[test]
    fn watchdog_tracks_completed_files_and_summary_omits_paths() {
        let mut p = Progress::default();
        p.begin("Downloading", 4);
        p.file = "private-path".into();
        let since = p.changed.unwrap();
        assert!(!p.stalled(since + Duration::from_secs(74)));
        assert!(p.stalled(since + Duration::from_secs(75)));
        p.finished();
        let (_tx, rx) = mpsc::channel();
        let job = MediaJob {
            progress: Arc::new(Mutex::new(p)),
            result: Mutex::new(rx),
            cancel: Arc::new(AtomicBool::new(false)),
        };
        assert!(job.status().contains("3 remaining"));
        assert!(job.status().contains("private-path"));
        assert!(!job.summary().contains("private-path"));
    }

    /// Run with --nocapture for the elapsed time. The delay and size resemble
    /// the official CDN: about 90 ms a request, median file 18 KB.
    #[test]
    fn downloads_overlap_up_to_the_worker_limit() {
        const FILES: usize = 96;
        let roots = TestRoots::new();
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let cdn = (listener.local_addr().unwrap().to_string(), "/".into());
        let body = vec![7; 18 * 1024];
        let requirements: Vec<_> = (0..FILES)
            .map(|n| MediaRequirement {
                path: format!("game/file{n}.rttex"),
                hash: crate::items::hash(&body),
            })
            .collect();
        let active = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let peak = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let (seen, served) = (active.clone(), peak.clone());
        std::thread::spawn(move || {
            for stream in listener.incoming().take(FILES) {
                let (mut stream, body) = (stream.unwrap(), body.clone());
                let (active, peak) = (seen.clone(), served.clone());
                std::thread::spawn(move || {
                    let mut request = [0; 2048];
                    let _ = stream.read(&mut request).unwrap();
                    peak.fetch_max(active.fetch_add(1, Ordering::SeqCst) + 1, Ordering::SeqCst);
                    std::thread::sleep(Duration::from_millis(90));
                    active.fetch_sub(1, Ordering::SeqCst);
                    write!(
                        stream,
                        "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                        body.len()
                    )
                    .unwrap();
                    stream.write_all(&body).unwrap();
                });
            }
        });
        let start = std::time::Instant::now();
        let report = run(
            &requirements,
            &roots.config,
            Some(&cdn),
            &AtomicBool::new(false),
        )
        .unwrap();
        println!("{FILES} files in {} ms", start.elapsed().as_millis());
        assert_eq!((report.files, report.downloaded), (FILES, FILES));
        assert_eq!(peak.load(Ordering::SeqCst), DOWNLOAD_WORKERS);
    }

    #[test]
    fn transient_http_retries_then_publishes_only_verified_bytes() {
        let roots = TestRoots::new();
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let cdn = (listener.local_addr().unwrap().to_string(), "/".into());
        let worker = std::thread::spawn(move || {
            for status in ["503 Unavailable", "200 OK"] {
                let (mut stream, _) = listener.accept().unwrap();
                let mut request = [0; 2048];
                stream.read(&mut request).unwrap();
                write!(
                    stream,
                    "HTTP/1.1 {status}\r\nContent-Length: 4\r\nConnection: close\r\n\r\ngood"
                )
                .unwrap();
            }
        });
        let req = MediaRequirement {
            path: "game/test.rttex".into(),
            hash: crate::items::hash(b"good"),
        };
        let progress = Shared::default();
        let result = resolve(
            &[req],
            &roots.config,
            Some(&cdn),
            &AtomicBool::new(false),
            false,
            &progress,
        )
        .unwrap();
        worker.join().unwrap();
        assert_eq!(result.downloaded, 1);
        assert_eq!(progress.lock().unwrap().retries, 1);
        assert!(!retry_http(404));
    }
}
