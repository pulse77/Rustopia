// SPDX-License-Identifier: MIT
//! Google, Apple and Grow ID sign-in through the official login page, hosted in
//! a WebView2 window like the native client. Growtopia's server performs the
//! provider's code exchange; this module only reads the JSON it answers with.
//! See docs/research/login-flow/google-login.md.
//!
//! Page text, URLs with their parameters and the token never reach a log.
use super::{AccountInfo, AuthError, AuthSession, SessionToken, diagnostics};
use crate::network::official_login::{self, Route};
use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};
use webview2_com::Microsoft::Web::WebView2::Win32::*;
use webview2_com::{
    CreateCoreWebView2ControllerCompletedHandler, CreateCoreWebView2EnvironmentCompletedHandler,
    ExecuteScriptCompletedHandler, NavigationCompletedEventHandler, SourceChangedEventHandler,
    take_pwstr,
};
use windows::Win32::Foundation::{E_POINTER, HINSTANCE, HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MONITOR_DEFAULTTOPRIMARY, MONITORINFO, MonitorFromWindow,
};
use windows::Win32::System::Com::{
    COINIT_APARTMENTTHREADED, CoInitializeEx, CoUninitialize, IStream,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::Shell::SHCreateMemStream;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{HSTRING, Interface, PCWSTR, PWSTR, w};

const LOGIN_HOST: &str = "login.growtopiagame.com";
/// The first page either appears or the attempt is retried by the caller.
const LOAD_LIMIT: Duration = Duration::from_secs(40);
/// Time for the user to finish on the provider's pages.
const USER_LIMIT: Duration = Duration::from_secs(600);

type Outcome = Result<(SessionToken, AccountInfo), AuthError>;
/// Called before the first request with an empty URL, then for every page that
/// is not a sign-in result. Returning true at the start replaces the dashboard
/// request. Tests use it to drive the window; the client never intervenes.
type PageHook = fn(&ICoreWebView2, &str) -> bool;

/// Session from the official page together with its discovered game server.
pub(super) fn sign_in(cancel: &AtomicBool) -> Result<(Route, AuthSession), AuthError> {
    let route = official_login::route(cancel).map_err(|failure| {
        failure.record();
        if failure.retryable() {
            AuthError::Unavailable(failure.message())
        } else {
            AuthError::Failed(failure.message())
        }
    })?;
    let profile = profile_dir()
        .ok_or_else(|| AuthError::Failed("Windows did not name a local data folder.".into()))?;
    let (token, account) = open(&route, &profile, |_, _| false, cancel)?;
    Ok((
        route,
        AuthSession {
            token,
            account,
            // Same local session budget as the Grow ID path, not an issuer TTL.
            expires_in: Duration::from_secs(3600),
        },
    ))
}

fn profile_dir() -> Option<PathBuf> {
    let root = PathBuf::from(std::env::var_os("LOCALAPPDATA")?);
    Some(root.join("GrowtopiaRewrite").join("sign-in-browser"))
}

/// Remove the window's browser profile, which holds the provider's cookies.
/// Returns false if Windows still has it open.
pub(crate) fn forget_profile() -> bool {
    let Some(dir) = profile_dir() else {
        return true;
    };
    // The browser process releases its files shortly after the window closes.
    for _ in 0..10 {
        match std::fs::remove_dir_all(&dir) {
            Ok(()) => return true,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return true,
            Err(_) => std::thread::sleep(Duration::from_millis(100)),
        }
    }
    false
}

#[derive(Debug, PartialEq, Eq)]
enum PageResult {
    Success {
        token: SessionToken,
        kind: &'static str,
        age: i32,
    },
    Closed,
    Unlinked,
    Failed,
}

/// Port of the native validate-page parser (5.59 `0x141094470`). A page
/// without a `status` is an ordinary page.
fn page_result(text: &str) -> Option<PageResult> {
    let json: serde_json::Value = serde_json::from_str(text.trim()).ok()?;
    let status = json.get("status")?.as_str()?;
    let token = json.get("token").and_then(|value| value.as_str());
    let kind = match json.get("accountType").and_then(|value| value.as_str()) {
        Some("google") => "google",
        Some("apple") => "apple",
        Some("ubiconnect") => "ubiconnect",
        _ => "growtopia",
    };
    Some(match status {
        "success" => match token {
            Some(token)
                if !token.is_empty()
                    && token.len() <= 4096
                    && !token.contains(['|', '\n', '\r', '\0']) =>
            {
                PageResult::Success {
                    token: SessionToken::new(token),
                    kind,
                    age: json
                        .get("accountAge")
                        .and_then(|value| value.as_i64())
                        .and_then(|age| i32::try_from(age).ok())
                        .unwrap_or(2),
                }
            }
            _ => PageResult::Failed,
        },
        "close" => PageResult::Closed,
        "unlinked" => PageResult::Unlinked,
        _ => PageResult::Failed,
    })
}

/// Only Growtopia's own HTTPS pages may supply a result. The native client
/// looks for "validate" anywhere in the URL, but a Google sign-in answers on
/// `/player/growid/logon-name/...`, so the path is no guide. `page_result`
/// accepts a page only if its whole text is the result JSON.
fn may_hold_result(url: &str) -> bool {
    official_login::trusted_host(url).is_ok_and(|host| host == LOGIN_HOST)
}

/// Host plus fixed route words. Encrypted path segments, queries and every
/// path on another site are dropped.
fn page_label(url: &str) -> String {
    let Ok(url) = reqwest::Url::parse(url) else {
        return "page ?".into();
    };
    let host = url.host_str().unwrap_or("?");
    if host != LOGIN_HOST {
        return format!("page {host}");
    }
    let path: Vec<_> = url
        .path_segments()
        .into_iter()
        .flatten()
        .map(|part| {
            let word =
                part.len() <= 16 && part.bytes().all(|b| b.is_ascii_lowercase() || b == b'-');
            if word { part } else { "*" }
        })
        .collect();
    format!("page {host}/{}", path.join("/"))
}

thread_local! {
    // One window per sign-in thread; the window procedure has no other state.
    static CONTROLLER: RefCell<Option<ICoreWebView2Controller>> = const { RefCell::new(None) };
    static CLOSED: Cell<bool> = const { Cell::new(false) };
}

fn controller() -> Option<ICoreWebView2Controller> {
    CONTROLLER.with_borrow(|controller| controller.clone())
}

fn fit(hwnd: HWND) {
    let mut client = RECT::default();
    if let Some(controller) = controller() {
        unsafe {
            if GetClientRect(hwnd, &mut client).is_ok() {
                let _ = controller.SetBounds(client);
            }
        }
    }
}

unsafe extern "system" fn window_proc(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    unsafe {
        match message {
            WM_SIZE => fit(hwnd),
            WM_MOVE => {
                if let Some(controller) = controller() {
                    let _ = controller.NotifyParentWindowPositionChanged();
                }
            }
            WM_SETFOCUS => {
                if let Some(controller) = controller() {
                    let _ = controller.MoveFocus(COREWEBVIEW2_MOVE_FOCUS_REASON_PROGRAMMATIC);
                }
            }
            WM_DPICHANGED => {
                let rect = *(lparam.0 as *const RECT);
                let _ = SetWindowPos(
                    hwnd,
                    None,
                    rect.left,
                    rect.top,
                    rect.right - rect.left,
                    rect.bottom - rect.top,
                    SWP_NOZORDER | SWP_NOACTIVATE,
                );
                return LRESULT(0);
            }
            WM_CLOSE => {
                // The message loop owns teardown.
                CLOSED.set(true);
                return LRESULT(0);
            }
            _ => {}
        }
        DefWindowProcW(hwnd, message, wparam, lparam)
    }
}

/// A hidden window centred on the monitor the game is on.
fn create_window() -> windows::core::Result<HWND> {
    unsafe {
        let instance = HINSTANCE(GetModuleHandleW(None)?.0);
        // Registering the class again after an earlier attempt fails harmlessly.
        RegisterClassW(&WNDCLASSW {
            lpfnWndProc: Some(window_proc),
            hInstance: instance,
            hCursor: LoadCursorW(None, IDC_ARROW)?,
            lpszClassName: w!("GrowtopiaRsSignIn"),
            ..Default::default()
        });
        let mut monitor = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        let _ = GetMonitorInfoW(
            MonitorFromWindow(GetForegroundWindow(), MONITOR_DEFAULTTOPRIMARY),
            &mut monitor,
        );
        let area = monitor.rcWork;
        let hwnd = CreateWindowExW(
            Default::default(),
            w!("GrowtopiaRsSignIn"),
            w!("Sign in"),
            WS_OVERLAPPEDWINDOW,
            area.left,
            area.top,
            520,
            760,
            None,
            None,
            Some(instance),
            None,
        )?;
        let dpi = GetDpiForWindow(hwnd).max(96) as i32;
        let (width, height) = (area.right - area.left, area.bottom - area.top);
        let w = (520 * dpi / 96).min(width.max(320));
        let h = (760 * dpi / 96).min(height.max(320));
        let _ = SetWindowPos(
            hwnd,
            None,
            area.left + (width - w) / 2,
            area.top + (height - h) / 2,
            w,
            h,
            SWP_NOZORDER | SWP_NOACTIVATE,
        );
        Ok(hwnd)
    }
}

/// Native POSTs the login text itself, so the browser owns the cookies that
/// the provider's callback needs.
fn post(
    environment: &ICoreWebView2Environment,
    webview: &ICoreWebView2,
    url: &str,
    body: &str,
) -> windows::core::Result<()> {
    unsafe {
        let stream: IStream = SHCreateMemStream(Some(body.as_bytes()))
            .ok_or(windows::core::Error::from(E_POINTER))?;
        let request = environment
            .cast::<ICoreWebView2Environment2>()?
            .CreateWebResourceRequest(
                &HSTRING::from(url),
                w!("POST"),
                &stream,
                w!("Content-Type: application/x-www-form-urlencoded"),
            )?;
        webview
            .cast::<ICoreWebView2_2>()?
            .NavigateWithWebResourceRequest(&request)
    }
}

fn source(webview: &ICoreWebView2) -> String {
    let mut url = PWSTR::null();
    match unsafe { webview.Source(&mut url) } {
        Ok(()) => take_pwstr(url),
        Err(_) => String::new(),
    }
}

/// Growtopia's pages are transparent overlays with white text, drawn over the
/// game by the native client. Other sites expect white, as native sets for Apple.
fn paint_behind(host: Option<&str>) {
    let (r, g, b) = match host {
        Some(LOGIN_HOST) => (0, 35, 48),
        _ => (255, 255, 255),
    };
    if let Some(controller) = controller().and_then(|c| c.cast::<ICoreWebView2Controller2>().ok()) {
        unsafe {
            let _ = controller.SetDefaultBackgroundColor(COREWEBVIEW2_COLOR {
                A: 255,
                R: r,
                G: g,
                B: b,
            });
        }
    }
}

struct Flow {
    hwnd: HWND,
    environment: ICoreWebView2Environment,
    link_url: String,
    login_text: String,
    /// A page the user can act on has been shown.
    shown: Cell<bool>,
    linking: Cell<bool>,
    outcome: RefCell<Option<Outcome>>,
    hook: PageHook,
}

impl Flow {
    fn finish(&self, outcome: Outcome) {
        self.outcome.borrow_mut().get_or_insert(outcome);
    }

    fn show(&self) {
        if !self.shown.replace(true) {
            unsafe {
                let _ = ShowWindow(self.hwnd, SW_SHOW);
                // A browser created in a hidden window stays paused without this.
                if let Some(controller) = controller() {
                    let _ = controller.SetIsVisible(false);
                    let _ = controller.SetIsVisible(true);
                }
                let _ = SetForegroundWindow(self.hwnd);
            }
        }
    }

    fn loaded(self: &Rc<Self>, webview: &ICoreWebView2, success: bool) {
        let url = source(webview);
        diagnostics::record_web(&page_label(&url));
        if !may_hold_result(&url) {
            return self.page(webview, &url, success);
        }
        let flow = self.clone();
        let page = webview.clone();
        let read = unsafe {
            webview.ExecuteScript(
                w!("document.body ? document.body.textContent : ''"),
                &ExecuteScriptCompletedHandler::create(Box::new(move |status, json| {
                    let text: Option<String> =
                        status.ok().and_then(|()| serde_json::from_str(&json).ok());
                    match text.as_deref().and_then(page_result) {
                        Some(result) => flow.result(&page, result),
                        // For example the Grow ID form reporting a wrong password.
                        None => flow.page(&page, &url, success),
                    }
                    Ok(())
                })),
            )
        };
        if read.is_err() {
            self.finish(Err(AuthError::Failed(
                "Could not read the sign-in page.".into(),
            )));
        }
    }

    fn page(&self, webview: &ICoreWebView2, url: &str, success: bool) {
        if success || self.shown.get() {
            self.show();
            (self.hook)(webview, url);
        } else {
            self.finish(Err(AuthError::Unavailable(
                "The sign-in page did not load.".into(),
            )));
        }
    }

    fn result(&self, webview: &ICoreWebView2, result: PageResult) {
        diagnostics::record_web(&match &result {
            PageResult::Success { kind, .. } => format!("result success, {kind} account"),
            PageResult::Closed => "result closed".into(),
            PageResult::Unlinked => "result unlinked".into(),
            PageResult::Failed => "result failed".into(),
        });
        match result {
            PageResult::Success { token, kind, age } => {
                // The page names no account; the game server confirms it.
                self.finish(Ok((token, AccountInfo::new("", kind, age))));
            }
            PageResult::Closed => self.finish(Err(AuthError::Cancelled)),
            // Native "Request linking account." (5.59 0x14107BAE0) repeats the
            // dashboard request without its key.
            PageResult::Unlinked if !self.linking.replace(true) => {
                if post(&self.environment, webview, &self.link_url, &self.login_text).is_err() {
                    self.finish(Err(AuthError::Failed(
                        "Could not open the account linking page.".into(),
                    )));
                }
            }
            // The dashboard sometimes answers this before showing any choice;
            // asking again a little later works.
            PageResult::Failed if !self.shown.get() => self.finish(Err(AuthError::Unavailable(
                "The login service asked to try again.".into(),
            ))),
            PageResult::Unlinked | PageResult::Failed => self.finish(Err(AuthError::Failed(
                "The login service did not accept this account.".into(),
            ))),
        }
    }
}

fn open(route: &Route, profile: &Path, hook: PageHook, cancel: &AtomicBool) -> Outcome {
    let unavailable = |error: windows::core::Error| {
        diagnostics::record_web(&format!("window error {:08X}", error.code().0));
        AuthError::Failed(
            "Could not open the sign-in window. Install or repair the Microsoft Edge WebView2 Runtime."
                .into(),
        )
    };
    unsafe {
        CoInitializeEx(None, COINIT_APARTMENTTHREADED)
            .ok()
            .map_err(unavailable)?;
        CLOSED.set(false);
        let outcome = match create_window() {
            Ok(hwnd) => {
                // The session's own COM references are gone when it returns.
                let outcome = session(hwnd, route, profile, hook, cancel)
                    .unwrap_or_else(|error| Err(unavailable(error)));
                let controller = CONTROLLER.take();
                if let Some(controller) = controller {
                    let _ = controller.Close();
                }
                let _ = DestroyWindow(hwnd);
                outcome
            }
            Err(error) => Err(unavailable(error)),
        };
        CoUninitialize();
        outcome
    }
}

/// `wait_for_async_operation` reports COM failures in its own error type.
fn com_error(error: webview2_com::Error) -> windows::core::Error {
    match error {
        webview2_com::Error::WindowsError(error) => error,
        _ => E_POINTER.into(),
    }
}

fn session(
    hwnd: HWND,
    route: &Route,
    profile: &Path,
    hook: PageHook,
    cancel: &AtomicBool,
) -> windows::core::Result<Outcome> {
    let dashboard = official_login::dashboard_url(&route.login_url);
    if official_login::trusted_host(&dashboard).is_err() {
        return Ok(Err(AuthError::Failed(
            "Discovery named an unexpected login server.".into(),
        )));
    }
    unsafe {
        let slot = Rc::new(RefCell::new(None));
        let (folder, created) = (HSTRING::from(profile), slot.clone());
        CreateCoreWebView2EnvironmentCompletedHandler::wait_for_async_operation(
            Box::new(move |handler| {
                CreateCoreWebView2EnvironmentWithOptions(PCWSTR::null(), &folder, None, &handler)
                    .map_err(webview2_com::Error::WindowsError)
            }),
            Box::new(move |status, environment| {
                status?;
                *created.borrow_mut() = environment;
                Ok(())
            }),
        )
        .map_err(com_error)?;
        let environment: ICoreWebView2Environment =
            slot.take().ok_or(windows::core::Error::from(E_POINTER))?;

        let slot = Rc::new(RefCell::new(None));
        let (factory, created) = (environment.clone(), slot.clone());
        CreateCoreWebView2ControllerCompletedHandler::wait_for_async_operation(
            Box::new(move |handler| {
                factory
                    .CreateCoreWebView2Controller(hwnd, &handler)
                    .map_err(webview2_com::Error::WindowsError)
            }),
            Box::new(move |status, controller| {
                status?;
                *created.borrow_mut() = controller;
                Ok(())
            }),
        )
        .map_err(com_error)?;
        let controller: ICoreWebView2Controller =
            slot.take().ok_or(windows::core::Error::from(E_POINTER))?;
        let webview = controller.CoreWebView2()?;
        CONTROLLER.set(Some(controller));
        fit(hwnd);
        paint_behind(Some(LOGIN_HOST));

        // The pages get no path into this process.
        let settings = webview.Settings()?;
        settings.SetAreDevToolsEnabled(false)?;
        settings.SetAreHostObjectsAllowed(false)?;
        settings.SetIsWebMessageEnabled(false)?;
        if let Ok(settings) = settings.cast::<ICoreWebView2Settings4>() {
            settings.SetIsPasswordAutosaveEnabled(false)?;
            settings.SetIsGeneralAutofillEnabled(false)?;
        }
        // The login pages call these native bindings. On Windows they only
        // matter for provider sign-in that the native client never implements.
        webview.AddScriptToExecuteOnDocumentCreated(
            w!(
                "if (location.hostname === 'login.growtopiagame.com') { window.onloginselection = window.onnameselection = async () => {}; }"
            ),
            None,
        )?;

        let flow = Rc::new(Flow {
            hwnd,
            environment: environment.clone(),
            link_url: format!("https://{}/player/login/dashboard", route.login_url),
            login_text: official_login::dashboard_body(&route.meta, 0),
            shown: Cell::new(false),
            linking: Cell::new(false),
            outcome: RefCell::new(None),
            hook,
        });
        let mut token = 0;
        let pages = flow.clone();
        webview.add_NavigationCompleted(
            &NavigationCompletedEventHandler::create(Box::new(move |webview, args| {
                let mut success = windows::core::BOOL(0);
                if let Some(args) = args {
                    args.IsSuccess(&mut success)?;
                }
                if let Some(webview) = webview {
                    pages.loaded(&webview, success.as_bool());
                }
                Ok(())
            })),
            &mut token,
        )?;
        // There is no address bar, so the title says which site is asking.
        webview.add_SourceChanged(
            &SourceChangedEventHandler::create(Box::new(move |webview, _| {
                let host = webview
                    .and_then(|webview| reqwest::Url::parse(&source(&webview)).ok())
                    .filter(|url| url.scheme() == "https")
                    .and_then(|url| url.host_str().map(str::to_owned));
                paint_behind(host.as_deref());
                let title = host.map_or("Sign in".into(), |host| format!("Sign in - {host}"));
                SetWindowTextW(hwnd, &HSTRING::from(title))
            })),
            &mut token,
        )?;
        if !hook(&webview, "") {
            post(&environment, &webview, &dashboard, &flow.login_text)?;
        }

        SetTimer(Some(hwnd), 1, 100, None);
        let started = Instant::now();
        let mut message = MSG::default();
        loop {
            if let Some(outcome) = flow.outcome.take() {
                return Ok(outcome);
            }
            if CLOSED.get() || cancel.load(Ordering::Relaxed) {
                return Ok(Err(AuthError::Cancelled));
            }
            if !flow.shown.get() && started.elapsed() > LOAD_LIMIT {
                return Ok(Err(AuthError::Unavailable(
                    "The sign-in page did not load in time.".into(),
                )));
            }
            if started.elapsed() > USER_LIMIT {
                return Ok(Err(AuthError::Failed(
                    "The sign-in window timed out. Try again.".into(),
                )));
            }
            if GetMessageW(&mut message, None, 0, 0).0 <= 0 {
                return Err(windows::core::Error::from_thread());
            }
            let _ = TranslateMessage(&message);
            DispatchMessageW(&message);
        }
    }
}

#[cfg(test)]
#[path = "web_login_tests.rs"]
mod tests;
