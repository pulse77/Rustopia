//! Browser launch occurs only after the player presses the confirmation's Launch button.
#[cfg(windows)]
pub fn launch(url: &str) -> Result<(), String> {
    #[link(name = "shell32")]
    unsafe extern "system" {
        fn ShellExecuteW(
            window: *mut std::ffi::c_void,
            operation: *const u16,
            file: *const u16,
            parameters: *const u16,
            directory: *const u16,
            show: i32,
        ) -> isize;
    }
    let verb: Vec<u16> = "open\0".encode_utf16().collect();
    let target: Vec<u16> = url.encode_utf16().chain(std::iter::once(0)).collect();
    let result = unsafe {
        ShellExecuteW(
            std::ptr::null_mut(),
            verb.as_ptr(),
            target.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            1,
        )
    };
    if result <= 32 {
        Err("Unable to launch the default browser.".into())
    } else {
        Ok(())
    }
}
#[cfg(not(windows))]
pub fn launch(_url: &str) -> Result<(), String> {
    Err("Browser launch is supported by this Windows build only.".into())
}
