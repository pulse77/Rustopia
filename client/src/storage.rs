//! This client's own writable files. The original game's folder is only read.
//! Layout under `root()`: `save.dat` (VariantDB settings) and `cache/`.
use crate::save::Save;
use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
    sync::OnceLock,
    time::{Duration, SystemTime},
};

const FOLDER: &str = "GrowtopiaRewrite";

/// The per-user folder that belongs to this client.
pub fn root() -> PathBuf {
    base().unwrap_or_else(std::env::temp_dir).join(FOLDER)
}

/// The per-user folder that holds application data.
fn base() -> Option<PathBuf> {
    if cfg!(target_os = "ios") {
        return std::env::home_dir().map(|home| home.join("Library/Application Support"));
    }
    // Set on Windows only; elsewhere it is an explicit override.
    std::env::var_os("LOCALAPPDATA").map(PathBuf::from).or_else(|| {
        if cfg!(windows) {
            return None;
        }
        data_home(std::env::var_os("XDG_DATA_HOME").map(PathBuf::from), std::env::home_dir())
    })
}

/// The XDG data folder. The specification says to ignore a relative `XDG_DATA_HOME`.
fn data_home(xdg: Option<PathBuf>, home: Option<PathBuf>) -> Option<PathBuf> {
    xdg.filter(|path| path.is_absolute()).or_else(|| home.map(|home| home.join(".local/share")))
}

static GAME: OnceLock<Vec<PathBuf>> = OnceLock::new();

/// Says where the original game's files are: downloads first, then the install. Call once at
/// startup, before anything asks for a file.
pub fn set_game(assets: &Path, downloads: &Path) {
    let _ = GAME.set(vec![downloads.to_owned(), assets.join("cache"), assets.to_owned()]);
}

/// A file of the original game such as `GameData/Configs/X.yaml`; the newest copy comes first.
pub fn game_files(name: &str) -> impl Iterator<Item = PathBuf> {
    game_paths(name).filter(|path| path.is_file())
}
/// The same for a folder.
pub fn game_folders(name: &str) -> impl Iterator<Item = PathBuf> {
    game_paths(name).filter(|path| path.is_dir())
}
fn game_paths(name: &str) -> impl Iterator<Item = PathBuf> {
    // Tests and tools that never start the client use the ordinary install.
    let folders = GAME.get().cloned().unwrap_or_else(|| {
        let install = base().map(|base| base.join("Growtopia"));
        install.map_or(Vec::new(), |install| vec![install.join("cache"), install])
    });
    let name = name.to_owned();
    folders.into_iter().map(move |folder| folder.join(&name))
}

/// An iPhone app has no command line: explicit paths there come from `ios.rs`
/// and lie in the app's own container. Elsewhere only the default path is ours,
/// because an explicit path may name an original or fixture file.
fn is_ours(path: &Path, default: &Path) -> bool {
    cfg!(target_os = "ios") || path == default
}

pub struct Loaded {
    pub save: Save,
    /// Present only when this run may update our own save.
    pub auto: Option<PathBuf>,
}

/// Loads the requested save, or our own one when no path was given.
/// `writable` is false for captures, smoke runs and checks, which then leave
/// every save file untouched, including skipping the stored import.
pub fn load(explicit: Option<PathBuf>, writable: bool) -> Result<Loaded, String> {
    let own = root().join("save.dat");
    let original = cfg!(windows).then(crate::save::original_save_path);
    load_from(explicit, &own, original.as_deref(), writable)
}

