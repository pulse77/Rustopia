//! Original-client item media requirements and raw-file hashes.
//! See docs/research/media-recovery.md; all filesystem operations here are read-only.
use crate::items::{self, ItemDatabase};
use std::{
    collections::HashMap,
    fs::{self, File},
    io::Read,
    path::{Path, PathBuf},
};

pub const MAX_MEDIA_BYTES: usize = 64 * 1024 * 1024;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MediaRequirement {
    /// Original logical path: texture filenames gain "game/"; extra files do not.
    pub path: String,
    pub hash: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MediaStatus {
    Valid { file: PathBuf },
    Missing,
    Mismatch { file: PathBuf, actual_hash: u32 },
}

/// Collect in native item order, texture before extra file, ignoring zero hashes.
/// Native deduplicates by resolved path and keeps the first hash. We reject
/// contradictory definitions and case aliases because Windows files alias them.
pub fn collect(db: &ItemDatabase) -> Result<Vec<MediaRequirement>, String> {
    let mut result: Vec<MediaRequirement> = Vec::new();
    let mut seen: HashMap<String, usize> = HashMap::new();
    for item in &db.records {
        for (bytes, hash, texture) in [
            (&item.texture, item.texture_hash, true),
            (&item.extra_file, item.extra_file_hash, false),
        ] {
            if bytes.is_empty() || hash == 0 {
                continue;
            }
            let name = std::str::from_utf8(bytes)
                .map_err(|_| format!("item {} media filename is not UTF-8", item.id))?;
            let path = if texture {
                format!("game/{name}")
            } else {
                name.to_owned()
            };
            validate_relative(&path)?;
            let key = path.to_ascii_lowercase();
            if let Some(index) = seen.get(&key) {
                let previous = &result[*index];
                if previous.path != path || previous.hash != hash {
                    return Err(format!(
                        "conflicting media requirement for {path} (item {})",
                        item.id
                    ));
                }
            } else {
                seen.insert(key, result.len());
                result.push(MediaRequirement { path, hash });
            }
        }
    }
    Ok(result)
}

/// Hash exactly the received/on-disk bytes. RTPACK is not decompressed.
pub fn validate_bytes(requirement: &MediaRequirement, bytes: &[u8]) -> Result<(), String> {
    validate_relative(&requirement.path)?;
    if bytes.is_empty() || bytes.len() > MAX_MEDIA_BYTES {
        return Err(format!(
            "invalid media size {} for {}",
            bytes.len(),
            requirement.path
        ));
    }
    let actual = items::hash(bytes);
    if actual != requirement.hash {
        return Err(format!(
            "media hash mismatch for {}: expected {:08x}, got {actual:08x}",
            requirement.path, requirement.hash
        ));
    }
    Ok(())
}

/// Prefer an existing overlay file, matching native cache precedence. A corrupt
/// overlay schedules an update even when a bundled version exists.
pub fn validate_local(
    requirement: &MediaRequirement,
    asset_root: &Path,
    cache_root: &Path,
) -> Result<MediaStatus, String> {
    validate_relative(&requirement.path)?;
    let candidate = if cache_root.exists() {
        let cache = safe_cache_path(cache_root, &requirement.path)?;
        if cache.exists() { Some(cache) } else { None }
    } else {
        None
    };
    let file = match candidate {
        Some(file) => file,
        None => {
            let original = safe_cache_path(asset_root, &requirement.path)?;
            if !original.exists() {
                return Ok(MediaStatus::Missing);
            }
            original
        }
    };
    let metadata = fs::metadata(&file).map_err(|e| format!("inspect {}: {e}", file.display()))?;
    if !metadata.is_file() {
        return Err(format!("media is not a file: {}", file.display()));
    }
    if metadata.len() == 0 || metadata.len() > MAX_MEDIA_BYTES as u64 {
        return Err(format!(
            "invalid media size {}: {}",
            metadata.len(),
            file.display()
        ));
    }
    let mut bytes = Vec::with_capacity(metadata.len() as usize);
    File::open(&file)
        .map_err(|e| format!("open {}: {e}", file.display()))?
        .take((MAX_MEDIA_BYTES + 1) as u64)
        .read_to_end(&mut bytes)
        .map_err(|e| format!("read {}: {e}", file.display()))?;
    if bytes.is_empty() || bytes.len() > MAX_MEDIA_BYTES {
        return Err(format!(
            "media size changed beyond bounds: {}",
            file.display()
        ));
    }
    let actual_hash = items::hash(&bytes);
    if actual_hash == requirement.hash {
        Ok(MediaStatus::Valid { file })
    } else {
        Ok(MediaStatus::Mismatch { file, actual_hash })
    }
}

/// Return a confined output/read path. Root must exist. Existing ancestors and
/// final files are canonicalized, detecting junctions/symlinks escaping root.
/// Caller owns directory creation and atomic writes; this function never writes.
pub fn safe_cache_path(root: &Path, relative: &str) -> Result<PathBuf, String> {
    validate_relative(relative)?;
    let canonical_root = fs::canonicalize(root)
        .map_err(|e| format!("resolve media root {}: {e}", root.display()))?;
    if !canonical_root.is_dir() {
        return Err("media root is not a directory".into());
    }
    let candidate = canonical_root.join(relative);
    let mut ancestor = candidate.as_path();
    loop {
        match fs::symlink_metadata(ancestor) {
            Ok(_) => {
                let resolved = fs::canonicalize(ancestor)
                    .map_err(|e| format!("resolve media path {}: {e}", ancestor.display()))?;
                if !resolved.starts_with(&canonical_root) {
                    return Err(format!("media path escapes root: {relative}"));
                }
                break;
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                ancestor = ancestor
                    .parent()
                    .ok_or("media path has no confined ancestor")?;
            }
            Err(e) => return Err(format!("inspect media path {}: {e}", ancestor.display())),
        }
    }
    Ok(candidate)
}

pub fn validate_relative(path: &str) -> Result<(), String> {
    // Conservative portable subset avoids URL escapes and Windows path aliases.
    if path.is_empty()
        || path.len() > 240
        || !path
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"/._-".contains(&c))
    {
        return Err(format!("unsupported media path {path:?}"));
    }
    for component in path.split('/') {
        let base = component
            .split('.')
            .next()
            .unwrap_or("")
            .to_ascii_uppercase();
        if component.is_empty()
            || component == "."
            || component == ".."
            || component.ends_with('.')
            || matches!(
                base.as_str(),
                "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$"
            )
            || ((base.starts_with("COM") || base.starts_with("LPT"))
                && base.len() == 4
                && matches!(base.as_bytes()[3], b'1'..=b'9'))
        {
            return Err(format!("unsafe media path {path:?}"));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn collection_order_dedup_zero_hashes_and_conflicts() {
        let mut bytes = vec![3, 0, 1, 0, 0, 0];
        bytes.extend_from_slice(&[0; 65]);
        let mut db = ItemDatabase::parse_network(&bytes).unwrap();
        db.records[0].texture = b"tiles.rttex".to_vec();
        db.records[0].texture_hash = 1;
        db.records[0].extra_file = b"audio/sample.wav".to_vec();
        db.records[0].extra_file_hash = 2;
        let first = db.records[0].clone();
        db.records.push(first);
        let requirements = collect(&db).unwrap();
        assert_eq!(
            requirements,
            vec![
                MediaRequirement {
                    path: "game/tiles.rttex".into(),
                    hash: 1
                },
                MediaRequirement {
                    path: "audio/sample.wav".into(),
                    hash: 2
                },
            ]
        );
        db.records[1].texture_hash = 3;
        assert!(collect(&db).is_err());
        db.records[1].texture_hash = 1;
        db.records[1].texture = b"TILES.rttex".to_vec();
        assert!(collect(&db).is_err());
        db.records[1].texture_hash = 0;
        db.records[1].texture = b"../unsafe".to_vec();
        // Native ignores filenames when their hash is zero.
        assert_eq!(collect(&db).unwrap(), requirements);
    }
    #[test]
    fn raw_rtpack_hash_and_size_rules() {
        // Header-looking data is intentionally not inflated by the media gate.
        let bytes = b"RTPACK\0\0arbitrary compressed bytes";
        let requirement = MediaRequirement {
            path: "game/example.rttex".into(),
            hash: items::hash(bytes),
        };
        validate_bytes(&requirement, bytes).unwrap();
        assert!(validate_bytes(&requirement, b"different").is_err());
        assert!(validate_bytes(&requirement, b"").is_err());
    }
    #[test]
    fn rejects_filesystem_and_url_aliases() {
        for bad in [
            "",
            "/absolute",
            "../outside",
            "game/../outside",
            "game//x",
            "game/./x",
            "C:/x",
            "game\\x",
            "game/x:stream",
            "game/x.",
            "game/CON.rttex",
            "game/lpt1",
            "game/x%2foutside",
            "game/x?query",
            "https://host/x",
            "game/x\0y",
            "game/é",
        ] {
            assert!(validate_relative(bad).is_err(), "accepted {bad:?}");
        }
        for good in [
            "game/tiles_page1.rttex",
            "audio/blank.wav",
            "game/sub/tex-1.rttex",
        ] {
            validate_relative(good).unwrap();
        }
    }
    #[test]
    fn cache_precedence_missing_mismatch_and_source_preservation() {
        let root = std::env::temp_dir().join(format!(
            "growtopia-media-test-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let assets = root.join("assets");
        let cache = root.join("cache");
        fs::create_dir_all(assets.join("game")).unwrap();
        fs::create_dir_all(cache.join("game")).unwrap();
        let good = b"native asset bytes";
        let requirement = MediaRequirement {
            path: "game/item.rttex".into(),
            hash: items::hash(good),
        };
        fs::write(assets.join(&requirement.path), good).unwrap();
        assert!(matches!(
            validate_local(&requirement, &assets, &cache).unwrap(),
            MediaStatus::Valid { .. }
        ));
        fs::write(cache.join(&requirement.path), b"old cache").unwrap();
        assert!(matches!(
            validate_local(&requirement, &assets, &cache).unwrap(),
            MediaStatus::Mismatch { .. }
        ));
        fs::write(cache.join(&requirement.path), good).unwrap();
        let MediaStatus::Valid { file } = validate_local(&requirement, &assets, &cache).unwrap()
        else {
            panic!()
        };
        assert!(file.starts_with(fs::canonicalize(&cache).unwrap()));
        assert_eq!(fs::read(assets.join(&requirement.path)).unwrap(), good);
        let absent = MediaRequirement {
            path: "game/missing.rttex".into(),
            hash: 1,
        };
        assert_eq!(
            validate_local(&absent, &assets, &cache).unwrap(),
            MediaStatus::Missing
        );
        // Test-created directory only; never a supplied asset directory.
        fs::remove_dir_all(root).unwrap();
    }
}
