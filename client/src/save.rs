//! VariantDB v1 save reader, recovered from Windows 2.994 at 0x14006ab4c.
//! Values remain opaque bytes so unknown keys and float bits survive round trips.
use std::{
    fs, io,
    path::{Path, PathBuf},
};

#[derive(Clone)]
pub struct Record {
    pub type_id: u32,
    pub key: Vec<u8>,
    pub value: Vec<u8>,
}
#[derive(Clone, Default)]
pub struct Save {
    pub records: Vec<Record>,
    pub trailing: Vec<u8>,
}

fn invalid(message: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}
struct Reader<'a> {
    data: &'a [u8],
    offset: usize,
}
impl<'a> Reader<'a> {
    fn take(&mut self, count: usize) -> io::Result<&'a [u8]> {
        let end = self
            .offset
            .checked_add(count)
            .ok_or_else(|| invalid("save length overflow"))?;
        let bytes = self
            .data
            .get(self.offset..end)
            .ok_or_else(|| invalid("truncated save"))?;
        self.offset = end;
        Ok(bytes)
    }
    fn u32(&mut self) -> io::Result<u32> {
        Ok(u32::from_le_bytes(self.take(4)?.try_into().unwrap()))
    }
    fn blob(&mut self) -> io::Result<Vec<u8>> {
        let n = self.u32()? as usize;
        Ok(self.take(n)?.to_vec())
    }
}
impl Save {
    pub fn read(path: &Path) -> io::Result<Self> {
        Self::decode(&fs::read(path)?)
    }
    pub fn decode(data: &[u8]) -> io::Result<Self> {
        let mut reader = Reader { data, offset: 0 };
        if reader.u32()? != 1 {
            return Err(invalid("unsupported VariantDB version"));
        }
        let mut records = Vec::new();
        loop {
            let type_id = reader.u32()?;
            if type_id == 0 {
                return Ok(Self {
                    records,
                    trailing: data[reader.offset..].to_vec(),
                });
            }
            let key = reader.blob()?;
            let value = match type_id {
                2 => reader.blob()?,
                1 | 5 | 9 => reader.take(4)?.to_vec(),
                3 => reader.take(8)?.to_vec(),
                4 => reader.take(12)?.to_vec(),
                8 => reader.take(16)?.to_vec(),
                _ => {
                    return Err(invalid(
                        "unknown VariantDB type; refusing to guess its size",
                    ));
                }
            };
            records.push(Record {
                type_id,
                key,
                value,
            });
        }
    }
    pub fn encode(&self) -> Vec<u8> {
        let mut out = 1u32.to_le_bytes().to_vec();
        for record in &self.records {
            out.extend(record.type_id.to_le_bytes());
            out.extend((record.key.len() as u32).to_le_bytes());
            out.extend(&record.key);
            if record.type_id == 2 {
                out.extend((record.value.len() as u32).to_le_bytes());
            }
            out.extend(&record.value);
        }
        out.extend(0u32.to_le_bytes());
        out.extend(&self.trailing);
        out
    }
    /// Explicit export only: refuses existing files, preventing supplied-save overwrite.
    pub fn write_new(&self, path: &Path) -> io::Result<()> {
        use std::io::Write;
        fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(path)?
            .write_all(&self.encode())
    }
    pub fn get(&self, key: &str) -> Option<&Record> {
        self.records.iter().rev().find(|r| r.key == key.as_bytes())
    }
    pub fn bytes(&self, key: &str) -> &[u8] {
        self.get(key)
            .filter(|r| r.type_id == 2)
            .map(|r| r.value.as_slice())
            .unwrap_or(&[])
    }
    pub fn text(&self, key: &str) -> String {
        self.bytes(key).iter().map(|b| char::from(*b)).collect()
    }
    pub fn integer(&self, key: &str, default: u32) -> u32 {
        self.get(key)
            .filter(|r| matches!(r.type_id, 5 | 9))
            .and_then(|r| r.value.as_slice().try_into().ok())
            .map(u32::from_le_bytes)
            .unwrap_or(default)
    }
    /// Signed native integer (type 9). Used for records such as `player_age`.
    pub fn signed(&self, key: &str) -> Option<i32> {
        self.get(key)
            .filter(|r| r.type_id == 9)
            .and_then(|r| r.value.as_slice().try_into().ok())
            .map(i32::from_le_bytes)
    }
    pub fn float(&self, key: &str, default: f32) -> f32 {
        self.get(key)
            .filter(|r| r.type_id == 1)
            .and_then(|r| r.value.as_slice().try_into().ok())
            .map(f32::from_le_bytes)
            .filter(|v| v.is_finite())
            .unwrap_or(default)
    }
    pub fn set(&mut self, key: &str, type_id: u32, value: Vec<u8>) {
        if let Some(r) = self
            .records
            .iter_mut()
            .rev()
            .find(|r| r.key == key.as_bytes())
        {
            r.type_id = type_id;
            r.value = value;
        } else {
            self.records.push(Record {
                type_id,
                key: key.as_bytes().to_vec(),
                value,
            });
        }
    }
    /// Drops the Grow ID password with its checksums and the Personal Settings
    /// password. Returns whether any were present.
    pub fn remove_passwords(&mut self) -> bool {
        let count = self.records.len();
        self.records.retain(|r| {
            !matches!(
                r.key.as_slice(),
                b"tankid_password"
                    | b"tankid_password_chk"
                    | b"tankid_password_chk2"
                    | b"parentalpass"
            )
        });
        self.records.len() != count
    }
    pub fn settings(&self) -> TitleSettings {
        TitleSettings {
            name: self.text("name"),
            grow_id: self.text("tankid_name"),
            password: self.password(),
            use_grow_id: self.integer("tankid_checkbox", 0) != 0,
            music_volume: self.float("music_vol", 1.0).clamp(0.0, 1.0),
            sfx_volume: self.float("sfx_vol", 1.0).clamp(0.0, 1.0),
            graphic_detail: self.float("graphic_detail", 1.0).clamp(0.0, 1.0),
            fullscreen: self.integer("fullscreen", 0) != 0,
        }
    }
    /// Windows App::SetVarSecureString (0x1400a4c10) migrates to `_chk2`.
    /// Edits only this in-memory database; export remains explicitly opt-in.
    pub fn set_password(&mut self, password: &str) -> io::Result<()> {
        let plain = password
            .chars()
            .map(|c| u8::try_from(u32::from(c)))
            .collect::<Result<Vec<_>, _>>()
            .map_err(|_| {
                invalid("password contains characters outside the native byte encoding")
            })?;
        if plain.len() > 18 {
            return Err(invalid("password exceeds the native 18-byte input limit"));
        }
        #[cfg(windows)]
        let key = serial_hash();
        #[cfg(not(windows))]
        let key = 0x16062u32;
        let encoded: Vec<u8> = plain
            .iter()
            .enumerate()
            .map(|(i, b)| {
                b.wrapping_add(i as u8)
                    .wrapping_add(2)
                    .wrapping_add(key as u8)
            })
            .collect();
        let checksum = encoded.iter().enumerate().fold(0u32, |sum, (i, b)| {
            sum.wrapping_add(*b as u32)
                .wrapping_add(i as u32)
                .wrapping_add(key)
        });
        self.set("tankid_password", 2, encoded);
        self.set("pass_update", 5, 1u32.to_le_bytes().to_vec());
        self.records.retain(|r| r.key != b"tankid_password_chk");
        #[cfg(windows)]
        self.set("tankid_password_chk2", 9, checksum.to_le_bytes().to_vec());
        #[cfg(not(windows))]
        {
            let _ = checksum;
            self.records.retain(|r| r.key != b"tankid_password_chk2");
        }
        Ok(())
    }
    fn password(&self) -> String {
        let source = self.bytes("tankid_password");
        // An unmigrated password is plaintext until App::Init marks pass_update.
        if self.integer("pass_update", 0) == 0 {
            return source.iter().map(|b| char::from(*b)).collect();
        }
        let legacy = self.get("tankid_password_chk");
        let modern = self.get("tankid_password_chk2");
        let key = if legacy.is_some() {
            volume_serial().unwrap_or(0)
        } else if modern.is_some() {
            serial_hash()
        } else {
            0x16062
        };
        let checksum = source.iter().enumerate().fold(0u32, |sum, (i, byte)| {
            sum.wrapping_add(i as u32)
                .wrapping_add(*byte as u32)
                .wrapping_add(key)
        });
        if let Some(record) = legacy.or(modern) {
            if record.value.as_slice() != checksum.to_le_bytes() {
                return String::new();
            }
        }
        source
            .iter()
            .enumerate()
            .map(|(i, b)| {
                char::from(
                    b.wrapping_sub(i as u8)
                        .wrapping_sub(key as u8)
                        .wrapping_sub(2),
                )
            })
            .collect()
    }
}