fn load_from(
    explicit: Option<PathBuf>,
    own: &Path,
    original: Option<&Path>,
    writable: bool,
) -> Result<Loaded, String> {
    let path = explicit.unwrap_or_else(|| own.to_path_buf());
    let failed = |e: io::Error| format!("cannot read save {}: {e}", path.display());
    if !is_ours(&path, own) {
        let save = match Save::read(&path) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => Save::default(),
            other => other.map_err(failed)?,
        };
        return Ok(Loaded { save, auto: None });
    }
    if writable {
        remove_stale_temporaries(&path);
    }
    let mut store = false;
    let mut save = match Save::read(&path) {
        Ok(save) => save,
        Err(e) => {
            match e.kind() {
                io::ErrorKind::NotFound => {}
                // Keep the damaged file for recovery, but let the client start.
                io::ErrorKind::InvalidData if writable => {
                    let aside = set_aside(&path).map_err(failed)?;
                    eprintln!("unreadable save kept as {}: {e}", aside.display());
                }
                _ => return Err(failed(e)),
            }
            match original.map(Save::read) {
                Some(Ok(save)) => {
                    store = true;
                    save
                }
                Some(Err(e)) if e.kind() != io::ErrorKind::NotFound => {
                    eprintln!("cannot import the original game's settings: {e}");
                    Save::default()
                }
                _ => Save::default(),
            }
        }
    };
    store |= save.remove_passwords();
    if writable && store {
        // Not fatal: the next settings change retries the write.
        if let Err(e) = write_atomic(&path, &save.encode()) {
            eprintln!("cannot write {}: {e}", path.display());
        }
    }
    Ok(Loaded {
        save,
        auto: writable.then_some(path),
    })
}

fn set_aside(path: &Path) -> io::Result<PathBuf> {
    let stamp = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis();
    let aside = path.with_file_name(format!("save.dat.unreadable-{stamp}"));
    fs::rename(path, &aside)?;
    Ok(aside)
}

fn temporary_prefix(path: &Path) -> String {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    format!("{name}.tmp-")
}

/// Replaces `path` in one step, so a killed process leaves the old or new file.
fn write_atomic(path: &Path, bytes: &[u8]) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    // Several clients may run at once; each writes its own temporary.
    let name = format!("{}{}", temporary_prefix(path), std::process::id());
    let temporary = path.with_file_name(name);
    let result = (|| {
        let mut file = fs::File::create(&temporary)?;
        file.write_all(bytes)?;
        file.sync_all()?;
        drop(file);
        fs::rename(&temporary, path)
    })();
    if result.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    result
}

/// Clears leftovers of killed writes. The age limit spares other running clients.
fn remove_stale_temporaries(path: &Path) {
    let prefix = temporary_prefix(path);
    let Some(entries) = path.parent().and_then(|p| fs::read_dir(p).ok()) else {
        return;
    };
    for entry in entries.flatten() {
        let stale = entry.file_name().to_string_lossy().starts_with(&prefix)
            && entry
                .metadata()
                .and_then(|m| m.modified())
                .is_ok_and(|t| t.elapsed().is_ok_and(|age| age > Duration::from_secs(3600)));
        if stale {
            let _ = fs::remove_file(entry.path());
        }
    }
}

/// Writes our save once a change has settled for one tick.
pub struct AutoSave {
    path: PathBuf,
    written: Vec<u8>,
    seen: Vec<u8>,
    failing: bool,
}
impl AutoSave {
    /// `current` is the state after loading; only later differences are written.
    pub fn new(path: PathBuf, current: &Save) -> Self {
        let written = encode_own(current);
        Self {
            path,
            seen: written.clone(),
            written,
            failing: false,
        }
    }
    /// Waiting for two equal ticks avoids a write per step of a slider drag.
    /// `flush` writes at once. A failed write is retried on later ticks.
    pub fn tick(&mut self, current: &Save, flush: bool) {
        let bytes = encode_own(current);
        let settled = flush || bytes == self.seen;
        if bytes != self.written && settled {
            match write_atomic(&self.path, &bytes) {
                Ok(()) => {
                    self.written = bytes.clone();
                    self.failing = false;
                }
                Err(e) => {
                    if !self.failing {
                        eprintln!("cannot write {}: {e}", self.path.display());
                    }
                    self.failing = true;
                }
            }
        }
        self.seen = bytes;
    }
}

fn encode_own(save: &Save) -> Vec<u8> {
    let mut save = save.clone();
    save.remove_passwords();
    save.encode()
}

/// Returns the cache folder to use, first moving a `media` folder written by
/// older builds to its new name. Caches named by the user are left alone.
pub fn adopt_cache(cache: PathBuf) -> PathBuf {
    if is_ours(&cache, &root().join("cache")) {
        rename_media(cache)
    } else {
        cache
    }
}

