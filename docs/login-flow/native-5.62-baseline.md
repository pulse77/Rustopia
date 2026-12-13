# Native Growtopia 5.62 login baseline (2026-12-13)

**Target:** official installed Windows client
`%LOCALAPPDATA%\Growtopia\Growtopia.exe`
SHA-256 `04b009110c620db5e935744ddb7b94834bd0683f1a2630d8f6fee71817771321`,
PID 22992, image base `0x140000000`.

This was a UI/log baseline on the installed 5.62 client. The supplied test
accounts were entered manually through the official WebView2 page. No packet
capture, browser session, password or token is retained in this directory.
The redacted log extract is
[native-5.62-login-excerpt.txt](evidence/native-5.62-login-excerpt.txt).
Account names, session IDs, game-server addresses and the player's world name
are redacted below. The first supplied account was rejected by the identity
service with an email-validity message; the second supplied account
authenticated successfully. The exact account names are intentionally omitted.

## Observed stages

### 1. Startup

- Native title screen reports **V5.62** and provides Play Online, Options,
  About and Quit.
- Earlier same-build log runs show `AgeSelectScreen`, `UserConsentController`
  and `GameRulesController` before the title/online path.
- Play Online creates `OnlineGameController` and a **ConnectionScreen with no
  RML `DocName`**, matching the WebView2-hosted screen.

### 2. Discovery

- ConnectionScreen logs `Getting server address`.
- The login flow then reaches the WebView2 account page. The native 5.62
  discovery request itself was not re-captured in this pass; earlier 2.994
  discovery evidence and 5.62 live strings are the current support. See the
  knowledge-transfer document for the still-open 5.62 discovery details.

### 3. Account selection

Native UI (screenshot):

![Native 5.62 account selection](evidence/native-5.62-account-selection.png)

Text/controls:

```text
Select an account to continue

[Apple icon]  Continue with Apple
[Google icon] Continue with Google

Legacy users only
[Growtopia icon] Growtopia Login

Cancel
```

This is a **WebView2 overlay** on top of the ConnectionScreen, not an RML
document.

### 4. Legacy Grow ID login

Clicking **Growtopia Login** opens the hosted form:

![Native 5.62 Grow ID form](evidence/native-5.62-growid-form.png)

```text
Log in with your Grow ID
Your Growtopia Name *
Your Growtopia Password *
Forgot Password
Log in
Cancel
```

- The first supplied account produced:
  `Your email address is not valid. Please contact support.` in the
  ConnectionScreen console area, repeated for the attempted requests. The form
  closed and no game connection was established.
  See [rejection capture](evidence/native-5.62-growid-rejection.png).
- The second supplied account was accepted; the page closed and the client
  proceeded to the game connection.

This confirms that the username/password are handled by the hosted page and
its identity service, not by a native in-band game login.

### 5. Authentication progress

- The hosted form closes on success. There is no native `Signed in as ...`
  banner comparable to the Rust reconstruction.
- The log around the earlier connection attempt shows the connection screen's
  `Get external tokens.` / `Request login token.` path. It is not a Grow ID
  packet field.
- On successful page authentication the log proceeds to
  `Connecting to server.`; a transient `Error?` line appears before
  `Connection succeeded.` in this session. The exact meaning of that log line
  is not established.

### 6. Successful identity verification

Redacted native log sequence:

```text
Connecting to server.
Error?
Connection succeeded.
Connect to server: <session>
Go to gameserver: server: <game-server>, port: <port>, doorID: 0
Connection succeeded.
NET_MESSAGE_CLIENT_LOG_REQUEST
Processing connection...
```

The two successful connections and the explicit game-server line show that
the identity result is converted into a **game-login token/session** before or
during the server transfer. The token itself was not captured or printed.

### 7. Game-server acceptance

```text
Loading items data.
[ItemInfoManager] Version = 27, itemCount = 16606
Loading items data done.
We'll need to update 0 files.
EnterGame: Loading base data
...
EnterGame: Entering game..
World::Load: Version 27 ... Name: <world>
WorldScreen created
Local Player items: <redacted>
Player cloth loaded
Add new avatar.
```

The native client loads the item catalog, verifies media, enters the game and
loads the last world.

### 8. World selection

- The native client **auto-entered the last world** (`World::Load ... <world>`)
  rather than displaying the world selector.
- The selector is expected when no last world is available or after Exit World;
  that path was not captured in this pass.

### 9. Reconnection

- The login sequence already contains a two-connection transfer:
  first connection succeeds, `Go to gameserver` names a different endpoint, and
  a second `Connection succeeded` follows. This demonstrates native session
  continuity across a game-server redirect.
- A fresh disconnect/reconnect with a retained identity token was not separately
  captured.

### 10. Logout

- The native pause menu contains **Logout** between Support and Back.
- Logout opens a confirmation:

![Native 5.62 logout confirmation](evidence/native-5.62-logout-confirmation.png)

