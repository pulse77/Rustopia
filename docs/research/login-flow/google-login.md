# Google (and Apple) sign-in on Windows

**Date:** 2026-12-16. Investigated, then implemented in the Rust client the same day. A real Google account
has completed the whole login, through to the world list and a world.

## Result

Google sign-in is a web OAuth flow that runs entirely inside the game's WebView2 window. Growtopia's
login server performs the Google code exchange. The game receives the same JSON and opaque token as the
legacy Grow ID login, and sends it to the game server as `ltoken|`.

```text
POST https://www.growtopia1.com/growtopia/server_data.php          discovery, gives loginurl
POST https://login.growtopiagame.com/player/login/dashboard?valKey=40db...   login text as body
GET  https://login.growtopiagame.com/google/redirect?token=<session>         "Continue with Google"
302  https://accounts.google.com/o/oauth2/auth                               user signs in
302  https://login.growtopiagame.com/google/callback?code=...&state=...      server exchanges the code
302  https://login.growtopiagame.com/player/growid/logon-name/<encrypted>     JSON body
     {"status":"success","message":"Account Validated.","token":"...","url":"","accountType":"google","accountAge":2}
ENet protocol|228 / ltoken|<token> / platformID|0 / adc|0
```

Apple is the same with `/apple/redirect`, `appleid.apple.com` and `/apple/callback` (`form_post`).

## Observed live (2026-12-16, 5.62 / protocol 228)

Reproduce with `node docs/evidence/login-flow/google-login-probe.js 0`.

| Item | Value |
| --- | --- |
| Google button | plain link to `/google/redirect?token=<556 chars>`; `onclick` calls `window.onloginselection('{"platform":"Google"}')` |
| OAuth client | `389994132396-4s6ol46f60831v5blfpci7lnmsdnh8br.apps.googleusercontent.com` |
| `redirect_uri` | `https://login.growtopiagame.com/google/callback` |
| `scope`, `response_type`, `prompt` | `openid profile email`, `code`, `select_account` |
| `state` | 556 characters, the same length as the link token |
| Cookies | `/google/redirect` sets `growtopia_game_session` and `XSRF-TOKEN`, so the whole flow must stay in one browser context |
| User cancels | callback with `error=access_denied` redirects to `/player/validate/close`, body `{"status":"close"}` |
| Dashboard failure | intermittent redirect to `/player/link/dashboard/validate/<enc>/<enc>`, body `{"status":"failed","message":"Please try login again.",...}`; a retry a minute later worked |

## Recovered native behaviour (decoded 5.59 image)

The 5.62 program in Ghidra cannot answer this: its `.text`, `.rdata` and `.data` are uninitialized and the
code is packed in `.xps0`/`.xps2`. These addresses come from
`/Modern/Growtopia-5.59-runtime-20261013.analysis.bin` and are **not** 5.62 addresses. The names are saved in
Ghidra; decompilations are in `docs/evidence/login-flow/ghidra/webview/`.

| Address | Behaviour |
| --- | --- |
| `0x14107BF50` | Opens the dashboard in the WebView as a POST, with the login text as the body |
| `0x140D96E90` | Creates the WebView; on every page load calls `window.loaded(location.href)`; binds `loaded`, `pagecontent`, `onloginselection`, `onnameselection` |
| `0x1410940A0` | On load: a URL containing `apple.com` gets a white background. A URL containing `validate` makes the client read the page |
| `0x140D98F00` | Evaluates `pagecontent(JSON.parse(document.body.innerHTML))` |
| `0x141094470` | Parses `status` and `token`: `success`, `close`, `unlinked`, `failed` (shows `message`). Maps `accountType` (`growtopia`, `apple`, `google`, `ubiconnect`) |
| `0x141083E10` | On success stores token, account type and age, closes the WebView and connects. The path does not branch on account type |
| `0x141094270` | Only a selection named `nativeSignIn` starts native sign-in |
| `0x1411A6B90` | The Windows native sign-in provider: an empty function |
| `0x14107D2D0` | Posts to `google/native/callback?code=&token=`; only reachable from native sign-in, so unused on Windows |
| `0x14107E420` | Saved-session path: posts `refreshToken={}&clientData={}` to `player/growid/checktoken?valKey=` |

