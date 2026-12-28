//! One live account per OS user, kept in Windows Credential Manager or the
//! Linux Secret Service. Never use the native save or a custom endpoint.
use std::io;

pub const LIVE: Store = Store("growtopia-rs/live/GrowID");
pub struct Store(&'static str);

impl Store {
    pub fn save(&self, name: &str, password: &str) -> io::Result<()> {
        self.write(&mut serde_json::to_vec(&(name, password))?)
    }

    pub fn load(&self) -> io::Result<Option<(String, String)>> {
        let Some(blob) = self.read()? else { return Ok(None) };
        serde_json::from_slice(&blob).map(Some).map_err(io::Error::from)
    }
}

#[cfg(windows)]
use windows_sys::Win32::Security::Credentials::*;

#[cfg(windows)]
impl Store {
    fn target(&self) -> Vec<u16> {
        self.0.encode_utf16().chain([0]).collect()
    }

    fn write(&self, blob: &mut [u8]) -> io::Result<()> {
        let mut target = self.target();
        let entry = CREDENTIALW {
            Type: CRED_TYPE_GENERIC,
            TargetName: target.as_mut_ptr(),
            CredentialBlob: blob.as_mut_ptr(),
            CredentialBlobSize: blob
                .len()
                .try_into()
                .map_err(|_| io::ErrorKind::InvalidInput)?,
            Persist: CRED_PERSIST_LOCAL_MACHINE,
            ..Default::default()
        };
        // Both buffers remain alive until the synchronous write returns.
        if unsafe { CredWriteW(&entry, 0) } == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(())
    }

    fn read(&self) -> io::Result<Option<Vec<u8>>> {
        let mut entry = std::ptr::null_mut();
        if unsafe { CredReadW(self.target().as_ptr(), CRED_TYPE_GENERIC, 0, &mut entry) } == 0 {
            return missing_or_error().map(|_| None);
        }
        // CredReadW returns one allocation. Copy the bytes before freeing it.
        unsafe {
            let data = (*entry).CredentialBlob;
            let size = (*entry).CredentialBlobSize as usize;
            let result = if data.is_null() || size == 0 {
                Err(io::ErrorKind::InvalidData.into())
            } else {
                Ok(Some(std::slice::from_raw_parts(data, size).to_vec()))
            };
            CredFree(entry.cast());
            result
        }
    }
    pub fn forget(&self) -> io::Result<()> {
        if unsafe { CredDeleteW(self.target().as_ptr(), CRED_TYPE_GENERIC, 0) } == 0 {
            return missing_or_error();
        }
        Ok(())
    }
}

#[cfg(windows)]
fn missing_or_error() -> io::Result<()> {
    let error = io::Error::last_os_error();
    if error.raw_os_error() == Some(windows_sys::Win32::Foundation::ERROR_NOT_FOUND as i32) {
        Ok(())
    } else {
        Err(error)
    }
}

#[cfg(target_os = "linux")]
impl Store {
    fn entry(&self) -> io::Result<keyring::Entry> {
        keyring::Entry::new(self.0, "login").map_err(io::Error::other)
    }

    fn write(&self, blob: &mut [u8]) -> io::Result<()> {
        self.entry()?.set_secret(blob).map_err(io::Error::other)
    }

    fn read(&self) -> io::Result<Option<Vec<u8>>> {
        match self.entry()?.get_secret() {
            Ok(blob) => Ok(Some(blob)),
            Err(keyring::Error::NoEntry) => Ok(None),
            Err(error) => Err(io::Error::other(error)),
        }
    }

    pub fn forget(&self) -> io::Result<()> {
        match self.entry()?.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(error) => Err(io::Error::other(error)),
        }
    }
}

#[test]
#[cfg_attr(target_os = "linux", ignore = "needs an unlocked Secret Service")]
fn isolated_credential_round_trip() {
    let name = Box::leak(format!("growtopia-rs/test/{}", std::process::id()).into_boxed_str());
    let store = Store(name);
    assert!(store.load().unwrap().is_none());
    store.save("first", "fixture").unwrap();
    store.save("second", " p@ss🔑 ").unwrap();
    let loaded = Store(name).load();
    store.forget().unwrap();
    assert!(loaded.unwrap() == Some(("second".into(), " p@ss🔑 ".into())));
    assert!(store.load().unwrap().is_none());
    store.forget().unwrap();
}
