// SPDX-License-Identifier: MIT
//! The WebKitGTK sign-in window. GTK must own a main thread, which belongs to
//! the game's own event loop, so the window runs in a second process of this
//! executable. The request goes to its stdin and the answer, with the token,
//! comes back on its stdout; neither touches the command line or a file.
use super::*;
use gtk::prelude::*;
use std::cell::{Cell, RefCell};
use std::io::{BufRead, Read, Write};
use std::path::Path;
use std::process::{Command, Stdio};
use std::rc::Rc;
use std::sync::atomic::Ordering;
use std::time::Instant;
use webkit2gtk::{
    CookieManagerExt, CookiePersistentStorage, LoadEvent, UserContentInjectedFrames,
    UserContentManager, UserContentManagerExt, UserScript, UserScriptInjectionTime, WebContext,
    WebContextExt, WebView, WebViewExt, WebsiteDataManager, WebsiteDataManagerExt,
};

/// First argument of the helper process.
pub(crate) const HELPER: &str = "sign-in-window";
/// Marks the answer among anything a library might print.
const REPLY: &str = "GTSIGNIN ";

#[derive(serde::Serialize, serde::Deserialize)]
struct Request {
    login_url: String,
    meta: String,
    profile: PathBuf,
}

#[derive(serde::Serialize, serde::Deserialize)]
enum Reply {
    Success {
        token: String,
        kind: String,
        age: i32,
    },
    Cancelled,
    Unavailable(String),
    Failed(String),
}

impl From<Outcome> for Reply {
    fn from(outcome: Outcome) -> Self {
        match outcome {
            Ok((token, account)) => Reply::Success {
                token: token.as_str().to_owned(),
                kind: account.account_type.clone(),
                age: account.age,
            },
            Err(AuthError::Cancelled) => Reply::Cancelled,
            Err(AuthError::Unavailable(message)) => Reply::Unavailable(message),
            Err(error) => Reply::Failed(error.message()),
        }
    }
}

impl Reply {
    fn outcome(self) -> Outcome {
        match self {
            Reply::Success { token, kind, age } => Ok((
                SessionToken::new(token),
                AccountInfo::new("", kind.as_str(), age),
            )),
            Reply::Cancelled => Err(AuthError::Cancelled),
            Reply::Unavailable(message) => Err(AuthError::Unavailable(message)),
            Reply::Failed(message) => Err(AuthError::Failed(message)),
        }
    }
}

fn parse_reply(output: &str) -> Option<Outcome> {
    let line = output.lines().find_map(|line| line.strip_prefix(REPLY))?;
    serde_json::from_str::<Reply>(line).ok().map(Reply::outcome)
}

fn broken(reason: &str) -> AuthError {
    diagnostics::record_web(reason);
    AuthError::Failed(
        "Could not open the sign-in window. Install WebKitGTK (the webkit2gtk-4.1 package).".into(),
    )
}

/// Run the helper and wait for its answer. Cancelling closes the window.
pub(super) fn open(route: &Route, profile: &Path, cancel: &AtomicBool) -> Outcome {
    let request = serde_json::to_string(&Request {
        login_url: route.login_url.clone(),
        meta: route.meta.clone(),
        profile: profile.to_owned(),
    })
    .map_err(|_| broken("window request error"))?;
    let program = std::env::current_exe().map_err(|_| broken("window path error"))?;
    let mut child = Command::new(program)
        .arg(HELPER)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        // WebKit's warnings can quote page addresses.
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| broken("window start error"))?;
    // Held open until the end: the helper exits when this pipe closes.
    let mut input = child.stdin.take().expect("piped stdin");
    let mut output = child.stdout.take().expect("piped stdout");
    let reader = std::thread::spawn(move || {
        let mut text = String::new();
        let _ = output.read_to_string(&mut text);
        text
    });
    let started = Instant::now();
    let finished = writeln!(input, "{request}").is_ok()
        && loop {
            if !matches!(child.try_wait(), Ok(None)) {
                break true;
            }
            // The helper has its own limits; this only covers one that hangs.
            if cancel.load(Ordering::Relaxed) || started.elapsed() > LOAD_LIMIT + USER_LIMIT {
                break false;
            }
            std::thread::sleep(Duration::from_millis(100));
        };
    if !finished {
        let _ = child.kill();
    }
    let _ = child.wait();
    if cancel.load(Ordering::Relaxed) {
        return Err(AuthError::Cancelled);
    }
    let text = reader.join().unwrap_or_default();
    parse_reply(&text).unwrap_or_else(|| Err(broken("window ended without an answer")))
}