/// Does not implement Debug: credentials must not enter ordinary logging.
#[derive(Clone)]
pub struct TitleSettings {
    pub name: String,
    pub grow_id: String,
    pub password: String,
    pub use_grow_id: bool,
    pub music_volume: f32,
    pub sfx_volume: f32,
    pub graphic_detail: f32,
    pub fullscreen: bool,
}
impl Default for TitleSettings {
    fn default() -> Self {
        Save::default().settings()
    }
}

/// The original Windows game's save. Read it, never write it.
pub fn original_save_path() -> PathBuf {
    std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .map(|p| p.join("Growtopia").join("save.dat"))
        .unwrap_or_else(|| PathBuf::from("save.dat"))
}
/// Windows Options displays this local volume identifier under the UbiServices label.
pub fn profile_id() -> String {
    volume_serial().map(|s| s.to_string()).unwrap_or_default()
}
fn serial_hash() -> u32 {
    volume_serial()
        .map(|s| s.to_string())
        .unwrap_or_default()
        .bytes()
        .fold(0x55555555u32, |hash, b| {
            hash.rotate_left(5).wrapping_add(b as u32)
        })
}
#[cfg(windows)]
fn volume_serial() -> Option<u32> {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetVolumeInformationA(
            root: *const u8,
            name: *mut u8,
            size: u32,
            serial: *mut u32,
            maximum: *mut u32,
            flags: *mut u32,
            filesystem: *mut u8,
            filesystem_size: u32,
        ) -> i32;
    }
    for root in [b"C:\\\0", b"D:\\\0", b"E:\\\0", b"F:\\\0", b"G:\\\0"] {
        let mut serial = 0;
        if unsafe {
            GetVolumeInformationA(
                root.as_ptr(),
                std::ptr::null_mut(),
                0,
                &mut serial,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                0,
            )
        } != 0
        {
            return Some(serial);
        }
    }
    None
}
#[cfg(not(windows))]
fn volume_serial() -> Option<u32> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_native_variants_roundtrip_and_truncation_rejected() {
        let mut save = Save::default();
        for (ty, n) in [(1, 4), (2, 7), (3, 8), (4, 12), (5, 4), (8, 16), (9, 4)] {
            save.set(&format!("key{ty}"), ty, vec![0xab; n]);
        }
        save.trailing = vec![0x77];
        let data = save.encode();
        assert_eq!(Save::decode(&data).unwrap().encode(), data);
        for end in 0..data.len() - 5 {
            assert!(Save::decode(&data[..end]).is_err());
        }
    }
    #[test]
    fn verified_fixed_key_password_formula() {
        let mut save = Save::default();
        let plain = b"test123";
        save.set("pass_update", 5, 1u32.to_le_bytes().to_vec());
        save.set(
            "tankid_password",
            2,
            plain
                .iter()
                .enumerate()
                .map(|(i, b)| b.wrapping_add(i as u8).wrapping_add(0x62).wrapping_add(2))
                .collect(),
        );
        assert_eq!(save.password().as_bytes(), plain);
    }
    #[test]
    fn signed_records_read_native_int32() {
        let mut save = Save::default();
        save.set("player_age", 9, 23i32.to_le_bytes().to_vec());
        save.set("GDPR", 9, 1i32.to_le_bytes().to_vec());
        save.set("uint_only", 5, 7u32.to_le_bytes().to_vec());
        assert_eq!(save.signed("player_age"), Some(23));
        assert_eq!(save.signed("GDPR"), Some(1));
        assert_eq!(save.signed("uint_only"), None);
        assert_eq!(save.signed("missing"), None);
    }
    #[test]
    fn password_edit_migrates_and_reloads_without_touching_other_records() {
        let mut save = Save::default();
        save.set("tankid_password_chk", 9, 0u32.to_le_bytes().to_vec());
        save.set("opaque_unrelated", 8, vec![0x55; 16]);
        save.set_password("test123").unwrap();
        assert!(save.get("tankid_password_chk").is_none());
        let reloaded = Save::decode(&save.encode()).unwrap();
        assert!(
            reloaded.password() == "test123",
            "password reload mismatch (redacted)"
        );
        assert!(reloaded.get("opaque_unrelated").unwrap().value == vec![0x55; 16]);
        assert!(save.set_password("1234567890123456789").is_err());
        #[cfg(windows)]
        {
            save.set("tankid_password_chk2", 9, 123u32.to_le_bytes().to_vec());
            assert!(save.password().is_empty(), "invalid checksum accepted");
        }
    }
    #[test]
    fn available_original_save_fixtures_roundtrip_redacted() {
        let fixtures = [
            PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("../GrowtopiaServer/GrowtopiaGame/save.dat"),
            original_save_path(),
        ];
        for path in fixtures {
            if !path.is_file() {
                continue;
            }
            let data = fs::read(path).unwrap();
            let save = Save::decode(&data).unwrap();
            assert!(
                save.encode() == data,
                "save binary roundtrip mismatch (contents redacted)"
            );
        }
    }
}