fn rename_media(cache: PathBuf) -> PathBuf {
    let old = cache.with_file_name("media");
    if cache == old || !old.is_dir() {
        return cache;
    }
    if cache.exists() {
        // Both exist, for example after an older build ran again.
        if let Err(e) = merge(&old, &cache) {
            eprintln!("some old media could not be moved to the cache: {e}");
        }
        return cache;
    }
    match fs::rename(&old, &cache) {
        Ok(()) => cache,
        Err(e) => {
            // Another client may hold a file open. Use the old folder for now
            // and try again next launch, rather than downloading everything.
            eprintln!("media folder could not be renamed yet: {e}");
            if cache.exists() { cache } else { old }
        }
    }
}

/// Moves entries missing from `to`. Existing files win; a differing old file
/// stays in `from`, so only exact duplicates are deleted.
fn merge(from: &Path, to: &Path) -> io::Result<()> {
    let mut result = Ok(());
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let step = merge_entry(&entry, &to.join(entry.file_name()));
        if step.is_err() {
            result = step;
        }
    }
    // Succeeds only when empty, so leftovers are never removed.
    let _ = fs::remove_dir(from);
    result
}

fn merge_entry(entry: &fs::DirEntry, target: &Path) -> io::Result<()> {
    let source = entry.path();
    let existing = match fs::symlink_metadata(target) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => return fs::rename(&source, target),
        other => other?,
    };
    let data = entry.metadata()?;
    if data.is_dir() && existing.is_dir() {
        return merge(&source, target);
    }
    if data.is_file()
        && existing.is_file()
        && data.len() == existing.len()
        && fs::read(&source)? == fs::read(target)?
    {
        return fs::remove_file(&source);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    #[cfg(unix)]
    #[test]
    fn data_home_prefers_an_absolute_xdg_folder() {
        let home = || Some(PathBuf::from("/player-home"));
        let fallback = Some(PathBuf::from("/player-home/.local/share"));
        assert_eq!(data_home(Some("/data".into()), home()), Some("/data".into()));
        assert_eq!(data_home(None, home()), fallback);
        assert_eq!(data_home(Some("relative".into()), home()), fallback);
        assert_eq!(data_home(Some("".into()), home()), fallback);
        assert_eq!(data_home(None, None), None);
    }

    struct Temp(PathBuf);
    impl Temp {
        fn new() -> Self {
            static SERIAL: AtomicU64 = AtomicU64::new(0);
            let path = std::env::temp_dir().join(format!(
                "growtopia-storage-{}-{}",
                std::process::id(),
                SERIAL.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir(&path).unwrap();
            Self(path)
        }
        fn own(&self) -> PathBuf {
            self.0.join("GrowtopiaRewrite").join("save.dat")
        }
        fn put(&self, name: &str, bytes: &[u8]) -> PathBuf {
            let path = self.0.join(name);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(&path, bytes).unwrap();
            path
        }
        /// Names in our folder; empty when the folder was never created.
        fn names(&self) -> Vec<String> {
            let mut names: Vec<_> = fs::read_dir(self.0.join("GrowtopiaRewrite"))
                .map(|entries| {
                    entries
                        .map(|e| e.unwrap().file_name().into_string().unwrap())
                        .collect()
                })
                .unwrap_or_default();
            names.sort();
            names
        }
    }
    impl Drop for Temp {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn original() -> Save {
        let mut save = Save::default();
        save.set("name", 2, b"Player".to_vec());
        save.set("unknown_record", 8, vec![0x5a; 16]);
        save.set("music_vol", 1, 0.25f32.to_le_bytes().to_vec());
        save.set_password("secret-one").unwrap();
        save.set("tankid_password_chk", 9, vec![1; 4]);
        save.set("parentalpass", 2, b"secret-two".to_vec());
        save.trailing = vec![7, 8];
        save
    }
    fn assert_no_passwords(bytes: &[u8]) {
        for key in [&b"tankid_password"[..], b"parentalpass", b"secret"] {
            assert!(
                !bytes.windows(key.len()).any(|w| w == key),
                "password data reached our save"
            );
        }
    }

    #[test]
    fn first_launch_imports_once_without_passwords_or_touching_the_original() {
        let temp = Temp::new();
        let source = temp.put("Growtopia/save.dat", &original().encode());
        let before = fs::read(&source).unwrap();
        let loaded = load_from(None, &temp.own(), Some(&source), true).unwrap();
        assert_eq!(loaded.auto, Some(temp.own()));
        assert_eq!(fs::read(&source).unwrap(), before);
        let stored = fs::read(temp.own()).unwrap();
        assert_no_passwords(&stored);
        let save = Save::decode(&stored).unwrap();
        assert_eq!(save.text("name"), "Player");
        assert_eq!(save.get("unknown_record").unwrap().value, vec![0x5a; 16]);
        assert_eq!(save.float("music_vol", 1.), 0.25);
        assert_eq!(save.trailing, vec![7, 8]);

        // Later changes in the original game no longer reach our save.
        let mut changed = original();
        changed.set("name", 2, b"Other".to_vec());
        fs::write(&source, changed.encode()).unwrap();
        let again = load_from(None, &temp.own(), Some(&source), true).unwrap();
        assert_eq!(again.save.text("name"), "Player");
    }

    #[test]
    fn changes_are_written_after_settling_and_reload() {
        let temp = Temp::new();
        let mut save = load_from(None, &temp.own(), None, true).unwrap().save;
        let mut auto = AutoSave::new(temp.own(), &save);
        auto.tick(&save, true);
        assert!(!temp.own().exists(), "unchanged defaults were written");
        save.set("sfx_vol", 1, 0.5f32.to_le_bytes().to_vec());
        save.set_password("secret").unwrap();
        save.set("parentalpass", 2, b"secret".to_vec());
        auto.tick(&save, false);
        assert!(!temp.own().exists(), "written while still changing");
        auto.tick(&save, false);
        let reload = || load_from(None, &temp.own(), None, true).unwrap().save;
        assert_eq!(reload().float("sfx_vol", 1.), 0.5);
        assert_no_passwords(&fs::read(temp.own()).unwrap());
        save.set("sfx_vol", 1, 0.75f32.to_le_bytes().to_vec());
        auto.tick(&save, true);
        assert_eq!(reload().float("sfx_vol", 1.), 0.75);
        assert_eq!(temp.names(), ["save.dat"]);
    }

    #[cfg(not(target_os = "ios"))]
    #[test]
    fn read_only_runs_and_explicit_files_change_nothing() {
        let temp = Temp::new();
        let source = temp.put("Growtopia/save.dat", &original().encode());
        let loaded = load_from(None, &temp.own(), Some(&source), false).unwrap();
        assert_eq!(loaded.save.text("name"), "Player");
        assert!(loaded.auto.is_none());
        assert!(temp.names().is_empty());

        // An explicit fixture keeps its credentials for --write-save exports.
        let before = fs::read(&source).unwrap();
        let loaded = load_from(Some(source.clone()), &temp.own(), None, true).unwrap();
        assert!(loaded.auto.is_none());
        assert!(loaded.save.encode() == before, "explicit save was altered");
        assert!(temp.names().is_empty());
        let missing = temp.0.join("absent.dat");
        let loaded = load_from(Some(missing.clone()), &temp.own(), Some(&source), true).unwrap();
        assert!(loaded.save.records.is_empty() && loaded.auto.is_none());
        assert!(!missing.exists());
    }

    #[test]
    fn interrupted_write_keeps_the_previous_save() {
        let temp = Temp::new();
        let mut save = Save::default();
        save.set("name", 2, b"Kept".to_vec());
        write_atomic(&temp.own(), &save.encode()).unwrap();
        // A process killed mid-write leaves a truncated temporary file behind.
        let old = temp.put("GrowtopiaRewrite/save.dat.tmp-1", b"\x01\0");
        let file = fs::File::options().write(true).open(&old).unwrap();
        file.set_modified(SystemTime::now() - Duration::from_secs(7200))
            .unwrap();
        drop(file);
        temp.put("GrowtopiaRewrite/save.dat.tmp-2", b"\x01\0");
        let loaded = load_from(None, &temp.own(), None, true).unwrap();
        assert_eq!(loaded.save.text("name"), "Kept");
        assert_eq!(temp.names(), ["save.dat", "save.dat.tmp-2"]);
    }

    #[test]
    fn failed_write_is_retried_and_leaves_no_temporary() {
        let temp = Temp::new();
        // A directory in the way makes the final swap fail.
        fs::create_dir_all(temp.own().join("block")).unwrap();
        let mut save = Save::default();
        let mut auto = AutoSave::new(temp.own(), &save);
        save.set("name", 2, b"Later".to_vec());
        auto.tick(&save, true);
        assert_eq!(temp.names(), ["save.dat"]);
        fs::remove_dir_all(temp.own()).unwrap();
        auto.tick(&save, false);
        assert_eq!(Save::read(&temp.own()).unwrap().text("name"), "Later");
    }

    #[test]
    fn damaged_save_is_kept_aside_and_read_only_runs_report_it() {
        let temp = Temp::new();
        temp.put("GrowtopiaRewrite/save.dat", b"damaged");
        assert!(load_from(None, &temp.own(), None, false).is_err());
        assert_eq!(temp.names(), ["save.dat"]);
        assert!(load_from(None, &temp.own(), None, true).is_ok());
        let names = temp.names();
        assert_eq!(names.len(), 1);
        assert!(names[0].starts_with("save.dat.unreadable-"));
        let kept = temp.own().with_file_name(&names[0]);
        assert_eq!(fs::read(kept).unwrap(), b"damaged");
    }

    #[test]
    fn media_folder_is_renamed_with_its_contents() {
        let temp = Temp::new();
        let cache = temp.0.join("cache");
        assert_eq!(rename_media(cache.clone()), cache);
        assert!(!cache.exists());
        temp.put("media/catalog/0000000a.dat", b"items");
        assert_eq!(rename_media(cache.clone()), cache);
        assert_eq!(
            fs::read(cache.join("catalog/0000000a.dat")).unwrap(),
            b"items"
        );
        assert!(!temp.0.join("media").exists());
    }

    #[test]
    fn existing_cache_is_merged_without_losing_either_version() {
        let temp = Temp::new();
        let cache = temp.0.join("cache");
        temp.put("cache/game/same.rttex", b"same");
        temp.put("cache/game/changed.rttex", b"new");
        temp.put("media/game/same.rttex", b"same");
        temp.put("media/game/changed.rttex", b"old");
        temp.put("media/game/only-old.rttex", b"moved");
        temp.put("media/audio/a.ogg", b"audio");
        assert_eq!(rename_media(cache.clone()), cache);
        let read = |name: &str| fs::read(temp.0.join(name)).unwrap();
        assert_eq!(read("cache/game/same.rttex"), b"same");
        assert_eq!(read("cache/game/changed.rttex"), b"new");
        assert_eq!(read("cache/game/only-old.rttex"), b"moved");
        assert_eq!(read("cache/audio/a.ogg"), b"audio");
        assert_eq!(read("media/game/changed.rttex"), b"old");
        assert!(!temp.0.join("media/game/same.rttex").exists());
    }

    #[cfg(windows)]
    #[test]
    fn blocked_rename_keeps_using_the_old_folder() {
        use std::os::windows::fs::OpenOptionsExt;
        let temp = Temp::new();
        let cache = temp.0.join("cache");
        let file = temp.put("media/game/open.rttex", b"held");
        // No sharing: Windows refuses to rename a folder with this file open.
        let held = fs::OpenOptions::new()
            .read(true)
            .share_mode(0)
            .open(&file)
            .unwrap();
        assert_eq!(rename_media(cache.clone()), temp.0.join("media"));
        assert!(!cache.exists());
        drop(held);
        assert_eq!(rename_media(cache.clone()), cache);
        assert_eq!(fs::read(cache.join("game/open.rttex")).unwrap(), b"held");
    }

    #[cfg(not(target_os = "ios"))]
    #[test]
    fn caches_chosen_by_the_user_are_not_renamed() {
        let temp = Temp::new();
        let old = temp.put("media/a.rttex", b"a");
        let chosen = temp.0.join("cache");
        assert_eq!(adopt_cache(chosen.clone()), chosen);
        assert!(old.exists() && !chosen.exists());
    }
}

const GAME_VERSION_FILE: &str = "game-version.txt";

/// The modern game version the live server last accepted after an update
/// notice. Ignored unless it is newer than this build's default.
pub fn load_game_version() -> Option<String> {
    let text = fs::read_to_string(root().join(GAME_VERSION_FILE)).ok()?;
    let version = crate::protocol::parse_game_version(&text)?;
    (crate::protocol::version_key(&version)
        > crate::protocol::version_key(crate::protocol::DEFAULT_MODERN_VERSION))
    .then_some(version)
}

pub fn save_game_version(version: &str) -> io::Result<()> {
    let dir = root();
    fs::create_dir_all(&dir)?;
    fs::write(dir.join(GAME_VERSION_FILE), format!("{version}\n"))
}