/// Entry point of the helper process.
pub(crate) fn helper() -> i32 {
    let mut line = String::new();
    let Some(request) = std::io::stdin()
        .lock()
        .read_line(&mut line)
        .ok()
        .and_then(|_| serde_json::from_str::<Request>(&line).ok())
    else {
        eprintln!("growtopia-rs {HELPER}: started by the game only");
        return 1;
    };
    // The game closing, however it ends, closes this window too.
    std::thread::spawn(|| {
        let mut rest = Vec::new();
        let _ = std::io::stdin().read_to_end(&mut rest);
        std::process::exit(0);
    });
    let outcome = match gtk::init() {
        Ok(()) => session(&request, |_, _| {}),
        Err(_) => Err(broken("window error: no display")),
    };
    match serde_json::to_string(&Reply::from(outcome)) {
        Ok(reply) => {
            println!("{REPLY}{reply}");
            0
        }
        Err(_) => 1,
    }
}

struct Flow {
    window: gtk::Window,
    webview: WebView,
    dashboard_url: String,
    link_url: String,
    login_text: String,
    /// A page the user can act on has been shown.
    shown: Cell<bool>,
    linking: Cell<bool>,
    outcome: RefCell<Option<Outcome>>,
    /// Tests watch the pages through this; the client never intervenes.
    hook: fn(&WebView, &str),
}

impl Flow {
    fn finish(&self, outcome: Outcome) {
        self.outcome.borrow_mut().get_or_insert(outcome);
    }

    fn show(&self) {
        if !self.shown.replace(true) {
            self.window.show_all();
            self.window.present();
            self.webview.grab_focus();
        }
    }

    fn url(&self) -> String {
        self.webview.uri().map(String::from).unwrap_or_default()
    }

    /// Send the login text and show the answer as the page at its final
    /// address. WebKitGTK cannot POST a navigation, so the request is made here
    /// and its cookies, which the provider's callback needs, handed over.
    fn post(self: &Rc<Self>, url: &str) {
        let agent = WebViewExt::settings(&self.webview)
            .and_then(|settings| webkit2gtk::SettingsExt::user_agent(&settings))
            .map(String::from)
            .unwrap_or_default();
        let posted = match official_login::post_page(url, &agent, self.login_text.clone()) {
            Ok(posted) => posted,
            Err(_) => {
                return self.finish(Err(AuthError::Unavailable(
                    "The sign-in page did not load.".into(),
                )));
            }
        };
        if let Some(result) = page_result(&posted.body) {
            return self.result(result);
        }
        let cookies: Vec<_> = posted
            .set_cookies
            .iter()
            .filter_map(|(url, header)| {
                let origin = gtk::glib::Uri::parse(url, gtk::glib::UriFlags::NONE).ok()?;
                soup::Cookie::parse(header, Some(&origin))
            })
            .collect();
        let manager = self
            .webview
            .context()
            .and_then(|context| context.cookie_manager());
        let pending = Rc::new(Cell::new(cookies.len()));
        let flow = self.clone();
        let load = Rc::new(move || {
            flow.webview
                .load_html(&posted.body, Some(&posted.final_url));
        });
        match manager {
            Some(manager) if !cookies.is_empty() => {
                for mut cookie in cookies {
                    let (pending, load) = (pending.clone(), load.clone());
                    manager.add_cookie(&mut cookie, None::<&gtk::gio::Cancellable>, move |_| {
                        pending.set(pending.get() - 1);
                        if pending.get() == 0 {
                            load();
                        }
                    });
                }
            }
            _ => load(),
        }
    }

    fn loaded(self: &Rc<Self>) {
        let url = self.url();
        diagnostics::record_web(&page_label(&url));
        if !may_hold_result(&url) {
            return self.page(&url);
        }
        let flow = self.clone();
        self.webview.evaluate_javascript(
            "document.body ? document.body.textContent : ''",
            None,
            None,
            None::<&gtk::gio::Cancellable>,
            move |text| {
                let text = text.map(|value| value.to_string()).unwrap_or_default();
                match page_result(&text) {
                    Some(result) => flow.result(result),
                    // For example the Grow ID form reporting a wrong password.
                    None => flow.page(&url),
                }
            },
        );
    }

    fn page(&self, url: &str) {
        self.show();
        (self.hook)(&self.webview, url);
    }

