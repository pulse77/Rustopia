# Google (and Apple) sign-in on Windows

**Date:** 2026-12-16. Investigation only; no client code was changed and no Google account was signed in.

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
302  a login.growtopiagame.com URL containing "validate"                     JSON body
     {"status":"success","token":"...","accountType":"google","accountAge":N,...}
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

## What the Rust client needs

1. A WebView2 window on Windows. Google login cannot use the current HTTP-only approach (it needs Google's
   real page), nor the system browser (the result returns to Growtopia's URL, not to a local address).
2. Discovery and the dashboard request as today, with the dashboard POST issued by the WebView so it owns
   the cookies. Send `platformID|0`; `official_login.rs` currently sends `2`.
3. On a `login.growtopiagame.com` page whose path contains `validate`, read the JSON body and handle the four
   statuses. Check the host, because the native substring test would also match other sites.
4. Feed the token into the existing `ltoken|` login.
5. Relax the identity gate: `AuthState::observe_admission` requires the confirmed name to equal the typed Grow
   ID, and Google sign-in has no typed name. Adopt the server-confirmed name instead.

## Not verified

- The success response of a real Google sign-in: its exact `validate` URL and any extra page for a first-time
  account (`onnameselection` and `unlinked` suggest name and linking steps).
- That Google accepts our embedded WebView2. The official client relies on it, but it was not tested here.
- 5.62 function addresses. The live 5.62 page matches the recovered 5.59 contract.
