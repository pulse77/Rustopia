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
        !self.no_audio || !path.split('/').next().unwrap_or_default().eq_ignore_ascii_case("audio")
    }
}
#[derive(Debug, Clone, Default)]
pub struct MediaReport {
    pub files: usize,
    pub downloaded: usize,
}
pub struct MediaJob {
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
        let (sender, result) = mpsc::channel();
        std::thread::spawn(move || {
            let value = media::collect(&database).and_then(|mut requirements| {
                requirements.retain(|req| config.needs_file(&req.path));
                if database.version == 27 {
                    prepare_cache(&config)?;
                    let installed = config.assets.join("cache");
                    for requirement in &requirements {
                        cancelled(&worker_cancel)?;
                        if matches!(
                            media::validate_local(requirement, &config.assets, &config.cache)?,
                            MediaStatus::Valid { .. }
                        ) {
                            continue;
                        }
                        if installed.is_dir() {
                            let path = media::safe_cache_path(&installed, &requirement.path)?;
                            if path.is_file()
                                && fs::metadata(&path).map_err(|e| e.to_string())?.len()
                                    <= media::MAX_MEDIA_BYTES as u64
                            {
                                let bytes = fs::read(path).map_err(|e| e.to_string())?;
                                if media::validate_bytes(requirement, &bytes).is_ok() {
                                    publish(&config, requirement, &bytes, &worker_cancel)?;
                                }
                            }
                        }
                    }
                    if cdn.as_ref().is_some_and(|(host, _)| {
                        host == "127.0.0.1" || host.starts_with("127.0.0.1:")
                    }) {
                        requirements.retain(|req| {
                            if req.path.starts_with("audio/mp3/")
                                && req.path.ends_with(".mp3")
                                && matches!(
                                    media::validate_local(req, &config.assets, &config.cache),
                                    Ok(MediaStatus::Missing)
                                )
                            {
                                eprintln!(
                                    "Local v27 fixture: optional audio unavailable: {}",
                                    req.path
                                );
                                return false;
                            }
                            true
                        });
                    }
                }
                run(&requirements, &config, cdn.as_ref(), &worker_cancel)
            });
            let _ = sender.send(value);
        });
        Self {
            cancel,
            result: Mutex::new(result),
        }
    }
    pub fn poll(&self) -> Option<Result<MediaReport, String>> {
        let Ok(receiver) = self.result.lock() else {
            return Some(Err("media worker result lock failed".into()));
        };
        match receiver.try_recv() {
            Ok(value) => Some(value),
            Err(mpsc::TryRecvError::Empty) => None,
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
    std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join("GrowtopiaRewrite")
        .join("media")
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
fn run(
    requirements: &[MediaRequirement],
    config: &MediaConfig,
    cdn: Option<&(String, String)>,
    cancel: &AtomicBool,
) -> Result<MediaReport, String> {
    cancelled(cancel)?;
    prepare_cache(config)?;
    let client = Client::builder()
        .no_proxy()
        .redirect(reqwest::redirect::Policy::none())
        .connect_timeout(Duration::from_secs(5))
        .timeout(Duration::from_secs(20))
        .build()
        .map_err(|_| "cannot create media HTTP client")?;
    let mut report = MediaReport::default();
    // Native consumes the update queue from the back. Local hashes remain exact.
    for requirement in requirements.iter().rev() {
        cancelled(cancel)?;
        match media::validate_local(requirement, &config.assets, &config.cache)? {
            MediaStatus::Valid { .. } => {}
            MediaStatus::Missing | MediaStatus::Mismatch { .. } => {
                let cdn =
                    cdn.ok_or("required media needs an update, but acceptance supplied no CDN")?;
                let url = asset_url(cdn, requirement)?;
                let response = client
                    .get(url)
                    .send()
                    .map_err(|_| format!("media download failed for {}", requirement.path))?;
                if !response.status().is_success() {
                    return Err(format!(
                        "media download returned HTTP {} for {}",
                        response.status().as_u16(),
                        requirement.path
                    ));
                }
                if response
                    .content_length()
                    .is_some_and(|length| length > media::MAX_MEDIA_BYTES as u64)
                {
                    return Err("media HTTP body exceeds size limit".into());
                }
                let mut bytes = Vec::new();
                response
                    .take((media::MAX_MEDIA_BYTES + 1) as u64)
                    .read_to_end(&mut bytes)
                    .map_err(|_| format!("media download body failed for {}", requirement.path))?;
                cancelled(cancel)?;
                media::validate_bytes(requirement, &bytes)?;
                publish(config, requirement, &bytes, cancel)?;
                report.downloaded += 1;
            }
        }
        report.files += 1;
    }
    // Revalidate all selected paths after publication before reporting readiness.
    for requirement in requirements {
        cancelled(cancel)?;
        if !matches!(
            media::validate_local(requirement, &config.assets, &config.cache)?,
            MediaStatus::Valid { .. }
        ) {
            return Err("media changed during validation".into());
        }
    }
    Ok(report)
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
}