    fn result(self: &Rc<Self>, result: PageResult) {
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
            // Native "Request linking account." repeats the dashboard request
            // without its key.
            PageResult::Unlinked if !self.linking.replace(true) => {
                let url = self.link_url.clone();
                self.post(&url);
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

/// Growtopia's pages are transparent overlays with white text, drawn over the
/// game by the native client. Other sites expect white.
fn paint_behind(webview: &WebView, host: Option<&str>) {
    let (r, g, b) = match host {
        Some(LOGIN_HOST) => (0, 35, 48),
        _ => (255, 255, 255),
    };
    let channel = |value: u8| f64::from(value) / 255.0;
    webview.set_background_color(&gtk::gdk::RGBA::new(
        channel(r),
        channel(g),
        channel(b),
        1.0,
    ));
}

fn build(request: &Request, hook: fn(&WebView, &str)) -> Option<Rc<Flow>> {
    std::fs::create_dir_all(&request.profile).ok()?;
    // Only this user may read the provider's cookies.
    std::fs::set_permissions(
        &request.profile,
        std::os::unix::fs::PermissionsExt::from_mode(0o700),
    )
    .ok()?;
    let folder = request.profile.to_str()?;
    let data = WebsiteDataManager::builder()
        .base_data_directory(folder)
        .base_cache_directory(folder)
        .build();
    data.cookie_manager()?.set_persistent_storage(
        request.profile.join("cookies.sqlite").to_str()?,
        CookiePersistentStorage::Sqlite,
    );
    let context = WebContext::with_website_data_manager(&data);
    // The login pages call these native bindings, which only matter for a
    // provider sign-in that the native client never implements.
    let content = UserContentManager::new();
    content.add_script(&UserScript::new(
        "window.onloginselection = window.onnameselection = async () => {};",
        UserContentInjectedFrames::TopFrame,
        UserScriptInjectionTime::Start,
        &["https://login.growtopiagame.com/*"],
        &[],
    ));
    let webview: WebView = gtk::glib::Object::builder()
        .property("web-context", &context)
        .property("user-content-manager", &content)
        .build();
    let window = gtk::Window::new(gtk::WindowType::Toplevel);
    window.set_title("Sign in");
    window.set_default_size(520, 760);
    window.set_position(gtk::WindowPosition::Center);
    window.add(&webview);
    paint_behind(&webview, Some(LOGIN_HOST));

    Some(Rc::new(Flow {
        window,
        webview,
        dashboard_url: official_login::dashboard_url(&request.login_url),
        link_url: format!("https://{}/player/login/dashboard", request.login_url),
        login_text: official_login::dashboard_body(&request.meta, 0),
        shown: Cell::new(false),
        linking: Cell::new(false),
        outcome: RefCell::new(None),
        hook,
    }))
}

fn connect(flow: &Rc<Flow>) {
    // Weak references: the window must not keep itself alive.
    let pages = Rc::downgrade(flow);
    flow.webview.connect_load_changed(move |_, event| {
        if event == LoadEvent::Finished
            && let Some(flow) = pages.upgrade()
        {
            flow.loaded();
        }
    });
    let pages = Rc::downgrade(flow);
    flow.webview.connect_load_failed(move |_, _, _, _| {
        if let Some(flow) = pages.upgrade()
            && !flow.shown.get()
        {
            flow.finish(Err(AuthError::Unavailable(
                "The sign-in page did not load.".into(),
            )));
        }
        false
    });
    // There is no address bar, so the title says which site is asking.
    let pages = Rc::downgrade(flow);
    flow.webview.connect_uri_notify(move |webview| {
        let Some(flow) = pages.upgrade() else { return };
        let host = reqwest::Url::parse(&flow.url())
            .ok()
            .filter(|url| url.scheme() == "https")
            .and_then(|url| url.host_str().map(str::to_owned));
        paint_behind(webview, host.as_deref());
        flow.window
            .set_title(&host.map_or("Sign in".into(), |host| format!("Sign in - {host}")));
    });
    let pages = Rc::downgrade(flow);
    flow.window.connect_delete_event(move |_, _| {
        if let Some(flow) = pages.upgrade() {
            flow.finish(Err(AuthError::Cancelled));
        }
        // The loop below owns teardown.
        gtk::glib::Propagation::Stop
    });
}

/// Drive the window until there is an answer.
fn run(flow: &Rc<Flow>) -> Outcome {
    let started = Instant::now();
    // Wakes the blocking iteration so that the limits are checked.
    let tick = gtk::glib::timeout_add_local(Duration::from_millis(100), || {
        gtk::glib::ControlFlow::Continue
    });
    let outcome = loop {
        if let Some(outcome) = flow.outcome.take() {
            break outcome;
        }
        if !flow.shown.get() && started.elapsed() > LOAD_LIMIT {
            break Err(AuthError::Unavailable(
                "The sign-in page did not load in time.".into(),
            ));
        }
        if started.elapsed() > USER_LIMIT {
            break Err(AuthError::Failed(
                "The sign-in window timed out. Try again.".into(),
            ));
        }
        gtk::main_iteration();
    };
    tick.remove();
    outcome
}

fn session(request: &Request, hook: fn(&WebView, &str)) -> Outcome {
    if official_login::trusted_host(&official_login::dashboard_url(&request.login_url)).is_err() {
        return Err(AuthError::Failed(
            "Discovery named an unexpected login server.".into(),
        ));
    }
    let flow = build(request, hook).ok_or_else(|| broken("window profile error"))?;
    connect(&flow);
    let url = flow.dashboard_url.clone();
    flow.post(&url);
    let outcome = run(&flow);
    // SAFETY: the only owner of the window, which is not used again.
    unsafe { flow.window.destroy() };
    // Let WebKit write its cookies before the process ends.
    while gtk::events_pending() {
        gtk::main_iteration();
    }
    outcome
}

#[cfg(test)]
#[path = "web_login_linux_tests.rs"]
mod tests;