```text
Are you sure you want to logout from current account?
Cancel                                  Logout
```

- Confirming logout destroys `WorldScreen`, `WorldUIController`,
  `ConsoleController` and `OnlineGameController`, returns to **StartScreen**,
  and restarts the title theme. It does not return to the ConnectionScreen or
  the account-selection dialog.
- The next Play Online session presents account selection again.

## Native compatibility matrix

| Stage | Native 5.62 confirmed | Rust private reconstruction | Remains synthetic | Remains unverified / action |
| --- | --- | --- | --- | --- |
| 1. Startup | StartScreen V5.62; age/consent/rules before online | Title/Online native canvas; no age/consent/rules flow | none | age/consent parity; implement or document omission |
| 2. Discovery | `Getting server address`; loginurl/WebView path; exact 5.62 request not re-captured | Explicit private endpoint; 2.994 discovery only | private endpoint selection | 5.62 discovery request/`loginurl`; recover |
| 3. Account selection | WebView2 modal: Apple, Google, Growtopia Login, Cancel | Native modern panel: guest/Grow ID toggle | native panel | Apple/Google; earliest divergence; WebView2 or approved UI |
| 4. Grow ID form | Hosted WebView2 form; email-rejection behavior | Native fields -> loopback synthetic HTTP provider | credentials/provider | official page POST/captcha; embed page or approved API |
| 5. Progress | Hosted page closes; `Connecting to server`; no native signed-in banner | `Signing in...`, `AwaitingGameServer`, `Signed in as ...` | state labels/timing | native presentation/transitions; capture UI |
| 6. Identity success | Opaque token/session used; redirect to game server | Provider token; `ltoken` initial packet | provider/token issuance | token contract/delivery precedence; official integration |
| 7. Game acceptance | Items v27, media check, EnterGame; no confirmation log observed | Acceptance + explicit `SetHasGrowID` gate | identity confirmation gate | native confirmation behavior; capture packets |
| 8. World selection | Auto-enters last world | Always shows selector | selector policy | last-world auto-entry; implement |
| 9. Reconnection | Redirect continuity confirmed; explicit reconnect not captured | Retained-token reconnect + fresh confirmation | private reconnect | native disconnect/reconnect; capture |
| 10. Logout | Pause menu -> confirmation -> StartScreen | Pause-menu/Online Logout; no confirmation; Online page | logout UI/state | native confirmation + StartScreen parity; implement |

## Earliest confirmed divergence

The **startup/account-selection boundary** is earlier than the credential form:

- Native startup includes age selection, user consent and game-rules screens
  before online play.
- The first authentication-specific divergence is the **WebView2 account
  selection modal** with Apple/Google/Growtopia Login. The Rust client presents
  a native guest/Grow ID panel immediately. Everything after that is therefore
  behaviorally downstream of a different authentication interface.

## Officially supported integration

No public/official third-party client authentication API or SDK was found in
the installed artifacts or existing research. The native client uses a
**hosted WebView2 identity page** at
`login.growtopiagame.com/player/login/dashboard?valKey=...` with Apple, Google,
Growtopia Login and Ubisoft/UbiServices-related paths. The page's JavaScript
bridge and the identity service are private/undocumented.

Possible integration paths, in descending fidelity:

1. **Embed WebView2 and load the official page.** Implement the observed bridge
   (`loaded`, `pagecontent`, `onloginselection`, `window.chrome.webview`
   messaging), keep credentials inside the page, and extract only the token.
   Requires WebView2 Runtime (present: 158.0.4370.61), Win32 child window/HWND
   integration in the Bevy app, official login-host reachability/TLS, and
   compliance with Growtopia/Ubisoft terms, captcha and anti-cheat expectations.
   No official bridge/API agreement was found.
2. **An operator-provided identity API.** Would require an authorized endpoint,
   token contract and support commitment. None was found or supplied.
3. **Synthetic loopback provider** (current milestone). Fully testable and
   private, but not official-server compatible.

Additional requirements for option 1: user consent/terms handling, Google/Apple
OAuth redirects if those buttons are used, Ubisoft/UbiServices external-token
flow for Ubisoft accounts, and token redaction across all diagnostics. The
current private endpoint restriction must remain; embedding a production page
would require an explicit allowlist for the official login host while keeping
game endpoints private unless separately authorized.

## Remaining unverified

- Exact 5.62 discovery request and `loginurl` selection.
- The HTTP form/request schema and token delivery precedence of the official
  page.
- Whether native `SetHasGrowID`/account confirmation is used by the game server.
- Native explicit disconnect/reconnect and token-expiry behavior.
- Native behavior when no last world exists.
- Whether the native client persists identity tokens in `save.dat` (no token was
  present after the earlier failed attempt).
- Whether Apple/Google identities are usable in this Windows build and what
  Ubisoft account linkage is required.

No successful private-fixture behavior in this repository is evidence of
official-server compatibility.
