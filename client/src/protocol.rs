//! Explicit protocol selection. Modern evidence: docs/archive/5.59/5.59-packets/20261213T050929569Z-pid1240.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ProtocolVersion {
    #[default]
    Legacy2994,
    Modern562,
}
impl std::str::FromStr for ProtocolVersion {
    type Err = String;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "2.994" => Ok(Self::Legacy2994),
            "5.62" => Ok(Self::Modern562),
            _ => Err("--protocol must be 2.994 or 5.62".into()),
        }
    }
}
impl ProtocolVersion {
    pub fn modern(self) -> bool {
        self == Self::Modern562
    }
    /// The modern profile reports the current runtime game version, which
    /// starts at [`DEFAULT_MODERN_VERSION`] and may be raised when the live
    /// server asks for an update. The wire protocol number is unchanged.
    pub fn version(self) -> &'static str {
        if self.modern() { modern_version() } else { "2.994" }
    }
    pub fn number(self) -> u32 {
        if self.modern() { 228 } else { 63 }
    }
}

/// The live server accepted 5.63 with wire protocol 228 on 2026-12-17.
/// The 5.62 profile names remain because its recovered layouts still apply.
pub const DEFAULT_MODERN_VERSION: &str = "5.63";

static MODERN_VERSION: std::sync::RwLock<&'static str> = std::sync::RwLock::new(DEFAULT_MODERN_VERSION);

/// The `game_version` the modern profile sends now.
pub fn modern_version() -> &'static str {
    *MODERN_VERSION.read().unwrap_or_else(|e| e.into_inner())
}

/// Changes the modern `game_version` for later connections. Only plain
/// `MAJOR.MINOR` values are accepted, so nothing can inject protocol fields.
pub fn set_modern_version(value: &str) -> Result<(), String> {
    let value = parse_game_version(value).ok_or("game version must look like 5.62")?;
    let mut slot = MODERN_VERSION.write().unwrap_or_else(|e| e.into_inner());
    if *slot != value {
        // Changes are rare (once per server update), so leaking is bounded.
        *slot = Box::leak(value.into_boxed_str());
    }
    Ok(())
}

/// Accepts `MAJOR.MINOR` with 1-2 major and 1-3 minor digits.
pub fn parse_game_version(value: &str) -> Option<String> {
    let (major, minor) = value.trim().split_once('.')?;
    let digits = |s: &str, max: usize| !s.is_empty() && s.len() <= max && s.bytes().all(|b| b.is_ascii_digit());
    (digits(major, 2) && digits(minor, 3)).then(|| format!("{major}.{minor}"))
}

/// Orders versions numerically by major, then minor.
pub fn version_key(value: &str) -> Option<(u32, u32)> {
    let value = parse_game_version(value)?;
    let (major, minor) = value.split_once('.')?;
    Some((major.parse().ok()?, minor.parse().ok()?))
}

/// Pulls the required version out of a server "update required" notice.
/// Color codes (`` `x ``) are stripped first. A token written as `V5.63`
/// wins over a bare number. Returns `None` if the text is not an update notice.
pub fn required_version(notice: &str) -> Option<String> {
    if !notice.to_ascii_lowercase().contains("update required") {
        return None;
    }
    let mut plain = String::with_capacity(notice.len());
    let mut chars = notice.chars();
    while let Some(c) = chars.next() {
        if c == '`' {
            chars.next();
        } else {
            plain.push(c);
        }
    }
    let bytes = plain.as_bytes();
    let mut bare = None;
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i].is_ascii_digit() && (i == 0 || !bytes[i - 1].is_ascii_digit() && bytes[i - 1] != b'.') {
            let start = i;
            while i < bytes.len() && (bytes[i].is_ascii_digit() || bytes[i] == b'.') {
                i += 1;
            }
            let token = plain[start..i].trim_end_matches('.');
            if let Some(version) = parse_game_version(token) {
                if start > 0 && matches!(bytes[start - 1], b'V' | b'v') {
                    return Some(version);
                }
                bare.get_or_insert(version);
            }
        } else {
            i += 1;
        }
    }
    bare
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_only_plain_versions() {
        assert_eq!(parse_game_version("5.63").as_deref(), Some("5.63"));
        assert_eq!(parse_game_version(" 5.7 ").as_deref(), Some("5.7"));
        for bad in ["", "5", "5.", ".63", "5.63.1", "5.6a", "123.4", "5.6300", "5.63\nprotocol|1"] {
            assert_eq!(parse_game_version(bad), None, "{bad}");
        }
        assert!(version_key("5.63") > version_key("5.62"));
        assert!(version_key("6.0") > version_key("5.99"));
    }

    #[test]
    fn extracts_version_from_update_notice() {
        let notice = "`4UPDATE REQUIRED!`` : The `$V5.63`` update is now available for your device.  Go get it!  You'll need to install it before you can play online.";
        assert_eq!(required_version(notice).as_deref(), Some("5.63"));
        assert_eq!(required_version("Update required: version 5.64 is out").as_deref(), Some("5.64"));
        assert_eq!(required_version("Update required, 2 days left, get V5.65.").as_deref(), Some("5.65"));
        assert_eq!(required_version("Update required!"), None);
        assert_eq!(required_version("The V5.63 update is great"), None);
        assert_eq!(required_version("Update required 1.2.3.4"), None);
    }
}