The decoded image contains no string that sets a custom WebView2 user agent.

## Implementation in the Rust client

**Google / Apple** on the Live Online menu opens the official page (`client/src/network/auth/web_login.rs`,
Windows only). Connect keeps the HTTP-only Grow ID path unchanged.

- Discovery runs as for Grow ID. The WebView POSTs the same login text with `platformID|0`, so it owns the cookies.
- Any HTTPS page on `login.growtopiagame.com` can supply a result, if its whole text is the result JSON. The first
  version also required `validate` in the path, as the native test suggests, and so missed the real Google reply:
  the window stayed open on the JSON. Whether the encrypted segment or query of the native URL contains that word
  was not determined.
- `success` yields the token and goes to the same discovered server as `ltoken|`. `close` or closing the window
  cancels. `failed` before any page was shown is retried after 3, 6, 12, 24 and 30 seconds; later it ends the attempt.
- `unlinked` repeats the dashboard POST without `valKey`, as native `0x14107BAE0` ("Request linking account.")
  does. That `unlinked` triggers this function is inferred from the code, not observed.
- The login page names no account. `AccountInfo::adopt_name` takes the first name the game server confirms; a later
  different name is still rejected. World selection stays blocked until then.
- The token is kept in memory only. An interrupted connection does not reopen the window by itself. The native
  saved-session path (`checktoken`) is not implemented, so each start needs a new sign-in.
- The browser profile is `%LOCALAPPDATA%\GrowtopiaRewrite\sign-in-browser`; logging out in Live deletes it.
- `sign-in.log` records host names, fixed route words and result kinds. It never records queries, encrypted path
  segments, page text or tokens.

Two presentation details matter. Growtopia's pages are transparent with white text, so the window paints a dark
background behind them and white behind other sites. The window stays hidden until a page is ready, and the browser
must then be toggled visible or it stays paused and blank.

## Linux (2026-12-23)

The same flow runs in a WebKitGTK window (`web_login_linux.rs`). It differs from Windows in the host only:

- GTK needs its own main thread, so the game starts itself again as `growtopia-rs sign-in-window`. The request goes
  to the helper's stdin and the result comes back on its stdout. Closing the pipe closes the window.
- WebKitGTK cannot POST a navigation. The helper POSTs the login text over HTTPS with the window's user agent, gives
  the received cookies to the browser and loads the reply at its final address.
- `cargo test window_reads -- --ignored` (offline) reads a synthetic success reply. `cargo test live_google --
  --ignored` reached Google's "Sign in" page from the live dashboard on Arch Linux under Wayland, then cancelled.
- A complete account sign-in on Linux has not been run.

## Verified 2026-12-16

- `cargo test web_login -- --ignored --nocapture --test-threads=1` (live, opens a window): the dashboard loads, the
  Google link reaches Google's visible "Sign in" page in our WebView2, and `/player/validate/close` cancels.
- The user signed in with a Google account through the window. Growtopia answered with the JSON above on
  `/player/growid/logon-name/`, directly after Google and without a `validate` page.
- An offline window test serves that reply with a synthetic token on the same path, as HTML and as a JSON document;
  the token is read intact both ways.
- The real client opened the window from the menu action, retried two throttled attempts and handled closing it.
- The dashboard's "Please try login again." follows closely spaced requests and clears within about a minute, which
  fits throttling. Its exact rule is unknown.
- The live server accepted the Google token and confirmed the account. World selection, joining a world and a later
  reconnect all worked in that run.

## Not verified

- Extra pages for a first-time account (`onnameselection` and `unlinked` suggest name and linking steps). If the game
  server does not name such an account within 10 seconds, the client ends the attempt.
- Apple's pages. They use the same route but were not opened.
- 5.62 function addresses. The live 5.62 page matches the recovered 5.59 contract.
